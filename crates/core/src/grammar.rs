//! N5 conjugation and grammar-pattern drills (v0.12.0).
//!
//! SRS items are virtual: they own review events under their own guid prefix and never create
//! `Card` rows. Word classes are derived from the vocabulary cards; the pattern sentences are
//! written by this project.

use crate::card::{Card, Kind, QType, ReviewEvent, SessionKind};
use crate::conjugation::{Form, VerbClass, WordClass, classify_verb, conjugate};
use crate::drill::{DrillConfig, DrillOption, DrillQuestion, SessionState, group_reviews_by_card};
use crate::prng::Prng;
use crate::srs::{derive_state_with_mode, study_day_index};
use std::collections::HashSet;

pub const CONJ_PREFIX: &str = "kotodama:conj:";
pub const GRAMMAR_PREFIX: &str = "kotodama:grammar:";

/// Words ending in い that are not い-adjectives.
const NOT_I_ADJECTIVE: [&str; 6] = [
    "お手洗い",
    "ください",
    "ごめんなさい",
    "はい",
    "きれい",
    "嫌い",
];

const NA_ADJECTIVES: [&str; 19] = [
    "嫌",
    "いや",
    "きれい",
    "元気",
    "静か",
    "上手",
    "丈夫",
    "好き",
    "嫌い",
    "大丈夫",
    "大好き",
    "大切",
    "大変",
    "賑やか",
    "暇",
    "下手",
    "便利",
    "有名",
    "立派",
];

