# SPEC.md — Spesifikasi Produk Kotodama (`v0.11.3`)

Dokumen ini menjawab **APA** yang dibangun. Cara membangunnya ada di [ARCHITECTURE.md](ARCHITECTURE.md); bahasa visualnya di [DESIGN.md](DESIGN.md); urutan dan status rilis di [ROADMAP.md](ROADMAP.md).

## 1. Ringkasan

**Kotodama** (`言霊`) adalah aplikasi drill bahasa Jepang untuk **satu pengguna** (`self-learner`, ~5–15 menit/hari) yang menargetkan **JLPT N5 → N4**. Fungsinya: **drill kartu kana, kanji, kotoba, dan partikel N5** dengan pengulangan berjarak (**Dual SRS: Klasik & FSRS**) serta **Mode Motor (Audio Shadowing)** *hands-free*. Aplikasi bekerja **100% offline-first**, tanpa akun, tanpa server, dan tanpa iklan; integrasi DeepSeek AI bersifat opsional (*bring-your-own-key*).

Platform: **Android** (APK via Capacitor 8) dan **Web/PWA** (preview browser; persistensi web penuh di M5). Bahasa antarmuka: **Indonesia**.

---

## 2. Tujuan dan Non-Tujuan

**Tujuan:**
1. Drill harian yang cepat, satu tangan, dan bebas gesekan di HP (mode *Portrait*).
2. Progres tahan lama (tersimpan per jawaban di SQLite, selamat jika app di-kill, dapat di-backup/pulihkan JSON).
3. Konten bersumber jelas, berlisensi terbuka, dan lengkap terkurasi Bahasa Indonesia.
4. Ringan: APK release `< 10 MB`, 60 fps di perangkat Android kelas menengah/bawah.
5. Dukungan belajar saat berkendara (*Mode Motor*) dengan kendali *headset*/layar kunci.

**Non-tujuan:** akun pengguna, *cloud sync*, papan peringkat/XP kompetitif, iklan/telemetri, atau ketergantungan jaringan untuk fitur inti.

---

## 3. Pengguna dan Konteks

- **Satu pengguna utama:** Kautsar (`v0.9.1`). Sesi mikro **15 soal** (dapat diubah di Pengaturan), satu tangan di HP, atau *hands-free* via Bluetooth helm/earphone di Mode Motor.

---

## 4. Daftar Fitur Terpasang (`v0.10.0`) & Backlog

