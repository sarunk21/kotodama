//! Pure RFC 4180 Anki CSV parser & CSV exporter (CSV-IMPORT.md).

use crate::card::{Card, CoreError, Kind};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CsvImportPreview {
    pub total_rows: usize,
    pub unique_cards: usize,
    pub merged_duplicates: usize,
    pub lessons_count: usize,
    pub errors: Vec<String>,
    pub cards: Vec<Card>,
}

/// The JLPT level named in a tag such as `NTJ::N3::L102_conj`; N5 when none is named.
fn level_from_tags(tags: &str) -> &'static str {
    let parts: Vec<&str> = tags
        .split(|c: char| c.is_whitespace() || c == ':' || c == '_')
        .collect();
    ["N1", "N2", "N3", "N4"]
        .into_iter()
        .find(|lv| parts.contains(lv))
        .unwrap_or("N5")
}

/// Parses an Anki CSV export (such as `NTJ_N5_anki_id.csv`) strictly following RFC 4180
/// and `docs/CSV-IMPORT.md` §3–§6.
pub fn parse_anki_csv(input: &str, source_name: &str) -> Result<CsvImportPreview, CoreError> {
    if input.len() > 5 * 1024 * 1024 {
        return Err(CoreError::InvalidData(
            "Berkas terlalu besar (maksimal 5 MB).".to_string(),
        ));
    }

    // Strip UTF-8 BOM if present
    let text = input.strip_prefix('\u{FEFF}').unwrap_or(input);

    // Read leading `#` Anki directives line-by-line
    let mut offset = 0_usize;
    let mut col_front: usize = 0;
    let mut col_back: usize = 1;
    let mut col_tags: usize = 2;
    let mut col_deck: usize = 3;
    let mut col_guid: usize = 4;

    while offset < text.len() {
        let rest = &text[offset..];
        if !rest.starts_with('#') {
            break;
        }
        let line_end = rest
            .find('\n')
            .map(|i| offset + i + 1)
            .unwrap_or(text.len());
        let line = text[offset..line_end].trim_end_matches(&['\r', '\n'][..]);
        if let Some(cols_str) = line.strip_prefix("#columns:") {
            for (idx, col) in cols_str.split(',').enumerate() {
                match col.trim().to_ascii_lowercase().as_str() {
                    "front" => col_front = idx,
                    "back" => col_back = idx,
                    "tags" => col_tags = idx,
                    "deck" => col_deck = idx,
                    "guid" => col_guid = idx,
                    _ => {}
                }
            }
        } else if let Some(v) = line.strip_prefix("#tags column:")
            && let Ok(n) = v.trim().parse::<usize>()
            && n >= 1
        {
            col_tags = n - 1;
        } else if let Some(v) = line.strip_prefix("#deck column:")
            && let Ok(n) = v.trim().parse::<usize>()
            && n >= 1
        {
            col_deck = n - 1;
        } else if let Some(v) = line.strip_prefix("#guid column:")
            && let Ok(n) = v.trim().parse::<usize>()
            && n >= 1
        {
            col_guid = n - 1;
        }
        offset = line_end;
    }

    let rows = parse_rfc4180(&text[offset..])?;
    if rows.len() > 10_000 {
        return Err(CoreError::InvalidData(
            "Jumlah baris melebihi batas aman 10.000 baris.".to_string(),
        ));
    }

    let mut errors: Vec<String> = Vec::new();
    let mut seen_guids: HashSet<String> = HashSet::new();
    let mut lessons: HashSet<String> = HashSet::new();
    let mut term_meaning_index: HashMap<(String, String), usize> = HashMap::new();
    let mut cards: Vec<Card> = Vec::new();
    let mut merged_duplicates = 0_usize;
    let mut total_rows = 0_usize;

    for (row_idx, row) in rows.iter().enumerate() {
        // Skip blank trailing lines
        if row.iter().all(|c| c.trim().is_empty()) {
            continue;
        }
        total_rows += 1;
        let line_no = row_idx + 1;

        if row.len() < 5 {
            errors.push(format!(
                "Baris {line_no}: jumlah kolom {} (harus 5).",
                row.len()
            ));
            continue;
        }

        let front_html = &row[col_front];
        let back_html = &row[col_back];
        let tags_raw = row[col_tags].trim();
        let deck_raw = row[col_deck].trim();
        let guid_raw = row[col_guid].trim();

        if guid_raw.is_empty() {
            errors.push(format!("Baris {line_no}: GUID kosong."));
            continue;
        }
        if !seen_guids.insert(guid_raw.to_string()) {
            errors.push(format!("Baris {line_no}: GUID duplikat '{guid_raw}'."));
            continue;
        }

        if has_forbidden_html(front_html) || has_forbidden_html(back_html) {
            errors.push(format!("Baris {line_no}: mengandung tag HTML terlarang."));
            continue;
        }

        if !deck_raw.is_empty() {
            lessons.insert(deck_raw.to_string());
        }

        // Parse Front divs
        let front_divs = extract_top_level_divs(front_html);
        if front_divs.is_empty() {
            errors.push(format!("Baris {line_no}: kolom Front kosong."));
            continue;
        }

        let (term, ruby_reading) = extract_term_and_ruby(&front_divs[0]);
        let reading_romaji = if front_divs.len() >= 2 {
            normalize_spaces(&strip_tags_keep_text(
                front_divs.last().unwrap_or(&String::new()),
            ))
        } else {
            String::new()
        };

        let reading_kana = if !ruby_reading.is_empty() {
            ruby_reading
        } else if front_divs.len() >= 3 {
            normalize_spaces(&strip_tags_keep_text(&front_divs[1]))
        } else {
            term.clone()
        };

        // Parse Back divs
        let back_divs = extract_top_level_divs(back_html);
        if back_divs.is_empty() {
            errors.push(format!("Baris {line_no}: kolom Back kosong."));
            continue;
        }

        let meaning_id = normalize_spaces(&strip_tags_keep_text(&back_divs[0]));
        let (example_jp, example_id, note) = parse_back_extras(&back_divs);

        if term.is_empty() || reading_kana.is_empty() || meaning_id.is_empty() {
            errors.push(format!("Baris {line_no}: term, bacaan, atau arti kosong."));
            continue;
        }

        let mut tags: Vec<String> = tags_raw.split_whitespace().map(str::to_string).collect();
        if !deck_raw.is_empty()
            && let Some(lesson_part) = deck_raw.rsplit("::").next()
            && !lesson_part.trim().is_empty()
        {
            tags.push(lesson_part.trim().to_string());
        }

        let jlpt = level_from_tags(tags_raw).to_string();
        let merge_key = (term.clone(), meaning_id.clone());

        if let Some(&existing_idx) = term_meaning_index.get(&merge_key) {
            merged_duplicates += 1;
            let existing = &mut cards[existing_idx];
            for t in tags {
                if !existing.tags.contains(&t) {
                    existing.tags.push(t);
                }
            }
            if existing.example_jp.is_none() && example_jp.is_some() {
                existing.example_jp = example_jp;
                existing.example_id = example_id;
            }
            if existing.note.is_none() && note.is_some() {
                existing.note = note;
            }
            continue;
        }

        let card_guid = format!("kotodama:kotoba:{guid_raw}");
        term_meaning_index.insert(merge_key, cards.len());
        cards.push(Card {
            guid: card_guid,
            kind: Kind::Kotoba,
            term,
            reading_kana,
            reading_romaji,
            meaning_en: String::new(),
            meaning_id: Some(meaning_id),
            jlpt_source: jlpt.clone(),
            jlpt_display: jlpt,
            deck_order: None,
            tags,
            related_kotoba: Vec::new(),
            components: Vec::new(),
            source_name: Some(source_name.to_string()),
            source_ref: Some(guid_raw.to_string()),
            example_jp,
            example_id,
            mnemonic_id: None,
            note,
        });
    }

    Ok(CsvImportPreview {
        total_rows,
        unique_cards: cards.len(),
        merged_duplicates,
        lessons_count: lessons.len(),
        errors,
        cards,
    })
}

