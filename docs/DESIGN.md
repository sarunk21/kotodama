| `14` | `14 Drill Kanji — Umpan Balik` | App bar alat, banner `Belum tepat`, modul *Jawaban / Pilihanmu* berdampingan (`待` vs `持`), *Contoh kotoba* dengan suara, baris *Cerita Saya untuk 待*, CTA `Lanjut` || `13` | `13 Detail Kanji` | Papan nama (level, bacaan kun/on, kanji besar, goresan + radikal, `Dengar`) dengan pita posisi `1/307` dan kanji berikutnya, modul `Arti`, `Komponen kanji`, `Cara mengingat` 2 baris, & `Catatan` || `09` | `09 Impor Selesai` | Papan nama stasiun (180 px), `623 kartu ditambahkan`, keterangan progres lama utuh, CTA `Latihan sekarang` || `15` | `15 Progres` | Kartu *Target ujian JLPT* di atas (N5/N4, tanggal, sisa kartu, laju), jatuh tempo 7 hari, hafal per jenis + retensi 30 hari. Bagian bawah ada di layar `22` || `06` | `06 Detail Kartu` | Papan nama (lingkaran level, bacaan, kata besar, romaji, `Dengar`) dengan pita *Pindah kartu* (kartu sebelumnya, posisi `2/16`, berikutnya), modul *Arti* + contoh kalimat, baris catatan & AI, status SRS, footer `Tandai hafal` + `Hafal & lanjut` || `05` | `05 Telusuri` | Pencarian, 6 pil filter geser (`Semua · Kana · Kanji · Kotoba · Pola · Lemah`; pil aktif berlatar lembut dengan garis indigo 2 px), badge jumlah + `Pilih`, baris modul dengan tangga tahap SRS (kotak `st0..st4`) || `04` | `04 Ringkasan Sesi` | Modul skor (`22 dari 24 benar`, menit, kemajuan rute + status jadwal), modul *Perlu diulang*, estimasi besok, CTA `Ulangi N kartu salah` + `Ke Beranda` || `03` | `03 Drill — Umpan Balik` | Banner `Belum tepat` + catatan kartu diulang, modul *Jawaban / Pilihanmu* berdampingan, *Contoh kalimat* dengan furigana, baris *Cerita Saya untuk …*, CTA `Lanjut` || `02` | `02 Drill` | App bar alat (tutup, progres, `7 dari 24`), bingkai soal (tahap SRS + `Dengar`, kata besar, pertanyaan), 4 opsi bernomor, dan tombol teks `Saya belum tahu` || `01` | `01 Beranda` | Papan Stasiun: chip streak, modul *Jalur ke JLPT N5* (rute 4 stasiun Kana, Kanji, Kotoba, Ujian + status *Sesuai jadwal*), papan *Hari ini* (jumlah kartu, estimasi menit, pita *Kemarin / Besok*, satu CTA `Mulai latihan`), dan modul *Latihan lain* (kartu lemah, `Latihan bebas`, `Mode Motor`, `Pola dan partikel`) |# DESIGN.md — Sistem Desain & Prototipe Kotodama (`Indigo Ink · v0.12.1`)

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

### Token tambahan Papan Stasiun
| Token | Terang | Gelap | Pakai |
| :--- | :--- | :--- | :--- |
| `--band` | `#234AA0` | `#2B57B8` | Pita papan nama dan papan *Hari ini* |
| `--line-strong` | `#C7D2E3` | `#34415E` | Garis stasiun rute, kotak nomor opsi |
| `--weak` / `--weak-soft` | `#8F1F1F` / `#FBEBEB` | `#FFA0A0` / `#2D171A` | Kartu lemah, jawaban salah |
| `--st0..--st4` | `#DCE3EE #B9C8E6 #86A2DA #3666CF #234AA0` | `#26334B #2E4470 #4A6BB0 #6B9BFF #8AB0FF` | Tangga tahap SRS (kotak, bukan titik) |

Modul datar: garis 1 px, sudut 10 px, tanpa bayangan. Ilustrasi garis hanya lima (papan nama, rel kosong, karcis, kereta tiba, buku catatan) dan hanya di momen pertama, kosong, selesai, atau galat.

---

## 3. Safe Layout & Grid Mobile (`390 × 844 px`)

- **Top Safe Area:** `48 px` (`y: 0..48`) — hanya status bar, bebas elemen interaktif.
- **App Bar:** `56 px` (`y: 48..104`) — tombol kembali/tutup minimal `44×44 px`.
- **Content Safe Zone:** gutter kiri-kanan `20 px` (`contentW = 350 px`).
- **Bottom Nav:** `64 px` (`y: 746..810`), 4 tab (*Beranda, Telusuri, Progres, Pengaturan*). Disembunyikan pada layar Drill, Mode Motor, Detail Kartu, Impor CSV, dan Pengantar.
- **Mini-Player Mode Motor:** mengambang solid `--primary` tepat di atas Bottom Nav (`bottom: 76 px`) ketika sesi audio aktif; tinggi `56 px` dengan tombol putar/jeda dan hentikan `44×44 px` (bernama untuk pembaca layar).
- **Bottom Safe Area:** `34 px` (`y: 810..844`) — area gesture bar Android.

---

## 4. Sistem Ikon & App Launcher Icon

- **Ikon UI:** 12+ ikon SVG outline `24×24 px` (`strokeWeight: 1.8`, `round` cap/join) dibangun di `DS-02`.
- **App Launcher Icon (`design/build-android-icons.js`):** karakter `あ` putih `#FFFFFF` di atas latar `#2B57B8` (Indigo Ink) dalam zona aman 66% *Android Adaptive Icon* (5 densitas mipmap).

