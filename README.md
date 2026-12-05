# Kotodama (`ことだま`)

**Aplikasi latihan bahasa Jepang harian (Kana, Kanji N5–N4, dan Kotoba N5–N4) yang cepat, ringan, dan 100% offline-first untuk Android.**

Kotodama dirancang agar kamu bisa membuka HP 5–10 menit setiap hari, langsung berlatih tanpa akun, tanpa iklan, dan tanpa koneksi internet — dengan jadwal pengulangan cerdas (**Spaced Repetition / SRS**) yang tersimpan aman di perangkatmu.

> **Unduh APK Android Terbaru:** [GitHub Releases (`kotodama-v*.apk`)](https://github.com/sarunk21/kotodama/releases/latest)

---

## Tampilan Aplikasi & Prototipe Interaktif

Desain **Indigo Ink (`Indigo Terang` & `Indigo Gelap`)** — kontras tinggi (WCAG AA/AAA) agar nyaman dipakai latihan lama.

> **Coba Prototipe Interaktif:** Buka [`design/prototype/index.html`](design/prototype/index.html) langsung di browser (mendukung ganti tema **Indigo Terang / Indigo Gelap** dan klik antar layar), atau buka berkas desain [`design/kotodama.figcraft`](design/kotodama.figcraft) di FigCraft.

| Beranda & Mini-Player | Mode Motor (Shadowing) | Detail Kanji & Mnemonik |
| :---: | :---: | :---: |
| ![Beranda](design/exports/screens/01%20Beranda.png) | ![Mode Motor](design/exports/screens/10%20Mode%20Motor%20%28Shadowing%29.png) | ![Detail Kanji](design/exports/screens/13%20Detail%20Kanji.png) |

| Telusuri Koleksi | Partikel N5 | Kanji Confuser & Contoh |
| :---: | :---: | :---: |
| ![Telusuri](design/exports/screens/05%20Telusuri.png) | ![Partikel N5](design/exports/screens/12%20Telusuri%20%E2%80%94%20Partikel%20N5.png) | ![Kanji Umpan Balik](design/exports/screens/14%20Drill%20Kanji%20%E2%80%94%20Umpan%20Balik.png) |

---

## Apa yang Bisa Dilakukan Kotodama?

### 1. Latihan Harian Terarah (SRS Klasik & FSRS Adaptif + Active Recall)
- **4 Mode Latihan:** `Campur`, `Kana`, `Kanji`, dan `Kotoba` — lengkap dengan filter level **JLPT N5 / N4** serta sub-filter **Hiragana / Katakana**.
- **2 Pilihan Algoritma SRS:** **Klasik (`1 · 3 · 7 · 14 · 30` hari)** atau **FSRS Adaptif (DSR Model, target retensi 90%)** yang bisa diganti kapan saja di Pengaturan tanpa kehilangan riwayat belajar.
- **Active Recall Progresif (Stage 2+):** kartu Kotoba yang mulai dihafal naik level ke **Cloze Kalimat (`【 ＿＿ 】`)** dengan furigana kata lain tetap terjaga, plus opsi **Mode Ketik Bacaan (Romaji → Hiragana live)** gaya WaniKani lengkap dengan tombol fallback **Tampilkan 4 Opsi**.
- **Mode *Ingat Dulu* (Recall First):** sembunyikan 4 opsi jawaban terlebih dahulu (`Mati · Ketuk · 2 dtk · 3 dtk`) supaya otak benar-benar mengingat sebelum menebak.
- **Navigasi Aman & Kontekstual:** sheet konfirmasi keluar drill agar tidak salah *swipe back*, serta ringkasan sesi yang otomatis mengembalikanmu ke bab pelajaran asal.

### 2. Tabel Gojūon Kana Autentik (208 Kartu)
- Dikelompokkan rapi menjadi **`Dasar 46`**, **`Dakuten 25`**, dan **`Yōon 33`** untuk Hiragana & Katakana, lengkap dengan header kolom vokal (`A·I·U·E·O` / `YA·YU·YO`) dan celah kosong autentik pada baris `Y/W/N`.
- Langsung tekan **`Latih Grup Ini`** untuk melatih satu grup spesifik.

### 3. 307 Kanji N5–N4 + Komponen Bersuara + 307 Mnemonik Visual & Bacaan + Contoh Kotoba
- Diurutkan sesuai progres belajar alami (`#1 一` hingga `#307 公`), lengkap dengan **Komponen/Radikal Kanji Ber-Furigana & Bersuara (149/149 glyph)** (berbasis EDRDG KRADFILE), info Onyomi, Kunyomi, jumlah goresan, serta tautan **Kata Terkait**.
- **307 Jembatan Keledai WaniKani-Indo (100% Offline):** setiap Kanji N5 & N4 kini memiliki kotak 2 baris **`👁️ VISUAL ARTI`** (cerita visual bentuk/komponen) + **`🔊 JEMBATAN BACAAN`** (asosiasi bunyi kata Indonesia).
- **Soal *Kanji dalam Kata*, Kanji Confuser, & `CONTOH KOTOBA`:** saat salah memilih Kanji, muncul perbandingan 2 kolom **`KANJI TERTUKAR · BANDINGKAN`** + tombol **`✨ Trik Bedakan (AI)`**; setelah menjawab soal Kanji, tampil maks. 3 **`CONTOH KOTOBA`** pemakai Kanji tersebut yang langsung berbunyi saat diketuk.

### 4. 1.304 Kotoba Bahasa Indonesia + Furigana Anti-Manja + Partikel N5 + Impor CSV Anki
- Seluruh 307 Kanji dan 1.304 Kotoba bawaan sudah tersedia dalam **Bahasa Indonesia** dan bekerja 100% offline.
- **Furigana Pintar (*Anti-Manja*, default):** otomatis menyembunyikan furigana pada Kanji yang sudah dihafal penuh (`5/5`) sambil mempertahankan furigana pada Kanji yang belum dihafal — tetap bisa diketuk untuk intip (atau ubah ke `Selalu · Ketuk · Mati`).
- **Latihan Partikel N5 (`Telusuri → Partikel`):** panduan 12 partikel inti N5 + 36 soal kalimat rumpang (`【 ＿＿ 】`) bebas jebakan ambigu + integrasi Stage 2+ dan generator opsional **`✨ Buat Soal Partikel AI`** offline.
- **Impor CSV Anki & Drill per Bab:** impor dek kosakata pribadimu dari berkas `.csv`, otomatis dikelompokkan per bab dan siap dilatih per bab.

### 5. Mode Motor (Audio Shadowing), Latihan Dengar, & Pemilih Suara TTS
- **Mode Motor (*Audio Shadowing* Native Android):** pemutar audio *hands-free* untuk layar mati & tombol headset/intercom helm (`ForegroundService` + `MediaSession`) dengan pola **Jepang → Jeda tirukan → Arti Indo**, kecepatan terpisah **Jepang (`0.85x–1.2x`)** & **Indonesia (`1.0x–1.6x`)**, *sleep timer*, auto-pause saat Bluetooth terputus, dan streak otomatis setelah ≥ 5 kartu.
- **Pemilih Suara TTS Lokal (Jepang & Indonesia):** pilih karakter suara offline bawaan HP + tombol **`Tes`** langsung di Pengaturan.
- **Latihan Dengar & Cerita Saya:** dengarkan pelafalan bahasa Jepang tanpa teks soal, serta tulis 1 kalimat mnemonik pribadi (maks. 280 karakter) yang ikut tersimpan di Backup JSON.

### 6. Integrasi DeepSeek AI (Opsional)
- Masukkan API Key DeepSeek milikmu sendiri di menu **Pengaturan** (disimpan hanya secara lokal di perangkat & **tidak pernah** ikut diekspor ke berkas Backup JSON):
  - **Generate Kartu AI per Bab & Mnemonik AI Massal (Batch 15/chunk):** buat 5 atau 10 kosakata baru per bab, atau buat mnemonik gaya **`👁️ Visual Arti` + `🔊 Jembatan Bacaan`** secara massal untuk seluruh Bab Kotoba maupun Kanji N5/N4 dengan progres *live* dan penyimpanan per batch ke SQLite.
  - **Buat Cerita Mnemonik AI:** bantu menyusun draf 1 kalimat cerita pengingat di Detail Kartu.
  - **Buat Kalimat Contoh + Furigana AI:** buat kalimat contoh natural N5–N4 lengkap dengan furigana `{kanji|kana}` dan terjemahan Indonesia.

### 7. Pengingat Harian Pintar (Offline), Latihan Terpadu, & Privasi Penuh
- **Notifikasi Pengingat Pintar (Offline Auto-Skip):** atur jam pengingat (`HH:MM`), hari aktif (`Sen–Min`), pesan pengingat sendiri, dan tombol **`Tes Notifikasi`** langsung dari Pengaturan tanpa server. Otomatis melewati jadwal hari ini bila kamu sudah mengerjakan minimal 1 soal latihan.
- **Latihan SRS Terpadu & Progres 2-Lapis:** 1 tombol **`Latih`** di **Kotoba (per Bab)**, **Kana (per Grup)**, dan **Kanji (N5/N4/Semua)** yang selalu menambah progress SRS + bar progres 2-lapis (*Hafal* + *Sedang Dipelajari*).
- **Mode Pilih Banyak, Tandai Semua Hafal, & Flashcard Detail Kartu:** tandai atau batalkan status hafal seluruh isi Bab Kotoba, Grup Kana, atau Level Kanji sekaligus (`✓ Tandai Semua Hafal` / `Pilih Beberapa` dengan konfirmasi anti-kepencet), serta jelajahi Detail Kartu dengan **`‹ Sebelumnya / Berikutnya ›`**, *swipe* kiri/kanan, auto-TTS, dan tombol **`✓ Hafal & Lanjut ›`**.
- **UI Ringkas (Progressive Disclosure) & Kunci Portrait:** Beranda lebih ringkas dengan quick-tile 2-kolom, catatan & AI di Detail Kartu serta Preferensi Lanjutan di Pengaturan terlipat rapi hingga dibutuhkan, dan orientasi layar Android terkunci di Portrait.
- **Tanpa akun & tanpa server:** seluruh progres belajar, catatan pribadi, dan kartu kustom tersimpan lokal di perangkat.
- **Ekspor & Impor Backup JSON:** pindahkan atau gabungkan progres belajarmu kapan saja antar perangkat tanpa kehilangan riwayat.

---

## Dokumentasi & Lisensi

- **Sumber Data & Atribusi:** [docs/SOURCES.md](docs/SOURCES.md) — OpenJLPT & EDRDG JMdict/KANJIDIC2 (**CC BY-SA 4.0**), Tatoeba (**CC BY 2.0 FR**).
- **Sistem Desain & Spesifikasi:** [AGENTS.md](AGENTS.md) · [docs/DESIGN.md](docs/DESIGN.md) · [docs/SPEC.md](docs/SPEC.md) · [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md)
- **Panduan Build untuk Developer:** [docs/BUILDING.md](docs/BUILDING.md)
- **Lisensi Kode:** [MIT License](LICENSE)
