use crate::card::{Card, CardState, Kind, QType, ReviewEvent, SessionKind};
use crate::furigana::{blank_term_preserving_furigana, clean_id_for_tts, strip_furigana};
use crate::grammar::{is_virtual_guid, question_for_guid};
use crate::kanji::looks_like;
use crate::particles::{
    ParticleItem, builtin_n5_particles, try_extract_unambiguous_particle_cloze,
};
use crate::prng::Prng;
use crate::romaji_ime::check_reading_answer;
use crate::srs::{SrsMode, derive_state_with_mode, study_day_index};
use crate::stats::level_rank;
use crate::streak::is_practice;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DrillConfig {
    pub session_size: usize,
    pub new_per_day: usize,
    pub tz_offset_minutes: i32,
    #[serde(default)]
    pub extra_new_today: usize,
    #[serde(default)]
    pub srs_mode: SrsMode,
    #[serde(default)]
    pub typing_mode: bool,
}

impl Default for DrillConfig {
    fn default() -> Self {
        Self {
            session_size: 20,
            new_per_day: 10,
            tz_offset_minutes: 420, // WIB UTC+7 default; overridden by caller
            extra_new_today: 0,
            srs_mode: SrsMode::Classic,
            typing_mode: false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DrillOption {
    pub label: String,
    pub is_correct: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DrillQuestion {
    pub card_guid: String,
    pub qtype: QType,
    pub prompt: String,
    pub prompt_sub: String,
    pub answer: String,
    pub options: Vec<DrillOption>,
    pub is_retry: bool,
    /// Asked and scored, but logged with `srs_counted = 0` because the card was not due.
    #[serde(default)]
    pub practice: bool,
    #[serde(default)]
    pub cloze_translation: Option<String>,
    #[serde(default)]
    pub grammar_tip: Option<String>,
    #[serde(default)]
    pub allow_typing: bool,
    /// Guids of new cards to show an introduction for before this question (never logged).
    #[serde(default)]
    pub intro_before: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SessionState {
    pub session_id: String,
    pub kind: SessionKind,
    pub started_at: i64,
    pub questions: Vec<DrillQuestion>,
    pub current_index: usize,
    pub correct_count: u32,
    pub wrong_guids: Vec<String>,
    pub finished: bool,
    /// The current question already has a review event; a resumed session must move past it.
    #[serde(default)]
    pub answered: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HomeSummary {
    pub due_count: usize,
    pub new_remaining: usize,
    pub mastered_count: usize,
    pub learning_count: usize,
    pub total_cards: usize,
    pub leech_count: usize,
}

/// Groups by reference: copying a year of answers cost most of a progress refresh.
pub fn group_reviews_by_card(reviews: &[ReviewEvent]) -> HashMap<&str, Vec<&ReviewEvent>> {
    let mut map: HashMap<&str, Vec<&ReviewEvent>> = HashMap::new();
    for ev in reviews {
        map.entry(ev.card_guid.as_str()).or_default().push(ev);
    }
    map
}

/// Extracts at most 2 clean primary readings (1st Kun + 1st On) from a Kanji card's
/// `reading_kana` string (e.g. `"ひと-、ひと.つ · イチ、イツ"` -> `["ひとつ", "イチ"]`)
/// so Android TTS speaks them clearly with a pause instead of one rapid string (v0.8.1).
pub fn extract_kanji_tts_readings(reading_kana: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for group in reading_kana.split('·') {
        let candidates: Vec<&str> = group
            .split(['、', ',', '/'])
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .collect();
        if candidates.is_empty() {
            continue;
        }
        // Prefer a complete word form without trailing/leading hyphen (e.g. "ひと.つ" over "ひと-")
        let chosen = candidates
            .iter()
            .copied()
            .find(|s| !s.starts_with('-') && !s.ends_with('-'))
            .unwrap_or(candidates[0]);
        let clean: String = chosen.chars().filter(|&c| c != '.' && c != '-').collect();
        let clean = clean.trim().to_string();
        if !clean.is_empty() && !out.contains(&clean) {
            out.push(clean);
        }
        if out.len() >= 2 {
            break;
        }
    }
    out
}

/// Returns true when a card was explicitly marked known (`mark_known`) and is permanently
/// excluded from all drills until `unmark_known` or `reset_due` (v0.8.2).
pub fn is_known_suspended(st: &CardState) -> bool {
    st.mastered && st.due_at.is_none()
}

/// Removes upcoming questions (`index >= current_index`) whose `card_guid` is in `known_guids`.
/// Returns `true` if the session still has remaining questions, or `false` if it should be closed.
pub fn prune_session_known_cards(
    session: &mut SessionState,
    known_guids: &HashSet<String>,
) -> bool {
    if known_guids.is_empty() {
        return session.current_index < session.questions.len() && !session.finished;
    }
    let cur = session.current_index.min(session.questions.len());
    let mut kept = Vec::with_capacity(session.questions.len());
    kept.extend_from_slice(&session.questions[..cur]);
    for q in session.questions[cur..].iter() {
        if !known_guids.contains(&q.card_guid) {
            kept.push(q.clone());
        }
    }
    // Pruning the answered question puts a fresh one at `current_index`.
    if session
        .questions
        .get(cur)
        .is_some_and(|q| known_guids.contains(&q.card_guid))
    {
        session.answered = false;
    }
    session.questions = kept;
    if session.current_index >= session.questions.len() {
        session.finished = true;
        false
    } else {
        true
    }
}

/// Counts how many distinct cards had their first `srs_counted=1` review today (local day),
/// excluding manual `mark_known` / `unmark_known` / `reset_due` actions so marking known
/// cards never exhausts the daily new-card quota (v0.8.2).
pub fn new_cards_learned_today(
    reviews: &[ReviewEvent],
    now_ms: i64,
    tz_offset_minutes: i32,
) -> usize {
    introduced_today(reviews, now_ms, tz_offset_minutes).len()
}

/// Cards behind `new_cards_learned_today`.
fn introduced_today(reviews: &[ReviewEvent], now_ms: i64, tz_offset_minutes: i32) -> HashSet<&str> {
    let today = study_day_index(now_ms, tz_offset_minutes);
    let mut first_ts: HashMap<&str, i64> = HashMap::new();
    for ev in reviews {
        if ev.srs_counted != 1
            || is_virtual_guid(&ev.card_guid)
            || matches!(
                ev.qtype.as_str(),
                "mark_known" | "unmark_known" | "reset_due"
            )
        {
            continue;
        }
        first_ts
            .entry(ev.card_guid.as_str())
            .and_modify(|t| {
                if ev.ts < *t {
                    *t = ev.ts;
                }
            })
            .or_insert(ev.ts);
    }
    first_ts
        .into_iter()
        .filter(|&(_, ts)| study_day_index(ts, tz_offset_minutes) == today)
        .map(|(guid, _)| guid)
        .collect()
}

/// New kanji that look like one met today, or like one ahead of them in the queue, move to the back,
/// so a pair is only learned on the same day when nothing else is left (REDESIGN.md F3).
fn spread_look_alikes<'a>(
    new_cards: Vec<&'a Card>,
    all_cards: &'a [Card],
    today: &HashSet<&str>,
) -> Vec<&'a Card> {
    let mut taken: Vec<&Card> = all_cards
        .iter()
        .filter(|c| c.kind == Kind::Kanji && today.contains(c.guid.as_str()))
        .collect();
    let (mut first, mut later) = (Vec::with_capacity(new_cards.len()), Vec::new());
    for card in new_cards {
        if card.kind != Kind::Kanji {
            first.push(card);
        } else if taken
            .iter()
            .any(|t| looks_like(card, t) || looks_like(t, card))
        {
            later.push(card);
        } else {
            taken.push(card);
            first.push(card);
        }
    }
    first.extend(later);
    first
}

/// Once both kanji of a look-alike pair are mastered, each is asked with the other among the choices
/// (REDESIGN.md F3).
fn contrast_look_alike(
    q: &mut DrillQuestion,
    card: &Card,
    all_cards: &[Card],
    by_card: &HashMap<&str, Vec<&ReviewEvent>>,
    now_ms: i64,
    mode: SrsMode,
    prng: &mut Prng,
) {
    let mastered = |c: &Card| {
        let evs = by_card
            .get(c.guid.as_str())
            .map(Vec::as_slice)
            .unwrap_or(&[]);
        // Only stage and mastery are read, so the day boundary does not matter.
        derive_state_with_mode(evs, now_ms, mode, 0).mastered
    };
    if card.kind != Kind::Kanji || !mastered(card) {
        return;
    }
    if let Some(partner) = all_cards
        .iter()
        .find(|c| looks_like(card, c) && mastered(c))
    {
        offer_partner(q, card, partner, prng);
    }
}

/// Puts `partner`'s answer into one of the wrong choices.
fn offer_partner(q: &mut DrillQuestion, card: &Card, partner: &Card, prng: &mut Prng) {
    if let Some(label) = same_field(partner, card, &q.answer)
        && label != q.answer
        && !q.options.iter().any(|o| o.label == label)
    {
        let wrong: Vec<usize> = (0..q.options.len())
            .filter(|&i| !q.options[i].is_correct)
            .collect();
        if !wrong.is_empty() {
            let slot = wrong[(prng.next_u64() % wrong.len() as u64) as usize];
            q.options[slot].label = label.to_string();
        }
    }
}

/// Returns true if the user completed at least 1 real drill question today
/// (SRS or Free Practice), excluding manual `mark_known` / `unmark_known` / `reset_due` actions (v0.8.0).
pub fn has_studied_today(reviews: &[ReviewEvent], now_ms: i64, tz_offset_minutes: i32) -> bool {
    let today = study_day_index(now_ms, tz_offset_minutes);
    reviews
        .iter()
        .any(|ev| is_practice(ev) && study_day_index(ev.ts, tz_offset_minutes) == today)
}

pub fn compute_home_summary(
    cards: &[Card],
    reviews: &[ReviewEvent],
    kind: SessionKind,
    now_ms: i64,
    config: &DrillConfig,
) -> HomeSummary {
    let by_card = group_reviews_by_card(reviews);
    let mut due_count = 0_usize;
    let mut total_new_available = 0_usize;
    let mut mastered_count = 0_usize;
    let mut learning_count = 0_usize;
    let mut leech_count = 0_usize;
    let mut total_cards = 0_usize;

    for card in cards {
        if !kind.matches(card.kind) {
            continue;
        }
        total_cards += 1;
        let evs = by_card
            .get(card.guid.as_str())
            .map(Vec::as_slice)
            .unwrap_or(&[]);
        let st = derive_state_with_mode(evs, now_ms, config.srs_mode, config.tz_offset_minutes);
        if st.is_due {
            due_count += 1;
        }
        if st.is_new {
            total_new_available += 1;
        }
        if st.mastered {
            mastered_count += 1;
        } else if st.stage > 0 {
            learning_count += 1;
        }
        if st.is_leech {
            leech_count += 1;
        }
    }

    let learned_today = new_cards_learned_today(reviews, now_ms, config.tz_offset_minutes);
    let quota_left = config
        .new_per_day
        .saturating_add(config.extra_new_today)
        .saturating_sub(learned_today);
    let new_remaining = quota_left.min(total_new_available);

    HomeSummary {
        due_count,
        new_remaining,
        mastered_count,
        learning_count,
        total_cards,
        leech_count,
    }
}

/// Builds a deterministic drill session (SPEC.md §8.2–8.3).
/// Returns `None` if there are no due cards and no remaining new quota.
pub fn build_session(
    cards: &[Card],
    reviews: &[ReviewEvent],
    kind: SessionKind,
    now_ms: i64,
    config: &DrillConfig,
    seed: u64,
    session_id: String,
) -> Option<SessionState> {
    let by_card = group_reviews_by_card(reviews);
    let mut due_cards: Vec<(&Card, CardState)> = Vec::new();
    let mut new_cards: Vec<&Card> = Vec::new();

    for card in cards {
        if !kind.matches(card.kind) {
            continue;
        }
        let evs = by_card
            .get(card.guid.as_str())
            .map(Vec::as_slice)
            .unwrap_or(&[]);
        let st = derive_state_with_mode(evs, now_ms, config.srs_mode, config.tz_offset_minutes);
        if st.is_due {
            due_cards.push((card, st));
        } else if st.is_new {
            new_cards.push(card);
        }
    }

    // Oldest due first; stable tie-break by guid
    due_cards.sort_by(|a, b| {
        a.1.due_at
            .cmp(&b.1.due_at)
            .then_with(|| a.0.guid.cmp(&b.0.guid))
    });

    // Respect physical card deck_order (D-018) for new Kanji cards
    if kind == SessionKind::Kanji {
        new_cards.sort_by(|a, b| {
            a.deck_order
                .unwrap_or(u32::MAX)
                .cmp(&b.deck_order.unwrap_or(u32::MAX))
                .then_with(|| a.guid.cmp(&b.guid))
        });
    }

    let learned_today = new_cards_learned_today(reviews, now_ms, config.tz_offset_minutes);
    let new_quota = config
        .new_per_day
        .saturating_add(config.extra_new_today)
        .saturating_sub(learned_today);

    let mut selected: Vec<&Card> = Vec::with_capacity(config.session_size);
    let mut selected_guids: HashSet<&str> = HashSet::new();
    for (card, _) in due_cards {
        if selected.len() >= config.session_size {
            break;
        }
        if selected_guids.insert(card.guid.as_str()) {
            selected.push(card);
        }
    }

    // Soft Smart Pairing in Mixed mode (D-017): if selected Kanji have related_kotoba
    // waiting in new_cards, prioritize pairing them gently within the new quota.
    if kind == SessionKind::Mixed {
        let mut preferred_kotoba: HashSet<&str> = HashSet::new();
        for c in &selected {
            if c.kind == Kind::Kanji {
                for rk in &c.related_kotoba {
                    preferred_kotoba.insert(rk.as_str());
                }
            }
        }
        if !preferred_kotoba.is_empty() {
            new_cards.sort_by_key(|c| {
                if preferred_kotoba.contains(c.guid.as_str()) {
                    0_u8
                } else {
                    1_u8
                }
            });
        }
    }

    let met = introduced_today(reviews, now_ms, config.tz_offset_minutes);
    let mut new_cards = spread_look_alikes(new_cards, cards, &met);
    // Finish the easier level first: the card data lists N4 kanji before N5 words.
    new_cards.sort_by_key(|c| std::cmp::Reverse(level_rank(&c.jlpt_display)));
    for card in new_cards.into_iter().take(new_quota) {
        if selected.len() >= config.session_size {
            break;
        }
        if selected_guids.insert(card.guid.as_str()) {
            selected.push(card);
        }
    }

    if selected.is_empty() {
        return None;
    }

    let mut prng = Prng::new(seed);
    let mut questions = Vec::with_capacity(selected.len());
    let mut fresh = Vec::new();
    for card in selected {
        let evs = by_card
            .get(card.guid.as_str())
            .map(Vec::as_slice)
            .unwrap_or(&[]);
        let st = derive_state_with_mode(evs, now_ms, config.srs_mode, config.tz_offset_minutes);
        if let Some(mut q) =
            build_question_for_stage(card, cards, st.stage, config.typing_mode, &mut prng)
        {
            contrast_look_alike(
                &mut q,
                card,
                cards,
                &by_card,
                now_ms,
                config.srs_mode,
                &mut prng,
            );
            if st.is_new {
                fresh.push(q);
            } else {
                questions.push(q);
            }
        }
    }
    interleave_new_cards(&mut questions, fresh);

    if questions.is_empty() {
        return None;
    }

    Some(SessionState {
        session_id,
        kind,
        started_at: now_ms,
        questions,
        current_index: 0,
        correct_count: 0,
        wrong_guids: Vec::new(),
        finished: false,
        answered: false,
    })
}

/// Spreads new-card questions through the session instead of leaving them at the end, and attaches
/// each card's introduction to a question 2 to 4 places before its test (or to the first question).
fn interleave_new_cards(questions: &mut Vec<DrillQuestion>, fresh: Vec<DrillQuestion>) {
    let mut tests = Vec::with_capacity(fresh.len());
    for (k, q) in fresh.into_iter().enumerate() {
        let at = (3 + 2 * k).min(questions.len());
        // Earlier tests at or after `at` move one place later.
        for t in tests.iter_mut().filter(|t: &&mut usize| **t >= at) {
            *t += 1;
        }
        tests.push(at);
        questions.insert(at, q);
    }
    for (k, test_at) in tests.into_iter().enumerate() {
        let host = test_at.saturating_sub(2 + k % 3);
        let guid = questions[test_at].card_guid.clone();
        questions[host].intro_before.push(guid);
    }
}

fn pick_qtype(card: &Card, prng: &mut Prng) -> QType {
    match card.kind {
        Kind::Kana => {
            if card.is_kana_ambiguous_target() || prng.gen_range(2) == 0 {
                QType::KanaToRomaji
            } else {
                QType::RomajiToKana
            }
        }
        Kind::Kanji => {
            if !card.related_kotoba.is_empty() {
                match prng.gen_range(3) {
                    0 => QType::KanjiToMeaning,
                    1 => QType::MeaningToKanji,
                    _ => QType::KanjiInWordReading,
                }
            } else {
                match prng.gen_range(2) {
                    0 => QType::KanjiToMeaning,
                    _ => QType::MeaningToKanji,
                }
            }
        }
        Kind::Kotoba => match prng.gen_range(2) {
            0 => QType::TermToMeaning,
            _ => QType::MeaningToTerm,
        },
    }
}

fn option_label(card: &Card, qtype: QType) -> String {
    match qtype {
        QType::KanaToRomaji => card.reading_romaji.clone(),
        QType::RomajiToKana
        | QType::MeaningToKanji
        | QType::MeaningToTerm
        | QType::ClozeSentence => card.term.clone(),
        QType::KanjiToMeaning | QType::TermToMeaning | QType::Listening => {
            card.display_meaning().to_string()
        }
        QType::KanjiToReading | QType::KanjiInWordReading | QType::TermToReading => {
            card.reading_kana.clone()
        }
        QType::MarkKnown
        | QType::UnmarkKnown
        | QType::ParticleCloze
        | QType::Conjugation
        | QType::GrammarCloze => card.term.clone(),
    }
}

fn can_build_cloze(card: &Card) -> bool {
    if card.kind != Kind::Kotoba || card.term.trim().is_empty() {
        return false;
    }
    let Some(ref ex) = card.example_jp else {
        return false;
    };
    let plain = strip_furigana(ex);
    plain.contains(card.term.as_str())
}

fn supports_typing(qtype: QType) -> bool {
    matches!(
        qtype,
        QType::KanjiToReading | QType::KanjiInWordReading | QType::TermToReading
    )
}

fn build_question(target: &Card, all_cards: &[Card], prng: &mut Prng) -> Option<DrillQuestion> {
    build_question_for_stage(target, all_cards, 0, false, prng)
}

/// The field of `card` that a question about `target` with this `answer` is asking for.
fn same_field<'a>(card: &'a Card, target: &Card, answer: &str) -> Option<&'a str> {
    if answer == target.term {
        Some(&card.term)
    } else if answer == target.display_meaning() {
        Some(card.display_meaning())
    } else if answer == target.reading_kana {
        Some(&card.reading_kana)
    } else if answer == target.reading_romaji {
        Some(&card.reading_romaji)
    } else {
        None
    }
}

fn is_katakana(term: &str) -> bool {
    term.chars()
        .next()
        .is_some_and(|c| ('\u{30a0}'..='\u{30ff}').contains(&c))
}

/// The card the user mistook `target` for, given the wrong option they picked.
pub fn find_confused_card<'a>(
    cards: &'a [Card],
    target_guid: &str,
    answer: &str,
    chosen_label: &str,
) -> Option<&'a Card> {
    let target = cards.iter().find(|c| c.guid == target_guid)?;
    let matches = |c: &&Card| {
        c.kind == target.kind
            && c.guid != target.guid
            && same_field(c, target, answer) == Some(chosen_label)
    };
    // Hiragana and katakana share romaji, so prefer the script of the target.
    cards
        .iter()
        .filter(matches)
        .find(|c| is_katakana(&c.term) == is_katakana(&target.term))
        .or_else(|| cards.iter().find(matches))
}