| ID | Fitur | Status / Rilis |
| :--- | :--- | :--- |
| F-01 | Drill Kana (208 kartu Hiragana + Katakana: Dasar 46, Dakuten 25, Yōon 33) + Matriks Gojūon | **Terpasang** (M1–v0.2.5) |
| F-02 | Mesin SRS Klasik (`1·3·7·14·30` hari, event-log `reviews`, `srs_counted=0` saat ulang salah) | **Terpasang** (M1) |
| F-03 | Penyimpanan progres persisten SQLite + *Resume* sesi (`sessions.state_json`) | **Terpasang** (M1) |
| F-04 | Ekspor/Impor Backup JSON (`kotodama-backup` v1, mode *merge* + dedupe + `user_notes` + `custom_cards`) | **Terpasang** (M1–v0.4.0) |
| F-06 | Pipeline konten deterministik `cargo run -p kotodama-xtask -- build-content` → `content.json` | **Terpasang** (M2) |
| F-07 | Drill Kanji N5 (108) + N4 (199) = 307 kanji unik (`deck_order`, `related_kotoba`, *Kanji dalam Kata*) | **Terpasang** (M2–v0.3.0) |
| F-08 | Drill Kotoba N5 (674) + N4 (630) = 1.304 kosakata + kurasi **100% arti Bahasa Indonesia** (`id-meanings.json`) | **Terpasang** (M2–v0.3.3) |
| F-09 | Layar Telusuri (cari, filter `Semua/Kana/Kanji/Kotoba/Partikel`, paginasi, sub-level N5/N4, Bab Kotoba) | **Terpasang** (M2–v0.9.0) |
| F-10 | **307 Mnemonik Kanji Offline Gaya WaniKani-Indo** (`👁️ Visual Arti` + `🔊 Jembatan Bacaan`) + *Cerita Saya* (`user_notes`) | **Terpasang** (M3–v0.9.1) |
| F-11 | Kalimat contoh Tatoeba + parser `<ruby>` furigana + mode **Furigana Pintar (*Anti-Manja*)** (`smart\|always\|tap\|off`) | **Terpasang** (M3–v0.9.0) |
| F-12 | Soal Listening (`QType::Listening`), Auto-TTS, & **Pemilih Suara TTS Lokal** (`ja-JP` & `id-ID`) | **Terpasang** (M3–v0.9.0) |
| F-13 | Halaman About & Atribusi lengkap (OpenJLPT, EDRDG, Tatoeba) | **Terpasang** (M3) |
| F-14 | Hardening performa (R8 minify, `< 10 MB`, `0.56%` jank, Portrait lock, tombol Back Android aman) | **Terpasang** (M4, `v0.5.0`) |
| F-16 | Impor CSV Anki (`docs/NTJ_N5_anki_id.csv` lokal pribadi, parser RFC 4180, drill per Bab Kotoba) | **Terpasang** (`v0.2.1`–`v0.2.7`) |
| F-17 | **DeepSeek AI Opsional (BYOK):** Generate kartu bab, mnemonik tunggal & **Batch AI (15/chunk)**, kalimat+furigana, trik bedakan kanji, soal partikel | **Terpasang** (`v0.4.1`–`v0.9.1`) |
| F-18 | **Dual SRS: FSRS Adaptif** (DSR Model, target retensi 90%) yang diturunkan dari event log yang sama | **Terpasang** (`v0.6.0`) |
| F-19 | **Active Recall Stage 2+:** Kalimat Cloze (`ClozeSentence`), Mode Ketik Romaji→Hiragana IME (`TypingReading`), *Recall First* | **Terpasang** (`v0.6.0`) |
| F-20 | **Pengingat Harian Offline 14-Hari** + *Smart Auto-Skip* saat sudah latihan | **Terpasang** (`v0.7.0`–`v0.8.0`) |
| F-21 | **Unified Subset SRS + Bulk Known (`✓ Tandai Semua Hafal` / Multi-Select CAB)** untuk Kotoba, Kana, & Kanji | **Terpasang** (`v0.7.0`–`v0.9.1`) |
| F-22 | **Mode Motor (*Audio Shadowing* Native Android):** `ForegroundService`, `MediaSession`, kecepatan terpisah `JP`/`ID`, streak ≥ 5 kartu | **Terpasang** (`v0.9.0`) |
| F-23 | **149 Komponen Kanji Ber-Furigana & Bersuara** + **Kanji Confuser** + **`CONTOH KOTOBA`** tap-to-speak | **Terpasang** (`v0.9.0`–`v0.9.1`) |
| F-24 | **Partikel N5:** Panduan 12 partikel inti + 36 soal `ParticleCloze` bebas ambigu | **Terpasang** (`v0.9.0`) |
| F-25 | **Navigasi Flashcard Detail Kartu:** `‹ Sebelumnya / Berikutnya ›`, *swipe* horizontal, auto-TTS, `✓ Hafal & Lanjut ›` | **Terpasang** (`v0.9.1`) |
| F-26 | **Tab Progres:** heatmap 16 minggu, jatuh tempo 7 hari, hafal per jenis, retensi 30 hari, daftar kartu lemah (dengan `tertukar dengan <kanji>` bila pernah salah pilih kanji, D-035) + `Latih semua` (angka dihitung dari event log `reviews`) | **Terpasang** (`v0.10.1`) |
| F-27 | **Beranda satu-CTA** (D-033): chip streak, kartu *Hari Ini*, `Lanjutkan sesi` / `Mulai latihan`, banner kartu lemah, tombol cepat `Mode Motor · Dengar · Kilat 5 soal`, nav 4 tab | **Terpasang** (`v0.10.1`) |
| F-28 | **Pengaturan ringkas** (suara, jadwal pengingat, CSV & Backup, Tentang dilipat) + daftar suara TTS satu baris per suara (varian `-local`/`-network` digabung, alias `-language` disembunyikan) | **Terpasang** (`v0.10.1`) |
| F-29 | **Status belajar di Detail Kartu:** tahap, jadwal ulang berikutnya (tanggal lokal), jumlah latihan, peluang ingat (FSRS) | **LULUS** (`v0.11.0`) |
| F-30 | **Kanji di kata ini:** chip tiap kanji dalam kotoba, membuka Detail Kanji dan kembali ke kotoba | **LULUS** (`v0.11.0`) |
| F-31 | **Akurasi per partikel** di Progres (dari soal bank partikel) + latih partikel terlemah | **LULUS** (`v0.11.0`) |
| F-32 | **Backup otomatis mingguan** setelah sesi selesai ke `Dokumen/Kotodama` (3 berkas terakhir), bisa dimatikan, ada "Backup sekarang" | **LULUS** (`v0.11.1`) |
| F-33 | **Target tanggal JLPT** (N5, atau N4 termasuk N5): hitung mundur, kartu belum dipelajari, saran kartu baru per hari; tanggal terpisah per level (`v0.11.2`) | **LULUS** (`v0.11.1`) |
| F-34 | **Latihan pasangan tertukar:** pilihan salah dicatat untuk kana, kanji, dan kotoba; dua kartu dilatih berurutan, saling jadi opsi, tanpa mengubah SRS | **LULUS** (`v0.11.1`) |
| F-35 | **Mode Motor tanya-jawab:** arti dulu, jeda menjawab, lalu bahasa Jepang; jawaban disembunyikan di layar, mini player, dan notifikasi sampai dibacakan | **LULUS** (`v0.11.1`) |
| F-36 | **Paket pribadi (CSV):** arti, contoh, terjemahan, dan catatan dari berkas milik pengguna menimpa kotoba bawaan N5/N4 yang cocok; guid tetap; tersimpan di tabel `private_packs`, tidak ikut Backup JSON. Arti kata tampil di umpan balik | **LULUS** (`v0.11.3`) |
| F-37 | **Terjemahan contoh bawaan:** 1.288 kalimat contoh kotoba diterjemahkan ke bahasa Indonesia langsung dari bahasa Jepangnya (`content-src/seed/example-id.json`), berstatus draf sampai diperiksa | **LULUS** (`v0.11.4`) |
| F-38 | **Cek pembaruan:** saat dibuka (bisa dimatikan) atau lewat tombol, aplikasi membandingkan rilis terbaru GitHub dengan versinya; bila lebih baru, tombol unduh membuka APK di browser. Pemasangan dikonfirmasi pengguna | **LULUS** (`v0.11.4`) |
| F-39 | **Kata dari deck:** kata paket pribadi yang tidak ada di daftar bawaan ditambahkan sebagai kartu (guid sama dengan impor CSV); ejaan kana digabung ke kata bawaan bila artinya sejalan; salinan hasil impor CSV tidak tampil ganda; saklar `Hanya kata dari deckku` menyembunyikan kotoba bawaan di luar deck untuk level yang terpasang. Kartu paket tidak masuk Backup JSON | **LULUS** (`v0.11.6`) |
| F-40 | **Batalkan jawaban:** dicabut sebelum rilis; jawaban pertama final (D-042) | Dibatalkan (`v0.11.7`) |
| F-41 | **Drill konjugasi:** kata kerja dan kata sifat diubah ke bentuk ます, て, ない, た; item SRS terpisah per bentuk; jawaban pertama masuk SRS, ulang salah tidak (D-043) | Selesai di kode (`v0.12.0`) |
| F-42 | **Pola kalimat N5:** 22 kalimat rumpang asli milik proyek untuk 11 pola, masuk SRS | Selesai di kode (`v0.12.0`) |
| F-15 | PWA persisten + offline penuh di browser desktop/mobile | **M5 (Berikutnya)** |
| B-10 | Ekspansi konten JLPT N3+ | **Backlog** |

