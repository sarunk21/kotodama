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