/// Free practice over mistaken pairs: both cards back to back, each offering the other as an option.
pub fn build_confused_pairs_session(
    cards: &[Card],
    pairs: &[(String, String)],
    now_ms: i64,
    session_size: usize,
    seed: u64,
    session_id: String,
) -> Option<SessionState> {
    let mut prng = Prng::new(seed);
    let mut order: Vec<&(String, String)> = pairs.iter().collect();
    prng.shuffle(&mut order);
    let mut seen: HashSet<&str> = HashSet::new();
    let mut questions = Vec::new();
    for (a, b) in order {
        if questions.len() + 2 > session_size.max(2) {
            break;
        }
        let find = |g: &str| cards.iter().find(|c| c.guid == g);
        let (Some(first), Some(second)) = (find(a), find(b)) else {
            continue;
        };
        if seen.contains(a.as_str()) || seen.contains(b.as_str()) {
            continue;
        }
        seen.insert(a);
        seen.insert(b);
        for (card, partner) in [(first, second), (second, first)] {
            let Some(mut q) = build_question(card, cards, &mut prng) else {
                continue;
            };
            offer_partner(&mut q, card, partner, &mut prng);
            q.is_retry = true; // practice only: srs_counted = 0
            q.allow_typing = false;
            questions.push(q);
        }
    }
    (!questions.is_empty()).then(|| SessionState {
        session_id,
        kind: SessionKind::Mixed,
        started_at: now_ms,
        questions,
        current_index: 0,
        correct_count: 0,
        wrong_guids: Vec::new(),
        finished: false,
        answered: false,
    })
}