---

## 5. Konten dan Sumber Data

| Konten | Sumber | Lisensi | Catatan |
| :--- | :--- | :--- | :--- |
| Kana (208) | `content-src/seed/kana.json` | Milik proyek (MIT) | 104 Hiragana + 104 Katakana |
| Kanji (307) & Kotoba (1.304) N5/N4 | **OpenJLPT** (`evanclan/OpenJLPT`) | CC BY-SA 4.0 | Hulu: JMdict, KANJIDIC2 (EDRDG) & Tatoeba |
| Arti Indonesia (1.611) | `content-src/seed/id-meanings.json` | Milik proyek | 100% terjemahan Bahasa Indonesia terkurasi |
| Urutan Kanji (307) | `content-src/seed/kanji-deck-order.json` | Milik proyek | Urutan `#1 一` s/d `#307 公` (`D-018`) |
| Komponen Kanji (149 glyph) | `content-src/seed/kanji-components.json` | CC BY-SA 4.0 (EDRDG KRADFILE) | Dilengkapi `name_id` & `reading_kana` bersuara |
| Mnemonik Kanji (307) | `content-src/seed/kanji-mnemonics.json` | Milik proyek | Gaya WaniKani-Indo 2 baris (`Visual:` + `Bacaan:`) |
| Partikel N5 (36 soal + 12 panduan) | `crates/core/src/particles.rs` | Milik proyek | Bebas jebakan ambigu, selalu deterministik |
| CSV Anki Pribadi (opsional lokal) | `docs/NTJ_N5_anki_id.csv` | Lokal pribadi | Tidak pernah di-commit / di-bundle ke APK |

