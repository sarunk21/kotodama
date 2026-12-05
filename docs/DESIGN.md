# DESIGN.md — Sistem Desain & Prototipe Kotodama (`Indigo Ink · v0.9.1`)

Dokumen ini mendefinisikan **bahasa visual** Kotodama serta cara menyinkronkan berkas desain native FigCraft (`0.18.1`) dan prototipe HTML interaktifnya.

- Berkas desain native: [design/kotodama.figcraft](../design/kotodama.figcraft)
- Skrip generator: [design/build-figcraft.js](../design/build-figcraft.js) (Node tanpa dependency eksternal)
- Pratinjau PNG: [design/exports/screens/](../design/exports/screens/) (2×, 14 layar) dan [design/exports/design-system/](../design/exports/design-system/) (3 artboard)
- Prototipe interaktif browser: [design/prototype/index.html](../design/prototype/index.html) (mendukung toggle *Indigo Terang / Indigo Gelap* & *Safe Area Overlay*)

---

## 1. Prinsip Visual

1. **Satu pengguna, satu tangan, offline.** Target sentuh minimal `44×44 px`, CTA utama `50–52 px` di zona ibu jari bawah, orientasi *Portrait-locked*.
2. **Nyaman untuk sesi panjang (**Indigo Ink**).** Mode default **Indigo Terang** (`#F4F6FA` / `#FFFFFF` / `#2B57B8`) bersih dan berfokus tinggi; **Indigo Gelap** (`#0E131D` / `#161E2E` / `#3D6EE6`) bebas silau di malam hari.
3. **Karakter Jepang adalah bintang.** Kana dan Kanji tampil besar (`46–68 px`); `<ruby>` furigana memiliki `line-height` memadai agar tidak terpotong; mode **Anti-Manja** menyembunyikan furigana hanya pada Kanji yang sudah dihafal (`5/5`).
4. **Umpan balik multi-modal.** Benar/salah selalu menggabungkan **ikon vektor + teks + warna**, dan setelah menjawab soal pilihan ganda, 4 tombol opsi disembunyikan agar layar umpan balik bersih.
5. **Progressive Disclosure.** Pengaturan lanjutan, kartu AI, dan editor *Cerita Saya* terlipat rapi hingga dibutuhkan.
6. **Performa WebView 60 fps.** Tanpa `backdrop-filter` atau bayangan berat pada daftar gulir.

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
- **Bottom Nav:** `64 px` (`y: 746..810`), 3 tab (*Beranda, Telusuri, Pengaturan*). Disembunyikan pada layar Drill, Mode Motor, Detail Kartu, dan Impor CSV.
- **Mini-Player Mode Motor:** mengambang solid `--primary` tepat di atas Bottom Nav (`bottom: 76 px`) ketika sesi audio aktif.
- **Bottom Safe Area:** `34 px` (`y: 810..844`) — area gesture bar Android.

---

## 4. Sistem Ikon & App Launcher Icon

- **Ikon UI:** 12+ ikon SVG outline `24×24 px` (`strokeWeight: 1.8`, `round` cap/join) dibangun di `DS-02`.
- **App Launcher Icon (`design/build-android-icons.js`):** karakter `あ` putih `#FFFFFF` di atas latar `#2B57B8` (Indigo Ink) dalam zona aman 66% *Android Adaptive Icon* (5 densitas mipmap).

---

## 5. Katalog 14 Layar Mobile (`v0.9.1`)

| Layar | Nama | Ringkasan Komponen |
| :--- | :--- | :--- |
| `01` | `01 Beranda` | Kicker `ことだま`, banner *Lanjutkan Sesi*, 3 StatTile, *Sesi Harian* (`15 soal` + bar progres 2-lapis), 2 quick tile (`Mode Motor` & `Drill Pendengaran`), & **Mini-Player Mode Motor** |
| `02` | `02 Drill` | Progress bar sesi, kartu soal bersih, tombol `Dengar`, & 4 opsi pilihan ganda 1 kolom |
| `03` | `03 Drill — Umpan Balik` | Banner Benar + speaker, kartu detail term, *Cerita Saya*, contoh kalimat `<ruby>` + CTA `Lanjut` (opsi MCQ disembunyikan) |
| `04` | `04 Ringkasan Sesi` | Skor akhir, daftar kartu yang salah, CTA `Ulangi`, `Mulai Sesi Baru`, & `Kembali ke Beranda` |
| `05` | `05 Telusuri` | Pencarian, 5 pil filter (`Semua · Kana · Kanji · Kotoba · Partikel`), badge `✓ Pilih`, daftar kartu + indikator SRS 5 titik |
| `06` | `06 Detail Kartu` | Bar flashcard `‹ Sebelumnya · 2 / 16 · Berikutnya ›`, hero `<ruby>` + `Dengar`, info Anti-Manja, `Cerita Saya`, & footer `Tandai Sudah Hafal` + `✓ Hafal & Lanjut ›` |
| `07` | `07 Pengaturan` | Badge `v0.9.1`, Tema Indigo, TTS otomatis, *Pengingat Harian (Offline)* + pil auto-skip, & accordion `Preferensi Lanjutan` / `AI Generator` |
| `08` | `08 Impor CSV` | Pratinjau parsing RFC 4180 `623` kartu unik, banner peringatan pemakaian pribadi, & pratinjau GUID |
| `09` | `09 Impor Selesai` | Konfirmasi simpan ke SQLite lokal & tombol kembali berlatih |
| `10` | `10 Mode Motor (Shadowing)` | Hero kartu aktif (`味 · あじ · rasa`), indikator fase `Jeda tirukan…`, kontrol `⏮ / ⏸ Jeda / ⏭`, chip kecepatan `JP 1.0x` / `ID 1.2x` + `Timer`, & panel pengaturan audio |
| `11` | `11 Telusuri — Bab Kotoba` | Header `PELAJARAN 05`, bar progres 2-lapis, CTA `Latih Bab Ini`, aksi ganda `✓ Tandai Semua Hafal` + `Pilih Beberapa`, `✨ Buat Mnemonik AI Se-Bab`, & daftar kartu bab |
| `12` | `12 Telusuri — Partikel N5` | Kartu hero `Latih Partikel N5 (36 soal)` + `✨ Buat Soal Partikel AI`, serta daftar `PANDUAN 12 PARTIKEL INTI N5` bebas overflow |
| `13` | `13 Detail Kanji` | Bar flashcard `‹ Sebelumnya / Berikutnya ›`, hero Kanji `休`, **`KOMPONEN KANJI`** ber-furigana + speaker, **`JEMBATAN KELEDAI`** 2 baris (`👁️ VISUAL ARTI` & `🔊 JEMBATAN BACAAN`), & `KATA TERKAIT` |
| `14` | `14 Drill Kanji — Umpan Balik` | Banner `Salah · Pilihanmu: ...`, kartu 2 kolom **`KANJI TERTUKAR · BANDINGKAN`** (`待` vs `持` + `✨ Trik Bedakan (AI)`), **`CONTOH KOTOBA`** tap-to-speak, & CTA `Lanjut` |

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
