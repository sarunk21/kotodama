pub mod anki_csv;
pub mod backup;
pub mod card;
pub mod conjugation;
pub mod drill;
pub mod furigana;
pub mod grammar;
pub mod kanji;
pub mod pack;
pub mod particles;
pub mod prng;
pub mod romaji_ime;
pub mod srs;
pub mod stats;
pub mod streak;
pub mod update;

use card::{Card, CoreError};

const KANA_SEED_JSON: &str = include_str!("../../../content-src/seed/kana.json");

/// Loads the bundled 208-card Kana seed (104 hiragana + 104 katakana).
pub fn load_kana_seed() -> Result<Vec<Card>, CoreError> {
    let cards: Vec<Card> =
        serde_json::from_str(KANA_SEED_JSON).map_err(|e| CoreError::InvalidJson(e.to_string()))?;
    if cards.len() != 208 {
        return Err(CoreError::InvalidData(format!(
            "Expected 208 kana cards, got {}",
            cards.len()
        )));
    }
    Ok(cards)
}

/// Parses a static `content.json` bundle (Kana + Kanji + Kotoba, M2+).
pub fn parse_content_json(raw: &str) -> Result<Vec<Card>, CoreError> {
    serde_json::from_str(raw).map_err(|e| CoreError::InvalidJson(e.to_string()))
}