---

## 5. Katalog Layar Mobile (redesign Papan Stasiun: 22 layar)

| Layar | Nama | Ringkasan Komponen |
| :--- | :--- | :--- |
| `01` | `01 Beranda` | Chip *N hari berturut*, modul *Jalur ke JLPT*, papan *Hari ini* (pita *Kemarin* / *Besok*, satu tombol *Mulai latihan*), lalu baris *kartu lemah* (bila ada), *Mode Motor*, *Pola dan partikel*, *Latihan bebas* |
| `02` | `02 Drill` | Bilah alat (tutup + progres), tahap SRS, soal, 4 pilihan satu kolom, *Saya belum tahu* |
| `03` | `03 Drill — Umpan Balik` | Banner *Belum tepat*, *Jawaban* dan *Pilihanmu* berdampingan, contoh kalimat, baris *Cerita Saya*, tombol *Lanjut* |
| `04` | `04 Ringkasan Sesi` | *Ringkasan*: skor, waktu, bar per jenis, daftar *Perlu diulang* (dengan *tertukar dengan*), perkiraan besok, *Ulangi N kartu salah* dan *Ke Beranda* |
| `05` | `05 Telusuri` | Pencarian, 6 filter, kata panduan + *urut bacaan*, daftar datar (istilah + arti, tahap + 5 kotak); pilih banyak lewat tekan lama |
| `06` | `06 Detail Kartu` | *Kartu*: pindah kartu *N dari M* di app bar, kartu kata (bacaan, kata, romaji, *Dengar*), arti + contoh, baris *Cerita Saya* dan *Bantuan AI*, status belajar, kanji di kata ini, satu tombol *Tandai hafal* |
| `07` | `07 Pengaturan` | Grup *Target* (target ujian, kartu baru per hari), *Sesi* (soal per sesi, bacakan otomatis, pengingat), *Lainnya* (tampilan, suara), lalu lanjutan, AI, data, tentang |
| `08` | `08 Impor CSV` | Pratinjau parsing RFC 4180 `623` kartu unik, banner peringatan pemakaian pribadi, & pratinjau GUID |
| `09` | `09 Impor Selesai` | Konfirmasi impor dan tombol *Mulai latihan* |
| `10` | `10 Mode Motor (Shadowing)` | Kartu diputar + kontrol (80 px / 56 px), *Cara putar* (*Dengar saja* / *Ikut bacakan*), *Sumber*, baris *Audio dan jeda* dan *Suara offline* |
| `11` | `11 Telusuri — Bab Kotoba` | Papan nama bab, bar tahap + legenda, *Latih bab ini*, baris *Tandai semua hafal* dan *Bantuan AI*, daftar kata |
| `12` | `12 Telusuri — Partikel N5` | Tab level *N5–N1*, modul *Partikel N5* (*Latih partikel* + soal AI), baris *Konjugasi* dan *Pola kalimat*, panduan 12 partikel yang bisa dibuka |
| `13` | `13 Detail Kanji` | *Kanji* (*#N dari 307*): papan nama berisi arti, *Kun* / *On* / *Goresan*, *Komponen* + kanji mirip (*Bandingkan*), *Cara mengingat* + cerita bawaan, status belajar dengan *Tandai hafal*, tombol bawah *Tulis cerita* |
| `14` | `14 Drill Kanji — Umpan Balik` | Banner `Belum tepat` + catatan *Kartu ini diulang di akhir sesi (jumlah soal +1)* + Pilihanmu/Jawaban, kartu 2 kolom **`KANJI TERTUKAR · BANDINGKAN`** (`待` vs `持` + `✨ Trik Bedakan (AI)`), **`CONTOH KOTOBA`** tap-to-speak, & CTA `Lanjut` |
| `15` | `15 Progres` | Jalur per jenis untuk level target, target ujian, retensi 30 hari, jatuh tempo 7 hari |
| `16` | `16 Telusuri — Kanji` | Segmen level, ringkasan penguasaan + *Latih kanji*, baris aksi, grid 5 kolom berwarna tahap |
| `17` | `17 Kartu baru` | Pengantar kartu sebelum diuji: papan nama (level, jenis, kata besar, `Dengar`) dengan pita kartu sebelumnya + *Kartu baru 3 dari 10*, modul fakta (Arti, Kun, On), *Contoh kotoba*, baris *Cerita Saya*, CTA `Uji kartu ini` |
| `18` | `18 Pengantar` | Pertama kali buka, tanpa app bar dan nav: ilustrasi papan nama, *Mulai dari kana* dan *Aku sudah bisa kana* |
| `19` | `19 Ringkasan, semua benar` | Ilustrasi kereta di modul skor, bar per jenis, tombol *Ke Beranda* |
| `20` | `20 Latihan bebas` | Lembar dari Beranda: jumlah soal (5/10/20), tipe (`Biasa` / `Dengar saja`), sumber (`Semua` / `Kartu lemah`), CTA `Mulai latihan` |
| `21` | `21 Kartu lemah, ajakan cerita` | Lembar setelah 8 kali salah tanpa cerita: bacaan, kata, arti, ilustrasi buku catatan, *Tulis cerita* / *Nanti saja* |
| `22` | `22 Progres, bagian bawah` | Bagian bawah Progres: kartu lemah dan *Sering tertukar*, *Level lain*, heatmap aktivitas 16 minggu |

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