/// Exports cards to a clean RFC 4180 CSV file.
pub fn export_cards_csv(cards: &[Card]) -> String {
    let mut out = String::from(
        "GUID,Kind,Term,ReadingKana,ReadingRomaji,Meaning,JLPT,Source,ExampleJP,ExampleID,Note,Tags\n",
    );
    for c in cards {
        let fields = [
            c.guid.as_str(),
            match c.kind {
                Kind::Kana => "kana",
                Kind::Kanji => "kanji",
                Kind::Kotoba => "kotoba",
            },
            c.term.as_str(),
            c.reading_kana.as_str(),
            c.reading_romaji.as_str(),
            c.display_meaning(),
            c.jlpt_display.as_str(),
            c.source_name.as_deref().unwrap_or("Kotodama"),
            c.example_jp.as_deref().unwrap_or(""),
            c.example_id.as_deref().unwrap_or(""),
            c.note.as_deref().unwrap_or(""),
            &c.tags.join(" "),
        ];
        for (i, f) in fields.iter().enumerate() {
            if i > 0 {
                out.push(',');
            }
            out.push_str(&csv_escape(f));
        }
        out.push('\n');
    }
    out
}

fn csv_escape(s: &str) -> String {
    if s.contains(',') || s.contains('"') || s.contains('\n') || s.contains('\r') {
        format!("\"{}\"", s.replace('"', "\"\""))
    } else {
        s.to_string()
    }
}

