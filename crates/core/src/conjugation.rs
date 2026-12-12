//! Deterministic Japanese conjugation engine for N5 drills (v0.12.0, D-041).
//!
//! Pure functions over `&str`: no clock, no RNG, no IO. The rules are the project's own
//! (standard textbook paradigms); nothing is copied from a licensed course or dictionary.
//! Input may be kanji + okurigana (`食べる`) or pure kana (`たべる`): every rule only looks at the
//! trailing kana, so both spellings work.

use serde::{Deserialize, Serialize};

/// Verb paradigm group.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum VerbClass {
    /// 五段 (u-verb).
    Godan,
    /// 一段 (ru-verb).
    Ichidan,
    /// する and compounds (勉強する).
    Suru,
    /// 来る / くる.
    Kuru,
}

/// Word class that the engine can conjugate.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WordClass {
    Verb(VerbClass),
    /// い-adjective (大きい). `いい` / `良い` are handled as the irregular `よい` stem.
    IAdjective,
    /// な-adjective (きれい, 静か); the `な` is not part of the stored form.
    NaAdjective,
}

/// Target form the learner is asked for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Form {
    /// ます-form (polite non-past), verbs only.
    Masu,
    /// て-form.
    Te,
    /// ない-form (plain negative).
    Nai,
    /// た-form (plain past).
    Ta,
    /// N4: can do (食べられる), verbs only.
    Potential,
    /// N4: passive (食べられる), verbs only.
    Passive,
    /// N4: causative (食べさせる), verbs only.
    Causative,
    /// N4: ば conditional (食べれば); な-adjectives take なら.
    Ba,
}

impl Form {
    pub const ALL: [Form; 4] = [Form::Masu, Form::Te, Form::Nai, Form::Ta];

    pub const N4: [Form; 4] = [Form::Potential, Form::Passive, Form::Causative, Form::Ba];

    pub fn as_str(self) -> &'static str {
        match self {
            Form::Masu => "masu",
            Form::Te => "te",
            Form::Nai => "nai",
            Form::Ta => "ta",
            Form::Potential => "potential",
            Form::Passive => "passive",
            Form::Causative => "causative",
            Form::Ba => "ba",
        }
    }
}

/// Terms whose ending is `る` preceded by an i/e-row kana but that are godan, not ichidan.
/// Keyed by the written term (kanji) because kana alone is ambiguous (切る vs 着る).
const GODAN_RU_EXCEPTIONS: [&str; 14] = [
    "帰る", "入る", "走る", "切る", "知る", "要る", "減る", "限る", "蹴る", "握る", "散る", "滑る",
    "照る", "喋る",
];

/// Kana-only godan exceptions (no kanji form to key on). Only readings that no ichidan verb
/// shares: かえる is excluded on purpose because 変える / 換える are ichidan.
const GODAN_RU_KANA_EXCEPTIONS: [&str; 6] =
    ["はいる", "はしる", "しる", "へる", "かぎる", "しゃべる"];

fn last_char(s: &str) -> Option<char> {
    s.chars().next_back()
}

fn drop_last(s: &str) -> &str {
    match s.char_indices().next_back() {
        Some((i, _)) => &s[..i],
        None => s,
    }
}

fn ends_with_i_or_e_row_before_ru(reading: &str) -> bool {
    let mut it = reading.chars().rev();
    if it.next() != Some('る') {
        return false;
    }
    matches!(
        it.next(),
        Some(
            'い' | 'き'
                | 'し'
                | 'ち'
                | 'に'
                | 'ひ'
                | 'み'
                | 'り'
                | 'ぎ'
                | 'じ'
                | 'ぢ'
                | 'び'
                | 'ぴ'
                | 'え'
                | 'け'
                | 'せ'
                | 'て'
                | 'ね'
                | 'へ'
                | 'め'
                | 'れ'
                | 'げ'
                | 'ぜ'
                | 'で'
                | 'べ'
                | 'ぺ'
        )
    )
}

/// Classifies a dictionary-form verb. `term` is the written form, `reading` its kana reading.
/// Returns `None` when the word does not look like a verb (does not end with a u-row kana).
pub fn classify_verb(term: &str, reading: &str) -> Option<VerbClass> {
    if term == "来る" || term == "くる" || reading == "くる" {
        return Some(VerbClass::Kuru);
    }
    if term.ends_with("する") || term == "為る" || reading.ends_with("する") {
        return Some(VerbClass::Suru);
    }
    let last = last_char(reading)?;
    if !"うくぐすつぬぶむる".contains(last) {
        return None;
    }
    if last != 'る' {
        return Some(VerbClass::Godan);
    }
    if GODAN_RU_EXCEPTIONS.contains(&term) || GODAN_RU_KANA_EXCEPTIONS.contains(&reading) {
        return Some(VerbClass::Godan);
    }
    if ends_with_i_or_e_row_before_ru(reading) {
        Some(VerbClass::Ichidan)
    } else {
        Some(VerbClass::Godan)
    }
}

/// Maps a u-row ending to the kana of another row (`i` = ます stem, `a` = ない stem).
fn godan_row(last: char, row_i: bool) -> Option<char> {
    let (i, a) = match last {
        'う' => ('い', 'わ'),
        'く' => ('き', 'か'),
        'ぐ' => ('ぎ', 'が'),
        'す' => ('し', 'さ'),
        'つ' => ('ち', 'た'),
        'ぬ' => ('に', 'な'),
        'ぶ' => ('び', 'ば'),
        'む' => ('み', 'ま'),
        'る' => ('り', 'ら'),
        _ => return None,
    };
    Some(if row_i { i } else { a })
}

fn is_iku(term: &str) -> bool {
    term == "行く" || term == "いく" || term.ends_with("行く")
}

