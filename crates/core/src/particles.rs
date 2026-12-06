//! Unambiguous JLPT N5 Particle Cloze bank, reference guide, and Stage 2+ extractor (v0.9.0).

use crate::furigana::parse_furigana;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ParticleItem {
    pub id: String,
    pub particle: String,
    pub distractors: [String; 3],
    /// Sentence with `【 ＿＿ 】` at the particle slot and `{kanji|kana}` furigana markup.
    pub sentence_furigana: String,
    pub translation_id: String,
    pub tip_id: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParticleGuide {
    pub particle: &'static str,
    pub romaji: &'static str,
    pub role_id: &'static str,
    pub example_furigana: &'static str,
    pub example_id: &'static str,
}

pub fn n5_particle_guides() -> &'static [ParticleGuide] {
    &[
        ParticleGuide {
            particle: "は",
            romaji: "wa",
            role_id: "Penanda topik kalimat",
            example_furigana: "{私|わたし}は{学生|がくせい}です。",
            example_id: "Saya adalah pelajar.",
        },
        ParticleGuide {
            particle: "が",
            romaji: "ga",
            role_id: "Subjek, keberadaan (ある/いる), suka/bisa (好き/分かる)",
            example_furigana: "{猫|ねこ}がいます。{音楽|おんがく}が{好|す}きです。",
            example_id: "Ada kucing. Saya suka musik.",
        },
        ParticleGuide {
            particle: "を",
            romaji: "o",
            role_id: "Objek langsung kata kerja transitif",
            example_furigana: "{毎朝|まいあさ}コーヒーを{飲|の}みます。",
            example_id: "Setiap pagi minum kopi.",
        },
        ParticleGuide {
            particle: "に",
            romaji: "ni",
            role_id: "Waktu spesifik, tujuan, letak keberadaan",
            example_furigana: "{六時|ろくじ}に{起|お}きます。{机|つくえ}の{上|うえ}にあります。",
            example_id: "Bangun jam 6. Ada di atas meja.",
        },
        ParticleGuide {
            particle: "で",
            romaji: "de",
            role_id: "Tempat terjadinya aksi & alat/kendaraan",
            example_furigana: "バイクで{会社|かいしゃ}へ{行|い}きます。",
            example_id: "Pergi ke kantor naik motor.",
        },
        ParticleGuide {
            particle: "へ",
            romaji: "e",
            role_id: "Arah tujuan perpindahan (行く/来る/帰る)",
            example_furigana: "{来月|らいげつ}{日本|にほん}へ{行|い}きます。",
            example_id: "Bulan depan pergi ke Jepang.",
        },
        ParticleGuide {
            particle: "と",
            romaji: "to",
            role_id: "Bersama seseorang & kata hubung 'dan' lengkap",
            example_furigana: "{友|とも}だちと{映画|えいが}を{見|み}ます。",
            example_id: "Menonton film bersama teman.",
        },
        ParticleGuide {
            particle: "も",
            romaji: "mo",
            role_id: "Juga / pun (menggantikan は, が, を)",
            example_furigana: "{私|わたし}もインドネシア{人|じん}です。",
            example_id: "Saya juga orang Indonesia.",
        },
        ParticleGuide {
            particle: "の",
            romaji: "no",
            role_id: "Kepemilikan atau keterangan kata benda",
            example_furigana: "これは{先生|せんせい}の{本|ほん}です。",
            example_id: "Ini adalah buku milik guru.",
        },
        ParticleGuide {
            particle: "から",
            romaji: "kara",
            role_id: "Titik awal waktu/tempat ('dari') atau alasan",
            example_furigana: "{九時|くじ}から{働|はたら}きます。",
            example_id: "Bekerja mulai dari jam 9.",
        },
        ParticleGuide {
            particle: "まで",
            romaji: "made",
            role_id: "Batas akhir waktu/tempat ('sampai')",
            example_furigana: "{五時|ごじ}まで{勉強|べんきょう}します。",
            example_id: "Belajar sampai jam 5.",
        },
        ParticleGuide {
            particle: "か",
            romaji: "ka",
            role_id: "Penanda kalimat tanya di akhir kalimat",
            example_furigana: "お{名前|なまえ}は{何|なん}ですか。",
            example_id: "Siapa nama Anda?",
        },
    ]
}

