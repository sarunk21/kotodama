# DESIGN.md — Sistem Desain & Prototipe Kotodama (`Indigo Ink · v0.12.1`)

Dokumen ini mendefinisikan **bahasa visual** Kotodama serta cara menyinkronkan berkas desain native FigCraft (`0.18.1`) dan prototipe HTML interaktifnya.

- Berkas desain native: [design/kotodama.figcraft](../design/kotodama.figcraft)
- Skrip generator: [design/build-figcraft.js](../design/build-figcraft.js) (Node tanpa dependency eksternal)
- Pratinjau PNG: [design/exports/screens/](../design/exports/screens/) (2×, 16 artboard) dan [design/exports/design-system/](../design/exports/design-system/) (3 artboard)
- Prototipe interaktif browser: [design/prototype/index.html](../design/prototype/index.html) (mendukung toggle *Indigo Terang / Indigo Gelap* (aplikasi menambah opsi *Ikuti HP*) & *Safe Area Overlay*)

---

## 1. Prinsip Visual

1. **Satu pengguna, satu tangan, offline.** Target sentuh minimal `44×44 px` (tombol, segmen, chip, dan baris Detail), CTA utama `50–52 px` di zona ibu jari bawah, orientasi *Portrait-locked*.
2. **Nyaman untuk sesi panjang (**Indigo Ink**).** Mode default **Indigo Terang** (`#F4F6FA` / `#FFFFFF` / `#2B57B8`) bersih dan berfokus tinggi; **Indigo Gelap** (`#0E131D` / `#161E2E` / `#3D6EE6`) bebas silau di malam hari. Pengaturan › Tema warna punya tiga pilihan: *Ikuti HP* (mengikuti mode gelap sistem, berubah langsung), *Terang*, *Gelap*.
3. **Karakter Jepang adalah bintang.** Kana dan Kanji tampil besar (`46–68 px`); `<ruby>` furigana memiliki `line-height` memadai agar tidak terpotong; mode **Anti-Manja** menyembunyikan furigana hanya pada Kanji yang sudah dihafal (`5/5`).
4. **Umpan balik multi-modal.** Benar/salah selalu menggabungkan **ikon vektor + teks + warna**, dan setelah menjawab soal pilihan ganda, 4 tombol opsi disembunyikan agar layar umpan balik bersih.
5. **Progressive Disclosure.** Pengaturan lanjutan, kartu AI, dan editor *Cerita Saya* terlipat rapi hingga dibutuhkan.
6. **Performa WebView 60 fps.** Tanpa `backdrop-filter` atau bayangan berat pada daftar gulir.

7. **Font sistem (D-034).** Aplikasi memakai font bawaan HP (Roboto di Android); Inter tidak dibundel. Artboard FigCraft memakai `Roboto`, teks Jepang `Yu Gothic UI`.

---

## 2. Token Warna Resmi (`Indigo Ink`, 2 Mode)

Nama token di FigCraft dan CSS custom properties di `crates/app/index.html` / `main.rs` disamakan **1:1**:

| Token FigCraft | Indigo Terang (Default) | Indigo Gelap (Dark) | Peran |
| :--- | :--- | :--- | :--- |
| `bg/canvas` | `#F4F6FA` | `#0E131D` | Latar kanvas utama |
| `bg/surface` | `#FFFFFF` | `#161E2E` | Kartu, bottom nav, input |
| `bg/surface-alt` | `#E8EDF5` | `#202B40` | Badge, rel progres, pil aktif |
| `text/ink` | `#111827` | `#F1F5FB` | Teks utama & karakter Jepang |
| `text/muted` | `#526077` | `#96A6C0` | Kicker, label, metadata, subtitle |
| `accent/primary` | `#2B57B8` | `#3D6EE6` | Tombol CTA utama, Mini-Player Mode Motor |
| `accent/on-primary` | `#FFFFFF` | `#FFFFFF` | Teks di atas `accent/primary` |
| `accent/text` | `#234AA0` | `#8AB0FF` | Teks aksen, tautan, tab aktif |
| `accent/indicator` | `#3666CF` | `#6B9BFF` | Bar progres, indikator non-teks |
| `border/subtle` | `#DCE3EE` | `#26334B` | Border kartu `1 px` |
| `status/success` | `#1E7A56` | `#2FA372` | Border & ikon benar |
| `status/success-bg` | `#E4F4ED` | `#132B23` | Latar banner benar & pil auto-skip |
| `status/success-text` | `#14533A` | `#7BE0B3` | Teks benar |
| `status/error` | `#C63636` | `#E05252` | Border & ikon salah / peringatan |
| `status/error-bg` | `#FBEAEA` | `#2D171A` | Latar banner salah / peringatan |
| `status/error-text` | `#8F1F1F` | `#FFA0A0` | Teks salah / peringatan |