/// え-row of a godan ending (potential and ば).
fn godan_e(last: char) -> Option<char> {
    let at = "うくぐすつぬぶむる".chars().position(|c| c == last)?;
    "えけげせてねべめれ".chars().nth(at)
}

/// Verbs that have no potential, passive or causative of their own.
const NO_VOICE_FORMS: [&str; 10] = [
    "ある",
    "有る",
    "わかる",
    "分かる",
    "できる",
    "出来る",
    "みえる",
    "見える",
    "きこえる",
    "聞こえる",
];

/// Conjugates a verb. Returns `None` for an impossible combination (e.g. non-u-row ending).
pub fn conjugate_verb(term: &str, class: VerbClass, form: Form) -> Option<String> {
    if matches!(form, Form::Potential | Form::Passive | Form::Causative)
        && NO_VOICE_FORMS.contains(&term)
    {
        return None;
    }
    match class {
        VerbClass::Suru => {
            let stem = term
                .strip_suffix("する")
                .or_else(|| term.strip_suffix("為る"))?;
            let tail = match form {
                Form::Masu => "します",
                Form::Te => "して",
                Form::Nai => "しない",
                Form::Ta => "した",
                Form::Potential => "できる",
                Form::Passive => "される",
                Form::Causative => "させる",
                Form::Ba => "すれば",
            };
            Some(format!("{stem}{tail}"))
        }
        VerbClass::Kuru => {
            let kanji = term.contains('来');
            let stem = term
                .strip_suffix("来る")
                .or_else(|| term.strip_suffix("くる"))?;
            let (k_masu, k_te, k_nai, k_ta) = if kanji {
                ("来ます", "来て", "来ない", "来た")
            } else {
                ("きます", "きて", "こない", "きた")
            };
            let tail = match form {
                Form::Masu => k_masu,
                Form::Te => k_te,
                Form::Nai => k_nai,
                Form::Ta => k_ta,
                Form::Potential | Form::Passive if kanji => "来られる",
                Form::Potential | Form::Passive => "こられる",
                Form::Causative if kanji => "来させる",
                Form::Causative => "こさせる",
                Form::Ba if kanji => "来れば",
                Form::Ba => "くれば",
            };
            Some(format!("{stem}{tail}"))
        }
        VerbClass::Ichidan => {
            let stem = term.strip_suffix('る')?;
            let tail = match form {
                Form::Masu => "ます",
                Form::Te => "て",
                Form::Nai => "ない",
                Form::Ta => "た",
                Form::Potential | Form::Passive => "られる",
                Form::Causative => "させる",
                Form::Ba => "れば",
            };
            Some(format!("{stem}{tail}"))
        }
        VerbClass::Godan => {
            let last = last_char(term)?;
            let stem = drop_last(term);
            // ある is the one verb whose plain negative is not formed with あらない.
            if (term == "ある" || term == "有る") && matches!(form, Form::Nai) {
                return Some("ない".to_string());
            }
            match form {
                Form::Masu => Some(format!("{stem}{}ます", godan_row(last, true)?)),
                Form::Nai => Some(format!("{stem}{}ない", godan_row(last, false)?)),
                Form::Te | Form::Ta => {
                    let (te, ta) = match last {
                        'う' | 'つ' | 'る' => ("って", "った"),
                        'む' | 'ぶ' | 'ぬ' => ("んで", "んだ"),
                        'く' if is_iku(term) => ("って", "った"),
                        'く' => ("いて", "いた"),
                        'ぐ' => ("いで", "いだ"),
                        'す' => ("して", "した"),
                        _ => return None,
                    };
                    Some(format!("{stem}{}", if form == Form::Te { te } else { ta }))
                }
                Form::Potential => Some(format!("{stem}{}る", godan_e(last)?)),
                Form::Passive => Some(format!("{stem}{}れる", godan_row(last, false)?)),
                Form::Causative => Some(format!("{stem}{}せる", godan_row(last, false)?)),
                Form::Ba => Some(format!("{stem}{}ば", godan_e(last)?)),
            }
        }
    }
}

/// Conjugates an い-adjective. `Masu` is not applicable and returns `None`.
fn conjugate_i_adjective(term: &str, form: Form) -> Option<String> {
    // Only the bare いい and かっこいい use the stem よ- (いい → よくない). Words such as
    // かわいい are regular (かわいくない), so a plain suffix check would be wrong.
    let stem = match term {
        "いい" => "よ".to_string(),
        "かっこいい" => "かっこよ".to_string(),
        _ => term.strip_suffix('い')?.to_string(),
    };
    let tail = match form {
        Form::Nai => "くない",
        Form::Ta => "かった",
        Form::Te => "くて",
        Form::Ba => "ければ",
        Form::Masu | Form::Potential | Form::Passive | Form::Causative => return None,
    };
    Some(format!("{stem}{tail}"))
}

/// Conjugates a な-adjective (negative `じゃない`, past `だった`, て-form `で`). `Masu` → `None`.
fn conjugate_na_adjective(term: &str, form: Form) -> Option<String> {
    let tail = match form {
        Form::Nai => "じゃない",
        Form::Ta => "だった",
        Form::Te => "で",
        Form::Ba => "なら",
        Form::Masu | Form::Potential | Form::Passive | Form::Causative => return None,
    };
    Some(format!("{term}{tail}"))
}

/// Conjugates any supported word. `term` is the dictionary form.
pub fn conjugate(term: &str, class: WordClass, form: Form) -> Option<String> {
    if term.is_empty() {
        return None;
    }
    match class {
        WordClass::Verb(v) => conjugate_verb(term, v, form),
        WordClass::IAdjective => conjugate_i_adjective(term, form),
        WordClass::NaAdjective => conjugate_na_adjective(term, form),
    }
}
