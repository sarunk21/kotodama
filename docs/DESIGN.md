# Kotodama · Papan Stasiun revisi kedua

**Acuan implementasi UI berikutnya adalah [kotodama.html](../design/exports/kotodama.html).** Buka [peta cakupan aplikasi](../design/redesign/REDESIGN.md) dan [rencana implementasi](../design/redesign/PLAN-IMPLEMENTASI.md) sebelum mengubah kode. Rujukan ke mockup Desember awal pada keputusan terdahulu menjelaskan asal desain aplikasi v0.13.0.

Kotodama menempatkan beban belajar hari ini di atas jalur ujian di Beranda. Saat pengguna mulai, jalur itu menjadi penanda posisi soal. Tombol Mulai latihan, Uji kartu ini, Lanjut, dan Ulangi tetap berada di bawah agar latihan bisa dilakukan dengan satu tangan.

- [kotodama.figcraft](../design/kotodama.figcraft) memuat 134 contoh layar dan keadaan serta empat papan sistem desain. Berkas dibuat dengan FigCraft 0.21.0.
- [kotodama.html](../design/exports/kotodama.html) berisi prototipe lengkap dalam satu berkas luring. Generator menyusunnya dari [index.html](../design/prototype/index.html), data.js, boards.js dan prototype.js.
- [DESIGN.md](../design/DESIGN.md) menjelaskan komponen dan token desain. [KRITIK.md](../design/KRITIK.md) memuat kritik kedua, [indeks layer](../design/audit-layers.html) dan hasil pengujian.
- [PNG layar](../design/exports/screens/) berukuran 780 × 1688. [PNG sistem desain](../design/exports/design-system/) berukuran 1120 × 900.

Ini adalah rancangan antarmuka yang mengacu pada label dan fitur aplikasi v0.13.0. Satu layar dapat memiliki beberapa contoh respons. Prototipe memakai angka contoh, memperpendek sesi, dan tidak menjalankan SRS, layanan Android, akses berkas atau panggilan AI.

Ukuran berikut adalah target revisi kedua. Aplikasi v0.13.0 masih memakai tampilan sebelumnya. Pertahankan fitur, hitungan dan aturan penyimpanan aplikasi selama perubahan antarmuka.

## 1. Prinsip Visual

1. **Satu tangan, luring.** Pada papan Android gunakan bidang sentuh minimal `48 × 48 px` dan tombol utama setinggi `56 px` di zona ibu jari bawah. Jika lebar layar membatasi tujuh kolom kalender, pertahankan batas bawah aplikasi `44 px` dan periksa setiap target di HP.
2. **Nyaman untuk sesi panjang (**Indigo Ink**).** Mode default **Indigo Terang** (`#F4F6FA` / `#FFFFFF` / `#2B57B8`) bersih dan berfokus tinggi; **Indigo Gelap** (`#0E131D` / `#161E2E` / `#3D6EE6`) bebas silau di malam hari. Pengaturan › Tema warna punya tiga pilihan: *Ikuti HP* (mengikuti mode gelap sistem, berubah langsung), *Terang*, *Gelap*.
3. **Keterbacaan huruf Jepang.** Pada papan acuan, kata pendek pada soal menggunakan `72 px`. Beri ruang untuk furigana dan sesuaikan ukuran pada layar pendek. Pertahankan perilaku furigana sesuai pengaturan aplikasi.
4. **Umpan balik multi-modal.** Benar/salah selalu menggabungkan **ikon vektor + teks + warna**, dan setelah menjawab soal pilihan ganda, 4 tombol opsi disembunyikan agar layar umpan balik bersih.
5. **Progressive Disclosure.** Pengaturan lanjutan, kartu AI, dan editor *Cerita Saya* terlipat rapi hingga dibutuhkan.
6. **Performa WebView 60 fps.** Tanpa `backdrop-filter` atau bayangan berat pada daftar gulir.

7. **Font sistem (D-034).** Aplikasi memakai font bawaan HP (Roboto di Android); Inter tidak dibundel. Artboard FigCraft memakai `Roboto`, teks Jepang `Yu Gothic UI`.

---

## 2. Token Warna Resmi (`Indigo Ink`, 2 Mode)

Setiap variabel warna FigCraft memakai awalan `color/` dan nama properti CSS aplikasi tanpa `--`.

