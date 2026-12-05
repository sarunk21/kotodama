---
name: kotodama-content-pipeline
description: SOP untuk memodifikasi seed konten Kotodama (kana, kanji-deck-order, id-meanings, kanji-components, kanji-mnemonics), menjalankan xtask build-content deterministik, dan memperbarui cache-buster aset.
---

# Kotodama Content Pipeline & Seed SOP

Gunakan skill ini saat mengubah data kartu bawaan (`content-src/seed/*`), menambah/mengedit arti Indonesia, komponen kanji, mnemonik, atau membangun ulang `crates/app/assets/content.json`.

## Inventaris Seed Utama (`content-src/seed/`)
1. `kana.json` — 208 kartu Hiragana & Katakana (Dasar 46 + Dakuten 25 + Yōon 33 per skrip).
2. `kanji-deck-order.json` — urutan progres belajar 307 kanji unik N5 (`1–108`) & N4 (`109–307`).
3. `id-meanings.json` — terjemahan Bahasa Indonesia terkurasi untuk seluruh 307 Kanji & 1.304 Kotoba OpenJLPT (`1.611` entri).
4. `kanji-components.json` — komponen/radikal berbasis EDRDG KRADFILE (149 glyph unik), wajib menyertakan `reading_kana` untuk TTS & furigana.
5. `kanji-mnemonics.json` — 307 mnemonik Kanji asli Bahasa Indonesia gaya WaniKani-Indo dalam 2 baris: `Visual: ...` dan `Bacaan: ...` (bebas template robotik & dilarang menyalin sumber komersial).

## Aturan Keras Data
- **`guid` kartu bersifat IMMUTABLE.** Jangan mengubah format `guid` kartu yang sudah dirilis karena akan memutus riwayat `reviews` SQLite pengguna.
- Catat setiap sumber eksternal baru lengkap dengan URL, lisensi, dan hash SHA-256 di `docs/SOURCES.md`.

## Langkah Build & Verifikasi Determinisme
```powershell
# 1. Jalankan build-content 2x untuk memastikan hash SHA/FNV deterministik
cargo run -p kotodama-xtask -- build-content
cargo run -p kotodama-xtask -- build-content

# 2. Periksa ringkasan jumlah kartu & validasi di content-src/content.report.md
# 3. Pastikan seluruh golden tests (termasuk validasi mnemonik & komponen) lulus
cargo test --workspace
```

## Langkah Pasca-Build (Wajib untuk WebView Android)
Jika `crates/app/assets/content.json` berubah, wajib bump parameter query `?v=...` di `glue/index.js` (`fetch('./content.json?v=...')` dengan `{ cache: 'no-store' }`) sebelum mem-build APK agar WebView tidak menyajikan `content.json` lama dari cache HTTP.