---

## 6. Model Data

### 6.1 Konten (`crates/app/assets/content.json`, read-only)
Diserialisasi dari struct `Card` (`crates/core/src/card.rs`) dan `MnemonicEntry`:
- **`Card`:** `guid` (**IMMUTABLE**), `kind` (`kana` | `kanji` | `kotoba`), `term`, `reading_kana`, `reading_romaji`, `meaning_en`, `meaning_id`, `jlpt_source`, `jlpt_display`, `deck_order`, `tags`, `related_kotoba` (maks. 3 GUID kotoba per kanji), `components` (`KanjiComponent { glyph, name_id, reading_kana }`), `source_name`, `source_ref`, `example_jp` / `example_id` (format token `{kanji|kana}`), `mnemonic_id` (format `"Visual: ...\nBacaan: ..."`), `note`.
- Format `guid`:
  - Kana: `kotodama:kana:hira:<term>` / `kotodama:kana:kata:<term>`
  - Kanji: `kotodama:kanji:<glyph>`
  - Kotoba: `kotodama:kotoba:<term>:<reading_kana>` (atau `kotodama:kotoba:ntj:<source_guid>` untuk impor CSV)

### 6.2 Progres Pengguna (SQLite Lokal)
Didefinisikan di `migrations/001_init.sql` dan `migrations/002_custom_cards.sql` (**IMMUTABLE**):
- `reviews (id, card_guid, ts, correct, qtype, hinted, srs_counted, session_id)` — sumber kebenaran tunggal progres belajar.
- `sessions (id, started_at, ended_at, kind, state_json)` — snapshot untuk fitur *Resume* sesi.
- `settings (key, value)` — preferensi pengguna (tema, `srs_mode`, `furigana_mode`, `session_size`, `new_per_day`, jadwal notifikasi, konfigurasi Mode Motor & suara TTS, serta DeepSeek API key lokal).
- `user_notes (card_guid, note, updated_at)` — *Cerita Saya* (mnemonik pribadi/AI per kartu).
- `custom_cards (...)` — kartu hasil impor CSV Anki maupun generator DeepSeek AI.
- `schema_migrations (version, applied_at)`.

---

## 7. Algoritma SRS & Mode Belajar (`crates/core/src/srs.rs`)

Kedua algoritma diturunkan **100% deterministik** dari event log `reviews` (`srs_counted = 1`):
1. **SRS Klasik (Default):** `INTERVAL_DAYS = [1, 3, 7, 14, 30]`, `MAX_STAGE = 5`, `MASTERED_STAGE = 3`. Salah menjawab mengatur ulang ke `stage = 1`. Kartu jatuh tempo pukul 04.00 waktu lokal pada hari ke-*interval* setelah hari belajar jawaban terakhir (hari belajar berganti pukul 04.00, D-071). Kuota kartu baru, streak, dan heatmap memakai hari belajar yang sama (D-072).
2. **FSRS Adaptif:** model *Difficulty–Stability–Retrievability* (target retensi 90%) dengan keluaran `stability_days`, `difficulty`, dan `retrievability_pct`.
3. **Aksi Manual & Mode Motor:**
   - `qtype = "mark_known"` (`correct = 1`): mengangkat kartu ke `stage = MAX_STAGE` (`known_suspended = true`) agar tidak masuk antrean *due*, tanpa mengotori streak.
   - Sejak `v0.10.0`, `mark_known`, `unmark_known`, dan `reset_due` tidak dihitung sebagai latihan (streak, heatmap, "sudah belajar hari ini").
   - `qtype = "unmark_known"`: mereset status kartu kembali ke `stage = 0`.
   - `qtype = "reset_due"`: menjadwalkan ulang kartu agar muncul pada sesi berikutnya (`stage = 1`, `is_due = true`).
   - `qtype = "commute_shadow"` (`srs_counted = 0`): dicatat oleh **Mode Motor** ketika total kartu selesai `>= 5` sehingga menghitung **streak** & mengaktifkan *auto-skip* pengingat harian.