fn build_particle_question_from_item(
    card_guid: String,
    item: &ParticleItem,
    is_retry: bool,
    prng: &mut Prng,
) -> Option<DrillQuestion> {
    let answer = item.particle.trim().to_string();
    if answer.is_empty() {
        return None;
    }
    let mut seen = HashSet::new();
    seen.insert(answer.clone());
    let mut options = vec![DrillOption {
        label: answer.clone(),
        is_correct: true,
    }];
    for d in &item.distractors {
        let lbl = d.trim().to_string();
        if !lbl.is_empty() && seen.insert(lbl.clone()) {
            options.push(DrillOption {
                label: lbl,
                is_correct: false,
            });
        }
    }
    for fallback in ["を", "に", "で", "と", "の", "も", "か"] {
        if options.len() >= 4 {
            break;
        }
        // Never pair へ and に together
        if (answer == "へ" && fallback == "に") || (answer == "に" && fallback == "へ") {
            continue;
        }
        if seen.insert(fallback.to_string()) {
            options.push(DrillOption {
                label: fallback.to_string(),
                is_correct: false,
            });
        }
    }
    if options.len() < 4 {
        return None;
    }
    options.truncate(4);
    prng.shuffle(&mut options);
    Some(DrillQuestion {
        card_guid,
        qtype: QType::ParticleCloze,
        prompt: item.sentence_furigana.clone(),
        prompt_sub: "Pilih partikel yang tepat".to_string(),
        answer,
        options,
        is_retry,
        practice: false,
        cloze_translation: (!item.translation_id.is_empty()).then(|| item.translation_id.clone()),
        grammar_tip: (!item.tip_id.is_empty()).then(|| item.tip_id.clone()),
        allow_typing: false,
        intro_before: Vec::new(),
    })
}

fn build_question_for_stage(
    target: &Card,
    all_cards: &[Card],
    stage: u8,
    typing_mode: bool,
    prng: &mut Prng,
) -> Option<DrillQuestion> {
    // Stage 2+ Kotoba: ~25% chance to test contextual N5 particle cloze when unambiguous (v0.9.0)
    if stage >= 2
        && target.kind == Kind::Kotoba
        && prng.gen_range(4) == 0
        && let Some(ref ex_jp) = target.example_jp
        && let Some(p_item) = try_extract_unambiguous_particle_cloze(
            &target.guid,
            ex_jp,
            target.example_id.as_deref(),
        )
        && let Some(pq) =
            build_particle_question_from_item(target.guid.clone(), &p_item, false, prng)
    {
        return Some(pq);
    }

    let qtype = if stage >= 2 && can_build_cloze(target) && prng.gen_range(2) == 0 {
        QType::ClozeSentence
    } else if stage >= 2
        && typing_mode
        && target.kind == Kind::Kotoba
        && !target.reading_kana.is_empty()
        && prng.gen_range(2) == 0
    {
        QType::TermToReading
    } else {
        pick_qtype(target, prng)
    };
    let mut q = build_question_with_qtype(target, all_cards, qtype, prng, None)?;
    if stage >= 2 && typing_mode && supports_typing(q.qtype) {
        q.allow_typing = true;
    }
    Some(q)
}