fn parse_rfc4180(input: &str) -> Result<Vec<Vec<String>>, CoreError> {
    let mut rows: Vec<Vec<String>> = Vec::new();
    let mut row: Vec<String> = Vec::new();
    let mut field = String::new();
    let mut in_quotes = false;
    let mut chars = input.chars().peekable();

    while let Some(ch) = chars.next() {
        if in_quotes {
            if ch == '"' {
                if chars.peek() == Some(&'"') {
                    chars.next();
                    field.push('"');
                } else {
                    in_quotes = false;
                }
            } else {
                field.push(ch);
            }
        } else {
            match ch {
                '"' if field.is_empty() => in_quotes = true,
                ',' => {
                    row.push(std::mem::take(&mut field));
                }
                '\r' => {
                    if chars.peek() == Some(&'\n') {
                        chars.next();
                    }
                    row.push(std::mem::take(&mut field));
                    rows.push(std::mem::take(&mut row));
                }
                '\n' => {
                    row.push(std::mem::take(&mut field));
                    rows.push(std::mem::take(&mut row));
                }
                _ => field.push(ch),
            }
        }
    }

    if in_quotes {
        return Err(CoreError::InvalidData(
            "Format CSV rusak: kutip ganda tidak tertutup.".to_string(),
        ));
    }
    if !field.is_empty() || !row.is_empty() {
        row.push(field);
        rows.push(row);
    }
    Ok(rows)
}

fn has_forbidden_html(html: &str) -> bool {
    let lower = html.to_ascii_lowercase();
    lower.contains("<script")
        || lower.contains("<iframe")
        || lower.contains("<img")
        || lower.contains("<a ")
        || lower.contains("<a>")
        || lower.contains("onerror=")
        || lower.contains("onclick=")
        || lower.contains("onload=")
}

fn extract_top_level_divs(html: &str) -> Vec<String> {
    let mut result = Vec::new();
    let bytes = html.as_bytes();
    let mut i = 0;
    let mut depth = 0_usize;
    let mut content_start = 0_usize;

    while i < bytes.len() {
        if bytes[i] == b'<' {
            let rest = &html[i..];
            let lower_prefix: String = rest
                .chars()
                .take(6)
                .collect::<String>()
                .to_ascii_lowercase();
            if lower_prefix.starts_with("<div")
                && rest
                    .as_bytes()
                    .get(4)
                    .is_some_and(|b| *b == b'>' || b.is_ascii_whitespace())
            {
                if let Some(gt) = rest.find('>') {
                    if depth == 0 {
                        content_start = i + gt + 1;
                    }
                    depth += 1;
                    i += gt + 1;
                    continue;
                }
            } else if lower_prefix.starts_with("</div")
                && let Some(gt) = rest.find('>')
            {
                if depth > 0 {
                    depth -= 1;
                    if depth == 0 {
                        result.push(html[content_start..i].to_string());
                    }
                }
                i += gt + 1;
                continue;
            }
        }
        i += 1;
    }

    if result.is_empty() && !html.trim().is_empty() {
        result.push(html.to_string());
    }
    result
}

