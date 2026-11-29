# Kotodama (`ことだま`)

**Aplikasi latihan bahasa Jepang harian (Kana, Kanji N5–N4, dan Kotoba N5–N4) yang cepat, ringan, dan 100% offline-first untuk Android.**

Kotodama dirancang agar kamu bisa membuka HP 5–10 menit setiap hari, langsung berlatih tanpa akun, tanpa iklan, dan tanpa koneksi internet — dengan jadwal pengulangan cerdas (**Spaced Repetition / SRS**) yang tersimpan aman di perangkatmu.

> **Unduh APK Android Terbaru:** [GitHub Releases (`kotodama-v*.apk`)](https://github.com/sarunk21/kotodama/releases/latest)

---

## Tampilan Aplikasi & Prototipe Interaktif

Desain **Indigo Ink (`Indigo Terang` & `Indigo Gelap`)** — kontras tinggi (WCAG AA/AAA) agar nyaman dipakai latihan lama.

> **Coba Prototipe Interaktif:** Buka [`design/prototype/index.html`](design/prototype/index.html) langsung di browser (mendukung ganti tema **Indigo Terang / Indigo Gelap** dan klik antar layar), atau buka berkas desain [`design/kotodama.figcraft`](design/kotodama.figcraft) di FigCraft.

| Beranda | Drill Soal | Umpan Balik & SRS |
| :---: | :---: | :---: |
| ![Beranda](design/exports/screens/01%20Beranda.png) | ![Drill](design/exports/screens/02%20Drill.png) | ![Umpan Balik](design/exports/screens/03%20Drill%20%E2%80%94%20Umpan%20Balik.png) |

| Telusuri Koleksi | Detail Kartu | Pengaturan & Backup |
| :---: | :---: | :---: |
| ![Telusuri](design/exports/screens/05%20Telusuri.png) | ![Detail Kartu](design/exports/screens/06%20Detail%20Kartu.png) | ![Pengaturan](design/exports/screens/07%20Pengaturan.png) |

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

### 3. 307 Kanji N5–N4 + Komponen Kanji + *Kanji dalam Kata*
- Diurutkan sesuai progres belajar alami (`#1 一` hingga `#307 公`), lengkap dengan **Komponen/Radikal Kanji Bahasa Indonesia** (berbasis EDRDG KRADFILE), info Onyomi, Kunyomi, jumlah goresan, serta tautan **Kata Terkait**.
- **Soal *Kanji dalam Kata*:** melatih cara baca Kanji langsung di dalam kosakata nyata dengan pengecoh cerdas (radikal & jumlah goresan serupa).

### 4. 1.304 Kotoba Bahasa Indonesia + Furigana `<ruby>` + Impor CSV Anki
- Seluruh 307 Kanji dan 1.304 Kotoba bawaan sudah tersedia dalam **Bahasa Indonesia** dan bekerja 100% offline.
- **Kalimat Contoh & Furigana:** tampilkan bacaan furigana di atas Kanji dengan mode **`Selalu` · `Ketuk` · `Mati`** plus tombol pelafalan suara Jepang (TTS).
- **Impor CSV Anki & Drill per Bab:** impor dek kosakata pribadimu dari berkas `.csv`, otomatis dikelompokkan per bab dan siap dilatih per bab.

### 5. Latihan Dengar (Listening) & Cerita Saya
- **Latihan Dengar:** dengarkan pelafalan bahasa Jepang tanpa teks soal, lalu pilih arti Bahasa Indonesia yang tepat.
- **Cerita Saya (Mnemonik Pribadi):** tulis 1 kalimat cerita untuk mengingat setiap kartu (maks. 280 karakter) — otomatis muncul saat umpan balik drill dan ikut tersimpan di Backup JSON.

### 6. Integrasi DeepSeek AI (Opsional)
- Masukkan API Key DeepSeek milikmu sendiri di menu **Pengaturan** (disimpan hanya secara lokal di perangkat & **tidak pernah** ikut diekspor ke berkas Backup JSON):
  - **Generate Kartu AI per Bab:** buat 5 atau 10 kosakata baru sesuai konteks bab (dengan pratinjau sebelum disimpan untuk latihan offline).
  - **Buat Cerita Mnemonik AI:** bantu menyusun draf 1 kalimat cerita pengingat di Detail Kartu.
  - **Buat Kalimat Contoh + Furigana AI:** buat kalimat contoh natural N5–N4 lengkap dengan furigana `{kanji|kana}` dan terjemahan Indonesia.

### 7. Pengingat Harian Pintar (Offline), Latihan Terpadu, & Privasi Penuh
- **Notifikasi Pengingat Pintar (Offline Auto-Skip):** atur jam pengingat (`HH:MM`), hari aktif (`Sen–Min`), pesan pengingat sendiri, dan tombol **`Tes Notifikasi`** langsung dari Pengaturan tanpa server. Otomatis melewati jadwal hari ini bila kamu sudah mengerjakan minimal 1 soal latihan.
- **Latihan SRS Terpadu & Progres 2-Lapis:** 1 tombol **`Latih`** di **Kotoba (per Bab)**, **Kana (per Grup)**, dan **Kanji (N5/N4/Semua)** yang selalu menambah progress SRS + bar progres 2-lapis (*Hafal* + *Sedang Dipelajari*).
- **Mode Pilih Banyak (Material 3) & Skip Permanen Hafal:** tandai atau batalkan status hafal banyak kartu sekaligus di Grid Kana, Grid Kanji, maupun Bab Kotoba (dengan shortcut **`Belum Hafal`** & sheet konfirmasi anti kepencet). Kartu yang ditandai hafal otomatis dilewati permanen dari drill hingga dibatalkan.
- **UI Ringkas (Progressive Disclosure) & Kunci Portrait:** Beranda lebih ringkas dengan quick-tile 2-kolom, catatan & AI di Detail Kartu serta Preferensi Lanjutan di Pengaturan terlipat rapi hingga dibutuhkan, dan orientasi layar Android terkunci di Portrait.
- **Tanpa akun & tanpa server:** seluruh progres belajar, catatan pribadi, dan kartu kustom tersimpan lokal di perangkat.
- **Ekspor & Impor Backup JSON:** pindahkan atau gabungkan progres belajarmu kapan saja antar perangkat tanpa kehilangan riwayat.

---

## Dokumentasi & Lisensi

- **Sumber Data & Atribusi:** [docs/SOURCES.md](docs/SOURCES.md) — OpenJLPT & EDRDG JMdict/KANJIDIC2 (**CC BY-SA 4.0**), Tatoeba (**CC BY 2.0 FR**).
- **Sistem Desain & Spesifikasi:** [docs/DESIGN.md](docs/DESIGN.md) · [docs/SPEC.md](docs/SPEC.md) · [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md)
- **Panduan Build untuk Developer:** [docs/BUILDING.md](docs/BUILDING.md)
- **Lisensi Kode:** [MIT License](LICENSE)