fn flipped_qtype(card: &Card, prev: QType) -> QType {
    match prev {
        QType::KanaToRomaji if !card.is_kana_ambiguous_target() => QType::RomajiToKana,
        QType::RomajiToKana => QType::KanaToRomaji,
        QType::TermToMeaning => QType::MeaningToTerm,
        QType::MeaningToTerm => QType::TermToMeaning,
        QType::KanjiToMeaning => QType::MeaningToKanji,
        QType::MeaningToKanji => QType::KanjiToMeaning,
        other => other,
    }
}

pub(crate) fn kanji_radical(card: &Card) -> Option<&str> {
    card.tags.iter().find_map(|t| t.strip_prefix("radical:"))
}

pub(crate) fn kanji_strokes(card: &Card) -> Option<i32> {
    card.tags
        .iter()
        .find_map(|t| t.strip_prefix("strokes:")?.parse::<i32>().ok())
}

/// True when `c` would also be a right answer to a `qtype` question about `target`
/// (青 and 青い are both "biru"), so it must not be offered as a distractor.
fn shares_prompt(c: &Card, target: &Card, qtype: QType) -> bool {
    match qtype {
        QType::MeaningToKanji | QType::MeaningToTerm | QType::ClozeSentence => {
            c.display_meaning() == target.display_meaning()
        }
        QType::KanjiToMeaning
        | QType::TermToMeaning
        | QType::KanjiToReading
        | QType::TermToReading => c.term == target.term,
        QType::Listening => c.term == target.term || c.reading_kana == target.reading_kana,
        _ => false,
    }
}

fn build_question_with_qtype(
    target: &Card,
    all_cards: &[Card],
    qtype: QType,
    prng: &mut Prng,
    avoid_correct_index: Option<usize>,
) -> Option<DrillQuestion> {
    // D-017: Kanji-in-Word Reading uses a real linked kotoba word as prompt
    if qtype == QType::KanjiInWordReading {
        let linked: Vec<&Card> = target
            .related_kotoba
            .iter()
            .filter_map(|g| all_cards.iter().find(|c| c.guid == *g))
            .collect();
        if !linked.is_empty() {
            let word_card = linked[prng.gen_range(linked.len())];
            let answer = word_card.reading_kana.clone();
            let prompt = word_card.term.clone();
            let prompt_sub = format!("Kanji {} dalam kata · Pilih bacaan", target.term);

            let mut tier1: Vec<&Card> = Vec::new();
            let mut tier2: Vec<&Card> = Vec::new();
            for c in all_cards {
                // Same written word, other reading (明日 あした/あす): also a right answer.
                if c.guid == word_card.guid || c.kind != Kind::Kotoba || c.term == word_card.term {
                    continue;
                }
                if c.jlpt_display == word_card.jlpt_display {
                    tier1.push(c);
                } else {
                    tier2.push(c);
                }
            }
            prng.shuffle(&mut tier1);
            prng.shuffle(&mut tier2);

            let mut seen_labels: HashSet<String> = HashSet::new();
            seen_labels.insert(answer.clone());
            let mut options = vec![DrillOption {
                label: answer.clone(),
                is_correct: true,
            }];
            for cand in tier1.into_iter().chain(tier2) {
                if options.len() >= 4 {
                    break;
                }
                let lbl = cand.reading_kana.clone();
                if lbl.is_empty() || seen_labels.contains(&lbl) {
                    continue;
                }
                seen_labels.insert(lbl.clone());
                options.push(DrillOption {
                    label: lbl,
                    is_correct: false,
                });
            }
            if options.len() == 4 {
                prng.shuffle(&mut options);
                if let Some(prev_idx) = avoid_correct_index
                    && let Some(cur_idx) = options.iter().position(|o| o.is_correct)
                    && cur_idx == prev_idx
                {
                    let swap_idx =
                        (cur_idx + 1 + prng.gen_range(options.len() - 1)) % options.len();
                    options.swap(cur_idx, swap_idx);
                }
                return Some(DrillQuestion {
                    card_guid: target.guid.clone(),
                    qtype,
                    prompt,
                    prompt_sub,
                    answer,
                    options,
                    is_retry: false,
                    practice: false,
                    cloze_translation: None,
                    grammar_tip: None,
                    allow_typing: false,
                    intro_before: Vec::new(),
                });
            }
        }
        // Fallback if no linked kotoba available
        return build_question_with_qtype(
            target,
            all_cards,
            QType::KanjiToMeaning,
            prng,
            avoid_correct_index,
        );
    }

    let answer = option_label(target, qtype);

    let (prompt, prompt_sub) = match qtype {
        QType::KanaToRomaji => (
            target.term.clone(),
            match target.kana_script_tag() {
                Some("hiragana") => "Hiragana · Pilih romaji".to_string(),
                Some("katakana") => "Katakana · Pilih romaji".to_string(),
                _ => "Kana · Pilih romaji".to_string(),
            },
        ),
        QType::RomajiToKana => (
            target.reading_romaji.clone(),
            match target.kana_script_tag() {
                Some("hiragana") => "Pilih huruf Hiragana".to_string(),
                Some("katakana") => "Pilih huruf Katakana".to_string(),
                _ => "Pilih huruf Kana".to_string(),
            },
        ),
        QType::KanjiToMeaning | QType::TermToMeaning => {
            (target.term.clone(), "Pilih arti yang tepat".to_string())
        }
        QType::MeaningToKanji | QType::MeaningToTerm => (
            target.display_meaning().to_string(),
            "Pilih kata/kanji yang tepat".to_string(),
        ),
        QType::KanjiToReading | QType::KanjiInWordReading | QType::TermToReading => {
            (target.term.clone(), "Pilih bacaan yang tepat".to_string())
        }
        QType::ClozeSentence => {
            let ex = target.example_jp.as_deref().unwrap_or_default();
            let blanked = blank_term_preserving_furigana(ex, target.term.as_str());
            (blanked, "Lengkapi kalimat berikut".to_string())
        }
        QType::Listening => (
            if !target.reading_kana.is_empty() {
                target.reading_kana.clone()
            } else {
                target.term.clone()
            },
            "Dengarkan suara · Pilih arti yang tepat".to_string(),
        ),
        QType::MarkKnown
        | QType::UnmarkKnown
        | QType::ParticleCloze
        | QType::Conjugation
        | QType::GrammarCloze => return None,
    };

    // Candidate distractors: same kind, prefer same script/group (kana) or same JLPT level
    let mut tier1: Vec<&Card> = Vec::new();
    let mut tier2: Vec<&Card> = Vec::new();
    let mut tier3: Vec<&Card> = Vec::new();

    for c in all_cards {
        if c.guid == target.guid || c.kind != target.kind || shares_prompt(c, target, qtype) {
            continue;
        }
        if qtype == QType::RomajiToKana && c.is_kana_ambiguous_target() {
            continue;
        }
        if target.kind == Kind::Kana {
            let same_script = c.kana_script_tag() == target.kana_script_tag();
            let same_group = c.kana_group_tag() == target.kana_group_tag();
            if same_script && same_group {
                tier1.push(c);
            } else if same_script {
                tier2.push(c);
            } else {
                tier3.push(c);
            }
        } else if target.kind == Kind::Kanji {
            // D-021 Smart Kanji Distractors: prioritize same radical or similar stroke count (±2)
            let same_rad =
                kanji_radical(target).is_some() && kanji_radical(c) == kanji_radical(target);
            let near_strokes = match (kanji_strokes(target), kanji_strokes(c)) {
                (Some(a), Some(b)) => (a - b).abs() <= 2,
                _ => false,
            };
            let same_lv = c.jlpt_display == target.jlpt_display;
            if (same_rad || near_strokes) && same_lv {
                tier1.push(c);
            } else if same_lv || near_strokes {
                tier2.push(c);
            } else {
                tier3.push(c);
            }
        } else if c.jlpt_display == target.jlpt_display {
            tier1.push(c);
        } else {
            tier2.push(c);
        }
    }

    prng.shuffle(&mut tier1);
    prng.shuffle(&mut tier2);
    prng.shuffle(&mut tier3);

    let mut seen_labels: HashSet<String> = HashSet::new();
    seen_labels.insert(answer.clone());

    let mut options = vec![DrillOption {
        label: answer.clone(),
        is_correct: true,
    }];

    for cand in tier1.into_iter().chain(tier2).chain(tier3) {
        if options.len() >= 4 {
            break;
        }
        let lbl = option_label(cand, qtype);
        if lbl.is_empty() || seen_labels.contains(&lbl) {
            continue;
        }
        seen_labels.insert(lbl.clone());
        options.push(DrillOption {
            label: lbl,
            is_correct: false,
        });
    }

    if options.len() < 4 {
        return None;
    }

    prng.shuffle(&mut options);

    // Guarantee the correct answer moves to a DIFFERENT index on retry
    if let Some(prev_idx) = avoid_correct_index
        && let Some(cur_idx) = options.iter().position(|o| o.is_correct)
        && cur_idx == prev_idx
    {
        let swap_idx = (cur_idx + 1 + prng.gen_range(options.len() - 1)) % options.len();
        options.swap(cur_idx, swap_idx);
    }

    let cloze_translation = if qtype == QType::ClozeSentence {
        target.example_id.clone()
    } else {
        None
    };

    Some(DrillQuestion {
        card_guid: target.guid.clone(),
        qtype,
        prompt,
        prompt_sub,
        answer,
        options,
        is_retry: false,
        practice: false,
        cloze_translation,
        grammar_tip: None,
        allow_typing: false,
        intro_before: Vec::new(),
    })
}

