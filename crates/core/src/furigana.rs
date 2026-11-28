//! Pure furigana parser for `{kanji|kana}` (OpenJLPT/Tatoeba) tokens (T3.5).

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RubySegment {
    pub base: String,
    pub reading: Option<String>,
}

/// Parses `{base|reading}` furigana markup into structured `RubySegment`s.
/// Any malformed brace is preserved literally as plain text.
pub fn parse_furigana(input: &str) -> Vec<RubySegment> {
    let mut out = Vec::new();
    let mut rest = input;
    while let Some(open) = rest.find('{') {
        if open > 0 {
            out.push(RubySegment {
                base: rest[..open].to_string(),
                reading: None,
            });
        }
        let after_open = &rest[open + 1..];
        if let Some(close) = after_open.find('}') {
            let inner = &after_open[..close];
            if let Some(bar) = inner.find('|') {
                let base = inner[..bar].trim();
                let reading = inner[bar + 1..].trim();
                if !base.is_empty() && !reading.is_empty() {
                    out.push(RubySegment {
                        base: base.to_string(),
                        reading: Some(reading.to_string()),
                    });
                } else {
                    out.push(RubySegment {
                        base: inner.to_string(),
                        reading: None,
                    });
                }
            } else {
                out.push(RubySegment {
                    base: inner.to_string(),
                    reading: None,
                });
            }
            rest = &after_open[close + 1..];
        } else {
            out.push(RubySegment {
                base: rest[open..].to_string(),
                reading: None,
            });
            return out;
        }
    }
    if !rest.is_empty() {
        out.push(RubySegment {
            base: rest.to_string(),
            reading: None,
        });
    }
    out
}

/// Strips `{base|reading}` markup down to plain Japanese text (safe for TTS).
pub fn strip_furigana(input: &str) -> String {
    parse_furigana(input)
        .into_iter()
        .map(|s| s.base)
        .collect::<String>()
}

/// Blanks the first occurrence of `term` with `【 ＿＿ 】` while preserving `{base|reading}`
/// furigana markup on all other words in the sentence (v0.6.0 Cloze).
pub fn blank_term_preserving_furigana(input: &str, term: &str) -> String {
    if term.is_empty() {
        return input.to_string();
    }
    let segs = parse_furigana(input);
    let plain: String = segs.iter().map(|s| s.base.as_str()).collect();
    let Some(match_start) = plain.find(term) else {
        return input.to_string();
    };
    let match_end = match_start + term.len();

    let mut out = String::with_capacity(input.len() + 16);
    let mut cursor = 0_usize;
    let mut blank_inserted = false;

    for seg in segs {
        let seg_start = cursor;
        let seg_end = cursor + seg.base.len();
        cursor = seg_end;

        if seg_end <= match_start || seg_start >= match_end {
            // Completely outside the blanked term: preserve furigana markup
            if let Some(rt) = seg.reading {
                out.push('{');
                out.push_str(&seg.base);
                out.push('|');
                out.push_str(&rt);
                out.push('}');
            } else {
                out.push_str(&seg.base);
            }
        } else {
            // Partially or fully overlaps the target term
            if seg_start < match_start {
                out.push_str(&seg.base[..match_start - seg_start]);
            }
            if !blank_inserted {
                out.push_str("【 ＿＿ 】");
                blank_inserted = true;
            }
            if seg_end > match_end {
                out.push_str(&seg.base[match_end - seg_start..]);
            }
        }
    }

    out
}