/// `(id, answer, distractors, sentence, translation, tip)`. Every distractor is ungrammatical
/// in its slot, so exactly one option is right.
type Pattern = (
    &'static str,
    &'static str,
    [&'static str; 3],
    &'static str,
    &'static str,
    &'static str,
);

const TIP_TAI: &str = "Bentuk ます tanpa ます + たい: ingin melakukan.";
const TIP_KUDASAI: &str = "Bentuk て + ください: tolong lakukan.";
const TIP_MASHOU: &str = "Bentuk ます tanpa ます + ましょう: ayo.";
const TIP_IMASU: &str = "Bentuk て + います: sedang berlangsung.";
const TIP_MOII: &str = "Bentuk て + もいいですか: minta izin.";
const TIP_IKENAI: &str = "Bentuk て + はいけません: dilarang.";
const TIP_NAIDE: &str = "Bentuk ない + でください: tolong jangan.";
const TIP_MASENKA: &str = "Bentuk ます tanpa ます + ませんか: ajakan sopan.";
const TIP_NAGARA: &str = "Bentuk ます tanpa ます + ながら: sambil.";
const TIP_NAKEREBA: &str = "Bentuk ない: ない diganti なければなりません (harus).";
const TIP_KOTO: &str = "Bentuk た + ことがあります: pernah.";

const PATTERNS: [Pattern; 22] = [
    (
        "tai-1",
        "たい",
        ["て", "ない", "る"],
        "{日本|にほん}へ{行|い}き【 ＿＿ 】です。",
        "Saya ingin pergi ke Jepang.",
        TIP_TAI,
    ),
    (
        "tai-2",
        "たい",
        ["て", "ない", "る"],
        "{冷|つめ}たい{水|みず}が{飲|の}み【 ＿＿ 】です。",
        "Saya ingin minum air dingin.",
        TIP_TAI,
    ),
    (
        "tekudasai-1",
        "ください",
        ["ましょう", "たい", "ながら"],
        "ここに{名前|なまえ}を{書|か}いて【 ＿＿ 】。",
        "Tolong tulis nama di sini.",
        TIP_KUDASAI,
    ),
    (
        "tekudasai-2",
        "ください",
        ["ましょう", "たい", "ながら"],
        "ちょっと{待|ま}って【 ＿＿ 】。",
        "Tolong tunggu sebentar.",
        TIP_KUDASAI,
    ),
    (
        "mashou-1",
        "ましょう",
        ["ています", "ない", "てください"],
        "いっしょに{帰|かえ}り【 ＿＿ 】。",
        "Ayo pulang bersama.",
        TIP_MASHOU,
    ),
    (
        "mashou-2",
        "ましょう",
        ["ています", "ない", "てください"],
        "{少|すこ}し{休|やす}み【 ＿＿ 】。",
        "Ayo istirahat sebentar.",
        TIP_MASHOU,
    ),
    (
        "teimasu-1",
        "います",
        ["たい", "ましょう", "ながら"],
        "{今|いま}、{本|ほん}を{読|よ}んで【 ＿＿ 】。",
        "Sekarang saya sedang membaca buku.",
        TIP_IMASU,
    ),
    (
        "teimasu-2",
        "います",
        ["たい", "ましょう", "ながら"],
        "{雨|あめ}が{降|ふ}って【 ＿＿ 】。",
        "Sedang turun hujan.",
        TIP_IMASU,
    ),
    (
        "temoii-1",
        "もいいですか",
        ["たいですか", "ながらですか", "ましょうですか"],
        "この{椅子|いす}に{座|すわ}って【 ＿＿ 】。",
        "Bolehkah saya duduk di kursi ini?",
        TIP_MOII,
    ),
    (
        "temoii-2",
        "もいいですか",
        ["たいですか", "ながらですか", "ましょうですか"],
        "{写真|しゃしん}を{撮|と}って【 ＿＿ 】。",
        "Bolehkah saya memotret?",
        TIP_MOII,
    ),
    (
        "tewaikenai-1",
        "はいけません",
        ["ながら", "たいです", "ましょう"],
        "ここでたばこを{吸|す}って【 ＿＿ 】。",
        "Dilarang merokok di sini.",
        TIP_IKENAI,
    ),
    (
        "tewaikenai-2",
        "はいけません",
        ["ながら", "たいです", "ましょう"],
        "この{川|かわ}で{泳|およ}いで【 ＿＿ 】。",
        "Dilarang berenang di sungai ini.",
        TIP_IKENAI,
    ),
    (
        "naidekudasai-1",
        "ないでください",
        ["てください", "ましょう", "たいです"],
        "この{部屋|へや}に{入|はい}ら【 ＿＿ 】。",
        "Tolong jangan masuk ke kamar ini.",
        TIP_NAIDE,
    ),
    (
        "naidekudasai-2",
        "ないでください",
        ["てください", "ましょう", "たいです"],
        "ペンで{書|か}か【 ＿＿ 】。",
        "Tolong jangan menulis dengan pulpen.",
        TIP_NAIDE,
    ),
    (
        "masenka-1",
        "ませんか",
        ["てください", "ています", "ないで"],
        "お{茶|ちゃ}を{飲|の}み【 ＿＿ 】。",
        "Maukah minum teh?",
        TIP_MASENKA,
    ),
    (
        "masenka-2",
        "ませんか",
        ["てください", "ています", "ないで"],
        "{公園|こうえん}を{歩|ある}き【 ＿＿ 】。",
        "Maukah berjalan-jalan di taman?",
        TIP_MASENKA,
    ),
    (
        "nagara-1",
        "ながら",
        ["てから", "ないで", "てもいい"],
        "{音楽|おんがく}を{聞|き}き【 ＿＿ 】、{料理|りょうり}をします。",
        "Memasak sambil mendengarkan musik.",
        TIP_NAGARA,
    ),
    (
        "nagara-2",
        "ながら",
        ["てから", "ないで", "てもいい"],
        "{歩|ある}き【 ＿＿ 】{話|はな}しましょう。",
        "Ayo mengobrol sambil berjalan.",
        TIP_NAGARA,
    ),
    (
        "nakereba-1",
        "なければなりません",
        ["たいです", "てください", "ましょう"],
        "{薬|くすり}を{飲|の}ま【 ＿＿ 】。",
        "Saya harus minum obat.",
        TIP_NAKEREBA,
    ),
    (
        "nakereba-2",
        "なければなりません",
        ["たいです", "てください", "ましょう"],
        "{明日|あした}は{早|はや}く{帰|かえ}ら【 ＿＿ 】。",
        "Besok saya harus pulang cepat.",
        TIP_NAKEREBA,
    ),
    (
        "takoto-1",
        "たことがあります",
        [
            "ることがあります",
            "ないことがあります",
            "ますことがあります",
        ],
        "{京都|きょうと}へ{行|い}っ【 ＿＿ 】。",
        "Saya pernah pergi ke Kyoto.",
        TIP_KOTO,
    ),
    (
        "takoto-2",
        "たことがあります",
        [
            "ることがあります",
            "ないことがあります",
            "ますことがあります",
        ],
        "{富士山|ふじさん}に{登|のぼ}っ【 ＿＿ 】。",
        "Saya pernah mendaki Gunung Fuji.",
        TIP_KOTO,
    ),
];

/// Conjugatable class of a vocabulary card, or `None` for nouns and everything else.
pub fn word_class(card: &Card) -> Option<WordClass> {
    if card.kind != Kind::Kotoba {
        return None;
    }
    let term = card.term.as_str();
    if NA_ADJECTIVES.contains(&term) {
        return Some(WordClass::NaAdjective);
    }
    // Dictionary verbs end in u-row okurigana, which rejects suru-nouns such as 勉強.
    if card.meaning_en.starts_with("to ") {
        let last = term.chars().next_back()?;
        return "うくぐすつぬぶむる"
            .contains(last)
            .then(|| classify_verb(term, &card.reading_kana))
            .flatten()
            .map(WordClass::Verb);
    }
    // shortcut: only bundled OpenJLPT cards, a custom noun ending in い would be misread.
    (term.ends_with('い')
        && card.source_name.as_deref() == Some("OpenJLPT")
        && !NOT_I_ADJECTIVE.contains(&term))
    .then_some(WordClass::IAdjective)
}

fn forms_for(class: WordClass, n4: bool) -> &'static [Form] {
    match (class, n4) {
        (WordClass::Verb(_), false) => &Form::ALL,
        (WordClass::Verb(_), true) => &Form::N4,
        (_, false) => &[Form::Te, Form::Nai, Form::Ta],
        (_, true) => &[Form::Ba],
    }
}

