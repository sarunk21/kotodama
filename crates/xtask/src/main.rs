use kotodama_core::card::{Card, KanjiComponent, Kind};
use serde::Deserialize;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::fs;
use std::path::Path;

#[derive(Deserialize)]
struct KanjiDeckOrder {
    n5: Vec<String>,
    n4: Vec<String>,
}

#[derive(Deserialize)]
struct OpenJlptKanji {
    character: String,
    level: String,
    strokes: u32,
    #[serde(default)]
    radical: Option<String>,
    #[serde(default)]
    onyomi: Vec<String>,
    #[serde(default)]
    kunyomi: Vec<String>,
    #[serde(default)]
    meanings: Vec<String>,
}

#[derive(Deserialize)]
struct OpenJlptExample {
    ja: String,
    #[serde(default)]
    furigana: Option<String>,
}

#[derive(Deserialize)]
struct SeedExample {
    /// Upstream sentence the translation was written for.
    ja: String,
    id: String,
    /// Own sentence (furigana markup) that replaces the upstream one.
    #[serde(default)]
    jp: Option<String>,
}

#[derive(Deserialize)]
struct OpenJlptVocab {
    id: String,
    word: String,
    reading: String,
    #[serde(default)]
    romaji: String,
    #[serde(default)]
    meanings: Vec<String>,
    level: String,
    #[serde(default)]
    jmdict_id: Option<u64>,
    #[serde(default)]
    examples: Vec<OpenJlptExample>,
}

fn fnv1a_64_hex(bytes: &[u8]) -> String {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for &b in bytes {
        hash ^= b as u64;
        hash = hash.wrapping_mul(0x0100_0000_01b3);
    }
    format!("{hash:016x}")
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().collect();
    let cmd = args.get(1).map(String::as_str).unwrap_or("build-content");
    if cmd != "build-content" {
        return Err(format!("Unknown xtask command: {cmd}. Use `build-content`.").into());
    }
    build_content()
}

