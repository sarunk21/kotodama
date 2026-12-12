//! Facts shown on a kanji card, all derived from the bundled content.

use crate::card::{Card, KanjiComponent, Kind};
use crate::drill::{kanji_radical, kanji_strokes};

/// Display form of a reading list: ま.つ becomes ま(つ). Any other dot is left alone.
pub fn okurigana(reading: &str) -> String {
    let kana = |s: &str| !s.is_empty() && s.chars().all(|c| ('\u{3040}'..='\u{30ff}').contains(&c));
    let one = |r: &str| match r.split_once('.') {
        Some((stem, tail)) if !stem.is_empty() => {
            let (tail, rest) = match tail.find(" · ") {
                Some(i) => tail.split_at(i),
                None => (tail, ""),
            };
            // A trailing hyphen marks a prefix form (は.れ-) and stays outside the brackets.
            let (tail, dash) = tail.strip_suffix('-').map_or((tail, ""), |t| (t, "-"));
            if kana(tail) {
                format!("{stem}({tail}){dash}{rest}")
            } else {
                r.to_string()
            }
        }
        _ => r.to_string(),
    };
    reading.split('、').map(one).collect::<Vec<_>>().join("、")
}

/// Kun and on readings from the content note.
pub fn readings(card: &Card) -> (String, String) {
    let part = |prefix: &str| {
        card.note
            .as_deref()
            .unwrap_or_default()
            .split(" · ")
            .find_map(|s| s.strip_prefix(prefix))
            .map(okurigana)
            .unwrap_or_default()
    };
    (part("Kunyomi: "), part("Onyomi: "))
}

pub fn strokes_and_radical(card: &Card) -> Option<(i32, &str)> {
    kanji_strokes(card).zip(kanji_radical(card))
}

/// The one component `other` has instead of one of `card`'s; `None` when they differ more.
pub fn differing_component<'a>(card: &Card, other: &'a Card) -> Option<&'a KanjiComponent> {
    if card.components.len() != other.components.len() {
        return None;
    }
    let mut extra = other
        .components
        .iter()
        .filter(|o| card.components.iter().all(|c| c.glyph != o.glyph));
    extra.next().filter(|_| extra.next().is_none())
}

/// Whether `other` is built almost like `card`. Simple kanji are skipped: sharing one or two
/// primitive strokes (万 and 下) does not make them look alike.
pub fn looks_like(card: &Card, other: &Card) -> bool {
    if card.kind != Kind::Kanji
        || other.kind != Kind::Kanji
        || card.guid == other.guid
        || card.components.len() < 3
        || differing_component(card, other).is_none()
    {
        return false;
    }
    kanji_strokes(card)
        .zip(kanji_strokes(other))
        .is_some_and(|(a, b)| a >= 6 && a.abs_diff(b) <= 2)
}

/// The closest kanji in `cards` that looks like `card`.
pub fn look_alike<'a>(card: &Card, cards: &'a [Card]) -> Option<&'a Card> {
    let strokes = kanji_strokes(card)?;
    cards
        .iter()
        .filter(|c| looks_like(card, c))
        .min_by_key(|c| (kanji_strokes(c).map(|n| n.abs_diff(strokes)), c.deck_order))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kanji(term: &str, strokes: u32, parts: &[&str]) -> Card {
        let components: Vec<_> = parts
            .iter()
            .map(|g| serde_json::json!({"glyph": g, "name_id": g, "reading_kana": ""}))
            .collect();
        serde_json::from_value(serde_json::json!({
            "guid": format!("kotodama:kanji:{term}"),
            "kind": "kanji",
            "term": term,
            "reading_kana": "",
            "reading_romaji": "",
            "meaning_en": "",
            "jlpt_source": "N4",
            "jlpt_display": "N4",
            "tags": [format!("strokes:{strokes}"), "radical:彳"],
            "components": components,
            "note": "Onyomi: タイ · Kunyomi: ま.つ、-ま.ち · Radikal: 彳 · 9 goresan",
        }))
        .expect("test card")
    }

    #[test]
    fn readings_and_look_alike() {
        let wait = kanji("待", 9, &["寸", "土", "彳"]);
        let hold = kanji("持", 9, &["寸", "土", "扌"]);
        let ten_thousand = kanji("万", 3, &["一", "丿", "勹"]);
        let cards = [wait.clone(), ten_thousand.clone(), hold.clone()];

        assert_eq!(readings(&wait), ("ま(つ)、-ま(ち)".into(), "タイ".into()));
        assert_eq!(okurigana("いつ、いつ.つ · ゴ"), "いつ、いつ(つ) · ゴ");
        assert_eq!(okurigana("あ.う · ゴウ"), "あ(う) · ゴウ");
        assert_eq!(
            okurigana("は(れる)、は.れ- · セイ"),
            "は(れる)、は(れ)- · セイ"
        );
        assert_eq!(okurigana("St. Petersburg, dll."), "St. Petersburg, dll.");
        assert_eq!(
            look_alike(&wait, &cards).map(|c| c.term.as_str()),
            Some("持")
        );
        assert_eq!(
            differing_component(&wait, &hold).map(|c| c.glyph.as_str()),
            Some("扌")
        );
        assert!(look_alike(&ten_thousand, &cards).is_none());
    }
}