fn form_label(form: Form) -> &'static str {
    match form {
        Form::Masu => "ます",
        Form::Te => "て",
        Form::Nai => "ない",
        Form::Ta => "た",
        Form::Potential => "potensial",
        Form::Passive => "pasif",
        Form::Causative => "kausatif",
        Form::Ba => "ば (kalau)",
    }
}

fn class_label(class: WordClass) -> &'static str {
    match class {
        WordClass::Verb(VerbClass::Godan) => "Kata kerja godan (golongan 1)",
        WordClass::Verb(VerbClass::Ichidan) => "Kata kerja ichidan (golongan 2)",
        WordClass::Verb(_) => "Kata kerja tak beraturan",
        WordClass::IAdjective => "Kata sifat い",
        WordClass::NaAdjective => "Kata sifat な",
    }
}

fn parse_conj_guid(guid: &str) -> Option<(Form, &str)> {
    let (form, base) = guid.strip_prefix(CONJ_PREFIX)?.split_once(':')?;
    let form = Form::ALL
        .into_iter()
        .chain(Form::N4)
        .find(|f| f.as_str() == form)?;
    Some((form, base))
}

/// True for review events that belong to a virtual item rather than a vocabulary card.
pub fn is_virtual_guid(guid: &str) -> bool {
    guid.starts_with(CONJ_PREFIX) || guid.starts_with(GRAMMAR_PREFIX)
}