fn build_content() -> Result<(), Box<dyn std::error::Error>> {
    // 1. Load 208 Kana seed cards
    let kana_json = fs::read_to_string("content-src/seed/kana.json")?;
    let kana_cards: Vec<Card> = serde_json::from_str(&kana_json)?;
    if kana_cards.len() != 208 {
        return Err(format!("Expected 208 kana cards, got {}", kana_cards.len()).into());
    }

    // 2. Load physical card Kanji deck order (D-018)
    let deck_json = fs::read_to_string("content-src/seed/kanji-deck-order.json")?;
    let deck: KanjiDeckOrder = serde_json::from_str(&deck_json)?;

    // 3. Load OpenJLPT kanji metadata across N5..N1 so 100% of deck-order kanji resolve
    let mut open_kanji: HashMap<String, OpenJlptKanji> = HashMap::new();
    for lv in ["n5", "n4", "n3", "n2", "n1"] {
        let path = format!("content-src/openjlpt/kanji_{lv}.json");
        let raw = fs::read_to_string(&path)?;
        let list: Vec<OpenJlptKanji> = serde_json::from_str(&raw)?;
        for item in list {
            open_kanji.entry(item.character.clone()).or_insert(item);
        }
    }

    // 3b. Load optional curated Indonesian meanings (Q-01 updated)
    let id_meanings: HashMap<String, String> =
        if let Ok(raw_id) = fs::read_to_string("content-src/seed/id-meanings.json") {
            serde_json::from_str(&raw_id)?
        } else {
            HashMap::new()
        };

    // 3c. Load curated Kanji components (KRADFILE-u CC BY-SA 4.0, Indonesian labels, v0.6.0)
    let kanji_components: HashMap<String, Vec<KanjiComponent>> =
        if let Ok(raw_comp) = fs::read_to_string("content-src/seed/kanji-components.json") {
            serde_json::from_str(&raw_comp)?
        } else {
            HashMap::new()
        };

    // 3d. Load offline Indonesian component-based Kanji mnemonics (v0.9.1)
    let kanji_mnemonics: HashMap<String, String> =
        if let Ok(raw_mn) = fs::read_to_string("content-src/seed/kanji-mnemonics.json") {
            serde_json::from_str(&raw_mn)?
        } else {
            HashMap::new()
        };

    // 3e. Indonesian translations of the example sentences, keyed by card GUID
    let example_seed: HashMap<String, SeedExample> =
        serde_json::from_str(&fs::read_to_string("content-src/seed/example-id.json")?)?;

    // 4. Load OpenJLPT N5 + N4 vocabulary (Q-01, Q-05, Q-07)
    let mut kotoba_cards: Vec<Card> = Vec::new();
    let mut seen_kotoba_guids: HashSet<String> = HashSet::new();
    let mut vocab_skipped = 0_usize;

    for (lv_file, lv_label) in [("vocab_n5.json", "N5"), ("vocab_n4.json", "N4")] {
        let path = format!("content-src/openjlpt/{lv_file}");
        let raw = fs::read_to_string(&path)?;
        let list: Vec<OpenJlptVocab> = serde_json::from_str(&raw)?;
        for v in list {
            let term = v.word.trim().to_string();
            let reading = v.reading.trim().to_string();
            let meaning_en = v
                .meanings
                .iter()
                .map(|m| m.trim())
                .filter(|m| !m.is_empty())
                .take(3)
                .collect::<Vec<_>>()
                .join(", ");
            if term.is_empty() || reading.is_empty() || meaning_en.is_empty() {
                vocab_skipped += 1;
                continue;
            }
            let base_guid = match v.jmdict_id {
                Some(jid) => format!("kotodama:kotoba:jmdict:{jid}"),
                None => format!("kotodama:kotoba:openjlpt:{}", v.id),
            };
            let guid = if seen_kotoba_guids.contains(&base_guid) {
                let alt = format!("kotodama:kotoba:openjlpt:{}", v.id);
                if seen_kotoba_guids.contains(&alt) {
                    vocab_skipped += 1;
                    continue;
                }
                alt
            } else {
                base_guid
            };
            seen_kotoba_guids.insert(guid.clone());

            let (example_jp, example_id) = match v.examples.first() {
                None => (None, None),
                Some(e) => {
                    let seed = example_seed
                        .get(&guid)
                        .filter(|s| s.ja == e.ja && !s.id.trim().is_empty())
                        .ok_or_else(|| format!("No current example translation for {guid}"))?;
                    let jp = seed.jp.as_deref().unwrap_or_else(|| {
                        e.furigana
                            .as_deref()
                            .filter(|s| !s.trim().is_empty())
                            .unwrap_or(&e.ja)
                    });
                    (Some(jp.to_string()), Some(seed.id.clone()))
                }
            };

            let jlpt = if v.level.is_empty() {
                lv_label.to_string()
            } else {
                v.level.clone()
            };

            let meaning_id = id_meanings.get(&guid).cloned();
            kotoba_cards.push(Card {
                guid,
                kind: Kind::Kotoba,
                term,
                reading_kana: reading,
                reading_romaji: v.romaji.trim().to_string(),
                meaning_en,
                meaning_id,
                jlpt_source: jlpt.clone(),
                jlpt_display: jlpt.clone(),
                deck_order: None,
                tags: vec![jlpt, "OpenJLPT".to_string()],
                related_kotoba: Vec::new(),
                components: Vec::new(),
                source_name: Some("OpenJLPT".to_string()),
                source_ref: Some(v.id),
                example_jp,
                example_id,
                mnemonic_id: None,
                note: None,
            });
        }
    }

    // 5. Build 307 unique Kanji cards in exact physical card order (D-018)
    // and deterministically link up to 3 related_kotoba per kanji (D-017).
    let mut kanji_cards: Vec<Card> = Vec::new();
    let mut seen_kanji: HashSet<String> = HashSet::new();
    let mut order_idx: u32 = 0;

    let ordered_entries: Vec<(&str, &str)> = deck
        .n5
        .iter()
        .map(|s| (s.as_str(), "N5"))
        .chain(deck.n4.iter().map(|s| (s.as_str(), "N4")))
        .collect();

    // Track duplicate physical card positions (e.g. 朝 #104 & #308, 夜 #99 & #309, 夕 #97 & #310)
    let mut dup_indices: HashMap<&str, Vec<usize>> = HashMap::new();
    let mut first_seen: HashSet<&str> = HashSet::new();
    for (idx0, &(ch, _)) in ordered_entries.iter().enumerate() {
        let physical_num = idx0 + 1;
        if !first_seen.insert(ch) {
            dup_indices.entry(ch).or_default().push(physical_num);
        }
    }

    let mut kanji_with_related = 0_usize;

    for (ch, display_lv) in ordered_entries {
        if !seen_kanji.insert(ch.to_string()) {
            continue; // Preserve first-occurrence index for 朝/夜/夕 repeats
        }
        order_idx += 1;
        let meta = open_kanji
            .get(ch)
            .ok_or_else(|| format!("Kanji `{ch}` (#{order_idx}) missing from OpenJLPT"))?;

        let meaning_en = meta
            .meanings
            .iter()
            .map(|m| m.trim())
            .filter(|m| !m.is_empty())
            .take(3)
            .collect::<Vec<_>>()
            .join(", ");

        let on_str = meta
            .onyomi
            .iter()
            .take(3)
            .cloned()
            .collect::<Vec<_>>()
            .join("、");
        let kun_str = meta
            .kunyomi
            .iter()
            .take(3)
            .cloned()
            .collect::<Vec<_>>()
            .join("、");

        let reading_kana = match (kun_str.is_empty(), on_str.is_empty()) {
            (false, false) => format!("{kun_str} · {on_str}"),
            (false, true) => kun_str.clone(),
            (true, false) => on_str.clone(),
            (true, true) => ch.to_string(),
        };

        let rad = meta.radical.clone().unwrap_or_else(|| ch.to_string());
        let reading_romaji = format!("{} goresan · Radikal {}", meta.strokes, rad);

        let mut note_parts = Vec::new();
        if !on_str.is_empty() {
            note_parts.push(format!("Onyomi: {on_str}"));
        }
        if !kun_str.is_empty() {
            note_parts.push(format!("Kunyomi: {kun_str}"));
        }
        note_parts.push(format!("Radikal: {rad} · {} goresan", meta.strokes));
        if let Some(dups) = dup_indices.get(ch) {
            let dup_str = dups
                .iter()
                .map(|n| format!("#{n}"))
                .collect::<Vec<_>>()
                .join(", ");
            note_parts.push(format!(
                "Kartu fisik #{order_idx} ({display_lv}; juga tercetak di indeks N4 {dup_str})"
            ));
        } else {
            note_parts.push(format!("Kartu fisik #{order_idx} ({display_lv})"));
        }
        let note = Some(note_parts.join(" · "));

        // Deterministic related_kotoba linking (D-017): up to 3 words containing this kanji,
        // preferring same JLPT level, then shorter compound words, then GUID order.
        let mut candidates: Vec<(u8, usize, &str)> = kotoba_cards
            .iter()
            .filter(|k| k.term.contains(ch) && k.term != ch)
            .map(|k| {
                let lv_rank = if k.jlpt_display == display_lv { 0 } else { 1 };
                (lv_rank, k.term.chars().count(), k.guid.as_str())
            })
            .collect();
        if candidates.is_empty() {
            candidates = kotoba_cards
                .iter()
                .filter(|k| k.term.contains(ch))
                .map(|k| {
                    let lv_rank = if k.jlpt_display == display_lv { 0 } else { 1 };
                    (lv_rank, k.term.chars().count(), k.guid.as_str())
                })
                .collect();
        }
        candidates.sort();
        let related_kotoba: Vec<String> = candidates
            .into_iter()
            .take(3)
            .map(|(_, _, g)| g.to_string())
            .collect();
        if !related_kotoba.is_empty() {
            kanji_with_related += 1;
        }

        let tags = vec![
            display_lv.to_string(),
            format!("strokes:{}", meta.strokes),
            format!("radical:{rad}"),
        ];

        let kanji_guid = format!("kotodama:kanji:{ch}");
        let meaning_id = id_meanings.get(&kanji_guid).cloned();
        let components = kanji_components.get(ch).cloned().unwrap_or_default();
        let mnemonic_id = kanji_mnemonics
            .get(ch)
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty());
        if mnemonic_id.is_none() {
            return Err(format!("Kanji `{ch}` (#{order_idx}) missing offline mnemonic_id").into());
        }
        kanji_cards.push(Card {
            guid: kanji_guid,
            kind: Kind::Kanji,
            term: ch.to_string(),
            reading_kana,
            reading_romaji,
            meaning_en,
            meaning_id,
            jlpt_source: meta.level.clone(),
            jlpt_display: display_lv.to_string(),
            deck_order: Some(order_idx),
            tags,
            related_kotoba,
            components,
            source_name: Some("OpenJLPT".to_string()),
            source_ref: Some(format!("card:{order_idx}")),
            example_jp: None,
            example_id: None,
            mnemonic_id,
            note,
        });
    }

    // 6. Combine and validate invariants (CP2.2)
    let mut all_cards: Vec<Card> =
        Vec::with_capacity(kana_cards.len() + kanji_cards.len() + kotoba_cards.len());
    all_cards.extend(kana_cards);
    all_cards.extend(kanji_cards);
    all_cards.extend(kotoba_cards);

    let mut guid_set: HashSet<&str> = HashSet::with_capacity(all_cards.len());
    for c in &all_cards {
        if !guid_set.insert(c.guid.as_str()) {
            return Err(format!("Duplicate GUID detected: {}", c.guid).into());
        }
        if c.term.trim().is_empty()
            || c.reading_kana.trim().is_empty()
            || c.display_meaning().trim().is_empty()
        {
            return Err(format!("Invalid empty field on card: {}", c.guid).into());
        }
    }

    // 7. Write deterministic compact JSON bundle
    let out_path = Path::new("crates/app/assets/content.json");
    let json_bytes = serde_json::to_vec(&all_cards)?;
    let hash_hex = fnv1a_64_hex(&json_bytes);
    fs::write(out_path, &json_bytes)?;

    // 8. Write content.report.md (CP2.3)
    let mut by_kind_level: BTreeMap<(String, String), usize> = BTreeMap::new();
    for c in &all_cards {
        let k = match c.kind {
            Kind::Kana => "kana",
            Kind::Kanji => "kanji",
            Kind::Kotoba => "kotoba",
        };
        *by_kind_level
            .entry((k.to_string(), c.jlpt_display.clone()))
            .or_insert(0) += 1;
    }

    let mut report = String::from("# Content Build Report (`content.json`)\n\n");
    report.push_str(&format!("- **Total kartu:** {}\n", all_cards.len()));
    report.push_str(&format!(
        "- **Ukuran `content.json`:** {} byte\n",
        json_bytes.len()
    ));
    report.push_str(&format!(
        "- **Hash deterministik (FNV-1a 64):** `{hash_hex}`\n"
    ));
    report.push_str(&format!(
        "- **Kanji dengan `related_kotoba` (D-017):** {kanji_with_related}/307\n"
    ));
    report.push_str(&format!(
        "- **Vocab dilewati (duplikat/kosong):** {vocab_skipped}\n\n"
    ));
    report.push_str("| Kind | Level | Jumlah |\n| --- | --- | ---: |\n");
    for ((k, lv), cnt) in &by_kind_level {
        report.push_str(&format!("| {k} | {lv} | {cnt} |\n"));
    }
    fs::write("content-src/content.report.md", &report)?;

    println!(
        "CONTENT_OK total={} bytes={} hash={} kanji_related={}/307",
        all_cards.len(),
        json_bytes.len(),
        hash_hex,
        kanji_with_related
    );
    Ok(())
}