| Token FigCraft | Indigo Terang (Default) | Indigo Gelap (Dark) | Peran |
| :--- | :--- | :--- | :--- |
| `color/bg` | `#F4F6FA` | `#0E131D` | Latar kanvas utama |
| `color/surface` | `#FFFFFF` | `#161E2E` | Kartu, bottom nav, input |
| `color/alt` | `#E8EDF5` | `#202B40` | Badge, rel progres, pil aktif |
| `color/ink` | `#111827` | `#F1F5FB` | Teks utama & karakter Jepang |
| `color/muted` | `#526077` | `#96A6C0` | Kicker, label, metadata, subtitle |
| `color/primary` | `#2B57B8` | `#3D6EE6` | Tombol CTA utama, Mini-Player Mode Motor |
| `color/on-primary` | `#FFFFFF` | `#FFFFFF` | Teks di atas `color/primary` |
| `color/accent-text` | `#234AA0` | `#8AB0FF` | Teks aksen, tautan, tab aktif |
| `color/indicator` | `#3666CF` | `#6B9BFF` | Bar progres, indikator non-teks |
| `color/border` | `#DCE3EE` | `#26334B` | Border kartu `1 px` |
| `color/ok` | `#1E7A56` | `#2FA372` | Border & ikon benar |
| `color/ok-bg` | `#E4F4ED` | `#132B23` | Latar banner benar & pil auto-skip |
| `color/ok-text` | `#14533A` | `#7BE0B3` | Teks benar |
| `color/err` | `#C63636` | `#E05252` | Border & ikon salah / peringatan |
| `color/err-bg` | `#FBEAEA` | `#2D171A` | Latar banner salah / peringatan |
| `color/err-text` | `#8F1F1F` | `#FFA0A0` | Teks salah / peringatan |

Generator memeriksa kontras teks terhadap latar dengan ambang 4,5 banding 1 pada dua tema. Uji terpisah diperlukan untuk indikator, gambar dan teks dinamis.

---

### Token tambahan Papan Stasiun
| Token | Terang | Gelap | Pakai |
| :--- | :--- | :--- | :--- |
| `--band` | `#234AA0` | `#2B57B8` | Pita papan nama dan papan *Hari ini* |
| `--line-strong` | `#C7D2E3` | `#34415E` | Garis stasiun rute, kotak nomor opsi |
| `--weak` / `--weak-soft` | `#8F1F1F` / `#FBEBEB` | `#FFA0A0` / `#2D171A` | Kartu lemah, jawaban salah |
| `--st0..--st4` | `#DCE3EE #B9C8E6 #86A2DA #3666CF #234AA0` | `#26334B #2E4470 #4A6BB0 #6B9BFF #8AB0FF` | Tangga tahap SRS (kotak, bukan titik) |

Gunakan modul datar. Radius tombol utama dan panel standar 16 px. Ilustrasi kereta menghubungkan papan hari ini dengan Ringkasan.

---

## 3. Safe Layout & Grid Mobile (`390 × 844 px`)

- **Top Safe Area:** `48 px` (`y: 0..48`) — hanya status bar, bebas elemen interaktif.
- **Bilah atas** setinggi `56 px` (`y: 48..104`) dengan bidang sentuh kembali atau tutup minimal `48 × 48 px`.
- **Content Safe Zone:** gutter kiri-kanan `20 px` (`contentW = 350 px`).
- **Bottom Nav:** `68 px` (`y: 742..810`), 4 tab (*Beranda, Telusuri, Progres, Pengaturan*). Disembunyikan pada layar Drill, Mode Motor, Detail Kartu, Impor CSV, dan Pengantar.
- **Pemutar mini Mode Motor** setinggi `56 px` berada di atas menu bawah selama sesi audio aktif. Sediakan bidang sentuh `48 × 48 px` untuk putar, jeda dan hentikan. Beri nama setiap tombol untuk pembaca layar. Atur ruang agar pemutar dan tombol latihan tidak bertumpuk.
- **Bottom Safe Area:** `34 px` (`y: 810..844`) — area gesture bar Android.

---

## 4. Sistem Ikon & App Launcher Icon

- **Ikon UI:** 21 ikon SVG outline `24×24 px` (`strokeWeight: 1.8`, `round` cap/join) dibangun di `DS-02`.
- **App Launcher Icon (`design/build-android-icons.js`):** karakter `あ` putih `#FFFFFF` di atas latar `#2B57B8` (Indigo Ink) dalam zona aman 66% *Android Adaptive Icon* (5 densitas mipmap).