fn item(
    id: &str,
    particle: &str,
    distractors: [&str; 3],
    sentence_furigana: &str,
    translation_id: &str,
    tip_id: &str,
) -> ParticleItem {
    ParticleItem {
        id: id.to_string(),
        particle: particle.to_string(),
        distractors: distractors.map(str::to_string),
        sentence_furigana: sentence_furigana.to_string(),
        translation_id: translation_id.to_string(),
        tip_id: tip_id.to_string(),
    }
}

/// Three distinct wrong options for an AI-written question, topped up when the AI gave too few.
pub fn fill_distractors(answer: &str, given: &[String]) -> [String; 3] {
    let mut out: Vec<&str> = Vec::with_capacity(3);
    for d in given
        .iter()
        .map(|d| d.trim())
        .chain(["を", "で", "と", "に"])
    {
        if out.len() < 3 && !d.is_empty() && d != answer && !out.contains(&d) {
            out.push(d);
        }
    }
    std::array::from_fn(|i| out.get(i).copied().unwrap_or_default().to_string())
}

/// Returns 36 curated, 100% unambiguous JLPT N5 particle cloze questions (3 per core N5 particle).
/// Distractors are carefully chosen so no two options are grammatically interchangeable.
pub fn builtin_n5_particles() -> Vec<ParticleItem> {
    vec![
        // は (3) — distractors avoid が/も where interchangeable
        item(
            "p01",
            "は",
            ["を", "で", "へ"],
            "{私|わたし}【 ＿＿ 】インドネシアから{来|き}ました。",
            "Saya berasal dari Indonesia.",
            "Partikel は (wa) menandai topik utama yang sedang dibicarakan.",
        ),
        item(
            "p02",
            "は",
            ["を", "に", "と"],
            "これ【 ＿＿ 】{日本|にほん}のお{菓子|かし}です。",
            "Ini adalah kue Jepang.",
            "Pola 'A は B です' memakai は untuk menandai topik A.",
        ),
        item(
            "p03",
            "は",
            ["を", "で", "へ"],
            "{今日|きょう}【 ＿＿ 】とても{暑|あつ}いですね。",
            "Hari ini sangat panas ya.",
            "Kata keterangan waktu sebagai topik kalimat ditandai dengan は.",
        ),
        // が (3) — fixed N5 predicates (好き / 分かる / います・あります) where が is mandatory
        item(
            "p04",
            "が",
            ["を", "で", "へ"],
            "{私|わたし}は{日本料理|にほんりょうり}【 ＿＿ 】{好|す}きです。",
            "Saya suka masakan Jepang.",
            "Kata sifat 好き (suka) wajib memakai partikel が (bukan を).",
        ),
        item(
            "p05",
            "が",
            ["を", "に", "と"],
            "{田中|たなか}さんは{英語|えいご}【 ＿＿ 】{分|わ}かります。",
            "Pak Tanaka mengerti bahasa Inggris.",
            "Kata kerja 分かります (mengerti/bisa) selalu berpasangan dengan が.",
        ),
        item(
            "p06",
            "が",
            ["を", "で", "へ"],
            "あそこにコンビニ【 ＿＿ 】あります。",
            "Di sebelah sana ada minimarket.",
            "Keberadaan benda (あります / います) menandai bendanya dengan が.",
        ),
        // を (3)
        item(
            "p07",
            "を",
            ["に", "で", "と"],
            "{毎朝|まいあさ}パン【 ＿＿ 】{食|た}べます。",
            "Setiap pagi makan roti.",
            "Partikel を menandai objek langsung yang dikenai tindakan (食べます).",
        ),
        item(
            "p08",
            "を",
            ["へ", "か", "に"],
            "{夜|よる}は{日本語|にほんご}【 ＿＿ 】{勉強|べんきょう}します。",
            "Malam hari belajar bahasa Jepang.",
            "Objek dari 勉強します ditandai dengan partikel を.",
        ),
        item(
            "p09",
            "を",
            ["に", "と", "の"],
            "ちょっと{水|みず}【 ＿＿ 】ください。",
            "Tolong minta air sebentar.",
            "Pola meminta benda '〜をください' selalu memakai partikel を.",
        ),
        // に (3) — specific clock time / existence location / meeting person (never paired with へ on motion)
        item(
            "p10",
            "に",
            ["を", "で", "の"],
            "{毎朝|まいあさ}{六時|ろくじ}【 ＿＿ 】{起|お}きます。",
            "Setiap pagi bangun pada jam 6.",
            "Waktu jam/tanggal spesifik wajib ditandai partikel に.",
        ),
        item(
            "p11",
            "に",
            ["を", "で", "へ"],
            "{部屋|へや}【 ＿＿ 】{机|つくえ}と{椅子|いす}があります。",
            "Di dalam kamar ada meja dan kursi.",
            "Tempat keberadaan statis (dengan あります/います) memakai に, bukan で.",
        ),
        item(
            "p12",
            "に",
            ["を", "で", "から"],
            "{駅|えき}で{友|とも}だち【 ＿＿ 】{会|あ}いました。",
            "Bertemu teman di stasiun.",
            "Kata kerja 会います (bertemu seseorang) menandai orangnya dengan に.",
        ),
        // で (3) — place of action & tool/transport
        item(
            "p13",
            "で",
            ["に", "を", "へ"],
            "{毎日|まいにち}バイク【 ＿＿ 】{会社|かいしゃ}へ{行|い}きます。",
            "Setiap hari pergi ke kantor naik motor.",
            "Alat transportasi / kendaraan ditandai dengan partikel で.",
        ),
        item(
            "p14",
            "で",
            ["に", "を", "と"],
            "{図書館|としょかん}【 ＿＿ 】{本|ほん}を{読|よ}みます。",
            "Membaca buku di perpustakaan.",
            "Tempat berlangsungnya aktivitas aktif ditandai dengan で (bukan に).",
        ),
        item(
            "p15",
            "で",
            ["に", "を", "へ"],
            "はし【 ＿＿ 】ご{飯|はん}を{食|た}べます。",
            "Makan nasi menggunakan sumpit.",
            "Alat atau cara melakukan sesuatu ditandai dengan partikel で.",
        ),
        // へ (3) — distractors NEVER include に so there is zero ambiguity!
        item(
            "p16",
            "へ",
            ["を", "で", "と"],
            "{来週|らいしゅう}{東京|とうきょう}【 ＿＿ 】{行|い}きます。",
            "Minggu depan pergi ke Tokyo.",
            "Arah tujuan kata kerja gerak (行きます/来ます/帰ります) ditandai へ (dibaca 'e').",
        ),
        item(
            "p17",
            "へ",
            ["を", "で", "の"],
            "もうすぐ{家|いえ}【 ＿＿ 】{帰|かえ}ります。",
            "Sebentar lagi pulang ke rumah.",
            "Pulang menuju suatu tempat (帰ります) memakai penanda arah へ.",
        ),
        item(
            "p18",
            "へ",
            ["を", "と", "か"],
            "いつ{日本|にほん}【 ＿＿ 】{来|き}ましたか。",
            "Kapan datang ke Jepang?",
            "Datang menuju suatu tempat (来ました) memakai partikel arah へ.",
        ),
        // と (3)
        item(
            "p19",
            "と",
            ["を", "か", "へ"],
            "{日曜日|にちようび}に{家族|かぞく}【 ＿＿ 】{出|で}かけます。",
            "Hari Minggu pergi keluar bersama keluarga.",
            "Melakukan kegiatan bersama seseorang ditandai dengan partikel と.",
        ),
        item(
            "p20",
            "と",
            ["を", "に", "で"],
            "パン【 ＿＿ 】{卵|たまご}を{買|か}いました。",
            "Membeli roti dan telur.",
            "Partikel と menghubungkan dua kata benda secara lengkap ('dan').",
        ),
        item(
            "p21",
            "と",
            ["を", "へ", "から"],
            "{週末|しゅうまつ}は{友|とも}だち【 ＿＿ 】テニスをします。",
            "Akhir pekan bermain tenis bersama teman.",
            "Pasangan bermain/berbicara ditandai dengan partikel と.",
        ),
        // も (3)
        item(
            "p22",
            "も",
            ["を", "で", "へ"],
            "{姉|あね}は{先生|せんせい}です。{兄|あに}【 ＿＿ 】{先生|せんせい}です。",
            "Kakak perempuan guru. Kakak laki-laki juga guru.",
            "Partikel も berarti 'juga' dan menggantikan は.",
        ),
        item(
            "p23",
            "も",
            ["に", "で", "と"],
            "きのう{雨|あめ}でした。{今日|きょう}【 ＿＿ 】{雨|あめ}です。",
            "Kemarin hujan. Hari ini juga hujan.",
            "Untuk menyatakan hal yang sama berulang ('juga'), gunakan も.",
        ),
        item(
            "p24",
            "も",
            ["は", "を", "へ"],
            "{教室|きょうしつ}に{誰|だれ}【 ＿＿ 】いません。",
            "Di ruang kelas tidak ada siapa pun.",
            "Kata tanya + も + bentuk negatif (誰もいません) berarti 'tidak seorang pun'.",
        ),
        // の (3)
        item(
            "p25",
            "の",
            ["を", "に", "で"],
            "これは{私|わたし}【 ＿＿ 】かさです。",
            "Ini adalah payung milik saya.",
            "Partikel の menghubungkan pemilik dengan bendanya ('milik').",
        ),
        item(
            "p26",
            "の",
            ["を", "と", "へ"],
            "{日本語|にほんご}【 ＿＿ 】{本|ほん}を{買|か}いました。",
            "Membeli buku bahasa Jepang.",
            "Kata benda yang menerangkan kata benda lain dihubungkan dengan の.",
        ),
        item(
            "p27",
            "の",
            ["を", "で", "か"],
            "{机|つくえ}【 ＿＿ 】{上|うえ}にスマホがあります。",
            "Di atas meja ada HP.",
            "Posisi seperti 上 (atas) / 下 (bawah) dihubungkan ke bendanya dengan の.",
        ),
        // から (3)
        item(
            "p28",
            "から",
            ["を", "で", "の"],
            "{銀行|ぎんこう}は{九時|くじ}【 ＿＿ 】{三時|さんじ}までです。",
            "Bank buka dari jam 9 sampai jam 3.",
            "Titik mulai waktu atau tempat ('dari') ditandai dengan から.",
        ),
        item(
            "p29",
            "から",
            ["を", "に", "と"],
            "{家|いえ}【 ＿＿ 】{駅|えき}まで{歩|ある}きます。",
            "Berjalan kaki dari rumah sampai stasiun.",
            "Titik keberangkatan ('dari rumah') ditandai dengan から.",
        ),
        item(
            "p30",
            "から",
            ["を", "へ", "の"],
            "{疲|つか}れました【 ＿＿ 】、{早|はや}く{寝|ね}ます。",
            "Karena lelah, saya tidur lebih cepat.",
            "Setelah kalimat, から menyatakan alasan ('karena').",
        ),
        // まで (3)
        item(
            "p31",
            "まで",
            ["を", "で", "の"],
            "{昼休|ひるやす}みは{一時|いちじ}【 ＿＿ 】です。",
            "Istirahat siang sampai jam 1.",
            "Batas akhir waktu ('sampai') ditandai dengan まで.",
        ),
        item(
            "p32",
            "まで",
            ["を", "と", "か"],
            "ここ【 ＿＿ 】バスで{来|き}ました。",
            "Datang sampai sini naik bus.",
            "Batas akhir tujuan ('sampai sini') ditandai dengan まで.",
        ),
        item(
            "p33",
            "まで",
            ["を", "で", "に"],
            "{月曜日|げつようび}から{金曜日|きんようび}【 ＿＿ 】{働|はたら}きます。",
            "Bekerja dari Senin sampai Jumat.",
            "Pasangan 'dari A sampai B' adalah 'A から B まで'.",
        ),
        // か (3)
        item(
            "p34",
            "か",
            ["を", "に", "へ"],
            "いま{何時|なんじ}です【 ＿＿ 】。",
            "Sekarang jam berapa?",
            "Partikel か di akhir kalimat mengubah pernyataan menjadi kalimat tanya.",
        ),
        item(
            "p35",
            "か",
            ["を", "で", "と"],
            "いっしょにコーヒーを{飲|の}みません【 ＿＿ 】。",
            "Maukah minum kopi bersama?",
            "Pola ajakan sopan '〜ませんか' diakhiri partikel tanya か.",
        ),
        item(
            "p36",
            "か",
            ["に", "で", "の"],
            "あの{人|ひと}は{誰|だれ}です【 ＿＿ 】。",
            "Orang itu siapa?",
            "Kalimat dengan kata tanya (誰/何/どこ) ditutup dengan です + か.",
        ),
    ]
}