---

## 8. Mesin Drill & Tipe Soal (`QType`)

`crates/core/src/card.rs` & `drill.rs` mendukung seluruh `QType` berikut:
- **Kana:** `kana_to_romaji`, `romaji_to_kana` (dengan pengecualian aman untuk kasus `ji/zu`: `ぢ/づ/ヂ/ヅ`).
- **Kanji:** `kanji_to_meaning`, `kanji_to_reading`, `kanji_in_word_reading` (menyorot kanji target di dalam kata utuh), `meaning_to_kanji`. Setelah menjawab soal Kanji, UI menampilkan hingga 3 **`CONTOH KOTOBA`** tap-to-speak dan (bila salah) kartu perbandingan 2 kolom **`KANJI TERTUKAR · BANDINGKAN`**.
- **Kotoba:** `term_to_meaning`, `meaning_to_term`, `term_to_reading`, `cloze_sentence` (Stage 2+ `【 ＿＿ 】`).
- **Partikel N5:** `particle_cloze` (36 soal kalimat rumpang bebas ambigu).
- **Audio & Active Recall:** `listening` (TTS `ja-JP`, menyembunyikan teks soal & mnemonik) dan mode input **Ketik Bacaan (Romaji → Hiragana IME)** dengan tombol fallback ke 4 opsi.
- **Sesi Default:** `session_size = 15`, `new_per_day = 10`, dengan *Recall First* (`"tap"` / `"2s"` / `"3s"` / `"off"`) dan konfirmasi keluar drill.

---

## 9. Backup & Privasi (`crates/core/src/backup.rs`)

- Format JSON `kotodama-backup` (versi `1`) mengekspor `settings`, `reviews`, `user_notes`, dan `custom_cards` (field `custom_cards` ada sejak `v0.10.0`; impor hanya menambah kartu yang belum ada di perangkat).
- **Keamanan:** `deepseek_api_key` **selalu disaring keluar** saat ekspor backup.
- Impor mendukung mode **merge** (deduplikasi `(card_guid, ts, session_id)` untuk `reviews`, `updated_at` terbaru untuk `user_notes`).

---

## 10. Alur Bisnis End-to-End (Business Flows)

### 10.1 Alur Penyusunan Sesi & Eksekusi Drill

```mermaid
flowchart TD
    A["Mulai Sesi (Beranda / Bab / Grup / Level)"] --> B{"Ada kartu Due atau\nkuota Baru > 0?"}
    B -- "Ya" --> C["Ambil Due (due_at terlama) -> Baru (maks. new_per_day)\nMode Campur: Smart Pairing kotoba terkait\nsrs_counted = 1"]
    B -- "Tidak (Subset Bab/Grup/Level)" --> D["Unified Subset SRS Fallback:\nLatihan Bebas seluruh subset\nsrs_counted = 0"]
    C --> E["Tampil Soal (Recall First bila aktif)"]
    D --> E
    E --> F["Pengguna Jawab (4 Opsi / Ketik IME)"]
    F --> G["Simpan ke reviews + sessions.state_json seketika"]
    G --> H{"Benar?"}
    H -- "Salah" --> I["Jadwalkan ulang 1x di akhir sesi (srs_counted = 0)\nJika Kanji: tampil KANJI TERTUKAR + Trik AI"]
    H -- "Benar" --> J["Umpan balik bersih + CONTOH KOTOBA (jika Kanji)"]
    I --> K{"Sisa soal?"}
    J --> K
    K -- "Ya" --> E
    K -- "Tidak" --> L["Tutup sesi (ended_at) + Ringkasan Sesi\nJika sudah latihan hari ini: auto-skip notif hari ini"]
```

- **Aturan `Leech` (Kartu Lemah):** diturunkan otomatis tanpa kolom DB baru: `!known_suspended && (recent_wrong >= 2 || (total_wrong >= 3 && !mastered))`, di mana `recent_wrong` dihitung dari 3 event `srs_counted = 1` terakhir.
- **Aturan *Anti-Manja* Furigana (`"smart"` default):** furigana pada kata/kalimat hanya disembunyikan jika kanji terkait sudah mencapai `MASTERED_STAGE`, dan tetap dapat diketuk untuk diintip sementara.