/// Evaluates a typed Romaji/Hiragana answer for a `DrillQuestion` with `allow_typing == true`.
/// Uses the same SRS event & single-retry rules as `submit_answer`.
pub fn submit_typed_answer(
    session: &mut SessionState,
    user_input: &str,
    now_ms: i64,
    all_cards: &[Card],
    retry_seed: u64,
) -> Option<(bool, ReviewEvent)> {
    if session.answered {
        return None;
    }
    let q = session.questions.get(session.current_index)?.clone();
    // じゃない and ではない are the same negative.
    let is_correct = check_reading_answer(user_input, &q.answer)
        || typed_card_romaji(user_input, &q.answer, all_cards)
        || (q.qtype == QType::Conjugation
            && q.answer.ends_with("じゃない")
            && check_reading_answer(user_input, &q.answer.replace("じゃない", "ではない")));
    let prev_correct_idx = q.options.iter().position(|o| o.is_correct);
    let srs_counted = u8::from(!q.is_retry && !q.practice);
    let event = ReviewEvent {
        card_guid: q.card_guid.clone(),
        ts: now_ms,
        correct: u8::from(is_correct),
        qtype: q.qtype.as_str().to_string(),
        hinted: 0,
        srs_counted,
        session_id: session.session_id.clone(),
    };

    if is_correct {
        if !q.is_retry {
            session.correct_count += 1;
        }
    } else {
        if !session.wrong_guids.contains(&q.card_guid) {
            session.wrong_guids.push(q.card_guid.clone());
        }
    }
    if !is_correct && !q.is_retry {
        let mut prng =
            Prng::new(retry_seed ^ (session.questions.len() as u64).wrapping_mul(0x9E37));
        let mut retry_q = all_cards
            .iter()
            .find(|c| c.guid == q.card_guid)
            .and_then(|target| {
                let next_qtype = flipped_qtype(target, q.qtype);
                build_question_with_qtype(
                    target,
                    all_cards,
                    next_qtype,
                    &mut prng,
                    prev_correct_idx,
                )
            })
            .unwrap_or_else(|| q.clone());
        retry_q.is_retry = true;
        retry_q.allow_typing = false; // Retry drops to MCQ for quick reinforcement
        session.questions.push(retry_q);
    }

    session.answered = true;
    Some((is_correct, event))
}

/// The card's own romaji also counts: the converter follows IME rules, so "onna" becomes おんあ,
/// "koohii" misses the ー in コーヒー, and "konnichiwa" misses the は in こんにちは.
fn typed_card_romaji(input: &str, answer: &str, cards: &[Card]) -> bool {
    let key = |s: &str| -> String {
        s.chars()
            .filter(char::is_ascii_alphabetic)
            .map(|c| c.to_ascii_lowercase())
            .collect()
    };
    let typed = key(input);
    input.is_ascii()
        && !typed.is_empty()
        && cards.iter().any(|c| {
            c.kind != Kind::Kanji && c.reading_kana == answer && key(&c.reading_romaji) == typed
        })
}

/// Applies the user's answer to the current question, returns `(is_correct, ReviewEvent)`.
/// Wrong first-attempt answers schedule a single retry at the end of the session (`srs_counted = 0`)
/// with freshly shuffled distractors, a guaranteed DIFFERENT correct option position, and flipped
/// question direction when valid.
pub fn submit_answer(
    session: &mut SessionState,
    option_index: usize,
    now_ms: i64,
    all_cards: &[Card],
    retry_seed: u64,
) -> Option<(bool, ReviewEvent)> {
    submit_choice(session, Some(option_index), now_ms, all_cards, retry_seed)
}

/// "Saya belum tahu" (D-048): an ordinary wrong answer without picking an option, repeated later.
pub fn submit_unknown(
    session: &mut SessionState,
    now_ms: i64,
    all_cards: &[Card],
    retry_seed: u64,
) -> Option<(bool, ReviewEvent)> {
    submit_choice(session, None, now_ms, all_cards, retry_seed)
}

fn submit_choice(
    session: &mut SessionState,
    option_index: Option<usize>,
    now_ms: i64,
    all_cards: &[Card],
    retry_seed: u64,
) -> Option<(bool, ReviewEvent)> {
    if session.answered {
        return None;
    }
    let q = session.questions.get(session.current_index)?.clone();
    let is_correct = match option_index {
        Some(i) => q.options.get(i)?.is_correct,
        None => false,
    };
    let prev_correct_idx = q.options.iter().position(|o| o.is_correct);

    let srs_counted = u8::from(!q.is_retry && !q.practice);
    let event = ReviewEvent {
        card_guid: q.card_guid.clone(),
        ts: now_ms,
        correct: u8::from(is_correct),
        qtype: q.qtype.as_str().to_string(),
        hinted: 0,
        srs_counted,
        session_id: session.session_id.clone(),
    };

    if is_correct {
        if !q.is_retry {
            session.correct_count += 1;
        }
    } else {
        if !session.wrong_guids.contains(&q.card_guid) {
            session.wrong_guids.push(q.card_guid.clone());
        }
    }
    if !is_correct && !q.is_retry {
        let mut prng =
            Prng::new(retry_seed ^ (session.questions.len() as u64).wrapping_mul(0x9E37));
        let mut retry_q = all_cards
            .iter()
            .find(|c| c.guid == q.card_guid)
            .and_then(|target| {
                let next_qtype = flipped_qtype(target, q.qtype);
                build_question_with_qtype(
                    target,
                    all_cards,
                    next_qtype,
                    &mut prng,
                    prev_correct_idx,
                )
            })
            .unwrap_or_else(|| {
                let mut fallback = q.clone();
                prng.shuffle(&mut fallback.options);
                if let Some(prev) = prev_correct_idx
                    && let Some(cur) = fallback.options.iter().position(|o| o.is_correct)
                    && cur == prev
                {
                    let swap_idx = (cur + 1) % fallback.options.len();
                    fallback.options.swap(cur, swap_idx);
                }
                fallback
            });
        retry_q.is_retry = true;
        session.questions.push(retry_q);
    }

    session.answered = true;
    Some((is_correct, event))
}

/// Builds a quick retry session specifically for cards missed in the just-finished session.
pub fn build_missed_review_session(
    wrong_guids: &[String],
    asked: &[DrillQuestion],
    all_cards: &[Card],
    now_ms: i64,
    seed: u64,
    session_id: String,
) -> Option<SessionState> {
    let mut prng = Prng::new(seed);
    let mut order: Vec<&String> = wrong_guids.iter().collect();
    prng.shuffle(&mut order);
    let mut questions = Vec::with_capacity(order.len());
    for guid in order {
        let question = match all_cards.iter().find(|c| &c.guid == guid) {
            Some(card) => build_question(card, all_cards, &mut prng),
            None => question_for_guid(guid, all_cards, &mut prng).or_else(|| {
                // Particle items cannot be rebuilt from cards: ask the same one with new order.
                let mut again = asked.iter().find(|q| &q.card_guid == guid)?.clone();
                prng.shuffle(&mut again.options);
                Some(again)
            }),
        };
        if let Some(mut q) = question {
            q.is_retry = true;
            questions.push(q);
        }
    }
    if questions.is_empty() {
        return None;
    }
    Some(SessionState {
        session_id,
        kind: SessionKind::Mixed,
        started_at: now_ms,
        questions,
        current_index: 0,
        correct_count: 0,
        wrong_guids: Vec::new(),
        finished: false,
        answered: false,
    })
}

