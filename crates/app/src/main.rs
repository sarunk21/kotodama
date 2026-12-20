mod ai_screens;
mod components;
mod i18n;
mod illustrations;
mod pack_screens;
mod platform;
mod progress;

use i18n::fmt_num;
use kotodama_core::anki_csv::{CsvImportPreview, export_cards_csv, parse_anki_csv};
use kotodama_core::backup::{
    AUTO_BACKUP_KEEP, UserNote, auto_backup_due, auto_backup_file_name, auto_backups_to_delete,
    export_backup, merge_reviews, parse_backup,
};
use kotodama_core::card::{
    Card, KanjiComponent, Kind, QType, ReviewEvent, SessionKind, effective_reviews,
};
use kotodama_core::conjugation::WordClass;
use kotodama_core::drill::{
    CommuteSource, CommuteTrack, DrillConfig, SessionState, advance_session, build_cloze_session,
    build_commute_playlist, build_confused_pairs_session, build_free_practice_session,
    build_leech_session_with_mode, build_listening_session, build_missed_review_session,
    build_particle_drill_session, build_session, build_subset_srs_session, compute_home_summary,
    extract_kanji_tts_readings, find_confused_card, group_reviews_by_card, has_studied_today,
    is_known_suspended, make_mark_known_event, make_reset_due_event, make_shadowing_streak_event,
    make_unmark_known_event, prune_session_known_cards, submit_answer, submit_typed_answer,
    submit_unknown,
};
use kotodama_core::furigana::{parse_furigana, should_hide_furigana_for_base, strip_furigana};
use kotodama_core::grammar::{
    GRAMMAR_PREFIX, build_conjugation_session, build_grammar_session, conjugation_base,
    is_virtual_guid, missed_summary, word_class,
};
use kotodama_core::kanji::okurigana;
use kotodama_core::pack::{PackEntry, apply_private_pack, parse_pack_csv};
use kotodama_core::particles::{
    ParticleItem, builtin_n5_particles, fill_distractors, n5_particle_guides,
};
use kotodama_core::romaji_ime::romaji_to_hiragana_live;
use kotodama_core::srs::{SrsMode, derive_state_with_mode, local_day_index, study_day_index};
use kotodama_core::stats::{
    MAX_NEW_PER_DAY, ScheduleStatus, answers_on_day, avg_seconds_per_question, civil_from_days,
    compute_progress, daily_scope, estimate_minutes, jlpt_plan, kanji_in_word, kind_mastery,
    level_in_target, minutes_today as minutes_spent_today, particle_accuracy, schedule_status,
    weekday_mon0,
};
use kotodama_core::streak::{compute_streak, parse_rest_days};
use kotodama_core::update::{AppUpdate, newer_release};
use kotodama_core::{load_kana_seed, parse_content_json};
use leptos::prelude::*;
use leptos::task::spawn_local;

/// A weak card with this many wrong answers is offered a self-written story first (F5).
const WEAK_NOTE_MIN_WRONG: u32 = 8;
/// Words sent to DeepSeek per request in a story batch, so progress moves visibly.
const AI_BATCH_STEP: usize = 5;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Screen {
    Home,
    Browse,
    Progress,
    Detail,
    Drill,
    Summary,
    Settings,
    Commute,
    CsvPreview,
    CsvDone,
    AiDraft,
    AiCards,
    AiBatch,
    AiSettings,
    Pack,
    PackDone,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum KanaFilter {
    All,
    Hiragana,
    Katakana,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum KanaGroup {
    Basic,
    Dakuten,
    Yoon,
}

impl KanaGroup {
    fn tag(self) -> &'static str {
        match self {
            Self::Basic => "basic",
            Self::Dakuten => "dakuten",
            Self::Yoon => "yoon",
        }
    }

    fn short_label(self) -> &'static str {
        match self {
            Self::Basic => i18n::KANA_GROUP_NAME_BASIC,
            Self::Dakuten => i18n::KANA_GROUP_NAME_DAKUTEN,
            Self::Yoon => i18n::KANA_GROUP_NAME_YOON,
        }
    }
}

const KEY_COMMUTE_QUIZ: &str = "commute_quiz";
const KEY_COMMUTE_FOLLOW: &str = "commute_follow";

/// Motor mode phases during which the Japanese answer stays hidden.
fn is_quiz_question(phase: &str) -> bool {
    matches!(phase, "ask" | "answer")
}

fn hidden_answer_view(meaning: String) -> AnyView {
    view! {
        <div class="muted-sm mt-10">{i18n::COMMUTE_QUIZ_HIDDEN}</div>
        <div class="hero-kana">"?"</div>
        <div class="card-title mt-10">{meaning}</div>
    }
    .into_any()
}

const KEY_AUTO_BACKUP: &str = "auto_backup";
const KEY_AUTO_BACKUP_LAST: &str = "auto_backup_last_ms";
const KEY_UPDATE_CHECK: &str = "update_check";
const KEY_REST_DAYS: &str = "rest_days";
const KEY_DECK_ONLY: &str = "deck_only";

async fn find_update() -> Result<Option<AppUpdate>, String> {
    let json = platform::latest_release_json().await?;
    Ok(newer_release(&json, i18n::APP_VERSION))
}

type KanaCellItem = (Card, u8, bool, bool);
type GojuonRow = (&'static str, Vec<Option<KanaCellItem>>);

fn build_gojuon_rows(items: &[KanaCellItem], group: KanaGroup) -> Vec<GojuonRow> {
    let get = |idx: usize| items.get(idx).cloned();
    match group {
        KanaGroup::Basic => vec![
            ("·", vec![get(0), get(1), get(2), get(3), get(4)]),
            ("K", vec![get(5), get(6), get(7), get(8), get(9)]),
            ("S", vec![get(10), get(11), get(12), get(13), get(14)]),
            ("T", vec![get(15), get(16), get(17), get(18), get(19)]),
            ("N", vec![get(20), get(21), get(22), get(23), get(24)]),
            ("H", vec![get(25), get(26), get(27), get(28), get(29)]),
            ("M", vec![get(30), get(31), get(32), get(33), get(34)]),
            ("Y", vec![get(35), None, get(36), None, get(37)]),
            ("R", vec![get(38), get(39), get(40), get(41), get(42)]),
            ("W", vec![get(43), None, None, None, get(44)]),
            ("N", vec![get(45), None, None, None, None]),
        ],
        KanaGroup::Dakuten => {
            const LABELS: [&str; 5] = ["G", "Z", "D", "B", "P"];
            LABELS
                .iter()
                .enumerate()
                .map(|(r, &lbl)| {
                    let base = r * 5;
                    (lbl, (0..5).map(|c| get(base + c)).collect())
                })
                .collect()
        }
        KanaGroup::Yoon => {
            const LABELS: [&str; 11] = [
                "KY", "SH", "CH", "NY", "HY", "MY", "RY", "GY", "J", "BY", "PY",
            ];
            LABELS
                .iter()
                .enumerate()
                .map(|(r, &lbl)| {
                    let base = r * 3;
                    (lbl, (0..3).map(|c| get(base + c)).collect())
                })
                .collect()
        }
    }
}

/// The Pola level tabs up to the exam target; none when the target is N5.
fn pola_tabs(
    current: &'static str,
    set_level: WriteSignal<&'static str>,
    target: &str,
) -> impl IntoView {
    let levels: Vec<&'static str> = ["N5", "N4", "N3", "N2", "N1"]
        .into_iter()
        .filter(|lv| level_in_target(lv, target))
        .collect();
    (levels.len() > 1).then(|| {
        let tabs = levels
            .into_iter()
            .map(|lv| {
                let on = lv == current;
                view! {
                    <button
                        class=on.then_some("active")
                        aria-pressed=on.to_string()
                        on:click=move |_| set_level.set(lv)
                    >{lv}</button>
                }
            })
            .collect_view();
        view! { <section class="mod"><div class="lv-tabs">{tabs}</div></section> }
    })
}

/// Planned rest days from today on, as day offsets for the reminder scheduler.
fn rest_offsets(settings: &BTreeMap<String, String>, now_ms: i64) -> String {
    let today = local_day_index(now_ms, platform::tz_offset_minutes());
    parse_rest_days(settings.get(KEY_REST_DAYS).map_or("", String::as_str))
        .into_iter()
        .filter(|&d| d >= today)
        .map(|d| (d - today).to_string())
        .collect::<Vec<_>>()
        .join(",")
}

/// Reads DeepSeek's fill-the-gap reply; rows without an answer or a gap are dropped.
fn parse_cloze_reply(raw: &str, id_prefix: &str) -> Vec<ParticleItem> {
    #[derive(serde::Deserialize)]
    struct Item {
        particle: String,
        distractors: Vec<String>,
        sentence_furigana: String,
        #[serde(default)]
        translation_id: String,
        #[serde(default)]
        tip_id: String,
    }
    #[derive(serde::Deserialize)]
    struct Reply {
        items: Vec<Item>,
    }
    let Ok(reply) = serde_json::from_str::<Reply>(raw) else {
        return Vec::new();
    };
    reply
        .items
        .into_iter()
        .enumerate()
        .filter_map(|(i, r)| {
            let answer = r.particle.trim().to_string();
            (!answer.is_empty() && r.sentence_furigana.contains("＿＿")).then(|| ParticleItem {
                id: format!("{id_prefix}_{i}"),
                distractors: fill_distractors(&answer, &r.distractors),
                particle: answer,
                sentence_furigana: r.sentence_furigana,
                translation_id: r.translation_id,
                tip_id: r.tip_id,
            })
        })
        .collect()
}

/// Built-in groups first (N5 before N4), then deck lessons by number, then the rest.
fn lesson_order(name: &str) -> (u8, u32) {
    match name.strip_prefix("Pelajaran ") {
        Some(rest) => {
            let number = rest.split_whitespace().next().and_then(|n| n.parse().ok());
            (1, number.unwrap_or(u32::MAX))
        }
        None if name == "OpenJLPT N5" => (0, 0),
        None if name.starts_with("OpenJLPT ") => (0, 1),
        None => (2, 0),
    }
}

/// Lesson tags ordered by number, so "Pelajaran 2" comes before "Pelajaran 10".
fn ordered_lessons(cards: &[Card]) -> Vec<String> {
    let mut seen = HashSet::new();
    let mut out: Vec<String> = cards
        .iter()
        .flat_map(|c| c.tags.iter())
        .filter(|t| t.starts_with("Pelajaran ") && seen.insert((*t).clone()))
        .cloned()
        .collect();
    out.sort_by_key(|t| lesson_order(t));
    out
}

/// Plate and band title; names without "Pelajaran <n> <topic>" are shown as they are.
/// The lesson a word is listed under. AI cards carry the lesson they were added to as a tag.
fn lesson_of(c: &Card) -> String {
    c.tags
        .iter()
        .find(|t| t.starts_with("Pelajaran ") || t.starts_with("OpenJLPT "))
        .cloned()
        .unwrap_or_else(|| {
            if c.source_name.as_deref() == Some("OpenJLPT") {
                format!("OpenJLPT {}", c.jlpt_display)
            } else {
                i18n::LESSON_NAME_OTHER.to_string()
            }
        })
}

fn lesson_label(raw: &str) -> String {
    match split_lesson_title(raw) {
        (num, _, _) if num == "詞" => raw.to_string(),
        (num, _, _) => i18n::lesson_name(num),
    }
}

fn split_lesson_title(raw: &str) -> (String, String, String) {
    if let Some(rest) = raw.strip_prefix("Pelajaran ") {
        let mut parts = rest.splitn(2, ' ');
        let num = parts.next().unwrap_or("").trim();
        let topic = parts.next().unwrap_or("").trim();
        if !num.is_empty() && !topic.is_empty() {
            return (
                num.to_string(),
                i18n::lesson_eyebrow(num),
                topic.to_string(),
            );
        }
    }
    (
        "詞".to_string(),
        i18n::LESSON_EYEBROW_OTHER.to_string(),
        raw.to_string(),
    )
}

/// Renders `{base|reading}` tokens respecting `fmode` (`"smart"` Anti-Manja | `"always"` | `"tap"` | `"off"`).
/// When `revealed` is true (user tapped the sentence), all readings are shown temporarily (v0.9.0).
fn render_ruby_segments(
    text: &str,
    fmode: &str,
    revealed: bool,
    mastered_kanji: &HashSet<char>,
) -> impl IntoView + use<> {
    let segs = parse_furigana(text);
    let mode_owned = fmode.to_string();
    let mastered = mastered_kanji.clone();
    segs.into_iter()
        .map(move |seg| {
            let show_rt = match mode_owned.as_str() {
                "always" => true,
                "off" => false,
                "tap" => revealed,
                _ => {
                    // Default "smart" (Anti-Manja): hide furigana if ALL Kanji in base are mastered
                    revealed || !should_hide_furigana_for_base(&seg.base, &mastered)
                }
            };
            if let Some(rt) = seg.reading
                && show_rt
            {
                view! { <ruby>{seg.base}<rt>{rt}</rt></ruby> }.into_any()
            } else if seg.base.contains(CLOZE_BLANK) {
                seg.base
                    .split(CLOZE_BLANK)
                    .enumerate()
                    .map(|(i, part)| {
                        view! {
                            {(i > 0).then(|| view! { <span class="cloze-blank"></span> })}
                            <span>{part.to_string()}</span>
                        }
                    })
                    .collect_view()
                    .into_any()
            } else {
                view! { <span>{seg.base}</span> }.into_any()
            }
        })
        .collect_view()
}

/// Instruction shown above a question (T1-T5): one question style for every type.
fn drill_instruction(
    q: &kotodama_core::drill::DrillQuestion,
    card: Option<&kotodama_core::card::Card>,
) -> String {
    let script = match card.and_then(|c| c.kana_script_tag()) {
        Some("hiragana") => "hiragana",
        Some("katakana") => "katakana",
        _ => "kana",
    };
    match q.qtype {
        QType::KanaToRomaji => i18n::ins_kana_to_romaji(script),
        QType::RomajiToKana => i18n::ins_romaji_to_kana(script),
        QType::KanjiToMeaning | QType::TermToMeaning => i18n::INS_MEANING.into(),
        QType::MeaningToKanji => i18n::INS_PICK_KANJI.into(),
        QType::MeaningToTerm => i18n::INS_PICK_TERM.into(),
        QType::KanjiToReading | QType::TermToReading => i18n::INS_READING.into(),
        QType::KanjiInWordReading => i18n::INS_WORD_READING.into(),
        QType::ClozeSentence => i18n::INS_CLOZE.into(),
        QType::ParticleCloze => i18n::INS_PARTICLE.into(),
        QType::GrammarCloze => i18n::INS_PATTERN.into(),
        QType::Listening => i18n::INS_LISTENING.into(),
        // shortcut: conjugation keeps core's "Ubah ke bentuk て" (it carries the form), move to i18n if wording changes.
        QType::Conjugation | QType::MarkKnown | QType::UnmarkKnown => q.prompt_sub.clone(),
    }
}

/// The blank that core writes into cloze prompts.
const CLOZE_BLANK: &str = "【 ＿＿ 】";

/// True when the text has kana or kanji, so it should be drawn as Japanese.
fn has_japanese(s: &str) -> bool {
    s.chars()
        .any(|c| matches!(c as u32, 0x3040..=0x30FF | 0x3400..=0x4DBF | 0x4E00..=0x9FFF))
}

/// A particle guide sentence: ruby as usual, with the particle being taught marked in plain text.
fn render_particle_example(
    text: &str,
    particle: &'static str,
    fmode: &str,
    revealed: bool,
    mastered_kanji: &HashSet<char>,
) -> impl IntoView + use<> {
    parse_furigana(text)
        .into_iter()
        .map(|seg| {
            if seg.reading.is_some() {
                let raw = format!("{{{}|{}}}", seg.base, seg.reading.unwrap_or_default());
                return render_ruby_segments(&raw, fmode, revealed, mastered_kanji).into_any();
            }
            seg.base
                .split(particle)
                .enumerate()
                .map(|(i, part)| {
                    view! {
                        {(i > 0).then(|| view! { <span class="particle-mark">{particle}</span> })}
                        <span>{part.to_string()}</span>
                    }
                })
                .collect_view()
                .into_any()
        })
        .collect_view()
}

/// Parses two-part `"Visual: ...\nBacaan: ..."` mnemonics into two scannable visual cards,
/// falling back gracefully to plain `.fb-note` for freeform user notes (v0.9.1).
fn render_mnemonic_box(raw: &str) -> impl IntoView + use<> {
    let mut visual_line: Option<String> = None;
    let mut bacaan_line: Option<String> = None;
    for ln in raw.lines() {
        let t = ln.trim();
        if t.is_empty() {
            continue;
        }
        let lower = t.to_lowercase();
        if lower.starts_with("visual:") {
            let body = t["visual:".len()..].trim().to_string();
            if !body.is_empty() {
                visual_line = Some(body);
            }
        } else if lower.starts_with("bacaan:") {
            let body = t["bacaan:".len()..].trim().to_string();
            if !body.is_empty() {
                bacaan_line = Some(body);
            }
        }
    }
    if visual_line.is_some() || bacaan_line.is_some() {
        view! {
            <div class="mn-split-box mt-6">
                {visual_line.map(|v| view! {
                    <div class="mn-item">
                        <div class="mn-tag">{i18n::MNEMONIC_TAG_VISUAL}</div>
                        <div class="mn-body selectable">{v}</div>
                    </div>
                })}
                {bacaan_line.map(|b| view! {
                    <div class="mn-item">
                        <div class="mn-tag">{i18n::MNEMONIC_TAG_READING}</div>
                        <div class="mn-body selectable">{b}</div>
                    </div>
                })}
            </div>
        }
        .into_any()
    } else {
        let owned = raw.to_string();
        view! { <div class="fb-note selectable">{owned}</div> }.into_any()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum BrowseFilter {
    All,
    Kana,
    Kanji,
    Kotoba,
    Particles,
    Leech,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum JlptFilter {
    All,
    N5,
    N4,
}

#[derive(Debug, Clone)]
struct FeedbackState {
    /// Answered with "Saya belum tahu": wrong, but without the "Belum tepat" verdict (D-048).
    unknown: bool,
    chosen_label: Option<String>,
    typed_input: Option<String>,
    is_correct: bool,
    answer: String,
    card_term: String,
    card_reading: String,
    card_romaji: String,
    card_meaning: String,
    word_context: Option<(String, String, String)>,
    confuser_kanji: Option<Card>,
    grammar_tip: Option<String>,
    speak_items: Vec<String>,
    example_jp: Option<String>,
    example_id: Option<String>,
    mnemonic_id: Option<String>,
    note: Option<String>,
    components: Vec<KanjiComponent>,
    related_examples: Vec<(String, String, String)>,
    new_stage: u8,
    mastered: bool,
    stability_days: Option<f32>,
    retrievability_pct: Option<u8>,
}

#[derive(Debug, Clone)]
enum KnownConfirmAction {
    Mark(Vec<String>),
    Unmark(Vec<String>),
}

/// Home resume button text, named after the kind of session (by its id prefix).
fn resume_label(session_id: &str) -> &'static str {
    const LABELS: [(&str, &str); 7] = [
        ("fp_missed_", i18n::HOME_RESUME_MISSED),
        ("fp_", i18n::HOME_RESUME_FREE),
        ("listen_", i18n::HOME_RESUME_LISTEN),
        ("part_", i18n::HOME_RESUME_PARTICLE),
        ("conj_", i18n::HOME_RESUME_CONJ),
        ("gram_", i18n::HOME_RESUME_GRAMMAR),
        ("leech_", i18n::HOME_RESUME_LEECH),
    ];
    LABELS
        .iter()
        .find(|(prefix, _)| session_id.starts_with(prefix))
        .map_or(i18n::HOME_RESUME_EYEBROW_BTN, |(_, label)| label)
}

/// Replaces an optimistic "saved" toast with an error when the local write failed.
/// One story for Cerita Saya.
async fn fetch_mnemonic(key: &str, card: &Card) -> Result<String, String> {
    let sys = "Kamu adalah ahli mnemonik bahasa Jepang gaya WaniKani versi Bahasa Indonesia. \
Balas HANYA JSON: {\"mnemonic\": \"Visual: <1 kalimat cerita imajinasi bentuk/komponen/situasi ke ARTI Indo>\\nBacaan: <1 kalimat jembatan keledai bunyi kata Indo berhuruf KAPITAL ke CARA BACA Jepang, mis. NOngkrong sambil Minum (のむ · nomu)>\"}. \
DILARANG menulis template kaku seperti 'Gabungan X dan Y membentuk arti Z'. Maksimal 320 karakter total.";
    let comp_str = if card.components.is_empty() {
        String::new()
    } else {
        let parts: Vec<String> = card
            .components
            .iter()
            .map(|c| format!("{} ({})", c.glyph, c.name_id))
            .collect();
        format!(
            " Wajib rangkai komponen kanji asli ini ke dalam ceritanya: [{}].",
            parts.join(" + ")
        )
    };
    let usr = format!(
        "Buatkan 1 kalimat mnemonik Bahasa Indonesia untuk mengingat kartu Jepang ini: \
term=\"{}\", bacaan=\"{}\", arti=\"{}\", catatan=\"{}\".{} Kembalikan JSON.",
        card.term,
        card.reading_kana,
        card.display_meaning(),
        card.note.as_deref().unwrap_or(""),
        comp_str
    );
    #[derive(serde::Deserialize)]
    struct Resp {
        #[serde(default)]
        mnemonic: String,
    }
    let raw = platform::ai_chat_json(key, sys, &usr).await?;
    match serde_json::from_str::<Resp>(&raw) {
        Ok(p) if !p.mnemonic.trim().is_empty() => Ok(p.mnemonic.trim().to_string()),
        _ => Err(i18n::AI_BAD_REPLY.to_string()),
    }
}

/// How to tell `right` apart from the word picked instead of it.
async fn fetch_confuser_tip(key: &str, wrong: &Card, right: &Card) -> Result<String, String> {
    let comps = |c: &Card| {
        c.components
            .iter()
            .map(|p| format!("{} ({})", p.glyph, p.name_id))
            .collect::<Vec<_>>()
            .join(", ")
    };
    let sys = "Kamu guru bahasa Jepang untuk pelajar Indonesia. Balas HANYA JSON: {\"tip\":\"1-2 kalimat jembatan keledai singkat dalam Bahasa Indonesia untuk membedakan kedua kata atau kanji.\"}";
    let usr = format!(
        "Pelajar tertukar memilih {} (arti: {}, komponen: [{}]) padahal jawaban benarnya {} (arti: {}, komponen: [{}]). Buat trik singkat membedakannya!",
        wrong.term,
        wrong.display_meaning(),
        comps(wrong),
        right.term,
        right.display_meaning(),
        comps(right)
    );
    #[derive(serde::Deserialize)]
    struct Resp {
        #[serde(default)]
        tip: String,
    }
    let raw = platform::ai_chat_json(key, sys, &usr).await?;
    match serde_json::from_str::<Resp>(&raw) {
        Ok(p) if !p.tip.trim().is_empty() => Ok(p.tip.trim().to_string()),
        _ => Err(i18n::AI_BAD_REPLY.to_string()),
    }
}

fn toast_save_err(res: Result<(), String>, set_banner: WriteSignal<Option<String>>) {
    if let Err(e) = res {
        set_banner.set(Some(i18n::err_save_local(e)));
    }
}

#[derive(Debug, Clone)]
struct CsvDraft {
    filename: String,
    file_kb: usize,
    preview: CsvImportPreview,
}

fn main() {
    console_error_panic_hook::set_once();
    mount_to_body(App);
}

fn bottom_nav(active: Screen, set_screen: WriteSignal<Screen>) -> impl IntoView {
    let tabs = [
        (Screen::Home, ICON_HOME, i18n::NAV_HOME),
        (Screen::Browse, ICON_SEARCH, i18n::NAV_BROWSE),
        (Screen::Progress, ICON_CHART, i18n::NAV_PROGRESS),
        (Screen::Settings, ICON_SETTINGS, i18n::NAV_SETTINGS),
    ];
    view! {
        <nav class="bottom-nav">
            {tabs.into_iter().map(|(target, icon, label)| view! {
                <button
                    class=if target == active { "nav-tab active" } else { "nav-tab" }
                    aria-current=(target == active).then_some("page")
                    on:click=move |_| set_screen.set(target)
                >
                    <span inner_html=icon></span><span>{label}</span>
                </button>
            }).collect_view()}
        </nav>
    }
}

/// The reading, unless it only repeats the line next to it (kana cards).
fn extra_reading(shown: &str, reading: &str) -> String {
    if reading == shown {
        String::new()
    } else {
        okurigana(reading)
    }
}

/// Settings row that opens or closes one folded section.
fn fold_row(
    label: &'static str,
    summary: String,
    key: &'static str,
    open: &'static str,
    set_open: WriteSignal<&'static str>,
) -> impl IntoView {
    let is_open = open == key;
    view! {
        <button
            class="setting-row"
            aria-expanded=if is_open { "true" } else { "false" }
            on:click=move |_| {
                platform::haptic_tap();
                set_open.set(if is_open { "" } else { key });
            }
        >
            <span>{label}</span>
            <span class="setting-val">
                {if is_open { i18n::SETTINGS_FOLD_CLOSE.to_string() } else { summary.clone() }}
            </span>
        </button>
    }
}

/// Sort key for the dictionary-style list: kana only, in hiragana, so okurigana marks such as
/// "-こ.む" do not count. Entries without kana sort last.
fn reading_sort_key(reading: &str, term: &str) -> (bool, String) {
    let source = if reading.is_empty() { term } else { reading };
    let key: String = source
        .chars()
        .map(|c| match c {
            '\u{30a1}'..='\u{30f6}' => char::from_u32(u32::from(c) - 0x60).unwrap_or(c),
            _ => c,
        })
        .filter(|c| matches!(c, '\u{3041}'..='\u{3096}' | 'ー'))
        .collect();
    (key.is_empty(), key)
}

/// One side of a missed kanji: the character, how it reads, what it means.
fn kanji_side(
    label: &'static str,
    term: String,
    reading: &str,
    meaning: String,
) -> impl IntoView + use<> {
    let reading = okurigana(reading);
    view! {
        <div class="fb-pair-col">
            <span class="sr-only">". "</span><span class="banner-sub">{label}<span class="sr-only">": "</span></span>
            <span class="fb-glyph" lang="ja">{term}</span>
            <span class="muted-sm" lang="ja">{reading}</span>
            <span>{meaning}</span>
        </div>
    }
}

/// Example words (term, reading, meaning); tapping a row speaks it.
fn related_list(words: Vec<(String, String, String)>) -> impl IntoView + use<> {
    view! {
        <div class="rel-kotoba-list mt-6">
            {words.into_iter().map(|(term, reading, meaning)| {
                let spoken = if reading.is_empty() { term.clone() } else { reading.clone() };
                view! {
                    <button type="button" class="rel-kotoba-row" on:click=move |_| {
                        platform::haptic_tap();
                        let t = spoken.clone();
                        spawn_local(async move { platform::tts_speak(&t).await; });
                    }>
                        <span class="rel-term">{term}</span>
                        <span class="rel-read">{reading}</span>
                        <span class="rel-mean">{meaning}</span>
                        <span class="comp-vol" inner_html=ICON_VOLUME></span>
                    </button>
                }
            }).collect_view()}
        </div>
    }
}

/// Kun / On rows of a facts list; a single reading row for cards that have neither.
fn reading_rows(card: &Card) -> impl IntoView + use<> {
    let (kun, on) = kotodama_core::kanji::readings(card);
    let plain = (kun.is_empty()
        && on.is_empty()
        && !card.reading_kana.is_empty()
        && card.reading_kana != card.term)
        .then(|| card.reading_kana.clone());
    let row = |label: &'static str, value: String| view! { <dt>{label}</dt><dd lang="ja" class="jp">{value}</dd> };
    (
        plain.map(|v| row(i18n::INTRO_READING, v)),
        (!kun.is_empty()).then(|| row(i18n::KANJI_KUN, kun)),
        (!on.is_empty()).then(|| row(i18n::KANJI_ON, on)),
    )
}

/// A value list shown as a bottom sheet instead of the system select popup.
#[derive(Clone)]
struct Picker {
    title: &'static str,
    current: String,
    options: Vec<(String, String)>,
    on_pick: std::sync::Arc<dyn Fn(String) + Send + Sync>,
}

/// The closed state of a picker: a text field with a chevron.
fn pick_field(
    title: &'static str,
    label: String,
    open: impl Fn() + Send + 'static,
) -> impl IntoView {
    let aria = format!("{title}: {label}");
    view! {
        <button type="button" class="field-input pick-field" aria-haspopup="dialog" aria-label=aria on:click=move |_| { platform::haptic_tap(); open(); }>
            <span class="pick-val">{label}</span>
            <span class="pick-ic" inner_html=ICON_CHEVRON></span>
        </button>
    }
}

#[component]
fn App() -> impl IntoView {
    let initial_seed: Vec<Card> = load_kana_seed().unwrap_or_default();
    let (base_cards, set_base_cards) = signal(initial_seed.clone());
    let (content_cards, set_content_cards) = signal(initial_seed);
    let (private_pack, set_private_pack) = signal(Vec::<PackEntry>::new());
    // (built-in words overlaid, words added)
    let (pack_error, set_pack_error) = signal(Option::<String>::None);
    let (pack_files, set_pack_files) = signal(Vec::<pack_screens::PackFile>::new());
    let (pack_summary, set_pack_summary) = signal(pack_screens::PackSummary::default());
    // "" lists every level in the Kotoba tab.
    let (browse_kotoba_level, set_browse_kotoba_level) = signal("");
    let (browse_pola_level, set_browse_pola_level) = signal("N5");
    let (pack_counts, set_pack_counts) = signal((0_usize, 0_usize));
    let (pack_shadowed, set_pack_shadowed) = signal(HashSet::<String>::new());
    let (custom_cards, set_custom_cards) = signal(Vec::<Card>::new());
    let (reviews, set_reviews) = signal(Vec::<ReviewEvent>::new());
    let (user_notes, set_user_notes) = signal(BTreeMap::<String, UserNote>::new());
    let (note_draft, set_note_draft) = signal(String::new());
    let (fb_note_guid, set_fb_note_guid) = signal(Option::<String>::None);
    let (tts_jp_ok, set_tts_jp_ok) = signal(true);
    let (furi_revealed, set_furi_revealed) = signal(false);
    let (settings, set_settings) = signal(BTreeMap::<String, String>::new());
    let deck_only =
        Memo::new(move |_| settings.with(|map| map.get(KEY_DECK_ONLY).is_some_and(|v| v == "1")));
    Effect::new(move |_| {
        let only = deck_only.get();
        let view =
            private_pack.with(|pack| content_cards.with(|c| apply_private_pack(c, pack, only)));
        set_pack_counts.set((view.matched, view.added));
        set_pack_shadowed.set(view.shadowed);
        set_base_cards.set(view.cards);
    });
    let (selected_mode, set_selected_mode) = signal(SessionKind::Mixed);
    let (kana_filter, _set_kana_filter) = signal(KanaFilter::All);
    let (level_filter, _set_level_filter) = signal(JlptFilter::All);
    let (browse_filter, set_browse_filter) = signal(BrowseFilter::All);
    let (browse_kana_script, set_browse_kana_script) = signal(KanaFilter::Hiragana);
    let (browse_kana_group, set_browse_kana_group) = signal(KanaGroup::Basic);
    let (browse_kanji_level, set_browse_kanji_level) = signal(JlptFilter::All);
    let (browse_lesson, set_browse_lesson) = signal(Option::<String>::None);
    let (ai_key_input, set_ai_key_input) = signal(String::new());
    let (ai_busy_test, set_ai_busy_test) = signal(false);
    let (ai_busy_lesson, set_ai_busy_lesson) = signal(false);
    let (ai_busy_example, set_ai_busy_example) = signal(false);
    let (ai_busy_mnemonic, set_ai_busy_mnemonic) = signal(false);
    let (ai_lesson_count, set_ai_lesson_count) = signal(5_usize);
    let (ai_lesson_hint, set_ai_lesson_hint) = signal(String::new());
    let (ai_preview_cards, set_ai_preview_cards) = signal(Vec::<Card>::new());
    let (browse_query, set_browse_query) = signal(String::new());
    let (browse_limit, set_browse_limit) = signal(50_usize);
    let (select_mode, set_select_mode) = signal(false);
    let (selected_guids, set_selected_guids) = signal(HashSet::<String>::new());
    let (les_ai_open, set_les_ai_open) = signal(false);
    // Long press (Android fires `contextmenu`), right click or the Menu key starts multi-select.
    let long_select = move |ev: leptos::ev::MouseEvent, guid: String| {
        ev.prevent_default();
        platform::haptic_tap();
        set_select_mode.set(true);
        set_selected_guids.update(|s| {
            s.insert(guid);
        });
    };
    let (known_confirm, set_known_confirm) = signal(Option::<KnownConfirmAction>::None);
    let (exam_sheet, set_exam_sheet) = signal(false);
    let (picker, set_picker) = signal(None::<Picker>);
    let (notif_msg_input, set_notif_msg_input) = signal(String::new());
    let (detail_stack, set_detail_stack) = signal(Vec::<String>::new());
    let (detail_context_guids, set_detail_context_guids) = signal(Vec::<String>::new());
    let (touch_start_xy, set_touch_start_xy) = signal(Option::<(i32, i32)>::None);
    let (drill_return, set_drill_return) = signal(Screen::Home);
    let (detail_return, set_detail_return) = signal(Screen::Browse);
    let (confirm_exit_drill, set_confirm_exit_drill) = signal(false);
    // Free practice sheet (T4.6): count, listening-only, weak cards only.
    let (free_open, set_free_open) = signal(false);
    let (more_open, set_more_open) = signal(false);
    // Weak-card story prompt (T4.7, I8): guid of the card being offered, once per app run.
    let (weak_prompt, set_weak_prompt) = signal(Option::<(String, u32)>::None);
    let (weak_dismissed, set_weak_dismissed) = signal(HashSet::<String>::new());
    // (session id, card guid) -> the word picked instead, for the summary of that session.
    let (session_confused, set_session_confused) =
        signal(HashMap::<(String, String), String>::new());
    let (free_count, set_free_count) = signal(10_usize);
    let (free_listen, set_free_listen) = signal(false);
    let (free_weak, set_free_weak) = signal(false);
    let (last_drill_cards, set_last_drill_cards) = signal(Vec::<Card>::new());
    let (last_drill_kind, set_last_drill_kind) = signal(SessionKind::Kotoba);
    let (detail_note_open, set_detail_note_open) = signal(false);
    // Guid whose built-in story is expanded in Detail (folded by default, T4.2).
    let (builtin_story_open, set_builtin_story_open) = signal(Option::<String>::None);
    let (settings_adv_open, set_settings_adv_open) = signal(false);
    let (settings_fold, set_settings_fold) = signal("");
    let (confirm_del_csv, set_confirm_del_csv) = signal(false);
    let (active_session, set_active_session) = signal(Option::<SessionState>::None);
    let (summary_session, set_summary_session) = signal(Option::<SessionState>::None);
    let (screen, set_screen) = signal(Screen::Home);
    let (feedback, set_feedback) = signal(Option::<FeedbackState>::None);
    // `session_id:card_guid` of introductions already shown (not persisted).
    let (intro_seen, set_intro_seen) = signal(HashSet::<String>::new());
    let (typed_answer, set_typed_answer) = signal(String::new());
    let (force_mcq, set_force_mcq) = signal(false);
    let (options_revealed, set_options_revealed) = signal(true);
    let (recall_timer_handle, set_recall_timer_handle) = signal(0_i32);
    let (last_back_ms, set_last_back_ms) = signal(0_i64);
    let (exit_toast, set_exit_toast) = signal(false);
    let (exit_toast_handle, set_exit_toast_handle) = signal(0_i32);
    let (last_spoken_key, set_last_spoken_key) = signal(String::new());
    let (loading, set_loading) = signal(true);
    let (banner_msg, set_banner_msg) = signal(Option::<String>::None);
    let (new_version, set_update) = signal(Option::<AppUpdate>::None);
    let (banner_timer_handle, set_banner_timer_handle) = signal(0_i32);
    let (csv_draft, set_csv_draft) = signal(Option::<CsvDraft>::None);
    let (csv_imported_count, set_csv_imported_count) = signal(0_usize);
    let (extra_new_today, set_extra_new_today) = signal(0_usize);
    // Commute / Audio Shadowing Mode signals (v0.9.0)
    let (commute_state, set_commute_state) = signal(platform::CommuteLiveState::default());
    let (commute_tracks, set_commute_tracks) = signal(Vec::<CommuteTrack>::new());
    let (commute_voices, set_commute_voices) = signal(platform::OfflineVoiceStatus::default());
    let (commute_source_kind, set_commute_source_kind) = signal("learned".to_string());
    let (commute_lesson, set_commute_lesson) = signal(String::new());
    let (commute_rate, set_commute_rate) = signal(1.0_f32);
    let (commute_pause_ms, set_commute_pause_ms) = signal(2500_u32);
    let (commute_repeat_jp, set_commute_repeat_jp) = signal(1_u32);
    let (commute_include_ex, set_commute_include_ex) = signal(false);
    let (commute_shuffle, set_commute_shuffle) = signal(false);
    let (commute_timer_min, set_commute_timer_min) = signal(0_u32);
    let (commute_streak_day, set_commute_streak_day) = signal(-1_i64);
    // Particle Cloze AI & Kanji Confuser AI signals (v0.9.0)
    let (show_particle_ai, set_show_particle_ai) = signal(false);
    let (ai_busy_particles, set_ai_busy_particles) = signal(false);
    let (ai_particle_count, set_ai_particle_count) = signal(5_usize);
    let (ai_particle_focus, set_ai_particle_focus) = signal(String::new());
    let (ai_busy_confuser, set_ai_busy_confuser) = signal(false);
    let (confuser_ai_tip, set_confuser_ai_tip) = signal(Option::<String>::None);
    let (voice_catalog, set_voice_catalog) = signal(platform::VoiceCatalog::default());
    let (commute_opts_open, set_commute_opts_open) = signal(false);
    // Batch AI Mnemonic generator signals (v0.9.1)
    let (ai_batch_progress, set_ai_batch_progress) = signal(Option::<(usize, usize)>::None);
    let (ai_batch_cancel, set_ai_batch_cancel) = signal(false);
    let (ai_batch_label, set_ai_batch_label) = signal(String::new());
    let (ai_batch_items, set_ai_batch_items) = signal(Vec::<ai_screens::BatchItem>::new());
    let (ai_batch_saved, set_ai_batch_saved) = signal(HashSet::<String>::new());
    // A1 sheet (card guid), A6 sheet and the A5 key state.
    let (ai_sheet, set_ai_sheet) = signal(Option::<String>::None);
    let (ai_need_key, set_ai_need_key) = signal(false);
    let (ai_settings_return, set_ai_settings_return) = signal(Screen::Settings);
    let (ai_key_status, set_ai_key_status) = signal(Option::<Result<(), String>>::None);
    let (confirm_del_key, set_confirm_del_key) = signal(false);
    // A2 draft: the card, the word it was confused with (if that is the question) and the text.
    let (story_guid, set_story_guid) = signal(String::new());
    let (story_other, set_story_other) = signal(Option::<String>::None);
    let (story_draft, set_story_draft) = signal(String::new());
    let (story_seq, set_story_seq) = signal(0_u32);
    // A3: (lesson tag, lesson label), words already in it, and results the user unticked.
    let (ai_cards_lesson, set_ai_cards_lesson) = signal((String::new(), String::new()));
    let (ai_cards_existing, set_ai_cards_existing) = signal(Vec::<String>::new());
    let (ai_unchecked, set_ai_unchecked) = signal(HashSet::<String>::new());

    // `shadowed`: imported copies of deck rows the pack already shows.
    let merge_card_lists = |base: Vec<Card>, mut custom: Vec<Card>, shadowed: HashSet<String>| {
        custom.retain(|c| !shadowed.contains(&c.guid));
        if custom.is_empty() {
            return base;
        }
        let mut custom_map: std::collections::HashMap<String, Card> =
            custom.iter().map(|c| (c.guid.clone(), c.clone())).collect();
        let mut combined: Vec<Card> = base
            .into_iter()
            .map(|b| custom_map.remove(&b.guid).unwrap_or(b))
            .collect();
        for c in custom {
            if let Some(remaining) = custom_map.remove(&c.guid) {
                combined.push(remaining);
            }
        }
        combined
    };

    let all_cards =
        move || merge_card_lists(base_cards.get(), custom_cards.get(), pack_shadowed.get());

    let all_cards_untracked = move || {
        merge_card_lists(
            base_cards.get_untracked(),
            custom_cards.get_untracked(),
            pack_shadowed.get_untracked(),
        )
    };

    let deepseek_key = move || {
        settings
            .get()
            .get("deepseek_api_key")
            .cloned()
            .unwrap_or_default()
    };
    let deepseek_key_untracked = move || {
        settings
            .get_untracked()
            .get("deepseek_api_key")
            .cloned()
            .unwrap_or_default()
    };
    let tts_voice_jp = move || {
        settings
            .get()
            .get("tts_voice_jp")
            .cloned()
            .unwrap_or_default()
    };
    let tts_voice_jp_untracked = move || {
        settings
            .get_untracked()
            .get("tts_voice_jp")
            .cloned()
            .unwrap_or_default()
    };
    let tts_voice_id = move || {
        settings
            .get()
            .get("tts_voice_id")
            .cloned()
            .unwrap_or_default()
    };
    let tts_voice_id_untracked = move || {
        settings
            .get_untracked()
            .get("tts_voice_id")
            .cloned()
            .unwrap_or_default()
    };
    let commute_id_rate = move || {
        settings
            .get()
            .get("commute_id_rate")
            .and_then(|v| v.parse::<f32>().ok())
            .unwrap_or(1.2)
    };
    let commute_id_rate_untracked = move || {
        settings
            .get_untracked()
            .get("commute_id_rate")
            .and_then(|v| v.parse::<f32>().ok())
            .unwrap_or(1.2)
    };

    let commute_quiz_on =
        move || settings.with(|m| m.get(KEY_COMMUTE_QUIZ).is_some_and(|v| v == "1"));
    let commute_follow_on =
        move || settings.with(|m| m.get(KEY_COMMUTE_FOLLOW).is_some_and(|v| v == "1"));

    let new_per_day = move || {
        settings
            .get()
            .get("new_per_day")
            .and_then(|v| v.parse::<usize>().ok())
            .unwrap_or(10)
    };
    let session_size = move || {
        settings
            .get()
            .get("session_size")
            .and_then(|v| v.parse::<usize>().ok())
            .unwrap_or(20)
    };
    let recall_mode = move || -> String {
        let s = settings.get();
        if let Some(m) = s.get("recall_mode") {
            return m.clone();
        }
        if s.get("recall_first")
            .is_some_and(|v| v == "1" || v == "true")
        {
            return "tap".to_string();
        }
        "off".to_string()
    };
    let schedule_recall_reveal = move || {
        platform::clear_timeout(recall_timer_handle.get_untracked());
        set_recall_timer_handle.set(0);
        match recall_mode().as_str() {
            "tap" => set_options_revealed.set(false),
            "2s" => {
                set_options_revealed.set(false);
                let h = platform::set_timeout_ms(2000, move || {
                    set_options_revealed.set(true);
                });
                set_recall_timer_handle.set(h);
            }
            "3s" => {
                set_options_revealed.set(false);
                let h = platform::set_timeout_ms(3000, move || {
                    set_options_revealed.set(true);
                });
                set_recall_timer_handle.set(h);
            }
            _ => set_options_revealed.set(true),
        }
    };
    let auto_tts = move || {
        settings
            .get()
            .get("auto_tts")
            .map(|v| v != "0" && v != "false")
            .unwrap_or(true)
    };
    let srs_mode = move || {
        settings
            .get()
            .get("srs_mode")
            .map(|v| SrsMode::from_setting(v))
            .unwrap_or(SrsMode::Classic)
    };
    let srs_mode_untracked = move || {
        settings
            .get_untracked()
            .get("srs_mode")
            .map(|v| SrsMode::from_setting(v))
            .unwrap_or(SrsMode::Classic)
    };
    let typing_mode = move || {
        settings
            .get()
            .get("typing_mode")
            .is_some_and(|v| v == "1" || v == "true")
    };
    let typing_mode_untracked = move || {
        settings
            .get_untracked()
            .get("typing_mode")
            .is_some_and(|v| v == "1" || v == "true")
    };
    let rest_days =
        move || settings.with(|m| parse_rest_days(m.get(KEY_REST_DAYS).map_or("", String::as_str)));
    let notif_enabled = move || {
        settings
            .get()
            .get("notif_enabled")
            .is_some_and(|v| v == "1" || v == "true")
    };
    let notif_time = move || {
        settings
            .get()
            .get("notif_time")
            .cloned()
            .filter(|s| s.len() == 5 && s.contains(':'))
            .unwrap_or_else(|| "20:00".to_string())
    };
    let notif_days_csv = move || {
        settings
            .get()
            .get("notif_days")
            .cloned()
            .unwrap_or_else(|| "1,2,3,4,5,6,7".to_string())
    };
    let notif_body = move || {
        let draft = notif_msg_input.get();
        if !draft.trim().is_empty() {
            return draft;
        }
        settings
            .get()
            .get("notif_body")
            .cloned()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| i18n::SETTINGS_NOTIF_DEFAULT_MSG.to_string())
    };
    let (system_dark, set_system_dark) = signal(platform::system_prefers_dark());
    platform::watch_system_dark(move |dark| set_system_dark.set(dark));
    let theme_pref = move || {
        settings
            .get()
            .get("theme")
            .cloned()
            .unwrap_or_else(|| "washi".to_string())
    };
    let is_dusk = move || match theme_pref().as_str() {
        "dusk" => true,
        "auto" => system_dark.get(),
        _ => false,
    };
    let furigana_mode = move || {
        settings
            .get()
            .get("furigana_mode")
            .cloned()
            .unwrap_or_else(|| "smart".to_string())
    };
    let custom_particles = move || -> Vec<ParticleItem> {
        settings
            .get()
            .get("custom_particles_json")
            .and_then(|raw| serde_json::from_str::<Vec<ParticleItem>>(raw).ok())
            .unwrap_or_default()
    };
    let custom_particles_untracked = move || -> Vec<ParticleItem> {
        settings
            .get_untracked()
            .get("custom_particles_json")
            .and_then(|raw| serde_json::from_str::<Vec<ParticleItem>>(raw).ok())
            .unwrap_or_default()
    };
    let mastered_kanji_set = move || -> HashSet<char> {
        let revs = reviews.get();
        let by_c = group_reviews_by_card(&revs);
        let now = platform::now_ms();
        let mode = srs_mode();
        let mut set = HashSet::new();
        for c in all_cards() {
            if c.kind != Kind::Kanji {
                continue;
            }
            let evs = by_c.get(c.guid.as_str()).map(Vec::as_slice).unwrap_or(&[]);
            if derive_state_with_mode(evs, now, mode, platform::tz_offset_minutes()).mastered {
                for ch in c.term.chars() {
                    if ('\u{4E00}'..='\u{9FFF}').contains(&ch) {
                        set.insert(ch);
                    }
                }
            }
        }
        set
    };

    let speak_card_auto = move |guid: &str| {
        if !auto_tts() {
            return;
        }
        if let Some(card) = all_cards_untracked().into_iter().find(|c| c.guid == guid) {
            let is_kanji = card.kind == Kind::Kanji;
            let r_kana = card.reading_kana.clone();
            let fallback = if !r_kana.is_empty() {
                r_kana.clone()
            } else {
                card.term.clone()
            };
            spawn_local(async move {
                platform::tts_stop().await;
                if is_kanji {
                    let seq = extract_kanji_tts_readings(&r_kana);
                    if !seq.is_empty() {
                        platform::tts_speak_sequence(&seq, 450).await;
                        return;
                    }
                }
                platform::tts_speak(&fallback).await;
            });
        }
    };

    let open_detail_in_context = move |guid: String, context_guids: Vec<String>| {
        platform::haptic_tap();
        let existing_note = user_notes
            .get_untracked()
            .get(&guid)
            .map(|n| n.note.clone())
            .unwrap_or_default();
        set_note_draft.set(existing_note);
        set_detail_note_open.set(false);
        set_furi_revealed.set(false);
        set_detail_context_guids.set(context_guids);
        set_detail_return.set(match screen.get_untracked() {
            Screen::Progress => Screen::Progress,
            Screen::Detail => detail_return.get_untracked(),
            _ => Screen::Browse,
        });
        set_detail_stack.set(vec![guid.clone()]);
        set_screen.set(Screen::Detail);
        platform::scroll_content_to_top();
        speak_card_auto(&guid);
    };

    let navigate_detail_to = move |guid: String| {
        platform::haptic_tap();
        let existing_note = user_notes
            .get_untracked()
            .get(&guid)
            .map(|n| n.note.clone())
            .unwrap_or_default();
        set_note_draft.set(existing_note);
        set_detail_note_open.set(false);
        set_furi_revealed.set(false);
        set_detail_stack.set(vec![guid.clone()]);
        platform::scroll_content_to_top();
        speak_card_auto(&guid);
    };

    let push_detail = move |guid: String| {
        platform::haptic_tap();
        let existing_note = user_notes
            .get_untracked()
            .get(&guid)
            .map(|n| n.note.clone())
            .unwrap_or_default();
        set_note_draft.set(existing_note);
        set_detail_note_open.set(false);
        set_furi_revealed.set(false);
        set_detail_stack.update(|st| {
            if st.last().map(String::as_str) != Some(guid.as_str()) {
                st.push(guid);
            }
        });
    };

    let exit_drill_now = move || {
        platform::haptic_tap();
        platform::clear_timeout(recall_timer_handle.get_untracked());
        set_recall_timer_handle.set(0);
        set_feedback.set(None);
        set_typed_answer.set(String::new());
        set_force_mcq.set(false);
        set_confirm_exit_drill.set(false);
        // A session left before its first answer is not worth resuming.
        if let Some(sess) = active_session.get_untracked()
            && sess.current_index == 0
            && !sess.answered
        {
            set_active_session.set(None);
            let sid = sess.session_id;
            let now = platform::now_ms();
            spawn_local(async move {
                let _ = platform::db_finish_session(&sid, now).await;
            });
        }
        set_screen.set(drill_return.get_untracked());
    };

    let handle_back = move || {
        if more_open.get_untracked()
            || free_open.get_untracked()
            || weak_prompt.with_untracked(Option::is_some)
        {
            set_more_open.set(false);
            set_free_open.set(false);
            set_weak_prompt.set(None);
            return;
        }
        if picker.with_untracked(Option::is_some) {
            set_picker.set(None);
            return;
        }
        if exam_sheet.get_untracked() {
            set_exam_sheet.set(false);
            return;
        }
        if known_confirm.get_untracked().is_some() {
            set_known_confirm.set(None);
            return;
        }
        if ai_sheet.get_untracked().is_some()
            || ai_need_key.get_untracked()
            || confirm_del_key.get_untracked()
        {
            set_ai_sheet.set(None);
            set_ai_need_key.set(false);
            set_confirm_del_key.set(false);
            return;
        }
        match screen.get_untracked() {
            Screen::Detail => {
                let popped_to_prev = detail_stack.get_untracked().len() > 1;
                if popped_to_prev {
                    set_detail_stack.update(|st| {
                        st.pop();
                    });
                } else {
                    set_detail_stack.set(Vec::new());
                    set_screen.set(detail_return.get_untracked());
                }
            }
            Screen::Browse => {
                if select_mode.get_untracked() {
                    set_select_mode.set(false);
                    set_selected_guids.set(HashSet::new());
                } else if browse_lesson.get_untracked().is_some() {
                    set_browse_lesson.set(None);
                } else if !browse_query.get_untracked().trim().is_empty() {
                    set_browse_query.set(String::new());
                    set_browse_limit.set(50);
                } else {
                    set_screen.set(Screen::Home);
                }
            }
            Screen::Settings => {
                if confirm_del_csv.get_untracked() {
                    set_confirm_del_csv.set(false);
                } else {
                    set_screen.set(Screen::Home);
                }
            }
            Screen::Pack => set_screen.set(Screen::Settings),
            Screen::PackDone => set_screen.set(Screen::Settings),
            Screen::CsvPreview | Screen::CsvDone => {
                set_screen.set(Screen::Settings);
            }
            Screen::AiDraft => {
                set_story_seq.update(|v| *v += 1);
                set_ai_busy_mnemonic.set(false);
                set_screen.set(Screen::Detail);
            }
            Screen::AiSettings => set_screen.set(ai_settings_return.get_untracked()),
            Screen::AiCards | Screen::AiBatch => set_screen.set(Screen::Browse),
            Screen::Drill => {
                if confirm_exit_drill.get_untracked() {
                    set_confirm_exit_drill.set(false);
                } else {
                    set_confirm_exit_drill.set(true);
                }
            }
            Screen::Summary => {
                set_screen.set(drill_return.get_untracked());
            }
            Screen::Progress => set_screen.set(Screen::Home),
            Screen::Commute => {
                // Keep Commute audio playing in background (Mini-Player appears on Home)
                set_screen.set(Screen::Home);
            }
            Screen::Home => {
                let now = platform::now_ms();
                let prev = last_back_ms.get_untracked();
                if now - prev <= 2000 {
                    platform::exit_app();
                } else {
                    set_last_back_ms.set(now);
                    set_exit_toast.set(true);
                    platform::clear_timeout(exit_toast_handle.get_untracked());
                    let h = platform::set_timeout_ms(2000, move || {
                        set_exit_toast.set(false);
                        set_exit_toast_handle.set(0);
                    });
                    set_exit_toast_handle.set(h);
                }
            }
        }
    };

    // Auto-clear transient banner whenever user navigates to a different screen
    Effect::new(move |prev_screen: Option<Screen>| {
        let cur = screen.get();
        if let Some(prev) = prev_screen
            && prev != cur
        {
            platform::clear_timeout(banner_timer_handle.get_untracked());
            set_banner_timer_handle.set(0);
            set_banner_msg.set(None);
        }
        cur
    });

    // Auto-dismiss transient toast after 3.5 seconds (user can still tap to close early)
    Effect::new(move |_| {
        platform::clear_timeout(banner_timer_handle.get_untracked());
        if banner_msg.get().is_some() {
            let h = platform::set_timeout_ms(3500, move || {
                set_banner_msg.set(None);
                set_banner_timer_handle.set(0);
            });
            set_banner_timer_handle.set(h);
        } else {
            set_banner_timer_handle.set(0);
        }
    });

    // Escape closes an open sheet or dialog, the same way the Android back button does.
    let _ = window_event_listener(leptos::ev::keydown, move |ev| {
        let sheet_open = more_open.get_untracked()
            || free_open.get_untracked()
            || weak_prompt.with_untracked(Option::is_some)
            || picker.with_untracked(Option::is_some)
            || exam_sheet.get_untracked()
            || known_confirm.with_untracked(Option::is_some)
            || ai_sheet.with_untracked(Option::is_some)
            || ai_need_key.get_untracked()
            || confirm_del_key.get_untracked()
            || confirm_exit_drill.get_untracked();
        if sheet_open && ev.key() == "Escape" {
            handle_back();
        }
    });

    // Load SQLite reviews, settings, custom CSV cards, and active session on startup
    Effect::new(move |_| {
        platform::register_back_handler(handle_back);
        platform::register_commute_listener(move |st| {
            let cur_idx = st.index;
            let active = st.active;
            let completed = st.completed_count;
            let cur_guid = st.current_guid.clone();
            set_commute_state.set(st);
            // Save resume index per active playlist source
            if active {
                let src_key = match commute_source_kind.get_untracked().as_str() {
                    "lesson" => format!("commute_pos_les_{}", commute_lesson.get_untracked()),
                    "leech" => "commute_pos_leech".to_string(),
                    _ => "commute_pos_learned".to_string(),
                };
                let idx_s = cur_idx.to_string();
                set_settings.update(|m| {
                    m.insert(src_key.clone(), idx_s.clone());
                });
                spawn_local(async move {
                    let _ = platform::db_set_setting(&src_key, &idx_s).await;
                });
            }
            // After >= 5 completed cards in Commute Mode, record lightweight shadowing streak event
            if completed >= 5 {
                let now = platform::now_ms();
                let tz = platform::tz_offset_minutes();
                let today = study_day_index(now, tz);
                if commute_streak_day.get_untracked() != today {
                    let revs_now = reviews.get_untracked();
                    let already_studied = has_studied_today(&revs_now, now, tz);
                    set_commute_streak_day.set(today);
                    if !already_studied {
                        let guid = if cur_guid.is_empty() {
                            "kotodama:shadowing".to_string()
                        } else {
                            cur_guid
                        };
                        let ev = make_shadowing_streak_event(guid, now);
                        set_reviews.update(|r| r.push(ev.clone()));
                        let s_map = settings.get_untracked();
                        let notif_cfg = if s_map
                            .get("notif_enabled")
                            .is_some_and(|v| v == "1" || v == "true")
                        {
                            let t_str = s_map
                                .get("notif_time")
                                .cloned()
                                .filter(|s| s.len() == 5 && s.contains(':'))
                                .unwrap_or_else(|| "20:00".to_string());
                            let mut parts = t_str.split(':');
                            let h = parts
                                .next()
                                .and_then(|s| s.parse::<u32>().ok())
                                .unwrap_or(20)
                                .min(23);
                            let m = parts
                                .next()
                                .and_then(|s| s.parse::<u32>().ok())
                                .unwrap_or(0)
                                .min(59);
                            let days_csv = s_map
                                .get("notif_days")
                                .cloned()
                                .unwrap_or_else(|| "1,2,3,4,5,6,7".to_string());
                            let body = s_map
                                .get("notif_body")
                                .cloned()
                                .filter(|s| !s.trim().is_empty())
                                .unwrap_or_else(|| i18n::SETTINGS_NOTIF_DEFAULT_MSG.to_string());
                            Some((h, m, days_csv, body))
                        } else {
                            None
                        };
                        spawn_local(async move {
                            toast_save_err(platform::db_insert_review(&ev).await, set_banner_msg);
                            if let Some((h, m, days_csv, body)) = notif_cfg {
                                let _ = platform::notif_sync_schedule(
                                    true,
                                    h,
                                    m,
                                    &days_csv,
                                    &body,
                                    true,
                                    &rest_offsets(&s_map, now),
                                )
                                .await;
                            }
                        });
                    }
                }
            }
        });
        spawn_local(async move {
            // Check ja-JP TTS availability for Listening mode (T3.7) & load device voice catalog
            let jp_ok = platform::tts_is_japanese_available().await;
            let catalog = platform::commute_list_voices().await;
            let has_jp = jp_ok || !catalog.jp.is_empty();
            set_tts_jp_ok.set(has_jp);
            set_voice_catalog.set(catalog);
            // Load static M2 content.json bundle (Kana + Kanji + Kotoba)
            if let Ok(raw) = platform::load_content_json().await
                && let Ok(parsed) = parse_content_json(&raw)
                && !parsed.is_empty()
            {
                set_content_cards.set(parsed);
            }
            match platform::db_open().await {
                Ok(()) => {
                    if let Ok(revs) = platform::db_load_reviews().await {
                        set_reviews.set(effective_reviews(revs));
                    }
                    if let Ok(notes) = platform::db_load_user_notes().await {
                        let map: BTreeMap<String, UserNote> = notes
                            .into_iter()
                            .map(|n| (n.card_guid.clone(), n))
                            .collect();
                        set_user_notes.set(map);
                    }
                    if let Ok(sets) = platform::db_load_settings().await {
                        // Restore today's bonus quota if it matches today's local day
                        let now_boot = platform::now_ms();
                        let tz_boot = platform::tz_offset_minutes();
                        let today_key = study_day_index(now_boot, tz_boot).to_string();
                        if sets.get("extra_new_day").map(String::as_str) == Some(today_key.as_str())
                            && let Some(n) = sets
                                .get("extra_new_count")
                                .and_then(|v| v.parse::<usize>().ok())
                        {
                            set_extra_new_today.set(n);
                        }
                        // Refresh 14-day smart reminder horizon silently on app launch (v0.8.0)
                        if sets
                            .get("notif_enabled")
                            .is_some_and(|v| v == "1" || v == "true")
                        {
                            let t_str = sets
                                .get("notif_time")
                                .cloned()
                                .filter(|s| s.len() == 5 && s.contains(':'))
                                .unwrap_or_else(|| "20:00".to_string());
                            let mut parts = t_str.split(':');
                            let h = parts
                                .next()
                                .and_then(|s| s.parse::<u32>().ok())
                                .unwrap_or(20)
                                .min(23);
                            let m = parts
                                .next()
                                .and_then(|s| s.parse::<u32>().ok())
                                .unwrap_or(0)
                                .min(59);
                            let days_csv = sets
                                .get("notif_days")
                                .cloned()
                                .unwrap_or_else(|| "1,2,3,4,5,6,7".to_string());
                            let body = sets
                                .get("notif_body")
                                .cloned()
                                .filter(|s| !s.trim().is_empty())
                                .unwrap_or_else(|| i18n::SETTINGS_NOTIF_DEFAULT_MSG.to_string());
                            let skip_today =
                                has_studied_today(&reviews.get_untracked(), now_boot, tz_boot);
                            let _ = platform::notif_sync_schedule(
                                true,
                                h,
                                m,
                                &days_csv,
                                &body,
                                skip_today,
                                &rest_offsets(&sets, now_boot),
                            )
                            .await;
                        }
                        if let Some(vjp) = sets.get("tts_voice_jp") {
                            platform::tts_set_preferred_voice_jp(vjp);
                        }
                        if sets.get(KEY_UPDATE_CHECK).is_none_or(|v| v != "0") {
                            // Silent when offline: the app works without it.
                            spawn_local(async move {
                                if let Ok(found) = find_update().await {
                                    set_update.set(found);
                                }
                            });
                        }
                        set_settings.set(sets);
                    }
                    match platform::db_load_private_pack().await {
                        Ok(pack) => set_private_pack.set(pack),
                        Err(e) => set_banner_msg.set(Some(i18n::err_pack(&e))),
                    }
                    if let Ok(custom) = platform::db_load_custom_cards().await {
                        if !custom.is_empty() {
                            set_selected_mode.set(SessionKind::Mixed);
                        }
                        set_custom_cards.set(custom);
                    }
                    if let Ok(Some(mut sess)) = platform::db_load_active_session().await {
                        // Prune any cards already marked known from a previously saved session (v0.8.2)
                        let revs_boot = reviews.get_untracked();
                        let by_c = group_reviews_by_card(&revs_boot);
                        let now_s = platform::now_ms();
                        let known_set: HashSet<String> = by_c
                            .iter()
                            .filter_map(|(guid, evs)| {
                                let st = derive_state_with_mode(
                                    evs,
                                    now_s,
                                    SrsMode::Classic,
                                    platform::tz_offset_minutes(),
                                );
                                is_known_suspended(&st).then(|| (*guid).to_string())
                            })
                            .collect();
                        // Practice saved earlier must not bring back cards above the target.
                        let mut known_set = known_set;
                        let sid = sess.session_id.as_str();
                        if sid.starts_with("s_")
                            || sid.starts_with("sub_")
                            || sid.starts_with("listen_")
                            || sid.starts_with("leech_")
                            || (sid.starts_with("fp_") && !sid.starts_with("fp_missed_"))
                        {
                            let target = settings.with_untracked(progress::target_level);
                            known_set.extend(
                                all_cards_untracked()
                                    .into_iter()
                                    .filter(|c| !level_in_target(&c.jlpt_display, target))
                                    .map(|c| c.guid),
                            );
                        }
                        if prune_session_known_cards(&mut sess, &known_set) {
                            set_active_session.set(Some(sess));
                        } else {
                            let sid = sess.session_id.clone();
                            set_active_session.set(None);
                            let _ = platform::db_finish_session(&sid, now_s).await;
                        }
                    }
                }
                Err(e) => {
                    set_banner_msg.set(Some(i18n::err_open_db(&e)));
                }
            }
            set_loading.set(false);
        });
    });

    // Auto-play TTS when a Japanese-prompt or Listening drill question appears
    Effect::new(move |_| {
        if screen.get() != Screen::Drill || feedback.get().is_some() {
            return;
        }
        let Some(sess) = active_session.get() else {
            return;
        };
        let Some(q) = sess.questions.get(sess.current_index) else {
            return;
        };
        let is_listening = q.qtype == QType::Listening;
        if !is_listening && !auto_tts() {
            return;
        }
        // Never auto-play reading answers before the user answers reading-quiz questions
        // (KanjiInWordReading / TermToReading) so audio never spoils the answer (v0.8.1).
        let can_speak = matches!(
            q.qtype,
            QType::KanaToRomaji | QType::TermToMeaning | QType::Listening
        );
        if !can_speak {
            return;
        }
        let key = format!("{}:{}", sess.session_id, sess.current_index);
        if last_spoken_key.get_untracked() == key {
            return;
        }
        set_last_spoken_key.set(key);
        let txt = if is_listening {
            q.prompt.clone()
        } else {
            let cards_vec = all_cards_untracked();
            cards_vec
                .iter()
                .find(|c| c.guid == q.card_guid)
                .map(|c| {
                    if !c.reading_kana.is_empty() {
                        c.reading_kana.clone()
                    } else {
                        c.term.clone()
                    }
                })
                .unwrap_or_else(|| q.prompt.clone())
        };
        if !txt.is_empty() {
            spawn_local(async move {
                platform::tts_speak(&txt).await;
            });
        }
    });

    let update_setting = move |key: &'static str, value: String| {
        set_settings.update(|map| {
            map.insert(key.to_string(), value.clone());
        });
        spawn_local(async move {
            if let Err(e) = platform::db_set_setting(key, &value).await {
                set_banner_msg.set(Some(i18n::err_save_settings(&e)));
            }
        });
    };

    let add_bonus_quota = move || {
        let next = extra_new_today.get_untracked() + 10;
        let today_key =
            study_day_index(platform::now_ms(), platform::tz_offset_minutes()).to_string();
        set_extra_new_today.set(next);
        update_setting("extra_new_day", today_key);
        update_setting("extra_new_count", next.to_string());
    };

    let daily_cards_untracked = move || {
        let target = settings.with_untracked(progress::target_level);
        daily_scope(all_cards_untracked(), target)
    };

    let filtered_pool_untracked = move || {
        let mut combined = daily_cards_untracked();
        let mode = selected_mode.get_untracked();
        let kf = kana_filter.get_untracked();
        let lf = level_filter.get_untracked();
        if mode == SessionKind::Kana && kf != KanaFilter::All {
            let tag = if kf == KanaFilter::Hiragana {
                "hiragana"
            } else {
                "katakana"
            };
            combined.retain(|c| c.kind == Kind::Kana && c.kana_script_tag() == Some(tag));
        } else if mode == SessionKind::Kanji && lf != JlptFilter::All {
            let lv = if lf == JlptFilter::N5 { "N5" } else { "N4" };
            // Retain non-Kanji (Kotoba) so KanjiInWordReading (D-017) can resolve related_kotoba
            combined.retain(|c| c.kind != Kind::Kanji || c.jlpt_display == lv);
        } else if mode == SessionKind::Kotoba && lf != JlptFilter::All {
            let lv = if lf == JlptFilter::N5 { "N5" } else { "N4" };
            combined.retain(|c| c.kind != Kind::Kotoba || c.jlpt_display == lv);
        }
        combined
    };

    let stop_commute_if_active = move || {
        if commute_state.get_untracked().active {
            spawn_local(async move {
                platform::commute_stop().await;
            });
        }
    };

    let start_session_sized = move |size: usize| {
        stop_commute_if_active();
        let now = platform::now_ms();
        let cfg = DrillConfig {
            session_size: size,
            new_per_day: new_per_day(),
            tz_offset_minutes: platform::tz_offset_minutes(),
            extra_new_today: extra_new_today.get_untracked(),
            srs_mode: srs_mode_untracked(),
            typing_mode: typing_mode_untracked(),
        };
        let sid = format!("s_{now}");
        let seed = (now as u64) ^ 0x5A17_C0DE;
        let cards_vec = filtered_pool_untracked();
        let revs_vec = reviews.get_untracked();
        let mode = selected_mode.get_untracked();
        if let Some(sess) = build_session(&cards_vec, &revs_vec, mode, now, &cfg, seed, sid) {
            platform::haptic_tap();
            set_drill_return.set(Screen::Home);
            set_feedback.set(None);
            set_last_spoken_key.set(String::new());
            set_active_session.set(Some(sess.clone()));
            schedule_recall_reveal();
            set_screen.set(Screen::Drill);
            spawn_local(async move {
                let _ = platform::db_save_session(&sess).await;
            });
        } else {
            set_banner_msg.set(Some(i18n::HOME_DONE_TITLE.to_string()));
        }
    };

    let start_new_session = move || start_session_sized(session_size());

    let start_free_sized = move |size: usize| {
        stop_commute_if_active();
        let now = platform::now_ms();
        let sid = format!("fp_{now}");
        let seed = (now as u64) ^ 0xF00D_CAFE;
        let cards_vec = filtered_pool_untracked();
        let revs_vec = reviews.get_untracked();
        let mode = selected_mode.get_untracked();
        if let Some(sess) =
            build_free_practice_session(&cards_vec, &revs_vec, mode, now, size, seed, sid)
        {
            platform::haptic_tap();
            set_drill_return.set(Screen::Home);
            set_feedback.set(None);
            set_last_spoken_key.set(String::new());
            set_active_session.set(Some(sess.clone()));
            schedule_recall_reveal();
            set_screen.set(Screen::Drill);
            spawn_local(async move {
                let _ = platform::db_save_session(&sess).await;
            });
        } else {
            set_banner_msg.set(Some(i18n::BROWSE_ALL_KNOWN_MSG.to_string()));
        }
    };

    let start_subset_srs = move |subset_cards: Vec<Card>, kind: SessionKind| {
        stop_commute_if_active();
        if subset_cards.is_empty() {
            return;
        }
        let now = platform::now_ms();
        let sid = format!("sub_{now}");
        let seed = (now as u64) ^ 0x1E55_5A50;
        let all_vec = all_cards_untracked();
        let revs_vec = reviews.get_untracked();
        if let Some(sess) = build_subset_srs_session(
            &subset_cards,
            &all_vec,
            &revs_vec,
            kind,
            now,
            session_size(),
            seed,
            sid,
            srs_mode_untracked(),
            typing_mode_untracked(),
            platform::tz_offset_minutes(),
            new_per_day() + extra_new_today.get_untracked(),
        ) {
            platform::haptic_tap();
            set_drill_return.set(Screen::Browse);
            set_last_drill_cards.set(subset_cards);
            set_last_drill_kind.set(kind);
            set_confirm_exit_drill.set(false);
            set_feedback.set(None);
            set_last_spoken_key.set(String::new());
            set_active_session.set(Some(sess.clone()));
            schedule_recall_reveal();
            set_screen.set(Screen::Drill);
            spawn_local(async move {
                let _ = platform::db_save_session(&sess).await;
            });
        } else {
            set_banner_msg.set(Some(i18n::BROWSE_ALL_KNOWN_MSG.to_string()));
        }
    };

    let start_leech_drill = move || {
        stop_commute_if_active();
        let now = platform::now_ms();
        let sid = format!("leech_{now}");
        let seed = (now as u64) ^ 0x1EEC_4000;
        let cards_vec = daily_cards_untracked();
        let revs_vec = reviews.get_untracked();
        if let Some(sess) = build_leech_session_with_mode(
            &cards_vec,
            &revs_vec,
            now,
            session_size(),
            seed,
            sid,
            srs_mode_untracked(),
            platform::tz_offset_minutes(),
        ) {
            platform::haptic_tap();
            set_drill_return.set(Screen::Home);
            set_feedback.set(None);
            set_last_spoken_key.set(String::new());
            set_active_session.set(Some(sess.clone()));
            schedule_recall_reveal();
            set_screen.set(Screen::Drill);
            spawn_local(async move {
                let _ = platform::db_save_session(&sess).await;
            });
        }
    };

    let start_confused_drill = move || {
        stop_commute_if_active();
        let now = platform::now_ms();
        let cards_vec = daily_cards_untracked();
        let pairs = settings.with_untracked(|map| progress::confused_pairs(&cards_vec, map));
        if let Some(sess) = build_confused_pairs_session(
            &cards_vec,
            &pairs,
            now,
            session_size(),
            (now as u64) ^ 0xC0F0_5ED0,
            format!("fp_pairs_{now}"),
        ) {
            platform::haptic_tap();
            set_drill_return.set(Screen::Progress);
            set_feedback.set(None);
            set_last_spoken_key.set(String::new());
            set_active_session.set(Some(sess.clone()));
            schedule_recall_reveal();
            set_screen.set(Screen::Drill);
            spawn_local(async move {
                let _ = platform::db_save_session(&sess).await;
            });
        }
    };

    let start_missed_review = move |wrong_guids: Vec<String>| {
        stop_commute_if_active();
        let now = platform::now_ms();
        let sid = format!("fp_missed_{now}");
        let seed = (now as u64) ^ 0xBAD0_C0DE;
        let cards_vec = all_cards_untracked();
        let asked = summary_session
            .get_untracked()
            .map(|s| s.questions)
            .unwrap_or_default();
        if let Some(sess) =
            build_missed_review_session(&wrong_guids, &asked, &cards_vec, now, seed, sid)
        {
            platform::haptic_tap();
            set_confirm_exit_drill.set(false);
            set_feedback.set(None);
            set_confuser_ai_tip.set(None);
            set_furi_revealed.set(false);
            set_last_spoken_key.set(String::new());
            set_active_session.set(Some(sess.clone()));
            schedule_recall_reveal();
            set_screen.set(Screen::Drill);
            spawn_local(async move {
                let _ = platform::db_save_session(&sess).await;
            });
        }
    };

    let start_listening_sized = move |size: usize| {
        stop_commute_if_active();
        if !tts_jp_ok.get_untracked() {
            set_banner_msg.set(Some(i18n::HOME_LISTENING_UNAVAILABLE.to_string()));
            return;
        }
        let now = platform::now_ms();
        let sid = format!("listen_{now}");
        let seed = (now as u64) ^ 0x1157_E100;
        let all_vec = daily_cards_untracked();
        let revs_vec = reviews.get_untracked();
        if let Some(sess) = build_listening_session(
            &all_vec,
            &revs_vec,
            now,
            &DrillConfig {
                session_size: size,
                new_per_day: new_per_day(),
                tz_offset_minutes: platform::tz_offset_minutes(),
                extra_new_today: extra_new_today.get_untracked(),
                srs_mode: srs_mode_untracked(),
                typing_mode: false,
            },
            seed,
            sid,
        ) {
            platform::haptic_tap();
            set_drill_return.set(Screen::Home);
            set_feedback.set(None);
            set_furi_revealed.set(false);
            set_last_spoken_key.set(String::new());
            set_active_session.set(Some(sess.clone()));
            schedule_recall_reveal();
            set_screen.set(Screen::Drill);
            spawn_local(async move {
                let _ = platform::db_save_session(&sess).await;
            });
        } else {
            set_banner_msg.set(Some(i18n::BROWSE_ALL_KNOWN_MSG.to_string()));
        }
    };

    let begin_cloze = move |sess: SessionState, back: Screen| {
        platform::haptic_tap();
        set_drill_return.set(back);
        set_last_drill_cards.set(Vec::new());
        set_confirm_exit_drill.set(false);
        set_feedback.set(None);
        set_confuser_ai_tip.set(None);
        set_furi_revealed.set(false);
        set_last_spoken_key.set(String::new());
        set_active_session.set(Some(sess.clone()));
        schedule_recall_reveal();
        set_screen.set(Screen::Drill);
        spawn_local(async move {
            let _ = platform::db_save_session(&sess).await;
        });
    };

    // Questions about deck patterns are asked once and not stored.
    let on_ai_pattern_cloze = move |level: &'static str, terms: Vec<String>| {
        let key = deepseek_key_untracked();
        if key.is_empty() {
            set_ai_need_key.set(true);
            return;
        }
        if terms.is_empty() {
            set_banner_msg.set(Some(i18n::PATTERN_AI_NONE.to_string()));
            return;
        }
        if ai_busy_particles.get_untracked() {
            return;
        }
        set_ai_busy_particles.set(true);
        spawn_local(async move {
            let sys = "Kamu guru tata bahasa Jepang untuk pelajar Indonesia. \
Balas HANYA objek JSON valid: {\"items\":[{\"particle\":\"〜によると\",\"distractors\":[\"〜に対して\",\"〜にとって\",\"〜について\"],\"sentence_furigana\":\"{天気予報|てんきよほう}【 ＿＿ 】、{明日|あした}は{雨|あめ}です。\",\"translation_id\":\"Menurut ramalan cuaca, besok hujan.\",\"tip_id\":\"によると menandai sumber informasi.\"}]}. \
ATURAN: tepat satu '【 ＿＿ 】' di tempat pola, furigana {kanji|kana} pada setiap kanji, dan hanya satu pilihan yang benar.";
            let usr = format!(
                "Buat satu soal isi kalimat tingkat {level} untuk tiap pola ini: {}. Isi \"particle\" persis dengan polanya. Kembalikan JSON.",
                terms.join("、")
            );
            match platform::ai_chat_json(&key, sys, &usr).await {
                Ok(raw) => {
                    let now = platform::now_ms();
                    let items = parse_cloze_reply(&raw, &format!("ai_pola_{level}_{now}"));
                    let size = items.len();
                    match build_cloze_session(items, now, size, now as u64, format!("pola_{now}")) {
                        Some(mut sess) => {
                            for q in &mut sess.questions {
                                q.qtype = QType::GrammarCloze;
                            }
                            begin_cloze(sess, Screen::Browse);
                        }
                        None => set_banner_msg.set(Some(i18n::AI_BAD_REPLY.to_string())),
                    }
                }
                Err(e) => set_banner_msg.set(Some(e)),
            }
            set_ai_busy_particles.set(false);
        });
    };

    let start_particle_drill_for = move |only: Option<String>, back: Screen| {
        stop_commute_if_active();
        let now = platform::now_ms();
        let sid = format!("part_{now}");
        let seed = (now as u64) ^ 0x9A27_1C1E;
        let custom = custom_particles_untracked();
        if let Some(sess) =
            build_particle_drill_session(&custom, only.as_deref(), now, session_size(), seed, sid)
        {
            begin_cloze(sess, back);
        }
    };

    let start_particle_drill = move || start_particle_drill_for(None, Screen::Browse);

    // `Some(n4)` drills conjugation, `None` the built-in sentence patterns.
    let start_grammar_drill = move |conjugation: Option<bool>| {
        stop_commute_if_active();
        let now = platform::now_ms();
        let cfg = DrillConfig {
            session_size: session_size(),
            new_per_day: new_per_day(),
            tz_offset_minutes: platform::tz_offset_minutes(),
            extra_new_today: extra_new_today.get_untracked(),
            srs_mode: srs_mode_untracked(),
            typing_mode: typing_mode_untracked(),
        };
        let revs = reviews.get_untracked();
        let seed = (now as u64) ^ 0x6A4A_4D41;
        let built = match conjugation {
            Some(n4) => {
                let pool = filtered_pool_untracked();
                let sid = if n4 {
                    format!("conj_n4_{now}")
                } else {
                    format!("conj_{now}")
                };
                build_conjugation_session(&pool, n4, &revs, now, &cfg, seed, sid)
            }
            None => build_grammar_session(&revs, now, &cfg, seed, format!("gram_{now}")),
        };
        let Some(sess) = built else {
            set_banner_msg.set(Some(i18n::GRAMMAR_EMPTY.to_string()));
            return;
        };
        platform::haptic_tap();
        set_drill_return.set(Screen::Browse);
        set_last_drill_cards.set(Vec::new());
        set_confirm_exit_drill.set(false);
        set_feedback.set(None);
        set_confuser_ai_tip.set(None);
        set_furi_revealed.set(false);
        set_last_spoken_key.set(String::new());
        set_active_session.set(Some(sess.clone()));
        schedule_recall_reveal();
        set_screen.set(Screen::Drill);
        spawn_local(async move {
            let _ = platform::db_save_session(&sess).await;
        });
    };

    let on_ai_generate_particles = move |_| {
        let key = deepseek_key_untracked();
        if key.is_empty() {
            set_ai_need_key.set(true);
            return;
        }
        let cnt = ai_particle_count.get_untracked();
        let focus = ai_particle_focus.get_untracked().trim().to_string();
        set_ai_busy_particles.set(true);
        spawn_local(async move {
            let sys = "Kamu adalah guru tata bahasa Jepang JLPT N5 untuk pelajar Indonesia. \
Balas HANYA objek JSON valid dengan format: \
{\"items\":[{\"particle\":\"で\",\"distractors\":[\"に\",\"を\",\"へ\"],\"sentence_furigana\":\"{図書館|としょかん}【 ＿＿ 】{勉強|べんきょう}します。\",\"translation_id\":\"Belajar di perpustakaan.\",\"tip_id\":\"Tempat berlangsungnya aksi aktif ditandai partikel で.\"}]}. \
ATURAN KETAT: (1) Kalimat WAJIB memiliki tepat satu '【 ＿＿ 】' di posisi partikel target dan markup furigana {kanji|kana} pada setiap kanji. \
(2) Ke-3 distractors TIDAK BOLEH ambigu dengan jawaban benar (misal JANGAN pernah memasangkan へ dan に pada kata kerja gerak!).";
            let mut usr = format!(
                "Buatkan {cnt} soal rumpang partikel dasar JLPT N5 yang jernih dan 100% tidak ambigu."
            );
            if !focus.is_empty() {
                usr.push_str(&format!(" Fokuskan latihan pada partikel/pola: {focus}."));
            }
            usr.push_str(" Kembalikan dalam JSON.");

            match platform::ai_chat_json(&key, sys, &usr).await {
                Ok(raw) => {
                    let new_items = parse_cloze_reply(&raw, &format!("ai_{}", platform::now_ms()));
                    let added = new_items.len();
                    let mut list = custom_particles_untracked();
                    // Newest questions first.
                    list.splice(0..0, new_items.into_iter().rev());
                    if added > 0 {
                        if let Ok(json) = serde_json::to_string(&list) {
                            update_setting("custom_particles_json", json);
                        }
                        set_show_particle_ai.set(false);
                        set_ai_particle_focus.set(String::new());
                        set_banner_msg.set(Some(i18n::particle_ai_saved(added)));
                    } else {
                        set_banner_msg.set(Some(i18n::AI_BAD_REPLY.to_string()));
                    }
                }
                Err(e) => set_banner_msg.set(Some(e)),
            }
            set_ai_busy_particles.set(false);
        });
    };

    let on_ai_confuser_tip = move |wrong_c: Card, right_c: Card| {
        let key = deepseek_key_untracked();
        if key.is_empty() {
            set_ai_need_key.set(true);
            return;
        }
        set_ai_busy_confuser.set(true);
        spawn_local(async move {
            match fetch_confuser_tip(&key, &wrong_c, &right_c).await {
                Ok(tip) => set_confuser_ai_tip.set(Some(tip)),
                Err(e) => set_banner_msg.set(Some(e)),
            }
            set_ai_busy_confuser.set(false);
        });
    };

    let start_batch_ai_mnemonics = move |target_cards: Vec<Card>,
                                         label: String,
                                         overwrite: bool| {
        let key = deepseek_key_untracked();
        if key.is_empty() {
            set_ai_need_key.set(true);
            return;
        }
        if ai_batch_progress.get_untracked().is_some() {
            set_screen.set(Screen::AiBatch);
            return;
        }
        let existing_notes = user_notes.get_untracked();
        let queue: Vec<Card> = target_cards
            .into_iter()
            .filter(|c| {
                overwrite
                    || existing_notes
                        .get(&c.guid)
                        .is_none_or(|n| n.note.trim().is_empty())
            })
            .collect();
        if queue.is_empty() {
            set_banner_msg.set(Some(i18n::AI_BATCH_NOTHING.to_string()));
            return;
        }
        let total = queue.len();
        set_ai_batch_cancel.set(false);
        set_ai_batch_label.set(label);
        set_ai_batch_progress.set(Some((0, total)));
        set_ai_batch_items.set(
            queue
                .iter()
                .map(|c| {
                    (
                        c.guid.clone(),
                        c.term.clone(),
                        c.display_meaning().to_string(),
                    )
                })
                .collect(),
        );
        set_ai_batch_saved.set(HashSet::new());
        set_banner_msg.set(None);
        set_screen.set(Screen::AiBatch);
        spawn_local(async move {
            let sys = "Kamu adalah ahli mnemonik bahasa Jepang gaya WaniKani versi Bahasa Indonesia. \
Balas HANYA objek JSON valid: {\"items\":[{\"guid\":\"...\",\"mnemonic\":\"Visual: <1 kalimat cerita imajinasi bentuk/komponen/situasi ke ARTI Indo>\\nBacaan: <1 kalimat jembatan keledai bunyi kata Indo berhuruf KAPITAL ke CARA BACA Jepang, mis. NOngkrong sambil Minum (のむ · nomu)>\"}]}. \
ATURAN KETAT: (1) DILARANG KERAS menulis kalimat kaku seperti 'Gabungan X dan Y membentuk arti Z'. Buat cerita visual yang hidup! \
(2) Wajib sertakan baris 'Visual: ...' dan baris 'Bacaan: ...' dipisah newline, total maksimal 320 karakter.";
            let mut processed = 0_usize;
            let mut saved_total = 0_usize;
            let mut stopped = false;

            for chunk in queue.chunks(AI_BATCH_STEP) {
                if ai_batch_cancel.get_untracked() {
                    stopped = true;
                    break;
                }
                let lines: Vec<String> = chunk
                    .iter()
                    .map(|c| {
                        let comp_part = if !c.components.is_empty() {
                            let comps = c
                                .components
                                .iter()
                                .map(|p| format!("{}({})", p.glyph, p.name_id))
                                .collect::<Vec<_>>()
                                .join("+");
                            format!(", komponen=[{comps}]")
                        } else {
                            String::new()
                        };
                        format!(
                            "- guid=\"{}\", term=\"{}\", bacaan=\"{}\", arti=\"{}\"{}",
                            c.guid,
                            c.term,
                            c.reading_kana,
                            c.display_meaning(),
                            comp_part
                        )
                    })
                    .collect();
                let usr = format!(
                    "Buatkan mnemonik Bahasa Indonesia untuk daftar kartu berikut (kembalikan persis guid-nya):\n{}",
                    lines.join("\n")
                );

                match platform::ai_chat_json(&key, sys, &usr).await {
                    Ok(raw) => {
                        #[derive(serde::Deserialize)]
                        struct BatchItem {
                            guid: String,
                            #[serde(default)]
                            mnemonic: String,
                        }
                        #[derive(serde::Deserialize)]
                        struct BatchResp {
                            #[serde(default)]
                            items: Vec<BatchItem>,
                        }
                        if let Ok(parsed) = serde_json::from_str::<BatchResp>(&raw) {
                            let now = platform::now_ms();
                            let valid_guids: HashSet<&str> =
                                chunk.iter().map(|c| c.guid.as_str()).collect();
                            let mut to_save: Vec<UserNote> = Vec::new();
                            for item in parsed.items {
                                let text: String = item.mnemonic.trim().chars().take(360).collect();
                                if valid_guids.contains(item.guid.as_str()) && !text.is_empty() {
                                    to_save.push(UserNote {
                                        card_guid: item.guid,
                                        note: text,
                                        updated_at: now,
                                    });
                                }
                            }
                            if !to_save.is_empty() {
                                saved_total += to_save.len();
                                set_ai_batch_saved.update(|done| {
                                    done.extend(to_save.iter().map(|n| n.card_guid.clone()))
                                });
                                let batch_clone = to_save.clone();
                                set_user_notes.update(|map| {
                                    for n in batch_clone {
                                        map.insert(n.card_guid.clone(), n);
                                    }
                                });
                                toast_save_err(
                                    platform::db_save_user_notes_batch(&to_save).await,
                                    set_banner_msg,
                                );
                            }
                        }
                    }
                    Err(e) => {
                        set_banner_msg.set(Some(i18n::ai_batch_interrupted(saved_total, &e)));
                        stopped = true;
                        break;
                    }
                }
                processed += chunk.len();
                set_ai_batch_progress.set(Some((processed.min(total), total)));
            }

            set_ai_batch_progress.set(None);
            set_ai_batch_cancel.set(false);
            if stopped {
                if banner_msg.get_untracked().is_none() {
                    set_banner_msg.set(Some(i18n::ai_batch_stopped(saved_total)));
                }
            } else {
                set_banner_msg.set(Some(i18n::ai_batch_saved(saved_total)));
            }
        });
    };

    let save_user_note = move |guid: String| {
        let trimmed: String = note_draft
            .get_untracked()
            .trim()
            .chars()
            .take(i18n::USER_NOTE_MAX)
            .collect();
        let now = platform::now_ms();
        platform::haptic_tap();
        set_user_notes.update(|map| {
            if trimmed.is_empty() {
                map.remove(&guid);
            } else {
                map.insert(
                    guid.clone(),
                    UserNote {
                        card_guid: guid.clone(),
                        note: trimmed.clone(),
                        updated_at: now,
                    },
                );
            }
        });
        let saved_msg = if trimmed.is_empty() {
            i18n::DETAIL_USER_NOTE_DELETED
        } else {
            i18n::DETAIL_USER_NOTE_SAVED
        };
        set_banner_msg.set(Some(saved_msg.to_string()));
        spawn_local(async move {
            toast_save_err(
                platform::db_save_user_note(&guid, &trimmed, now).await,
                set_banner_msg,
            );
        });
    };

    let reset_card_due = move |guid: String| {
        platform::haptic_tap();
        let ev = make_reset_due_event(guid, platform::now_ms());
        set_reviews.update(|r| r.push(ev.clone()));
        set_banner_msg.set(Some(i18n::DETAIL_RESET_DUE_OK.to_string()));
        spawn_local(async move {
            toast_save_err(platform::db_insert_review(&ev).await, set_banner_msg);
        });
    };

    let on_ai_test_key = move || {
        let key = deepseek_key_untracked();
        if key.is_empty() {
            return;
        }
        set_ai_busy_test.set(true);
        spawn_local(async move {
            let res = platform::ai_chat_json(
                &key,
                "Reply with a minimal JSON object: {\"ok\": true}",
                "Test connection. Return JSON.",
            )
            .await;
            set_ai_busy_test.set(false);
            set_ai_key_status.set(Some(res.map(|_| ())));
        });
    };

    let on_ai_generate_lesson = move |lesson_tag: String, existing_terms: Vec<String>| {
        let key = deepseek_key_untracked();
        if key.is_empty() {
            set_ai_need_key.set(true);
            return;
        }
        let count = ai_lesson_count.get_untracked();
        let extra_hint = ai_lesson_hint.get_untracked().trim().to_string();
        let existing_csv = existing_terms
            .into_iter()
            .take(40)
            .collect::<Vec<_>>()
            .join(", ");
        set_ai_busy_lesson.set(true);
        set_banner_msg.set(None);
        spawn_local(async move {
            let sys = "Kamu adalah guru bahasa Jepang JLPT N5-N4 untuk pelajar Indonesia. \
Selalu balas HANYA objek JSON valid dengan format: \
{\"cards\":[{\"term\":\"注文\",\"reading_kana\":\"ちゅうもん\",\"reading_romaji\":\"chuumon\",\"meaning_id\":\"pesanan, memesan\",\"example_jp\":\"すみません、{注文|ちゅうもん}をお{願|ねが}いします。\",\"example_id\":\"Permisi, saya mau memesan.\",\"note\":\"Catatan singkat pemakaian.\"}]}. \
Wajib gunakan markup furigana {kanji|kana} pada setiap kanji di example_jp. Semua arti, terjemahan contoh, dan catatan wajib Bahasa Indonesia natural.";
            let mut usr = format!(
                "Buatkan {count} kosakata Jepang (JLPT N5-N4) yang relevan untuk bab \"{lesson_tag}\". \
JANGAN ulangi kata yang sudah ada: [{existing_csv}]."
            );
            if !extra_hint.is_empty() {
                usr.push_str(&format!(" Arahan tambahan pengguna: {extra_hint}."));
            }
            usr.push_str(" Kembalikan dalam JSON.");

            match platform::ai_chat_json(&key, sys, &usr).await {
                Ok(raw) => {
                    #[derive(serde::Deserialize)]
                    struct AiCardItem {
                        term: String,
                        #[serde(default)]
                        reading_kana: String,
                        #[serde(default)]
                        reading_romaji: String,
                        #[serde(default)]
                        meaning_id: String,
                        #[serde(default)]
                        example_jp: Option<String>,
                        #[serde(default)]
                        example_id: Option<String>,
                        #[serde(default)]
                        note: Option<String>,
                    }
                    #[derive(serde::Deserialize)]
                    struct AiCardsResp {
                        #[serde(default)]
                        cards: Vec<AiCardItem>,
                    }
                    match serde_json::from_str::<AiCardsResp>(&raw) {
                        Ok(parsed) => {
                            let now = platform::now_ms();
                            let built: Vec<Card> = parsed
                                .cards
                                .into_iter()
                                .enumerate()
                                .filter_map(|(idx, item)| {
                                    let term = item.term.trim().to_string();
                                    let meaning = item.meaning_id.trim().to_string();
                                    if term.is_empty() || meaning.is_empty() {
                                        return None;
                                    }
                                    let reading_kana = if item.reading_kana.trim().is_empty() {
                                        term.clone()
                                    } else {
                                        item.reading_kana.trim().to_string()
                                    };
                                    let jlpt = if lesson_tag.contains("N4") {
                                        "N4"
                                    } else {
                                        "N5"
                                    };
                                    Some(Card {
                                        guid: format!("kotodama:custom:ai:{now}:{idx}"),
                                        kind: Kind::Kotoba,
                                        term,
                                        reading_kana,
                                        reading_romaji: item.reading_romaji.trim().to_string(),
                                        meaning_en: meaning.clone(),
                                        meaning_id: Some(meaning),
                                        jlpt_source: jlpt.to_string(),
                                        jlpt_display: jlpt.to_string(),
                                        deck_order: None,
                                        tags: vec![lesson_tag.clone(), "AI DeepSeek".to_string()],
                                        related_kotoba: Vec::new(),
                                        components: Vec::new(),
                                        source_name: Some("DeepSeek AI".to_string()),
                                        source_ref: Some(lesson_tag.clone()),
                                        example_jp: item
                                            .example_jp
                                            .filter(|s| !s.trim().is_empty()),
                                        example_id: item
                                            .example_id
                                            .filter(|s| !s.trim().is_empty()),
                                        mnemonic_id: None,
                                        note: item.note.filter(|s| !s.trim().is_empty()),
                                    })
                                })
                                .collect();
                            if built.is_empty() {
                                set_banner_msg.set(Some(i18n::AI_NO_VALID_CARDS.to_string()));
                            } else {
                                set_ai_unchecked.set(HashSet::new());
                                set_ai_preview_cards.set(built);
                            }
                        }
                        Err(_) => set_banner_msg.set(Some(i18n::AI_BAD_REPLY.to_string())),
                    }
                }
                Err(e) => set_banner_msg.set(Some(e)),
            }
            set_ai_busy_lesson.set(false);
        });
    };

    let on_ai_save_preview = move |preview: Vec<Card>| {
        if preview.is_empty() {
            return;
        }
        let now = platform::now_ms();
        platform::haptic_tap();
        set_custom_cards.update(|list| list.extend(preview.clone()));
        set_ai_preview_cards.set(Vec::new());
        set_ai_lesson_hint.set(String::new());
        set_screen.set(Screen::Browse);
        set_banner_msg.set(Some(i18n::LESSON_AI_SAVED_OK.to_string()));
        spawn_local(async move {
            if let Err(e) = platform::db_save_custom_cards(&preview, now).await {
                set_banner_msg.set(Some(i18n::err_save_ai_cards(&e)));
            }
        });
    };

    // Fills the A2 draft. A reply for a draft that was left or redone meanwhile is dropped.
    let generate_story = move || {
        let key = deepseek_key_untracked();
        if key.is_empty() {
            set_ai_need_key.set(true);
            return;
        }
        let pool = all_cards_untracked();
        let guid = story_guid.get_untracked();
        let Some(card) = pool.iter().find(|c| c.guid == guid).cloned() else {
            return;
        };
        let other = story_other
            .get_untracked()
            .and_then(|g| pool.iter().find(|c| c.guid == g).cloned());
        let seq = story_seq.get_untracked() + 1;
        set_story_seq.set(seq);
        set_ai_busy_mnemonic.set(true);
        set_banner_msg.set(None);
        spawn_local(async move {
            let res = match other {
                Some(wrong) => fetch_confuser_tip(&key, &wrong, &card).await,
                None => fetch_mnemonic(&key, &card).await,
            };
            if story_seq.get_untracked() != seq {
                return;
            }
            match res {
                Ok(text) => set_story_draft.set(text.chars().take(i18n::USER_NOTE_MAX).collect()),
                Err(e) => set_banner_msg.set(Some(e)),
            }
            set_ai_busy_mnemonic.set(false);
        });
    };
    let open_story = move |guid: String, other: Option<String>| {
        if deepseek_key_untracked().is_empty() {
            set_ai_need_key.set(true);
            return;
        }
        set_story_guid.set(guid);
        set_story_other.set(other);
        set_story_draft.set(String::new());
        set_screen.set(Screen::AiDraft);
        platform::scroll_content_to_top();
        generate_story();
    };

    let on_ai_generate_example = move |card: Card| {
        let key = deepseek_key_untracked();
        if key.is_empty() {
            set_ai_need_key.set(true);
            return;
        }
        if ai_busy_example.get_untracked() {
            return;
        }
        set_ai_busy_example.set(true);
        set_banner_msg.set(Some(i18n::AI_CONTACTING.to_string()));
        spawn_local(async move {
            let sys = "Kamu adalah guru bahasa Jepang JLPT N5-N4 untuk pelajar Indonesia. \
Balas HANYA JSON: {\"example_jp\": \"kalimat Jepang natural dengan furigana {kanji|kana} untuk semua kanji\", \"example_id\": \"terjemahan Bahasa Indonesia natural\"}.";
            let usr = format!(
                "Buatkan 1 kalimat contoh pendek dan natural (JLPT N5-N4) yang memakai kata/kanji \"{}\" (bacaan: {}, arti: {}). \
Wajib beri furigana format {{kanji|kana}} di example_jp. Kembalikan JSON.",
                card.term,
                card.reading_kana,
                card.display_meaning()
            );
            match platform::ai_chat_json(&key, sys, &usr).await {
                Ok(raw) => {
                    #[derive(serde::Deserialize)]
                    struct ExResp {
                        #[serde(default)]
                        example_jp: String,
                        #[serde(default)]
                        example_id: String,
                    }
                    match serde_json::from_str::<ExResp>(&raw) {
                        Ok(p) if !p.example_jp.trim().is_empty() => {
                            let own = custom_cards
                                .get_untracked()
                                .into_iter()
                                .chain(content_cards.get_untracked())
                                .find(|c| c.guid == card.guid);
                            let mut updated = own.unwrap_or_else(|| card.clone());
                            updated.example_jp = Some(p.example_jp.trim().to_string());
                            updated.example_id = if p.example_id.trim().is_empty() {
                                None
                            } else {
                                Some(p.example_id.trim().to_string())
                            };
                            let now = platform::now_ms();
                            set_custom_cards.update(|list| {
                                if let Some(slot) = list.iter_mut().find(|c| c.guid == updated.guid)
                                {
                                    *slot = updated.clone();
                                } else {
                                    list.push(updated.clone());
                                }
                            });
                            set_furi_revealed.set(true);
                            set_banner_msg.set(Some(i18n::AI_EXAMPLE_SAVED.to_string()));
                            let _ = platform::db_save_custom_cards(&[updated], now).await;
                        }
                        _ => set_banner_msg.set(Some(i18n::AI_BAD_REPLY.to_string())),
                    }
                }
                Err(e) => set_banner_msg.set(Some(e)),
            }
            set_ai_busy_example.set(false);
        });
    };

    let execute_known_action = move |action: KnownConfirmAction| {
        platform::haptic_tap();
        let now = platform::now_ms();
        let (is_mark, guids) = match action {
            KnownConfirmAction::Mark(g) => (true, g),
            KnownConfirmAction::Unmark(g) => (false, g),
        };
        if guids.is_empty() {
            set_known_confirm.set(None);
            return;
        }
        let cnt = guids.len();
        let marked_set: HashSet<String> = if is_mark {
            guids.iter().cloned().collect()
        } else {
            HashSet::new()
        };
        let events: Vec<ReviewEvent> = guids
            .into_iter()
            .enumerate()
            .map(|(i, guid)| {
                let ts = now + (i as i64);
                if is_mark {
                    make_mark_known_event(guid, ts)
                } else {
                    make_unmark_known_event(guid, ts)
                }
            })
            .collect();
        set_reviews.update(|r| r.extend(events.clone()));

        // Prune newly marked-known cards from any pending active session ("Lanjutkan Sesi", v0.8.2)
        let session_update: Option<Result<SessionState, String>> = if is_mark {
            active_session.get_untracked().map(|mut sess| {
                if prune_session_known_cards(&mut sess, &marked_set) {
                    set_active_session.set(Some(sess.clone()));
                    Ok(sess)
                } else {
                    let sid = sess.session_id.clone();
                    set_active_session.set(None);
                    Err(sid)
                }
            })
        } else {
            None
        };

        set_known_confirm.set(None);
        set_select_mode.set(false);
        set_selected_guids.set(HashSet::new());
        let msg = if is_mark {
            if cnt == 1 {
                i18n::DETAIL_MARKED_OK.to_string()
            } else {
                i18n::marked_known_count(cnt)
            }
        } else if cnt == 1 {
            i18n::DETAIL_UNMARKED_OK.to_string()
        } else {
            i18n::unmarked_known_count(cnt)
        };
        set_banner_msg.set(Some(msg));
        spawn_local(async move {
            if let Err(e) = platform::db_insert_reviews_batch(&events).await {
                set_banner_msg.set(Some(i18n::err_save_known(&e)));
            }
            if let Some(upd) = session_update {
                match upd {
                    Ok(s) => {
                        let _ = platform::db_save_session(&s).await;
                    }
                    Err(sid) => {
                        let _ = platform::db_finish_session(&sid, now).await;
                    }
                }
            }
        });
    };

    let sync_notif_now = move |enabled: bool, time_str: String, days_csv: String, body: String| {
        let mut parts = time_str.split(':');
        let hour = parts
            .next()
            .and_then(|s| s.parse::<u32>().ok())
            .unwrap_or(20)
            .min(23);
        let minute = parts
            .next()
            .and_then(|s| s.parse::<u32>().ok())
            .unwrap_or(0)
            .min(59);
        update_setting(
            "notif_enabled",
            if enabled { "1".into() } else { "0".into() },
        );
        update_setting("notif_time", format!("{hour:02}:{minute:02}"));
        update_setting("notif_days", days_csv.clone());
        update_setting("notif_body", body.clone());
        let skip_today = has_studied_today(
            &reviews.get_untracked(),
            platform::now_ms(),
            platform::tz_offset_minutes(),
        );
        let rest = rest_offsets(&settings.get_untracked(), platform::now_ms());
        spawn_local(async move {
            match platform::notif_sync_schedule(
                enabled, hour, minute, &days_csv, &body, skip_today, &rest,
            )
            .await
            {
                Ok(msg) if !msg.is_empty() => set_banner_msg.set(Some(msg)),
                Ok(_) => {}
                Err(e) => {
                    if enabled {
                        update_setting("notif_enabled", "0".into());
                    }
                    set_banner_msg.set(Some(e));
                }
            }
        });
    };

    let on_clear_custom_csv = move |_| {
        set_confirm_del_csv.set(false);
        set_custom_cards.set(Vec::new());
        set_selected_mode.set(SessionKind::Kana);
        set_banner_msg.set(Some(i18n::SETTINGS_DELETE_CSV_OK.to_string()));
        spawn_local(async move {
            let _ = platform::db_clear_custom_cards().await;
        });
    };

    let go_next_question = move || {
        platform::haptic_tap();
        spawn_local(async move {
            platform::tts_stop().await;
        });
        let Some(mut sess) = active_session.get_untracked() else {
            set_screen.set(Screen::Home);
            return;
        };
        advance_session(&mut sess);
        set_feedback.set(None);
        set_confuser_ai_tip.set(None);
        set_typed_answer.set(String::new());
        set_force_mcq.set(false);

        if sess.finished {
            platform::clear_timeout(recall_timer_handle.get_untracked());
            set_recall_timer_handle.set(0);
            let sid = sess.session_id.clone();
            let ended_at = platform::now_ms();
            set_summary_session.set(Some(sess));
            set_active_session.set(None);
            set_screen.set(Screen::Summary);
            spawn_local(async move {
                let _ = platform::db_finish_session(&sid, ended_at).await;
            });
        } else {
            set_active_session.set(Some(sess.clone()));
            schedule_recall_reveal();
            spawn_local(async move {
                let _ = platform::db_save_session(&sess).await;
            });
        }
    };

    let resume_session = move || {
        platform::haptic_tap();
        set_feedback.set(None);
        set_last_spoken_key.set(String::new());
        set_screen.set(Screen::Drill);
        // Left on the feedback screen: that answer is already logged, so continue after it.
        if active_session.with_untracked(|s| s.as_ref().is_some_and(|s| s.answered)) {
            go_next_question();
        } else {
            schedule_recall_reveal();
        }
    };

    let finish_answer = move |sess: SessionState,
                              is_correct: bool,
                              ev: ReviewEvent,
                              chosen_index: Option<usize>,
                              typed_input: Option<String>,
                              now: i64,
                              cards_vec: Vec<Card>| {
        set_confuser_ai_tip.set(None);
        let q = sess.questions.get(sess.current_index).cloned();
        let (
            card_term,
            card_reading,
            card_romaji,
            card_meaning,
            card_kind,
            answer,
            chosen_label,
            word_context,
            confuser_kanji,
            grammar_tip,
            example_jp,
            example_id,
            mnemonic_id,
            note,
            components,
            related_examples,
            guid,
        ) = if let Some(ref qu) = q {
            let found = cards_vec.iter().find(|c| c.guid == qu.card_guid);
            let chosen_lbl = chosen_index
                .and_then(|idx| qu.options.get(idx))
                .map(|opt| opt.label.clone());
            let w_ctx = if qu.qtype == QType::KanjiInWordReading {
                let word_card = cards_vec
                    .iter()
                    .find(|c| {
                        c.kind == Kind::Kotoba && c.term == qu.prompt && c.reading_kana == qu.answer
                    })
                    .or_else(|| {
                        cards_vec
                            .iter()
                            .find(|c| c.kind == Kind::Kotoba && c.term == qu.prompt)
                    });
                let w_mean = word_card
                    .map(|c| c.display_meaning().to_string())
                    .unwrap_or_default();
                Some((qu.prompt.clone(), qu.answer.clone(), w_mean))
            } else {
                None
            };
            let confuser = if !is_correct {
                chosen_index
                    .and_then(|idx| qu.options.get(idx))
                    .and_then(|opt| match qu.qtype {
                        QType::MeaningToKanji => cards_vec
                            .iter()
                            .find(|c| {
                                c.kind == Kind::Kanji
                                    && c.term == opt.label
                                    && c.guid != qu.card_guid
                            })
                            .cloned(),
                        QType::KanjiToMeaning => cards_vec
                            .iter()
                            .find(|c| {
                                c.kind == Kind::Kanji
                                    && c.display_meaning() == opt.label
                                    && c.guid != qu.card_guid
                            })
                            .cloned(),
                        _ => None,
                    })
            } else {
                None
            };
            let confused_with = chosen_lbl
                .as_deref()
                .filter(|_| !is_correct)
                .and_then(|label| find_confused_card(&cards_vec, &qu.card_guid, &qu.answer, label));
            if let Some(wrong) = confused_with {
                let key = progress::confused_key(&qu.card_guid);
                let term = wrong.term.clone();
                let here = (sess.session_id.clone(), qu.card_guid.clone());
                set_session_confused.update_untracked(|map| {
                    map.insert(here, term.clone());
                });
                // Untracked: the drill screen must not re-render while feedback is being built.
                set_settings.update_untracked(|map| {
                    map.insert(key.clone(), term.clone());
                });
                spawn_local(async move {
                    if let Err(e) = platform::db_set_setting(&key, &term).await {
                        set_banner_msg.set(Some(i18n::err_save_settings(&e)));
                    }
                });
            }
            let rel_examples: Vec<(String, String, String)> =
                if found.is_some_and(|c| c.kind == Kind::Kanji) {
                    let kanji_ch = found.map(|c| c.term.as_str()).unwrap_or("");
                    let skip_term = w_ctx.as_ref().map(|(wt, _, _)| wt.as_str()).unwrap_or("");
                    let mut picked: Vec<(String, String, String)> = Vec::new();
                    let mut seen_terms: HashSet<String> = HashSet::new();
                    // Priority 1: NTJ / Custom Kotoba containing this Kanji
                    for c in cards_vec.iter().filter(|c| {
                        c.kind == Kind::Kotoba
                            && c.term != kanji_ch
                            && c.term != skip_term
                            && c.term.contains(kanji_ch)
                            && c.source_name.as_deref() != Some("OpenJLPT")
                    }) {
                        if seen_terms.insert(c.term.clone()) {
                            picked.push((
                                c.term.clone(),
                                c.reading_kana.clone(),
                                c.display_meaning().to_string(),
                            ));
                            if picked.len() >= 3 {
                                break;
                            }
                        }
                    }
                    // Priority 2: Pre-linked related_kotoba from OpenJLPT
                    if picked.len() < 3
                        && let Some(kc) = found
                    {
                        for rg in &kc.related_kotoba {
                            if let Some(rc) = cards_vec.iter().find(|c| &c.guid == rg)
                                && rc.term != skip_term
                                && seen_terms.insert(rc.term.clone())
                            {
                                picked.push((
                                    rc.term.clone(),
                                    rc.reading_kana.clone(),
                                    rc.display_meaning().to_string(),
                                ));
                                if picked.len() >= 3 {
                                    break;
                                }
                            }
                        }
                    }
                    picked
                } else {
                    Vec::new()
                };
            let is_sentence = found.is_none()
                && (qu.card_guid.starts_with("kotodama:particle:")
                    || qu.card_guid.starts_with(GRAMMAR_PREFIX));
            let conj_base = conjugation_base(&qu.card_guid, &cards_vec);
            let fallback_term = if is_sentence {
                strip_furigana(&qu.prompt.replace("【 ＿＿ 】", &qu.answer))
            } else if conj_base.is_some() {
                qu.answer.clone()
            } else {
                qu.prompt.clone()
            };
            let fallback_reading = if is_sentence {
                qu.cloze_translation.clone().unwrap_or_default()
            } else if let Some(base) = conj_base {
                format!("{} · {}", base.term, base.display_meaning())
            } else {
                String::new()
            };
            (
                found.map(|c| c.term.clone()).unwrap_or(fallback_term),
                found
                    .map(|c| c.reading_kana.clone())
                    .unwrap_or(fallback_reading),
                found.map(|c| c.reading_romaji.clone()).unwrap_or_default(),
                found
                    .map(|c| c.display_meaning().to_string())
                    .unwrap_or_default(),
                found.map(|c| c.kind),
                qu.answer.clone(),
                chosen_lbl,
                w_ctx,
                confuser,
                qu.grammar_tip.clone(),
                found.and_then(|c| c.example_jp.clone()),
                found.and_then(|c| c.example_id.clone()),
                found.and_then(|c| c.mnemonic_id.clone()),
                found.and_then(|c| c.note.clone()),
                found.map(|c| c.components.clone()).unwrap_or_default(),
                rel_examples,
                qu.card_guid.clone(),
            )
        } else {
            (
                String::new(),
                String::new(),
                String::new(),
                String::new(),
                None,
                String::new(),
                None,
                None,
                None,
                None,
                None,
                None,
                None,
                None,
                Vec::new(),
                Vec::new(),
                String::new(),
            )
        };

        let tz_now = platform::tz_offset_minutes();
        let was_studied_today = has_studied_today(&reviews.get_untracked(), now, tz_now);
        set_reviews.update(|r| r.push(ev.clone()));
        let now_studied_today = has_studied_today(&reviews.get_untracked(), now, tz_now);
        // Smart reminder auto-skip: once the first drill question of today is answered,
        // silently cancel today's pending notification while keeping future days scheduled.
        let notif_skip_cfg = if !was_studied_today && now_studied_today {
            let s_map = settings.get_untracked();
            if s_map
                .get("notif_enabled")
                .is_some_and(|v| v == "1" || v == "true")
            {
                let t_str = s_map
                    .get("notif_time")
                    .cloned()
                    .filter(|s| s.len() == 5 && s.contains(':'))
                    .unwrap_or_else(|| "20:00".to_string());
                let mut parts = t_str.split(':');
                let h = parts
                    .next()
                    .and_then(|s| s.parse::<u32>().ok())
                    .unwrap_or(20)
                    .min(23);
                let m = parts
                    .next()
                    .and_then(|s| s.parse::<u32>().ok())
                    .unwrap_or(0)
                    .min(59);
                let days_csv = s_map
                    .get("notif_days")
                    .cloned()
                    .unwrap_or_else(|| "1,2,3,4,5,6,7".to_string());
                let body = s_map
                    .get("notif_body")
                    .cloned()
                    .filter(|s| !s.trim().is_empty())
                    .unwrap_or_else(|| i18n::SETTINGS_NOTIF_DEFAULT_MSG.to_string());
                Some((h, m, days_csv, body))
            } else {
                None
            }
        } else {
            None
        };
        let card_events: Vec<ReviewEvent> = reviews
            .get_untracked()
            .into_iter()
            .filter(|r| r.card_guid == guid)
            .collect();
        let derived = derive_state_with_mode(
            &card_events,
            now,
            srs_mode_untracked(),
            platform::tz_offset_minutes(),
        );

        set_active_session.set(Some(sess.clone()));
        let is_standalone = guid.starts_with("kotodama:particle:") || is_virtual_guid(&guid);
        let speak_items: Vec<String> = if is_standalone {
            if card_term.is_empty() {
                Vec::new()
            } else {
                vec![card_term.clone()]
            }
        } else if let Some((_, ref w_read, _)) = word_context {
            vec![w_read.clone()]
        } else if card_kind == Some(Kind::Kanji) {
            let seq = extract_kanji_tts_readings(&card_reading);
            if seq.is_empty() {
                vec![card_term.clone()]
            } else {
                seq
            }
        } else if !card_reading.is_empty() {
            vec![card_reading.clone()]
        } else if !card_term.is_empty() {
            vec![card_term.clone()]
        } else {
            Vec::new()
        };
        let speak_items_async = speak_items.clone();
        set_feedback.set(Some(FeedbackState {
            unknown: !is_correct && chosen_index.is_none() && typed_input.is_none(),
            chosen_label,
            typed_input,
            is_correct,
            answer,
            card_term,
            card_reading,
            card_romaji,
            card_meaning,
            word_context,
            confuser_kanji,
            grammar_tip,
            speak_items,
            example_jp,
            example_id,
            mnemonic_id,
            note,
            components,
            related_examples,
            new_stage: derived.stage,
            mastered: derived.mastered,
            stability_days: derived.stability_days,
            retrievability_pct: derived.retrievability_pct,
        }));

        let should_speak = auto_tts() && !speak_items_async.is_empty();
        let rest = rest_offsets(&settings.get_untracked(), platform::now_ms());
        spawn_local(async move {
            toast_save_err(platform::db_insert_review(&ev).await, set_banner_msg);
            let _ = platform::db_save_session(&sess).await;
            if let Some((h, m, days_csv, body)) = notif_skip_cfg {
                let _ =
                    platform::notif_sync_schedule(true, h, m, &days_csv, &body, true, &rest).await;
            }
            if should_speak {
                platform::tts_speak_sequence(&speak_items_async, 450).await;
            }
        });
    };

    let on_choose_option = move |idx: usize| {
        if feedback.get_untracked().is_some() {
            return;
        }
        let Some(mut sess) = active_session.get_untracked() else {
            return;
        };
        platform::haptic_tap();
        platform::clear_timeout(recall_timer_handle.get_untracked());
        set_recall_timer_handle.set(0);
        let now = platform::now_ms();
        let cards_vec = all_cards_untracked();
        let retry_seed = (now as u64) ^ ((sess.current_index as u64).wrapping_mul(0x517C_C1B7));
        let Some((is_correct, ev)) = submit_answer(&mut sess, idx, now, &cards_vec, retry_seed)
        else {
            return;
        };
        finish_answer(sess, is_correct, ev, Some(idx), None, now, cards_vec);
    };

    // "Saya belum tahu" (D-048): a normal wrong answer without picking an option.
    let on_unknown = move || {
        if feedback.get_untracked().is_some() {
            return;
        }
        let Some(mut sess) = active_session.get_untracked() else {
            return;
        };
        platform::haptic_tap();
        platform::clear_timeout(recall_timer_handle.get_untracked());
        set_recall_timer_handle.set(0);
        let now = platform::now_ms();
        let cards_vec = all_cards_untracked();
        let retry_seed = (now as u64) ^ ((sess.current_index as u64).wrapping_mul(0x517C_C1B7));
        let Some((is_correct, ev)) = submit_unknown(&mut sess, now, &cards_vec, retry_seed) else {
            return;
        };
        finish_answer(sess, is_correct, ev, None, None, now, cards_vec);
    };

    let on_submit_typed = move || {
        if feedback.get_untracked().is_some() {
            return;
        }
        let raw = typed_answer.get_untracked().trim().to_string();
        if raw.is_empty() {
            return;
        }
        let Some(mut sess) = active_session.get_untracked() else {
            return;
        };
        platform::haptic_tap();
        platform::clear_timeout(recall_timer_handle.get_untracked());
        set_recall_timer_handle.set(0);
        let now = platform::now_ms();
        let cards_vec = all_cards_untracked();
        let retry_seed = (now as u64) ^ ((sess.current_index as u64).wrapping_mul(0x517C_C1B7));
        let Some((is_correct, ev)) =
            submit_typed_answer(&mut sess, &raw, now, &cards_vec, retry_seed)
        else {
            return;
        };
        let converted = kotodama_core::romaji_ime::romaji_to_hiragana_final(&raw);
        set_typed_answer.set(String::new());
        finish_answer(sess, is_correct, ev, None, Some(converted), now, cards_vec);
    };

    let on_next_question = move |_| go_next_question();

    let open_pack_screen = move || {
        set_pack_files.set(Vec::new());
        set_pack_error.set(None);
        set_screen.set(Screen::Pack);
    };

    let on_pick_pack = move || {
        spawn_local(async move {
            let picked = match platform::files_pick_csv_many().await {
                Ok(picked) if picked.is_empty() => return,
                Ok(picked) => picked,
                Err(e) => return set_banner_msg.set(Some(i18n::err_pack(&e))),
            };
            let mut files: Vec<pack_screens::PackFile> = Vec::new();
            for file in picked {
                match parse_pack_csv(&file.text) {
                    Ok((level, entries)) => {
                        // Two files of one level: the later one wins, as when installing them in turn.
                        files.retain(|f| f.level != level);
                        files.push(pack_screens::PackFile {
                            name: file.name,
                            level,
                            entries,
                        });
                    }
                    Err(e) => {
                        return set_pack_error
                            .set(Some(i18n::pack_rejected(&file.name, &e.to_string())));
                    }
                }
            }
            files.sort_by(|a, b| b.level.cmp(&a.level));
            set_pack_error.set(None);
            set_pack_files.set(files);
        });
    };

    let on_install_pack = move || {
        let files = pack_files.get_untracked();
        set_pack_files.set(Vec::new());
        spawn_local(async move {
            let (Some(first), Some(last)) = (files.first(), files.last()) else {
                return;
            };
            let summary = pack_screens::PackSummary {
                levels: i18n::level_span(&first.level, &last.level),
                lessons: pack_screens::lesson_count(files.iter().flat_map(|f| f.entries.iter())),
            };
            for file in files {
                if let Err(e) =
                    platform::db_save_private_pack(&file.level, &file.entries, platform::now_ms())
                        .await
                {
                    return set_banner_msg.set(Some(i18n::err_pack(&e)));
                }
                set_private_pack.update(|pack| {
                    pack.retain(|e| e.level != file.level);
                    pack.extend(file.entries);
                });
            }
            set_pack_summary.set(summary);
            set_screen.set(Screen::PackDone);
        });
    };

    let on_check_update = move |_| {
        spawn_local(async move {
            match find_update().await {
                Ok(found) => {
                    if found.is_none() {
                        set_banner_msg.set(Some(i18n::UPDATE_NONE.to_string()));
                    }
                    set_update.set(found);
                }
                Err(_) => set_banner_msg.set(Some(i18n::UPDATE_FAILED.to_string())),
            }
        });
    };

    let update_card = move |class: &'static str| {
        new_version.get().map(|found| {
            view! {
                <div class=class>
                    <div class="setting-lbl">{i18n::update_available(&found.version)}</div>
                    <div class="muted-sm">{i18n::UPDATE_HOW}</div>
                    <button class="btn btn-primary mt-10" on:click=move |_| platform::open_url(&found.apk_url)>
                        {i18n::UPDATE_DOWNLOAD}
                    </button>
                </div>
            }
        })
    };

    let on_remove_pack = move |_| {
        spawn_local(async move {
            match platform::db_clear_private_pack().await {
                Ok(()) => {
                    set_private_pack.set(Vec::new());
                    set_banner_msg.set(Some(i18n::PACK_REMOVED.to_string()));
                }
                Err(e) => set_banner_msg.set(Some(i18n::err_pack(&e))),
            }
        });
    };

    let on_pick_csv = move |_| {
        spawn_local(async move {
            match platform::files_pick_csv().await {
                Ok(None) => set_banner_msg.set(Some(i18n::SETTINGS_IMPORT_CANCELLED.to_string())),
                Ok(Some(picked)) => match parse_anki_csv(&picked.text, "NTJ") {
                    Ok(preview) => {
                        set_csv_draft.set(Some(CsvDraft {
                            filename: picked.name,
                            file_kb: (picked.size / 1024).max(1),
                            preview,
                        }));
                        set_screen.set(Screen::CsvPreview);
                    }
                    Err(e) => set_banner_msg.set(Some(i18n::err_csv_rejected(&e))),
                },
                Err(e) => set_banner_msg.set(Some(i18n::err_csv_pick(&e))),
            }
        });
    };

    let on_confirm_csv_import = move |_| {
        let Some(draft) = csv_draft.get_untracked() else {
            return;
        };
        let cards_to_save = draft.preview.cards;
        let count = cards_to_save.len();
        let now = platform::now_ms();
        spawn_local(async move {
            match platform::db_save_custom_cards(&cards_to_save, now).await {
                Ok(()) => {
                    if let Ok(reloaded) = platform::db_load_custom_cards().await {
                        set_custom_cards.set(reloaded);
                    } else {
                        set_custom_cards.set(cards_to_save);
                    }
                    set_selected_mode.set(SessionKind::Mixed);
                    set_csv_imported_count.set(count);
                    set_screen.set(Screen::CsvDone);
                }
                Err(e) => set_banner_msg.set(Some(i18n::err_csv_save(&e))),
            }
        });
    };

    let on_export_csv = move |_| {
        let custom = custom_cards.get_untracked();
        let list = if custom.is_empty() {
            base_cards.get_untracked()
        } else {
            custom
        };
        let csv_text = export_cards_csv(&list);
        let fname = format!("kotodama-cards-{}.csv", platform::now_ms());
        spawn_local(async move {
            match platform::files_save_text(&fname, &csv_text).await {
                Ok(_) => set_banner_msg.set(Some(i18n::SETTINGS_EXPORT_OK.to_string())),
                Err(e) => set_banner_msg.set(Some(i18n::err_csv_export(&e))),
            }
        });
    };

    // Backups carry the raw log (void markers included, D-041), not the filtered in-memory list.
    let build_backup_json = move |raw: Vec<ReviewEvent>| {
        let notes: Vec<UserNote> = user_notes.get_untracked().into_values().collect();
        export_backup(
            platform::now_iso_utc(),
            i18n::APP_VERSION.to_string(),
            settings.get_untracked(),
            raw,
            notes,
            custom_cards.get_untracked(),
        )
    };

    // `manual` skips the weekly schedule and the on/off switch.
    let run_auto_backup = move |manual: bool| {
        let now = platform::now_ms();
        let (enabled, last) = settings.with_untracked(|map| {
            (
                map.get(KEY_AUTO_BACKUP).is_none_or(|v| v != "0"),
                map.get(KEY_AUTO_BACKUP_LAST)
                    .and_then(|v| v.parse::<i64>().ok()),
            )
        });
        if !manual && !(enabled && auto_backup_due(last, now)) {
            return;
        }
        spawn_local(async move {
            let raw = platform::db_load_reviews()
                .await
                .unwrap_or_else(|_| reviews.get_untracked());
            match build_backup_json(raw) {
                Ok(json) => {
                    let name = auto_backup_file_name(now, platform::tz_offset_minutes());
                    match platform::files_save_auto_backup(&name, &json).await {
                        Ok(names) => {
                            for old in auto_backups_to_delete(&names, AUTO_BACKUP_KEEP) {
                                platform::files_delete_auto_backup(&old).await;
                            }
                            update_setting(KEY_AUTO_BACKUP_LAST, now.to_string());
                            set_banner_msg.set(Some(i18n::AUTO_BACKUP_OK.to_string()));
                        }
                        Err(e) => set_banner_msg.set(Some(i18n::err_auto_backup(&e))),
                    }
                }
                Err(e) => set_banner_msg.set(Some(i18n::err_backup_json(&e))),
            }
        });
    };

    Effect::new(move |_| {
        if screen.get() == Screen::Summary {
            run_auto_backup(false);
        }
    });

    let on_export_backup = move |_| {
        spawn_local(async move {
            let raw = platform::db_load_reviews()
                .await
                .unwrap_or_else(|_| reviews.get_untracked());
            match build_backup_json(raw) {
                Ok(json) => {
                    let fname = format!("kotodama-backup-{}.json", platform::now_ms());
                    match platform::files_save_text(&fname, &json).await {
                        Ok(_) => set_banner_msg.set(Some(i18n::SETTINGS_EXPORT_OK.to_string())),
                        Err(e) => set_banner_msg.set(Some(i18n::err_export(&e))),
                    }
                }
                Err(e) => set_banner_msg.set(Some(i18n::err_backup_json(&e))),
            }
        });
    };

    let on_import_backup = move |_| {
        spawn_local(async move {
            match platform::files_pick_text().await {
                Ok(None) => set_banner_msg.set(Some(i18n::SETTINGS_IMPORT_CANCELLED.to_string())),
                Ok(Some(text)) => match parse_backup(&text) {
                    Ok(backup) => {
                        // Raw log (incl. void markers) so a voided answer is never re-inserted.
                        let existing = match platform::db_load_reviews().await {
                            Ok(raw) => raw,
                            Err(_) => reviews.get_untracked(),
                        };
                        let existing_keys: HashSet<(String, i64, String)> = existing
                            .iter()
                            .map(|r| (r.card_guid.clone(), r.ts, r.session_id.clone()))
                            .collect();
                        let merged = merge_reviews(&existing, &backup.reviews);
                        let mut added_count = 0_usize;
                        for ev in &merged {
                            let key = (ev.card_guid.clone(), ev.ts, ev.session_id.clone());
                            if !existing_keys.contains(&key) {
                                let _ = platform::db_insert_review(ev).await;
                                added_count += 1;
                            }
                        }
                        for (k, v) in &backup.settings {
                            let _ = platform::db_set_setting(k, v).await;
                        }
                        set_reviews.set(effective_reviews(merged));
                        set_settings.update(|cur| {
                            for (k, v) in backup.settings {
                                cur.insert(k, v);
                            }
                        });
                        for un in backup.user_notes {
                            let _ =
                                platform::db_save_user_note(&un.card_guid, &un.note, un.updated_at)
                                    .await;
                            set_user_notes.update(|map| {
                                map.insert(un.card_guid.clone(), un);
                            });
                        }
                        // Only add cards this device lacks, so a local card is never overwritten.
                        let have: HashSet<String> = custom_cards
                            .get_untracked()
                            .into_iter()
                            .map(|c| c.guid)
                            .collect();
                        let new_cards: Vec<Card> = backup
                            .custom_cards
                            .into_iter()
                            .filter(|c| !have.contains(&c.guid))
                            .collect();
                        if !new_cards.is_empty() {
                            let now = platform::now_ms();
                            if let Err(e) = platform::db_save_custom_cards(&new_cards, now).await {
                                set_banner_msg.set(Some(i18n::err_save_backup_cards(&e)));
                                return;
                            }
                            set_custom_cards.update(|list| list.extend(new_cards));
                        }
                        set_banner_msg.set(Some(i18n::backup_merged(added_count)));
                    }
                    Err(e) => set_banner_msg.set(Some(i18n::err_backup_rejected(&e))),
                },
                Err(e) => set_banner_msg.set(Some(i18n::err_file_pick(&e))),
            }
        });
    };

    view! {
        <style>{APP_CSS}</style>
        <div class=move || {
            let theme = if is_dusk() { "theme-dusk" } else { "theme-washi" };
            let mini = commute_state.get().active
                && !matches!(screen.get(), Screen::Commute | Screen::Drill);
            if mini {
                format!("app-shell {theme} has-mini-player")
            } else {
                format!("app-shell {theme}")
            }
        }>
            {move || match screen.get() {
                Screen::Home => {
                    // First launch: no history and the welcome not dismissed yet (T4.8, I1).
                    if !loading.get()
                        && reviews.get().is_empty()
                        && !settings.get().contains_key("intro_done")
                    {
                        return view! {
                            <main class="content">
                                {components::empty_state(
                                    illustrations::ILL_SIGN,
                                    300,
                                    i18n::WELCOME_TITLE,
                                    i18n::WELCOME_BODY,
                                    None,
                                )}
                            </main>
                            <div class="footer-cta">
                                <button class="btn btn-primary" on:click=move |_| {
                                    update_setting("intro_done", "1".to_string());
                                    set_selected_mode.set(SessionKind::Kana);
                                    start_new_session();
                                }>{i18n::WELCOME_START}</button>
                                <button class="btn btn-link" on:click=move |_| update_setting("intro_done", "1".to_string())>
                                    {i18n::WELCOME_SKIP}
                                </button>
                            </div>
                        }
                        .into_any();
                    }
                    let revs = reviews.get();
                    let pool = daily_scope(all_cards(), settings.with(progress::target_level));
                    let now = platform::now_ms();
                    let tz = platform::tz_offset_minutes();
                    let cfg = DrillConfig {
                        session_size: session_size(),
                        new_per_day: new_per_day(),
                        tz_offset_minutes: tz,
                        extra_new_today: extra_new_today.get(),
                        srs_mode: srs_mode(),
                        typing_mode: typing_mode(),
                    };
                    let summary = compute_home_summary(&pool, &revs, SessionKind::Mixed, now, &cfg);
                    let streak = compute_streak(&revs, now, tz, &rest_days());
                    let has_work = summary.due_count > 0 || summary.new_remaining > 0;
                    let leech_cnt = summary.leech_count;
                    let pool_for_weak = pool.clone();
                    let resume_info = active_session
                        .get()
                        .map(|s| {
                            let len = s.questions.len();
                            let label = resume_label(&s.session_id);
                            ((s.current_index + 1 + usize::from(s.answered)).min(len), len, label)
                        });

                    // Exam route (D-047, D-049): stations follow the target level set in Progres.
                    let (level, exam_day) = progress::exam_target(&settings.get());
                    let mastery = |kind| kind_mastery(&pool, &revs, kind, level, now, srs_mode());
                    let (kana_m, kanji_m, kotoba_m) =
                        (mastery(Kind::Kana), mastery(Kind::Kanji), mastery(Kind::Kotoba));
                    let plan = exam_day.map(|d| jlpt_plan(&pool, &revs, level, now, tz, d));
                    let mut now_marked = false;
                    let mut station = |name: String, (m, t): (usize, usize)| {
                        let kind = if t > 0 && m >= t {
                            components::StopKind::Done
                        } else if now_marked {
                            components::StopKind::Todo
                        } else {
                            now_marked = true;
                            components::StopKind::Now
                        };
                        let state = match kind {
                            components::StopKind::Done => i18n::STOP_DONE,
                            components::StopKind::Now => i18n::STOP_NOW,
                            _ => "",
                        };
                        let spoken = [i18n::count_of(m, t), state.to_string()]
                            .into_iter()
                            .filter(|p| !p.is_empty())
                            .collect::<Vec<_>>()
                            .join(", ");
                        components::RouteStop { name, detail: format!("{m}/{t}"), spoken, kind }
                    };
                    let stops = vec![
                        station(i18n::ROUTE_KANA.to_string(), kana_m),
                        station(i18n::MODE_KANJI.to_string(), kanji_m),
                        station(i18n::MODE_KOTOBA.to_string(), kotoba_m),
                        components::RouteStop {
                            name: i18n::ROUTE_EXAM.to_string(),
                            detail: plan
                                .as_ref()
                                .map_or_else(|| "-".to_string(), |p| i18n::route_days(p.days_left)),
                            spoken: plan
                                .as_ref()
                                .map_or_else(|| i18n::ROUTE_NO_DATE.to_string(), |p| i18n::route_days(p.days_left)),
                            kind: components::StopKind::End,
                        },
                    ];
                    let route_title = i18n::route_title(level);
                    let route_meta = plan.map(|p| {
                        let capped = p.per_day.min(MAX_NEW_PER_DAY);
                        let status = schedule_status(&revs, now, tz, capped);
                        let need = if p.unstudied == 0 {
                            i18n::ROUTE_ALL_SEEN.to_string()
                        } else {
                            i18n::route_need(capped)
                        };
                        (need, status, p.per_day > MAX_NEW_PER_DAY && p.days_left > 0)
                    });

                    // Today board.
                    let today = local_day_index(now, tz);
                    let (_, month, day_of_month) = {
                        let (y, m, d) = civil_from_days(today);
                        (y, m, d)
                    };
                    let date_label = i18n::today_short(day_of_month, month);
                    let ready = summary.due_count + summary.new_remaining;
                    let minutes = estimate_minutes(ready, avg_seconds_per_question(&revs, now));
                    let answered_today = answers_on_day(&revs, now, tz, 0);
                    let minutes_today = minutes_spent_today(&revs, now, tz);
                    let tomorrow = compute_progress(&pool, &revs, now, tz, srs_mode(), &rest_days())
                        .forecast
                        .get(1)
                        .copied()
                        .unwrap_or(0) as usize
                        + new_per_day();

                    let more_rows = leech_cnt > 0;
                    view! {
                        <main class="content home">
                            <section class="home-day" aria-label=i18n::TODAY_TITLE>
                                <div class="home-skyline" inner_html=illustrations::ILL_SKYLINE></div>
                                <div class="home-mast">
                                    <span class="home-mark" aria-hidden="true"></span>
                                    <h1 class="home-brand">{i18n::APP_NAME}</h1>
                                    <span class="home-date">{date_label}</span>
                                </div>
                                <div class="home-load">
                                    {if has_work {
                                        view! {
                                            <p class="home-count">{i18n::today_count(ready)}</p>
                                            <p class="home-mix">{i18n::today_mix(summary.due_count, summary.new_remaining)}</p>
                                            <p class="home-time">{i18n::today_minutes(minutes)}{(streak > 0).then(|| format!(" · {}", i18n::streak_label(streak)))}</p>
                                        }.into_any()
                                    } else {
                                        view! {
                                            <p class="home-count done">{i18n::TODAY_ALL_DONE}</p>
                                            <p class="home-mix">{i18n::today_done_detail(answered_today, minutes_today)}</p>
                                            <p class="home-time">{(tomorrow > 0).then_some(i18n::BAND_NEXT_TOMORROW)}{(streak > 0).then(|| format!("{}{}", if tomorrow > 0 { " · " } else { "" }, i18n::streak_label(streak)))}</p>
                                        }.into_any()
                                    }}
                                </div>
                            </section>

                            <section class="home-route" aria-label=route_title.clone()>
                                {move || loading.get().then(|| view! { <div class="card muted">{i18n::LOADING_DB}</div> })}
                                {move || update_card("card")}
                                <div class="home-route-head">
                                    <h2>{route_title.clone()}</h2>
                                    {match &route_meta {
                                        Some((_, ScheduleStatus::OnTrack, _)) => view! { <span class="route-state ok"><span inner_html=ICON_CHECK></span>{i18n::ROUTE_ON_TRACK}</span> }.into_any(),
                                        Some((_, ScheduleStatus::Behind(n), _)) => view! { <span class="route-state late">{i18n::route_behind(*n)}</span> }.into_any(),
                                        None => view! { <button class="route-link" on:click=move |_| set_exam_sheet.set(true)>{i18n::ROUTE_SET_DATE}</button> }.into_any(),
                                    }}
                                </div>
                                {components::route_rail(stops)}
                                {route_meta.map(|(need, _, too_much)| view! {
                                    <p class="route-need">{need}</p>
                                    {too_much.then(|| view! { <p class="route-warn">{i18n::ROUTE_TOO_MUCH}</p> })}
                                })}
                                <button class="home-more" on:click=move |_| set_more_open.set(true)>
                                    <span class="home-tiles" aria-hidden="true"><i></i><i></i><i></i><i></i></span>
                                    <span class="home-more-label">{i18n::HOME_MORE_LABEL}</span>
                                    <span class="home-more-go" inner_html=ICON_CHEVRON></span>
                                </button>
                            </section>
                        </main>
                        <div class="home-cta">
                            {match resume_info {
                                Some((cur, total, resume_label)) => view! {
                                    <button class="btn btn-primary" on:click=move |_| resume_session()>
                                        {format!("{resume_label} · {cur} / {total}")}
                                    </button>
                                }.into_any(),
                                None if has_work => view! {
                                    <button class="btn btn-primary" on:click=move |_| {
                                        set_selected_mode.set(SessionKind::Mixed);
                                        start_new_session();
                                    }>{i18n::HOME_START_DRILL}</button>
                                }.into_any(),
                                None => view! {
                                    <button class="btn btn-primary" on:click=move |_| set_free_open.set(true)>{i18n::HOME_FREE_PRACTICE}</button>
                                }.into_any(),
                            }}
                        </div>
                        {move || more_open.get().then(|| {
                            let pool = pool_for_weak.clone();
                            let resume = resume_info.is_some();
                            let row = |icon: &'static str, title: String, sub: Option<String>, tap: Box<dyn Fn()>| view! {
                                <button class="more-row" on:click=move |_| {
                                    set_more_open.set(false);
                                    tap();
                                }>
                                    <span class="more-ic" inner_html=icon></span>
                                    <span class="more-tx"><b>{title}</b>{sub.map(|t| view! { <small>{t}</small> })}</span>
                                    <span class="more-go" inner_html=ICON_CHEVRON></span>
                                </button>
                            };
                            view! {
                                <div class="sheet-backdrop">
                                    <div class="sheet-scrim" aria-hidden="true" on:click=move |_| set_more_open.set(false)></div>
                                    <div class="sheet-panel" role="dialog" aria-modal="true" aria-label=i18n::HOME_MORE_LABEL on:click=move |ev| ev.stop_propagation()>
                                        <div class="more-head">
                                            <div class="sheet-title">{i18n::HOME_MORE_LABEL}</div>
                                            <button class="more-x" aria-label=i18n::ACTION_CLOSE on:click=move |_| set_more_open.set(false) inner_html=ICON_X></button>
                                        </div>
                                        {more_rows.then(|| row(ICON_WARN, i18n::leech_banner_title(leech_cnt), Some(i18n::HOME_LEECH_SUB.to_string()), Box::new(move || {
                                            let top = compute_progress(&pool, &reviews.get_untracked(), now, tz, srs_mode_untracked(), &rest_days())
                                                .leeches
                                                .into_iter()
                                                .next();
                                            let has_note = |g: &str| {
                                                user_notes.get_untracked().get(g).is_some_and(|n| !n.note.trim().is_empty())
                                            };
                                            match top {
                                                Some((guid, wrong))
                                                    if wrong >= WEAK_NOTE_MIN_WRONG
                                                        && !has_note(&guid)
                                                        && !weak_dismissed.get_untracked().contains(&guid) =>
                                                {
                                                    set_weak_prompt.set(Some((guid, wrong)));
                                                }
                                                _ => start_leech_drill(),
                                            }
                                        })))}
                                        {row(ICON_HEADPHONES, i18n::HOME_QUICK_COMMUTE.to_string(), Some(i18n::ROW_COMMUTE_SUB.to_string()), Box::new(move || {
                                            platform::haptic_tap();
                                            set_screen.set(Screen::Commute);
                                            spawn_local(async move {
                                                let v = platform::commute_check_offline_voices().await;
                                                set_commute_voices.set(v);
                                            });
                                        }))}
                                        {row(ICON_BOOK, i18n::ROW_GRAMMAR.to_string(), Some(i18n::ROW_GRAMMAR_SUB.to_string()), Box::new(move || {
                                            platform::haptic_tap();
                                            set_browse_filter.set(BrowseFilter::Particles);
                                            set_browse_lesson.set(None);
                                            set_select_mode.set(false);
                                            set_screen.set(Screen::Browse);
                                        }))}
                                        {(resume && has_work).then(|| row(ICON_NEXT, i18n::HOME_START_NEW.to_string(), None, Box::new(start_new_session)))}
                                        {(has_work && !resume || resume && !has_work).then(|| row(ICON_PLAY, i18n::FREE_TITLE.to_string(), Some(i18n::FREE_ROW_SUB.to_string()), Box::new(move || set_free_open.set(true))))}
                                        {(!has_work).then(|| row(ICON_NEXT, i18n::HOME_ADD_QUOTA.to_string(), None, Box::new(add_bonus_quota)))}
                                    </div>
                                </div>
                            }
                        })}
                        {move || weak_prompt.get().map(|(guid, wrong)| {
                            let card = all_cards_untracked().into_iter().find(|c| c.guid == guid);
                            let (term, reading, meaning) = card
                                .map(|c| (c.term.clone(), c.reading_kana.clone(), c.display_meaning().to_string()))
                                .unwrap_or_default();
                            let g_write = guid.clone();
                            let g_later = guid.clone();
                            // Long words step down so they do not break across lines.
                            let term_class = if term.chars().count() > 4 { "weak-term jp long" } else { "weak-term jp" };
                            let other = settings.with_untracked(|map| map.get(&progress::confused_key(&guid)).cloned());
                            let (weak_title, weak_body) = match other {
                                Some(other) => (i18n::weak_note_confused(wrong, &other), i18n::weak_note_pair_body(&term, &other)),
                                None => (i18n::weak_note_title(wrong), i18n::WEAK_NOTE_BODY.to_string()),
                            };
                            let weak_label = weak_title.clone();
                            view! {
                                <div class="sheet-backdrop">
                                    <div class="sheet-scrim" aria-hidden="true" on:click=move |_| set_weak_prompt.set(None)></div>
                                    <div class="sheet-panel" role="dialog" aria-modal="true" aria-label=weak_label on:click=move |ev| ev.stop_propagation()>
                                        <div class="weak-hero">
                                            <div lang="ja" class="muted-sm jp">{extra_reading(&term, &reading)}</div>
                                            <div lang="ja" class=term_class>{term}</div>
                                            <div class="muted-sm">{meaning}</div>
                                        </div>
                                        <div class="empty-state">
                                            <div class="empty-ill" style="width:140px" inner_html=illustrations::ILL_BOOK></div>
                                            <h2>{components::mixed_text(weak_title)}</h2>
                                            <p>{components::mixed_text(weak_body)}</p>
                                        </div>
                                        <button class="btn btn-primary" on:click=move |_| {
                                            set_weak_prompt.set(None);
                                            open_detail_in_context(g_write.clone(), vec![g_write.clone()]);
                                            set_detail_note_open.set(true);
                                        }>{i18n::WEAK_NOTE_WRITE}</button>
                                        <button class="btn btn-link" on:click=move |_| {
                                            set_weak_dismissed.update(|s| { s.insert(g_later.clone()); });
                                            set_weak_prompt.set(None);
                                            start_leech_drill();
                                        }>{i18n::WEAK_NOTE_LATER}</button>
                                    </div>
                                </div>
                            }
                        })}
                        {move || free_open.get().then(|| {
                            let seg = |label: String, active: bool, on_tap: Box<dyn Fn()>| view! {
                                <button
                                    class=if active { "seg-btn active" } else { "seg-btn" }
                                    aria-pressed=active.to_string()
                                    on:click=move |_| on_tap()
                                >{label}</button>
                            };
                            let listen_ok = tts_jp_ok.get();
                            view! {
                                <div class="sheet-backdrop">
                                    <div class="sheet-scrim" aria-hidden="true" on:click=move |_| set_free_open.set(false)></div>
                                    <div class="sheet-panel" role="dialog" aria-modal="true" aria-label=i18n::FREE_TITLE on:click=move |ev| ev.stop_propagation()>
                                        <div class="sheet-title">{i18n::FREE_TITLE}</div>
                                        <div class="setting-lbl mt-14">{i18n::FREE_COUNT}</div>
                                        <div class="seg-group">
                                            {[5_usize, 10, 20].into_iter().map(|n| seg(i18n::question_count(n), free_count.get() == n, Box::new(move || set_free_count.set(n)))).collect_view()}
                                        </div>
                                        <div class="setting-lbl mt-14">{i18n::FREE_TYPE}</div>
                                        <div class="seg-group">
                                            {seg(i18n::FREE_TYPE_NORMAL.to_string(), !free_listen.get(), Box::new(move || set_free_listen.set(false)))}
                                            {seg(i18n::FREE_TYPE_LISTEN.to_string(), free_listen.get(), Box::new(move || set_free_listen.set(true)))}
                                        </div>
                                        {(free_listen.get() && !listen_ok).then(|| view! { <div class="muted-sm mt-6">{i18n::HOME_LISTENING_UNAVAILABLE}</div> })}
                                        <div class="setting-lbl mt-14">{i18n::FREE_SOURCE}</div>
                                        <div class="seg-group">
                                            {seg(i18n::FREE_SOURCE_ALL.to_string(), !free_weak.get(), Box::new(move || set_free_weak.set(false)))}
                                            {seg(i18n::FREE_SOURCE_WEAK.to_string(), free_weak.get(), Box::new(move || set_free_weak.set(true)))}
                                        </div>
                                        <button class="btn btn-primary mt-14" on:click=move |_| {
                                            set_free_open.set(false);
                                            set_selected_mode.set(SessionKind::Mixed);
                                            let n = free_count.get_untracked();
                                            if free_weak.get_untracked() {
                                                start_leech_drill();
                                            } else if free_listen.get_untracked() {
                                                start_listening_sized(n);
                                            } else {
                                                start_free_sized(n);
                                            }
                                        }>{i18n::HOME_START_DRILL}</button>
                                    </div>
                                </div>
                            }
                        })}
                        {bottom_nav(Screen::Home, set_screen)}
                    }.into_any()
                }

                Screen::Progress => {
                    let cards = all_cards();
                    let in_target = daily_scope(cards.clone(), settings.with(progress::target_level));
                    let stats = compute_progress(
                        &in_target,
                        &reviews.get(),
                        platform::now_ms(),
                        platform::tz_offset_minutes(),
                        srs_mode(), &rest_days());
                    view! {
                        {progress::view(
                            stats,
                            &in_target,
                            &settings.get_untracked(),
                            particle_accuracy(
                                &reviews.get(),
                                &builtin_n5_particles()
                                    .into_iter()
                                    .chain(custom_particles())
                                    .collect::<Vec<_>>(),
                            ),
                            progress::route_summary(
                                &cards,
                                &reviews.get(),
                                &settings.get(),
                                srs_mode(),
                                move || {
                                    set_browse_filter.set(BrowseFilter::Kotoba);
                                    set_browse_lesson.set(None);
                                    set_screen.set(Screen::Browse);
                                },
                            ),
                            srs_mode(),
                            move || {
                                set_selected_mode.set(SessionKind::Mixed);
                                start_new_session();
                            },
                            start_leech_drill,
                            move |p| start_particle_drill_for(Some(p), Screen::Progress),
                            start_confused_drill,
                        )}
                        {bottom_nav(Screen::Progress, set_screen)}
                    }.into_any()
                }

                Screen::Browse => {
                    // Browsing follows the exam target like the daily queue does (D-065).
                    let target = settings.with(progress::target_level);
                    let all = daily_scope(all_cards(), target);
                    let revs = reviews.get();
                    let by_card = group_reviews_by_card(&revs);
                    let now = platform::now_ms();
                    let bf = browse_filter.get();
                    let b_script = browse_kana_script.get();
                    let b_group = browse_kana_group.get();
                    // The bundled kanji stop at N4, so only an N5 target has a level to hide.
                    let n5_only = target == "N5";
                    let b_kanji_lv = if n5_only { JlptFilter::N5 } else { browse_kanji_level.get() };
                    let sel_lesson = browse_lesson.get();
                    let q_lower = browse_query.get().trim().to_lowercase();
                    let limit = browse_limit.get();

                    let is_kana_grid = bf == BrowseFilter::Kana && q_lower.is_empty();
                    let is_kanji_grid = bf == BrowseFilter::Kanji && q_lower.is_empty();
                    let is_kotoba_lessons =
                        bf == BrowseFilter::Kotoba && q_lower.is_empty() && sel_lesson.is_none();
                    let kotoba_lv = Some(browse_kotoba_level.get())
                        .filter(|lv| lv.is_empty() || level_in_target(lv, target))
                        .unwrap_or("");
                    let pola_lv = Some(browse_pola_level.get())
                        .filter(|lv| level_in_target(lv, target))
                        .unwrap_or("N5");
                    let is_deck_patterns = bf == BrowseFilter::Particles && !matches!(pola_lv, "N5" | "N4");

                    let mut matched: Vec<(Card, u8, bool, bool)> = all
                        .iter()
                        .filter_map(|c| {
                            let evs = by_card.get(c.guid.as_str()).map(Vec::as_slice).unwrap_or(&[]);
                            let st = derive_state_with_mode(evs, now, srs_mode(), platform::tz_offset_minutes());
                            let pass_filter = match bf {
                                BrowseFilter::All => true,
                                BrowseFilter::Kana => {
                                    if is_kana_grid {
                                        let want = if b_script == KanaFilter::Katakana {
                                            "katakana"
                                        } else {
                                            "hiragana"
                                        };
                                        let g_tag = b_group.tag();
                                        c.kind == Kind::Kana
                                            && c.kana_script_tag() == Some(want)
                                            && c.tags.iter().any(|t| t == g_tag)
                                    } else {
                                        c.kind == Kind::Kana
                                    }
                                }
                                BrowseFilter::Kanji => {
                                    if c.kind != Kind::Kanji {
                                        false
                                    } else if is_kanji_grid && b_kanji_lv != JlptFilter::All {
                                        let lv = if b_kanji_lv == JlptFilter::N5 { "N5" } else { "N4" };
                                        c.jlpt_display == lv
                                    } else {
                                        true
                                    }
                                }
                                BrowseFilter::Kotoba => {
                                    if c.kind != Kind::Kotoba {
                                        false
                                    } else if let Some(ref les) = sel_lesson {
                                        lesson_of(c) == *les || c.tags.iter().any(|t| t == les)
                                    } else {
                                        // The level tabs only narrow the lesson list, not search.
                                        !is_kotoba_lessons || kotoba_lv.is_empty() || c.jlpt_display == kotoba_lv
                                    }
                                }
                                BrowseFilter::Particles => false,
                                BrowseFilter::Leech => st.is_leech,
                            };
                            if !pass_filter {
                                return None;
                            }
                            if !q_lower.is_empty() {
                                let hit = c.term.to_lowercase().contains(&q_lower)
                                    || c.reading_kana.to_lowercase().contains(&q_lower)
                                    || c.reading_romaji.to_lowercase().contains(&q_lower)
                                    || c.display_meaning().to_lowercase().contains(&q_lower)
                                    || c.tags.iter().any(|t| t.to_lowercase().contains(&q_lower));
                                if !hit {
                                    return None;
                                }
                            }
                            Some((c.clone(), st.stage, st.mastered, st.is_leech))
                        })
                        .collect();

                    // The flat "Semua" list reads like a dictionary, with guide kana above it.
                    let by_reading = bf == BrowseFilter::All && q_lower.is_empty();
                    if by_reading {
                        matched.sort_by_cached_key(|(c, ..)| reading_sort_key(&c.reading_kana, &c.term));
                    }
                    let total_matched = matched.len();
                    let matched_mast = matched.iter().filter(|(_, _, m, _)| *m).count();
                    let matched_learn = matched
                        .iter()
                        .filter(|(_, stg, m, _)| !*m && *stg > 0)
                        .count();
                    let full_matched_cards: Vec<Card> =
                        matched.iter().map(|(c, _, _, _)| c.clone()).collect();
                    let full_matched_guids: Vec<String> =
                        matched.iter().map(|(c, _, _, _)| c.guid.clone()).collect();
                    let full_unmastered_guids: Vec<String> = matched
                        .iter()
                        .filter(|(_, _, mastered, _)| !*mastered)
                        .map(|(c, _, _, _)| c.guid.clone())
                        .collect();
                    let has_more = !is_kana_grid && !is_kotoba_lessons && total_matched > limit;

                    // Group Kotoba by lesson tag (NTJ Pelajaran + OpenJLPT N5/N4)
                    // Tuple: (lesson_title, total, mastered, learning_stage_1_or_2)
                    let lesson_groups: Vec<(String, usize, usize, usize)> = if is_kotoba_lessons {
                        let mut map: BTreeMap<String, (usize, usize, usize)> = BTreeMap::new();
                        for (c, stage, mastered, _) in &matched {
                            let lesson = lesson_of(c);
                            let entry = map.entry(lesson).or_insert((0, 0, 0));
                            entry.0 += 1;
                            if *mastered {
                                entry.1 += 1;
                            } else if *stage > 0 {
                                entry.2 += 1;
                            }
                        }
                        let mut groups: Vec<(String, usize, usize, usize)> = map
                            .into_iter()
                            .map(|(k, (tot, mast, learn))| (k, tot, mast, learn))
                            .collect();
                        groups.sort_by_key(|g| lesson_order(&g.0));
                        groups
                    } else {
                        Vec::new()
                    };

                    let page_items: Vec<(Card, u8, bool, bool)> = if is_kana_grid {
                        matched
                    } else {
                        matched.into_iter().take(limit).collect()
                    };

                    let guide = by_reading
                        .then(|| {
                            let first = |c: &Card| reading_sort_key(&c.reading_kana, &c.term).1.chars().next();
                            Some((first(&page_items.first()?.0)?, first(&page_items.last()?.0)?))
                        })
                        .flatten();
                    let can_select =
                        !is_kotoba_lessons && bf != BrowseFilter::Particles && !page_items.is_empty();
                    let in_select = select_mode.get() && can_select;
                    let sel_set = selected_guids.get();
                    let sel_cnt = sel_set.len();
                    let custom_p_list = custom_particles();
                    let total_particle_bank = builtin_n5_particles().len() + custom_p_list.len();
                    let patterns: Vec<pack_screens::PatternRow> = if is_deck_patterns {
                        all.iter()
                            .filter(|c| {
                                c.kind == Kind::Kotoba
                                    && c.jlpt_display == pola_lv
                                    && c.term.starts_with(['〜', '～'])
                                    && (q_lower.is_empty()
                                        || c.term.contains(&q_lower)
                                        || c.display_meaning().to_lowercase().contains(&q_lower))
                            })
                            .map(|c| {
                                let evs = by_card.get(c.guid.as_str()).map(Vec::as_slice).unwrap_or(&[]);
                                let st = derive_state_with_mode(evs, now, srs_mode(), platform::tz_offset_minutes());
                                (c.clone(), st.stage, st.mastered)
                            })
                            .collect()
                    } else {
                        Vec::new()
                    };
                    let browse_badge_lbl = if is_deck_patterns {
                        i18n::pattern_count(patterns.len())
                    } else if bf == BrowseFilter::Particles {
                        i18n::question_count(total_particle_bank)
                    } else {
                        i18n::card_count(fmt_num(total_matched))
                    };
                    let visible_guids = full_matched_guids.clone();
                    let visible_unmastered_guids = full_unmastered_guids.clone();
                    let all_visible_selected = !visible_guids.is_empty()
                        && visible_guids.iter().all(|g| sel_set.contains(g));

                    view! {
                        {if in_select {
                            let vg_all = visible_guids.clone();
                            let vg_unm = visible_unmastered_guids.clone();
                            view! {
                                <header class="app-bar app-bar-cab">
                                    <div class="app-bar-left">
                                        <button class="icon-btn cab-icon" aria-label=i18n::CAB_CANCEL_SELECT on:click=move |_| {
                                            platform::haptic_tap();
                                            set_select_mode.set(false);
                                            set_selected_guids.set(HashSet::new());
                                        }>
                                            <span inner_html=ICON_X></span>
                                        </button>
                                        <h1 class="app-title cab-title">{i18n::selected_count(sel_cnt)}</h1>
                                    </div>
                                    <div class="cab-actions">
                                        {if !vg_unm.is_empty() {
                                            view! {
                                                <button class="cab-btn" on:click=move |_| {
                                                    platform::haptic_tap();
                                                    let set: HashSet<String> = vg_unm.iter().cloned().collect();
                                                    set_selected_guids.set(set);
                                                }>{i18n::CAB_UNMARK}</button>
                                            }.into_any()
                                        } else {
                                            view! { <span></span> }.into_any()
                                        }}
                                        <button class="cab-btn" on:click=move |_| {
                                            platform::haptic_tap();
                                            if all_visible_selected {
                                                set_selected_guids.set(HashSet::new());
                                            } else {
                                                let set: HashSet<String> = vg_all.iter().cloned().collect();
                                                set_selected_guids.set(set);
                                            }
                                        }>
                                            {if all_visible_selected { i18n::CAB_RESET_SELECTION } else { i18n::CAB_SELECT_ALL }}
                                        </button>
                                    </div>
                                </header>
                            }.into_any()
                        } else {
                            view! {
                                <header class="app-bar">
                                    <div class="title-block">
                                        <h1 class="app-title">{i18n::BROWSE_TITLE}</h1>
                                    </div>
                                    <div class="row-right">
                                        <span class="badge">{browse_badge_lbl}</span>
                                    </div>
                                </header>
                            }.into_any()
                        }}
                        <main class="content">
                            {(bf != BrowseFilter::Particles).then(|| view! {
                            <div class="search-box">
                                <span inner_html=ICON_SEARCH></span>
                                <input
                                    type="search"
                                    aria-label=i18n::BROWSE_SEARCH_LABEL
                                    placeholder=i18n::BROWSE_SEARCH_PLACEHOLDER
                                    prop:value=move || browse_query.get()
                                    on:input=move |ev| {
                                        set_browse_query.set(event_target_value(&ev));
                                        set_browse_limit.set(50);
                                    }
                                />
                            </div>
                            })}
                            <div class="chip-row">
                                <button aria-pressed=if bf == BrowseFilter::All { "true" } else { "false" } class=if bf == BrowseFilter::All { "chip-btn active" } else { "chip-btn" } on:click=move |_| { set_browse_filter.set(BrowseFilter::All); set_browse_lesson.set(None); set_browse_limit.set(50); }>{i18n::BROWSE_FILTER_ALL}</button>
                                <button aria-pressed=if bf == BrowseFilter::Kana { "true" } else { "false" } class=if bf == BrowseFilter::Kana { "chip-btn active" } else { "chip-btn" } on:click=move |_| { set_browse_filter.set(BrowseFilter::Kana); set_browse_lesson.set(None); set_browse_limit.set(50); }>{i18n::MODE_KANA}</button>
                                <button aria-pressed=if bf == BrowseFilter::Kanji { "true" } else { "false" } class=if bf == BrowseFilter::Kanji { "chip-btn active" } else { "chip-btn" } on:click=move |_| { set_browse_filter.set(BrowseFilter::Kanji); set_browse_lesson.set(None); set_browse_limit.set(50); }>{i18n::MODE_KANJI}</button>
                                <button aria-pressed=if bf == BrowseFilter::Kotoba { "true" } else { "false" } class=if bf == BrowseFilter::Kotoba { "chip-btn active" } else { "chip-btn" } on:click=move |_| { set_browse_filter.set(BrowseFilter::Kotoba); set_browse_lesson.set(None); set_browse_limit.set(50); }>{i18n::MODE_KOTOBA}</button>
                                <button aria-pressed=if bf == BrowseFilter::Particles { "true" } else { "false" } class=if bf == BrowseFilter::Particles { "chip-btn active" } else { "chip-btn" } on:click=move |_| { set_browse_filter.set(BrowseFilter::Particles); set_browse_lesson.set(None); set_select_mode.set(false); }>{i18n::BROWSE_PARTICLE}</button>
                                <button aria-pressed=if bf == BrowseFilter::Leech { "true" } else { "false" } class=if bf == BrowseFilter::Leech { "chip-btn active" } else { "chip-btn" } on:click=move |_| { set_browse_filter.set(BrowseFilter::Leech); set_browse_lesson.set(None); set_browse_limit.set(50); }>{i18n::BROWSE_FILTER_LEECH}</button>
                            </div>
                            {if let Some((b_done, b_total)) = ai_batch_progress.get() {
                                let b_lbl = ai_batch_label.get();
                                let b_pct = (b_done * 100).checked_div(b_total).unwrap_or(0);
                                view! {
                                    <div class="card compact-drill-card">
                                        <div class="row-between">
                                            <span class="eyebrow accent-text">{b_lbl.clone()}</span>
                                            <button class="btn-tap" on:click=move |_| set_screen.set(Screen::AiBatch)>{i18n::AI_BATCH_SEE}</button>
                                            <button class="btn-ghost-sm danger-text" on:click=move |_| {
                                                platform::haptic_tap();
                                                set_ai_batch_cancel.set(true);
                                            }>{i18n::AI_BATCH_STOP}</button>
                                        </div>
                                        <div class="muted-sm mt-6">{i18n::ai_batch_progress(b_done, b_total)}</div>
                                        <div class="progress-track mt-6">
                                            <div class="progress-fill" style=format!("width:{b_pct}%;")></div>
                                        </div>
                                    </div>
                                }.into_any()
                            } else {
                                view! { <span></span> }.into_any()
                            }}

                            {if is_kana_grid {
                                let group_cards: Vec<Card> =
                                    page_items.iter().map(|(c, _, _, _)| c.clone()).collect();
                                let group_all_guids: Vec<String> =
                                    group_cards.iter().map(|c| c.guid.clone()).collect();
                                let group_unm_guids: Vec<String> = page_items
                                    .iter()
                                    .filter(|(_, _, mastered, _)| !*mastered)
                                    .map(|(c, _, _, _)| c.guid.clone())
                                    .collect();
                                let group_cnt = group_cards.len();
                                let group_unm_cnt = group_unm_guids.len();
                                let group_active = group_cards.iter().any(|c| {
                                    let evs = by_card.get(c.guid.as_str()).map(Vec::as_slice).unwrap_or(&[]);
                                    let st = derive_state_with_mode(evs, now, srs_mode(), platform::tz_offset_minutes());
                                    !(st.mastered && st.due_at.is_none())
                                });
                                let g_pct = (matched_mast * 100).checked_div(group_cnt).unwrap_or(0);
                                let g_touched_pct = ((matched_mast + matched_learn) * 100)
                                    .checked_div(group_cnt)
                                    .unwrap_or(0);
                                let script_lbl = if b_script == KanaFilter::Katakana {
                                    i18n::KANA_KATA
                                } else {
                                    i18n::KANA_HIRA
                                };
                                let cta_lbl = i18n::drill_group_cta(script_lbl, b_group.short_label());
                                let is_yoon = b_group == KanaGroup::Yoon;
                                let col_headers: &[&str] = if is_yoon {
                                    &["YA", "YU", "YO"]
                                } else {
                                    &["A", "I", "U", "E", "O"]
                                };
                                let row_cls = if is_yoon { "gojuon-row-3" } else { "gojuon-row-5" };
                                let rows = build_gojuon_rows(&page_items, b_group);
                                let kana_ctx = group_all_guids.clone();
                                view! {
                                    <div class="seg-group">
                                        <button aria-pressed=if b_script != KanaFilter::Katakana { "true" } else { "false" } class=if b_script != KanaFilter::Katakana { "seg-btn active" } else { "seg-btn" } on:click=move |_| set_browse_kana_script.set(KanaFilter::Hiragana)>{i18n::KANA_HIRA}</button>
                                        <button aria-pressed=if b_script == KanaFilter::Katakana { "true" } else { "false" } class=if b_script == KanaFilter::Katakana { "seg-btn active" } else { "seg-btn" } on:click=move |_| set_browse_kana_script.set(KanaFilter::Katakana)>{i18n::KANA_KATA}</button>
                                    </div>
                                    <div class="seg-group">
                                        <button aria-pressed=if b_group == KanaGroup::Basic { "true" } else { "false" } class=if b_group == KanaGroup::Basic { "seg-btn active" } else { "seg-btn" } on:click=move |_| set_browse_kana_group.set(KanaGroup::Basic)>{i18n::KANA_GROUP_BASIC}</button>
                                        <button aria-pressed=if b_group == KanaGroup::Dakuten { "true" } else { "false" } class=if b_group == KanaGroup::Dakuten { "seg-btn active" } else { "seg-btn" } on:click=move |_| set_browse_kana_group.set(KanaGroup::Dakuten)>{i18n::KANA_GROUP_DAKUTEN}</button>
                                        <button aria-pressed=if b_group == KanaGroup::Yoon { "true" } else { "false" } class=if b_group == KanaGroup::Yoon { "seg-btn active" } else { "seg-btn" } on:click=move |_| set_browse_kana_group.set(KanaGroup::Yoon)>{i18n::KANA_GROUP_YOON}</button>
                                    </div>
                                    {(!in_select).then(|| view! {
                                        <div class="card compact-drill-card">
                                            <div class="row-between">
                                                <div class="legend-inline">
                                                    <span class="legend-dot cell-new"></span>
                                                    <span class="legend-dot cell-learning"></span>
                                                    <span class="legend-dot cell-mastered"></span>
                                                    <span class="muted-sm">{i18n::mastered_ratio(matched_mast, group_cnt)}</span>
                                                    {(matched_learn > 0).then(|| view! {
                                                        <span class="lesson-sub-stat">{i18n::learning_extra(matched_learn)}</span>
                                                    })}
                                                </div>
                                            </div>
                                            <div class="progress-track mt-6">
                                                <div class="progress-fill-learning" style=format!("width:{g_touched_pct}%;")></div>
                                                <div class="progress-fill" style=format!("width:{g_pct}%;")></div>
                                            </div>
                                            {if group_active {
                                                view! {
                                                    <button
                                                        class="btn btn-primary btn-sm mt-10"
                                                        on:click=move |_| start_subset_srs(group_cards.clone(), SessionKind::Kana)
                                                    >
                                                        {cta_lbl}
                                                    </button>
                                                }.into_any()
                                            } else {
                                                view! { <div class="notif-status-pill skipped mt-10">{i18n::BROWSE_ALL_KNOWN_MSG}</div> }.into_any()
                                            }}
                                            <div class="ai-btn-row mt-6">
                                                {if group_unm_cnt > 0 {
                                                    let gu = group_unm_guids.clone();
                                                    view! {
                                                        <button class="btn btn-secondary btn-sm" style="flex:1;" on:click=move |_| {
                                                            platform::haptic_tap();
                                                            set_known_confirm.set(Some(KnownConfirmAction::Mark(gu.clone())));
                                                        }>{i18n::mark_all_known(group_unm_cnt)}</button>
                                                    }.into_any()
                                                } else {
                                                    let ga = group_all_guids.clone();
                                                    view! {
                                                        <button class="btn btn-secondary btn-sm danger-text" style="flex:1;" on:click=move |_| {
                                                            platform::haptic_tap();
                                                            set_known_confirm.set(Some(KnownConfirmAction::Unmark(ga.clone())));
                                                        }>{i18n::unmark_all_known(group_cnt)}</button>
                                                    }.into_any()
                                                }}
                                            </div>
                                        </div>
                                    })}
                                    <div class="gojuon-table">
                                        <div class=format!("gojuon-head {row_cls}")>
                                            <span></span>
                                            {col_headers.iter().map(|&h| view! { <span class="gojuon-col-lbl">{h}</span> }).collect_view()}
                                        </div>
                                        {rows.into_iter().map(|(row_lbl, cells)| {
                                            view! {
                                                <div class=row_cls>
                                                    <span class="gojuon-row-lbl">{row_lbl}</span>
                                                    {cells.into_iter().map(|slot| {
                                                        if let Some((c, stage, mastered, _)) = slot {
                                                            let guid = c.guid.clone();
                                                            let is_sel = in_select && sel_set.contains(&guid);
                                                            let base_cls = if mastered {
                                                                "kana-cell cell-mastered"
                                                            } else if stage > 0 {
                                                                "kana-cell cell-learning"
                                                            } else {
                                                                "kana-cell cell-new"
                                                            };
                                                            let cls = if is_sel {
                                                                format!("{base_cls} cell-selected")
                                                            } else {
                                                                base_cls.to_string()
                                                            };
                                                            let cell_ctx = kana_ctx.clone();
                                                            let g_hold = guid.clone();
                                                            view! {
                                                                <button class=cls on:contextmenu=move |ev| long_select(ev, g_hold.clone()) on:click=move |_| {
                                                                    if in_select {
                                                                        platform::haptic_tap();
                                                                        let g = guid.clone();
                                                                        set_selected_guids.update(|s| {
                                                                            if !s.remove(&g) {
                                                                                s.insert(g);
                                                                            }
                                                                        });
                                                                    } else {
                                                                        open_detail_in_context(guid.clone(), cell_ctx.clone());
                                                                    }
                                                                }>
                                                                    {is_sel.then(|| view! { <span class="cell-check">"✓"</span> })}
                                                                    <span class="kana-glyph">{c.term}</span>
                                                                    <span class="kana-romaji">{c.reading_romaji}</span>
                                                                </button>
                                                            }.into_any()
                                                        } else {
                                                            view! { <span class="kana-spacer" aria-hidden="true"></span> }.into_any()
                                                        }
                                                    }).collect_view()}
                                                </div>
                                            }
                                        }).collect_view()}
                                    </div>
                                }.into_any()
                            } else if is_kanji_grid {
                                let kanji_cnt = full_matched_cards.len();
                                let kanji_unm_guids = full_unmastered_guids.clone();
                                let kanji_unm_cnt = kanji_unm_guids.len();
                                let kanji_all_guids = full_matched_guids.clone();
                                let kanji_ctx = full_matched_guids.clone();
                                let kanji_active = full_matched_cards.iter().any(|c| {
                                    let evs = by_card.get(c.guid.as_str()).map(Vec::as_slice).unwrap_or(&[]);
                                    let st = derive_state_with_mode(evs, now, srs_mode(), platform::tz_offset_minutes());
                                    !(st.mastered && st.due_at.is_none())
                                });
                                let k_pct = (matched_mast * 100).checked_div(kanji_cnt).unwrap_or(0);
                                let k_touched_pct = ((matched_mast + matched_learn) * 100)
                                    .checked_div(kanji_cnt)
                                    .unwrap_or(0);
                                let kanji_cta = match b_kanji_lv {
                                    JlptFilter::N5 => i18n::KANJI_CTA_N5,
                                    JlptFilter::N4 => i18n::KANJI_CTA_N4,
                                    JlptFilter::All => i18n::KANJI_CTA_ALL,
                                };
                                let notes_map_k = user_notes.get();
                                let missing_k_mn = full_matched_cards
                                    .iter()
                                    .filter(|c| notes_map_k.get(&c.guid).is_none_or(|n| n.note.trim().is_empty()))
                                    .count();
                                let kanji_pool = full_matched_cards.clone();
                                let kanji_ai_pool = full_matched_cards.clone();
                                let kanji_batch_lbl = match b_kanji_lv {
                                    JlptFilter::N5 => i18n::KANJI_STORY_N5.to_string(),
                                    JlptFilter::N4 => i18n::KANJI_STORY_N4.to_string(),
                                    JlptFilter::All => i18n::KANJI_STORY_ALL.to_string(),
                                };
                                view! {
                                    {(!n5_only).then(|| view! {
                                    <div class="lv-tabs kanji-tabs">
                                        <button aria-pressed=if b_kanji_lv == JlptFilter::All { "true" } else { "false" } class=if b_kanji_lv == JlptFilter::All { "active" } else { "" } on:click=move |_| { set_browse_kanji_level.set(JlptFilter::All); set_browse_limit.set(50); }>{i18n::KANJI_FILTER_ALL}</button>
                                        <button aria-pressed=if b_kanji_lv == JlptFilter::N5 { "true" } else { "false" } class=if b_kanji_lv == JlptFilter::N5 { "active" } else { "" } on:click=move |_| { set_browse_kanji_level.set(JlptFilter::N5); set_browse_limit.set(50); }>"N5"</button>
                                        <button aria-pressed=if b_kanji_lv == JlptFilter::N4 { "true" } else { "false" } class=if b_kanji_lv == JlptFilter::N4 { "active" } else { "" } on:click=move |_| { set_browse_kanji_level.set(JlptFilter::N4); set_browse_limit.set(50); }>"N4"</button>
                                    </div>
                                    })}
                                    {(!in_select).then(|| view! {
                                        <section class="mod">
                                            <div class="grid-head">
                                                <span><b>{matched_mast}</b>" "{i18n::mastered_of(kanji_cnt)}</span>
                                                <span>{i18n::KANJI_ORDER_NOTE}</span>
                                            </div>
                                            <div class="progress-track lesson-bar">
                                                <div class="progress-fill-learning" style=format!("width:{k_touched_pct}%;")></div>
                                                <div class="progress-fill" style=format!("width:{k_pct}%;")></div>
                                            </div>
                                            <div class="lesson-legend">
                                                <span><i class="legend-dot cell-mastered"></i>{i18n::LESSON_LEGEND_MASTERED}</span>
                                                <span><i class="legend-dot cell-learning"></i>{i18n::LESSON_LEGEND_LEARNING}</span>
                                                <span><i class="legend-dot cell-new"></i>{i18n::LESSON_LEGEND_NEW}</span>
                                            </div>
                                            <div class="lesson-cta">
                                                {if kanji_active {
                                                    view! {
                                                        <button class="btn btn-primary" on:click=move |_| start_subset_srs(kanji_pool.clone(), SessionKind::Kanji)>
                                                            {kanji_cta}
                                                        </button>
                                                    }.into_any()
                                                } else {
                                                    view! { <div class="notif-status-pill skipped">{i18n::BROWSE_ALL_KNOWN_MSG}</div> }.into_any()
                                                }}
                                            </div>
                                            {if kanji_unm_cnt > 0 {
                                                let ku = kanji_unm_guids.clone();
                                                view! {
                                                    <button class="mod-row" on:click=move |_| {
                                                        platform::haptic_tap();
                                                        set_known_confirm.set(Some(KnownConfirmAction::Mark(ku.clone())));
                                                    }>
                                                        <span><div class="t">{i18n::LESSON_MARK_ALL}</div><div class="s">{i18n::KANJI_MARK_ALL_SUB}</div></span>
                                                        <span class="go">{i18n::LESSON_ROW_PICK}</span>
                                                    </button>
                                                }.into_any()
                                            } else {
                                                let ka = kanji_all_guids.clone();
                                                view! {
                                                    <button class="mod-row weak" on:click=move |_| {
                                                        platform::haptic_tap();
                                                        set_known_confirm.set(Some(KnownConfirmAction::Unmark(ka.clone())));
                                                    }>
                                                        <span><div class="t">{i18n::unmark_all_known(kanji_cnt)}</div></span>
                                                        <span class="go">{i18n::LESSON_ROW_PICK}</span>
                                                    </button>
                                                }.into_any()
                                            }}
                                            <button
                                                class="mod-row"
                                                on:click=move |_| {
                                                    platform::haptic_tap();
                                                    start_batch_ai_mnemonics(
                                                        kanji_ai_pool.clone(),
                                                        kanji_batch_lbl.clone(),
                                                        missing_k_mn == 0,
                                                    );
                                                }
                                            >
                                                <span><div class="t">{if missing_k_mn > 0 { i18n::kanji_story_missing(missing_k_mn) } else { i18n::AI_STORY_REGENERATE.to_string() }}</div></span>
                                                <span class="go">{i18n::LESSON_ROW_MAKE}</span>
                                            </button>
                                        </section>
                                    })}
                                    <div class="kana-grid">
                                        {page_items.into_iter().map(|(c, stage, mastered, _)| {
                                            let guid = c.guid.clone();
                                            let is_sel = in_select && sel_set.contains(&guid);
                                            let order_lbl = c.deck_order.map(|n| format!("#{n}")).unwrap_or_else(|| c.jlpt_display.clone());
                                            let base_cls = if mastered {
                                                "kana-cell cell-mastered"
                                            } else if stage > 0 {
                                                "kana-cell cell-learning"
                                            } else {
                                                "kana-cell cell-new"
                                            };
                                            let cls = if is_sel {
                                                format!("{base_cls} cell-selected")
                                            } else {
                                                base_cls.to_string()
                                            };
                                            let k_cell_ctx = kanji_ctx.clone();
                                            let g_hold = guid.clone();
                                            view! {
                                                <button class=cls on:contextmenu=move |ev| long_select(ev, g_hold.clone()) on:click=move |_| {
                                                    if in_select {
                                                        platform::haptic_tap();
                                                        let g = guid.clone();
                                                        set_selected_guids.update(|s| {
                                                            if !s.remove(&g) {
                                                                s.insert(g);
                                                            }
                                                        });
                                                    } else {
                                                        open_detail_in_context(guid.clone(), k_cell_ctx.clone());
                                                    }
                                                }>
                                                    {is_sel.then(|| view! { <span class="cell-check">"✓"</span> })}
                                                    <span class="kana-glyph">{c.term}</span>
                                                    <span class="kana-romaji">{order_lbl}</span>
                                                </button>
                                            }
                                        }).collect_view()}
                                    </div>
                                }.into_any()
                            } else if bf == BrowseFilter::Particles && pola_lv != "N5" {
                                let tabs = pola_tabs(pola_lv, set_browse_pola_level, target);
                                let body = if pola_lv == "N4" {
                                    view! {
                                        <section class="mod">
                                            <span class="mod-tab">{i18n::GRAMMAR_EYEBROW}</span>
                                            <button class="mod-row" on:click=move |_| start_grammar_drill(Some(true))>
                                                <span><div class="t">{i18n::CONJ_N4_ROW}</div><div class="s">{i18n::CONJ_N4_ROW_SUB}</div></span>
                                                <span class="go">{i18n::ROW_PRACTICE}</span>
                                            </button>
                                        </section>
                                    }
                                    .into_any()
                                } else if patterns.is_empty() && q_lower.is_empty() {
                                    let get: components::EmptyAction = (i18n::PACK_GET, Box::new(open_pack_screen));
                                    view! {
                                        <div class="text-center">
                                            {components::empty_state(illustrations::ILL_RAIL, 200, i18n::pattern_missing_title(pola_lv), i18n::PATTERN_MISSING_BODY, Some(get))}
                                        </div>
                                    }
                                    .into_any()
                                } else {
                                    let mut groups: BTreeMap<(u8, u32), (String, Vec<pack_screens::PatternRow>)> = BTreeMap::new();
                                    for row in patterns {
                                        let lesson = lesson_of(&row.0);
                                        groups
                                            .entry(lesson_order(&lesson))
                                            .or_insert_with(|| (lesson_label(&lesson), Vec::new()))
                                            .1
                                            .push(row);
                                    }
                                    pack_screens::pattern_view(
                                        pola_lv,
                                        groups.into_values().collect(),
                                        ai_busy_particles,
                                        move |cards| start_subset_srs(cards, SessionKind::Kotoba),
                                        on_ai_pattern_cloze,
                                        open_detail_in_context,
                                    )
                                    .into_any()
                                };
                                view! { {tabs} {body} }.into_any()
                            } else if bf == BrowseFilter::Particles {
                                let fmode = furigana_mode();
                                let mastered_k = mastered_kanji_set();
                                let furi_rev = furi_revealed.get();
                                let custom_cnt = custom_p_list.len();
                                let show_ai = show_particle_ai.get();
                                let busy_ai = ai_busy_particles.get();
                                let p_cnt = ai_particle_count.get();
                                let guides: Vec<_> = n5_particle_guides()
                                    .iter()
                                    .filter(|g| {
                                        q_lower.is_empty()
                                            || g.particle.contains(&q_lower)
                                            || g.romaji.to_lowercase().contains(&q_lower)
                                            || g.role_id.to_lowercase().contains(&q_lower)
                                            || g.example_id.to_lowercase().contains(&q_lower)
                                    })
                                    .collect();
                                view! {
                                    {pola_tabs(pola_lv, set_browse_pola_level, target)}
                                    <section class="mod">
                                        <span class="mod-tab">{i18n::PARTICLE_EYEBROW}</span>
                                        <div class="mod-lead">
                                            <p>
                                                {if custom_cnt > 0 {
                                                    i18n::particle_bank_with_ai(total_particle_bank, custom_cnt)
                                                } else {
                                                    i18n::particle_bank(total_particle_bank)
                                                }}
                                            </p>
                                            <button class="btn btn-primary" on:click=move |_| start_particle_drill()>{i18n::PARTICLE_CTA}</button>
                                        </div>
                                        <button class="mod-row" aria-expanded=if show_ai { "true" } else { "false" } on:click=move |_| {
                                            platform::haptic_tap();
                                            set_show_particle_ai.update(|v| *v = !*v);
                                        }>
                                            <span><div class="t">{i18n::PARTICLE_AI_ROW}</div><div class="s">{i18n::PARTICLE_AI_ROW_SUB}</div></span>
                                            <span class="go">{if show_ai { i18n::FOLD_CLOSE } else { i18n::PARTICLE_AI_GO }}</span>
                                        </button>
                                        {show_ai.then(|| view! {
                                            <div class="divider"></div>
                                            <div class="add-form">
                                                <div class="eyebrow accent-text">{i18n::PARTICLE_AI_EYEBROW}</div>
                                                <div class="seg-group">
                                                    {[3_usize, 5, 8].into_iter().map(|n| view! {
                                                        <button
                                                            type="button"
                                                            aria-pressed=if p_cnt == n { "true" } else { "false" } class=if p_cnt == n { "seg-btn active" } else { "seg-btn" }
                                                            on:click=move |_| set_ai_particle_count.set(n)
                                                        >
                                                            {i18n::question_count(n)}
                                                        </button>
                                                    }).collect_view()}
                                                </div>
                                                <input
                                                    class="field-input"
                                                    type="text"
                                                    aria-label=i18n::PARTICLE_AI_FOCUS_LABEL
                                                    placeholder=i18n::PARTICLE_AI_FOCUS_PLACEHOLDER
                                                    prop:value=move || ai_particle_focus.get()
                                                    on:input=move |ev| set_ai_particle_focus.set(event_target_value(&ev))
                                                />
                                                <button
                                                    class="btn btn-primary btn-sm"
                                                    disabled=busy_ai
                                                    on:click=on_ai_generate_particles
                                                >
                                                    {if busy_ai { i18n::PARTICLE_AI_BUSY } else { i18n::PARTICLE_AI_SUBMIT }}
                                                </button>
                                            </div>
                                        })}
                                    </section>
                                    <section class="mod">
                                        <span class="mod-tab">{i18n::GRAMMAR_EYEBROW}</span>
                                        <button class="mod-row" on:click=move |_| start_grammar_drill(Some(false))>
                                            <span><div class="t">{i18n::CONJ_ROW}</div><div class="s">{i18n::CONJ_ROW_SUB}</div></span>
                                            <span class="go">{i18n::ROW_PRACTICE}</span>
                                        </button>
                                        <button class="mod-row" on:click=move |_| start_grammar_drill(None)>
                                            <span><div class="t">{i18n::PATTERN_ROW}</div><div class="s">{i18n::PATTERN_ROW_SUB}</div></span>
                                            <span class="go">{i18n::ROW_PRACTICE}</span>
                                        </button>
                                    </section>
                                    <section class="mod">
                                        <span class="mod-tab">{i18n::PARTICLE_GUIDE_EYEBROW}</span>
                                        {guides.into_iter().enumerate().map(|(gi, g)| {
                                            let speak_ex = strip_furigana(g.example_furigana);
                                            let hidden = parse_furigana(g.example_furigana).iter().any(|seg| {
                                                seg.reading.is_some()
                                                    && (fmode == "tap"
                                                        || (fmode == "smart"
                                                            && should_hide_furigana_for_base(&seg.base, &mastered_k)))
                                            });
                                            view! {
                                                <details class="particle-card" open=gi == 0>
                                                    <summary class="particle-head">
                                                        <span class="particle-glyph" lang="ja">{g.particle}</span>
                                                        <div class="particle-meta">
                                                            <div class="particle-role">{g.role_id}</div>
                                                            <div class="particle-read">{i18n::particle_reading(g.romaji)}</div>
                                                        </div>
                                                        <button
                                                            class="icon-mini particle-speak"
                                                            aria-label=i18n::DRILL_SPEAK_LABEL
                                                            on:click=move |_| {
                                                                let t = speak_ex.clone();
                                                                spawn_local(async move {
                                                                    platform::tts_speak(&t).await;
                                                                });
                                                            }
                                                        >
                                                            <span inner_html=ICON_VOLUME></span>
                                                        </button>
                                                    </summary>
                                                    <div class="particle-body">
                                                    {if hidden {
                                                        view! {
                                                            <button
                                                                type="button"
                                                                lang="ja"
                                                                class="particle-sentence tappable"
                                                                aria-pressed=if furi_rev { "true" } else { "false" }
                                                                on:click=move |_| set_furi_revealed.update(|v| *v = !*v)
                                                            >
                                                                {render_particle_example(g.example_furigana, g.particle, &fmode, furi_rev, &mastered_k)}
                                                            </button>
                                                        }.into_any()
                                                    } else {
                                                        view! {
                                                            <div lang="ja" class="particle-sentence">
                                                                {render_particle_example(g.example_furigana, g.particle, &fmode, furi_rev, &mastered_k)}
                                                            </div>
                                                        }.into_any()
                                                    }}
                                                    <div class="muted-sm">{g.example_id}</div>
                                                    {hidden.then(|| view! {
                                                        <div class="muted-sm mt-6" style="font-size:11px;">{if fmode == "smart" { i18n::FURIGANA_HINT_SMART } else { i18n::FURIGANA_HINT_TAP }}</div>
                                                    })}
                                                    </div>
                                                </details>
                                            }
                                        }).collect_view()}
                                    </section>
                                }.into_any()
                            } else if is_kotoba_lessons {
                                let level_tabs = ["", "N5", "N4", "N3", "N2", "N1"]
                                    .into_iter()
                                    .filter(|lv| lv.is_empty() || level_in_target(lv, target))
                                    .map(|lv| {
                                        let on = lv == kotoba_lv;
                                        view! {
                                            <button
                                                class=on.then_some("active")
                                                aria-pressed=on.to_string()
                                                on:click=move |_| set_browse_kotoba_level.set(lv)
                                            >{if lv.is_empty() { i18n::LEVEL_ALL } else { lv }}</button>
                                        }
                                    })
                                    .collect_view();
                                let list = if lesson_groups.is_empty() {
                                    if matches!(kotoba_lv, "N3" | "N2" | "N1") {
                                        let get: components::EmptyAction =
                                            (i18n::PACK_GET, Box::new(open_pack_screen));
                                        view! {
                                            <div class="text-center">
                                                {components::empty_state(illustrations::ILL_RAIL, 200, i18n::pack_missing_title(kotoba_lv), i18n::PACK_MISSING_BODY, Some(get))}
                                            </div>
                                        }
                                        .into_any()
                                    } else {
                                        view! { <p class="muted-sm empty-line">{i18n::BROWSE_EMPTY}</p> }.into_any()
                                    }
                                } else {
                                    view! {
                                        <div class="opt-stack">
                                            {lesson_groups.into_iter().map(|(lesson, tot, mast, learn)| {
                                                let les_click = lesson.clone();
                                                let (num_badge, eyebrow_lbl, topic_title) =
                                                    split_lesson_title(&lesson);
                                                let pct = (mast * 100).checked_div(tot).unwrap_or(0);
                                                let touched_pct = ((mast + learn) * 100).checked_div(tot).unwrap_or(0);
                                                view! {
                                                    <button class="lesson-card" on:click=move |_| {
                                                        platform::haptic_tap();
                                                        set_browse_lesson.set(Some(les_click.clone()));
                                                        set_browse_limit.set(50);
                                                    }>
                                                        <div class="lesson-head">
                                                            <span class="lesson-num">{num_badge}</span>
                                                            <div class="lesson-meta">
                                                                <div class="lesson-eyebrow">{eyebrow_lbl}</div>
                                                                <div class="lesson-topic">{topic_title}</div>
                                                            </div>
                                                            <div class="lesson-stat-col">
                                                                <span class="badge">{format!("{mast}/{tot}")}</span>
                                                                {(learn > 0).then(|| view! {
                                                                    <span class="lesson-sub-stat">{i18n::learning_plus(learn)}</span>
                                                                })}
                                                            </div>
                                                        </div>
                                                        <div class="progress-track mt-10">
                                                            <div class="progress-fill-learning" style=format!("width:{touched_pct}%;")></div>
                                                            <div class="progress-fill" style=format!("width:{pct}%;")></div>
                                                        </div>
                                                    </button>
                                                }
                                            }).collect_view()}
                                        </div>
                                    }.into_any()
                                };
                                view! {
                                    {(!n5_only).then(|| view! { <section class="mod"><div class="lv-tabs">{level_tabs}</div></section> })}
                                    {list}
                                }
                                .into_any()
                            } else {
                                let row_ctx_guids = full_matched_guids.clone();
                                let lesson_banner = sel_lesson.clone().map(|les| {
                                    let les_cards = full_matched_cards.clone();
                                    let les_tot = les_cards.len();
                                    let les_mast = matched_mast;
                                    let les_learn = matched_learn;
                                    let les_unm_guids = full_unmastered_guids.clone();
                                    let les_unm_cnt = les_unm_guids.len();
                                    let les_all_guids = full_matched_guids.clone();
                                    let les_active = les_cards.iter().any(|c| {
                                        let evs = by_card
                                            .get(c.guid.as_str())
                                            .map(Vec::as_slice)
                                            .unwrap_or(&[]);
                                        let st = derive_state_with_mode(evs, now, srs_mode(), platform::tz_offset_minutes());
                                        !(st.mastered && st.due_at.is_none())
                                    });
                                    let les_pct = (les_mast * 100).checked_div(les_tot).unwrap_or(0);
                                    let les_touched_pct = ((les_mast + les_learn) * 100)
                                        .checked_div(les_tot)
                                        .unwrap_or(0);
                                    let (num_badge, _eyebrow_lbl, topic_title) =
                                        split_lesson_title(&les);
                                    let les_level = les_cards
                                        .first()
                                        .map(|c| c.jlpt_display.clone())
                                        .unwrap_or_default();
                                    let lesson_order = ordered_lessons(&all);
                                    let lesson_pos = lesson_order.iter().position(|l| *l == les);
                                    let prev_lesson = lesson_pos
                                        .and_then(|p| p.checked_sub(1))
                                        .and_then(|p| lesson_order.get(p).cloned());
                                    let next_lesson = lesson_pos.and_then(|p| lesson_order.get(p + 1).cloned());
                                    let les_for_ai = (les.clone(), lesson_label(&les));
                                    let existing_terms: Vec<String> =
                                        les_cards.iter().map(|c| c.term.clone()).collect();
                                    let notes_map_l = user_notes.get();
                                    let missing_les_mn = les_cards
                                        .iter()
                                        .filter(|c| notes_map_l.get(&c.guid).is_none_or(|n| n.note.trim().is_empty()))
                                        .count();
                                    let cards_for_mn = les_cards.clone();
                                    let les_mn_lbl = i18n::lesson_story_label(&les);
                                    let cards_for_srs = les_cards;
                                    view! {
                                        <button class="back-pill" on:click=move |_| {
                                            set_browse_lesson.set(None);
                                        }>
                                            {i18n::BROWSE_ALL_LESSONS}
                                        </button>
                                        {components::station_plate(
                                            topic_title.clone(),
                                            les_level,
                                            view! {
                                                <div class="sign-name">{lesson_label(&les)}</div>
                                                <div class="sign-sub">{i18n::lesson_stats(les_tot, les_mast)}</div>
                                                {(num_badge != "詞").then(|| view! { <div lang="ja" class="sign-sub jp">{topic_title.clone()}</div> })}
                                            },
                                            (prev_lesson.is_some() || next_lesson.is_some()).then(|| components::sign_band(
                                                i18n::LESSON_NAV_LABEL.to_string(),
                                                view! {
                                                    {match prev_lesson {
                                                        Some(p) => {
                                                            let label = lesson_label(&p);
                                                            components::band_step(label, i18n::LESSON_PREV.to_string(), false, move || {
                                                                set_browse_limit.set(50);
                                                                set_browse_lesson.set(Some(p.clone()));
                                                            }).into_any()
                                                        }
                                                        None => view! { <span class="band-step"></span> }.into_any(),
                                                    }}
                                                    {match next_lesson {
                                                        Some(n) => {
                                                            let label = lesson_label(&n);
                                                            components::band_step(label, i18n::LESSON_NEXT.to_string(), true, move || {
                                                                set_browse_limit.set(50);
                                                                set_browse_lesson.set(Some(n.clone()));
                                                            }).into_any()
                                                        }
                                                        None => view! { <span class="band-step fwd"></span> }.into_any(),
                                                    }}
                                                },
                                            )),
                                        )}
                                        <section class="mod">
                                            <div class="progress-track lesson-bar">
                                                <div class="progress-fill-learning" style=format!("width:{les_touched_pct}%;")></div>
                                                <div class="progress-fill" style=format!("width:{les_pct}%;")></div>
                                            </div>
                                            <div class="lesson-legend">
                                                <span><i class="legend-dot cell-mastered"></i>{i18n::LESSON_LEGEND_MASTERED}</span>
                                                <span><i class="legend-dot cell-learning"></i>{i18n::LESSON_LEGEND_LEARNING}</span>
                                                <span><i class="legend-dot cell-new"></i>{i18n::LESSON_LEGEND_NEW}</span>
                                            </div>
                                            {(!in_select).then(|| view! {
                                                <div class="lesson-cta">
                                                    {if les_active {
                                                        view! {
                                                            <button class="btn btn-primary" on:click=move |_| start_subset_srs(cards_for_srs.clone(), SessionKind::Kotoba)>
                                                                {i18n::LESSON_CTA}
                                                            </button>
                                                        }.into_any()
                                                    } else {
                                                        view! {
                                                            <div class="notif-status-pill skipped">{i18n::BROWSE_ALL_KNOWN_MSG}</div>
                                                        }.into_any()
                                                    }}
                                                </div>
                                                {if les_unm_cnt > 0 {
                                                    let lu = les_unm_guids.clone();
                                                    view! {
                                                        <button class="mod-row" on:click=move |_| {
                                                            platform::haptic_tap();
                                                            set_known_confirm.set(Some(KnownConfirmAction::Mark(lu.clone())));
                                                        }>
                                                            <span><div class="t">{i18n::LESSON_MARK_ALL}</div><div class="s">{i18n::LESSON_MARK_ALL_SUB}</div></span>
                                                            <span class="go">{i18n::LESSON_ROW_PICK}</span>
                                                        </button>
                                                    }.into_any()
                                                } else {
                                                    let la = les_all_guids.clone();
                                                    view! {
                                                        <button class="mod-row weak" on:click=move |_| {
                                                            platform::haptic_tap();
                                                            set_known_confirm.set(Some(KnownConfirmAction::Unmark(la.clone())));
                                                        }>
                                                            <span><div class="t">{i18n::unmark_all_known(les_tot)}</div></span>
                                                            <span class="go">{i18n::LESSON_ROW_PICK}</span>
                                                        </button>
                                                    }.into_any()
                                                }}
                                                <button class="mod-row" aria-expanded=move || if les_ai_open.get() { "true" } else { "false" } on:click=move |_| set_les_ai_open.update(|v| *v = !*v)>
                                                    <span><div class="t">{i18n::LESSON_HELP_ROW}</div><div class="s">{i18n::lesson_help_sub(les_tot)}</div></span>
                                                    <span class="go">{move || if les_ai_open.get() { i18n::FOLD_CLOSE } else { i18n::LESSON_ROW_OPEN }}</span>
                                                </button>
                                                <div class="mod-fold" style:display=move || if les_ai_open.get() { "" } else { "none" }>
                                                <button class="mod-row" on:click=move |_| {
                                                    platform::haptic_tap();
                                                    if ai_cards_lesson.get_untracked().0 != les_for_ai.0 {
                                                        set_ai_preview_cards.set(Vec::new());
                                                        set_ai_lesson_hint.set(String::new());
                                                    }
                                                    set_ai_cards_lesson.set(les_for_ai.clone());
                                                    set_ai_cards_existing.set(existing_terms.clone());
                                                    set_screen.set(Screen::AiCards);
                                                    platform::scroll_content_to_top();
                                                }>
                                                    <span><div class="t">{i18n::LESSON_AI_ROW}</div><div class="s">{i18n::LESSON_AI_ROW_SUB}</div></span>
                                                    <span class="go">{i18n::LESSON_ROW_OPEN}</span>
                                                </button>
                                                <button
                                                    class="mod-row"
                                                    on:click=move |_| {
                                                        platform::haptic_tap();
                                                        start_batch_ai_mnemonics(
                                                            cards_for_mn.clone(),
                                                            les_mn_lbl.clone(),
                                                            missing_les_mn == 0,
                                                        );
                                                    }
                                                >
                                                    <span><div class="t">{if missing_les_mn > 0 { i18n::story_missing(missing_les_mn) } else { i18n::AI_STORY_REGENERATE.to_string() }}</div></span>
                                                    <span class="go">{i18n::LESSON_ROW_MAKE}</span>
                                                </button>
                                                </div>
                                            })}
                                        </section>
                                    }
                                });
                                view! {
                                    {lesson_banner}
                                    {if page_items.is_empty() {
                                        let empty_msg = if bf == BrowseFilter::Leech && q_lower.is_empty() {
                                            i18n::BROWSE_EMPTY_LEECH
                                        } else {
                                            i18n::BROWSE_EMPTY
                                        };
                                        view! { <p class="muted-sm empty-line">{empty_msg}</p> }.into_any()
                                    } else {
                                        view! {
                                            {guide.map(|(a, b)| view! {
                                                <div class="guide-words">
                                                    <span lang="ja">{i18n::guide_range(a, b)}</span>
                                                    <span>{i18n::BROWSE_BY_READING}</span>
                                                </div>
                                            })}
                                            <div class="opt-stack">
                                                {page_items.into_iter().map(|(c, stage, mastered, _leech)| {
                                                    let guid = c.guid.clone();
                                                    let is_sel = in_select && sel_set.contains(&guid);
                                                    let meaning = c.display_meaning().to_string();
                                                    let tag = c.source_name.clone().unwrap_or_else(|| c.jlpt_display.clone());
                                                    let stage_lbl = if stage == 0 { i18n::STAGE_NEW.to_string() } else if mastered { i18n::STAGE_MASTERED.to_string() } else { i18n::stage_learning(stage) };
                                                    let row_ctx = row_ctx_guids.clone();
                                                    let g_hold = guid.clone();
                                                    view! {
                                                        <button class=if is_sel { "card-row row-selected" } else { "card-row" } on:contextmenu=move |ev| long_select(ev, g_hold.clone()) on:click=move |_| {
                                                            if in_select {
                                                                platform::haptic_tap();
                                                                let g = guid.clone();
                                                                set_selected_guids.update(|s| {
                                                                    if !s.remove(&g) {
                                                                        s.insert(g);
                                                                    }
                                                                });
                                                            } else {
                                                                open_detail_in_context(guid.clone(), row_ctx.clone());
                                                            }
                                                        }>
                                                            {in_select.then(|| view! {
                                                                <span class=if is_sel { "row-check on" } else { "row-check" }>
                                                                    {if is_sel { "✓" } else { "" }}
                                                                </span>
                                                            })}
                                                            <div style="min-width:0;flex:1;">
                                                                <div class="row-term" lang="ja">{c.term.clone()} <span class="muted-sm">{extra_reading(&c.term, &c.reading_kana)}</span></div>
                                                                <div class="row-meaning">{meaning}</div>
                                                            </div>
                                                            <div class="row-right">
                                                                <div class=if mastered { "stage-row row-stage mastered" } else { "stage-row row-stage" }>
                                                                    <span>{stage_lbl}</span>
                                                                    <span class="dots">
                                                                        {(0..5_u8).map(|d| view! { <span class=if d < stage { "dot on" } else { "dot" }></span> }).collect_view()}
                                                                    </span>
                                                                </div>
                                                                {(!tag.starts_with("OpenJLPT") && tag != "N5").then(|| view! { <span class="badge">{tag.clone()}</span> })}
                                                            </div>
                                                        </button>
                                                    }
                                                }).collect_view()}
                                            </div>
                                        }.into_any()
                                    }}
                                }.into_any()
                            }}

                            {if has_more {
                                view! {
                                    <button class="btn btn-secondary" on:click=move |_| set_browse_limit.update(|n| *n += 50)>
                                        {i18n::BROWSE_LOAD_MORE}
                                    </button>
                                }.into_any()
                            } else {
                                view! { <span></span> }.into_any()
                            }}
                        </main>
                        {if in_select {
                            let guids_for_mark: Vec<String> = sel_set.iter().cloned().collect();
                            let guids_for_unmark = guids_for_mark.clone();
                            view! {
                                <div class="bulk-bar">
                                    <button
                                        class="btn btn-primary btn-sm"
                                        disabled=sel_cnt == 0
                                        on:click=move |_| {
                                            platform::haptic_tap();
                                            set_known_confirm.set(Some(KnownConfirmAction::Mark(guids_for_mark.clone())));
                                        }
                                    >
                                        {i18n::mark_known_count(sel_cnt)}
                                    </button>
                                    <button
                                        class="btn btn-secondary btn-sm"
                                        disabled=sel_cnt == 0
                                        on:click=move |_| {
                                            platform::haptic_tap();
                                            set_known_confirm.set(Some(KnownConfirmAction::Unmark(guids_for_unmark.clone())));
                                        }
                                    >
                                        {i18n::unmark_known_count(sel_cnt)}
                                    </button>
                                </div>
                            }.into_any()
                        } else {
                            view! {
                                {bottom_nav(Screen::Browse, set_screen)}
                            }.into_any()
                        }}
                    }.into_any()
                }

                Screen::Detail => {
                    let Some(guid) = detail_stack.get().last().cloned() else {
                        set_screen.set(Screen::Browse);
                        return view! { <div></div> }.into_any();
                    };
                    let Some(card) = all_cards().into_iter().find(|c| c.guid == guid) else {
                        set_screen.set(Screen::Browse);
                        return view! { <div></div> }.into_any();
                    };
                    let card_evs: Vec<ReviewEvent> = reviews
                        .get()
                        .into_iter()
                        .filter(|r| r.card_guid == card.guid)
                        .collect();
                    let st = derive_state_with_mode(&card_evs, platform::now_ms(), srs_mode(), platform::tz_offset_minutes());
                    let stage_lbl = if st.stage == 0 {
                        i18n::STAGE_NEW.to_string()
                    } else if st.mastered {
                        i18n::STAGE_MASTERED.to_string()
                    } else {
                        i18n::stage_learning(st.stage)
                    };
                    let schedule_lbl = match st.due_at {
                        _ if is_known_suspended(&st) => i18n::DETAIL_NOT_SCHEDULED.to_string(),
                        Some(due) => {
                            let tz = platform::tz_offset_minutes();
                            let day = local_day_index(due, tz);
                            let (_, month, date) = civil_from_days(day);
                            i18n::next_review(
                                day - local_day_index(platform::now_ms(), tz),
                                i18n::WEEKDAYS_SHORT[weekday_mon0(day)],
                                date,
                                i18n::MONTHS_SHORT[(month as usize + 11) % 12],
                            )
                        }
                        None => i18n::DETAIL_NEVER_PRACTICED.to_string(),
                    };
                    let word_kanji: Vec<(String, String, String, &'static str)> =
                        if card.kind == Kind::Kotoba {
                            let pool = all_cards_untracked();
                            let revs = reviews.get_untracked();
                            let by_c = group_reviews_by_card(&revs);
                            kanji_in_word(&card.term, &pool)
                                .into_iter()
                                .map(|k| {
                                    let evs = by_c.get(k.guid.as_str()).map(Vec::as_slice).unwrap_or(&[]);
                                    let ks = derive_state_with_mode(evs, platform::now_ms(), srs_mode(), platform::tz_offset_minutes());
                                    let lbl = if ks.mastered {
                                        i18n::STAGE_MASTERED
                                    } else if ks.stage == 0 {
                                        i18n::STAGE_NEW
                                    } else {
                                        i18n::STAGE_LEARNING
                                    };
                                    (k.guid.clone(), k.term.clone(), k.display_meaning().to_string(), lbl)
                                })
                                .collect()
                        } else {
                            Vec::new()
                        };
                    let speak_txt = if !card.reading_kana.is_empty() {
                        card.reading_kana.clone()
                    } else {
                        card.term.clone()
                    };
                    let meaning = card.display_meaning().to_string();
                    let is_kanji_card = card.kind == Kind::Kanji;
                    let board_meaning = meaning.clone();
                    let badge_txt = if let Some(ord) = card.deck_order {
                        if is_kanji_card {
                            // Counted within the exam target, unless this kanji lies above it.
                            let target = settings.with_untracked(progress::target_level);
                            let in_target = level_in_target(&card.jlpt_display, target);
                            let total = all_cards_untracked()
                                .iter()
                                .filter(|c| c.kind == Kind::Kanji && (!in_target || level_in_target(&c.jlpt_display, target)))
                                .count();
                            i18n::kanji_number(ord, total)
                        } else {
                            format!("#{ord} · {}", card.jlpt_display)
                        }
                    } else {
                        card.source_name.clone().filter(|n| !n.starts_with("OpenJLPT")).unwrap_or_else(|| card.jlpt_display.clone())
                    };
                    let related_cards: Vec<Card> = if card.related_kotoba.is_empty() {
                        Vec::new()
                    } else {
                        let pool = all_cards_untracked();
                        card.related_kotoba
                            .iter()
                            .filter_map(|g| pool.iter().find(|c| c.guid == *g).cloned())
                            .collect()
                    };
                    let guid_for_reset = card.guid.clone();
                    let guid_for_known = card.guid.clone();
                    let guid_for_note = card.guid.clone();
                    let guid_for_ai = card.guid.clone();
                    let fmode = furigana_mode();
                    let mastered_k = mastered_kanji_set();
                    let can_tap_furi = fmode == "tap" || fmode == "smart";
                    let furi_rev = furi_revealed.get();
                    let ex_jp = card.example_jp.clone();
                    let ex_id = card.example_id.clone();
                    let builtin_mn = card.mnemonic_id.clone();
                    let note_txt = if card.kind == Kind::Kanji { None } else { card.note.clone() };
                    let stack_len = detail_stack.get().len();
                    let ctx_guids = detail_context_guids.get();
                    let ctx_pos = if stack_len == 1 {
                        ctx_guids.iter().position(|g| g == &card.guid)
                    } else {
                        None
                    };
                    let prev_guid = ctx_pos.and_then(|p| p.checked_sub(1).and_then(|i| ctx_guids.get(i).cloned()));
                    let next_guid = ctx_pos.and_then(|p| ctx_guids.get(p + 1).cloned());
                    let prev_for_swipe = prev_guid.clone();
                    let next_for_swipe = next_guid.clone();
                    let has_story = user_notes
                        .get()
                        .get(&card.guid)
                        .is_some_and(|n| !n.note.trim().is_empty());
                    let known_view = view! {
                            {if !st.mastered {
                                view! {
                                    <button class="btn btn-secondary" on:click=move |_| {
                                        platform::haptic_tap();
                                        set_known_confirm.set(Some(KnownConfirmAction::Mark(vec![guid_for_known.clone()])));
                                    }>
                                        {i18n::DETAIL_MARK_KNOWN}
                                    </button>
                                }.into_any()
                            } else {
                                let g_unm = guid_for_known.clone();
                                view! {
                                    <button class="btn btn-secondary danger-text" on:click=move |_| {
                                        platform::haptic_tap();
                                        set_known_confirm.set(Some(KnownConfirmAction::Unmark(vec![g_unm.clone()])));
                                    }>
                                        {i18n::DETAIL_UNMARK_KNOWN}
                                    </button>
                                }.into_any()
                            }}
                            {if st.stage > 0 && !st.is_due {
                                view! {
                                    <button class="btn btn-secondary" on:click=move |_| reset_card_due(guid_for_reset.clone())>
                                        {i18n::DETAIL_RESET_DUE}
                                    </button>
                                }.into_any()
                            } else {
                                view! { <span></span> }.into_any()
                            }}
                    }
                    .into_any();
                    let (footer_known, status_known) = if is_kanji_card {
                        (None, Some(known_view))
                    } else {
                        (Some(known_view), None)
                    };
                    let bar_end = match ctx_pos.filter(|_| !is_kanji_card) {
                        Some(pos) => {
                            let step = |to: Option<String>, label: &'static str, forward: bool| {
                                let gone = to.is_none();
                                view! {
                                    <button class="icon-btn bar-step" aria-label=label disabled=gone on:click=move |_| {
                                        if let Some(g) = &to {
                                            navigate_detail_to(g.clone());
                                        }
                                    }>
                                        <span class=if forward { "flip" } else { "" } inner_html=ICON_BACK></span>
                                    </button>
                                }
                            };
                            view! {
                                <nav class="bar-nav" aria-label=i18n::DETAIL_NAV_LABEL>
                                    {step(prev_guid.clone(), i18n::DETAIL_PREV, false)}
                                    <span class="muted-sm num">{i18n::position_of(pos + 1, ctx_guids.len())}</span>
                                    {step(next_guid.clone(), i18n::DETAIL_NEXT, true)}
                                </nav>
                            }
                            .into_any()
                        }
                        None => view! { <span class="badge">{badge_txt}</span> }.into_any(),
                    };

                    view! {
                        <header class="app-bar">
                            <div class="app-bar-left">
                                <button class="icon-btn" aria-label=i18n::ACTION_BACK on:click=move |_| handle_back()>
                                    <span inner_html=ICON_BACK></span>
                                </button>
                                <h1 class="app-title">{if card.kind == Kind::Kanji { i18n::DETAIL_TITLE_KANJI } else { i18n::DETAIL_TITLE }}</h1>
                            </div>
                            {bar_end}
                        </header>
                        <main
                            class="content"
                            on:touchstart=move |ev| {
                                if detail_note_open.get_untracked() {
                                    set_touch_start_xy.set(None);
                                    return;
                                }
                                let js: &wasm_bindgen::JsValue = ev.as_ref();
                                if let Ok(list) = js_sys::Reflect::get(js, &wasm_bindgen::JsValue::from_str("touches"))
                                    && let Ok(t) = js_sys::Reflect::get_u32(&list, 0)
                                    && let (Ok(cx), Ok(cy)) = (
                                        js_sys::Reflect::get(&t, &wasm_bindgen::JsValue::from_str("clientX")),
                                        js_sys::Reflect::get(&t, &wasm_bindgen::JsValue::from_str("clientY")),
                                    )
                                    && let (Some(x), Some(y)) = (cx.as_f64(), cy.as_f64())
                                {
                                    set_touch_start_xy.set(Some((x as i32, y as i32)));
                                }
                            }
                            on:touchend=move |ev| {
                                let Some((sx, sy)) = touch_start_xy.get_untracked() else {
                                    return;
                                };
                                set_touch_start_xy.set(None);
                                if detail_note_open.get_untracked() {
                                    return;
                                }
                                let js: &wasm_bindgen::JsValue = ev.as_ref();
                                if let Ok(list) = js_sys::Reflect::get(js, &wasm_bindgen::JsValue::from_str("changedTouches"))
                                    && let Ok(t) = js_sys::Reflect::get_u32(&list, 0)
                                    && let (Ok(cx), Ok(cy)) = (
                                        js_sys::Reflect::get(&t, &wasm_bindgen::JsValue::from_str("clientX")),
                                        js_sys::Reflect::get(&t, &wasm_bindgen::JsValue::from_str("clientY")),
                                    )
                                    && let (Some(x), Some(y)) = (cx.as_f64(), cy.as_f64())
                                {
                                    let dx = (x as i32) - sx;
                                    let dy = (y as i32) - sy;
                                    if dx.abs() >= 56 && dx.abs() > dy.abs() * 2 {
                                        if dx < 0 {
                                            if let Some(ref ng) = next_for_swipe {
                                                navigate_detail_to(ng.clone());
                                            }
                                        } else if let Some(ref pg) = prev_for_swipe {
                                            navigate_detail_to(pg.clone());
                                        }
                                    }
                                }
                            }
                        >
                            {{
                                let nav_cards = all_cards_untracked();
                                let term_of = |g: &String| {
                                    nav_cards.iter().find(|c| &c.guid == g).map(|c| c.term.clone()).unwrap_or_default()
                                };
                                let pg_btn = prev_guid.clone();
                                let ng_btn = next_guid.clone();
                                let prev_term = pg_btn.as_ref().map(&term_of);
                                let next_term = ng_btn.as_ref().map(&term_of);
                                let speak_kana = card.reading_kana.clone();
                                let is_kanji = card.kind == Kind::Kanji;
                                let centre = view! {
                                    {(!is_kanji).then(|| view! { <div class="intro-reading selectable">{extra_reading(&card.term, &card.reading_kana)}</div> })}
                                    <div lang="ja" class="intro-glyph jp selectable">{card.term.clone()}</div>
                                    {if is_kanji {
                                        view! { <div class="sign-meaning selectable">{board_meaning}</div> }.into_any()
                                    } else {
                                        view! { <div class="intro-reading">{card.reading_romaji.clone()}</div> }.into_any()
                                    }}
                                    <button
                                        class="speak-pill"
                                        aria-label=i18n::DRILL_SPEAK_LABEL
                                        on:click=move |_| {
                                            let t = speak_txt.clone();
                                            let r_kana = speak_kana.clone();
                                            spawn_local(async move {
                                                if is_kanji {
                                                    let seq = extract_kanji_tts_readings(&r_kana);
                                                    if !seq.is_empty() {
                                                        platform::tts_speak_sequence(&seq, 450).await;
                                                        return;
                                                    }
                                                }
                                                platform::tts_speak(&t).await;
                                            });
                                        }
                                    >
                                        <span inner_html=ICON_VOLUME></span>
                                        <span>{i18n::ACTION_LISTEN}</span>
                                    </button>
                                };
                                if !is_kanji {
                                    view! { <section class="mod hero-plain">{centre}</section> }.into_any()
                                } else {
                                    let band = ctx_pos.map(|_| {
                                    components::sign_band(
                                        i18n::DETAIL_NAV_LABEL.to_string(),
                                        view! {
                                            {match (pg_btn, prev_term) {
                                                (Some(g), Some(t)) => components::band_step(t, i18n::DETAIL_PREV.to_string(), false, move || navigate_detail_to(g.clone())).into_any(),
                                                _ => view! { <span class="band-step"></span> }.into_any(),
                                            }}
                                            {match (ng_btn, next_term) {
                                                (Some(g), Some(t)) => components::band_step(t, i18n::DETAIL_NEXT.to_string(), true, move || navigate_detail_to(g.clone())).into_any(),
                                                _ => view! { <span class="band-step fwd"></span> }.into_any(),
                                            }}
                                        },
                                    )
                                });
                                components::station_plate(
                                    card.term.clone(),
                                    card.jlpt_display.clone(),
                                    centre,
                                    band,
                                )
                                .into_any()
                                }
                            }}

                            {is_kanji_card.then(|| {
                                let comps = card.components.clone();
                                let alike = {
                                    let pool = all_cards_untracked();
                                    let confused = settings
                                        .with_untracked(|map| map.get(&progress::confused_key(&card.guid)).cloned())
                                        .and_then(|term| pool.iter().find(|c| c.kind == Kind::Kanji && c.term == term && c.guid != card.guid));
                                    confused.or_else(|| kotodama_core::kanji::look_alike(&card, &pool)).map(|other| {
                                        let sub = match kotodama_core::kanji::differing_component(&card, other) {
                                            Some(part) => i18n::kanji_alike_part(&part.glyph, &part.name_id),
                                            None => i18n::KANJI_ALIKE_CONFUSED.to_string(),
                                        };
                                        (other.guid.clone(), i18n::kanji_alike_title(&other.term, other.display_meaning()), sub)
                                    })
                                };
                                view! {
                                    <section class="mod mod-pad">
                                        <dl class="facts">
                                            {reading_rows(&card)}
                                            {kotodama_core::kanji::strokes_and_radical(&card).map(|(strokes, radical)| view! {
                                                <dt>{i18n::KANJI_STROKES}</dt><dd>{i18n::strokes_radical(strokes, radical)}</dd>
                                            })}
                                        </dl>
                                    </section>
                                    {(!comps.is_empty() || alike.is_some()).then(|| view! {
                                        <section class="mod">
                                            {(!comps.is_empty()).then(|| view! {
                                                <div class="mod-pad">
                                                    <span class="mod-tab">{i18n::DETAIL_COMPONENTS_EYEBROW}</span>
                                                    <div class="comp-row mt-10">
                                                        {comps.into_iter().map(|comp| {
                                                            let speak_r = if comp.reading_kana.is_empty() {
                                                                comp.glyph.clone()
                                                            } else {
                                                                comp.reading_kana.clone()
                                                            };
                                                            view! {
                                                                <button type="button" class="comp-chip comp-chip-btn" on:click=move |_| {
                                                                    platform::haptic_tap();
                                                                    let r = speak_r.clone();
                                                                    spawn_local(async move { platform::tts_speak(&r).await; });
                                                                }>
                                                                    <span class="comp-glyph" lang="ja">{comp.glyph}</span>
                                                                    <span class="comp-name">{comp.name_id}</span>
                                                                </button>
                                                            }
                                                        }).collect_view()}
                                                    </div>
                                                </div>
                                            })}
                                            {alike.map(|(guid, title, sub)| view! {
                                                <button class="mod-row" on:click=move |_| push_detail(guid.clone())>
                                                    <span><div class="t jp">{components::mixed_text(title)}</div><div class="s">{components::mixed_text(sub)}</div></span>
                                                    <span class="go">{i18n::KANJI_ALIKE_GO}</span>
                                                </button>
                                            })}
                                        </section>
                                    })}
                                }
                            })}

                            {(!is_kanji_card || ex_jp.is_some()).then(|| view! {
                            <div class="card">
                                {(!is_kanji_card).then(|| view! {
                                <div class="eyebrow">{i18n::DETAIL_MEANING}</div>
                                <div class="card-title mt-10">{meaning}</div>
                                {
                                    let saved_mn = user_notes
                                        .get()
                                        .get(&card.guid)
                                        .map(|n| n.note.clone())
                                        .filter(|s| !s.trim().is_empty());
                                    if let Some(smn) = saved_mn {
                                        view! {
                                            <div class="divider"></div>
                                            <div class="row-between">
                                                <div class="eyebrow accent-text">{i18n::DETAIL_USER_NOTE_EYEBROW}</div>
                                                <button class="btn-ghost-sm" on:click=move |_| set_detail_note_open.set(true)>{i18n::DETAIL_STORY_CHANGE}</button>
                                            </div>
                                            {render_mnemonic_box(&smn)}
                                        }.into_any()
                                    } else if let Some(ref bmn) = builtin_mn {
                                        let guid_open = card.guid.clone();
                                        let guid_toggle = card.guid.clone();
                                        let is_open = builtin_story_open.get().as_deref() == Some(guid_open.as_str());
                                        view! {
                                            <div class="divider"></div>
                                            <div class="row-between">
                                                <div>
                                                    <div class="eyebrow accent-text">{i18n::DETAIL_USER_NOTE_EYEBROW}</div>
                                                    <p class="intro-story">{i18n::DETAIL_USER_NOTE_EMPTY}</p>
                                                </div>
                                                <button class="btn-tap" on:click=move |_| set_detail_note_open.set(true)>{i18n::DETAIL_USER_NOTE_WRITE}</button>
                                            </div>
                                            <button class="btn btn-link" aria-expanded=if is_open { "true" } else { "false" } on:click=move |_| {
                                                set_builtin_story_open.set(if is_open { None } else { Some(guid_toggle.clone()) });
                                            }>
                                                {if is_open { i18n::DETAIL_BUILTIN_STORY_HIDE } else { i18n::DETAIL_BUILTIN_STORY_SHOW }}
                                            </button>
                                            {if is_open {
                                                view! { {render_mnemonic_box(bmn)} }.into_any()
                                            } else {
                                                view! { <span></span> }.into_any()
                                            }}
                                        }.into_any()
                                    } else {
                                        view! { <span></span> }.into_any()
                                    }
                                }
                                })}
                                {ex_jp.map(|jp| {
                                    let speak_ex = strip_furigana(&jp);
                                    let furi_hidden = parse_furigana(&jp).iter().any(|seg| {
                                        seg.reading.is_some()
                                            && (fmode == "tap"
                                                || should_hide_furigana_for_base(&seg.base, &mastered_k))
                                    });
                                    view! {
                                        {(!is_kanji_card).then(|| view! { <div class="divider"></div> })}
                                        <div class="row-between">
                                            <div class="eyebrow">{i18n::DRILL_EXAMPLE_EYEBROW}</div>
                                            <button class="icon-mini" aria-label=i18n::DRILL_SPEAK_LABEL on:click=move |_| {
                                                let t = speak_ex.clone();
                                                spawn_local(async move { platform::tts_speak(&t).await; });
                                            }>
                                                <span inner_html=ICON_VOLUME></span>
                                            </button>
                                        </div>
                                        {if can_tap_furi {
                                            view! {
                                                <button
                                                    type="button"
                                                    lang="ja"
                                                    class="fb-ex-jp furi-tap-box"
                                                    aria-pressed=if furi_rev { "true" } else { "false" }
                                                    on:click=move |_| set_furi_revealed.update(|v| *v = !*v)
                                                >
                                                    {render_ruby_segments(&jp, &fmode, furi_rev, &mastered_k)}
                                                </button>
                                            }.into_any()
                                        } else {
                                            view! {
                                                <div lang="ja" class="fb-ex-jp selectable">
                                                    {render_ruby_segments(&jp, &fmode, furi_rev, &mastered_k)}
                                                </div>
                                            }.into_any()
                                        }}
                                        {if can_tap_furi && furi_hidden {
                                            view! { <div class="muted-sm" style="font-size:11px;">{if fmode == "smart" { i18n::FURIGANA_HINT_SMART } else { i18n::FURIGANA_HINT_TAP }}</div> }.into_any()
                                        } else {
                                            view! { <span></span> }.into_any()
                                        }}
                                        {ex_id.map(|id| view! { <div class="muted-sm mt-10">{id}</div> })}
                                    }
                                })}
                                {note_txt.map(|nt| view! {
                                    <div class="divider"></div>
                                    <div class="eyebrow accent-text">{i18n::DRILL_NOTE_EYEBROW}</div>
                                    <div class="fb-note">{nt}</div>
                                })}
                            </div>
                            })}

                            {(is_kanji_card && !detail_note_open.get()).then(|| {
                                let saved = user_notes
                                    .get()
                                    .get(&card.guid)
                                    .map(|n| n.note.clone())
                                    .filter(|s| !s.trim().is_empty());
                                let guid = card.guid.clone();
                                let open = builtin_story_open.get().as_deref() == Some(guid.as_str());
                                view! {
                                    <section class="mod">
                                        <div class="mod-pad">
                                            <span class="mod-tab">{i18n::DETAIL_BUILTIN_MNEMONIC_EYEBROW}</span>
                                            {match saved {
                                                Some(text) => view! { {render_mnemonic_box(&text)} }.into_any(),
                                                None => view! { <p class="story-empty">{i18n::KANJI_STORY_EMPTY}</p> }.into_any(),
                                            }}
                                        </div>
                                        {builtin_mn.as_ref().map(|bmn| view! {
                                            <button class="mod-row" aria-expanded=open.to_string() on:click=move |_| {
                                                set_builtin_story_open.set((!open).then(|| guid.clone()));
                                            }>
                                                <span><div class="t">{i18n::DETAIL_BUILTIN_STORY_SHOW}</div><div class="s">{i18n::KANJI_BUILTIN_SUB}</div></span>
                                                <span class="go">{if open { i18n::ACTION_CLOSE } else { i18n::DETAIL_AI_ROW_GO }}</span>
                                            </button>
                                            {open.then(|| view! { <div class="mod-pad">{render_mnemonic_box(bmn)}</div> })}
                                        })}
                                    </section>
                                }
                            })}

                            {
                                let note_open = detail_note_open.get();
                                let cur_note = note_draft.get();
                                let has_saved_note = !cur_note.trim().is_empty();
                                let has_any_mn = has_saved_note || builtin_mn.is_some();
                                view! {
                                    {if note_open {
                                        // The footer button can open this below the fold.
                                        request_animation_frame(|| {
                                            if let Some(editor) = document().get_element_by_id("note-editor") {
                                                editor.scroll_into_view();
                                            }
                                        });
                                        view! {
                                            <div class="card add-form" id="note-editor">
                                                <div class="row-between">
                                                    <div class="eyebrow accent-text">{i18n::DETAIL_USER_NOTE_EYEBROW}</div>
                                                    <button class="btn-ghost-sm" on:click=move |_| set_detail_note_open.set(false)>{i18n::ACTION_CLOSE}</button>
                                                </div>
                                                <textarea
                                                    class="note-area"
                                                    maxlength=i18n::USER_NOTE_MAX.to_string()
                                                    rows="4"
                                                    aria-label=i18n::DETAIL_USER_NOTE_EYEBROW
                                                    placeholder=i18n::DETAIL_USER_NOTE_PLACEHOLDER
                                                    prop:value=move || note_draft.get()
                                                    on:input=move |ev| set_note_draft.set(event_target_value(&ev))
                                                ></textarea>
                                                <div class="muted-sm note-count">{move || i18n::note_count(note_draft.get().chars().count())}</div>
                                                <div class="lesson-actions">
                                                    <button class="btn btn-primary btn-sm" on:click=move |_| {
                                                        save_user_note(guid_for_note.clone());
                                                        set_detail_note_open.set(false);
                                                    }>
                                                        {i18n::DETAIL_USER_NOTE_SAVE}
                                                    </button>
                                                </div>
                                            </div>
                                        }.into_any()
                                    } else {
                                        let guid_ai = guid_for_ai.clone();
                                        view! {
                                            <section class="mod">
                                                {(!has_any_mn && !is_kanji_card).then(|| view! {
                                                    <button class="mod-row" on:click=move |_| {
                                                        platform::haptic_tap();
                                                        set_detail_note_open.set(true);
                                                    }>
                                                        <span><div class="t">{i18n::DETAIL_USER_NOTE_EYEBROW}</div><div class="s">{i18n::DETAIL_USER_NOTE_EMPTY}</div></span>
                                                        <span class="go">{i18n::DETAIL_USER_NOTE_WRITE}</span>
                                                    </button>
                                                })}
                                                <button class="mod-row" on:click=move |_| {
                                                    platform::haptic_tap();
                                                    set_ai_sheet.set(Some(guid_ai.clone()));
                                                }>
                                                    <span><div class="t">{i18n::DETAIL_AI_ROW}</div><div class="s">{i18n::DETAIL_AI_ROW_SUB}</div></span>
                                                    <span class="go">{i18n::DETAIL_AI_ROW_GO}</span>
                                                </button>
                                            </section>
                                        }.into_any()
                                    }}
                                }
                            }

                            <div class="card">
                                <div class="row-between">
                                    <span class="eyebrow">{i18n::DETAIL_STATUS}</span>
                                    <div class=if st.mastered { "stage-row mastered" } else { "stage-row" }>
                                        <span>{stage_lbl}</span>
                                        <span class="dots">
                                            {(0..5_u8).map(|d| view! { <span class=if d < st.stage { "dot on" } else { "dot" }></span> }).collect_view()}
                                        </span>
                                    </div>
                                </div>
                                <div class="setting-val-ink mt-10">{schedule_lbl}</div>
                                {(st.total_reviews > 0).then(|| view! {
                                    <div class="muted-sm mt-6">{i18n::review_totals(st.total_reviews, st.total_wrong)}</div>
                                })}
                                {st.stability_days.zip(st.retrievability_pct).map(|(stab, ret)| view! {
                                    <div class="fsrs-pill mt-10">
                                        {i18n::retention_line(ret, stab)}
                                    </div>
                                })}
                                {status_known.map(|known| view! { <div class="card-actions">{known}</div> })}
                            </div>

                            {(!word_kanji.is_empty()).then(|| view! {
                                <div class="card">
                                    <div class="eyebrow">{i18n::DETAIL_KANJI_IN_WORD}</div>
                                    <div class="comp-row mt-10">
                                        {word_kanji.into_iter().map(|(guid, glyph, mean, stage)| view! {
                                            <button type="button" class="comp-chip comp-chip-btn kanji-chip" on:click=move |_| push_detail(guid.clone())>
                                                <span class="comp-glyph" lang="ja">{glyph}</span>
                                                <span>{mean}</span>
                                                <span class="muted-sm">{stage}</span>
                                            </button>
                                        }).collect_view()}
                                    </div>
                                </div>
                            })}

                            {if !related_cards.is_empty() {
                                view! {
                                    <div class="card">
                                        <div class="eyebrow">{i18n::DETAIL_RELATED_KOTOBA}</div>
                                        <div class="opt-stack mt-10">
                                            {related_cards.into_iter().map(|rc| {
                                                let rguid = rc.guid.clone();
                                                let rmean = rc.display_meaning().to_string();
                                                view! {
                                                    <button class="card-row" on:click=move |_| {
                                                        push_detail(rguid.clone());
                                                    }>
                                                        <div style="min-width:0;flex:1;">
                                                            <div class="row-term" lang="ja">{rc.term.clone()} <span class="muted-sm">{extra_reading(&rc.term, &rc.reading_kana)}</span></div>
                                                            <div class="row-meaning">{rmean}</div>
                                                        </div>
                                                        <span class="muted" inner_html=ICON_CHEVRON></span>
                                                    </button>
                                                }
                                            }).collect_view()}
                                        </div>
                                    </div>
                                }.into_any()
                            } else {
                                view! { <span></span> }.into_any()
                            }}

                        </main>
                        {match footer_known {
                            Some(known) => view! { <div class="footer-cta">{known}</div> }.into_any(),
                            None => (!detail_note_open.get()).then(|| view! {
                                <div class="footer-cta">
                                    <button class="btn btn-primary" on:click=move |_| {
                                        platform::haptic_tap();
                                        set_detail_note_open.set(true);
                                    }>
                                        {if has_story { i18n::KANJI_STORY_EDIT } else { i18n::WEAK_NOTE_WRITE }}
                                    </button>
                                </div>
                            }).into_any(),
                        }}
                    }.into_any()
                }

                Screen::Drill => {
                    let Some(sess) = active_session.get() else {
                        set_screen.set(Screen::Home);
                        return view! { <div></div> }.into_any();
                    };
                    let Some(q) = sess.questions.get(sess.current_index).cloned() else {
                        set_screen.set(Screen::Home);
                        return view! { <div></div> }.into_any();
                    };
                    let pending_intro = if feedback.get().is_none() && !sess.answered {
                        let seen = intro_seen.get();
                        q.intro_before
                            .iter()
                            .find(|g| !seen.contains(&format!("{}:{g}", sess.session_id)))
                            .cloned()
                    } else {
                        None
                    };
                    if let Some(guid) = pending_intro
                        && let Some(card) = all_cards_untracked().into_iter().find(|c| c.guid == guid)
                    {
                        let all_intros: Vec<&String> =
                            sess.questions.iter().flat_map(|x| &x.intro_before).collect();
                        let ordinal = all_intros.iter().position(|g| **g == guid).map_or(1, |i| i + 1);
                        let intro_total = all_intros.len();
                        let key = format!("{}:{guid}", sess.session_id);
                        let kind_label = match card.kind {
                            Kind::Kanji => i18n::MODE_KANJI,
                            Kind::Kotoba => i18n::MODE_KOTOBA,
                            _ => i18n::MODE_KANA,
                        };
                        let speak_txt = if card.reading_kana.is_empty() {
                            card.term.clone()
                        } else {
                            card.reading_kana.clone()
                        };
                        let speak_kana = card.reading_kana.clone();
                        let is_kanji = card.kind == Kind::Kanji;
                        let story_guid = card.guid.clone();
                        let example = card.example_jp.clone().filter(|e| !e.trim().is_empty());
                        let example_id = card.example_id.clone().unwrap_or_default();
                        let ex_view = example.map(|jp| {
                            view! {
                                <section class="mod mod-pad">
                                    <span class="mod-tab">{i18n::INTRO_EXAMPLE}</span>
                                    <p lang="ja" class="intro-ex jp">{render_ruby_segments(&jp, "always", false, &HashSet::new())}</p>
                                    <p class="intro-ex-id">{example_id}</p>
                                </section>
                            }
                        });
                        let speak = move |_| {
                            let t = speak_txt.clone();
                            let r_kana = speak_kana.clone();
                            spawn_local(async move {
                                if is_kanji {
                                    let seq = extract_kanji_tts_readings(&r_kana);
                                    if !seq.is_empty() {
                                        platform::tts_speak_sequence(&seq, 450).await;
                                        return;
                                    }
                                }
                                platform::tts_speak(&t).await;
                            });
                        };
                        let plate = view! {
                            <section class="intro-card" aria-label=i18n::intro_label(&card.term)>
                                <div class="intro-top">
                                    <span class="intro-lv">{card.jlpt_display.clone()}</span>
                                    <span class="intro-kind">{kind_label}</span>
                                    <button class="speak-pill" aria-label=i18n::DRILL_SPEAK_LABEL on:click=speak>
                                        <span inner_html=ICON_VOLUME></span>
                                        <span>{i18n::ACTION_LISTEN}</span>
                                    </button>
                                </div>
                                <div lang="ja" class="intro-glyph jp">{card.term.clone()}</div>
                                {(card.kind == Kind::Kana).then(|| view! { <div class="intro-reading">{extra_reading(&card.term, &card.reading_kana)}</div> })}
                                <div class="intro-foot">
                                    <b>{i18n::INTRO_NEW_CARD}</b>
                                    <span>{i18n::intro_counter(ordinal, intro_total)}</span>
                                </div>
                            </section>
                        };
                        return view! {
                            <header class="app-bar">
                                <div class="app-bar-left">
                                    <button class="icon-btn" aria-label=i18n::DRILL_CLOSE_LABEL on:click=move |_| handle_back()>
                                        <span inner_html=ICON_X></span>
                                    </button>
                                    </div>
                                <div class="tool-prog">
                                    <div class="progress-track"><div class="progress-fill" style=format!("width:{}%;", (sess.current_index * 100) / sess.questions.len().max(1))></div></div>
                                    <span>{i18n::session_counter(sess.current_index + 1, sess.questions.len())}</span>
                                </div>
                            </header>
                            <main class="content">
                                {plate}
                                <section class="mod mod-pad">
                                    <dl class="facts">
                                        <dt>{i18n::DETAIL_MEANING}</dt><dd>{card.display_meaning().to_string()}</dd>
                                        {reading_rows(&card)}
                                    </dl>
                                </section>
                                {ex_view}
                                {move || match user_notes.get().get(&story_guid).map(|n| n.note.clone()).filter(|n| !n.trim().is_empty()) {
                                    Some(text) => view! {
                                        <section class="mod mod-pad">
                                            <span class="mod-tab">{i18n::DETAIL_USER_NOTE_EYEBROW}</span>
                                            <p class="intro-story">{text}</p>
                                        </section>
                                    }.into_any(),
                                    None => {
                                        let g_open = story_guid.clone();
                                        let g_show = story_guid.clone();
                                        let g_save = story_guid.clone();
                                        view! {
                                            <section class="mod">
                                                <button class="mod-row" on:click=move |_| {
                                                    platform::haptic_tap();
                                                    set_note_draft.set(String::new());
                                                    set_fb_note_guid.set(Some(g_open.clone()));
                                                }>
                                                    <span><div class="t">{i18n::DETAIL_USER_NOTE_EYEBROW}</div><div class="s">{i18n::INTRO_STORY_EMPTY}</div></span>
                                                    <span class="go">{i18n::DETAIL_USER_NOTE_WRITE}</span>
                                                </button>
                                                {move || (fb_note_guid.get().as_deref() == Some(g_show.as_str())).then(|| {
                                                    let g = g_save.clone();
                                                    view! {
                                                        <div class="mod-pad">
                                                            <textarea
                                                                class="note-area"
                                                                maxlength=i18n::USER_NOTE_MAX.to_string()
                                                                rows="3"
                                                                aria-label=i18n::DETAIL_USER_NOTE_EYEBROW
                                                                placeholder=i18n::DETAIL_USER_NOTE_PLACEHOLDER
                                                                prop:value=move || note_draft.get()
                                                                on:input=move |ev| set_note_draft.set(event_target_value(&ev))
                                                            ></textarea>
                                                            <button class="btn btn-primary btn-sm" on:click=move |_| {
                                                                save_user_note(g.clone());
                                                                set_fb_note_guid.set(None);
                                                            }>{i18n::DETAIL_USER_NOTE_SAVE}</button>
                                                        </div>
                                                    }
                                                })}
                                            </section>
                                        }.into_any()
                                    }
                                }}
                            </main>
                            <div class="footer-cta">
                                <button class="btn btn-primary" on:click=move |_| {
                                    set_intro_seen.update(|s| { s.insert(key.clone()); });
                                }>{i18n::INTRO_TEST}</button>
                            </div>
                        }
                        .into_any();
                    }
                    let cur_num = sess.current_index + 1;
                    let total_num = sess.questions.len();
                    let pct = (cur_num * 100) / total_num.max(1);
                    let fb = feedback.get();
                    let is_last = cur_num >= total_num;
                    let revealed = options_revealed.get() || fb.is_some();
                    let is_free_practice = sess.session_id.starts_with("fp_");
                    let is_listening = q.qtype == QType::Listening;
                    let asks_reading = matches!(
                        q.qtype,
                        QType::TermToReading | QType::KanjiInWordReading
                    );
                    let can_speak_prompt = matches!(
                        q.qtype,
                        QType::KanaToRomaji | QType::TermToMeaning | QType::Listening
                    ) || (asks_reading && fb.is_some());
                    let prompt_speak_text = if q.qtype == QType::KanjiInWordReading {
                        q.answer.clone()
                    } else if is_listening {
                        q.prompt.clone()
                    } else {
                        let cards_vec = all_cards_untracked();
                        cards_vec
                            .iter()
                            .find(|c| c.guid == q.card_guid)
                            .map(|c| {
                                if !c.reading_kana.is_empty() {
                                    c.reading_kana.clone()
                                } else {
                                    c.term.clone()
                                }
                            })
                            .unwrap_or_else(|| q.prompt.clone())
                    };
                    let q_card = all_cards_untracked()
                        .into_iter()
                        .find(|c| c.guid == q.card_guid);
                    let instruction = drill_instruction(&q, q_card.as_ref());
                    let prompt_jp = has_japanese(&q.prompt);
                    let prompt_len = q.prompt.chars().count();
                    let hero_cls = match (prompt_jp, prompt_len) {
                        (true, 0..=3) => "hero-kana",
                        (true, 4..=6) => "hero-kana hero-kana-md",
                        (true, _) => "hero-kana hero-kana-sm",
                        (false, 0..=4) => "hero-text hero-text-lg",
                        (false, 5..=14) => "hero-text",
                        (false, _) => "hero-text hero-text-sm",
                    };
                    // Kanji-in-word questions colour the kanji being tested inside the word.
                    let marked: Vec<char> = if q.qtype == QType::KanjiInWordReading {
                        q_card.as_ref().map(|c| c.term.chars().collect()).unwrap_or_default()
                    } else {
                        Vec::new()
                    };

                    view! {
                        <header class="app-bar">
                            <div class="app-bar-left">
                                <button class="icon-btn" aria-label=i18n::DRILL_CLOSE_LABEL on:click=move |_| handle_back()>
                                    <span inner_html=ICON_X></span>
                                </button>
                                </div>
                            <div class="tool-prog">
                                <div class="progress-track"><div class="progress-fill" style=format!("width:{pct}%;")></div></div>
                                <span>{i18n::session_counter(cur_num, total_num)}</span>
                            </div>
                            {(if is_listening {
                                Some(i18n::DRILL_LISTENING_BADGE)
                            } else if q.qtype == QType::ParticleCloze {
                                Some(i18n::DRILL_PARTICLE_CLOZE_BADGE)
                            } else if q.qtype == QType::Conjugation {
                                Some(i18n::DRILL_CONJ_BADGE)
                            } else if q.qtype == QType::GrammarCloze {
                                Some(i18n::pattern_badge(&q.card_guid))
                            } else if q.qtype == QType::ClozeSentence {
                                Some(i18n::DRILL_CLOZE_BADGE)
                            } else if sess.session_id.starts_with("fp_missed_") {
                                Some(i18n::DRILL_RETRY_BADGE)
                            } else if is_free_practice || q.practice {
                                Some(i18n::DRILL_FREE_BADGE)
                            } else if q.is_retry {
                                Some(i18n::DRILL_RETRY_BADGE)
                            } else {
                                None
                            })
                            .map(|b| view! { <span class="badge">{b}</span> })}
                        </header>
                        <main class="content drill-content">

                            {if let Some(ref f) = fb {
                                let speak_fb_items = f.speak_items.clone();
                                let stage = f.new_stage;
                                let stage_lbl = if stage == 0 {
                                    i18n::STAGE_NEW.to_string()
                                } else if f.mastered {
                                    i18n::STAGE_MASTERED.to_string()
                                } else {
                                    i18n::stage_learning(stage)
                                };
                                let ex_jp = f.example_jp.clone();
                                let ex_id = f.example_id.clone();
                                let note_txt = f.note.clone();
                                let my_note = user_notes
                                    .get()
                                    .get(&q.card_guid)
                                    .map(|n| n.note.clone());
                                let my_note_none = my_note.is_none();
                                let is_kanji_q = q_card.as_ref().is_some_and(|c| c.kind == Kind::Kanji);
                                // A missed kanji gets the short screen: the pair, example words and the story.
                                let compact = is_kanji_q && !f.is_correct;
                                let story_note = my_note.clone().filter(|_| compact);
                                // Kanji notes only repeat the readings and strokes shown above.
                                let note_txt = note_txt.filter(|_| !is_kanji_q);
                                let fmode = furigana_mode();
                                let mastered_k = mastered_kanji_set();
                                let furi_rev = furi_revealed.get();
                                let is_tap_furi = fmode == "tap" || fmode == "smart";
                                let word_ctx = f.word_context.clone();
                                view! {
                                    <div class=if f.is_correct { "banner banner-success" } else if f.unknown { "banner banner-unknown" } else { "banner banner-error" } role="alert">
                                        {(!f.unknown).then(|| view! { <span aria-hidden="true" inner_html=if f.is_correct { ICON_CHECK } else { ICON_XCIRCLE }></span> })}
                                        <div style="flex:1;min-width:0;">
                                            <div class="banner-title">{if f.is_correct { i18n::DRILL_CORRECT } else if f.unknown { i18n::FEEDBACK_UNKNOWN_TITLE } else { i18n::DRILL_WRONG }}</div>
                                            {(!f.is_correct && !q.is_retry).then(|| view! { <div class="banner-sub fb-requeue">{i18n::FEEDBACK_REQUEUE}</div> })}
                                        </div>
                                        <button
                                            class="speak-btn"
                                            aria-label=i18n::DRILL_SPEAK_LABEL
                                            on:click=move |_| {
                                                let items = speak_fb_items.clone();
                                                spawn_local(async move {
                                                    platform::tts_speak_sequence(&items, 450).await;
                                                });
                                            }
                                        >
                                            <span inner_html=ICON_VOLUME></span>
                                        </button>
                                    </div>

                                        {(!f.is_correct || f.typed_input.is_some()).then(|| {
                                            let mine = f
                                                .typed_input
                                                .clone()
                                                .map(|t| (i18n::FEEDBACK_TYPED_LABEL, t))
                                                .or_else(|| f.chosen_label.clone().map(|c| (i18n::FEEDBACK_CHOICE_LABEL, c)));
                                            let answer = f.answer.clone();
                                            let answer_lang = if has_japanese(&answer) { "ja" } else { "id" };
                                            // Which card the wrong choice belongs to.
                                            let other = f.chosen_label.as_deref().filter(|_| !f.is_correct).and_then(|label| {
                                                f.confuser_kanji
                                                    .clone()
                                                    .or_else(|| find_confused_card(&all_cards_untracked(), &q.card_guid, &f.answer, label).cloned())
                                                    .map(|c| (label.to_string(), c))
                                            });
                                            let word_pair = word_ctx.clone().filter(|_| compact);
                                            // Both characters in full, as there is no card below to carry them.
                                            let full = compact && word_ctx.is_none();
                                            view! {
                                                <section class="mod fb-pair">
                                                    {(!f.is_correct).then(|| if full {
                                                        kanji_side(i18n::FEEDBACK_ANSWER_LABEL, f.card_term.clone(), &f.card_reading, f.card_meaning.clone()).into_any()
                                                    } else {
                                                        view! {
                                                            <div class="fb-pair-col">
                                                                <span class="sr-only">". "</span><span class="banner-sub">{i18n::FEEDBACK_ANSWER_LABEL}<span class="sr-only">": "</span></span>
                                                                <span class="fb-val" lang=answer_lang>{okurigana(&answer)}</span>
                                                                {word_pair.map(|(term, _, meaning)| view! {
                                                                    <span class="muted-sm" lang="ja">{term}</span>
                                                                    <span class="muted-sm">{meaning}</span>
                                                                })}
                                                            </div>
                                                        }.into_any()
                                                    })}
                                                    {match other {
                                                        Some((_, c)) if full && f.typed_input.is_none() => {
                                                            kanji_side(i18n::FEEDBACK_CHOICE_LABEL, c.term.clone(), &c.reading_kana, c.display_meaning().to_string()).into_any()
                                                        }
                                                        other => mine.map(|(lbl, v)| {
                                                            let lang = if has_japanese(&v) { "ja" } else { "id" };
                                                            // Only what the choice does not already say.
                                                            let hint = other.map(|(label, c)| {
                                                                let meaning = c.display_meaning().to_string();
                                                                ((c.term != label).then(|| c.term.clone()), (meaning != label).then_some(meaning))
                                                            });
                                                            view! {
                                                                <div class="fb-pair-col">
                                                                    <span class="sr-only">". "</span><span class="banner-sub">{lbl}<span class="sr-only">": "</span></span>
                                                                    <span class="fb-val" lang=lang>{okurigana(&v)}</span>
                                                                    {hint.map(|(term, meaning)| view! {
                                                                        {term.map(|t| view! { <span class="muted-sm" lang="ja">{t}</span> })}
                                                                        {meaning.map(|m| view! { <span class="muted-sm">{m}</span> })}
                                                                    })}
                                                                </div>
                                                            }
                                                        }).into_any(),
                                                    }}
                                                </section>
                                            }
                                        })}
                                    {(!compact).then(|| view! {
                                        <div class="card">
                                            {if let Some((w_term, w_read, w_mean)) = word_ctx {
                                                let w_sub = if w_mean.is_empty() {
                                                    w_read
                                                } else {
                                                    format!("{w_read} · {w_mean}")
                                                };
                                                view! {
                                                    <div class="row-between">
                                                        <div>
                                                            <div class="fb-term" lang="ja">{w_term}</div>
                                                            <div class="muted-sm">{w_sub}</div>
                                                        </div>
                                                        <div class=if f.mastered { "stage-row mastered" } else { "stage-row" }>
                                                            <span>{stage_lbl}</span>
                                                            <span class="dots">
                                                                {(0..5_u8).map(|d| view! {
                                                                    <span class=if d < stage { "dot on" } else { "dot" }></span>
                                                                }).collect_view()}
                                                            </span>
                                                        </div>
                                                    </div>
                                                    <div class="divider"></div>
                                                    <div class="eyebrow accent-text">{i18n::DRILL_TARGET_KANJI}</div>
                                                    <div class="row-between mt-6">
                                                        <div>
                                                            <div class="card-title">{format!("{} · {}", f.card_term, f.card_meaning)}</div>
                                                            <div class="muted-sm">{format!("{} · {}", okurigana(&f.card_reading), f.card_romaji)}</div>
                                                        </div>
                                                    </div>
                                                }.into_any()
                                            } else {
                                                let is_standalone_particle = q.card_guid.starts_with("kotodama:particle:")
                                                    && q.qtype != QType::GrammarCloze;
                                                let is_sentence = is_standalone_particle
                                                    || q.qtype == QType::GrammarCloze;
                                                let sub_line = if f.card_romaji.is_empty() {
                                                    okurigana(&f.card_reading)
                                                } else if f.card_reading.is_empty() {
                                                    f.card_romaji.clone()
                                                } else {
                                                    format!("{} · {}", okurigana(&f.card_reading), f.card_romaji)
                                                };
                                                view! {
                                                    <div class="row-between fb-head">
                                                        <div class="fb-head-text">
                                                            <div class=if is_sentence { "fb-ex-jp" } else { "fb-term" }>{f.card_term.clone()}</div>
                                                            {(!sub_line.is_empty()).then(|| view! {
                                                                <div class="muted-sm">{sub_line}</div>
                                                            })}
                                                            {(!is_sentence && !f.card_meaning.is_empty() && f.card_meaning != f.card_romaji).then(|| view! {
                                                                <div class="card-title mt-6">{f.card_meaning.clone()}</div>
                                                            })}
                                                        </div>
                                                        {if is_standalone_particle {
                                                            view! { <span class="badge">{i18n::DRILL_PARTICLE_BADGE}</span> }.into_any()
                                                        } else {
                                                            view! {
                                                                <div class=if f.mastered { "stage-row mastered" } else { "stage-row" }>
                                                                    <span>{stage_lbl}</span>
                                                                    <span class="dots">
                                                                        {(0..5_u8).map(|d| view! {
                                                                            <span class=if d < stage { "dot on" } else { "dot" }></span>
                                                                        }).collect_view()}
                                                                    </span>
                                                                </div>
                                                            }.into_any()
                                                        }}
                                                    </div>
                                                }.into_any()
                                            }}
                                            {if let Some(gtip) = f.grammar_tip.clone() {
                                                view! {
                                                    <div class="divider"></div>
                                                    <div class="eyebrow accent-text">{if matches!(q.qtype, QType::Conjugation | QType::GrammarCloze) { i18n::DRILL_GRAMMAR_NOTE } else { i18n::DRILL_PARTICLE_NOTE }}</div>
                                                    <div class="fb-note">{gtip}</div>
                                                }.into_any()
                                            } else {
                                                view! { <span></span> }.into_any()
                                            }}
                                            {if !f.components.is_empty() {
                                                let comps = f.components.clone();
                                                view! {
                                                    <div class="divider"></div>
                                                    <div class="eyebrow accent-text">{i18n::DETAIL_COMPONENTS_EYEBROW}</div>
                                                    <div class="comp-row mt-10">
                                                        {comps.into_iter().map(|comp| {
                                                            let speak_r = if comp.reading_kana.is_empty() {
                                                                comp.glyph.clone()
                                                            } else {
                                                                comp.reading_kana.clone()
                                                            };
                                                            let has_rt = !comp.reading_kana.is_empty();
                                                            let rt_txt = comp.reading_kana.clone();
                                                            view! {
                                                                <button
                                                                    type="button"
                                                                    class="comp-chip comp-chip-btn"
                                                                    on:click=move |_| {
                                                                        platform::haptic_tap();
                                                                        let r = speak_r.clone();
                                                                        spawn_local(async move {
                                                                            platform::tts_speak(&r).await;
                                                                        });
                                                                    }
                                                                >
                                                                    {if has_rt {
                                                                        view! {
                                                                            <ruby class="comp-glyph" lang="ja">{comp.glyph}<rt>{rt_txt}</rt></ruby>
                                                                        }.into_any()
                                                                    } else {
                                                                        view! { <span class="comp-glyph" lang="ja">{comp.glyph}</span> }.into_any()
                                                                    }}
                                                                    <span class="comp-name">{comp.name_id}</span>
                                                                    <span class="comp-vol" inner_html=ICON_VOLUME></span>
                                                                </button>
                                                            }
                                                        }).collect_view()}
                                                    </div>
                                                }.into_any()
                                            } else {
                                                view! { <span></span> }.into_any()
                                            }}
                                            {f.stability_days.zip(f.retrievability_pct).map(|(stab, ret)| view! {
                                                <div class="fsrs-pill mt-10">
                                                    {i18n::retention_line(ret, stab)}
                                                </div>
                                            })}
                                            {if let Some(mn) = my_note {
                                                view! {
                                                    <div class="divider"></div>
                                                    <div class="eyebrow accent-text">{i18n::DETAIL_USER_NOTE_EYEBROW}</div>
                                                    {render_mnemonic_box(&mn)}
                                                }.into_any()
                                            } else if let Some(bmn) = f.mnemonic_id.clone() {
                                                view! {
                                                    <div class="divider"></div>
                                                    <div class="eyebrow accent-text">{i18n::DETAIL_BUILTIN_MNEMONIC_EYEBROW}</div>
                                                    {render_mnemonic_box(&bmn)}
                                                }.into_any()
                                            } else {
                                                view! { <span></span> }.into_any()
                                            }}
                                            {if !f.related_examples.is_empty() {
                                                let rels = f.related_examples.clone();
                                                view! {
                                                    <div class="divider"></div>
                                                    <div class="eyebrow accent-text">{i18n::DRILL_RELATED_KOTOBA_EYEBROW}</div>
                                                    {related_list(rels)}
                                                }.into_any()
                                            } else {
                                                view! { <span></span> }.into_any()
                                            }}
                                            {note_txt.map(|nt| view! {
                                                <div class="divider"></div>
                                                <div class="eyebrow accent-text">{i18n::DRILL_NOTE_EYEBROW}</div>
                                                <div class="fb-note">{nt}</div>
                                            })}
                                        </div>
                                    })}
                                    {(compact && !f.related_examples.is_empty()).then(|| view! {
                                        <section class="mod mod-pad">
                                            <span class="mod-tab">{i18n::DRILL_RELATED_KOTOBA_EYEBROW}</span>
                                            {related_list(f.related_examples.clone())}
                                        </section>
                                    })}
                        {ex_jp.map(|jp| {
                                    let speak_ex = strip_furigana(&jp);
                                    // Only a sentence with hidden readings gets the tap-to-reveal button.
                                    let furi_hidden = parse_furigana(&jp).iter().any(|seg| {
                                        seg.reading.is_some()
                                            && (fmode == "tap"
                                                || should_hide_furigana_for_base(&seg.base, &mastered_k))
                                    });
                                    view! {
                                        <section class="mod mod-pad">
                                        <div class="row-between">
                                            <div class="eyebrow">{i18n::DRILL_EXAMPLE_EYEBROW}</div>
                                            <button class="icon-mini" aria-label=i18n::DRILL_SPEAK_LABEL on:click=move |_| {
                                                let t = speak_ex.clone();
                                                spawn_local(async move { platform::tts_speak(&t).await; });
                                            }>
                                                <span inner_html=ICON_VOLUME></span>
                                            </button>
                                        </div>
                                        {if is_tap_furi && furi_hidden {
                                            view! {
                                                <button
                                                    type="button"
                                                    lang="ja"
                                                    class="fb-ex-jp furi-tap-box"
                                                    aria-pressed=if furi_rev { "true" } else { "false" }
                                                    on:click=move |_| set_furi_revealed.update(|v| *v = !*v)
                                                >
                                                    {render_ruby_segments(&jp, &fmode, furi_rev, &mastered_k)}
                                                </button>
                                            }.into_any()
                                        } else {
                                            view! {
                                                <div lang="ja" class="fb-ex-jp">
                                                    {render_ruby_segments(&jp, &fmode, furi_rev, &mastered_k)}
                                                </div>
                                            }.into_any()
                                        }}
                                        {ex_id.map(|id| view! { <div class="muted-sm">{id}</div> })}
                                        </section>
                                    }
                                })}

                                {story_note.map(|n| view! {
                                    <section class="mod mod-pad">
                                        <span class="mod-tab">{i18n::DETAIL_USER_NOTE_EYEBROW}</span>
                                        {render_mnemonic_box(&n)}
                                    </section>
                                })}
                                {(!f.is_correct && my_note_none).then(|| {
                                    let g_open = q.card_guid.clone();
                                    let g_save = q.card_guid.clone();
                                    let g_show = q.card_guid.clone();
                                    let term_lbl = f.card_term.clone();
                                    let sub = match f.confuser_kanji.as_ref() {
                                        Some(c) => i18n::fb_story_sub_vs(&c.term),
                                        None => i18n::FB_STORY_SUB.to_string(),
                                    };
                                    view! {
                                        <section class="mod">
                                            <button class="mod-row" on:click=move |_| {
                                                platform::haptic_tap();
                                                set_note_draft.set(String::new());
                                                set_fb_note_guid.set(Some(g_open.clone()));
                                            }>
                                                <span><div class="t">{i18n::fb_story_for(&term_lbl)}</div><div class="s">{sub}</div></span>
                                                <span class="go">{i18n::DETAIL_USER_NOTE_WRITE}</span>
                                            </button>
                                            {move || (fb_note_guid.get().as_deref() == Some(g_show.as_str())).then(|| {
                                                let g = g_save.clone();
                                                view! {
                                                    <div class="mod-pad">
                                                        <textarea
                                                            class="note-area"
                                                            maxlength=i18n::USER_NOTE_MAX.to_string()
                                                            rows="3"
                                                            aria-label=i18n::DETAIL_USER_NOTE_EYEBROW
                                                            placeholder=i18n::DETAIL_USER_NOTE_PLACEHOLDER
                                                            prop:value=move || note_draft.get()
                                                            on:input=move |ev| set_note_draft.set(event_target_value(&ev))
                                                        ></textarea>
                                                        <button class="btn btn-primary btn-sm" on:click=move |_| {
                                                            save_user_note(g.clone());
                                                            set_fb_note_guid.set(None);
                                                        }>{i18n::DETAIL_USER_NOTE_SAVE}</button>
                                                    </div>
                                                }
                                            })}
                                        </section>
                                    }
                                })}
                                {f.confuser_kanji.clone().zip(q_card.clone()).map(|(wrong, right)| {
                                    let ai_busy = ai_busy_confuser.get();
                                    let guid = q.card_guid.clone();
                                    match confuser_ai_tip.get() {
                                        Some(tip) => {
                                            let tip_save = tip.clone();
                                            view! {
                                                <section class="mod mod-pad">
                                                    <div class="fb-note">{tip}</div>
                                                    <button type="button" class="btn btn-secondary btn-sm mt-6" on:click=move |_| {
                                                        platform::haptic_tap();
                                                        let trimmed: String = tip_save.chars().take(i18n::USER_NOTE_MAX).collect();
                                                        let now = platform::now_ms();
                                                        let g = guid.clone();
                                                        set_user_notes.update(|map| {
                                                            map.insert(g.clone(), UserNote { card_guid: g.clone(), note: trimmed.clone(), updated_at: now });
                                                        });
                                                        set_banner_msg.set(Some(i18n::CONFUSER_SAVED.to_string()));
                                                        spawn_local(async move {
                                                            toast_save_err(platform::db_save_user_note(&g, &trimmed, now).await, set_banner_msg);
                                                        });
                                                    }>{i18n::CONFUSER_SAVE}</button>
                                                </section>
                                            }.into_any()
                                        }
                                        None => {
                                            let sub = i18n::confuser_ai_sub(&right.term, &wrong.term);
                                            view! {
                                                <section class="mod">
                                                    <button class="mod-row" disabled=ai_busy on:click=move |_| on_ai_confuser_tip(wrong.clone(), right.clone())>
                                                        <span><div class="t">{if ai_busy { i18n::CONFUSER_AI_BUSY } else { i18n::CONFUSER_AI }}</div><div class="s">{sub}</div></span>
                                                        <span class="go">{i18n::LESSON_ROW_MAKE}</span>
                                                    </button>
                                                </section>
                                            }.into_any()
                                        }
                                    }
                                })}
                                }.into_any()
                            } else if is_listening {
                                let sp = prompt_speak_text.clone();
                                view! {
                                    <div class="drill-stage">
                                        <p class="drill-ins">{instruction.clone()}</p>
                                        <button
                                            class="listen-btn"
                                            aria-label=i18n::DRILL_SPEAK_LABEL
                                            on:click=move |_| {
                                                platform::haptic_tap();
                                                let t = sp.clone();
                                                spawn_local(async move { platform::tts_speak(&t).await; });
                                            }
                                        >
                                            <span inner_html=ICON_VOLUME></span>
                                            <span>{i18n::DRILL_LISTENING_BTN}</span>
                                        </button>
                                    </div>
                                }.into_any()
                            } else if matches!(
                                q.qtype,
                                QType::ClozeSentence
                                    | QType::ParticleCloze
                                    | QType::Conjugation
                                    | QType::GrammarCloze
                            ) {
                                let trans = q.cloze_translation.clone();
                                let conj = q.qtype == QType::Conjugation;
                                let verb_group = conj
                                    .then(|| conjugation_base(&q.card_guid, &all_cards_untracked()).cloned())
                                    .flatten()
                                    .and_then(|b| match word_class(&b) {
                                        Some(WordClass::Verb(v)) => Some(i18n::verb_group(v)),
                                        _ => None,
                                    });
                                let fmode = furigana_mode();
                                let mastered_k = mastered_kanji_set();
                                let furi_rev = furi_revealed.get();
                                let furi_hidden = parse_furigana(&q.prompt).iter().any(|seg| {
                                    seg.reading.is_some()
                                        && (fmode == "tap"
                                            || (fmode == "smart"
                                                && should_hide_furigana_for_base(&seg.base, &mastered_k)))
                                });
                                view! {
                                    <div class=if conj { "drill-stage cloze-stage conj-stage" } else { "drill-stage cloze-stage" }>
                                        <p class="drill-ins">{instruction.clone()}</p>
                                        {if furi_hidden {
                                            view! {
                                                <button
                                                    type="button"
                                                    lang="ja"
                                                    class=if conj { "cloze-prompt conj-prompt furi-tap-box" } else { "cloze-prompt furi-tap-box" }
                                                    aria-pressed=if furi_rev { "true" } else { "false" }
                                                    on:click=move |_| set_furi_revealed.update(|v| *v = !*v)
                                                >
                                                    {render_ruby_segments(&q.prompt, &fmode, furi_rev, &mastered_k)}
                                                </button>
                                                <p class="drill-hint">{if fmode == "smart" { i18n::FURIGANA_HINT_SMART } else { i18n::FURIGANA_HINT_TAP }}</p>
                                            }.into_any()
                                        } else {
                                            view! {
                                                <div lang="ja" class=if conj { "cloze-prompt conj-prompt" } else { "cloze-prompt" }>
                                                    {render_ruby_segments(&q.prompt, &fmode, furi_rev, &mastered_k)}
                                                </div>
                                            }.into_any()
                                        }}
                                        {verb_group.map(|g| view! { <p class="drill-hint verb-group">{g}</p> })}
                                        {trans.map(|tr| view! {
                                            <p class="drill-trans">{tr}</p>
                                        })}
                                    </div>
                                }.into_any()
                            } else {
                                let hero_lang = if prompt_jp { "ja" } else { "id" };
                                let hero_body = if marked.is_empty() {
                                    view! { <span>{q.prompt.clone()}</span> }.into_any()
                                } else {
                                    q.prompt
                                        .chars()
                                        .map(|ch| {
                                            let cls = if marked.contains(&ch) { "accent-text" } else { "" };
                                            view! { <span class=cls>{ch.to_string()}</span> }
                                        })
                                        .collect_view()
                                        .into_any()
                                };
                                let stage_row = q_card.as_ref().map(|c| {
                                    let revs = reviews.get_untracked();
                                    let by_card = group_reviews_by_card(&revs);
                                    let evs = by_card.get(c.guid.as_str()).map(Vec::as_slice).unwrap_or(&[]);
                                    let st = derive_state_with_mode(evs, platform::now_ms(), srs_mode(), platform::tz_offset_minutes());
                                    let label = if st.stage == 0 {
                                        i18n::STAGE_NEW.to_string()
                                    } else if st.mastered {
                                        i18n::STAGE_MASTERED.to_string()
                                    } else {
                                        i18n::stage_learning(st.stage)
                                    };
                                    view! {
                                        <div class=if st.mastered { "stage-row drill-stage-row mastered" } else { "stage-row drill-stage-row" }>
                                            <span class="dots">
                                                {(0..5_u8).map(|d| view! { <span class=if d < st.stage { "dot on" } else { "dot" }></span> }).collect_view()}
                                            </span>
                                            <span>{label}</span>
                                        </div>
                                    }
                                });
                                view! {
                                    <div class="drill-stage">
                                        {stage_row}
                                        <div class=hero_cls lang=hero_lang>{hero_body}</div>
                                        <p class="drill-ins">{instruction.clone()}</p>
                                        {if can_speak_prompt {
                                            let sp = prompt_speak_text.clone();
                                            view! {
                                                <button
                                                    class="speak-pill"
                                                    aria-label=i18n::DRILL_SPEAK_LABEL
                                                    on:click=move |_| {
                                                        let t = sp.clone();
                                                        spawn_local(async move { platform::tts_speak(&t).await; });
                                                    }
                                                >
                                                    <span inner_html=ICON_VOLUME></span>
                                                    <span>{i18n::ACTION_LISTEN}</span>
                                                </button>
                                            }.into_any()
                                        } else {
                                            view! { <span></span> }.into_any()
                                        }}
                                    </div>
                                }.into_any()
                            }}

                            {if q.allow_typing && !force_mcq.get() && fb.is_none() {
                                let preview = romaji_to_hiragana_live(&typed_answer.get());
                                view! {
                                    <div class="card typing-card">
                                        <div class="typing-preview">
                                            {if preview.is_empty() { "…".to_string() } else { preview }}
                                        </div>
                                        <input
                                            class="field-input"
                                            type="text"
                                            autocomplete="off"
                                            autocapitalize="none"
                                            aria-label=i18n::DRILL_TYPING_LABEL
                                            placeholder=i18n::DRILL_TYPING_PLACEHOLDER
                                            prop:value=move || typed_answer.get()
                                            on:input=move |ev| set_typed_answer.set(event_target_value(&ev))
                                            on:keydown=move |ev| {
                                                if ev.key() == "Enter" {
                                                    on_submit_typed();
                                                }
                                            }
                                        />
                                        <div class="muted-sm" style="font-size:11px;text-align:center;">{i18n::DRILL_TYPING_HINT}</div>
                                        <button class="btn btn-primary" on:click=move |_| on_submit_typed()>
                                            {i18n::DRILL_TYPING_SUBMIT}
                                        </button>
                                        <button class="btn btn-secondary btn-sm" on:click=move |_| {
                                            platform::haptic_tap();
                                            set_force_mcq.set(true);
                                        }>
                                            {i18n::DRILL_SHOW_MCQ}
                                        </button>
                                    </div>
                                }.into_any()
                            } else if !revealed {
                                let rm = recall_mode();
                                let timer_dur = if rm == "2s" {
                                    Some("2s")
                                } else if rm == "3s" {
                                    Some("3s")
                                } else {
                                    None
                                };
                                view! {
                                    <div class="drill-bottom recall-wrap">
                                    <p class="drill-hint">{i18n::DRILL_RECALL_HINT}</p>
                                    <button class="btn btn-secondary recall-box" on:click=move |_| {
                                        platform::haptic_tap();
                                        platform::clear_timeout(recall_timer_handle.get_untracked());
                                        set_recall_timer_handle.set(0);
                                        set_options_revealed.set(true);
                                    }>
                                        <span>{i18n::DRILL_RECALL_BTN}</span>
                                        {timer_dur.map(|dur| view! {
                                            <div class="recall-track">
                                                <div class="recall-bar" style=format!("animation-duration:{dur};")></div>
                                            </div>
                                        })}
                                    </button>
                                    </div>
                                }.into_any()
                            } else if fb.is_none() {
                                let all_jp = q.options.iter().all(|o| has_japanese(&o.label));
                                let glyphs = all_jp && q.options.iter().all(|o| o.label.chars().count() <= 2);
                                let (stack_cls, label_cls) = if glyphs {
                                    ("opt-grid drill-bottom", "opt-label opt-glyph")
                                } else if all_jp {
                                    ("opt-stack drill-bottom", "opt-label opt-jp")
                                } else {
                                    ("opt-stack drill-bottom", "opt-label")
                                };
                                let lang = if all_jp { "ja" } else { "id" };
                                view! {
                                    <div class=stack_cls>
                                        {q.options.iter().enumerate().map(|(i, opt)| {
                                            let lbl = okurigana(&opt.label);
                                            view! {
                                                <button class="opt-card" on:click=move |_| on_choose_option(i)>
                                                    <span class="opt-key" aria-hidden="true">{i + 1}</span>
                                                    <span class=label_cls lang=lang>{lbl}</span>
                                                </button>
                                            }
                                        }).collect_view()}
                                        <button class="btn btn-link drill-unknown" on:click=move |_| on_unknown()>{i18n::DRILL_UNKNOWN}</button>
                                    </div>
                                }.into_any()
                            } else {
                                view! { <span></span> }.into_any()
                            }}
                        </main>
                        {if fb.is_some() {
                            // Move focus to Lanjut so keyboard and screen-reader users land on the next step.
                            let next_ref: NodeRef<leptos::html::Button> = NodeRef::new();
                            next_ref.on_load(|el| {
                                let _ = el.focus();
                            });
                            view! {
                                <div class="footer-cta">
                                    <button class="btn btn-primary" node_ref=next_ref on:click=on_next_question>
                                        {if is_last { i18n::DRILL_FINISH } else { i18n::DRILL_NEXT }}
                                    </button>
                                </div>
                            }.into_any()
                        } else {
                            view! { <div class="bottom-safe"></div> }.into_any()
                        }}
                    }.into_any()
                }

                Screen::Summary => {
                    let s = summary_session.get();
                    let sess_prefix = |p: &str| s.as_ref().is_some_and(|sess| sess.session_id.starts_with(p));
                    let is_particle_sess = sess_prefix("part_");
                    let is_conj_sess = sess_prefix("conj_");
                    let is_conj_n4 = sess_prefix("conj_n4_");
                    let is_pattern_sess = sess_prefix("gram_");
                    let sess_meta = s.as_ref().map(|x| {
                        (
                            x.session_id.clone(),
                            x.started_at,
                            x.questions.iter().map(|q| q.intro_before.len()).sum::<usize>(),
                        )
                    });
                    let (correct, total, wrong_cards, wrong_guids) = if let Some(sess) = s {
                        let first_pass_total = sess.questions.iter().filter(|q| !q.is_retry).count();
                        let cards_vec = all_cards();
                        let (real_wrong_guids, missed): (Vec<String>, Vec<(String, String, String)>) =
                            sess.wrong_guids
                                .iter()
                                .filter_map(|g| missed_summary(g, &sess.questions, &cards_vec).map(|item| (g.clone(), item)))
                                .unzip();
                        (sess.correct_count as usize, first_pass_total, missed, real_wrong_guids)
                    } else {
                        (0, 0, vec![], vec![])
                    };
                    let cfg = DrillConfig {
                        session_size: session_size(),
                        new_per_day: new_per_day(),
                        tz_offset_minutes: platform::tz_offset_minutes(),
                        extra_new_today: extra_new_today.get(),
                        srs_mode: srs_mode(),
                        typing_mode: typing_mode(),
                    };
                    let sum_now = compute_home_summary(
                        &all_cards(),
                        &reviews.get(),
                        selected_mode.get(),
                        platform::now_ms(),
                        &cfg,
                    );
                    let has_more_srs = sum_now.due_count > 0 || sum_now.new_remaining > 0;
                    let wrong_count = wrong_guids.len();
                    let is_srs_summary = total > 0
                        && drill_return.get() != Screen::Browse
                        && sess_meta.as_ref().is_some_and(|(id, _, _)| !id.starts_with("fp_"));

                    // Route progress this session moved (mastered before vs after) and tomorrow's load.
                    let now = platform::now_ms();
                    let tz = platform::tz_offset_minutes();
                    let all = all_cards();
                    let revs = reviews.get();
                    let (level, exam_day) = progress::exam_target(&settings.get());
                    // The station this session moved most, else the one it drilled most.
                    let station = match &sess_meta {
                        Some((id, _, _)) if is_srs_summary => {
                            let before_revs: Vec<ReviewEvent> =
                                revs.iter().filter(|e| &e.session_id != id).cloned().collect();
                            let asked: HashSet<&str> = revs
                                .iter()
                                .filter(|e| &e.session_id == id)
                                .map(|e| e.card_guid.as_str())
                                .collect();
                            [Kind::Kana, Kind::Kanji, Kind::Kotoba]
                                .into_iter()
                                .filter_map(|k| {
                                    let n = all
                                        .iter()
                                        .filter(|c| c.kind == k && asked.contains(c.guid.as_str()))
                                        .count();
                                    let (before, total) =
                                        kind_mastery(&all, &before_revs, k, level, now, srs_mode());
                                    let (after, _) = kind_mastery(&all, &revs, k, level, now, srs_mode());
                                    (n > 0 && total > 0).then_some((k, before, after, total, n))
                                })
                                .max_by_key(|&(_, before, after, _, n)| (after.saturating_sub(before), n))
                        }
                        _ => None,
                    };
                    let pace = exam_day.map(|day| {
                        let per_day = jlpt_plan(&all, &revs, level, now, tz, day).per_day;
                        schedule_status(&revs, now, tz, per_day.min(MAX_NEW_PER_DAY))
                    });
                    let due_tomorrow = {
                        let by_card = group_reviews_by_card(&revs);
                        let limit = study_day_index(now, tz) + 1;
                        wrong_guids
                            .iter()
                            .filter(|g| {
                                let evs = by_card.get(g.as_str()).map(Vec::as_slice).unwrap_or(&[]);
                                derive_state_with_mode(evs, now, srs_mode(), tz)
                                    .due_at
                                    .is_some_and(|d| study_day_index(d, tz) == limit)
                            })
                            .count()
                    };
                    let mistaken: Vec<Option<String>> = {
                        let map = session_confused.get_untracked();
                        let id = sess_meta.as_ref().map(|(id, _, _)| id.clone()).unwrap_or_default();
                        wrong_guids
                            .iter()
                            .map(|g| map.get(&(id.clone(), g.clone())).cloned())
                            .collect()
                    };
                    let minutes = sess_meta.as_ref().map_or(0, |(id, start, _)| {
                        let end = revs
                            .iter()
                            .filter(|e| &e.session_id == id)
                            .map(|e| e.ts)
                            .max()
                            .unwrap_or(*start);
                        u32::try_from(((end - start).max(0) / 60_000).max(1)).unwrap_or(1)
                    });
                    let intro_count = sess_meta.as_ref().map_or(0, |(_, _, n)| *n);
                    let in_target = daily_scope(all.clone(), settings.with(progress::target_level));
                    let tomorrow = compute_progress(&in_target, &revs, now, tz, srs_mode(), &rest_days())
                        .forecast
                        .get(1)
                        .copied()
                        .unwrap_or(0) as usize
                        + new_per_day();

                    view! {
                        <main class="content drill-content sum">
                            <section class="sum-board">
                                <h1 class="sum-title">{i18n::SUMMARY_TITLE}</h1>
                                <div class="sum-row">
                                    <div class="sum-score">
                                        {if total > 0 {
                                            let (figure, unit) = i18n::score_parts(correct, total);
                                            view! { <b>{figure}</b><span>{unit}</span> }.into_any()
                                        } else {
                                            view! { <b>{i18n::SUMMARY_DONE}</b> }.into_any()
                                        }}
                                    </div>
                                    <div class="sum-train" inner_html=illustrations::ILL_TRAIN_NIGHT></div>
                                </div>
                                {if total > 0 {
                                    view! { <p class="sum-note">{i18n::summary_time(minutes, intro_count)}</p> }.into_any()
                                } else {
                                    view! { <p class="sum-note">{i18n::SUMMARY_FREE_NOTE}</p> }.into_any()
                                }}
                            </section>
                            <section class="mod score-mod">
                                {station.map(|(kind, before, after, total, _)| {
                                    let name = match kind {
                                        Kind::Kanji => i18n::route_station(i18n::MODE_KANJI, progress::kanji_level(level)),
                                        Kind::Kotoba => i18n::route_station(i18n::MODE_KOTOBA, level),
                                        _ => i18n::MODE_KANA.to_string(),
                                    };
                                    let pct = |n: usize| n as f64 * 100.0 / total as f64;
                                    view! {
                                        <span class="mod-tab score-tab">{name}</span>
                                        <span class="progress-track score-bar">
                                            <span class="progress-fill-learning" style=format!("width:{:.2}%;", pct(after))></span>
                                            <span class="progress-fill" style=format!("display:block;width:{:.2}%;", pct(before.min(after)))></span>
                                        </span>
                                        <div class="score-route">
                                            <span>{i18n::route_progress(before, after, total)}</span>
                                            {pace.map(|status| match status {
                                                ScheduleStatus::OnTrack => view! { <span class="ok">{i18n::ROUTE_ON_TRACK}</span> }.into_any(),
                                                ScheduleStatus::Behind(n) => view! { <span class="late">{i18n::route_behind(n)}</span> }.into_any(),
                                            })}
                                        </div>
                                    }
                                })}
                            </section>

                            {if wrong_cards.is_empty() {
                                view! { <span></span> }.into_any()
                            } else {
                                view! {
                                    <div class="eyebrow">{format!("{} ({})", i18n::SUMMARY_MISSED_HEADER, wrong_cards.len())}</div>
                                    <div class="card missed-list">
                                        {wrong_cards.into_iter().zip(mistaken).map(|((term, reading, meaning), other)| {
                                            let sub = extra_reading(&meaning, &reading);
                                            let meaning = match other {
                                                Some(other) => i18n::missed_confused(&meaning, &other),
                                                None => meaning,
                                            };
                                            view! {
                                                <div class="missed-row">
                                                    <span class="missed-term" lang="ja">{term}</span>
                                                    <span class="muted-sm">{sub}</span>
                                                    <span class="missed-meaning">{components::mixed_text(meaning)}</span>
                                                </div>
                                            }
                                        }).collect_view()}
                                    </div>
                                }.into_any()
                            }}
                            {is_srs_summary.then(|| view! { <p class="summary-tomorrow">{i18n::summary_tomorrow(tomorrow, due_tomorrow)}</p> })}
                        </main>
                        <div class="footer-cta footer-split">
                            {if wrong_count > 0 && drill_return.get() != Screen::Browse {
                                let wg = wrong_guids.clone();
                                view! {
                                    <button class="btn btn-primary" on:click=move |_| start_missed_review(wg.clone())>
                                        {i18n::retry_wrong(wrong_count)}
                                    </button>
                                }.into_any()
                            } else if wrong_count > 0 {
                                let wg = wrong_guids.clone();
                                view! {
                                    <button class="btn btn-secondary" on:click=move |_| start_missed_review(wg.clone())>
                                        {i18n::retry_wrong(wrong_count)}
                                    </button>
                                }.into_any()
                            } else {
                                view! { <span></span> }.into_any()
                            }}
                            {if drill_return.get() == Screen::Browse {
                                let subset = last_drill_cards.get();
                                let in_lesson = browse_lesson.get().is_some();
                                let back_lbl = if in_lesson {
                                    i18n::SUMMARY_BACK_LESSON
                                } else {
                                    i18n::SUMMARY_BACK_BROWSE
                                };
                                let again_lbl = if in_lesson {
                                    i18n::SUMMARY_AGAIN_LESSON
                                } else {
                                    i18n::SUMMARY_AGAIN_GROUP
                                };
                                let subset_for_again = subset.clone();
                                view! {
                                    {if is_particle_sess {
                                        view! {
                                            <button class="btn btn-secondary" on:click=move |_| start_particle_drill()>
                                                {i18n::SUMMARY_AGAIN_PARTICLE}
                                            </button>
                                        }.into_any()
                                    } else if is_conj_sess || is_pattern_sess {
                                        view! {
                                            <button class="btn btn-secondary" on:click=move |_| start_grammar_drill(is_conj_sess.then_some(is_conj_n4))>
                                                {if is_conj_sess { i18n::SUMMARY_AGAIN_CONJ } else { i18n::SUMMARY_AGAIN_PATTERN }}
                                            </button>
                                        }.into_any()
                                    } else if !subset.is_empty() {
                                        view! {
                                            <button class="btn btn-secondary" on:click=move |_| {
                                                let cards_again = subset_for_again.clone();
                                                start_subset_srs(cards_again, last_drill_kind.get_untracked());
                                            }>
                                                {again_lbl}
                                            </button>
                                        }.into_any()
                                    } else {
                                        view! { <span></span> }.into_any()
                                    }}
                                    <button class="btn btn-primary" on:click=move |_| set_screen.set(Screen::Browse)>
                                        {back_lbl}
                                    </button>
                                    <button class="btn-ghost" on:click=move |_| set_screen.set(Screen::Home)>
                                        {i18n::SUMMARY_HOME}
                                    </button>
                                }.into_any()
                            } else {
                                let home_primary = wrong_count == 0;
                                view! {
                                    {if has_more_srs && home_primary {
                                        view! {
                                            <button class="btn btn-secondary" on:click=move |_| start_new_session()>
                                                {i18n::SUMMARY_START_AGAIN}
                                            </button>
                                        }.into_any()
                                    } else {
                                        view! { <span></span> }.into_any()
                                    }}
                                    <button
                                        class=if home_primary { "btn btn-primary" } else { "btn btn-link" }
                                        on:click=move |_| set_screen.set(Screen::Home)
                                    >
                                        {i18n::SUMMARY_TO_HOME}
                                    </button>
                                }.into_any()
                            }}
                        </div>
                    }.into_any()
                }

                Screen::Settings => {
                    let cur_new = new_per_day();
                    let exam_label = {
                        let (level, exam_day) = progress::exam_target(&settings.get());
                        match exam_day {
                            Some(d) => {
                                let (y, m, dd) = civil_from_days(d);
                                format!("{} · {}", i18n::route_title(level), i18n::route_date(dd, m, y))
                            }
                            None => i18n::ROUTE_NO_DATE.to_string(),
                        }
                    };
                    let cur_size = session_size();
                    let cur_recall = recall_mode();
                    let cur_tts = auto_tts();
                    let cur_theme = theme_pref();
                    let custom_len = custom_cards.get().len();

                    view! {
                        <header class="app-bar">
                            <div class="title-block">
                                <h1 class="app-title">{i18n::SETTINGS_TITLE}</h1>
                            </div>
                            <span class="badge">{format!("v{}", i18n::APP_VERSION)}</span>
                        </header>
                        <main class="content">
                            <div class="eyebrow">{i18n::SETTINGS_SECTION_TARGET}</div>
                            <div class="setting-group">
                                <button class="mod-row" on:click=move |_| set_exam_sheet.set(true)>
                                    <span><div class="t">{i18n::SETTINGS_EXAM_TARGET}</div><div class="s">{exam_label.clone()}</div></span>
                                    <span class="go">{i18n::SETTINGS_EXAM_CHANGE}</span>
                                </button>
                                <div class="setting-block">
                                    <div class="setting-lbl">{i18n::SETTINGS_NEW_PER_DAY}</div>
                                    <div class="seg-group">
                                        {[5_usize, 10, 15, 20].into_iter().map(|n| view! {
                                            <button
                                                aria-pressed=if cur_new == n { "true" } else { "false" } class=if cur_new == n { "seg-btn active" } else { "seg-btn" }
                                                on:click=move |_| update_setting("new_per_day", n.to_string())
                                            >{n}</button>
                                        }).collect_view()}
                                    </div>
                                </div>

                            </div>

                            <div class="eyebrow">{i18n::SETTINGS_SECTION_DAILY}</div>
                            <div class="setting-group">
                                <div class="setting-block">
                                    <div class="setting-lbl">{i18n::SETTINGS_SESSION_SIZE}</div>
                                    <div class="seg-group">
                                        {[10_usize, 15, 20, 30].into_iter().map(|n| view! {
                                            <button
                                                aria-pressed=if cur_size == n { "true" } else { "false" } class=if cur_size == n { "seg-btn active" } else { "seg-btn" }
                                                on:click=move |_| update_setting("session_size", n.to_string())
                                            >{n}</button>
                                        }).collect_view()}
                                    </div>
                                </div>
                                <button class="setting-row" role="switch" aria-checked=if cur_tts { "true" } else { "false" } on:click=move |_| update_setting("auto_tts", if cur_tts { "0".into() } else { "1".into() })>
                                    <span>{i18n::SETTINGS_AUTO_TTS}</span>
                                    <span class=if cur_tts { "switch on" } else { "switch" }><span class="switch-knob"></span></span>
                                </button>
                            {
                                let n_on = notif_enabled();
                                let n_time = notif_time();
                                let n_days_raw = notif_days_csv();
                                let n_days_set: HashSet<u8> = n_days_raw
                                    .split(',')
                                    .filter_map(|s| s.trim().parse::<u8>().ok())
                                    .collect();
                                let n_body = notif_body();
                                let n_time_toggle = n_time.clone();
                                let n_days_toggle = n_days_raw.clone();
                                let n_body_toggle = n_body.clone();
                                let n_days_time = n_days_raw.clone();
                                let n_body_time = n_body.clone();
                                let n_time_save = n_time.clone();
                                let n_days_save = n_days_raw.clone();
                                let n_body_save = n_body.clone();
                                let n_body_test = n_body.clone();
                                // Capacitor weekday: 1=Sun, 2=Mon .. 7=Sat; display Mon..Sun
                                let day_defs: [(u8, &str); 7] = [
                                    (2, i18n::WEEKDAYS_SHORT[0]),
                                    (3, i18n::WEEKDAYS_SHORT[1]),
                                    (4, i18n::WEEKDAYS_SHORT[2]),
                                    (5, i18n::WEEKDAYS_SHORT[3]),
                                    (6, i18n::WEEKDAYS_SHORT[4]),
                                    (7, i18n::WEEKDAYS_SHORT[5]),
                                    (1, i18n::WEEKDAYS_SHORT[6]),
                                ];
                                let fold = settings_fold.get();
                                let n_summary = n_time.clone();
                                view! {
                                        <button class="setting-row" role="switch" aria-checked=if n_on { "true" } else { "false" } on:click=move |_| {
                                            platform::haptic_tap();
                                            sync_notif_now(
                                                !n_on,
                                                n_time_toggle.clone(),
                                                n_days_toggle.clone(),
                                                n_body_toggle.clone(),
                                            );
                                        }>
                                            <span>{i18n::SETTINGS_NOTIF_ENABLE}</span>
                                            <span class=if n_on { "switch on" } else { "switch" }><span class="switch-knob"></span></span>
                                        </button>
                                        {n_on.then(|| fold_row(i18n::SETTINGS_NOTIF_SCHEDULE, n_summary, "notif", fold, set_settings_fold))}
                                        {(n_on && fold == "notif").then(|| {
                                            let studied = has_studied_today(
                                                &reviews.get(),
                                                platform::now_ms(),
                                                platform::tz_offset_minutes(),
                                            );
                                            let resting = rest_days().contains(&local_day_index(
                                                platform::now_ms(),
                                                platform::tz_offset_minutes(),
                                            ));
                                            let pill_cls = if studied || resting {
                                                "notif-status-pill skipped"
                                            } else {
                                                "notif-status-pill active"
                                            };
                                            let pill_txt = if studied {
                                                i18n::SETTINGS_NOTIF_STATUS_SKIPPED
                                            } else if resting {
                                                i18n::SETTINGS_NOTIF_STATUS_REST
                                            } else {
                                                i18n::SETTINGS_NOTIF_STATUS_ACTIVE
                                            };
                                            view! {
                                                <div class="setting-block">
                                                    <div class="row-between">
                                                        <div class="setting-lbl">{i18n::SETTINGS_NOTIF_TIME}</div>
                                                        <input
                                                            class="time-input"
                                                            aria-label=i18n::SETTINGS_NOTIF_TIME
                                                            type="time"
                                                            prop:value=n_time.clone()
                                                            on:change=move |ev| {
                                                                let val = event_target_value(&ev);
                                                                sync_notif_now(true, val, n_days_time.clone(), n_body_time.clone());
                                                            }
                                                        />
                                                    </div>
                                                    <div class="setting-lbl">{i18n::SETTINGS_NOTIF_DAYS}</div>
                                                    <div class="day-row">
                                                        {day_defs.into_iter().map(|(wd, lbl)| {
                                                            let active = n_days_set.contains(&wd);
                                                            let cur_set = n_days_set.clone();
                                                            let t_cl = n_time.clone();
                                                            let b_cl = n_body.clone();
                                                            view! {
                                                                <button
                                                                    class=if active { "day-chip active" } else { "day-chip" }
                                                                    on:click=move |_| {
                                                                        platform::haptic_tap();
                                                                        let mut next = cur_set.clone();
                                                                        if !next.remove(&wd) {
                                                                            next.insert(wd);
                                                                        }
                                                                        let mut v: Vec<u8> = next.into_iter().collect();
                                                                        v.sort();
                                                                        let csv = v.into_iter().map(|d| d.to_string()).collect::<Vec<_>>().join(",");
                                                                        sync_notif_now(true, t_cl.clone(), csv, b_cl.clone());
                                                                    }
                                                                >{lbl}</button>
                                                            }
                                                        }).collect_view()}
                                                    </div>
                                                    <div class="setting-lbl">{i18n::SETTINGS_NOTIF_MSG}</div>
                                                    <input
                                                        class="field-input"
                                                        type="text"
                                                        maxlength="120"
                                                        aria-label=i18n::SETTINGS_NOTIF_MSG
                                                        placeholder=i18n::SETTINGS_NOTIF_DEFAULT_MSG
                                                        prop:value=n_body
                                                        on:input=move |ev| set_notif_msg_input.set(event_target_value(&ev))
                                                    />
                                                    <div class="ai-btn-row">
                                                        <button class="btn btn-primary btn-sm" on:click=move |_| {
                                                            platform::haptic_tap();
                                                            sync_notif_now(true, n_time_save.clone(), n_days_save.clone(), n_body_save.clone());
                                                        }>{i18n::SETTINGS_NOTIF_SAVE}</button>
                                                        <button class="btn btn-secondary btn-sm" on:click=move |_| {
                                                            platform::haptic_tap();
                                                            let msg_txt = n_body_test.clone();
                                                            spawn_local(async move {
                                                                match platform::notif_send_test(&msg_txt).await {
                                                                    Ok(m) => set_banner_msg.set(Some(m)),
                                                                    Err(e) => set_banner_msg.set(Some(e)),
                                                                }
                                                            });
                                                        }>{i18n::SETTINGS_NOTIF_TEST}</button>
                                                    </div>
                                                    <div class="muted-sm">{i18n::SETTINGS_NOTIF_SMART_HINT}</div>
                                                    <div class=pill_cls>{pill_txt}</div>
                                                </div>
                                            }
                                        })}
                                        {
                                            let today = local_day_index(platform::now_ms(), platform::tz_offset_minutes());
                                            let rest = rest_days();
                                            let day_name = |d: i64| i18n::WEEKDAYS_SHORT[weekday_mon0(d)];
                                            let picked: Vec<&str> = (today..today + 7).filter(|d| rest.contains(d)).map(day_name).collect();
                                            let summary = if picked.is_empty() { i18n::SETTINGS_REST_NONE.to_string() } else { picked.join(", ") };
                                            view! {
                                                {fold_row(i18n::SETTINGS_REST, summary, "rest", fold, set_settings_fold)}
                                                {(fold == "rest").then(|| view! {
                                                    <div class="setting-block">
                                                        <div class="day-row">
                                                            {(today..today + 7).map(|d| {
                                                                let active = rest.contains(&d);
                                                                let current = rest.clone();
                                                                view! {
                                                                    <button
                                                                        class=if active { "day-chip active" } else { "day-chip" }
                                                                        aria-pressed=active.to_string()
                                                                        on:click=move |_| {
                                                                            platform::haptic_tap();
                                                                            let mut next = current.clone();
                                                                            if active { next.retain(|&x| x != d) } else { next.push(d) }
                                                                            let csv = next.iter().map(i64::to_string).collect::<Vec<_>>().join(",");
                                                                            update_setting(KEY_REST_DAYS, csv);
                                                                            if notif_enabled() {
                                                                                sync_notif_now(true, notif_time(), notif_days_csv(), notif_body());
                                                                            }
                                                                        }
                                                                    >{day_name(d)}</button>
                                                                }
                                                            }).collect_view()}
                                                        </div>
                                                        <div class="muted-sm">{i18n::rest_hint(day_name(today))}</div>
                                                    </div>
                                                })}
                                            }
                                        }
                                }
                            }
                            </div>

                            <div class="eyebrow">{i18n::SETTINGS_SECTION_OTHER}</div>
                            <div class="setting-group">
                                {
                                    let fold = settings_fold.get();
                                    let theme_summary = match cur_theme.as_str() {
                                        "auto" => i18n::SETTINGS_THEME_AUTO,
                                        "dusk" => i18n::SETTINGS_THEME_DUSK,
                                        _ => i18n::SETTINGS_THEME_WASHI,
                                    };
                                    let theme_btn = |value: &'static str, label: &'static str| {
                                        let on = theme_summary == label;
                                        view! {
                                            <button
                                                aria-pressed=if on { "true" } else { "false" }
                                                class=if on { "seg-btn active" } else { "seg-btn" }
                                                on:click=move |_| update_setting("theme", value.into())
                                            >{label}</button>
                                        }
                                    };
                                    view! {
                                        {fold_row(i18n::SETTINGS_SECTION_LOOK, theme_summary.to_string(), "look", fold, set_settings_fold)}
                                        {(fold == "look").then(|| view! {
                                            <div class="setting-block">
                                                <div class="seg-group">
                                                    {theme_btn("auto", i18n::SETTINGS_THEME_AUTO)}
                                                    {theme_btn("washi", i18n::SETTINGS_THEME_WASHI)}
                                                    {theme_btn("dusk", i18n::SETTINGS_THEME_DUSK)}
                                                </div>
                                            </div>
                                        })}
                                    }
                                }
                                {
                                    let cat = voice_catalog.get();
                                    let cur_vjp = tts_voice_jp();
                                    let cur_vid = tts_voice_id();
                                    let fold = settings_fold.get();
                                    let voice_summary = if cur_vjp.is_empty() && cur_vid.is_empty() {
                                        i18n::SETTINGS_VOICE_DEFAULT
                                    } else {
                                        i18n::SETTINGS_VOICE_CUSTOM
                                    };
                                    let voice_options = |voices: Vec<platform::VoiceOption>, current: &str| {
                                        let mut options = vec![(String::new(), i18n::SETTINGS_VOICE_DEFAULT.to_string())];
                                        options.extend(platform::tidy_voices(&voices, current).into_iter().map(|vo| (vo.name, vo.label)));
                                        let label = options
                                            .iter()
                                            .find(|(value, _)| value == current)
                                            .map_or_else(|| i18n::SETTINGS_VOICE_DEFAULT.to_string(), |(_, label)| label.clone());
                                        (options, label)
                                    };
                                    let (jp_options, jp_label) = voice_options(cat.jp.clone(), &cur_vjp);
                                    let (id_options, id_label) = voice_options(cat.id.clone(), &cur_vid);
                                    let vjp_cur = cur_vjp.clone();
                                    let vid_cur = cur_vid.clone();
                                    let vjp_test = cur_vjp.clone();
                                    let vid_test = cur_vid.clone();
                                    view! {
                                        {fold_row(i18n::SETTINGS_PICK_VOICE, voice_summary.to_string(), "voice", fold, set_settings_fold)}
                                        {(fold == "voice").then(|| view! {
                                        <div class="setting-block">
                                            <div class="setting-lbl">{i18n::SETTINGS_VOICE_JP}</div>
                                            <div class="ai-btn-row">
                                                {pick_field(i18n::SETTINGS_VOICE_JP, jp_label.clone(), move || {
                                                    set_picker.set(Some(Picker {
                                                        title: i18n::SETTINGS_VOICE_JP,
                                                        current: vjp_cur.clone(),
                                                        options: jp_options.clone(),
                                                        on_pick: std::sync::Arc::new(move |val: String| {
                                                            update_setting("tts_voice_jp", val.clone());
                                                            platform::tts_set_preferred_voice_jp(&val);
                                                            if commute_state.get_untracked().active {
                                                                let r = commute_rate.get_untracked();
                                                                let id_r = commute_id_rate_untracked();
                                                                let p = commute_pause_ms.get_untracked();
                                                                let rep = commute_repeat_jp.get_untracked();
                                                                let ex = commute_include_ex.get_untracked();
                                                                let tm = commute_timer_min.get_untracked();
                                                                let vid_now = tts_voice_id_untracked();
                                                                spawn_local(async move {
                                                                    platform::commute_update_config(r, id_r, p, rep, ex, tm, &val, &vid_now).await;
                                                                });
                                                            }
                                                        }),
                                                    }));
                                                })}
                                                <button
                                                    type="button"
                                                    class="btn btn-secondary btn-sm"
                                                    style="flex:0 0 auto;width:auto;padding:0 14px;"
                                                    on:click=move |_| {
                                                        platform::haptic_tap();
                                                        let v = vjp_test.clone();
                                                        spawn_local(async move {
                                                            platform::commute_test_voice("ja-JP", &v, i18n::VOICE_SAMPLE_JA, 1.0).await;
                                                        });
                                                    }
                                                >{i18n::SETTINGS_VOICE_TEST}</button>
                                            </div>
                                        </div>
                                        <div class="setting-block">
                                            <div class="setting-lbl">{i18n::SETTINGS_VOICE_ID}</div>
                                            <div class="ai-btn-row">
                                                {pick_field(i18n::SETTINGS_VOICE_ID, id_label.clone(), move || {
                                                    set_picker.set(Some(Picker {
                                                        title: i18n::SETTINGS_VOICE_ID,
                                                        current: vid_cur.clone(),
                                                        options: id_options.clone(),
                                                        on_pick: std::sync::Arc::new(move |val: String| {
                                                            update_setting("tts_voice_id", val.clone());
                                                            if commute_state.get_untracked().active {
                                                                let r = commute_rate.get_untracked();
                                                                let id_r = commute_id_rate_untracked();
                                                                let p = commute_pause_ms.get_untracked();
                                                                let rep = commute_repeat_jp.get_untracked();
                                                                let ex = commute_include_ex.get_untracked();
                                                                let tm = commute_timer_min.get_untracked();
                                                                let vjp_now = tts_voice_jp_untracked();
                                                                spawn_local(async move {
                                                                    platform::commute_update_config(r, id_r, p, rep, ex, tm, &vjp_now, &val).await;
                                                                });
                                                            }
                                                        }),
                                                    }));
                                                })}
                                                <button
                                                    type="button"
                                                    class="btn btn-secondary btn-sm"
                                                    style="flex:0 0 auto;width:auto;padding:0 14px;"
                                                    on:click=move |_| {
                                                        platform::haptic_tap();
                                                        let v = vid_test.clone();
                                                        let id_r = commute_id_rate_untracked();
                                                        spawn_local(async move {
                                                            platform::commute_test_voice("id-ID", &v, i18n::VOICE_SAMPLE_ID, id_r).await;
                                                        });
                                                    }
                                                >{i18n::SETTINGS_VOICE_TEST}</button>
                                            </div>
                                        </div>
                                        })}
                                    }
                                }
                            </div>

                            {
                                let cur_furi = furigana_mode();
                                let cur_srs = srs_mode();
                                let cur_typing = typing_mode();
                                let adv_open = settings_adv_open.get();
                                let adv_summary = format!(
                                    "{} · {}",
                                    if cur_srs == SrsMode::Fsrs { i18n::SRS_FSRS } else { i18n::SRS_CLASSIC },
                                    if cur_typing { i18n::ANSWER_TYPING } else { i18n::ANSWER_CHOICE }
                                );
                                let has_key = !deepseek_key().is_empty();
                                view! {
                                    <div class="setting-group">
                                        <button class="setting-row" aria-expanded=if adv_open { "true" } else { "false" } on:click=move |_| {
                                            platform::haptic_tap();
                                            set_settings_adv_open.update(|v| *v = !*v);
                                        }>
                                            <span>{i18n::SETTINGS_SECTION_ADVANCED}</span>
                                            <span class="setting-val">{if adv_open { i18n::FOLD_CLOSE.to_string() } else { adv_summary.clone() }}</span>
                                        </button>
                                        {adv_open.then(|| view! {
                                            <div class="setting-block">
                                                <div class="setting-lbl">{i18n::SETTINGS_SRS_MODE}</div>
                                                <div class="seg-group">
                                                    <button aria-pressed=if cur_srs == SrsMode::Classic { "true" } else { "false" } class=if cur_srs == SrsMode::Classic { "seg-btn active" } else { "seg-btn" } on:click=move |_| update_setting("srs_mode", "classic".into())>{i18n::SETTINGS_SRS_CLASSIC}</button>
                                                    <button aria-pressed=if cur_srs == SrsMode::Fsrs { "true" } else { "false" } class=if cur_srs == SrsMode::Fsrs { "seg-btn active" } else { "seg-btn" } on:click=move |_| update_setting("srs_mode", "fsrs".into())>{i18n::SETTINGS_SRS_FSRS}</button>
                                                </div>
                                            </div>
                                            <button class="setting-row" role="switch" aria-checked=if cur_typing { "true" } else { "false" } on:click=move |_| update_setting("typing_mode", if cur_typing { "0".into() } else { "1".into() })>
                                                <span>{i18n::SETTINGS_TYPING_MODE}</span>
                                                <span class=if cur_typing { "switch on" } else { "switch" }><span class="switch-knob"></span></span>
                                            </button>
                                            <div class="setting-block">
                                                <div class="setting-lbl">{i18n::SETTINGS_FURIGANA}</div>
                                                <div class="seg-group">
                                                    <button aria-pressed=if cur_furi == "smart" { "true" } else { "false" } class=if cur_furi == "smart" { "seg-btn active" } else { "seg-btn" } on:click=move |_| update_setting("furigana_mode", "smart".into())>{i18n::SETTINGS_FURI_SMART}</button>
                                                    <button aria-pressed=if cur_furi == "always" { "true" } else { "false" } class=if cur_furi == "always" { "seg-btn active" } else { "seg-btn" } on:click=move |_| update_setting("furigana_mode", "always".into())>{i18n::SETTINGS_FURI_ALWAYS}</button>
                                                    <button aria-pressed=if cur_furi == "tap" { "true" } else { "false" } class=if cur_furi == "tap" { "seg-btn active" } else { "seg-btn" } on:click=move |_| update_setting("furigana_mode", "tap".into())>{i18n::SETTINGS_FURI_TAP}</button>
                                                    <button aria-pressed=if cur_furi == "off" { "true" } else { "false" } class=if cur_furi == "off" { "seg-btn active" } else { "seg-btn" } on:click=move |_| update_setting("furigana_mode", "off".into())>{i18n::SETTINGS_FURI_OFF}</button>
                                                </div>
                                            </div>
                                            <div class="setting-block">
                                                <div class="setting-lbl">{i18n::SETTINGS_RECALL_FIRST}</div>
                                                <div class="seg-group">
                                                    <button aria-pressed=if cur_recall == "off" { "true" } else { "false" } class=if cur_recall == "off" { "seg-btn active" } else { "seg-btn" } on:click=move |_| update_setting("recall_mode", "off".into())>{i18n::SETTINGS_RECALL_OFF}</button>
                                                    <button aria-pressed=if cur_recall == "tap" { "true" } else { "false" } class=if cur_recall == "tap" { "seg-btn active" } else { "seg-btn" } on:click=move |_| update_setting("recall_mode", "tap".into())>{i18n::SETTINGS_RECALL_TAP}</button>
                                                    <button aria-pressed=if cur_recall == "2s" { "true" } else { "false" } class=if cur_recall == "2s" { "seg-btn active" } else { "seg-btn" } on:click=move |_| update_setting("recall_mode", "2s".into())>{i18n::SETTINGS_RECALL_2S}</button>
                                                    <button aria-pressed=if cur_recall == "3s" { "true" } else { "false" } class=if cur_recall == "3s" { "seg-btn active" } else { "seg-btn" } on:click=move |_| update_setting("recall_mode", "3s".into())>{i18n::SETTINGS_RECALL_3S}</button>
                                                </div>
                                            </div>
                                        })}
                                        <button class="setting-row" on:click=move |_| {
                                            platform::haptic_tap();
                                            set_ai_settings_return.set(Screen::Settings);
                                            set_screen.set(Screen::AiSettings);
                                            platform::scroll_content_to_top();
                                        }>
                                            <span>{i18n::SETTINGS_AI}</span>
                                            <span class="setting-val nav">{if has_key { i18n::FOLD_ACTIVE } else { i18n::FOLD_OPTIONAL }}</span>
                                        </button>
                                        {
                                            let fold = settings_fold.get();
                                            let summary = if custom_len > 0 {
                                                i18n::csv_card_summary(custom_len)
                                            } else {
                                                i18n::SETTINGS_FOLD_OPEN.to_string()
                                            };
                                            view! {
                                                {fold_row(i18n::SETTINGS_DATA, summary, "data", fold, set_settings_fold)}
                                                {(fold == "data").then(|| view! {
                                <button class="setting-row" on:click=move |_| open_pack_screen()>
                                    <span>{i18n::PACK_INSTALL}</span>
                                    <span class="setting-val">{i18n::PACK_PICK}</span>
                                </button>
                                <div class="setting-block">
                                    <div class="muted-sm">{move || private_pack.with(|pack| {
                                        let levels: BTreeSet<&str> = pack.iter().map(|e| e.level.as_str()).collect();
                                        if levels.is_empty() {
                                            i18n::PACK_NONE.to_string()
                                        } else {
                                            let (matched, added) = pack_counts.get();
                                            i18n::pack_status(&levels.into_iter().rev().collect::<Vec<_>>().join(" dan "), matched, added)
                                        }
                                    })}</div>
                                    <div class="muted-sm mt-6">{i18n::PACK_NOTE}</div>
                                </div>
                                {move || private_pack.with(|p| !p.is_empty()).then(|| {
                                    let on = deck_only.get();
                                    let stale = private_pack.with(|p| p.iter().any(|e| e.card.is_none()));
                                    view! {
                                        {stale.then(|| view! {
                                            <div class="setting-block"><div class="muted-sm">{i18n::PACK_REPICK}</div></div>
                                        })}
                                        <button class="setting-row" role="switch" aria-checked=if on { "true" } else { "false" } on:click=move |_| update_setting(KEY_DECK_ONLY, if on { "0".into() } else { "1".into() })>
                                            <span>{i18n::PACK_DECK_ONLY}</span>
                                            <span class=if on { "switch on" } else { "switch" }><span class="switch-knob"></span></span>
                                        </button>
                                        <div class="setting-block"><div class="muted-sm">{i18n::PACK_DECK_ONLY_NOTE}</div></div>
                                    }
                                })}
                                {move || private_pack.with(|p| !p.is_empty()).then(|| view! {
                                    <button class="setting-row danger-text" on:click=on_remove_pack>
                                        <span>{i18n::PACK_REMOVE}</span>
                                        <span inner_html=ICON_CHEVRON></span>
                                    </button>
                                })}
                                <button class="setting-row" on:click=on_pick_csv>
                                    <span>{i18n::SETTINGS_IMPORT_CSV}</span>
                                    <span class="setting-val">{if custom_len > 0 { i18n::card_count_plain(custom_len) } else { i18n::CSV_PICK.to_string() }}</span>
                                </button>
                                <button class="setting-row" on:click=on_export_csv>
                                    <span>{i18n::SETTINGS_EXPORT_CSV}</span>
                                    <span class="accent-text" inner_html=ICON_CHEVRON></span>
                                </button>
                                {if custom_len > 0 {
                                    if confirm_del_csv.get() {
                                        view! {
                                            <div class="setting-block">
                                                <div class="muted-sm">{i18n::csv_delete_confirm(custom_len)}</div>
                                                <div class="ai-btn-row">
                                                    <button class="btn btn-secondary btn-sm" on:click=move |_| set_confirm_del_csv.set(false)>{i18n::CSV_CANCEL}</button>
                                                    <button class="btn danger-btn btn-sm" on:click=on_clear_custom_csv>{i18n::SETTINGS_DELETE_CSV_CONFIRM}</button>
                                                </div>
                                            </div>
                                        }.into_any()
                                    } else {
                                        view! {
                                            <button class="setting-row danger-text" on:click=move |_| set_confirm_del_csv.set(true)>
                                                <span>{i18n::SETTINGS_DELETE_CSV}</span>
                                                <span inner_html=ICON_CHEVRON></span>
                                            </button>
                                        }.into_any()
                                    }
                                } else {
                                    view! { <span></span> }.into_any()
                                }}
                                {move || {
                                    let (on, last) = settings.with(|map| {
                                        (
                                            map.get(KEY_AUTO_BACKUP).is_none_or(|v| v != "0"),
                                            map.get(KEY_AUTO_BACKUP_LAST).and_then(|v| v.parse::<i64>().ok()),
                                        )
                                    });
                                    let last_lbl = match last {
                                        Some(ms) => {
                                            let (y, m, d) = civil_from_days(local_day_index(ms, platform::tz_offset_minutes()));
                                            i18n::auto_backup_last(d, i18n::MONTHS_SHORT[(m as usize - 1).min(11)], y)
                                        }
                                        None => i18n::AUTO_BACKUP_NEVER.to_string(),
                                    };
                                    view! {
                                        <button class="setting-row" role="switch" aria-checked=if on { "true" } else { "false" } on:click=move |_| update_setting(KEY_AUTO_BACKUP, if on { "0".into() } else { "1".into() })>
                                            <span>{i18n::AUTO_BACKUP_TOGGLE}</span>
                                            <span class=if on { "switch on" } else { "switch" }><span class="switch-knob"></span></span>
                                        </button>
                                        <div class="setting-block">
                                            <div class="muted-sm">{last_lbl}</div>
                                            <div class="muted-sm mt-6">{i18n::AUTO_BACKUP_NOTE}</div>
                                        </div>
                                        <button class="setting-row" on:click=move |_| run_auto_backup(true)>
                                            <span>{i18n::AUTO_BACKUP_NOW}</span>
                                            <span class="accent-text" inner_html=ICON_CHEVRON></span>
                                        </button>
                                    }
                                }}
                                <button class="setting-row" on:click=on_export_backup>
                                    <span>{i18n::SETTINGS_EXPORT_JSON}</span>
                                    <span class="accent-text" inner_html=ICON_CHEVRON></span>
                                </button>
                                <button class="setting-row" on:click=on_import_backup>
                                    <span>{i18n::SETTINGS_IMPORT_JSON}</span>
                                    <span class="accent-text" inner_html=ICON_CHEVRON></span>
                                </button>
                                                })}
                                            }
                                        }
                                        {
                                            let fold = settings_fold.get();
                                            view! {
                                                {fold_row(i18n::SETTINGS_ABOUT, i18n::SETTINGS_FOLD_OPEN.to_string(), "about", fold, set_settings_fold)}
                                                {(fold == "about").then(|| view! {
                                {move || update_card("setting-block")}
                                {move || {
                                    let on = settings.with(|map| map.get(KEY_UPDATE_CHECK).is_none_or(|v| v != "0"));
                                    view! {
                                        <button class="setting-row" role="switch" aria-checked=if on { "true" } else { "false" } on:click=move |_| update_setting(KEY_UPDATE_CHECK, if on { "0".into() } else { "1".into() })>
                                            <span>{i18n::UPDATE_TOGGLE}</span>
                                            <span class=if on { "switch on" } else { "switch" }><span class="switch-knob"></span></span>
                                        </button>
                                    }
                                }}
                                <div class="setting-block">
                                    <div class="muted-sm">{i18n::UPDATE_NOTE}</div>
                                </div>
                                <button class="setting-row" on:click=on_check_update>
                                    <span>{i18n::UPDATE_CHECK_NOW}</span>
                                    <span class="accent-text" inner_html=ICON_CHEVRON></span>
                                </button>
                                <div class="setting-row static-row">
                                    <span>{i18n::SETTINGS_STORAGE_MODE}</span>
                                    <span class="muted-sm">{i18n::SETTINGS_STORAGE_OFFLINE}</span>
                                </div>
                                <div class="setting-row static-row">
                                    <span>{i18n::SETTINGS_ABOUT_CONTENT}</span>
                                    <span class="muted-sm">{i18n::SETTINGS_ABOUT_CONTENT_VAL}</span>
                                </div>
                                <div class="setting-block">
                                    <div class="setting-lbl">{i18n::SETTINGS_ABOUT_LICENSE}</div>
                                    <div class="muted-sm">{i18n::SETTINGS_ABOUT_LICENSE_BODY}</div>
                                </div>
                                                })}
                                            }
                                        }
                                    </div>
                                }
                            }
                        </main>
                        {bottom_nav(Screen::Settings, set_screen)}
                    }.into_any()
                }

                Screen::Commute => {
                    let cst = commute_state.get();
                    let voices = commute_voices.get();
                    let src_kind = commute_source_kind.get();
                    let cur_les = commute_lesson.get();
                    let cur_rate = commute_rate.get();
                    let cur_pause = commute_pause_ms.get();
                    let cur_rep = commute_repeat_jp.get();
                    let cur_ex = commute_include_ex.get();
                    let cur_shuf = commute_shuffle.get();
                    let cur_timer = commute_timer_min.get();

                    // Build list of available Kotoba lessons for the "Per Bab" picker
                    let all_vec = all_cards();
                    let target = settings.with(progress::target_level);
                    let mut lesson_names: Vec<String> = {
                        let mut set = std::collections::BTreeSet::new();
                        for c in &all_vec {
                            if c.kind != Kind::Kotoba || !level_in_target(&c.jlpt_display, target) {
                                continue;
                            }
                            if let Some(t) = c.tags.iter().find(|t| t.starts_with("Pelajaran ")) {
                                set.insert(t.clone());
                            } else if c.source_name.as_deref() == Some("OpenJLPT") {
                                set.insert(format!("OpenJLPT {}", c.jlpt_display));
                            }
                        }
                        let mut names: Vec<String> = set.into_iter().collect();
                        names.sort_by_key(|n| lesson_order(n));
                        names
                    };
                    if lesson_names.is_empty() {
                        lesson_names.push("OpenJLPT N5".to_string());
                    }
                    // A lesson picked under a higher target is no longer listed.
                    let effective_les = if lesson_names.contains(&cur_les) {
                        cur_les
                    } else {
                        lesson_names[0].clone()
                    };
                    let eff_les_for_start = effective_les.clone();

                    // Compute preview playlist count & resume index for currently selected source
                    let src_enum = match src_kind.as_str() {
                        "lesson" => CommuteSource::Lesson(effective_les.clone()),
                        "leech" => CommuteSource::Leech,
                        _ => CommuteSource::Learned,
                    };
                    let in_target = daily_scope(all_vec.clone(), target);
                    let preview_tracks = build_commute_playlist(
                        &in_target,
                        &reviews.get(),
                        &src_enum,
                        platform::now_ms(),
                        srs_mode(),
                        false,
                        1,
                    );
                    let preview_len = preview_tracks.len();
                    let resume_key = match src_kind.as_str() {
                        "lesson" => format!("commute_pos_les_{effective_les}"),
                        "leech" => "commute_pos_leech".to_string(),
                        _ => "commute_pos_learned".to_string(),
                    };
                    let saved_idx = settings
                        .get()
                        .get(&resume_key)
                        .and_then(|v| v.parse::<usize>().ok())
                        .unwrap_or(0)
                        .min(preview_len.saturating_sub(1));

                    let active_tracks = commute_tracks.get();
                    let cur_track = if cst.active && cst.index < active_tracks.len() {
                        Some(active_tracks[cst.index].clone())
                    } else {
                        preview_tracks.get(saved_idx).cloned()
                    };

                    let phase_lbl = match cst.phase.as_str() {
                        "jp" => i18n::COMMUTE_PHASE_JP,
                        "ask" => i18n::COMMUTE_PHASE_ASK,
                        "answer" => i18n::COMMUTE_PHASE_ANSWER,
                        "pause" => i18n::COMMUTE_PHASE_PAUSE,
                        "id" => i18n::COMMUTE_PHASE_ID,
                        "example_jp" => i18n::COMMUTE_PHASE_EXAMPLE_JP,
                        "example_id" => i18n::COMMUTE_PHASE_EXAMPLE_ID,
                        "paused" => i18n::COMMUTE_PHASE_PAUSED,
                        "waiting_tts" => i18n::COMMUTE_PHASE_WAITING,
                        _ => i18n::COMMUTE_PHASE_READY,
                    };

                    let cur_quiz = commute_quiz_on();
                    let cur_follow = commute_follow_on();
                    let hide_answer = cur_quiz && cst.active && is_quiz_question(&cst.phase);

                    let start_commute = move |from_start: bool| {
                        let now = platform::now_ms();
                        let sk = commute_source_kind.get_untracked();
                        let les = eff_les_for_start.clone();
                        if sk == "lesson" {
                            // The saved resume position is keyed by this name.
                            set_commute_lesson.set(les.clone());
                        }
                        let source = match sk.as_str() {
                            "lesson" => CommuteSource::Lesson(les.clone()),
                            "leech" => CommuteSource::Leech,
                            _ => CommuteSource::Learned,
                        };
                        let shuf = commute_shuffle.get_untracked();
                        let tracks = build_commute_playlist(
                            &daily_cards_untracked(),
                            &reviews.get_untracked(),
                            &source,
                            now,
                            srs_mode_untracked(),
                            shuf,
                            now as u64,
                        );
                        if tracks.is_empty() {
                            set_banner_msg.set(Some(
                                i18n::COMMUTE_EMPTY_ACTIVE.to_string(),
                            ));
                            return;
                        }
                        let start_idx = if from_start || shuf {
                            0
                        } else {
                            let rkey = match sk.as_str() {
                                "lesson" => format!("commute_pos_les_{les}"),
                                "leech" => "commute_pos_leech".to_string(),
                                _ => "commute_pos_learned".to_string(),
                            };
                            settings
                                .get_untracked()
                                .get(&rkey)
                                .and_then(|v| v.parse::<usize>().ok())
                                .unwrap_or(0)
                                .min(tracks.len().saturating_sub(1))
                        };
                        platform::haptic_tap();
                        set_commute_tracks.set(tracks.clone());
                        let r = commute_rate.get_untracked();
                        let id_r = commute_id_rate_untracked();
                        let p = commute_pause_ms.get_untracked();
                        let rep = commute_repeat_jp.get_untracked();
                        let ex = commute_include_ex.get_untracked();
                        let tm = commute_timer_min.get_untracked();
                        let v_jp = tts_voice_jp_untracked();
                        let v_id = tts_voice_id_untracked();
                        spawn_local(async move {
                            platform::commute_set_quiz(settings.with_untracked(|m| m.get(KEY_COMMUTE_QUIZ).is_some_and(|v| v == "1")), false).await;
                            platform::commute_set_follow(settings.with_untracked(|m| m.get(KEY_COMMUTE_FOLLOW).is_some_and(|v| v == "1")), false).await;
                            if let Err(e) = platform::commute_start(
                                &tracks, start_idx, r, id_r, p, rep, ex, tm, &v_jp, &v_id,
                            )
                            .await
                            {
                                set_banner_msg.set(Some(i18n::err_commute_start(&e)));
                            }
                        });
                    };
                    let start_from_resume = start_commute.clone();
                    let start_from_zero = start_commute;

                    let push_live_cfg =
                        move |r: f32, id_r: f32, p: u32, rep: u32, ex: bool, tm: u32| {
                            if commute_state.get_untracked().active {
                                let v_jp = tts_voice_jp_untracked();
                                let v_id = tts_voice_id_untracked();
                                spawn_local(async move {
                                    platform::commute_update_config(
                                        r, id_r, p, rep, ex, tm, &v_jp, &v_id,
                                    )
                                    .await;
                                });
                            }
                        };
                    let cur_id_rate = commute_id_rate();

                    let voice_ok = voices.jp_offline && voices.id_offline;

                    view! {
                        <header class="app-bar">
                            <button class="icon-btn" aria-label=i18n::ACTION_BACK on:click=move |_| set_screen.set(Screen::Home)>
                                <span inner_html=ICON_BACK></span>
                            </button>
                            <div class="title-block" style="flex:1;min-width:0;">
                                <h1 class="app-title">{i18n::COMMUTE_TITLE}</h1>
                            </div>
                            <span class="badge">
                                {if cst.active && cst.total > 0 {
                                    format!("{} / {}", cst.index + 1, cst.total)
                                } else {
                                    i18n::card_count(preview_len)
                                }}
                            </span>
                        </header>
                        <main class="content">

                            <div class="card hero-card commute-hero">
                                <div class="commute-phase-pill">{phase_lbl}</div>
                                {if let Some(tr) = cur_track {
                                    if hide_answer {
                                        hidden_answer_view(tr.meaning_display)
                                    } else {
                                    let term_cls = if tr.term.chars().count() > 3 { "hero-kana hero-kana-md" } else { "hero-kana" };
                                    view! {
                                        <div class="muted-sm mt-10" lang="ja">{tr.reading_kana}</div>
                                        <div class=term_cls lang="ja">{tr.term}</div>
                                        <div class="card-title mt-10">{tr.meaning_display}</div>
                                        {tr.example_jp.map(|ex| view! {
                                            <div class="muted-sm mt-10" lang="ja">{ex}</div>
                                        })}
                                    }.into_any()
                                    }
                                } else {
                                    view! {
                                        <div class="muted mt-14">{i18n::COMMUTE_EMPTY}</div>
                                    }.into_any()
                                }}

                                <div class="commute-controls mt-14">
                                    <button class="commute-btn" aria-label=i18n::ACTION_PREVIOUS disabled=!cst.active on:click=move |_| {
                                        platform::haptic_tap();
                                        spawn_local(async move { platform::commute_prev().await; });
                                    } inner_html=ICON_PREV></button>
                                    <button class="commute-play-btn" aria-label=if cst.active && cst.playing { i18n::MINI_PAUSE } else { i18n::MINI_PLAY } inner_html=if cst.active && cst.playing { ICON_PAUSE } else { ICON_PLAY } on:click=move |_| {
                                        if cst.active {
                                            platform::haptic_tap();
                                            if cst.playing {
                                                spawn_local(async move { platform::commute_pause().await; });
                                            } else {
                                                spawn_local(async move { platform::commute_resume().await; });
                                            }
                                        } else {
                                            start_from_resume(false);
                                        }
                                    }></button>
                                    <button class="commute-btn" aria-label=i18n::ACTION_NEXT disabled=!cst.active on:click=move |_| {
                                        platform::haptic_tap();
                                        spawn_local(async move { platform::commute_next().await; });
                                    } inner_html=ICON_NEXT></button>
                                </div>
                                {if cst.active {
                                    view! {
                                        <div class="row-between mt-10">
                                            <span class="muted-sm">{i18n::commute_heard(cst.completed_count)}</span>
                                            <button class="btn-ghost-sm danger-text" on:click=move |_| {
                                                platform::haptic_tap();
                                                spawn_local(async move { platform::commute_stop().await; });
                                            }>{i18n::COMMUTE_STOP}</button>
                                        </div>
                                    }.into_any()
                                } else if saved_idx > 0 {
                                    view! {
                                        <div class="row-between mt-10">
                                            <span class="muted-sm">{i18n::commute_resume_from(saved_idx + 1)}</span>
                                            <button class="btn-ghost-sm" on:click=move |_| start_from_zero(true)>{i18n::COMMUTE_FROM_START}</button>
                                        </div>
                                    }.into_any()
                                } else {
                                    view! {
                                        <div class="muted-sm mt-10">{i18n::COMMUTE_BACKGROUND_NOTE}</div>
                                    }.into_any()
                                }}
                            </div>

                            <div class="setting-group">
                                <div class="setting-block">
                                    <div class="setting-lbl">{i18n::COMMUTE_FOLLOW_LABEL}</div>
                                    <div class="seg-group">
                                        {[(false, i18n::COMMUTE_FOLLOW_OFF), (true, i18n::COMMUTE_FOLLOW_ON)].into_iter().map(|(on, lbl)| view! {
                                            <button aria-pressed=if cur_follow == on { "true" } else { "false" } class=if cur_follow == on { "seg-btn active" } else { "seg-btn" } on:click=move |_| {
                                                update_setting(KEY_COMMUTE_FOLLOW, if on { "1".into() } else { "0".into() });
                                                let live = commute_state.get_untracked().active;
                                                spawn_local(async move { platform::commute_set_follow(on, live).await; });
                                            }>{lbl}</button>
                                        }).collect_view()}
                                    </div>
                                    <div class="muted-sm" style="margin-bottom:10px;">{i18n::COMMUTE_FOLLOW_HINT}</div>
                                    <div class="setting-lbl">{i18n::COMMUTE_SOURCE}</div>
                                    <div class="seg-group">
                                        <button aria-pressed=if src_kind == "learned" { "true" } else { "false" } class=if src_kind == "learned" { "seg-btn active" } else { "seg-btn" } on:click=move |_| set_commute_source_kind.set("learned".into())>{i18n::COMMUTE_SOURCE_LEARNED}</button>
                                        <button aria-pressed=if src_kind == "lesson" { "true" } else { "false" } class=if src_kind == "lesson" { "seg-btn active" } else { "seg-btn" } on:click=move |_| set_commute_source_kind.set("lesson".into())>{i18n::COMMUTE_SOURCE_LESSON}</button>
                                        <button aria-pressed=if src_kind == "leech" { "true" } else { "false" } class=if src_kind == "leech" { "seg-btn active" } else { "seg-btn" } on:click=move |_| set_commute_source_kind.set("leech".into())>{i18n::COMMUTE_SOURCE_LEECH}</button>
                                    </div>
                                    {(src_kind == "lesson").then(|| {
                                        let cur_val = effective_les.clone();
                                        view! {
                                            {pick_field(i18n::COMMUTE_SOURCE_LESSON, cur_val.clone(), move || {
                                                set_picker.set(Some(Picker {
                                                    title: i18n::COMMUTE_SOURCE_LESSON,
                                                    current: cur_val.clone(),
                                                    options: lesson_names.iter().map(|ln| (ln.clone(), ln.clone())).collect(),
                                                    on_pick: std::sync::Arc::new(move |val| set_commute_lesson.set(val)),
                                                }));
                                            })}
                                        }
                                    })}
                                </div>
                            </div>

                            {
                                let opts_open = commute_opts_open.get();
                                let summary_lbl = i18n::commute_options_summary(cur_rate, cur_id_rate, cur_pause);
                                view! {
                                    <div class="setting-group">
                                        <button class="setting-row" aria-expanded=if opts_open { "true" } else { "false" } on:click=move |_| {
                                            platform::haptic_tap();
                                            set_commute_opts_open.update(|v| *v = !*v);
                                        }>
                                            <span>{i18n::COMMUTE_OPTIONS}</span>
                                            <span class="setting-val">{if opts_open { i18n::FOLD_CLOSE.to_string() } else { summary_lbl }}</span>
                                        </button>
                                        {opts_open.then(|| view! {
                                            <div class="setting-block">
                                                <div class="setting-lbl">{i18n::COMMUTE_RATE_JA}</div>
                                                <div class="seg-group">
                                                    {[(0.85_f32, "0.85x"), (1.0_f32, "1.0x"), (1.2_f32, "1.2x")].into_iter().map(|(r, lbl)| {
                                                        let active = (cur_rate - r).abs() < 0.05;
                                                        view! {
                                                            <button aria-pressed=if active { "true" } else { "false" } class=if active { "seg-btn active" } else { "seg-btn" } on:click=move |_| {
                                                                set_commute_rate.set(r);
                                                                push_live_cfg(r, cur_id_rate, cur_pause, cur_rep, cur_ex, cur_timer);
                                                            }>{lbl}</button>
                                                        }
                                                    }).collect_view()}
                                                </div>
                                            </div>

                                            <div class="setting-block">
                                                <div class="setting-lbl">{i18n::COMMUTE_RATE_ID}</div>
                                                <div class="seg-group">
                                                    {[(1.0_f32, "1.0x"), (1.2_f32, "1.2x"), (1.4_f32, "1.4x"), (1.6_f32, "1.6x")].into_iter().map(|(ir, lbl)| {
                                                        let active = (cur_id_rate - ir).abs() < 0.05;
                                                        view! {
                                                            <button aria-pressed=if active { "true" } else { "false" } class=if active { "seg-btn active" } else { "seg-btn" } on:click=move |_| {
                                                                update_setting("commute_id_rate", format!("{ir:.1}"));
                                                                push_live_cfg(cur_rate, ir, cur_pause, cur_rep, cur_ex, cur_timer);
                                                            }>{lbl}</button>
                                                        }
                                                    }).collect_view()}
                                                </div>
                                            </div>

                                            <div class="setting-block">
                                                <div class="setting-lbl">{i18n::COMMUTE_PAUSE}</div>
                                                <div class="seg-group">
                                                    {[(2000_u32, i18n::COMMUTE_PAUSE_2), (2500_u32, i18n::COMMUTE_PAUSE_2_5), (3000_u32, i18n::COMMUTE_PAUSE_3), (4000_u32, i18n::COMMUTE_PAUSE_4)].into_iter().map(|(ms, lbl)| {
                                                        view! {
                                                            <button aria-pressed=if cur_pause == ms { "true" } else { "false" } class=if cur_pause == ms { "seg-btn active" } else { "seg-btn" } on:click=move |_| {
                                                                set_commute_pause_ms.set(ms);
                                                                push_live_cfg(cur_rate, cur_id_rate, ms, cur_rep, cur_ex, cur_timer);
                                                            }>{lbl}</button>
                                                        }
                                                    }).collect_view()}
                                                </div>
                                            </div>

                                            <div class="setting-block">
                                                <div class="setting-lbl">{i18n::COMMUTE_REPEAT}</div>
                                                <div class="ai-btn-row">
                                                    <div class="seg-group" style="flex:1;">
                                                        <button aria-pressed=if cur_rep == 1 { "true" } else { "false" } class=if cur_rep == 1 { "seg-btn active" } else { "seg-btn" } on:click=move |_| {
                                                            set_commute_repeat_jp.set(1);
                                                            push_live_cfg(cur_rate, cur_id_rate, cur_pause, 1, cur_ex, cur_timer);
                                                        }>{i18n::COMMUTE_REPEAT_1}</button>
                                                        <button aria-pressed=if cur_rep == 2 { "true" } else { "false" } class=if cur_rep == 2 { "seg-btn active" } else { "seg-btn" } on:click=move |_| {
                                                            set_commute_repeat_jp.set(2);
                                                            push_live_cfg(cur_rate, cur_id_rate, cur_pause, 2, cur_ex, cur_timer);
                                                        }>{i18n::COMMUTE_REPEAT_2}</button>
                                                    </div>
                                                    <div class="seg-group" style="flex:1.4;">
                                                        {[(0_u32, i18n::COMMUTE_TIMER_OFF), (30_u32, "30m"), (60_u32, "60m")].into_iter().map(|(tm, lbl)| {
                                                            view! {
                                                                <button aria-pressed=if cur_timer == tm { "true" } else { "false" } class=if cur_timer == tm { "seg-btn active" } else { "seg-btn" } on:click=move |_| {
                                                                    set_commute_timer_min.set(tm);
                                                                    push_live_cfg(cur_rate, cur_id_rate, cur_pause, cur_rep, cur_ex, tm);
                                                                }>{lbl}</button>
                                                            }
                                                        }).collect_view()}
                                                    </div>
                                                </div>
                                            </div>

                                            <button class="setting-row" role="switch" aria-checked=if cur_ex { "true" } else { "false" } on:click=move |_| {
                                                let next = !cur_ex;
                                                set_commute_include_ex.set(next);
                                                push_live_cfg(cur_rate, cur_id_rate, cur_pause, cur_rep, next, cur_timer);
                                            }>
                                                <span>{i18n::COMMUTE_EXAMPLES}</span>
                                                <span class=if cur_ex { "switch on" } else { "switch" }><span class="switch-knob"></span></span>
                                            </button>
                                            <button class="setting-row" role="switch" aria-checked=if cur_quiz { "true" } else { "false" } on:click=move |_| {
                                                let next = !cur_quiz;
                                                update_setting(KEY_COMMUTE_QUIZ, if next { "1".into() } else { "0".into() });
                                                let live = commute_state.get_untracked().active;
                                                spawn_local(async move { platform::commute_set_quiz(next, live).await; });
                                            }>
                                                <span>{i18n::COMMUTE_QUIZ}</span>
                                                <span class=if cur_quiz { "switch on" } else { "switch" }><span class="switch-knob"></span></span>
                                            </button>
                                            <button class="setting-row" role="switch" aria-checked=if cur_shuf { "true" } else { "false" } on:click=move |_| set_commute_shuffle.update(|v| *v = !*v)>
                                                <span>{i18n::COMMUTE_SHUFFLE}</span>
                                                <span class=if cur_shuf { "switch on" } else { "switch" }><span class="switch-knob"></span></span>
                                            </button>
                                            <button class="setting-row" on:click=move |_| {
                                                platform::haptic_tap();
                                                set_settings_fold.set("voice");
                                                set_screen.set(Screen::Settings);
                                                spawn_local(async move {
                                                    let cat = platform::commute_list_voices().await;
                                                    set_voice_catalog.set(cat);
                                                });
                                            }>
                                                <span>{i18n::COMMUTE_VOICES}</span>
                                                <span class="setting-val">{i18n::COMMUTE_CHANGE}</span>
                                            </button>
                                        })}
                                    </div>
                                }
                            }
                            <div class="setting-group">
                                <button
                                    class="setting-row"
                                    disabled=voice_ok
                                    on:click=move |_| {
                                        spawn_local(async move { platform::commute_open_tts_settings().await; });
                                    }
                                >
                                    <span>{i18n::COMMUTE_VOICE_ROW}</span>
                                    <span class="setting-val">{if voice_ok { i18n::COMMUTE_VOICE_READY } else { i18n::COMMUTE_DOWNLOAD_VOICE }}</span>
                                </button>
                            </div>
                        </main>
                    }.into_any()
                }

                Screen::CsvPreview => {
                    let Some(draft) = csv_draft.get() else {
                        set_screen.set(Screen::Settings);
                        return view! { <div></div> }.into_any();
                    };
                    let p = draft.preview;
                    let sample = p.cards.first().cloned();
                    let can_import = p.unique_cards > 0 && p.errors.is_empty();
                    let uniq_cnt = p.unique_cards;

                    view! {
                        <header class="app-bar">
                            <div class="app-bar-left">
                                <button class="icon-btn" aria-label=i18n::ACTION_BACK on:click=move |_| set_screen.set(Screen::Settings)>
                                    <span inner_html=ICON_BACK></span>
                                </button>
                                <h1 class="app-title">{i18n::CSV_TITLE}</h1>
                            </div>
                            <span class="badge">{i18n::CSV_BADGE_LOCAL}</span>
                        </header>
                        <main class="content">
                            <div class="card">
                                <div class="card-title">{draft.filename}</div>
                                <div class="muted-sm">{i18n::csv_draft_summary(draft.file_kb, p.total_rows, p.lessons_count)}</div>
                            </div>

                            <div class="stats-grid">
                                <div class="stat-tile">
                                    <div class="stat-lbl">{i18n::CSV_STAT_UNIQUE}</div>
                                    <div class="stat-val">{p.unique_cards}</div>
                                    <div class="stat-sub">{i18n::CSV_STAT_UNIQUE_SUB}</div>
                                </div>
                                <div class="stat-tile">
                                    <div class="stat-lbl">{i18n::CSV_STAT_MERGED}</div>
                                    <div class="stat-val">{p.merged_duplicates}</div>
                                    <div class="stat-sub">{i18n::CSV_STAT_MERGED_SUB}</div>
                                </div>
                                <div class="stat-tile">
                                    <div class="stat-lbl">{i18n::CSV_STAT_ERROR}</div>
                                    <div class=if p.errors.is_empty() { "stat-val" } else { "stat-val accent-text" }>{p.errors.len()}</div>
                                    <div class="stat-sub">{i18n::CSV_STAT_ERROR_SUB}</div>
                                </div>
                            </div>

                            <div class="banner banner-error">
                                <span inner_html=ICON_WARN></span>
                                <div>
                                    <div class="banner-title">{i18n::CSV_WARN_TITLE}</div>
                                    <div class="banner-sub">{i18n::CSV_WARN_BODY}</div>
                                </div>
                            </div>

                            {sample.map(|c| view! {
                                <div class="card">
                                    <div class="eyebrow">{i18n::CSV_PREVIEW_EYEBROW}</div>
                                    <div class="card-title mt-10">{format!("{} ({}) → {}", c.term, c.reading_kana, c.display_meaning())}</div>
                                    <div class="muted-sm">{i18n::csv_guid(&c.guid)}</div>
                                </div>
                            })}
                        </main>
                        <div class="footer-cta">
                            {if can_import {
                                view! {
                                    <button class="btn btn-primary" on:click=on_confirm_csv_import>
                                        {i18n::csv_import_count(uniq_cnt)}
                                    </button>
                                }.into_any()
                            } else {
                                view! { <div class="muted-sm" style="text-align:center;">{i18n::CSV_FIX_ERRORS}</div> }.into_any()
                            }}
                            <button class="btn btn-secondary" on:click=move |_| set_screen.set(Screen::Settings)>
                                {i18n::CSV_CANCEL}
                            </button>
                        </div>
                    }.into_any()
                }

                Screen::AiDraft => {
                    let guid = story_guid.get_untracked();
                    let card = all_cards_untracked().into_iter().find(|c| c.guid == guid);
                    let Some(card) = card else {
                        set_screen.set(Screen::Browse);
                        return view! { <div></div> }.into_any();
                    };
                    let sub = i18n::meaning_and_reading(
                        card.display_meaning(),
                        &extra_reading(&card.term, &card.reading_kana),
                    );
                    ai_screens::story_screen(
                        card.term.clone(),
                        sub,
                        story_draft,
                        set_story_draft,
                        ai_busy_mnemonic,
                        generate_story,
                        move || {
                            set_note_draft.set(story_draft.get_untracked());
                            save_user_note(guid.clone());
                            set_screen.set(Screen::Detail);
                        },
                        handle_back,
                        handle_back,
                    )
                    .into_any()
                }

                Screen::Pack => pack_screens::pick_screen(
                    pack_files,
                    pack_error,
                    on_pick_pack,
                    on_install_pack,
                    handle_back,
                )
                .into_any(),

                Screen::PackDone => {
                    let (level, exam_day) = progress::exam_target(&settings.get());
                    let exam_line = match exam_day {
                        Some(day) => {
                            let (y, m, d) = civil_from_days(day);
                            format!("{} · {}", i18n::route_title(level), i18n::route_date(d, m, y))
                        }
                        None => i18n::route_title(level),
                    };
                    pack_screens::done_screen(
                        pack_summary.get_untracked(),
                        pack_counts,
                        exam_line,
                        move || set_exam_sheet.set(true),
                        move || {
                            set_browse_filter.set(BrowseFilter::Kotoba);
                            set_browse_lesson.set(None);
                            set_browse_query.set(String::new());
                            set_screen.set(Screen::Browse);
                        },
                        move || set_screen.set(Screen::Home),
                        handle_back,
                    )
                    .into_any()
                }

                Screen::AiSettings => view! {
                    {ai_screens::settings_screen(
                    deepseek_key(),
                    ai_key_input,
                    set_ai_key_input,
                    ai_key_status,
                    ai_busy_test,
                    move || {
                        let v = ai_key_input.get_untracked().trim().to_string();
                        if v.is_empty() {
                            set_banner_msg.set(Some(i18n::API_KEY_MISSING.to_string()));
                            return;
                        }
                        set_ai_key_status.set(None);
                        update_setting("deepseek_api_key", v);
                        set_ai_key_input.set(String::new());
                        set_banner_msg.set(Some(i18n::SETTINGS_AI_SAVED_OK.to_string()));
                        on_ai_test_key();
                    },
                    on_ai_test_key,
                    move || set_confirm_del_key.set(true),
                    handle_back,
                )}
                    {bottom_nav(Screen::Settings, set_screen)}
                }
                .into_any(),

                Screen::AiCards => {
                    let (tag, label) = ai_cards_lesson.get_untracked();
                    let existing = ai_cards_existing.get_untracked();
                    let have: HashSet<String> = existing.iter().cloned().collect();
                    let tag = StoredValue::new(tag);
                    let existing = StoredValue::new(existing);
                    ai_screens::cards_screen(
                        label,
                        have,
                        ai_lesson_hint,
                        set_ai_lesson_hint,
                        ai_lesson_count,
                        set_ai_lesson_count,
                        ai_preview_cards,
                        ai_unchecked,
                        set_ai_unchecked,
                        ai_busy_lesson,
                        move || on_ai_generate_lesson(tag.get_value(), existing.get_value()),
                        on_ai_save_preview,
                        handle_back,
                    )
                    .into_any()
                }

                Screen::AiBatch => ai_screens::batch_screen(
                    ai_batch_label.get_untracked(),
                    AI_BATCH_STEP,
                    ai_batch_items,
                    ai_batch_saved,
                    ai_batch_progress,
                    move || set_ai_batch_cancel.set(true),
                    move || set_screen.set(Screen::Browse),
                )
                .into_any(),

                Screen::CsvDone => {
                    let cnt = csv_imported_count.get();
                    view! {
                        <header class="app-bar">
                            <h1 class="app-title">{i18n::CSV_DONE_TITLE}</h1>
                            <span class="badge">{i18n::CSV_BADGE_LOCAL}</span>
                        </header>
                        <main class="content">
                            <div class="card hero-card">
                                {components::empty_state(
                                    illustrations::ILL_SIGN,
                                    180,
                                    i18n::csv_added(cnt),
                                    i18n::CSV_DONE_SUB,
                                    None,
                                )}
                            </div>
                        </main>
                        <div class="footer-cta">
                            <button class="btn btn-primary" on:click=move |_| {
                                // Home first: it stays there when nothing is left to drill today.
                                set_screen.set(Screen::Home);
                                start_new_session();
                            }>
                                {i18n::CSV_DONE_START}
                            </button>
                        </div>
                    }.into_any()
                }
            }}
            {move || {
                let st = commute_state.get();
                let sc = screen.get();
                let show_mini = st.active
                    && matches!(sc, Screen::Home | Screen::Browse | Screen::Settings);
                show_mini.then(|| {
                    let tracks = commute_tracks.get();
                    let label = tracks
                        .get(st.index)
                        .map(|t| {
                            if commute_quiz_on() && is_quiz_question(&st.phase) {
                                t.meaning_display.clone()
                            } else {
                                format!("{} · {}", t.term, t.meaning_display)
                            }
                        })
                        .unwrap_or_else(|| i18n::COMMUTE_MINI_ACTIVE.to_string());
                    view! {
                        <div class="mini-player">
                            <button class="mini-player-main" on:click=move |_| set_screen.set(Screen::Commute)>
                                <span class="mini-dot"></span>
                                <span inner_html=ICON_HEADPHONES></span>
                                <span class="mini-label">{components::mixed_text(format!("{label} ({}/{})", st.index + 1, st.total))}</span>
                            </button>
                            <button class="mini-btn" aria-label=if st.playing { i18n::MINI_PAUSE } else { i18n::MINI_PLAY } on:click=move |_| {
                                platform::haptic_tap();
                                if st.playing {
                                    spawn_local(async move { platform::commute_pause().await; });
                                } else {
                                    spawn_local(async move { platform::commute_resume().await; });
                                }
                            } inner_html=if st.playing { ICON_PAUSE } else { ICON_PLAY }></button>
                            <button class="mini-btn" aria-label=i18n::MINI_STOP on:click=move |_| {
                                platform::haptic_tap();
                                spawn_local(async move { platform::commute_stop().await; });
                            }>"✕"</button>
                        </div>
                    }
                })
            }}
            {move || (screen.get() == Screen::Drill && confirm_exit_drill.get()).then(|| view! {
                <div class="sheet-backdrop">
                    <div class="sheet-scrim" aria-hidden="true" on:click=move |_| set_confirm_exit_drill.set(false)></div>
                    <div class="sheet-panel" role="dialog" aria-modal="true" aria-label=i18n::QUIT_TITLE on:click=move |ev| ev.stop_propagation()>
                        <div class="sheet-title">{i18n::QUIT_TITLE}</div>
                        <div class="muted-sm mt-10">{i18n::QUIT_BODY}</div>
                        <div class="opt-stack mt-14">
                            <button class="btn btn-primary" on:click=move |_| {
                                platform::haptic_tap();
                                set_confirm_exit_drill.set(false);
                            }>{i18n::QUIT_CONTINUE}</button>
                            <button class="btn btn-secondary" on:click=move |_| exit_drill_now()>
                                {i18n::QUIT_SAVE}
                            </button>
                        </div>
                    </div>
                </div>
            })}
            {move || picker.get().map(|Picker { title, current, options, on_pick }| view! {
                <div class="sheet-backdrop">
                    <div class="sheet-scrim" aria-hidden="true" on:click=move |_| set_picker.set(None)></div>
                    <div class="sheet-panel" role="dialog" aria-modal="true" aria-label=title on:click=move |ev| ev.stop_propagation()>
                        <div class="sheet-title">{title}</div>
                        <div class="opt-stack pick-list">
                            {options.into_iter().map(|(value, label)| {
                                let on = value == current;
                                let on_pick = on_pick.clone();
                                view! {
                                    <button type="button" aria-pressed=if on { "true" } else { "false" } class=if on { "card-row row-selected" } else { "card-row" } on:click=move |_| {
                                        platform::haptic_tap();
                                        set_picker.set(None);
                                        on_pick(value.clone());
                                    }>
                                        <span>{label}</span>
                                        <span class=if on { "row-check on" } else { "row-check" }>{on.then_some("✓")}</span>
                                    </button>
                                }
                            }).collect_view()}
                        </div>
                    </div>
                </div>
            })}
            {move || exam_sheet.get().then(|| view! {
                <div class="sheet-backdrop">
                    <div class="sheet-scrim" aria-hidden="true" on:click=move |_| set_exam_sheet.set(false)></div>
                    <div class="sheet-panel" role="dialog" aria-modal="true" aria-label=i18n::SETTINGS_EXAM_TARGET on:click=move |ev| ev.stop_propagation()>
                        {progress::target_card(
                            &all_cards(),
                            &reviews.get(),
                            &settings.get(),
                            new_per_day(),
                            update_setting,
                        )}
                        <button class="btn btn-ghost" on:click=move |_| set_exam_sheet.set(false)>{i18n::ACTION_CLOSE}</button>
                    </div>
                </div>
            })}
            {move || known_confirm.get().map(|act| {
                let (title, body, ok_lbl, is_danger) = match &act {
                    KnownConfirmAction::Mark(g) if g.len() == 1 => (
                        i18n::KNOWN_ONE_TITLE.to_string(),
                        i18n::KNOWN_ONE_BODY.to_string(),
                        i18n::DETAIL_MARK_KNOWN.to_string(),
                        false,
                    ),
                    KnownConfirmAction::Mark(g) => (
                        i18n::known_many_title(g.len()),
                        i18n::KNOWN_MANY_BODY.to_string(),
                        i18n::known_many_ok(g.len()),
                        false,
                    ),
                    KnownConfirmAction::Unmark(g) if g.len() == 1 => (
                        i18n::UNKNOWN_ONE_TITLE.to_string(),
                        i18n::UNKNOWN_ONE_BODY.to_string(),
                        i18n::DETAIL_UNMARK_KNOWN.to_string(),
                        true,
                    ),
                    KnownConfirmAction::Unmark(g) => (
                        i18n::unknown_many_title(g.len()),
                        i18n::UNKNOWN_MANY_BODY.to_string(),
                        i18n::unknown_many_ok(g.len()),
                        true,
                    ),
                };
                let act_ok = act.clone();
                let title_label = title.clone();
                view! {
                    <div class="sheet-backdrop">
                        <div class="sheet-scrim" aria-hidden="true" on:click=move |_| set_known_confirm.set(None)></div>
                        <div class="sheet-panel" role="dialog" aria-modal="true" aria-label=title_label on:click=move |ev| ev.stop_propagation()>
                            <div class="sheet-title">{title}</div>
                            <div class="muted-sm mt-10">{body}</div>
                            <div class="opt-stack mt-14">
                                <button
                                    class=if is_danger { "btn danger-btn" } else { "btn btn-primary" }
                                    on:click=move |_| execute_known_action(act_ok.clone())
                                >{ok_lbl}</button>
                                <button class="btn btn-secondary" on:click=move |_| {
                                    platform::haptic_tap();
                                    set_known_confirm.set(None);
                                }>{i18n::ACTION_CANCEL}</button>
                            </div>
                        </div>
                    </div>
                }
            })}
            {move || ai_sheet.get().and_then(|guid| {
                let pool = all_cards_untracked();
                let card = pool.iter().find(|c| c.guid == guid)?.clone();
                let other = settings
                    .with_untracked(|map| map.get(&progress::confused_key(&guid)).cloned())
                    .and_then(|term| {
                        pool.iter()
                            .find(|c| c.kind == card.kind && c.term == term && c.guid != guid)
                            .cloned()
                    });
                let term = card.term.clone();
                let other_term = other.as_ref().map(|o| o.term.clone());
                let other_guid = other.map(|o| o.guid);
                let g_story = guid.clone();
                let g_confuse = guid;
                Some(ai_screens::help_sheet(
                    term,
                    other_term,
                    move || {
                        set_ai_sheet.set(None);
                        open_story(g_story.clone(), None);
                    },
                    move || {
                        set_ai_sheet.set(None);
                        on_ai_generate_example(card.clone());
                    },
                    move || {
                        set_ai_sheet.set(None);
                        open_story(g_confuse.clone(), other_guid.clone());
                    },
                    move || set_ai_sheet.set(None),
                ))
            })}
            {move || ai_need_key.get().then(|| ai_screens::need_key_sheet(
                move || {
                    set_ai_need_key.set(false);
                    set_ai_settings_return.set(screen.get_untracked());
                    set_screen.set(Screen::AiSettings);
                    platform::scroll_content_to_top();
                },
                move || set_ai_need_key.set(false),
            ))}
            {move || confirm_del_key.get().then(|| ai_screens::delete_key_sheet(
                move || {
                    set_confirm_del_key.set(false);
                    update_setting("deepseek_api_key", String::new());
                    set_ai_key_status.set(None);
                    set_banner_msg.set(Some(i18n::SETTINGS_AI_CLEARED_OK.to_string()));
                },
                move || set_confirm_del_key.set(false),
            ))}
            {move || banner_msg.get().map(|m| {
                let lower = m.to_lowercase();
                let tone = if lower.contains("gagal")
                    || lower.contains("error")
                    || lower.contains("tidak valid")
                    || lower.contains("habis")
                    || lower.contains("batas")
                    || lower.contains("ditolak")
                    || lower.contains("tidak ada internet")
                    || lower.contains("tidak bisa dipakai")
                    || lower.contains("tidak ada koneksi")
                    || lower.contains("masukkan")
                    || lower.contains("atur deepseek")
                    || lower.contains("tidak tersedia")
                {
                    "floating-toast toast-err"
                } else if lower.contains("berhasil")
                    || lower.contains("tersimpan")
                    || lower.contains("ditandai")
                    || lower.contains("dijadwalkan")
                    || lower.contains("dihapus")
                    || lower.contains("aktif")
                    || lower.contains("siap")
                {
                    "floating-toast toast-ok"
                } else {
                    "floating-toast toast-info"
                };
                view! {
                    <div role="status">
                        <button class=tone on:click=move |_| set_banner_msg.set(None)>
                            <span style="flex:1;text-align:left;">{m}</span>
                            <span class="toast-x" aria-hidden="true">"×"</span>
                        </button>
                    </div>
                }
            })}
            {move || exit_toast.get().then(|| view! {
                <div class="exit-toast" role="status">{i18n::EXIT_BACK_TOAST}</div>
            })}
        </div>
    }
}

const ICON_HOME: &str = r#"<svg class="ic" viewBox="0 0 24 24"><path d="M3 10.5L12 3l9 7.5V20a1 1 0 0 1-1 1h-5v-7H9v7H4a1 1 0 0 1-1-1z"/></svg>"#;
const ICON_CHART: &str =
    r#"<svg class="ic" viewBox="0 0 24 24"><path d="M6 20v-8M12 20V4M18 20V9M3 20h18"/></svg>"#;
const ICON_HEADPHONES: &str = r#"<svg class="ic" viewBox="0 0 24 24"><path d="M3 18v-6a9 9 0 0 1 18 0v6M21 19a2 2 0 0 1-2 2h-1v-6h3zM3 19a2 2 0 0 0 2 2h1v-6H3z"/></svg>"#;
const ICON_SEARCH: &str = r#"<svg class="ic" viewBox="0 0 24 24"><circle cx="11" cy="11" r="8"/><path d="M21 21l-4.35-4.35"/></svg>"#;
const ICON_SETTINGS: &str = r#"<svg class="ic" viewBox="0 0 24 24"><circle cx="12" cy="12" r="3.5"/><path d="M12 2v2.5M12 19.5V22M4.93 4.93l1.77 1.77M17.3 17.3l1.77 1.77M2 12h2.5M19.5 12H22M4.93 19.07l1.77-1.77M17.3 6.7l1.77-1.77"/></svg>"#;
const ICON_X: &str =
    r#"<svg class="ic" viewBox="0 0 24 24"><path d="M18 6L6 18M6 6l12 12"/></svg>"#;
const ICON_BACK: &str =
    r#"<svg class="ic" viewBox="0 0 24 24"><path d="M19 12H5M12 19l-7-7 7-7"/></svg>"#;
const ICON_PREV: &str =
    r#"<svg class="ic" viewBox="0 0 24 24"><path d="M6 5v14M19 5l-10 7 10 7z"/></svg>"#;
const ICON_NEXT: &str =
    r#"<svg class="ic" viewBox="0 0 24 24"><path d="M18 5v14M5 5l10 7-10 7z"/></svg>"#;
const ICON_PLAY: &str =
    r#"<svg class="ic ic-fill" viewBox="0 0 24 24"><path d="M8 5l11 7-11 7z"/></svg>"#;
const ICON_PAUSE: &str = r#"<svg class="ic" viewBox="0 0 24 24"><path d="M8 5v14M16 5v14"/></svg>"#;
const ICON_BOOK: &str = r#"<svg class="ic" viewBox="0 0 24 24"><path d="M4 5.5C4 4.7 4.7 4 5.5 4H11v16H5.5C4.7 20 4 19.3 4 18.5zM20 5.5c0-.8-.7-1.5-1.5-1.5H13v16h5.5c.8 0 1.5-.7 1.5-1.5z"/></svg>"#;
const ICON_CHEVRON: &str = r#"<svg class="ic" viewBox="0 0 24 24"><path d="M9 6l6 6-6 6"/></svg>"#;
const ICON_CHECK: &str = r#"<svg class="ic" viewBox="0 0 24 24"><circle cx="12" cy="12" r="10"/><path d="M8.5 12.5L11 15l4.5-5.5"/></svg>"#;
const ICON_XCIRCLE: &str = r#"<svg class="ic" viewBox="0 0 24 24"><circle cx="12" cy="12" r="10"/><path d="M15 9l-6 6M9 9l6 6"/></svg>"#;
const ICON_VOLUME: &str = r#"<svg class="ic" viewBox="0 0 24 24"><polygon points="11 5 6 9 2 9 2 15 6 15 11 19 11 5"/><path d="M15.54 8.46a5 5 0 0 1 0 7.07M19.07 4.93a10 10 0 0 1 0 14.14"/></svg>"#;
const ICON_WARN: &str = r#"<svg class="ic" viewBox="0 0 24 24"><path d="M10.29 3.86L1.82 18a2 2 0 0 0 1.71 3h16.94a2 2 0 0 0 1.71-3L13.71 3.86a2 2 0 0 0-3.42 0zM12 9v4M12 17h.01"/></svg>"#;

const APP_CSS: &str = r#"
* { box-sizing: border-box; -webkit-tap-highlight-color: transparent; -webkit-touch-callout: none; -webkit-user-select: none; user-select: none; }
html, body { margin: 0; padding: 0; height: 100%; overscroll-behavior-y: none; touch-action: manipulation; font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, sans-serif; }
button, input, select, textarea { font-family: inherit; }
input, textarea, .selectable { -webkit-user-select: text; user-select: text; -webkit-touch-callout: default; }
.theme-washi {
  --bg: #F4F6FA; --surface: #FFFFFF; --alt: #E8EDF5;
  --ink: #111827; --muted: #526077; --border: #DCE3EE; --surface-edge: #C7D2E3;
  --primary: #2B57B8; --primary-edge: #1C3D8A; --on-primary: #FFFFFF; --accent-text: #234AA0; --indicator: #3666CF;
  --ok: #1E7A56; --ok-edge: #13583D; --ok-bg: #E4F4ED; --ok-text: #14533A;
  --err: #C63636; --err-edge: #932222; --err-bg: #FBEAEA; --err-text: #8F1F1F;
  --learn-bg: #EBF1FD; --learn-border: #7CA0E8; --live-dot: #4ADE80;
  --band: #234AA0; --line-strong: #C7D2E3; --on-primary-muted: #D9E2F5; --weak: #8F1F1F; --weak-soft: #FBEBEB;
  --st0: #DCE3EE; --st1: #B9C8E6; --st2: #86A2DA; --st3: #3666CF; --st4: #234AA0;
  --s1: 4px; --s2: 8px; --s3: 12px; --s4: 16px; --s5: 20px; --s6: 24px; --s8: 32px;
  --r-module: 10px; --r-control: 10px; --r-chip: 999px;
}
.theme-dusk {
  --bg: #0E131D; --surface: #161E2E; --alt: #202B40;
  --ink: #F1F5FB; --muted: #96A6C0; --border: #26334B; --surface-edge: #090D14;
  --primary: #3D6EE6; --primary-edge: #254BB0; --on-primary: #FFFFFF; --accent-text: #8AB0FF; --indicator: #6B9BFF;
  --ok: #2FA372; --ok-edge: #1D734F; --ok-bg: #132B23; --ok-text: #7BE0B3;
  --err: #E05252; --err-edge: #9F2B2B; --err-bg: #2D171A; --err-text: #FFA0A0;
  --learn-bg: #1B2945; --learn-border: #4C7BF0; --live-dot: #4ADE80;
  --band: #2B57B8; --line-strong: #34415E; --on-primary-muted: #D9E2F5; --weak: #FFA0A0; --weak-soft: #2D171A;
  --st0: #26334B; --st1: #2E4470; --st2: #4A6BB0; --st3: #6B9BFF; --st4: #8AB0FF;
  --s1: 4px; --s2: 8px; --s3: 12px; --s4: 16px; --s5: 20px; --s6: 24px; --s8: 32px;
  --r-module: 10px; --r-control: 10px; --r-chip: 999px;
}
.app-shell {
  min-height: 100vh; height: 100vh; display: flex; flex-direction: column;
  background: var(--bg); color: var(--ink);
  padding-top: env(safe-area-inset-top, 12px);
}
.app-bar {
  min-height: 56px; flex: 0 0 auto; padding: 5px 20px;
  display: flex; align-items: center; justify-content: space-between; gap: 8px;
  background: var(--bg); border-bottom: 1px solid var(--border);
}
.app-bar-left { display: flex; align-items: center; gap: 8px; }
.title-block { display: flex; flex-direction: column; gap: 2px; }
.app-title { font-size: 20px; font-weight: 700; margin: 0; line-height: 1.15; }
.badge { padding: 5px 10px; border-radius: 999px; background: var(--alt); color: var(--muted); font-size: 11px; font-weight: 600; white-space: nowrap; flex-shrink: 0; }
.content { flex: 1 1 auto; min-height: 0; overflow-y: auto; padding: 16px 20px 28px; display: flex; flex-direction: column; gap: 12px; }
.content > * { flex-shrink: 0; }
.content > span:empty { display: none; }
.card { background: var(--surface); border: 1px solid var(--border); border-radius: var(--r-module); padding: 16px; }
.card-title { font-size: 16px; font-weight: 600; margin-bottom: 4px; }
.card-title-sm { font-size: 14px; font-weight: 600; margin-bottom: 2px; }
.ill { display: block; width: 100%; height: auto; color: var(--accent-text); fill: none; stroke: currentColor; stroke-width: 2; stroke-linecap: round; stroke-linejoin: round; }
.ill .f { fill: var(--alt); }
.ill .w { fill: var(--surface); }
.ill .s { fill: currentColor; stroke: none; }
.ill .g { stroke: var(--line-strong); }
.ill text { stroke: none; fill: currentColor; font-family: inherit; }
.ill .t-in { fill: var(--on-primary); }
.empty-state { text-align: center; padding: 24px 8px 8px; }
.empty-ill { margin: 0 auto; max-width: 100%; }
.empty-state h2 { font-size: 20px; font-weight: 700; margin: 16px 0 0; }
.empty-state p { font-size: 15px; color: var(--muted); line-height: 1.5; margin: 8px auto 0; max-width: 300px; }
.empty-state .btn { margin-top: 20px; }
.sign { background: var(--surface); border: 2px solid var(--accent-text); border-radius: 12px; overflow: hidden; }
.sign-top { position: relative; text-align: center; padding: 16px 56px 14px; }
.sign-lv { position: absolute; left: 14px; top: 14px; width: 34px; height: 34px; border: 2px solid var(--accent-text); border-radius: 50%; font-size: 12px; font-weight: 700; line-height: 30px; color: var(--accent-text); text-align: center; }
.sign-band { display: flex; background: var(--band); }
.band-step { flex: 1; display: flex; align-items: center; gap: 6px; min-height: 44px; padding: 0 14px; border: 0; background: transparent; color: #FFFFFF; font: inherit; font-size: 14px; font-weight: 600; cursor: pointer; text-align: left; }
.band-step.fwd { justify-content: flex-end; border-left: 1px solid rgba(255, 255, 255, 0.2); text-align: right; }
.band-step:focus-visible { outline: 3px solid #FFFFFF; outline-offset: -3px; }
.band-step .ic { width: 18px; height: 18px; }
.band-info { flex: 1; display: flex; align-items: center; justify-content: flex-end; min-height: 44px; padding: 0 14px; border-left: 1px solid rgba(255, 255, 255, 0.2); color: var(--on-primary-muted); font-size: 13px; }
.band-info b { color: #FFFFFF; font-weight: 600; margin: 0 4px; }
.mod { background: var(--surface); border: 1px solid var(--border); border-radius: var(--r-module); overflow: hidden; }
.mod-tab { display: block; padding: 12px 16px 0; font-size: 12px; font-weight: 600; color: var(--muted); }
.route-link { min-height: 44px; padding: 0 4px; margin: -8px -4px; border: 0; background: transparent; color: var(--accent-text); font: inherit; font-size: 14px; font-weight: 600; cursor: pointer; }
.route-warn { margin: 0; padding: 0 16px 12px; font-size: 13px; color: var(--weak); }
.app-bar .badge { display: inline-flex; align-items: center; min-height: 28px; padding: 0 12px; background: var(--surface); border: 1px solid var(--border); color: var(--accent-text); font-size: 13px; }
.plate-ill { padding: 12px 16px 0; margin: 0 auto; }
.sign-name { font-size: 28px; font-weight: 700; color: var(--accent-text); line-height: 1.2; }
.sign-sub { margin-top: 4px; font-size: 13px; color: var(--muted); }
.lesson-bar { margin: 14px 16px 0; }
.lesson-legend { display: flex; gap: 14px; padding: 8px 16px 12px; font-size: 12px; color: var(--muted); }
.lesson-cta { padding: 0 16px 14px; }
.lesson-legend span { display: inline-flex; align-items: center; gap: 6px; }
.grid-head { display: flex; justify-content: space-between; align-items: baseline; gap: 12px; padding: 12px 16px 0; font-size: 12px; color: var(--muted); }
.grid-head b { font-size: 20px; color: var(--ink); }
.setting-group > .mod-row { border-bottom: 1px solid var(--border); }
.mod-lead { padding: 8px 16px 14px; }
.mod-lead p { margin: 0 0 14px; font-size: 15px; color: var(--muted); }
.mod-row { display: flex; align-items: center; justify-content: space-between; gap: 12px; width: 100%; min-height: 56px; padding: 8px 16px; background: transparent; border: 0; border-top: 1px solid var(--border); color: inherit; font: inherit; text-align: left; cursor: pointer; }
.mod-row:first-child { border-top: 0; }
.mod-row .t { font-size: 15px; font-weight: 500; }
.mod-row .s { font-size: 12px; color: var(--muted); margin-top: 2px; }
.mod-row .go { font-size: 14px; font-weight: 600; color: var(--accent-text); white-space: nowrap; }
.mod-fold > .mod-row:first-child { border-top: 1px solid var(--border); }
.mod-row.weak .t, .mod-row.weak .go { color: var(--weak); }
.sheet-rows { margin-top: 8px; }
.sheet-rows .mod-row { padding-left: 0; padding-right: 0; }
.sheet-fine { margin: 8px 0 0; font-size: 12px; line-height: 1.5; color: var(--muted); }
.sheet-text { margin: 8px 0 16px; font-size: 15px; line-height: 1.5; }
.screen-intro { margin: 0; font-size: 15px; line-height: 1.5; }
.body-text { margin: 0; font-size: 14px; line-height: 1.5; }
.field-label { display: block; margin-bottom: 6px; font-size: 13px; font-weight: 600; }
.field-input.masked { display: flex; align-items: center; color: var(--muted); }
.term-line { display: flex; align-items: baseline; flex-wrap: wrap; gap: 8px; min-width: 0; text-align: left; }
.term-line .w { font-size: 18px; font-weight: 600; }
.mod-pad > .term-line .w { font-size: 28px; }
.term-line .r { font-size: 13px; color: var(--muted); }
.draft-meta { display: flex; justify-content: space-between; gap: 12px; margin-top: 8px; font-size: 12px; color: var(--muted); }
.draft-meta .num { white-space: nowrap; }
.mod-title { margin: 0; font-size: 20px; }
.mod-row.static { cursor: default; }
.pick-row { justify-content: flex-start; }
.pick-row:disabled { cursor: default; opacity: 0.6; }
.pick-text { flex: 1; min-width: 0; }
.check { flex: 0 0 22px; width: 22px; height: 22px; display: grid; place-items: center; border: 2px solid var(--border); border-radius: 6px; color: transparent; }
.check.on { background: var(--primary); border-color: var(--primary); color: #FFFFFF; }
.check svg { width: 16px; height: 16px; }
.st-ok { display: inline-flex; align-items: center; gap: 6px; font-size: 13px; font-weight: 600; color: var(--ok-text); white-space: nowrap; }
.st-ok svg { width: 16px; height: 16px; }
.st-now { font-size: 13px; font-weight: 600; color: var(--accent-text); white-space: nowrap; }
.st-wait { font-size: 13px; color: var(--muted); white-space: nowrap; }
.st-err { font-size: 13px; color: var(--weak); }
.text-center { margin: 0; text-align: center; }
.bar-nav { display: flex; align-items: center; gap: 2px; margin-right: -10px; }
.bar-step { margin-left: 0; }
.bar-step:disabled { opacity: 0.3; cursor: default; }
.bar-step .flip { display: inline-block; transform: scaleX(-1); }
.hero-plain { text-align: center; padding: 20px 16px 16px; }
.hero-plain .intro-glyph { color: var(--ink); }
.fb-ex-jp.furi-tap-box { padding: 4px 0; border: 0; background: transparent; font-size: 18px; }
.weak-hero { text-align: center; padding: 4px 0 0; }
.weak-term { font-size: 72px; line-height: 1.15; font-weight: 500; color: var(--ink); }
.weak-term.long { font-size: 40px; }
.weak-hero ~ .btn-link { font-size: 16px; }
.mod-pad { padding: 12px 16px 14px; }
.mod-pad .mod-tab { padding: 0 0 6px; }
.intro-kind { margin: 0; font-size: 12px; font-weight: 600; color: var(--muted); }
.intro-glyph { font-size: 72px; font-weight: 500; line-height: 1.15; color: var(--accent-text); }
.intro-reading { font-size: 15px; color: var(--muted); margin-bottom: 10px; }
.sign-meaning { font-size: 18px; font-weight: 700; margin-bottom: 10px; }
.story-empty { margin: 8px 0 0; padding: 12px; border: 1px dashed var(--muted); border-radius: 10px; color: var(--muted); font-size: 14px; }
.card-actions { display: flex; flex-direction: column; gap: 8px; margin-top: 12px; }
.facts { display: grid; grid-template-columns: 64px 1fr; gap: 8px 12px; margin: 0; }
.facts dt { font-size: 12px; font-weight: 600; color: var(--muted); padding-top: 3px; }
.facts dd { margin: 0; font-size: 16px; }
.intro-ex { margin: 0; font-size: 18px; line-height: 1.8; }
.intro-ex-id, .intro-story { margin: 4px 0 0; font-size: 14px; color: var(--muted); line-height: 1.5; }
.eyebrow { font-size: 12px; font-weight: 600; color: var(--muted); }
.accent-text { color: var(--accent-text); }
.muted { color: var(--muted); font-size: 14px; }
.muted-sm { color: var(--muted); font-size: 13px; }
.mt-10 { margin-top: 10px; }
.mt-14 { margin-top: 14px; }
.divider { height: 1px; background: var(--border); margin: 12px 0; }
.stats-grid { display: grid; grid-template-columns: repeat(3, 1fr); gap: 10px; }
.stat-tile { background: var(--surface); border: 1px solid var(--border); border-radius: var(--r-module); padding: 12px; }
.stat-lbl { font-size: 11px; color: var(--muted); font-weight: 500; }
.stat-val { font-size: 28px; font-weight: 700; line-height: 1.2; margin: 4px 0; display: flex; align-items: center; gap: 4px; }
.stat-sub { font-size: 10px; color: var(--muted); }
.btn {
  width: 100%; min-height: 52px; border-radius: var(--r-control); font-size: 16px; font-weight: 600;
  border: 1px solid transparent; cursor: pointer; display: inline-flex; align-items: center; justify-content: center;
  transition: transform 60ms ease, opacity 120ms ease;
}
.btn:active { opacity: 0.88; }
.btn-primary { background: var(--primary); color: var(--on-primary); }
.btn-primary:active { background: var(--primary-edge); opacity: 1; }
.btn-secondary { background: var(--surface); color: var(--accent-text); border-color: var(--line-strong); }
.icon-btn { width: 44px; height: 44px; margin-left: -10px; border: 0; background: transparent; color: var(--ink); border-radius: 10px; display: grid; place-items: center; cursor: pointer; }
.speak-btn { width: 44px; height: 44px; flex: 0 0 44px; border-radius: 10px; border: 1px solid currentColor; background: transparent; color: inherit; display: grid; place-items: center; cursor: pointer; }
.speak-pill { min-height: 44px; padding: 0 16px; border-radius: 999px; border: 1px solid var(--border); background: var(--bg); color: var(--accent-text); font-size: 13px; font-weight: 600; display: inline-flex; align-items: center; gap: 6px; cursor: pointer; }
.progress-track { position: relative; height: 7px; border-radius: 999px; background: var(--alt); overflow: hidden; }
.progress-fill-learning { position: absolute; inset: 0 auto 0 0; height: 100%; border-radius: 999px; background: var(--learn-border); opacity: 0.45; z-index: 1; transition: width 160ms ease; }
.progress-fill { position: relative; z-index: 2; height: 100%; border-radius: 999px; background: var(--indicator); transition: width 160ms ease; }
.lesson-stat-col { display: flex; flex-direction: column; align-items: flex-end; gap: 3px; flex-shrink: 0; }
.lesson-sub-stat { font-size: 11px; font-weight: 600; color: var(--accent-text); }
.notif-status-pill { font-size: 12px; font-weight: 600; padding: 7px 11px; border-radius: 10px; line-height: 1.35; }
.notif-status-pill.skipped { background: var(--ok-bg); color: var(--ok); }
.notif-status-pill.active { background: var(--learn-bg); color: var(--accent-text); }
.mt-6 { margin-top: 6px; }
.quick-grid { display: grid; grid-template-columns: 1fr 1fr; gap: 10px; }
.quick-grid.single { grid-template-columns: 1fr; }
.quick-tile { text-align: left; padding: 13px 14px; cursor: pointer; display: flex; flex-direction: column; gap: 6px; }
.quick-title { font-size: 14px; font-weight: 700; color: var(--ink); line-height: 1.3; }
.quick-grid.three { grid-template-columns: repeat(3, minmax(0, 1fr)); }
.quick-grid.three .quick-tile { padding: 12px 10px; gap: 4px; }
.quick-grid.three .quick-title { font-size: 13px; }
.quick-sub { font-size: 11px; color: var(--muted); }
.today-title { font-size: 22px; font-weight: 700; margin: 2px 0; }
.streak-chip { display: inline-flex; align-items: center; gap: 4px; color: var(--accent-text); font-size: 12px; }
.btn-tap { min-width: 44px; min-height: 44px; border: none; background: transparent; color: var(--accent-text); font: inherit; font-size: 13px; font-weight: 700; cursor: pointer; }
.btn-link { background: transparent; color: var(--accent-text); min-height: 44px; font-size: 16px; }
.btn-compact { width: auto; min-height: 44px; padding: 0 14px; font-size: 12px; }
.leech-banner { display: flex; align-items: center; gap: 10px; width: 100%; min-height: 56px; padding: 10px 14px; border-radius: 12px; border: 1px solid var(--err); background: var(--err-bg); color: var(--err-text); text-align: left; cursor: pointer; font-size: 13px; }
.leech-text { flex: 1; min-width: 0; display: flex; flex-direction: column; }
.leech-text small { font-size: 11px; }
.leech-icon { display: inline-flex; }
.progress-link { display: flex; flex-direction: column; gap: 4px; width: 100%; text-align: left; color: inherit; cursor: pointer; }
.progress-link .progress-track { display: block; }
.progress-link-cta { display: inline-flex; align-items: center; font-size: 12px; font-weight: 600; }
.heat-grid { display: grid; grid-auto-flow: column; grid-template-rows: repeat(7, 1fr); grid-template-columns: repeat(16, minmax(0, 1fr)); gap: 3px; }
.heat-wrap { display: flex; gap: 6px; align-items: stretch; }
.heat-wrap .heat-grid { flex: 1; min-width: 0; }
.heat-days { display: grid; grid-template-rows: repeat(7, 1fr); gap: 3px; font-size: 11px; color: var(--muted); width: 24px; }
.heat-days span { display: flex; align-items: center; }
.heat-legend { display: flex; align-items: center; justify-content: flex-end; gap: 3px; margin-top: 8px; font-size: 11px; color: var(--muted); }
.heat-legend .heat-cell { width: 12px; aspect-ratio: 1; }
.heat-legend span:first-child { margin-right: 3px; }
.heat-legend span:last-child { margin-left: 3px; }
.heat-cell { aspect-ratio: 1; border-radius: 3px; background: var(--alt); }
.heat-1, .heat-2, .heat-3, .heat-4 { background: var(--indicator); }
.heat-1 { opacity: 0.3; }
.heat-2 { opacity: 0.55; }
.heat-3 { opacity: 0.8; }
.heat-4 { background: var(--primary); }
.fc-row { display: grid; grid-template-columns: repeat(7, minmax(0, 1fr)); gap: 6px; align-items: end; }
.fc-col { display: flex; flex-direction: column; align-items: stretch; justify-content: flex-end; gap: 4px; text-align: center; }
.fc-num, .fc-day { font-size: 12px; color: var(--muted); }
.fc-num { color: var(--ink); font-weight: 600; }
.fc-bar { min-height: 2px; border-radius: 4px 4px 0 0; background: var(--st1); }
.fc-col.now .fc-bar { background: var(--primary); }
.fc-col.now .fc-day { color: var(--ink); font-weight: 600; }
.setting-val-ink { font-size: 13px; font-weight: 600; }



.compact-drill-card { padding: 12px 14px; }
.legend-inline { display: flex; align-items: center; gap: 6px; flex-wrap: wrap; }
.accordion-row { width: 100%; min-height: 44px; border: none; background: transparent; padding: 0; display: flex; align-items: center; justify-content: space-between; cursor: pointer; font: inherit; font-size: 14px; text-align: left; }
.btn-ghost-sm { border: none; background: transparent; color: var(--accent-text); font: inherit; font-size: 12px; font-weight: 700; padding: 4px 6px; cursor: pointer; }
.has-mini-player .content { padding-bottom: 90px; }
.commute-hero { padding: 16px; }
.commute-hero .hero-kana { font-size: 80px; font-weight: 500; }
.commute-hero .hero-kana-md { font-size: 48px; }
.commute-hero .card-title { font-size: 20px; }
.commute-btn svg.ic, .commute-play-btn svg.ic { width: 28px; height: 28px; }
svg.ic-fill { fill: currentColor; }
.commute-phase-pill { color: var(--accent-text); font-size: 13px; font-weight: 600; }
.commute-controls { display: flex; align-items: center; justify-content: center; gap: 18px; }
.commute-btn { width: 56px; height: 56px; border-radius: 999px; border: 1px solid var(--line-strong); background: var(--surface); color: var(--ink); font-size: 20px; cursor: pointer; display: inline-flex; align-items: center; justify-content: center; }
.commute-btn:disabled { opacity: 0.4; }
.commute-play-btn { width: 80px; height: 80px; border-radius: 999px; border: none; background: var(--primary); color: var(--on-primary); font-size: 28px; cursor: pointer; display: inline-flex; align-items: center; justify-content: center; }
.mini-player { position: fixed; left: 12px; right: 12px; bottom: calc(70px + env(safe-area-inset-bottom, 0px)); z-index: 45; background: var(--primary); color: var(--on-primary); border-radius: 14px; padding: 6px 10px; display: flex; align-items: center; gap: 6px; box-shadow: 0 6px 20px rgba(15, 23, 42, 0.28); }
.mini-player-main { flex: 1; min-width: 0; border: none; background: transparent; color: inherit; display: flex; align-items: center; gap: 8px; cursor: pointer; text-align: left; font: inherit; padding: 4px; }
.mini-dot { width: 8px; height: 8px; border-radius: 999px; background: var(--live-dot); flex-shrink: 0; }
.mini-label { font-size: 12px; font-weight: 600; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
.mini-btn { min-width: 44px; height: 44px; border-radius: 10px; border: none; background: rgba(255,255,255,0.2); color: var(--on-primary); font-size: 15px; cursor: pointer; flex-shrink: 0; }
.hero-card { text-align: center; padding: 22px 16px; }
.hero-kana { font-size: 64px; font-weight: 700; line-height: 1.25; margin-top: 10px; }
.hero-kana-sm { font-size: 32px; line-height: 1.4; }
.hero-kana-md { font-size: 48px; }
.hero-text { font-size: 36px; font-weight: 700; line-height: 1.25; overflow-wrap: anywhere; }
.hero-text-sm { font-size: 26px; }
.hero-text-lg { font-size: 56px; }
.tool-prog { flex: 1; min-width: 0; display: flex; align-items: center; gap: 12px; }
.tool-prog .progress-track { flex: 1; }
.tool-prog span { font-size: 13px; font-weight: 500; color: var(--muted); white-space: nowrap; }
.drill-stage { position: relative; flex: 0 0 auto; min-height: 190px; display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 10px; text-align: center; padding: 52px 16px 20px; background: var(--surface); border: 2px solid var(--accent-text); border-radius: 12px; }
.drill-stage .speak-pill { position: absolute; top: 6px; right: 10px; }
.drill-stage.cloze-stage { align-items: stretch; text-align: left; }
.drill-stage .hero-kana { margin-top: 0; font-size: 96px; font-weight: 500; line-height: 1.2; }
.drill-stage .hero-kana-md { font-size: 48px; }
.drill-stage .hero-kana-sm { font-size: 32px; line-height: 1.4; }
.drill-stage-row { position: absolute; top: 19px; left: 14px; }
.drill-stage .furi-tap-box { background: var(--surface); }
.drill-stage.conj-stage { align-items: center; text-align: center; }
.cloze-prompt.conj-prompt { font-size: 56px; line-height: 1.8; letter-spacing: 0; text-align: center; }
ruby { ruby-align: center; }
.drill-ins { margin: 0; font-size: 15px; font-weight: 400; color: var(--muted); }
.drill-hint { margin: 0; font-size: 12px; color: var(--muted); text-align: center; }
.cloze-stage .drill-hint { text-align: left; }
.conj-stage .verb-group { text-align: center; }
.drill-trans { margin: 0; font-size: 14px; color: var(--muted); }
.recall-wrap { display: flex; flex-direction: column; gap: 8px; }
.drill-content .eyebrow { font-size: 12px; }
button.furi-tap-box, button.particle-sentence { display: block; width: 100%; color: inherit; text-align: inherit; font-family: inherit; }
button.particle-sentence { background: transparent; border: 0; padding: 0; }
:focus-visible { outline: 2px solid var(--indicator); outline-offset: 2px; }
@media (prefers-reduced-motion: reduce) {
  *, *::before, *::after { transition-duration: 0.01ms !important; scroll-behavior: auto !important; }
  .btn:active, .opt-card:active, .listen-btn:active, .kana-cell:active, .lesson-card:active { transform: none; }
}
.fb-term { font-size: 32px; font-weight: 700; line-height: 1.25; }
/* A long term takes the full width and pushes the stage squares below it. */
.fb-head { flex-wrap: wrap; }
.fb-head-text { flex: 1 1 auto; min-width: 0; }
.fb-ex-jp { font-size: 16px; font-weight: 500; margin: 4px 0; line-height: 1.5; }
.fb-note { font-size: 13px; line-height: 1.55; margin-top: 4px; }
.stage-row { display: inline-flex; align-items: center; gap: 6px; font-size: 12px; color: var(--muted); font-weight: 600; }
.stage-row.mastered { color: var(--accent-text); }
.dots { display: inline-flex; gap: 3px; }
.dot { width: 8px; height: 8px; border-radius: 2px; background: var(--st0); }
.dot.on { background: var(--st4); }
.dot.on:nth-child(1) { background: var(--st1); }
.dot.on:nth-child(2) { background: var(--st2); }
.dot.on:nth-child(3) { background: var(--st3); }
.stage-row.mastered .dot.on { background: var(--st4); }
.opt-stack { display: flex; flex-direction: column; gap: 8px; }
.opt-card {
  width: 100%; min-height: 60px; padding: 8px 16px; border-radius: var(--r-control);
  border: 1px solid var(--border);
  background: var(--surface); color: var(--ink);
  display: flex; align-items: center; gap: 12px; text-align: left; font-size: 16px; font-weight: 500; cursor: pointer;
  transition: transform 60ms ease, opacity 120ms ease;
}
.opt-card { position: relative; }
.opt-key { flex: none; width: 24px; height: 24px; border-radius: 6px; border: 1px solid var(--line-strong); color: var(--muted); font-size: 12px; font-weight: 600; line-height: 22px; text-align: center; }
.opt-grid .opt-key { position: absolute; left: 10px; top: 10px; }
.drill-unknown { align-self: center; width: auto; padding: 0 16px; }
.opt-card:active { transform: translateY(2px); }
.opt-label { flex: 1; min-width: 0; overflow-wrap: anywhere; }
.opt-jp { font-size: 22px; line-height: 1.35; }
.opt-grid { display: grid; grid-template-columns: 1fr 1fr; gap: 8px; }
.opt-grid .opt-card { min-height: 104px; justify-content: center; text-align: center; }
.opt-glyph { flex: 0 1 auto; font-size: 40px; font-weight: 500; line-height: 1.2; }
.drill-unknown { margin-top: auto; }
.card.hero-card { border-bottom: 1px solid var(--border); }

.cloze-blank { display: inline-block; width: 2.4em; height: 1.05em; margin: 0 4px; vertical-align: -0.2em; border-bottom: 3px solid var(--indicator); }
.fb-pair { display: grid; grid-template-columns: 1fr 1fr; }
.fb-pair-col { display: flex; flex-direction: column; min-width: 0; padding: 14px 16px; }
.fb-pair-col:only-child { grid-column: 1 / -1; }
.cat { padding: 10px 16px; }
.cat + .cat { border-top: 1px solid var(--border); }
.cat-head { display: flex; justify-content: space-between; align-items: baseline; gap: 12px; margin-bottom: 8px; font-size: 15px; }
.cat-head.last { margin-bottom: 0; }
.sheet-panel > .card { border: 0; padding: 0; background: transparent; }
.score-mod .summary-score + .muted-sm { font-size: 15px; }
.fb-pair-col + .fb-pair-col { border-left: 1px solid var(--border); }
.fb-pair-col .banner-sub { margin: 0 0 4px; font-size: 12px; font-weight: 700; color: var(--muted); }
.fb-pair-col:first-child .banner-sub { color: var(--ok-text); }
.fb-pair-col + .fb-pair-col .banner-sub { color: var(--err-text); }
.fb-val { font-size: 22px; font-weight: 600; line-height: 1.3; overflow-wrap: anywhere; }
.fb-val:lang(ja) { font-size: 30px; font-weight: 400; }
.opt-correct { background: var(--ok-bg); border-color: var(--ok); color: var(--ok-text); }
.opt-wrong { background: var(--err-bg); border-color: var(--err); color: var(--err-text); }
.opt-dim { opacity: 0.52; }
.recall-box { flex-direction: column; gap: 10px; padding: 14px 16px; }
.recall-track { width: 100%; height: 5px; border-radius: 999px; background: var(--alt); overflow: hidden; }
.recall-bar { height: 100%; width: 100%; background: var(--indicator); transform-origin: left; animation-name: recallShrink; animation-timing-function: linear; animation-fill-mode: forwards; }
@keyframes recallShrink { from { transform: scaleX(1); } to { transform: scaleX(0); } }
.kana-grid { display: grid; grid-template-columns: repeat(5, 1fr); gap: 6px; }
.kana-grid .kana-cell { aspect-ratio: 1; }
.kana-grid .kana-glyph { font-size: 28px; font-weight: 400; }
.gojuon-table { display: flex; flex-direction: column; gap: 7px; }
.gojuon-row-5 { display: grid; grid-template-columns: 22px repeat(5, 1fr); gap: 6px; align-items: center; }
.gojuon-row-3 { display: grid; grid-template-columns: 28px repeat(3, 1fr); gap: 8px; align-items: center; }
.gojuon-head { padding-bottom: 2px; }
.gojuon-col-lbl { text-align: center; font-size: 11px; font-weight: 700; color: var(--muted); letter-spacing: 0.06em; }
.gojuon-row-lbl { text-align: center; font-size: 11px; font-weight: 700; color: var(--muted); }
.kana-spacer { min-height: 58px; border-radius: 10px; background: var(--alt); opacity: 0.35; }
.kana-cell {
  min-height: 58px; border-radius: 8px; border: 1px solid var(--border);
  background: var(--surface); color: var(--ink); display: flex; flex-direction: column;
  align-items: center; justify-content: center; gap: 2px; cursor: pointer; padding: 6px 2px;
  transition: transform 60ms ease;
}
.exit-toast {
  position: fixed; left: 50%; bottom: calc(env(safe-area-inset-bottom, 16px) + 74px);
  transform: translateX(-50%); background: var(--ink); color: var(--bg);
  padding: 10px 18px; border-radius: 999px; font-size: 13px; font-weight: 600;
  z-index: 100; white-space: nowrap; pointer-events: none;
}
.kana-cell:active { transform: translateY(2px); }
.kana-glyph { font-size: 22px; font-weight: 700; line-height: 1.1; }
.kana-romaji { font-size: 11px; color: var(--muted); }
.cell-new { background: var(--surface); }
.cell-learning { background: var(--learn-bg); border: 2px solid var(--st2); }
.cell-mastered { background: var(--st1); border: 2px solid var(--st4); }
.cell-mastered span, .cell-mastered div { color: var(--ink); }
.legend-row { display: flex; gap: 14px; justify-content: center; font-size: 11px; color: var(--muted); }
.legend-item { display: inline-flex; align-items: center; gap: 5px; }
.legend-dot { width: 12px; height: 12px; border-radius: 4px; border: 1px solid var(--border); display: inline-block; }
.lesson-card {
  width: 100%; padding: 14px; border-radius: 14px;
  background: var(--surface); border: 1px solid var(--border);
  color: inherit; cursor: pointer; text-align: left; transition: transform 60ms ease;
}
.lesson-card:active { transform: translateY(2px); }
.lesson-head { display: flex; align-items: center; gap: 12px; }
.lesson-num {
  width: 40px; height: 40px; flex: 0 0 40px; border-radius: 10px;
  background: var(--learn-bg); border: 1px solid var(--border); color: var(--accent-text);
  display: grid; place-items: center; font-size: 14px; font-weight: 800; letter-spacing: -0.02em;
}
.lesson-meta { flex: 1; min-width: 0; }
.lesson-eyebrow {
  font-size: 12px; font-weight: 700;
  color: var(--muted); margin-bottom: 2px;
}
.lesson-topic {
  font-size: 15px; font-weight: 700; line-height: 1.3; letter-spacing: -0.01em;
  color: var(--ink); text-wrap: balance;
}
.lesson-actions { display: flex; flex-direction: column; gap: 8px; }
.add-form { display: flex; flex-direction: column; gap: 10px; }
.field-input {
  width: 100%; min-height: 46px; padding: 0 12px; border-radius: 10px;
  border: 1px solid var(--border); background: var(--bg); color: var(--ink);
  font-size: 14px; outline: none;
}
.field-input:focus { border-color: var(--indicator); }
.note-area {
  width: 100%; padding: 10px 12px; border-radius: 10px;
  border: 1px solid var(--border); background: var(--bg); color: var(--ink);
  font-family: inherit; font-size: 14px; line-height: 1.45; resize: vertical; outline: none;
}
.note-area:focus { border-color: var(--indicator); }
.note-count { text-align: right; margin-top: 4px; }
.furi-tap-box { cursor: pointer; padding: 11px 12px 9px; border-radius: 10px; background: var(--bg); border: 1px solid var(--border); line-height: 1.9; overflow-wrap: anywhere; }
.particle-card { display: block; padding: 0 16px; border-top: 1px solid var(--border); }
.mod-tab + .particle-card { border-top: 0; }
.particle-card > summary { cursor: pointer; list-style: none; min-height: 56px; padding: 8px 0; }
.particle-card > summary::-webkit-details-marker { display: none; }
.particle-glyph { flex: 0 0 auto; min-width: 44px; font-size: 24px; line-height: 1.25; color: var(--accent-text); }
.particle-card[open] .particle-glyph { font-size: 32px; }
.particle-card[open] > summary { align-items: flex-start; }
.particle-card:not([open]) :is(.particle-read, .particle-speak) { display: none; }
.particle-read { font-size: 13px; color: var(--muted); }
.particle-body { padding: 0 0 12px 56px; }
.particle-sentence { font-size: 18px; line-height: 2; margin: 8px 0 2px; overflow-wrap: anywhere; }
.particle-sentence.tappable { cursor: pointer; }
.particle-sentence rt { color: var(--muted); font-weight: 400; font-size: 11px; }
.particle-mark { border-bottom: 2px solid var(--primary); }
.particle-head { display: flex; align-items: center; gap: 12px; width: 100%; min-width: 0; }
.particle-meta { flex: 1 1 0; min-width: 0; overflow-wrap: anywhere; }
.particle-role { font-size: 15px; font-weight: 600; line-height: 1.4; }
.particle-speak { flex: 0 0 44px; width: 44px; height: 44px; color: var(--accent-text); }
ruby { ruby-position: over; }
ruby rt { font-size: max(0.55em, 10px); color: var(--accent-text); font-weight: 600; }
.listen-btn {
  width: 100%; min-height: 84px; border-radius: 14px;
  border: 1px solid var(--primary);
  background: var(--learn-bg); color: var(--accent-text);
  display: flex; align-items: center; justify-content: center; gap: 10px;
  font-size: 16px; font-weight: 700; cursor: pointer; transition: transform 60ms ease;
}
.listen-btn:active { transform: translateY(2px); }
.ai-btn-row { display: flex; gap: 10px; }
.btn-sm { min-height: 44px; font-size: 13px; padding: 0 12px; }
.floating-toast {
  position: fixed; left: 16px; right: 16px; top: calc(env(safe-area-inset-top, 12px) + 8px);
  z-index: 120; border-radius: 12px; padding: 12px 14px; border: 1px solid;
  display: flex; align-items: center; gap: 10px; font-size: 13px; font-weight: 600;
  cursor: pointer; line-height: 1.35;
}
.toast-ok { background: var(--ok-bg); border-color: var(--ok); color: var(--ok-text); }
.toast-err { background: var(--err-bg); border-color: var(--err); color: var(--err-text); }
.toast-info { background: var(--surface); border-color: var(--indicator); color: var(--ink); }
.toast-x { font-size: 18px; line-height: 1; opacity: 0.7; flex-shrink: 0; }
body.kb-open .bottom-nav { display: none; }
.back-pill {
  align-self: flex-start; min-height: 44px; margin: -8px 0; padding: 0; border: 0; background: transparent;
  color: var(--accent-text); font-size: 13px; font-weight: 600; cursor: pointer;
}
.banner { border-radius: 12px; padding: 12px 14px; border: 1px solid; display: flex; align-items: center; gap: 10px; }
.banner-success { background: var(--ok-bg); border-color: var(--ok); color: var(--ok-text); }
.banner-error { background: var(--err-bg); border-color: color-mix(in srgb, var(--err) 30%, var(--surface)); color: var(--err-text); }
.banner-unknown { background: var(--alt); border-color: var(--line-strong); color: var(--ink); }
.banner-title { font-size: 16px; font-weight: 700; }
.banner-sub { font-size: 13px; margin-top: 2px; }
.banner-info { background: var(--surface); border: 1px solid var(--indicator); border-radius: 10px; padding: 10px 12px; font-size: 13px; display: flex; justify-content: space-between; align-items: center; gap: 8px; }
.icon-mini { border: 0; background: transparent; color: var(--muted); font-size: 18px; min-width: 44px; min-height: 44px; cursor: pointer; }
.content.home { padding: 0; gap: 0; }
.home-day { position: relative; flex: 0 0 auto; min-height: 368px; overflow: hidden; background: var(--band); color: var(--on-primary); margin-top: calc(-1 * env(safe-area-inset-top, 12px)); padding: env(safe-area-inset-top, 12px) 20px 0; }
.home-skyline { position: absolute; left: 0; right: 0; bottom: 0; pointer-events: none; }
.sky { display: block; width: 100%; height: auto; }
.sky .f { fill: var(--on-primary-muted); } .sky .m { fill: var(--st2); } .sky .h { fill: var(--st3); } .sky .v { fill: var(--band); } .sky .k { fill: var(--on-primary); }
.sky .bd { fill: var(--band); stroke: var(--on-primary); stroke-width: 2; }
.home-mast, .home-load { position: relative; z-index: 1; }
.home-mast { display: flex; align-items: center; gap: 10px; height: 48px; margin-top: 8px; }
.home-mark { width: 22px; height: 22px; border-radius: 50%; background: radial-gradient(circle, var(--on-primary) 2.5px, var(--band) 3px, var(--band) 6.5px, var(--on-primary) 7px); }
.home-brand { margin: 0; font-size: 17px; font-weight: 700; }
.home-date { margin-left: auto; font-size: 14px; font-weight: 500; color: var(--on-primary-muted); }
.home-load { max-width: 230px; margin-top: 28px; }
.home-load p { margin: 0; }
.home-count { font-size: 48px; line-height: 48px; font-weight: 700; }
.home-count.done { font-size: 32px; line-height: 40px; }
.home-mix { margin-top: 24px !important; font-size: 16px; font-weight: 500; }
.home-time { margin-top: 10px !important; font-size: 14px; color: var(--on-primary-muted); }
.home-route { flex: 1 0 auto; background: var(--surface); padding: 28px 20px 20px; }
.home-route .card { margin-bottom: 16px; }
.home-route-head { display: flex; align-items: center; justify-content: space-between; gap: 12px; min-height: 48px; }
.home-route-head h2 { margin: 0; font-size: 20px; font-weight: 700; color: var(--ink); }
.route-state { display: inline-flex; align-items: center; gap: 6px; font-size: 14px; font-weight: 600; }
.route-state.ok { color: var(--ok-text); } .route-state.late { color: var(--weak); }
.route-state .ic { width: 18px; height: 18px; }
.route-need { margin: 8px 0 0; font-size: 13px; color: var(--muted); }
.home-route .route-warn { padding: 0; margin-top: 4px; }
.rail { position: relative; height: 66px; margin: 16px -20px 0; }
.rail-line { position: absolute; left: 10.26%; right: 10.26%; top: 10px; height: 4px; border-radius: 2px; background: var(--st1); }
.rail-done { position: absolute; top: 9px; height: 6px; border-radius: 3px; background: var(--indicator); }
.rail-st { position: absolute; top: 12px; width: 16px; height: 16px; margin: -8px 0 0 -8px; border-radius: 50%; background: var(--st2); }
.rail-st::after { content: ""; position: absolute; inset: 4px; border-radius: 50%; background: var(--surface); }
.rail-st.ok { background: var(--indicator); }
.rail-st.now { width: 22px; height: 22px; margin: -11px 0 0 -11px; background: var(--indicator); }
.rail-st.now::after { inset: 4px; background: radial-gradient(circle, var(--indicator) 3.5px, var(--surface) 4px); }
.rail-st.end { border-radius: 4px; }
.rail-st.end::after { display: none; }
.rail-lb { position: absolute; top: 32px; transform: translateX(-50%); text-align: center; font-size: 11px; line-height: 1.3; color: var(--muted); white-space: nowrap; }
.rail-lb b { display: block; font-size: 14px; font-weight: 500; }
.rail-lb.now b { font-weight: 700; color: var(--accent-text); }
.home-more { display: flex; align-items: center; gap: 12px; width: 100%; min-height: 56px; margin-top: 12px; padding: 0 16px; border: 0; border-radius: 16px; background: var(--bg); color: var(--ink); font: inherit; cursor: pointer; }
.home-tiles { display: grid; grid-template-columns: 8px 8px; gap: 3px; flex: 0 0 auto; }
.home-tiles i { width: 8px; height: 8px; box-sizing: border-box; border: 2px solid var(--accent-text); border-radius: 2px; }
.home-more-label { flex: 1; text-align: left; font-size: 16px; font-weight: 600; }
.home-more-go, .more-go { display: inline-flex; color: var(--accent-text); }
.home-cta { flex: 0 0 auto; padding: 12px 20px; background: var(--surface); }
.home-cta .btn { min-height: 56px; border-radius: 16px; }
.more-head { display: flex; align-items: center; justify-content: space-between; margin-bottom: 8px; }
.more-x { min-width: 48px; min-height: 48px; border: 0; background: transparent; color: var(--ink); cursor: pointer; }
.more-row { display: flex; align-items: center; gap: 14px; width: 100%; min-height: 72px; padding: 0; border: 0; border-top: 1px solid var(--border); background: transparent; color: var(--ink); font: inherit; text-align: left; cursor: pointer; }
.more-row:first-of-type { border-top: 0; }
.more-ic { display: inline-flex; color: var(--accent-text); }
.more-tx { flex: 1; display: flex; flex-direction: column; gap: 2px; }
.more-tx b { font-size: 16px; font-weight: 700; }
.more-tx small { font-size: 13px; color: var(--muted); }
.more-go { color: var(--muted); }
.intro-card { background: var(--band); color: var(--on-primary); border-radius: 16px; padding: 16px 16px 0; }
.intro-top { display: flex; align-items: center; gap: 12px; }
.intro-lv { display: inline-flex; align-items: center; justify-content: center; width: 40px; height: 40px; border-radius: 50%; background: var(--surface); color: var(--accent-text); font-size: 13px; font-weight: 700; }
.intro-card .intro-kind { flex: 1; font-size: 15px; font-weight: 600; color: var(--on-primary); }
.intro-card .speak-pill { background: var(--surface); border-color: transparent; color: var(--accent-text); min-height: 48px; }
.intro-card .intro-glyph { text-align: center; color: var(--on-primary); padding: 20px 0 8px; }
.intro-card .intro-reading { text-align: center; color: var(--on-primary-muted); margin: 0 0 12px; }
.intro-foot { display: flex; justify-content: space-between; align-items: center; min-height: 48px; margin-top: 8px; border-top: 1px solid rgba(255, 255, 255, 0.3); font-size: 14px; color: var(--on-primary-muted); }
.intro-foot b { color: var(--on-primary); font-weight: 700; }
.drill-stage { border: 0; border-radius: 16px; }
.opt-card { border: 0; border-radius: 12px; min-height: 68px; gap: 14px; }
.opt-card .opt-key { width: 28px; height: 28px; border: 0; border-radius: 50%; background: var(--learn-bg); color: var(--accent-text); font-size: 14px; font-weight: 700; line-height: 28px; }
.opt-stack:not(.opt-grid) .opt-card .opt-label { text-align: center; padding-right: 42px; }
.opt-jp { font-size: 24px; }
.drill-unknown { font-size: 16px; font-weight: 700; }
.tool-prog span { font-size: 16px; font-weight: 700; color: var(--ink); }
.tool-prog .progress-track { height: 8px; }
.drill-content .banner { margin: -16px -20px 0; padding: 18px 20px; border: 0; border-radius: 0; }
.drill-content .banner-unknown { background: var(--learn-bg); color: var(--accent-text); }
.sum-board { margin: -16px -20px 0; padding: calc(env(safe-area-inset-top, 12px) + 16px) 20px 20px; background: var(--band); color: var(--on-primary); }
.sum { padding-top: 0; }
.sum .sum-board { margin-top: calc(-1 * env(safe-area-inset-top, 12px)); }
.sum-title { margin: 0 0 20px; font-size: 20px; font-weight: 700; }
.sum-row { display: flex; align-items: center; justify-content: space-between; gap: 12px; }
.sum-score { display: flex; flex-direction: column; }
.sum-score b { font-size: 40px; line-height: 1.1; font-weight: 700; white-space: nowrap; }
.sum-score span { font-size: 18px; font-weight: 600; }
.sum-train { width: 40%; max-width: 160px; flex: 0 0 auto; }
.sum-note { margin: 12px 0 0; font-size: 14px; color: var(--on-primary-muted); }
.prog { padding-top: 0; }
.prog .sum-board { margin-top: calc(-1 * env(safe-area-inset-top, 12px)); }
.prog-top { display: flex; align-items: center; justify-content: space-between; margin-bottom: 20px; }
.prog-top .sum-title { margin: 0; }
.prog-date { font-size: 14px; color: var(--on-primary-muted); }
.ptab { background: var(--surface); border-radius: 16px; padding: 4px 16px 0; overflow: hidden; }
.ptab-row { display: grid; grid-template-columns: 1fr auto 92px; gap: 8px; align-items: center; min-height: 52px; border-top: 1px solid var(--border); font-size: 17px; }
.ptab-head { border-top: 0; min-height: 44px; font-size: 13px; color: var(--muted); }
.ptab-name { font-weight: 500; } .ptab-head .ptab-name { font-weight: 400; }
.ptab-num { text-align: right; } .ptab-pace { text-align: right; font-weight: 700; color: var(--accent-text); }
.ptab-head .ptab-pace { font-weight: 400; color: var(--muted); }
.ptab-pace.ok { color: var(--ok-text); }
.ptab-more { display: flex; align-items: center; gap: 8px; width: 100%; min-height: 52px; margin: 0; padding: 0; border: 0; border-top: 1px solid var(--border); background: transparent; color: var(--muted); font: inherit; font-size: 13px; text-align: left; cursor: pointer; }
.ptab-more b { color: var(--accent-text); font-size: 14px; white-space: nowrap; }
.ptab-more span:not(.ptab-go) { flex: 1; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.ptab-go { display: inline-flex; color: var(--accent-text); }
.ptile { display: flex; align-items: center; justify-content: space-between; gap: 12px; width: 100%; min-height: 72px; padding: 14px 16px; border: 0; border-radius: 16px; background: var(--surface); color: var(--ink); font: inherit; text-align: left; cursor: pointer; }
.ptile b { display: block; font-size: 17px; font-weight: 700; }
.ptile small { display: block; margin-top: 2px; font-size: 13px; color: var(--muted); }
.ptile.primary { background: var(--primary); color: var(--on-primary); }
.ptile.primary small { color: var(--on-primary-muted); }
.ptile-go { display: inline-flex; }
.pfold { background: var(--surface); border-radius: 16px; overflow: hidden; }
.pfold-head { display: flex; align-items: center; gap: 12px; width: 100%; min-height: 72px; padding: 0 16px; border: 0; background: transparent; color: var(--ink); font: inherit; text-align: left; cursor: pointer; }
.pfold-head > span:nth-child(2) { flex: 1; }
.pfold-head b { display: block; font-size: 16px; font-weight: 700; }
.pfold-head small { display: block; font-size: 13px; color: var(--muted); }
.pfold-ic { display: inline-flex; color: var(--accent-text); }
.pfold-go { display: inline-flex; color: var(--muted); transform: rotate(90deg); }
.pfold-go.open { transform: rotate(-90deg); }
.pfold-body { padding: 0 16px 16px; }
.footer-cta { padding: 8px 20px calc(env(safe-area-inset-bottom, 16px) + 12px); display: flex; flex-direction: column; gap: 10px; }
.bottom-safe { height: env(safe-area-inset-bottom, 16px); flex: 0 0 auto; }
.bottom-nav {
  flex: 0 0 auto; background: var(--surface); border-top: 1px solid var(--border);
  display: grid; grid-template-columns: repeat(4, 1fr);
  padding: 6px 12px calc(env(safe-area-inset-bottom, 12px) + 6px);
}
.search-box {
  min-height: 48px; padding: 0 14px; border-radius: 10px;
  background: var(--surface); border: 1px solid var(--border);
  display: flex; align-items: center; gap: 10px; color: var(--muted);
}
.search-box:focus-within { border-color: var(--indicator); box-shadow: 0 0 0 2px var(--indicator); }
.search-box input {
  border: 0; background: transparent; color: var(--ink);
  font-size: 15px; width: 100%; outline: none; min-height: 44px;
}
.card-row {
  display: flex; align-items: center; justify-content: space-between; gap: 10px;
  padding: 8px 14px; min-height: 64px; border-radius: var(--r-module);
  background: var(--surface); border: 1px solid var(--border);
  cursor: pointer; width: 100%; text-align: left; color: inherit;
}
/* A run of list rows reads as one flat module, like the station-board lists. */
.opt-stack:has(> .card-row) { gap: 0; background: var(--surface); border: 1px solid var(--border); border-radius: var(--r-module); overflow: hidden; }
.opt-stack > .card-row { border: 0; border-top: 1px solid var(--border); border-radius: 0; background: transparent; }
.opt-stack > .card-row:first-child { border-top: 0; }
.opt-stack > .card-row.row-selected { background: var(--learn-bg); }
.pick-list { margin-top: 12px; max-height: 56vh; overflow-y: auto; }
.pick-list > .card-row { flex: 0 0 auto; min-height: 52px; }
.pick-field { display: flex; align-items: center; justify-content: space-between; gap: 8px; text-align: left; cursor: pointer; }
.pick-val { min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.pick-ic { flex: 0 0 18px; height: 18px; color: var(--muted); transform: rotate(90deg); }
.pick-ic svg { width: 18px; height: 18px; }
.row-term { font-size: 20px; }
.row-term .muted-sm { margin-left: 8px; font-size: 13px; }
.row-meaning { font-size: 14px; margin: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.row-right { display: flex; align-items: center; gap: 6px; flex-shrink: 0; }
.row-stage { flex-direction: row-reverse; align-items: center; gap: 6px; margin: 0; }
.danger-text { color: var(--err-text); }
.danger-btn { background: var(--err); color: var(--on-primary); }
.nav-tab {
  min-height: 52px; border: 0; background: transparent; color: var(--muted);
  display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 4px;
  font-size: 12px; font-weight: 400; cursor: pointer;
}
.nav-tab.active { color: var(--accent-text); font-weight: 600; }
.nav-tab svg.ic { width: 22px; height: 22px; }
.nav-tab.active svg.ic { stroke-width: 2.5; }
.setting-group { border-radius: var(--r-module); background: var(--surface); border: 1px solid var(--border); overflow: hidden; }
.setting-block { padding: 12px 16px; display: flex; flex-direction: column; gap: 10px; }
.setting-block + .setting-block, .setting-block + .setting-row { border-top: 1px solid var(--border); }
.setting-lbl { font-size: 15px; font-weight: 500; }
.setting-block > .setting-lbl { font-size: 12px; font-weight: 600; color: var(--muted); }
.seg-group { display: flex; overflow: hidden; border-radius: var(--r-control); border: 1px solid var(--border); }
.seg-btn {
  flex: 1; min-width: 0; min-height: 44px; padding: 0 6px; border: 0; background: transparent;
  color: var(--ink); font-size: 14px; cursor: pointer;
  white-space: nowrap; overflow: hidden; text-overflow: ellipsis;
}
.seg-btn + .seg-btn { border-left: 1px solid var(--border); }
.seg-btn:focus-visible { outline-offset: -2px; }
.seg-btn.active { background: var(--alt); color: var(--accent-text); font-weight: 600; }
.chip-row { display: flex; flex-wrap: nowrap; gap: 8px; margin: -4px -20px -4px 0; padding: 4px 20px 4px 0; overflow-x: auto; scrollbar-width: none; }
.chip-row::-webkit-scrollbar { display: none; }
.empty-line { padding: 24px 16px; text-align: center; }
.chip-btn {
  position: relative; flex: none; height: 36px; padding: 0 14px; border-radius: 999px;
  border: 1px solid var(--border);
  background: var(--surface); color: var(--ink); font: inherit; font-size: 14px;
  white-space: nowrap; cursor: pointer; transition: transform 60ms ease;
}
.chip-btn::after { content: ""; position: absolute; left: 0; right: 0; top: -4px; bottom: -4px; }
.chip-btn:active { transform: translateY(1px); }
.chip-btn.active { background: var(--alt); border-color: var(--st2); color: var(--accent-text); font-weight: 600; }
.lv-tabs { display: flex; }
.lv-tabs button { flex: 1; min-height: 44px; border: 0; background: transparent; color: var(--muted); font: inherit; font-size: 14px; cursor: pointer; }
.lv-tabs button.active { color: var(--accent-text); font-weight: 600; box-shadow: inset 0 -2px 0 var(--primary); }
.kanji-tabs { background: var(--surface); border: 1px solid var(--border); border-radius: var(--r-module); }
.kanji-tabs:has(+ .mod) { margin-bottom: -12px; border-radius: var(--r-module) var(--r-module) 0 0; }
.kanji-tabs + .mod { border-radius: 0 0 var(--r-module) var(--r-module); }
.setting-row {
  width: 100%; min-height: 56px; padding: 0 16px; border: 0; background: transparent; color: var(--ink);
  display: flex; align-items: center; justify-content: space-between; font-size: 15px; font-weight: 500; cursor: pointer; text-align: left;
}
.setting-row + .setting-row { border-top: 1px solid var(--border); }
.static-row { cursor: default; }
.setting-val { font-size: 14px; font-weight: 600; color: var(--accent-text); }
.switch {
  width: 52px; height: 32px; border-radius: 999px; background: var(--bg); border: 2px solid var(--muted);
  padding: 4px; display: inline-flex; align-items: center; flex-shrink: 0; transition: background 140ms ease;
}
.switch.on { background: var(--primary); border-color: var(--primary); }
.switch-knob {
  width: 20px; height: 20px; border-radius: 999px; background: var(--muted);
  transition: transform 140ms ease;
}
.switch.on .switch-knob { transform: translateX(20px); background: var(--on-primary); }
.score-mod { padding: 18px 16px 16px; text-align: left; }
.score-mod .progress-track { display: block; margin-top: 6px; }
.score-bar .progress-fill { background: var(--st2); }
.score-bar .progress-fill-learning { background: var(--primary); opacity: 1; }
.score-route { display: flex; justify-content: space-between; gap: 12px; margin-top: 6px; font-size: 12px; color: var(--muted); }
.score-route .ok { color: var(--ok-text); font-weight: 600; }
.score-route .late { color: var(--weak); font-weight: 600; }
.guide-words { display: flex; justify-content: space-between; padding: 0 4px; font-size: 12px; font-weight: 600; color: var(--muted); }
.card-row, .kana-cell { user-select: none; -webkit-user-select: none; -webkit-touch-callout: none; }
.score-tab { padding: 14px 0 0; }
.score-route { margin-top: 6px; }
.summary-tomorrow { margin: 0; padding: 0 4px; font-size: 13px; color: var(--muted); line-height: 1.45; }
.summary-score { font-size: 28px; font-weight: 700; margin: 8px 0 4px; }
.success-icon { color: var(--ok); }
.success-note { font-size: 12px; color: var(--ok-text); margin-top: 8px; }
.row-between { display: flex; align-items: center; justify-content: space-between; gap: 10px; }
.missed-term { font-size: 20px; }
.missed-list { padding-top: 4px; padding-bottom: 4px; }
.missed-row { display: grid; grid-template-columns: 72px 1fr; column-gap: 12px; align-items: center; padding: 10px 0; }
.missed-row .missed-term { grid-row: span 2; }
.missed-row + .missed-row { border-top: 1px solid var(--border); }
.missed-meaning { color: var(--muted); font-size: 14px; }
.footer-split { flex-direction: row; flex-wrap: wrap; }
.footer-split > span { display: none; }
.footer-split > .btn-secondary { flex: 1 1 40%; width: auto; }
.footer-split > .btn-primary, .footer-split > .btn-ghost { flex: 1 0 100%; }
.comp-row { display: flex; flex-wrap: wrap; gap: 8px; }
.kanji-chip { min-height: 44px; }
.sheet-panel { max-height: 92vh; overflow-y: auto; }
.cal { margin-top: 8px; }
.cal-head { display: flex; align-items: center; justify-content: space-between; }
.cal-head .icon-btn:disabled { opacity: 0.3; cursor: default; }
.cal-head .icon-btn svg { width: 20px; height: 20px; }
.cal-prev svg { transform: rotate(180deg); }
.cal-title { font-size: 15px; font-weight: 700; }
.cal-grid { display: grid; grid-template-columns: repeat(7, 1fr); gap: 2px; text-align: center; }
.cal-week { font-size: 11px; font-weight: 700; color: var(--muted); padding: 4px 0; }
.cal-day { min-height: 44px; border: 0; border-radius: 10px; background: transparent; color: var(--ink); font-size: 14px; cursor: pointer; }
.cal-day.today { border: 1px solid var(--primary); }
.cal-day.active { background: var(--primary); color: var(--on-primary); font-weight: 700; }
.cal-day:disabled { opacity: 0.3; cursor: default; }
.comp-chip {
  display: inline-flex; align-items: center; gap: 6px; padding: 6px 10px;
  border-radius: 8px; background: var(--bg); border: 1px solid var(--border);
}
.comp-chip-btn {
  cursor: pointer; font-family: inherit; color: inherit;
  transition: transform 60ms ease, border-color 100ms ease;
}
.comp-chip-btn:active { transform: translateY(1px); border-color: var(--primary); }
.comp-glyph { font-size: 18px; font-weight: 500; color: var(--accent-text); line-height: 1.1; }
.comp-glyph rt { font-size: 9px; font-weight: 600; color: var(--muted); }
.comp-name { font-size: 13px; font-weight: 500; color: var(--ink); }
.comp-vol { display: inline-flex; align-items: center; color: var(--muted); opacity: 0.75; }
.comp-vol svg.ic { width: 14px; height: 14px; }
.fb-glyph { font-size: 44px; font-weight: 700; line-height: 1.2; }
.detail-nav-bar {
  display: flex; align-items: center; justify-content: space-between; gap: 8px;
  padding: 0;
}
.detail-nav-btn {
  min-height: 44px; padding: 0 12px; border-radius: 8px; border: 1px solid var(--border);
  background: var(--bg); color: var(--accent-text); font-size: 12px; font-weight: 700; cursor: pointer;
}
.detail-nav-btn:disabled { opacity: 0.38; cursor: default; }
.detail-nav-pos { font-size: 12px; font-weight: 700; color: var(--muted); }
.rel-kotoba-list { display: flex; flex-direction: column; gap: 6px; }
.rel-kotoba-row {
  display: flex; align-items: center; gap: 8px; width: 100%; padding: 8px 10px;
  border-radius: 10px; border: 1px solid var(--border); background: var(--bg);
  color: var(--ink); text-align: left; cursor: pointer; font-family: inherit;
}
.rel-kotoba-row:active { border-color: var(--primary); }
.rel-term { font-size: 16px; font-weight: 700; flex-shrink: 0; }
.rel-read { font-size: 12px; color: var(--accent-text); font-weight: 600; flex-shrink: 0; }
.rel-mean { font-size: 12px; color: var(--muted); flex: 1; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.mn-split-box { display: flex; flex-direction: column; gap: 6px; }
.mn-item {
  padding: 8px 10px; border-radius: 10px; background: var(--bg);
  border: 1px solid var(--border); display: flex; flex-direction: column; gap: 3px;
}
.mn-tag { font-size: 12px; font-weight: 700; color: var(--accent-text); }
.mn-body { font-size: 13px; line-height: 1.45; color: var(--ink); }
.fsrs-pill {
  display: inline-block; padding: 5px 10px; border-radius: 8px;
  background: var(--learn-bg); color: var(--accent-text); font-size: 12px; font-weight: 600;
}
.cloze-prompt { font-size: 22px; font-weight: 700; line-height: 1.55; letter-spacing: 0.02em; word-break: auto-phrase; line-break: strict; }
.typing-card { display: flex; flex-direction: column; gap: 10px; }
.typing-preview {
  text-align: center; font-size: 24px; font-weight: 700; min-height: 36px;
  color: var(--accent-text); letter-spacing: 0.04em;
}
.sheet-backdrop {
  position: fixed; inset: 0; z-index: 150;
  background: rgba(10, 14, 24, 0.55);
  display: flex; align-items: flex-end; justify-content: center;
}
.sheet-panel {
  width: 100%; max-width: 480px; background: var(--surface); color: var(--ink);
  border-top: 1px solid var(--border); border-radius: 16px 16px 0 0;
  padding: 20px 20px calc(env(safe-area-inset-bottom, 16px) + 20px);
}
.sheet-title { font-size: 17px; font-weight: 700; }
.btn-ghost {
  width: 100%; min-height: 44px; border: 0; background: transparent;
  color: var(--accent-text); font-size: 16px; font-weight: 600; cursor: pointer;
}
.app-bar-cab { background: var(--primary); color: var(--on-primary); }
.cab-icon { color: var(--on-primary); }
.cab-title { color: var(--on-primary); font-size: 18px; }
.cab-actions { display: flex; align-items: center; gap: 6px; }
.cab-btn {
  min-height: 36px; padding: 0 10px; border-radius: 999px;
  border: 1px solid rgba(255,255,255,0.35); background: rgba(255,255,255,0.14);
  color: var(--on-primary); font-size: 12px; font-weight: 600; cursor: pointer; white-space: nowrap;
}
.select-pill {
  min-height: 44px; padding: 0 12px; border-radius: 999px;
  border: 1px solid var(--border); background: var(--surface);
  color: var(--accent-text); font-size: 12px; font-weight: 700; cursor: pointer;
}
.kana-cell { position: relative; }
.kana-cell.cell-selected {
  border: 2px solid var(--primary) !important; background: var(--learn-bg) !important;
  transform: scale(0.96);
}
.cell-check {
  position: absolute; top: 3px; right: 3px; width: 17px; height: 17px; border-radius: 999px;
  background: var(--primary); color: var(--on-primary);
  font-size: 10px; font-weight: 800; display: grid; place-items: center; line-height: 1;
}
.card-row.row-selected { border-color: var(--primary); background: var(--learn-bg); }
.row-check {
  width: 22px; height: 22px; flex: 0 0 22px; border-radius: 999px;
  border: 2px solid var(--border); background: var(--surface);
  display: grid; place-items: center; font-size: 12px; font-weight: 800; color: var(--on-primary);
}
.row-check.on { border-color: var(--primary); background: var(--primary); }
.bulk-bar {
  flex: 0 0 auto; background: var(--surface); border-top: 1px solid var(--border);
  padding: 10px 16px calc(env(safe-area-inset-bottom, 12px) + 10px);
  display: flex; gap: 10px;
}
.bulk-bar .btn { flex: 1; }
.bulk-bar .btn:disabled { opacity: 0.45; }
.day-row { display: grid; grid-template-columns: repeat(7, 1fr); gap: 5px; }
.day-chip {
  min-height: 38px; border-radius: 8px; border: 1px solid var(--border);
  background: var(--bg); color: var(--muted); font-size: 11px; font-weight: 700; cursor: pointer;
}
.day-chip.active { background: var(--primary); border-color: var(--primary); color: var(--on-primary); }
.time-input {
  min-height: 40px; padding: 0 10px; border-radius: 10px;
  border: 1px solid var(--border); background: var(--bg); color: var(--ink);
  font-size: 15px; font-weight: 700; font-family: inherit;
}
svg.ic { width: 20px; height: 20px; fill: none; stroke: currentColor; stroke-width: 2; stroke-linecap: round; stroke-linejoin: round; }
svg.ic-sm { width: 18px; height: 18px; fill: none; stroke: currentColor; stroke-width: 2; stroke-linecap: round; stroke-linejoin: round; }
.search-box { border: 0; border-radius: 12px; }
.chip-btn { border: 0; background: transparent; color: var(--muted); font-weight: 500; padding: 0 12px; }
.chip-btn.active { background: var(--primary); color: var(--on-primary); font-weight: 700; }
.app-bar .badge { background: transparent; border: 0; padding: 0; font-size: 14px; font-weight: 500; }
.card-row, .mod, .setting-group, .card { border: 0; border-radius: 16px; }
.eyebrow { font-size: 16px; font-weight: 700; color: var(--accent-text); }
.setting-block > .setting-lbl { font-size: 16px; font-weight: 500; color: var(--ink); }
.seg-group { gap: 0; padding: 2px; border: 0; border-radius: 12px; background: var(--alt); }
.seg-btn { min-height: 44px; border-radius: 10px; color: var(--muted); font-weight: 500; }
.seg-btn + .seg-btn { border-left: 0; }
.seg-btn.active { background: var(--surface); color: var(--accent-text); font-weight: 700; }
.sign { border: 0; border-radius: 16px; background: var(--surface); }
.sign-lv { border-width: 1.5px; }
.sign-band { background: transparent; color: var(--accent-text); border-top: 1px solid var(--border); }
.sign-band * { color: var(--accent-text); }
.speak-pill { border: 0; background: var(--learn-bg); color: var(--accent-text); font-weight: 600; }
.mod-tab { color: var(--accent-text); font-weight: 700; font-size: 13px; }
.mod-row { min-height: 56px; }
.theme-washi { --control-edge: #7C8CA6; }
.theme-dusk { --control-edge: #5F7396; }
.search-box, .field-input, .note-area, .seg-group { border: 1px solid var(--control-edge); }
.search-box { border-radius: 12px; }
.comp-chip { min-height: 44px; }
.home-day { display: flex; flex-direction: column; }
.home-skyline { order: 9; position: relative; flex: 0 0 auto; margin: auto -20px 0; padding-top: 12px; }
.home-mast { height: auto; min-height: 48px; }
.ptab-more { flex-wrap: wrap; padding: 10px 0; }
.ptab-more span:not(.ptab-go) { white-space: normal; overflow: visible; }
.seg-btn { white-space: normal; overflow-wrap: anywhere; line-height: 1.2; padding: 6px; }
.sr-only { position: absolute; width: 1px; height: 1px; padding: 0; margin: -1px; overflow: hidden; clip: rect(0 0 0 0); white-space: nowrap; border: 0; }
/* Direction glyphs are drawn here with empty alt text, so screen readers skip them. */
[aria-expanded="false"] > .setting-val::after { content: "\00a0▾" / ""; }
[aria-expanded="true"] > .setting-val::after, .mod-row[aria-expanded="true"] > .go::after { content: "\00a0▴" / ""; }
.setting-val.nav::after { content: "\00a0›" / ""; }
/* Labels sit absolutely under the line; .rail-size is in flow and grows with system text size. */
.rail { height: auto; }
.rail-size { visibility: hidden; padding-top: 32px; font-size: 11px; line-height: 1.3; }
.rail-size b { display: block; font-size: 14px; font-weight: 500; }
.chip-btn { min-height: 44px; }
/* The mini player floats just above the nav, where the Home button sits: lift the button over it. */
.has-mini-player .home-cta { padding-bottom: 72px; }
/* Tabs keep equal widths at large text; long labels wrap instead of pushing the last tab off screen. */
.bottom-nav { grid-template-columns: repeat(4, minmax(0, 1fr)); padding-left: 4px; padding-right: 4px; }
.nav-tab { padding: 0; min-width: 0; }
.nav-tab > span:last-child { text-align: center; line-height: 1.15; }
/* The tap-to-close layer sits behind the sheet and stays out of the accessibility tree. */
.sheet-scrim { position: absolute; inset: 0; }
.sheet-backdrop > .sheet-panel { position: relative; }
/* At large text the train drops below the score instead of being pushed off screen. */
.sum-row { flex-wrap: wrap; }
.sum-train { margin-left: auto; }
/* At large text the pace column gives up its fixed width and its header wraps after the slash. */
.ptab-row { grid-template-columns: minmax(0, 1fr) auto minmax(min-content, 92px); column-gap: 2px; }
.ptab-more span:not(.ptab-go) { flex: 1 1 12em; }
/* Large text: circles and keys grow with their label instead of clipping it. */
.sign-lv, .intro-lv, .opt-key, .opt-card .opt-key { width: auto; height: auto; aspect-ratio: 1; display: inline-flex; align-items: center; justify-content: center; line-height: 1; padding: 2px; box-sizing: border-box; }
.sign-lv { display: flex; min-width: 34px; min-height: 34px; }
.intro-lv { min-width: 40px; min-height: 40px; }
.opt-key { min-width: 24px; min-height: 24px; }
.opt-card .opt-key { min-width: 28px; min-height: 28px; }
/* Fact labels take the width they need. */
.facts { grid-template-columns: minmax(64px, max-content) minmax(0, 1fr); }
/* Drill bar: the badge drops to its own line rather than covering the counter. */
.app-bar:has(.tool-prog) { flex-wrap: wrap; }
.tool-prog { min-width: max-content; }
.app-bar .tool-prog ~ .badge { margin-left: auto; }
/* The stage label wraps before it reaches the listen button. */
.drill-stage-row { max-width: calc(100% - 150px); flex-wrap: wrap; row-gap: 2px; text-align: left; }
"#;

#[cfg(test)]
mod tests {
    #[test]
    fn reading_sort_key_keeps_kana_only() {
        use super::reading_sort_key;
        assert_eq!(reading_sort_key("-こ.む、こ.む", "込").1, "こむこむ");
        assert_eq!(reading_sort_key("コーヒー", "コーヒー").1, "こーひー");
        assert!(reading_sort_key("", "OK").0);
    }

    use super::resume_label;
    use crate::i18n;

    #[test]
    fn resume_label_names_the_session_kind() {
        assert_eq!(resume_label("fp_missed_1"), i18n::HOME_RESUME_MISSED);
        assert_eq!(resume_label("fp_1"), i18n::HOME_RESUME_FREE);
        assert_eq!(resume_label("listen_1"), i18n::HOME_RESUME_LISTEN);
        assert_eq!(resume_label("s_1"), i18n::HOME_RESUME_EYEBROW_BTN);
    }
}
