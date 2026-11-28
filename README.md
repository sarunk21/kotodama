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

### 1. Latihan Harian Terarah (SRS + Recall First)
- **4 Mode Latihan:** `Campur`, `Kana`, `Kanji`, dan `Kotoba` — lengkap dengan filter level **JLPT N5 / N4** serta sub-filter **Hiragana / Katakana**.
- **Jadwal Pengulangan Cerdas (SRS):** interval `1 · 3 · 7 · 14 · 30` hari. Jawaban salah otomatis diulang 1× di akhir sesi dengan posisi opsi & arah soal yang diacak ulang.
- **Mode *Ingat Dulu* (Recall First):** sembunyikan 4 opsi jawaban terlebih dahulu (`Mati · Ketuk · 2 dtk · 3 dtk`) supaya otak benar-benar mengingat sebelum menebak.
- **Latihan Bebas & Kartu Lemah:** tetap bisa berlatih kapan saja meski kuota harian sudah selesai, atau fokus mengulang kartu yang sering salah.

### 2. Tabel Gojūon Kana Autentik (208 Kartu)
- Dikelompokkan rapi menjadi **`Dasar 46`**, **`Dakuten 25`**, dan **`Yōon 33`** untuk Hiragana & Katakana, lengkap dengan header kolom vokal (`A·I·U·E·O` / `YA·YU·YO`) dan celah kosong autentik pada baris `Y/W/N`.
- Langsung tekan **`Latih Grup Ini`** untuk melatih satu grup spesifik.

### 3. 307 Kanji N5–N4 + *Kanji dalam Kata*
- Diurutkan sesuai progres belajar alami (`#1 一` hingga `#307 公`), lengkap dengan info Onyomi, Kunyomi, Radikal, jumlah goresan, serta tautan **Kata Terkait**.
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

### 7. Privasi Penuh & Backup Mandiri
- **Tanpa akun & tanpa server:** seluruh progres belajar, catatan pribadi, dan kartu kustom tersimpan lokal di perangkat.
- **Ekspor & Impor Backup JSON:** pindahkan atau gabungkan progres belajarmu kapan saja antar perangkat tanpa kehilangan riwayat.

---

## Dokumentasi & Lisensi

- **Sumber Data & Atribusi:** [docs/SOURCES.md](docs/SOURCES.md) — OpenJLPT & EDRDG JMdict/KANJIDIC2 (**CC BY-SA 4.0**), Tatoeba (**CC BY 2.0 FR**).
- **Sistem Desain & Spesifikasi:** [docs/DESIGN.md](docs/DESIGN.md) · [docs/SPEC.md](docs/SPEC.md) · [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md)
- **Panduan Build untuk Developer:** [docs/BUILDING.md](docs/BUILDING.md)
- **Lisensi Kode:** [MIT License](LICENSE)