pub fn advance_session(session: &mut SessionState) {
    session.answered = false;
    if session.current_index + 1 < session.questions.len() {
        session.current_index += 1;
    } else {
        session.finished = true;
    }
}

/// Builds a Free Practice ("Latihan Bebas") session that does NOT affect SRS intervals.
/// Every question is marked `is_retry = true` so `submit_answer` records `srs_counted = 0`.
pub fn build_free_practice_session(
    cards: &[Card],
    reviews: &[ReviewEvent],
    kind: SessionKind,
    now_ms: i64,
    session_size: usize,
    seed: u64,
    session_id: String,
) -> Option<SessionState> {
    let by_card = group_reviews_by_card(reviews);
    let mut learned: Vec<&Card> = Vec::new();
    let mut others: Vec<&Card> = Vec::new();

    for card in cards {
        if !kind.matches(card.kind) {
            continue;
        }
        let evs = by_card
            .get(card.guid.as_str())
            .map(Vec::as_slice)
            .unwrap_or(&[]);
        // Only stage and mastery are read, so the day boundary does not matter.
        let st = derive_state_with_mode(evs, now_ms, SrsMode::Classic, 0);
        if is_known_suspended(&st) {
            continue;
        }
        if st.stage > 0 {
            learned.push(card);
        } else {
            others.push(card);
        }
    }

    let mut prng = Prng::new(seed);
    prng.shuffle(&mut learned);
    prng.shuffle(&mut others);

    let selected: Vec<&Card> = learned
        .into_iter()
        .chain(others)
        .take(session_size.max(1))
        .collect();

    if selected.is_empty() {
        return None;
    }

    let mut questions = Vec::with_capacity(selected.len());
    for card in selected {
        if let Some(mut q) = build_question(card, cards, &mut prng) {
            q.is_retry = true; // Ensures srs_counted = 0 (no SRS disruption)
            questions.push(q);
        }
    }

    if questions.is_empty() {
        return None;
    }

    Some(SessionState {
        session_id,
        kind,
        started_at: now_ms,
        questions,
        current_index: 0,
        correct_count: 0,
        wrong_guids: Vec::new(),
        finished: false,
        answered: false,
    })
}

/// Builds a focused drill session for all leech cards (`derive_state.is_leech`, D-020).
/// Days are counted in UTC; the app calls `build_leech_session_with_mode`.
pub fn build_leech_session(
    cards: &[Card],
    reviews: &[ReviewEvent],
    now_ms: i64,
    session_size: usize,
    seed: u64,
    session_id: String,
) -> Option<SessionState> {
    build_leech_session_with_mode(
        cards,
        reviews,
        now_ms,
        session_size,
        seed,
        session_id,
        SrsMode::Classic,
        0,
    )
}

/// Builds a focused drill session for all leech cards using the selected `SrsMode`.
#[allow(clippy::too_many_arguments)]
pub fn build_leech_session_with_mode(
    cards: &[Card],
    reviews: &[ReviewEvent],
    now_ms: i64,
    session_size: usize,
    seed: u64,
    session_id: String,
    srs_mode: SrsMode,
    tz_offset_minutes: i32,
) -> Option<SessionState> {
    let by_card = group_reviews_by_card(reviews);
    let mut leeches: Vec<(&Card, bool)> = cards
        .iter()
        .filter_map(|c| {
            let evs = by_card
                .get(c.guid.as_str())
                .map(Vec::as_slice)
                .unwrap_or(&[]);
            let st = derive_state_with_mode(evs, now_ms, srs_mode, tz_offset_minutes);
            st.is_leech.then_some((c, st.is_due))
        })
        .collect();

    if leeches.is_empty() {
        return None;
    }

    let mut prng = Prng::new(seed);
    prng.shuffle(&mut leeches);

    let mut questions = Vec::new();
    for (card, is_due) in leeches.into_iter().take(session_size.max(1)) {
        if let Some(mut q) = build_question(card, cards, &mut prng) {
            // Like D-045: a leech that is not due yet is practice, so repeats cannot master it in a day.
            q.practice = !is_due;
            questions.push(q);
        }
    }
    if questions.is_empty() {
        return None;
    }

    Some(SessionState {
        session_id,
        kind: SessionKind::Mixed,
        started_at: now_ms,
        questions,
        current_index: 0,
        correct_count: 0,
        wrong_guids: Vec::new(),
        finished: false,
        answered: false,
    })
}

/// Builds a 1-card practice session for "Latih Kartu Ini" from Card Detail.
pub fn build_single_card_session(
    target: &Card,
    all_cards: &[Card],
    now_ms: i64,
    seed: u64,
    session_id: String,
) -> Option<SessionState> {
    let mut prng = Prng::new(seed);
    let mut q = build_question(target, all_cards, &mut prng)?;
    q.is_retry = true; // Single-card quick practice does not disrupt SRS schedule
    Some(SessionState {
        session_id,
        kind: match target.kind {
            Kind::Kana => SessionKind::Kana,
            Kind::Kanji => SessionKind::Kanji,
            Kind::Kotoba => SessionKind::Kotoba,
        },
        started_at: now_ms,
        questions: vec![q],
        current_index: 0,
        correct_count: 0,
        wrong_guids: Vec::new(),
        finished: false,
        answered: false,
    })
}

/// Creates a `mark_known` event that jumps a card to MASTERED_STAGE (D-018).
pub fn make_mark_known_event(card_guid: String, now_ms: i64) -> ReviewEvent {
    ReviewEvent {
        card_guid,
        ts: now_ms,
        correct: 1,
        qtype: QType::MarkKnown.as_str().to_string(),
        hinted: 0,
        srs_counted: 1,
        session_id: format!("known_{now_ms}"),
    }
}

/// Creates an event-sourced `unmark_known` event that reverts a card back to Stage 0 (New)
/// without inflating `total_wrong` or breaking Backup JSON merge semantics (v0.7.0).
pub fn make_unmark_known_event(card_guid: String, now_ms: i64) -> ReviewEvent {
    ReviewEvent {
        card_guid,
        ts: now_ms,
        correct: 0,
        qtype: QType::UnmarkKnown.as_str().to_string(),
        hinted: 0,
        srs_counted: 1,
        session_id: format!("unmark_{now_ms}"),
    }
}

/// Creates a `reset_due` event so a card becomes immediately due for the next SRS drill
/// without inflating `total_wrong` or triggering leech status.
pub fn make_reset_due_event(card_guid: String, now_ms: i64) -> ReviewEvent {
    ReviewEvent {
        card_guid,
        ts: now_ms,
        correct: 0,
        qtype: "reset_due".to_string(),
        hinted: 0,
        srs_counted: 1,
        session_id: format!("reset_{now_ms}"),
    }
}

/// Builds a real SRS drill session scoped to `lesson_cards` (due first, then all new cards
/// in the lesson), while drawing rich distractors from `all_cards`. Days are counted in UTC.
pub fn build_lesson_srs_session(
    lesson_cards: &[Card],
    all_cards: &[Card],
    reviews: &[ReviewEvent],
    now_ms: i64,
    session_size: usize,
    seed: u64,
    session_id: String,
) -> Option<SessionState> {
    build_lesson_srs_session_with_mode(
        lesson_cards,
        all_cards,
        reviews,
        now_ms,
        session_size,
        seed,
        session_id,
        SrsMode::Classic,
        false,
        0,
    )
}

