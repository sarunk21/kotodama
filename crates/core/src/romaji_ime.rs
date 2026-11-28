//! Pure-Rust live Romaji-to-Hiragana IME converter & reading answer matcher (v0.6.0).
//! Zero external dependencies; supports Hepburn + Kunrei, yoon digraphs, sokuon (っ),
//! and flexible `n` handling (`nn`, `n'`, `n` before consonant or end-of-input).

/// Converts raw ASCII romaji input into Hiragana in real time (WaniKani-style).
/// Incomplete trailing consonants (e.g. `"k"`, `"sh"`, single `"n"`) are preserved
/// as-is so the user sees smooth live conversion while typing.
pub fn romaji_to_hiragana_live(input: &str) -> String {
    convert_romaji(input, false)
}

/// Finalizes romaji input into Hiragana (converts trailing single `'n'` to `'ん'`).
pub fn romaji_to_hiragana_final(input: &str) -> String {
    convert_romaji(input, true)
}

/// Normalizes Katakana (`ァ..ヶ`) to Hiragana (`ぁ..ゖ`), strips whitespace/punctuation,
/// and converts ASCII romaji to Hiragana so reading comparison is forgiving of input method.
pub fn normalize_reading(input: &str) -> String {
    let trimmed: String = input
        .chars()
        .filter(|c| !c.is_whitespace() && !matches!(c, '・' | '、' | '。' | '-' | '〜' | '~'))
        .collect();
    let converted = romaji_to_hiragana_final(&trimmed);
    converted
        .chars()
        .map(|c| {
            let code = c as u32;
            // Katakana ァ (0x30A1) .. ヶ (0x30F6) -> Hiragana ぁ (0x3041) .. ゖ (0x3096)
            if (0x30A1..=0x30F6).contains(&code) {
                char::from_u32(code - 0x60).unwrap_or(c)
            } else {
                c
            }
        })
        .collect()
}

/// Checks whether a typed answer (romaji, hiragana, or katakana) matches the expected answer.
/// Supports multi-reading answers separated by `・`, `/`, `,`, or `;` (e.g. kanji readings).
pub fn check_reading_answer(user_input: &str, expected: &str) -> bool {
    let user_norm = normalize_reading(user_input);
    if user_norm.is_empty() {
        return false;
    }
    // Exact full match first
    if user_norm == normalize_reading(expected) {
        return true;
    }
    // Check individual reading variants if expected has separators
    for part in expected.split(['・', '/', ',', ';', '、']) {
        let p = normalize_reading(part);
        if !p.is_empty() && user_norm == p {
            return true;
        }
    }
    false
}

fn is_vowel(b: u8) -> bool {
    matches!(b, b'a' | b'i' | b'u' | b'e' | b'o')
}

fn is_consonant(b: u8) -> bool {
    b.is_ascii_lowercase() && !is_vowel(b)
}

fn convert_romaji(input: &str, finalize_n: bool) -> String {
    let mut out = String::with_capacity(input.len() * 2);
    let lower = input.to_lowercase();
    let chars: Vec<char> = lower.chars().collect();
    let mut i = 0;

    while i < chars.len() {
        if !chars[i].is_ascii() {
            out.push(chars[i]);
            i += 1;
            continue;
        }

        // Handle explicit n' -> ん
        if chars[i] == 'n' && i + 1 < chars.len() && chars[i + 1] == '\'' {
            out.push('ん');
            i += 2;
            continue;
        }
        // Handle nn -> ん
        if chars[i] == 'n' && i + 1 < chars.len() && chars[i + 1] == 'n' {
            out.push('ん');
            i += 2;
            continue;
        }
        // Handle n before consonant (other than y and n) -> ん
        if chars[i] == 'n'
            && i + 1 < chars.len()
            && chars[i + 1].is_ascii()
            && is_consonant(chars[i + 1] as u8)
            && chars[i + 1] != 'y'
            && chars[i + 1] != 'n'
        {
            out.push('ん');
            i += 1;
            continue;
        }
        // Trailing n when finalizing
        if chars[i] == 'n' && i + 1 == chars.len() && finalize_n {
            out.push('ん');
            i += 1;
            continue;
        }

        // Handle sokuon (double consonant, e.g. kk, tt, ss, pp, cc) -> っ
        if i + 1 < chars.len()
            && chars[i] == chars[i + 1]
            && chars[i].is_ascii()
            && is_consonant(chars[i] as u8)
            && chars[i] != 'n'
        {
            out.push('っ');
            i += 1;
            continue;
        }
        // Handle tch -> っち (e.g. match -> まっち)
        if i + 2 < chars.len() && chars[i] == 't' && chars[i + 1] == 'c' && chars[i + 2] == 'h' {
            out.push('っ');
            i += 1;
            continue;
        }

        // Try 3-char, 2-char, then 1-char kana table matches
        let rem = chars.len() - i;
        let mut matched = false;
        for len in [3_usize, 2, 1] {
            if rem < len {
                continue;
            }
            let slice: String = chars[i..i + len].iter().collect();
            if let Some(kana) = lookup_kana(&slice) {
                out.push_str(kana);
                i += len;
                matched = true;
                break;
            }
        }
        if !matched {
            out.push(chars[i]);
            i += 1;
        }
    }

    out
}