Seluruh pasangan teks & indikator UI diuji otomatis oleh `CONTRAST_CHECKS` di `design/build-figcraft.js` agar lulus **WCAG 2.1 AA/AAA**.

---

## 3. Safe Layout & Grid Mobile (`390 × 844 px`)

- **Top Safe Area:** `48 px` (`y: 0..48`) — hanya status bar, bebas elemen interaktif.
- **App Bar:** `56 px` (`y: 48..104`) — tombol kembali/tutup minimal `44×44 px`.
- **Content Safe Zone:** gutter kiri-kanan `20 px` (`contentW = 350 px`).
- **Bottom Nav:** `64 px` (`y: 746..810`), 4 tab (*Beranda, Telusuri, Progres, Pengaturan*). Disembunyikan pada layar Drill, Mode Motor, Detail Kartu, dan Impor CSV.
- **Mini-Player Mode Motor:** mengambang solid `--primary` tepat di atas Bottom Nav (`bottom: 76 px`) ketika sesi audio aktif; tinggi `56 px` dengan tombol putar/jeda dan hentikan `44×44 px` (bernama untuk pembaca layar).
- **Bottom Safe Area:** `34 px` (`y: 810..844`) — area gesture bar Android.

---

## 4. Sistem Ikon & App Launcher Icon

- **Ikon UI:** 12+ ikon SVG outline `24×24 px` (`strokeWeight: 1.8`, `round` cap/join) dibangun di `DS-02`.
- **App Launcher Icon (`design/build-android-icons.js`):** karakter `あ` putih `#FFFFFF` di atas latar `#2B57B8` (Indigo Ink) dalam zona aman 66% *Android Adaptive Icon* (5 densitas mipmap).

---

## 5. Katalog Layar Mobile (`v0.12.0`: 16 layar)