### 10.2 Alur Mode Motor (Audio Shadowing)

1. Pengguna memilih sumber playlist (`Due + Baru`, `Hafal`, atau `Semua`) dan konfigurasi (`rate` JP `0.85x–1.2x`, `id_rate` ID `1.0x–1.6x`, `pause_ms`, `repeat_jp`, `include_example`, `timer_minutes`, `voice_jp`, `voice_id`).
2. `CommuteAudioService.java` memutar tiap kartu dalam siklus: **Audio Jepang (`repeat_jp ×`) → Jeda tirukan (`pause_ms`) → Audio Arti Indonesia → [opsional Contoh Kalimat]** sambil memperbarui `MediaSession` & notifikasi layar kunci.
3. Jika headset/Bluetooth terputus (`ACTION_AUDIO_BECOMING_NOISY`), layanan otomatis **jeda**.
4. Ketika pengguna menyelesaikan **≥ 5 kartu**, aplikasi mencatat event `qtype = "commute_shadow"` (`srs_counted = 0`) ke `reviews`, sehingga **streak harian bertambah** dan memicu *Smart Auto-Skip* pengingat hari ini.

### 10.3 Alur DeepSeek AI Opsional (BYOK)

Seluruh panggilan AI bersifat *opt-in* via `kd.ai.chatJson` (`CapacitorHttp`, model `deepseek-chat` JSON mode) dan tidak pernah menghalangi alur offline:
1. **Generate Kartu Bab (`5`/`10` kartu):** di Bab Kotoba → pratinjau hasil → simpan ke `custom_cards`.
2. **Mnemonik Tunggal & Kalimat + Furigana AI:** di Detail Kartu → simpan ke `user_notes` / `custom_cards`.
3. **Batch AI Mnemonik Se-Bab / Se-Level:** memproses kartu tanpa mnemonik dalam potongan **15 kartu/chunk**, menyimpan progres per chunk via `db_save_user_notes_batch`, dan dapat dihentikan kapan saja dengan tombol `Hentikan`.
4. **Trik Bedakan Kanji Tertukar:** dipanggil saat pengguna salah menjawab soal Kanji pada kartu perbandingan `KANJI TERTUKAR`.
5. **Buat Soal Partikel AI:** menghasilkan soal `particle_cloze` tambahan dan menyimpannya lokal ke `custom_cards`.

### 10.4 Alur Pengingat Harian Offline (14-Hari + *Smart Auto-Skip*)

- Setiap perubahan jadwal di Pengaturan maupun setiap selesai latihan, `kd.notif.syncSchedule` menjadwalkan notifikasi lokal untuk **14 hari ke depan** sesuai hari aktif (`Sen–Min`) dan jam (`HH:MM`).
- Jika `has_studied_today == true` (berdasarkan `reviews` pada tanggal lokal hari ini), parameter `skip_today = true` otomatis melewati jadwal hari ini agar pengguna tidak diingatkan lagi setelah sudah berlatih.

### 10.5 Alur Navigasi Flashcard, *Bulk Known*, & Back Android

- **Telusuri → Bulk Actions:** pengguna dapat menekan `✓ Tandai Semua Hafal` untuk seluruh pool Bab/Grup/Level (konfirmasi anti-kepencet) atau masuk mode `Pilih Beberapa` (Material 3 CAB) → dieksekusi atomik via `db_insert_reviews_batch` (`qtype = "mark_known"` / `"unmark_known"`).
- **Detail Kartu Flashcard:** tombol `‹ Sebelumnya` / `Berikutnya ›`, *swipe* horizontal (dinonaktifkan saat kolom edit catatan aktif), auto-scroll ke atas + auto-TTS, dan tombol **`✓ Hafal & Lanjut ›`**.
- **Navigasi Back Android:** `detail_stack` menjaga riwayat bertingkat (Kanji → Kata Terkait → kembali ke Kanji), `drill_return` mengembalikan ke Bab/Telusuri asal setelah keluar/selesai sesi, keluar di tengah Drill menampilkan konfirmasi, dan di Beranda berlaku *double-back-to-exit*.