---

## 5. Peta layar dan keadaan

| Nomor | Isi |
| --- | --- |
| 01–04, 17, 19, 23–24, 34–35 | Jalur harian, pengenalan kartu, soal, hasil sesuai pilihan, dan dua ringkasan utama |
| 05–06, 11–13, 16, 36–37, 41, 74–75 | Telusuri, filter, bab, rincian kata dan kanji |
| 07–09, 33, 42–45 | Pengaturan, kalender ujian, CSV, backup, paket pribadi |
| 10, 18, 20–21, 25–27 | Mode Motor, pengantar, latihan bebas, ajakan cerita, konfirmasi dan editor |
| 15, 22 | Progres bagian atas dan bawah |
| 14, 28–30, 39, 47–65 | Soal kana, kanji dan partikel serta hasil per pilihan |
| 31–32, 38, 40, 46 | Bantuan, pengaturan dan contoh proses AI |
| 66–69, 70–73 | Ringkasan latihan per kelompok dan editor untuk kartu berbeda |
| 76–78 | Beranda dengan sesi tertunda, selesai atau tanggal ujian kosong |
| 79–85 | Konfirmasi, editor dan detail sesuai kata asal |
| 86–97 | Soal 駅 dan 先生 beserta umpan balik tiap pilihan |
| 98–103 | Enam kombinasi hasil lain untuk tiga kartu harian |
| 104–122 | Ringkasan latihan ulang untuk satu, dua atau tiga kartu |
| 123–125 | Latihan lain dari Beranda biasa, sesi tertunda, dan sesi selesai |
| 126–134 | Dua pasangan tertukar, contoh partikel dan pembahasannya dari Progres |

Mulai dari 01 → 17 → 02. Jawaban benar berurutan adalah いく, えき dan せんせい. Jawaban yang terlewat masuk ke belakang antrean satu kali. Hanya pilihan pertama per kartu yang menentukan hasil. Di FigCraft, percabangan mengarah ke contoh ringkasan sesuai hasil. Di HTML, tampilan yang sama dipakai ulang dengan posisi, skor dan isi antrean yang dihitung per sesi. Layar 13, 14 dan 30 adalah contoh untuk target N4. Tombol Latih kanji N5 di 16 membuka 47.

Prototipe HTML dan program pembuat FigCraft memakai susunan bersama di [boards.js](../design/prototype/boards.js). Ambil nama tindakan dari i18n.rs, palet dari main.rs, dan contoh kartu dari content.json. Ketika menambah layar, perbarui peta alur di build-figcraft.js lalu periksa hasil ekspor dan semua rute yang berubah.

## 6. Regenerasi FigCraft & Inspeksi PNG

Untuk memeriksa acuan tanpa menulis berkas, jalankan `node design/build-figcraft.js --check`. Pemeriksaan membandingkan data, HTML luring, pengalihan alamat lama dan daftar nama PNG. Periksa hasil visual setelah mengekspor ulang.

Ikuti SOP lengkap di `.agents/skills/kotodama-figcraft-sync/SKILL.md`:

```powershell
node design/build-figcraft.js
$fc = "C:\Program Files\ArtCraft\FigCraft\figcraft-cli.exe"
& $fc run "$env:TEMP\kotodama-figcraft-script.json"
& $fc export design/kotodama.figcraft --page Screens -o design/exports/screens --format png --scale 2
& $fc export design/kotodama.figcraft --page "Design System" -o design/exports/design-system --format png
node design/build-figcraft.js --check
```

---

## Panduan teks antarmuka

- Huruf besar hanya di awal kalimat untuk judul, tombol, dan label kecil (*sentence case*). Tidak ada kicker di atas judul layar.
- Satu istilah untuk satu hal: *latihan* / *sesi* (bukan "drill"), *hafal*, *kartu lemah*, *cerita* (mnemonik).
- Tombol dimulai dengan kata kerja dan menyebut hasilnya. Konfirmasi memakai nama aksinya, bukan "Ya".
- Tanpa emoji hias dan tanpa tanda pisah panjang. Tanda `✓` hanya untuk status.
- Pesan menjelaskan apa yang terjadi dan langkah berikutnya, tanpa istilah teknis (SQLite, parsing, stage).
