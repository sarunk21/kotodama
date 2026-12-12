//! Private study pack: the user's own CSV replaces meanings and examples of built-in
//! words on this device and adds the words the app lacks. Nothing from it is bundled
//! or written to backups.

use crate::anki_csv::parse_anki_csv;
use crate::card::{Card, CoreError, Kind};
use serde::{Deserialize, Serialize};
use std::cmp::Reverse;
use std::collections::{BTreeMap, HashMap, HashSet};

/// `source_name` of the bundled word list.
const BUILTIN_SOURCE: &str = "OpenJLPT";
/// `source_name` of cards that exist only because of the pack.
pub const PACK_SOURCE: &str = "Paket pribadi";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PackEntry {
    pub level: String,
    pub term: String,
    pub reading: String,
    pub meaning: String,
    pub example_jp: Option<String>,
    pub example_id: Option<String>,
    pub note: Option<String>,
    /// The deck row as a card; absent in packs stored before deck-only words existed.
    #[serde(default)]
    pub card: Option<Card>,
}

/// The built-in cards as seen through a private pack.
#[derive(Debug, Default)]
pub struct PackView {
    pub cards: Vec<Card>,
    /// Built-in words the pack overlays.
    pub matched: usize,
    /// Words only the pack has, appended as cards.
    pub added: usize,
    /// Guids of deck rows already represented, so an imported copy would be a duplicate.
    pub shadowed: HashSet<String>,
}

/// Ignores spacing and pattern punctuation when comparing words.
fn key(text: &str) -> String {
    text.chars()
        .filter(|c| !c.is_whitespace() && !"〜～（）()、。・".contains(*c))
        .collect()
}

/// True when two meanings have a word of three letters or more in common.
fn share_word(a: &str, b: &str) -> bool {
    let words = |text: &str| -> HashSet<String> {
        text.to_lowercase()
            .split(|c: char| !c.is_alphabetic())
            .filter(|w| w.len() > 2)
            .map(str::to_string)
            .collect()
    };
    !words(a).is_disjoint(&words(b))
}

/// Reads one level file (`"N5"` to `"N1"`) in the Anki CSV format of `parse_anki_csv`.
pub fn parse_pack_csv(input: &str) -> Result<(String, Vec<PackEntry>), CoreError> {
    let cards = parse_anki_csv(input, "pack")?.cards;
    let Some(level) = cards.first().map(|c| c.jlpt_display.clone()) else {
        return Err(CoreError::InvalidData(
            "Tidak ada kata N5 sampai N1 yang bisa dibaca.".to_string(),
        ));
    };
    let entries = cards
        .into_iter()
        .map(|mut c| {
            c.source_name = Some(PACK_SOURCE.to_string());
            let card = Some(c.clone());
            let has_pair = c.example_jp.is_some() && c.example_id.is_some();
            PackEntry {
                level: level.clone(),
                term: key(&c.term),
                reading: key(&c.reading_kana),
                meaning: c.meaning_id.unwrap_or_default(),
                example_jp: c.example_jp.filter(|_| has_pair),
                example_id: c.example_id.filter(|_| has_pair),
                note: c.note,
                card,
            }
        })
        .collect();
    Ok((level, entries))
}

/// Lays pack data over the matching built-in words and appends the words only the pack
/// has. With `deck_only`, built-in words missing from the pack are left out for the
/// levels the pack covers. Guids never change, so progress stays.
pub fn apply_private_pack(content: &[Card], pack: &[PackEntry], deck_only: bool) -> PackView {
    let mut by_term: HashMap<&str, Vec<usize>> = HashMap::new();
    for (i, e) in pack.iter().enumerate() {
        by_term.entry(e.term.as_str()).or_default().push(i);
    }
    let levels: HashSet<&str> = pack.iter().map(|e| e.level.as_str()).collect();
    let mut used = vec![false; pack.len()];
    let mut view = PackView::default();
    for card in content {
        let mut card = card.clone();
        if card.kind != Kind::Kotoba || card.source_name.as_deref() != Some(BUILTIN_SOURCE) {
            view.cards.push(card);
            continue;
        }
        let (term, reading) = (key(&card.term), key(&card.reading_kana));
        let mut hits: Vec<usize> = by_term
            .get(term.as_str())
            .into_iter()
            .flatten()
            .copied()
            // A word written in kana only matches whatever reading the pack gives it.
            .filter(|&i| term == reading || pack[i].reading == reading)
            .collect();
        // Decks often spell in kana what the list writes in kanji. Reading alone would
        // also catch homophones, so the meanings have to agree.
        if term != reading {
            hits.extend(
                by_term
                    .get(reading.as_str())
                    .into_iter()
                    .flatten()
                    .filter(|&&i| {
                        pack[i].reading == reading
                            && share_word(&pack[i].meaning, card.display_meaning())
                    }),
            );
        }
        // Own level first, then entries that bring an example; file order otherwise.
        hits.sort_by_key(|&i| {
            (
                pack[i].level != card.jlpt_display,
                pack[i].example_jp.is_none(),
            )
        });
        let Some(&best) = hits.first() else {
            if !(deck_only && levels.contains(card.jlpt_display.as_str())) {
                view.cards.push(card);
            }
            continue;
        };
        view.matched += 1;
        // The word joins the deck's lesson, so a lesson lists every word it teaches.
        if let Some(lesson) = pack[best]
            .card
            .as_ref()
            .and_then(|row| row.tags.iter().find(|t| t.starts_with("Pelajaran ")))
        {
            card.tags.push(lesson.clone());
        }
        card.meaning_id = Some(pack[best].meaning.clone());
        if let Some(&i) = hits.iter().find(|&&i| pack[i].example_jp.is_some()) {
            card.example_jp = pack[i].example_jp.clone();
            card.example_id = pack[i].example_id.clone();
        }
        if card.note.is_none() {
            card.note = pack[best].note.clone();
        }
        for i in hits {
            used[i] = true;
            if let Some(row) = &pack[i].card {
                view.shadowed.insert(row.guid.clone());
            }
        }
        view.cards.push(card);
    }

    // The same word can sit in two lessons or both level files; it becomes one card.
    let mut rest: Vec<usize> = (0..pack.len()).filter(|&i| !used[i]).collect();
    rest.sort_by_key(|&i| Reverse(pack[i].level.as_str()));
    let mut order: Vec<(&str, &str)> = Vec::new();
    let mut words: BTreeMap<(&str, &str), Card> = BTreeMap::new();
    for i in rest {
        let entry = &pack[i];
        let Some(row) = &entry.card else {
            continue;
        };
        let word = (entry.term.as_str(), entry.reading.as_str());
        let Some(first) = words.get_mut(&word) else {
            order.push(word);
            words.insert(word, row.clone());
            continue;
        };
        if first.guid != row.guid {
            view.shadowed.insert(row.guid.clone());
        }
        let meaning = first.meaning_id.get_or_insert_default();
        if !meaning.contains(&entry.meaning) {
            meaning.push_str("; ");
            meaning.push_str(&entry.meaning);
        }
    }
    view.added = order.len();
    view.cards
        .extend(order.iter().filter_map(|word| words.remove(word)));
    view
}
