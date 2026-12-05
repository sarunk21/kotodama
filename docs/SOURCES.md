# SOURCES.md — Sumber Data & Lisensi Kotodama

Semua sumber konten eksternal dan seed internal yang masuk ke `crates/app/assets/content.json` tercatat di sini beserta URL, lisensi, dan integritasnya.

## 1. OpenJLPT (`evanclan/OpenJLPT`)
- **URL:** https://github.com/evanclan/OpenJLPT
- **Tanggal unduh:** 2026-11-28 (`main`)
- **Lisensi:** **Creative Commons Attribution-ShareAlike 4.0 International (CC BY-SA 4.0)** — salinan lengkap di `content-src/openjlpt/LICENSE`.
- **Atribusi hulu (upstream):**
  - **EDRDG (Electronic Dictionary Research and Development Group):** JMdict, KANJIDIC2, & KRADFILE (CC BY-SA 4.0) — https://www.edrdg.org/
  - **Tatoeba Project:** Kalimat contoh Jepang–Inggris (CC BY 2.0 FR) — https://tatoeba.org/
  - **Jonathan Waller JLPT Lists** (referensi klasifikasi level JLPT).
- **Berkas terunduh di `content-src/openjlpt/`:**

| Berkas | Ukuran (byte) | SHA-256 (prefix 16) |
| --- | ---: | --- |
| `LICENSE` | 20.138 | `28A9529C7D0BB4DC` |
| `kanji_n5.json` | 46.218 | `C81458831E5E2E80` |
| `kanji_n4.json` | 87.744 | `A034D51BEA0EE6C9` |
| `kanji_n3.json` | 201.919 | `C81669777F0EA37F` |
| `kanji_n2.json` | 177.767 | `2E3BD6F9A26D8794` |
| `kanji_n1.json` | 525.772 | `1814DD4FD4B36385` |
| `vocab_n5.json` | 488.242 | `CBB221C9A3A92108` |
| `vocab_n4.json` | 483.651 | `B38512A6DC1E06A3` |

## 2. Seed Internal Kotodama (`content-src/seed/`)
- `kana.json`: 208 kartu Hiragana & Katakana (tulis tangan, hak cipta proyek Kotodama — MIT).
- `kanji-deck-order.json`: Urutan indeks 310 kartu fisik Kanji N5 (`1–108`) & N4 (`109–310`; `307` kanji unik) milik Kautsar (`D-018`).
- `id-meanings.json`: Terjemahan Bahasa Indonesia terkurasi untuk seluruh 307 Kanji & 1.304 Kotoba OpenJLPT (`1.611` entri, hak cipta proyek Kotodama).
- `example-id.json`: terjemahan Indonesia untuk 1.288 contoh kotoba (1.240 kalimat unik), ditulis untuk proyek ini dari kalimat Jepang Tatoeba (CC BY 2.0 FR). Status **draf**. Satu kalimat diganti dengan kalimat buatan proyek.
- `kanji-components.json`: 149 komponen/radikal Kanji berbasis EDRDG KRADFILE (CC BY-SA 4.0) yang dilengkapi `name_id` dan `reading_kana` bersuara.
- `kanji-mnemonics.json`: 307 jembatan keledai Kanji asli Bahasa Indonesia gaya WaniKani-Indo (`Visual:` + `Bacaan:`, hak cipta proyek Kotodama).

## 3. Kartu Impor Pribadi (Di Luar Bundle)
- Deck NTJ (`NTJ_*_anki_id.csv`, milik pihak lain) juga boleh dimuat sebagai paket pribadi di perangkat (D-037); isinya tidak masuk repo, APK, atau backup.
- `docs/NTJ_N5_anki_id.csv`: Hanya untuk impor lokal di perangkat Kautsar (`Q-09`–`Q-13`). **Tidak** digabungkan ke `content.json` maupun di-commit ke repositori publik.