fn lookup_kana(s: &str) -> Option<&'static str> {
    Some(match s {
        // 3-char yoon & special
        "kya" => "きゃ",
        "kyu" => "きゅ",
        "kyo" => "きょ",
        "sha" | "sya" => "しゃ",
        "shu" | "syu" => "しゅ",
        "sho" | "syo" => "しょ",
        "cha" | "tya" | "cya" => "ちゃ",
        "chu" | "tyu" | "cyu" => "ちゅ",
        "cho" | "tyo" | "cyo" => "ちょ",
        "nya" => "にゃ",
        "nyu" => "にゅ",
        "nyo" => "にょ",
        "hya" => "ひゃ",
        "hyu" => "ひゅ",
        "hyo" => "ひょ",
        "mya" => "みゃ",
        "myu" => "みゅ",
        "myo" => "みょ",
        "rya" => "りゃ",
        "ryu" => "りゅ",
        "ryo" => "りょ",
        "gya" => "ぎゃ",
        "gyu" => "ぎゅ",
        "gyo" => "ぎょ",
        "jya" | "zya" => "じゃ",
        "jyu" | "zyu" => "じゅ",
        "jyo" | "zyo" => "じょ",
        "bya" => "びゃ",
        "byu" => "びゅ",
        "byo" => "びょ",
        "pya" => "ぴゃ",
        "pyu" => "ぴゅ",
        "pyo" => "ぴょ",
        "shi" => "し",
        "chi" => "ち",
        "tsu" => "つ",
        "dzu" => "づ",
        "ltsu" | "xtu" => "っ",

        // 2-char standard & dakuten
        "ka" => "か",
        "ki" => "き",
        "ku" => "く",
        "ke" => "け",
        "ko" => "こ",
        "sa" => "さ",
        "si" => "し",
        "su" => "す",
        "se" => "せ",
        "so" => "そ",
        "ta" => "た",
        "ti" => "ち",
        "tu" => "つ",
        "te" => "て",
        "to" => "と",
        "na" => "な",
        "ni" => "に",
        "nu" => "ぬ",
        "ne" => "ね",
        "no" => "の",
        "ha" => "は",
        "hi" => "ひ",
        "fu" | "hu" => "ふ",
        "he" => "へ",
        "ho" => "ほ",
        "ma" => "ま",
        "mi" => "み",
        "mu" => "む",
        "me" => "め",
        "mo" => "も",
        "ya" => "や",
        "yu" => "ゆ",
        "yo" => "よ",
        "ra" | "la" => "ら",
        "ri" | "li" => "り",
        "ru" | "lu" => "る",
        "re" | "le" => "れ",
        "ro" | "lo" => "ろ",
        "wa" => "わ",
        "wo" => "を",
        "ga" => "が",
        "gi" => "ぎ",
        "gu" => "ぐ",
        "ge" => "げ",
        "go" => "ご",
        "za" => "ざ",
        "ji" | "zi" => "じ",
        "zu" => "ず",
        "ze" => "ぜ",
        "zo" => "ぞ",
        "da" => "だ",
        "di" => "ぢ",
        "du" => "づ",
        "de" => "で",
        "do" => "ど",
        "ba" => "ば",
        "bi" => "び",
        "bu" => "ぶ",
        "be" => "べ",
        "bo" => "ぼ",
        "pa" => "ぱ",
        "pi" => "ぴ",
        "pu" => "ぷ",
        "pe" => "ぺ",
        "po" => "ぽ",
        "ja" => "じゃ",
        "ju" => "じゅ",
        "jo" => "じょ",
        "xa" => "ぁ",
        "xi" => "ぃ",
        "xu" => "ぅ",
        "xe" => "ぇ",
        "xo" => "ぉ",

        // 1-char vowels & long mark
        "a" => "あ",
        "i" => "い",
        "u" => "う",
        "e" => "え",
        "o" => "お",
        "-" => "ー",
        _ => return None,
    })
}
