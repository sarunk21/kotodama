//! Private study pack: the user's own CSV replaces meanings and examples of built-in
//! words on this device. Nothing from it is bundled or written to backups.

use crate::anki_csv::parse_anki_csv;
use crate::card::{Card, CoreError, Kind};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// `source_name` of the bundled word list.
const BUILTIN_SOURCE: &str = "OpenJLPT";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PackEntry {
    pub level: String,
    pub term: String,
    pub reading: String,
    pub meaning: String,
    pub example_jp: Option<String>,
    pub example_id: Option<String>,
    pub note: Option<String>,
}

/// Ignores spacing and pattern punctuation when comparing words.
fn key(text: &str) -> String {
    text.chars()
        .filter(|c| !c.is_whitespace() && !"〜～（）()、。・".contains(*c))
        .collect()
}

/// Reads one level file (`"N5"` or `"N4"`) in the Anki CSV format of `parse_anki_csv`.
pub fn parse_pack_csv(input: &str) -> Result<(String, Vec<PackEntry>), CoreError> {
    let cards = parse_anki_csv(input, "pack")?.cards;
    let Some(level) = cards.first().map(|c| c.jlpt_display.clone()) else {
        return Err(CoreError::InvalidData(
            "Tidak ada kata N5 atau N4 yang bisa dibaca.".to_string(),
        ));
    };
    let entries = cards
        .into_iter()
        .map(|c| {
            let has_pair = c.example_jp.is_some() && c.example_id.is_some();
            PackEntry {
                level: level.clone(),
                term: key(&c.term),
                reading: key(&c.reading_kana),
                meaning: c.meaning_id.unwrap_or_default(),
                example_jp: c.example_jp.filter(|_| has_pair),
                example_id: c.example_id.filter(|_| has_pair),
                note: c.note,
            }
        })
        .collect();
    Ok((level, entries))
}

/// Returns the cards with pack data laid over the matching built-in words, plus how many cards matched. Guids never change, so progress stays.
pub fn apply_private_pack(content: &[Card], pack: &[PackEntry]) -> (Vec<Card>, usize) {
    let mut by_term: HashMap<&str, Vec<&PackEntry>> = HashMap::new();
    for e in pack {
        by_term.entry(e.term.as_str()).or_default().push(e);
    }
    let mut matched = 0;
    let cards = content
        .iter()
        .map(|card| {
            let mut card = card.clone();
            if card.kind != Kind::Kotoba || card.source_name.as_deref() != Some(BUILTIN_SOURCE) {
                return card;
            }
            let (term, reading) = (key(&card.term), key(&card.reading_kana));
            let mut hits: Vec<&PackEntry> = by_term
                .get(term.as_str())
                .into_iter()
                .flatten()
                .copied()
                // A word written in kana only matches whatever reading the pack gives it.
                .filter(|e| term == reading || e.reading == reading)
                .collect();
            // Own level first, then entries that bring an example; file order otherwise.
            hits.sort_by_key(|e| (e.level != card.jlpt_display, e.example_jp.is_none()));
            let Some(best) = hits.first() else {
                return card;
            };
            matched += 1;
            card.meaning_id = Some(best.meaning.clone());
            if let Some(with_example) = hits.iter().find(|e| e.example_jp.is_some()) {
                card.example_jp = with_example.example_jp.clone();
                card.example_id = with_example.example_id.clone();
            }
            if card.note.is_none() {
                card.note = best.note.clone();
            }
            card
        })
        .collect();
    (cards, matched)
}