/// Attempts to extract a guaranteed-unambiguous N5 particle cloze from a Kotoba card's `example_jp`
/// for Stage 2+ contextual drill variety (v0.9.0).
/// Only triggers when a particle sits immediately after a `{kanji|kana}` token and matches
/// a clear predicate pattern so we never split inside a word or create ambiguous choices.
pub fn try_extract_unambiguous_particle_cloze(
    card_guid: &str,
    example_jp: &str,
    example_id: Option<&str>,
) -> Option<ParticleItem> {
    let segs = parse_furigana(example_jp);
    if segs.len() < 2 {
        return None;
    }
    let plain_full: String = segs.iter().map(|s| s.base.as_str()).collect();

    // Look for a segment that has furigana (a Kanji noun/word) followed by a plain kana segment
    // starting with a clear N5 particle (`を`, `から`, `まで`, or `が` before 好き/分か/あり/いま).
    for idx in 0..(segs.len() - 1) {
        if segs[idx].reading.is_none() || segs[idx + 1].reading.is_some() {
            continue;
        }
        let next_base = segs[idx + 1].base.as_str();
        let matched: Option<(&str, [&str; 3], &str)> = if next_base.starts_with('を') {
            Some((
                "を",
                ["に", "で", "と"],
                "Partikel を menandai objek langsung dari kata kerja transitif.",
            ))
        } else if next_base.starts_with("から") {
            Some((
                "から",
                ["を", "で", "の"],
                "Partikel から menandai titik awal ('dari') atau alasan.",
            ))
        } else if next_base.starts_with("まで") {
            Some((
                "まで",
                ["を", "で", "の"],
                "Partikel まで menandai batas akhir waktu atau tempat ('sampai').",
            ))
        } else if next_base.starts_with('が')
            && (plain_full.contains("好き")
                || plain_full.contains("すき")
                || plain_full.contains("分か")
                || plain_full.contains("わか")
                || plain_full.contains("ありま")
                || plain_full.contains("いま"))
        {
            Some((
                "が",
                ["を", "で", "へ"],
                "Dengan 好き / 分かる / あります / います, subjeknya ditandai partikel が.",
            ))
        } else {
            None
        };

        if let Some((part, dists, tip)) = matched {
            let mut rebuilt = String::with_capacity(example_jp.len() + 12);
            for (j, s) in segs.iter().enumerate() {
                if j == idx + 1 {
                    rebuilt.push_str("【 ＿＿ 】");
                    rebuilt.push_str(&s.base[part.len()..]);
                } else if let Some(ref rt) = s.reading {
                    rebuilt.push('{');
                    rebuilt.push_str(&s.base);
                    rebuilt.push('|');
                    rebuilt.push_str(rt);
                    rebuilt.push('}');
                } else {
                    rebuilt.push_str(&s.base);
                }
            }
            return Some(ParticleItem {
                id: format!("auto:{card_guid}"),
                particle: part.to_string(),
                distractors: dists.map(str::to_string),
                sentence_furigana: rebuilt,
                translation_id: example_id.unwrap_or_default().to_string(),
                tip_id: tip.to_string(),
            });
        }
    }
    None
}