/// Builds a lesson-scoped SRS drill session honoring `srs_mode` and `typing_mode` (v0.6.0).
#[allow(clippy::too_many_arguments)]
pub fn build_lesson_srs_session_with_mode(
    lesson_cards: &[Card],
    all_cards: &[Card],
    reviews: &[ReviewEvent],
    now_ms: i64,
    session_size: usize,
    seed: u64,
    session_id: String,
    srs_mode: SrsMode,
    typing_mode: bool,
    tz_offset_minutes: i32,
) -> Option<SessionState> {
    let by_card = group_reviews_by_card(reviews);
    let mut due_cards: Vec<(&Card, CardState)> = Vec::new();
    let mut new_cards: Vec<&Card> = Vec::new();

    for card in lesson_cards {
        let evs = by_card
            .get(card.guid.as_str())
            .map(Vec::as_slice)
            .unwrap_or(&[]);
        let st = derive_state_with_mode(evs, now_ms, srs_mode, tz_offset_minutes);
        if st.is_due {
            due_cards.push((card, st));
        } else if st.is_new {
            new_cards.push(card);
        }
    }

    due_cards.sort_by_key(|(c, st)| (st.due_at.unwrap_or(0), c.guid.as_str()));

    let limit = session_size.max(1);
    let mut selected: Vec<&Card> = due_cards.into_iter().map(|(c, _)| c).take(limit).collect();
    if selected.len() < limit {
        let rem = limit - selected.len();
        selected.extend(new_cards.into_iter().take(rem));
    }

    if selected.is_empty() {
        return None;
    }

    let mut prng = Prng::new(seed);
    prng.shuffle(&mut selected);

    let distractor_pool = if all_cards.len() >= 4 {
        all_cards
    } else {
        lesson_cards
    };

    let mut questions = Vec::with_capacity(selected.len());
    for card in selected {
        let evs = by_card
            .get(card.guid.as_str())
            .map(Vec::as_slice)
            .unwrap_or(&[]);
        let stage = derive_state_with_mode(evs, now_ms, srs_mode, tz_offset_minutes).stage;
        if let Some(q) =
            build_question_for_stage(card, distractor_pool, stage, typing_mode, &mut prng)
        {
            questions.push(q);
        }
    }

    if questions.is_empty() {
        return None;
    }

    Some(SessionState {
        session_id,
        kind: SessionKind::Kotoba,
        started_at: now_ms,
        questions,
        current_index: 0,
        correct_count: 0,
        wrong_guids: Vec::new(),
        finished: false,
        answered: false,
    })
}

/// Builds an SRS drill session scoped to `subset_cards` (Kotoba lesson, Kana group,
/// or Kanji N5/N4/All filter). Only due cards and new cards within `daily_new` (minus the
/// cards already introduced today) move the schedule; the rest is practice (D-045, D-072).
///
/// Cards permanently marked known (`mastered && due_at.is_none()`) are ALWAYS excluded.
/// Priority order up to `session_size`:
/// 1. Due cards (oldest due first)
/// 2. New cards (respecting `deck_order` for Kanji)
/// 3. Learning cards (`!mastered && stage > 0`, lowest stage first)
/// 4. Drill-mastered cards (`mastered && due_at.is_some()`, only if 1–3 don't fill the session)
#[allow(clippy::too_many_arguments)]
pub fn build_subset_srs_session(
    subset_cards: &[Card],
    all_cards: &[Card],
    reviews: &[ReviewEvent],
    session_kind: SessionKind,
    now_ms: i64,
    session_size: usize,
    seed: u64,
    session_id: String,
    srs_mode: SrsMode,
    typing_mode: bool,
    tz_offset_minutes: i32,
    daily_new: usize,
) -> Option<SessionState> {
    if subset_cards.is_empty() {
        return None;
    }
    let by_card = group_reviews_by_card(reviews);
    let mut due_cards: Vec<(&Card, u8, i64)> = Vec::new();
    let mut new_cards: Vec<&Card> = Vec::new();
    let mut learning_cards: Vec<(&Card, u8)> = Vec::new();
    let mut drill_mastered_cards: Vec<(&Card, u8)> = Vec::new();

    for card in subset_cards {
        let evs = by_card
            .get(card.guid.as_str())
            .map(Vec::as_slice)
            .unwrap_or(&[]);
        let st = derive_state_with_mode(evs, now_ms, srs_mode, tz_offset_minutes);
        // Permanently skip cards explicitly marked known (`mark_known` -> mastered && due_at == None)
        if st.mastered && st.due_at.is_none() {
            continue;
        }
        if st.is_due {
            due_cards.push((card, st.stage, st.due_at.unwrap_or(0)));
        } else if st.is_new {
            new_cards.push(card);
        } else if !st.mastered {
            learning_cards.push((card, st.stage));
        } else {
            drill_mastered_cards.push((card, st.stage));
        }
    }

    due_cards.sort_by_key(|(c, _, due_at)| (*due_at, c.guid.as_str()));
    if session_kind == SessionKind::Kanji {
        new_cards.sort_by(|a, b| {
            a.deck_order
                .unwrap_or(u32::MAX)
                .cmp(&b.deck_order.unwrap_or(u32::MAX))
                .then_with(|| a.guid.cmp(&b.guid))
        });
    }
    learning_cards.sort_by_key(|(c, stage)| (*stage, c.guid.as_str()));

    let limit = session_size.max(1);
    // `(card, stage, practice)`: only due and new cards move the schedule (D-045).
    let mut selected: Vec<(&Card, u8, bool)> = Vec::with_capacity(limit);
    for (c, stage, _) in due_cards {
        if selected.len() >= limit {
            break;
        }
        selected.push((c, stage, false));
    }
    let met = introduced_today(reviews, now_ms, tz_offset_minutes);
    let quota = daily_new.saturating_sub(met.len());
    let mut over_quota = Vec::new();
    for (i, c) in spread_look_alikes(new_cards, all_cards, &met)
        .into_iter()
        .enumerate()
    {
        if i >= quota {
            over_quota.push(c);
        } else if selected.len() < limit {
            selected.push((c, 0, false));
        }
    }
    for (c, stage) in learning_cards {
        if selected.len() >= limit {
            break;
        }
        selected.push((c, stage, true));
    }
    // Past the daily quota, new cards are still asked but stay new.
    for c in over_quota {
        if selected.len() >= limit {
            break;
        }
        selected.push((c, 0, true));
    }
    if selected.is_empty() {
        for (c, stage) in drill_mastered_cards {
            if selected.len() >= limit {
                break;
            }
            selected.push((c, stage, true));
        }
    }

    if selected.is_empty() {
        return None;
    }

    let mut prng = Prng::new(seed);
    prng.shuffle(&mut selected);

    let distractor_pool = if all_cards.len() >= 4 {
        all_cards
    } else {
        subset_cards
    };

    let mut questions = Vec::with_capacity(selected.len());
    for (card, stage, practice) in selected {
        if let Some(mut q) =
            build_question_for_stage(card, distractor_pool, stage, typing_mode, &mut prng)
        {
            contrast_look_alike(
                &mut q,
                card,
                distractor_pool,
                &by_card,
                now_ms,
                srs_mode,
                &mut prng,
            );
            q.practice = practice;
            questions.push(q);
        }
    }

    if questions.is_empty() {
        return None;
    }

    Some(SessionState {
        session_id,
        kind: session_kind,
        started_at: now_ms,
        questions,
        current_index: 0,
        correct_count: 0,
        wrong_guids: Vec::new(),
        finished: false,
        answered: false,
    })
}

/// Builds a Free Practice (`srs_counted = 0`) session scoped to `lesson_cards`,
/// drawing distractors from `all_cards`.
pub fn build_lesson_free_session(
    lesson_cards: &[Card],
    all_cards: &[Card],
    now_ms: i64,
    session_size: usize,
    seed: u64,
    session_id: String,
) -> Option<SessionState> {
    if lesson_cards.is_empty() {
        return None;
    }
    let mut selected: Vec<&Card> = lesson_cards.iter().collect();
    let mut prng = Prng::new(seed);
    prng.shuffle(&mut selected);
    selected.truncate(session_size.max(1));

    let distractor_pool = if all_cards.len() >= 4 {
        all_cards
    } else {
        lesson_cards
    };

    let mut questions = Vec::with_capacity(selected.len());
    for card in selected {
        if let Some(mut q) = build_question(card, distractor_pool, &mut prng) {
            q.is_retry = true;
            questions.push(q);
        }
    }

    if questions.is_empty() {
        return None;
    }

    Some(SessionState {
        session_id,
        kind: SessionKind::Kotoba,
        started_at: now_ms,
        questions,
        current_index: 0,
        correct_count: 0,
        wrong_guids: Vec::new(),
        finished: false,
        answered: false,
    })
}