| Layar | Nama | Ringkasan Komponen |
| :--- | :--- | :--- |
| `01` | `01 Beranda` | Chip streak di app bar, kartu *Hari Ini* (jumlah siap + rincian), pemilih mode di atas satu CTA (*Lanjutkan sesi* / *Mulai latihan*), tautan *Mulai sesi baru*, banner kartu lemah, 4 ubin cepat 2×2 (`Mode Motor · Dengar · Kilat 5 soal · Tata bahasa`; yang terakhir membuka Telusuri › Pola), kartu progres ringkas, & **Mini-Player Mode Motor** |
| `02` | `02 Drill` | Progress bar sesi, kartu soal bersih, tombol `Dengar`, & 4 opsi pilihan ganda 1 kolom |
| `03` | `03 Drill — Umpan Balik` | Banner Benar + speaker, kartu detail term, *Cerita Saya*, contoh kalimat `<ruby>` + CTA `Lanjut` (opsi MCQ disembunyikan) |
| `04` | `04 Ringkasan Sesi` | Skor akhir, daftar kartu yang salah, CTA `Ulangi`, `Mulai Sesi Baru`, & `Kembali ke Beranda` |
| `05` | `05 Telusuri` | Pencarian, 6 pil filter (`Semua · Kana · Kanji · Kotoba · Partikel · Lemah`), badge jumlah + `✓ Pilih`, daftar baris kompak `66 px` (istilah + arti di kiri, tahap + 5 titik di kanan; lencana `N5` disembunyikan) |
| `06` | `06 Detail Kartu` | Bar flashcard `‹ Sebelumnya / Berikutnya ›` (tombol `44 px`, tanpa kotak pembungkus), hero + `Dengar`, kartu `ARTI` + contoh kalimat, baris `+ Catatan Pribadi & ✨ AI`, kartu status SRS, & footer `Tandai Sudah Hafal` + `✓ Hafal & Lanjut ›` |
| `07` | `07 Pengaturan` | Badge `v0.12.0`; grup *Sesi Harian* (kartu baru, ukuran sesi, tema: *Ikuti HP · Terang · Gelap*), grup suara & pengingat (`Pilih suara`, `Jadwal pengingat` dilipat), grup `Preferensi Lanjutan · AI Generator · Data (CSV & Backup) · Tentang` dilipat |
| `08` | `08 Impor CSV` | Pratinjau parsing RFC 4180 `623` kartu unik, banner peringatan pemakaian pribadi, & pratinjau GUID |
| `09` | `09 Impor Selesai` | Konfirmasi simpan ke SQLite lokal & tombol kembali berlatih |
| `10` | `10 Mode Motor (Shadowing)` | Status suara offline, hero kartu + kontrol `⏮ / ▶ / ⏭`, *Sumber Playlist* (`Dipelajari / Per Bab / Lemah`), & `Atur Audio & Timer` |
| `11` | `11 Telusuri — Bab Kotoba` | `KOLEKSI KOTOBA` + bar progres, 4 aksi (`Latih bab ini`, `Hafal semua`, `Tambah kartu (AI)`, `Cerita AI`), & daftar kartu bab |
| `12` | `12 Telusuri — Partikel N5` | Kartu `Latih partikel N5` (satu tombol utama) + `Buat soal baru (AI)`, kartu `Konjugasi & pola kalimat N5` dengan `Latih konjugasi` / `Latih pola` (sekunder), serta daftar `Panduan 12 partikel inti N5` |
| `13` | `13 Detail Kanji` | Bar flashcard, hero Kanji + goresan/radikal, kartu `ARTI` berisi `KOMPONEN KANJI`, `JEMBATAN KELEDAI` 2 baris, & `CATATAN` |
| `14` | `14 Drill Kanji — Umpan Balik` | Banner `Belum tepat` + catatan *Kartu ini diulang di akhir sesi (jumlah soal +1)* + Pilihanmu/Jawaban, kartu 2 kolom **`KANJI TERTUKAR · BANDINGKAN`** (`待` vs `持` + `✨ Trik Bedakan (AI)`), **`CONTOH KOTOBA`** tap-to-speak, & CTA `Lanjut` |
| `15` | `15 Progres` | Heatmap 16 minggu (label hari `Sen/Rab/Jum` + legenda `Sedikit–Banyak`), jatuh tempo 7 hari, hafal per jenis + retensi 30 hari (`N% dari n jawaban`), & daftar kartu lemah |
| `16` | `16 Telusuri — Kanji` | Segmen `Semua / N5 / N4`, panel aksi, & grid kanji 5 kolom |

---

## 6. Regenerasi FigCraft & Inspeksi PNG

Ikuti SOP lengkap di `.agents/skills/kotodama-figcraft-sync/SKILL.md`:

```powershell
node design/build-figcraft.js
$fc = "C:\Program Files\ArtCraft\FigCraft\figcraft-cli.exe"
& $fc run "$env:TEMP\kotodama-figcraft-script.json"
& $fc export design/kotodama.figcraft --page Screens -o design/exports/screens --format png --scale 2
& $fc export design/kotodama.figcraft --page "Design System" -o design/exports/design-system --format png
```

---

## Panduan teks antarmuka (`v0.12.0`)

- Huruf besar hanya di awal kalimat untuk judul, tombol, dan label kecil (*sentence case*). Tidak ada kicker di atas judul layar.
- Satu istilah untuk satu hal: *latihan* / *sesi* (bukan "drill"), *hafal*, *kartu lemah*, *cerita* (mnemonik).
- Tombol dimulai dengan kata kerja dan menyebut hasilnya. Konfirmasi memakai nama aksinya, bukan "Ya".
- Tanpa emoji hias dan tanpa tanda pisah panjang. Tanda `✓` hanya untuk status.
- Pesan menjelaskan apa yang terjadi dan langkah berikutnya, tanpa istilah teknis (SQLite, parsing, stage).