/// The vocabulary card behind a conjugation item.
pub fn conjugation_base<'a>(guid: &str, cards: &'a [Card]) -> Option<&'a Card> {
    let (_, base) = parse_conj_guid(guid)?;
    cards.iter().find(|c| c.guid == base)
}

fn pattern_for(guid: &str) -> Option<&'static Pattern> {
    let id = guid.strip_prefix(GRAMMAR_PREFIX)?;
    PATTERNS.iter().find(|p| p.0 == id)
}

/// `(term, sub, meaning)` of any session item, for the summary's missed list.
pub fn missed_summary(
    guid: &str,
    asked: &[DrillQuestion],
    cards: &[Card],
) -> Option<(String, String, String)> {
    item_summary(guid, cards).or_else(|| {
        // Particle items have no card, so the question itself is the record of what was missed.
        let q = asked.iter().find(|q| q.card_guid == guid)?;
        let translation = q.cloze_translation.clone().unwrap_or_default();
        Some((q.answer.clone(), String::new(), translation))
    })
}

pub fn item_summary(guid: &str, cards: &[Card]) -> Option<(String, String, String)> {
    if let Some((form, base)) = parse_conj_guid(guid) {
        let card = cards.iter().find(|c| c.guid == base)?;
        let answer = conjugate(&card.reading_kana, word_class(card)?, form)?;
        return Some((
            card.term.clone(),
            answer,
            card.display_meaning().to_string(),
        ));
    }
    if let Some(p) = pattern_for(guid) {
        return Some((p.1.to_string(), String::new(), p.4.to_string()));
    }
    let card = cards.iter().find(|c| c.guid == guid)?;
    Some((
        card.term.clone(),
        card.reading_romaji.clone(),
        card.display_meaning().to_string(),
    ))
}

fn options_from(answer: &str, wrong: Vec<String>, prng: &mut Prng) -> Option<Vec<DrillOption>> {
    let mut seen: HashSet<String> = HashSet::from([answer.to_string()]);
    let mut options = vec![DrillOption {
        label: answer.to_string(),
        is_correct: true,
    }];
    for label in wrong {
        if options.len() < 4 && seen.insert(label.clone()) {
            options.push(DrillOption {
                label,
                is_correct: false,
            });
        }
    }
    if options.len() < 4 {
        return None;
    }
    prng.shuffle(&mut options);
    Some(options)
}

/// Plausible mistakes first (wrong paradigm), then other forms of the same word.
fn conjugation_distractors(
    reading: &str,
    class: WordClass,
    form: Form,
    prng: &mut Prng,
) -> Vec<String> {
    let mut wrong: Vec<String> = Vec::new();
    match class {
        WordClass::Verb(v) => {
            let other = if v == VerbClass::Godan {
                VerbClass::Ichidan
            } else {
                VerbClass::Godan
            };
            wrong.extend(conjugate(reading, WordClass::Verb(other), form));
            let endings: &[&str] = match form {
                Form::Te => &["って", "んで", "いて", "して"],
                Form::Ta => &["った", "んだ", "いた", "した"],
                _ => &[],
            };
            let mut stem = reading.chars();
            stem.next_back();
            let stem = stem.as_str();
            wrong.extend(endings.iter().map(|e| format!("{stem}{e}")));
        }
        WordClass::IAdjective => {
            wrong.extend(conjugate(reading, WordClass::NaAdjective, form));
            wrong.extend(match form {
                Form::Nai => Some(format!("{reading}くない")),
                Form::Ta => Some(format!("{reading}かった")),
                Form::Te => Some(format!("{reading}くて")),
                Form::Ba => Some(format!("{reading}ば")),
                _ => None,
            });
        }
        WordClass::NaAdjective => {
            // Treated as an い-adjective (静かい).
            wrong.extend(conjugate(
                &format!("{reading}い"),
                WordClass::IAdjective,
                form,
            ));
            wrong.push(format!("{reading}{}", form_label(form)));
        }
    }
    // な-adjectives have one N4 form, so the other mistakes are spelled out.
    if form == Form::Ba && class == WordClass::NaAdjective {
        wrong.extend(["ければ", "れば", "ば"].map(|tail| format!("{reading}{tail}")));
    }
    prng.shuffle(&mut wrong);
    wrong.extend(
        forms_for(class, Form::N4.contains(&form))
            .iter()
            .filter(|f| **f != form)
            .filter_map(|f| conjugate(reading, class, *f)),
    );
    wrong
}