/// Listening drill over Kotoba. Due cards and new cards within today's quota count toward SRS;
/// the rest of the session is filled with practice questions (`srs_counted = 0`).
pub fn build_listening_session(
    cards: &[Card],
    reviews: &[ReviewEvent],
    now_ms: i64,
    config: &DrillConfig,
    seed: u64,
    session_id: String,
) -> Option<SessionState> {
    let by_card = group_reviews_by_card(reviews);
    let (mut due, mut new, mut early) = (Vec::new(), Vec::new(), Vec::new());
    for c in cards {
        if c.kind != Kind::Kotoba {
            continue;
        }
        let evs = by_card
            .get(c.guid.as_str())
            .map(Vec::as_slice)
            .unwrap_or(&[]);
        let st = derive_state_with_mode(evs, now_ms, config.srs_mode, config.tz_offset_minutes);
        if is_known_suspended(&st) {
            continue;
        }
        if st.is_due {
            due.push(c);
        } else if st.is_new {
            new.push(c);
        } else {
            early.push(c);
        }
    }

    let mut prng = Prng::new(seed);
    prng.shuffle(&mut due);
    prng.shuffle(&mut new);
    prng.shuffle(&mut early);

    let quota = config
        .new_per_day
        .saturating_add(config.extra_new_today)
        .saturating_sub(new_cards_learned_today(
            reviews,
            now_ms,
            config.tz_offset_minutes,
        ));
    let over_quota = new.split_off(quota.min(new.len()));
    let counted = due.into_iter().chain(new).map(|c| (c, false));
    let practice = early.into_iter().chain(over_quota).map(|c| (c, true));

    let mut questions = Vec::new();
    for (card, is_practice) in counted.chain(practice).take(config.session_size.max(1)) {
        if let Some(mut q) =
            build_question_with_qtype(card, cards, QType::Listening, &mut prng, None)
        {
            q.practice = is_practice;
            questions.push(q);
        }
    }
    if questions.is_empty() {
        return None;
    }

    Some(SessionState {
        session_id,
        kind: SessionKind::Kotoba,
        started_at: now_ms,
        questions,
        current_index: 0,
        correct_count: 0,
        wrong_guids: Vec::new(),
        finished: false,
        answered: false,
    })
}

/// Playlist source for Commute / Audio Shadowing Mode (v0.9.0).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CommuteSource {
    Learned,
    Lesson(String),
    Leech,
}

/// One hands-free audio shadowing item sent to `CommuteAudioService` (v0.9.0).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CommuteTrack {
    pub guid: String,
    pub term: String,
    pub reading_kana: String,
    /// Exact kana sent to `ja-JP` TTS (guarantees accurate reading for homographs like 一日 -> ついたち).
    pub jp_tts: String,
    pub meaning_display: String,
    pub id_tts: String,
    pub example_jp: Option<String>,
    pub example_id: Option<String>,
}

/// Creates a lightweight `shadowing` event (`srs_counted = 0`) after >= 5 completed cards in
/// Commute Mode so daily streak & smart reminder auto-skip work without altering SRS intervals (v0.9.0).
pub fn make_shadowing_streak_event(card_guid: String, now_ms: i64) -> ReviewEvent {
    ReviewEvent {
        card_guid,
        ts: now_ms,
        correct: 1,
        qtype: "shadowing".to_string(),
        hinted: 0,
        srs_counted: 0,
        session_id: format!("commute_{now_ms}"),
    }
}

/// Builds a deterministic Kotoba playlist for Commute / Audio Shadowing Mode (v0.9.0).
/// Always skips cards permanently marked known (`is_known_suspended`).
/// - `Learned`: cards with `stage > 0` (falls back to first 20 active N5 Kotoba if none learned yet).
/// - `Lesson(name)`: all active Kotoba in that lesson (including new Stage 0 cards for morning preview).
/// - `Leech`: all leech Kotoba cards.
pub fn build_commute_playlist(
    cards: &[Card],
    reviews: &[ReviewEvent],
    source: &CommuteSource,
    now_ms: i64,
    srs_mode: SrsMode,
    shuffle: bool,
    seed: u64,
) -> Vec<CommuteTrack> {
    let by_card = group_reviews_by_card(reviews);
    let mut selected: Vec<(&Card, u8)> = Vec::new();
    let mut fallback_n5: Vec<&Card> = Vec::new();

    for c in cards {
        if c.kind != Kind::Kotoba {
            continue;
        }
        let evs = by_card
            .get(c.guid.as_str())
            .map(Vec::as_slice)
            .unwrap_or(&[]);
        // Only stage and mastery are read, so the day boundary does not matter.
        let st = derive_state_with_mode(evs, now_ms, srs_mode, 0);
        if is_known_suspended(&st) {
            continue;
        }
        match source {
            CommuteSource::Learned => {
                if st.stage > 0 {
                    selected.push((c, st.stage));
                } else if c.jlpt_display == "N5" && fallback_n5.len() < 20 {
                    fallback_n5.push(c);
                }
            }
            CommuteSource::Lesson(les) => {
                let matches_les = if les == "OpenJLPT N5" {
                    c.source_name.as_deref() == Some("OpenJLPT") && c.jlpt_display == "N5"
                } else if les == "OpenJLPT N4" {
                    c.source_name.as_deref() == Some("OpenJLPT") && c.jlpt_display == "N4"
                } else {
                    c.tags.iter().any(|t| t == les)
                };
                if matches_les {
                    selected.push((c, st.stage));
                }
            }
            CommuteSource::Leech => {
                if st.is_leech {
                    selected.push((c, st.stage));
                }
            }
        }
    }

    if selected.is_empty() && matches!(source, CommuteSource::Learned) {
        for c in fallback_n5 {
            selected.push((c, 0));
        }
    }

    if shuffle {
        let mut prng = Prng::new(seed);
        prng.shuffle(&mut selected);
    } else if matches!(source, CommuteSource::Learned) {
        // Prioritize learning cards (lower stage first) so active study words get repeated most
        selected.sort_by_key(|(c, stage)| (*stage, c.guid.as_str()));
    }

    selected
        .into_iter()
        .map(|(c, _)| {
            let jp_tts = if !c.reading_kana.trim().is_empty() {
                c.reading_kana.trim().to_string()
            } else {
                c.term.trim().to_string()
            };
            let meaning_display = c.display_meaning().to_string();
            let id_tts = clean_id_for_tts(&meaning_display);
            let example_jp = c
                .example_jp
                .as_deref()
                .map(strip_furigana)
                .filter(|s| !s.trim().is_empty());
            let example_id = c
                .example_id
                .as_deref()
                .map(clean_id_for_tts)
                .filter(|s| !s.trim().is_empty());
            CommuteTrack {
                guid: c.guid.clone(),
                term: c.term.clone(),
                reading_kana: c.reading_kana.clone(),
                jp_tts,
                meaning_display,
                id_tts,
                example_jp,
                example_id,
            }
        })
        .collect()
}

/// Builds a focused JLPT N5 Particle Cloze drill session combining curated built-in N5 questions
/// and any AI-generated custom particle questions stored locally (v0.9.0).
pub fn build_particle_drill_session(
    custom_items: &[ParticleItem],
    only_particle: Option<&str>,
    now_ms: i64,
    session_size: usize,
    seed: u64,
    session_id: String,
) -> Option<SessionState> {
    let mut pool = Vec::new();
    // Put custom AI items first so newly generated practice questions get prioritized, then built-ins
    pool.extend_from_slice(custom_items);
    pool.extend(builtin_n5_particles());
    if let Some(p) = only_particle {
        pool.retain(|item| item.particle == p);
    }
    build_cloze_session(pool, now_ms, session_size, seed, session_id)
}

/// Fill-the-gap practice over any set of items; never counts toward SRS.
pub fn build_cloze_session(
    mut pool: Vec<ParticleItem>,
    now_ms: i64,
    session_size: usize,
    seed: u64,
    session_id: String,
) -> Option<SessionState> {
    if pool.is_empty() {
        return None;
    }

    let mut prng = Prng::new(seed);
    prng.shuffle(&mut pool);

    let limit = session_size.max(1);
    let mut questions = Vec::with_capacity(limit.min(pool.len()));
    for item in pool.into_iter().take(limit) {
        let guid = format!("kotodama:particle:{}", item.id);
        // Mark `is_retry = true` (`srs_counted = 0`) so particle drills count toward daily streak
        // without creating phantom vocabulary cards in SRS!
        if let Some(q) = build_particle_question_from_item(guid, &item, true, &mut prng) {
            questions.push(q);
        }
    }

    if questions.is_empty() {
        return None;
    }

    Some(SessionState {
        session_id,
        kind: SessionKind::Kotoba,
        started_at: now_ms,
        questions,
        current_index: 0,
        correct_count: 0,
        wrong_guids: Vec::new(),
        finished: false,
        answered: false,
    })
}
