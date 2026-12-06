use serde::{Deserialize, Serialize};
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CoreError {
    InvalidJson(String),
    UnsupportedBackupFormat(String),
    UnsupportedBackupVersion(u32),
    InvalidData(String),
}

impl fmt::Display for CoreError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CoreError::InvalidJson(m) => write!(f, "JSON tidak valid: {m}"),
            CoreError::UnsupportedBackupFormat(s) => write!(f, "Format backup tidak dikenal: {s}"),
            CoreError::UnsupportedBackupVersion(v) => write!(f, "Versi backup tidak didukung: {v}"),
            CoreError::InvalidData(m) => write!(f, "Data tidak valid: {m}"),
        }
    }
}

impl std::error::Error for CoreError {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    Kana,
    Kanji,
    Kotoba,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SessionKind {
    Kana,
    Kanji,
    Kotoba,
    Mixed,
}

impl SessionKind {
    pub fn as_str(self) -> &'static str {
        match self {
            SessionKind::Kana => "kana",
            SessionKind::Kanji => "kanji",
            SessionKind::Kotoba => "kotoba",
            SessionKind::Mixed => "mixed",
        }
    }

    pub fn matches(self, kind: Kind) -> bool {
        match self {
            SessionKind::Mixed => true,
            SessionKind::Kana => kind == Kind::Kana,
            SessionKind::Kanji => kind == Kind::Kanji,
            SessionKind::Kotoba => kind == Kind::Kotoba,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum QType {
    KanaToRomaji,
    RomajiToKana,
    KanjiToMeaning,
    KanjiToReading,
    KanjiInWordReading,
    MeaningToKanji,
    TermToMeaning,
    MeaningToTerm,
    TermToReading,
    ClozeSentence,
    ParticleCloze,
    Conjugation,
    GrammarCloze,
    Listening,
    MarkKnown,
    UnmarkKnown,
}

impl QType {
    pub fn as_str(self) -> &'static str {
        match self {
            QType::KanaToRomaji => "kana_to_romaji",
            QType::RomajiToKana => "romaji_to_kana",
            QType::KanjiToMeaning => "kanji_to_meaning",
            QType::KanjiToReading => "kanji_to_reading",
            QType::KanjiInWordReading => "kanji_in_word_reading",
            QType::MeaningToKanji => "meaning_to_kanji",
            QType::TermToMeaning => "term_to_meaning",
            QType::MeaningToTerm => "meaning_to_term",
            QType::TermToReading => "term_to_reading",
            QType::ClozeSentence => "cloze_sentence",
            QType::ParticleCloze => "particle_cloze",
            QType::Conjugation => "conjugation",
            QType::GrammarCloze => "grammar_cloze",
            QType::Listening => "listening",
            QType::MarkKnown => "mark_known",
            QType::UnmarkKnown => "unmark_known",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct KanjiComponent {
    pub glyph: String,
    pub name_id: String,
    #[serde(default)]
    pub reading_kana: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Card {
    pub guid: String,
    pub kind: Kind,
    pub term: String,
    pub reading_kana: String,
    pub reading_romaji: String,
    pub meaning_en: String,
    #[serde(default)]
    pub meaning_id: Option<String>,
    pub jlpt_source: String,
    pub jlpt_display: String,
    #[serde(default)]
    pub deck_order: Option<u32>,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub related_kotoba: Vec<String>,
    #[serde(default)]
    pub components: Vec<KanjiComponent>,
    #[serde(default)]
    pub source_name: Option<String>,
    #[serde(default)]
    pub source_ref: Option<String>,
    #[serde(default)]
    pub example_jp: Option<String>,
    #[serde(default)]
    pub example_id: Option<String>,
    #[serde(default)]
    pub mnemonic_id: Option<String>,
    #[serde(default)]
    pub note: Option<String>,
}

impl Card {
    pub fn display_meaning(&self) -> &str {
        if let Some(ref id) = self.meaning_id
            && !id.is_empty()
        {
            return id;
        }
        &self.meaning_en
    }

    pub fn is_kana_ambiguous_target(&self) -> bool {
        matches!(self.term.as_str(), "ぢ" | "づ" | "ヂ" | "ヅ")
    }

    pub fn kana_script_tag(&self) -> Option<&str> {
        self.tags
            .iter()
            .find(|t| *t == "hiragana" || *t == "katakana")
            .map(String::as_str)
    }

    pub fn kana_group_tag(&self) -> Option<&str> {
        self.tags
            .iter()
            .find(|t| *t == "basic" || *t == "dakuten" || *t == "yoon")
            .map(String::as_str)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReviewEvent {
    pub card_guid: String,
    pub ts: i64,
    pub correct: u8,
    pub qtype: String,
    #[serde(default)]
    pub hinted: u8,
    #[serde(default = "default_one")]
    pub srs_counted: u8,
    pub session_id: String,
}

fn default_one() -> u8 {
    1
}

/// Prefix of the `qtype` of an undo marker event (`void:<target_ts>`), v0.11.7.
pub const VOID_QTYPE_PREFIX: &str = "void:";

/// Builds the marker that neutralizes `target` without deleting it from the append-only log.
/// The marker's `ts` is strictly after the target so backup merge keeps both events.
pub fn void_marker_for(target: &ReviewEvent, now_ms: i64) -> ReviewEvent {
    ReviewEvent {
        card_guid: target.card_guid.clone(),
        ts: now_ms.max(target.ts.saturating_add(1)),
        correct: 0,
        qtype: format!("{VOID_QTYPE_PREFIX}{}", target.ts),
        hinted: 0,
        srs_counted: 0,
        session_id: target.session_id.clone(),
    }
}

pub fn is_void_marker(ev: &ReviewEvent) -> bool {
    ev.qtype.starts_with(VOID_QTYPE_PREFIX)
}

/// Returns the events that really count: void markers and the events they neutralize are removed.
/// A marker targets `(card_guid, target_ts, session_id)`; unparsable markers are dropped harmlessly.
pub fn effective_reviews(events: Vec<ReviewEvent>) -> Vec<ReviewEvent> {
    if !events.iter().any(is_void_marker) {
        return events;
    }
    let voided: std::collections::HashSet<(String, i64, String)> = events
        .iter()
        .filter(|e| is_void_marker(e))
        .filter_map(|e| {
            let ts = e.qtype[VOID_QTYPE_PREFIX.len()..].parse::<i64>().ok()?;
            Some((e.card_guid.clone(), ts, e.session_id.clone()))
        })
        .collect();
    events
        .into_iter()
        .filter(|e| {
            !is_void_marker(e)
                && !voided.contains(&(e.card_guid.clone(), e.ts, e.session_id.clone()))
        })
        .collect()
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CardState {
    pub stage: u8,
    pub last_ts: Option<i64>,
    pub due_at: Option<i64>,
    pub mastered: bool,
    pub is_new: bool,
    pub is_due: bool,
    pub is_leech: bool,
    pub total_reviews: u32,
    pub total_wrong: u32,
    #[serde(default)]
    pub stability_days: Option<f32>,
    #[serde(default)]
    pub difficulty: Option<f32>,
    #[serde(default)]
    pub retrievability_pct: Option<u8>,
}