/// Extracts `(term_without_rt, full_kana_reading_replacing_ruby_base_with_rt)`.
fn extract_term_and_ruby(html: &str) -> (String, String) {
    let mut term_out = String::new();
    let mut reading_out = String::new();
    let mut has_ruby = false;
    let mut i = 0;

    while i < html.len() {
        let rest = &html[i..];
        if rest.starts_with("<ruby")
            && let Some(open_end) = rest.find('>')
            && let Some(close_rel) = rest.find("</ruby>")
        {
            has_ruby = true;
            let inner = &rest[open_end + 1..close_rel];
            let (base, rt) = parse_ruby_inner(inner);
            term_out.push_str(&base);
            reading_out.push_str(&rt);
            i += close_rel + "</ruby>".len();
            continue;
        }
        if rest.starts_with('<')
            && let Some(gt) = rest.find('>')
        {
            let tag = rest[..=gt].to_ascii_lowercase();
            if tag.starts_with("<br") {
                term_out.push(' ');
                reading_out.push(' ');
            }
            i += gt + 1;
            continue;
        }
        if let Some(ch) = rest.chars().next() {
            term_out.push(ch);
            reading_out.push(ch);
            i += ch.len_utf8();
        }
    }

    let term = normalize_spaces(&decode_entities(&term_out));
    let reading = if has_ruby {
        normalize_spaces(&decode_entities(&reading_out))
    } else {
        String::new()
    };
    (term, reading)
}

fn parse_ruby_inner(inner: &str) -> (String, String) {
    let mut base = String::new();
    let mut rt = String::new();
    let mut in_rt = false;
    let mut i = 0;

    while i < inner.len() {
        let rest = &inner[i..];
        if rest.starts_with("<rt")
            && let Some(gt) = rest.find('>')
        {
            in_rt = true;
            i += gt + 1;
            continue;
        }
        if rest.starts_with("</rt>") {
            in_rt = false;
            i += "</rt>".len();
            continue;
        }
        if rest.starts_with('<')
            && let Some(gt) = rest.find('>')
        {
            i += gt + 1;
            continue;
        }
        if let Some(ch) = rest.chars().next() {
            if in_rt {
                rt.push(ch);
            } else {
                base.push(ch);
            }
            i += ch.len_utf8();
        }
    }
    (base, rt)
}

fn parse_back_extras(divs: &[String]) -> (Option<String>, Option<String>, Option<String>) {
    match divs.len() {
        0 | 1 => (None, None, None),
        2 => {
            let note = normalize_spaces(&strip_tags_keep_text(&divs[1]));
            (None, None, (!note.is_empty()).then_some(note))
        }
        3 => {
            let ex_jp = ruby_to_markup(&divs[1]);
            let ex_id = normalize_spaces(&strip_tags_keep_text(&divs[2]));
            (
                (!ex_jp.is_empty()).then_some(ex_jp),
                (!ex_id.is_empty()).then_some(ex_id),
                None,
            )
        }
        _ => {
            let ex_jp = ruby_to_markup(&divs[1]);
            let ex_id = normalize_spaces(&strip_tags_keep_text(&divs[2]));
            let note = normalize_spaces(&strip_tags_keep_text(&divs[3]));
            (
                (!ex_jp.is_empty()).then_some(ex_jp),
                (!ex_id.is_empty()).then_some(ex_id),
                (!note.is_empty()).then_some(note),
            )
        }
    }
}

/// Plain sentence with furigana kept in the app's `{base|reading}` markup.
fn ruby_to_markup(html: &str) -> String {
    let mut out = String::new();
    let mut rest = html;
    while let Some(start) = rest.find("<ruby") {
        let Some((open, close)) = rest[start..].find('>').zip(rest[start..].find("</ruby>")) else {
            break;
        };
        let (base, rt) = parse_ruby_inner(&rest[start + open + 1..start + close]);
        out.push_str(&rest[..start]);
        if rt.is_empty() {
            out.push_str(&base);
        } else {
            out.push_str(&format!("{{{base}|{rt}}}"));
        }
        rest = &rest[start + close + "</ruby>".len()..];
    }
    out.push_str(rest);
    normalize_spaces(&strip_tags_keep_text(&out))
}

fn strip_tags_keep_text(html: &str) -> String {
    let mut out = String::new();
    let mut i = 0;
    while i < html.len() {
        let rest = &html[i..];
        if rest.starts_with("<rt")
            && let Some(end) = rest.find("</rt>")
        {
            i += end + "</rt>".len();
            continue;
        }
        if rest.starts_with('<')
            && let Some(gt) = rest.find('>')
        {
            let tag = rest[..=gt].to_ascii_lowercase();
            if tag.starts_with("<br") {
                out.push(' ');
            }
            i += gt + 1;
            continue;
        }
        if let Some(ch) = rest.chars().next() {
            out.push(ch);
            i += ch.len_utf8();
        }
    }
    decode_entities(&out)
}

fn decode_entities(s: &str) -> String {
    s.replace("&quot;", "\"")
        .replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&nbsp;", " ")
        .replace("&#39;", "'")
}

fn normalize_spaces(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}