/// `見せる` + `みせる` → `{見|み}せる`: kana shared at either end stays outside the ruby.
fn ruby_markup(term: &str, reading: &str) -> String {
    let (t, r): (Vec<char>, Vec<char>) = (term.chars().collect(), reading.chars().collect());
    let tail = t
        .iter()
        .rev()
        .zip(r.iter().rev())
        .take_while(|(a, b)| a == b)
        .count();
    let (t, r_mid) = (&t[..], &r[..r.len() - tail]);
    let t_mid = &t[..t.len() - tail];
    let head = t_mid.iter().zip(r_mid).take_while(|(a, b)| a == b).count();
    let base: String = t_mid[head..].iter().collect();
    let ruby: String = r_mid[head..].iter().collect();
    if base.is_empty() || ruby.is_empty() {
        return term.to_string();
    }
    let prefix: String = t[..head].iter().collect();
    let suffix: String = t[t.len() - tail..].iter().collect();
    format!("{prefix}{{{base}|{ruby}}}{suffix}")
}

/// Builds the question for one virtual item; `None` for a stale or unknown guid.
pub fn question_for_guid(guid: &str, cards: &[Card], prng: &mut Prng) -> Option<DrillQuestion> {
    if let Some((form, base)) = parse_conj_guid(guid) {
        let card = cards.iter().find(|c| c.guid == base)?;
        let class = word_class(card)?;
        let reading = card.reading_kana.as_str();
        let answer = conjugate(reading, class, form)?;
        let wrong = conjugation_distractors(reading, class, form, prng);
        let written = conjugate(&card.term, class, form)?;
        return Some(DrillQuestion {
            card_guid: guid.to_string(),
            qtype: QType::Conjugation,
            prompt: ruby_markup(&card.term, reading),
            prompt_sub: format!("Ubah ke bentuk {}", form_label(form)),
            options: options_from(&answer, wrong, prng)?,
            answer,
            is_retry: false,
            practice: false,
            cloze_translation: Some(card.display_meaning().to_string()),
            grammar_tip: Some(format!(
                "{} · {} → {written}",
                class_label(class),
                card.term
            )),
            allow_typing: false,
            intro_before: Vec::new(),
        });
    }
    let p = pattern_for(guid)?;
    Some(DrillQuestion {
        card_guid: guid.to_string(),
        qtype: QType::GrammarCloze,
        prompt: p.3.to_string(),
        prompt_sub: "Lengkapi pola kalimat".to_string(),
        answer: p.1.to_string(),
        options: options_from(p.1, p.2.iter().map(ToString::to_string).collect(), prng)?,
        is_retry: false,
        practice: false,
        cloze_translation: Some(p.4.to_string()),
        grammar_tip: Some(p.5.to_string()),
        allow_typing: false,
        intro_before: Vec::new(),
    })
}

/// Due items oldest first, then new ones up to the daily quota. When neither is left the rest
/// is served as uncounted practice, so the drill is always available.
fn build_virtual_session(
    guids: Vec<String>,
    cards: &[Card],
    reviews: &[ReviewEvent],
    now_ms: i64,
    config: &DrillConfig,
    seed: u64,
    session_id: String,
) -> Option<SessionState> {
    let prng = &mut Prng::new(seed);
    let prefix = if guids.first()?.starts_with(CONJ_PREFIX) {
        CONJ_PREFIX
    } else {
        GRAMMAR_PREFIX
    };
    let by_card = group_reviews_by_card(reviews);
    let today = study_day_index(now_ms, config.tz_offset_minutes);
    let learned_today = by_card
        .iter()
        .filter(|(guid, evs)| {
            guid.starts_with(prefix)
                && evs
                    .iter()
                    .filter(|e| e.srs_counted == 1)
                    .map(|e| e.ts)
                    .min()
                    .is_some_and(|ts| study_day_index(ts, config.tz_offset_minutes) == today)
        })
        .count();
    let quota = config
        .new_per_day
        .saturating_add(config.extra_new_today)
        .saturating_sub(learned_today);

    let mut due: Vec<(Option<i64>, String)> = Vec::new();
    let mut fresh: Vec<String> = Vec::new();
    let mut rest: Vec<String> = Vec::new();
    for guid in guids {
        let evs = by_card.get(guid.as_str()).map(Vec::as_slice).unwrap_or(&[]);
        let st = derive_state_with_mode(evs, now_ms, config.srs_mode, config.tz_offset_minutes);
        if st.is_due {
            due.push((st.due_at, guid));
        } else if st.is_new {
            fresh.push(guid);
        } else {
            rest.push(guid);
        }
    }
    due.sort();
    prng.shuffle(&mut fresh);
    // New forms of words the learner has already studied come first.
    fresh.sort_by_key(|g| parse_conj_guid(g).is_some_and(|(_, base)| !by_card.contains_key(base)));

    let limit = config.session_size.max(1);
    let mut picked: Vec<(String, bool)> = due
        .into_iter()
        .map(|(_, g)| (g, false))
        .chain(fresh.iter().take(quota).map(|g| (g.clone(), false)))
        .take(limit)
        .collect();
    if picked.is_empty() {
        rest.extend(fresh);
        prng.shuffle(&mut rest);
        picked = rest.into_iter().take(limit).map(|g| (g, true)).collect();
    }
    prng.shuffle(&mut picked);

    let questions: Vec<DrillQuestion> = picked
        .into_iter()
        .filter_map(|(guid, practice)| {
            let mut q = question_for_guid(&guid, cards, prng)?;
            q.is_retry = practice;
            let evs = by_card.get(guid.as_str()).map(Vec::as_slice).unwrap_or(&[]);
            // Same threshold as vocabulary typing.
            q.allow_typing = config.typing_mode
                && !practice
                && derive_state_with_mode(evs, now_ms, config.srs_mode, config.tz_offset_minutes)
                    .stage
                    >= 2;
            Some(q)
        })
        .collect();
    (!questions.is_empty()).then(|| SessionState {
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

/// `n4` drills potential, passive, causative and ば instead of ます, て, ない and た.
pub fn build_conjugation_session(
    cards: &[Card],
    n4: bool,
    reviews: &[ReviewEvent],
    now_ms: i64,
    config: &DrillConfig,
    seed: u64,
    session_id: String,
) -> Option<SessionState> {
    let guids = cards
        .iter()
        .filter_map(|c| word_class(c).map(|class| (c, class)))
        .flat_map(|(c, class)| {
            forms_for(class, n4)
                .iter()
                // ある, わかる and a few others lack some forms.
                .filter(move |f| conjugate(&c.reading_kana, class, **f).is_some())
                .map(move |f| format!("{CONJ_PREFIX}{}:{}", f.as_str(), c.guid))
        })
        .collect();
    build_virtual_session(guids, cards, reviews, now_ms, config, seed, session_id)
}

pub fn build_grammar_session(
    reviews: &[ReviewEvent],
    now_ms: i64,
    config: &DrillConfig,
    seed: u64,
    session_id: String,
) -> Option<SessionState> {
    let guids = PATTERNS
        .iter()
        .map(|p| format!("{GRAMMAR_PREFIX}{}", p.0))
        .collect();
    build_virtual_session(guids, &[], reviews, now_ms, config, seed, session_id)
}
