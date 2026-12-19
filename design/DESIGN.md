---
name: "Kotodama · Papan Stasiun"
description: "Latihan satu tangan dari Beranda sampai Ringkasan di FigCraft dan prototipe HTML."
colors:
  primary: "#2B57B8"
  on-primary: "#FFFFFF"
  band: "#234AA0"
  on-primary-muted: "#D9E2F5"
  indicator: "#3666CF"
  accent-text: "#234AA0"
  bg: "#F4F6FA"
  surface: "#FFFFFF"
  alt: "#E8EDF5"
  ink: "#111827"
  muted: "#526077"
  border: "#DCE3EE"
  line-strong: "#C7D2E3"
  learn-bg: "#EBF1FD"
  ok-bg: "#E4F4ED"
  ok-text: "#14533A"
  err-bg: "#FBEAEA"
  err-text: "#8F1F1F"
  st0: "#DCE3EE"
  st1: "#B9C8E6"
  st2: "#86A2DA"
  st3: "#3666CF"
  st4: "#234AA0"
  primary-dusk: "#3D6EE6"
  on-primary-dusk: "#FFFFFF"
  band-dusk: "#2B57B8"
  on-primary-muted-dusk: "#D9E2F5"
  indicator-dusk: "#6B9BFF"
  accent-text-dusk: "#8AB0FF"
  bg-dusk: "#0E131D"
  surface-dusk: "#161E2E"
  alt-dusk: "#202B40"
  ink-dusk: "#F1F5FB"
  muted-dusk: "#96A6C0"
  border-dusk: "#26334B"
  line-strong-dusk: "#34415E"
  learn-bg-dusk: "#1B2945"
  ok-bg-dusk: "#132B23"
  ok-text-dusk: "#7BE0B3"
  err-bg-dusk: "#2D171A"
  err-text-dusk: "#FFA0A0"
  st0-dusk: "#26334B"
  st1-dusk: "#2E4470"
  st2-dusk: "#4A6BB0"
  st3-dusk: "#6B9BFF"
  st4-dusk: "#8AB0FF"
typography:
  question:
    fontFamily: "Yu Gothic UI"
    fontSize: "72px"
    fontWeight: 500
    lineHeight: "96px"
  term:
    fontFamily: "Yu Gothic UI"
    fontSize: "72px"
    fontWeight: 500
    lineHeight: "96px"
  load:
    fontFamily: "Roboto"
    fontSize: "48px"
    fontWeight: 700
    lineHeight: "64px"
  title:
    fontFamily: "Roboto"
    fontSize: "20px"
    fontWeight: 500
    lineHeight: "27px"
  action:
    fontFamily: "Roboto"
    fontSize: "16px"
    fontWeight: 700
    lineHeight: "22px"
  body:
    fontFamily: "Roboto"
    fontSize: "16px"
    fontWeight: 400
    lineHeight: "22px"
  filter:
    fontFamily: "Roboto"
    fontSize: "14px"
    fontWeight: 700
    lineHeight: "19px"
  meta:
    fontFamily: "Roboto"
    fontSize: "12px"
    fontWeight: 500
    lineHeight: "16px"
  tab:
    fontFamily: "Roboto"
    fontSize: "12px"
    fontWeight: 700
    lineHeight: "16px"
rounded:
  filter: "18px"
  control: "16px"
  panel: "16px"
  question: "16px"
  sheet: "20px"
  listen: "24px"
spacing:
  space: "8px"
  inset: "16px"
  gutter: "20px"
  minTouch: "48px"
  top: "48px"
  bar: "56px"
  nav: "68px"
  bottom: "34px"
components:
  button-primary:
    backgroundColor: "{colors.primary}"
    textColor: "{colors.on-primary}"
    rounded: "{rounded.control}"
    typography: "{typography.action}"
    width: "350px"
    height: "56px"
  button-outline:
    backgroundColor: "{colors.surface}"
    textColor: "{colors.accent-text}"
    rounded: "{rounded.control}"
    typography: "{typography.action}"
    width: "350px"
    height: "56px"
  button-link:
    textColor: "{colors.accent-text}"
    rounded: "{rounded.control}"
    typography: "{typography.action}"
    width: "350px"
    height: "56px"
  listen:
    backgroundColor: "{colors.learn-bg}"
    textColor: "{colors.accent-text}"
    rounded: "{rounded.listen}"
    typography: "{typography.filter}"
    width: "104px"
    height: "48px"
  listen-inverse:
    backgroundColor: "{colors.on-primary}"
    textColor: "{colors.band}"
    rounded: "{rounded.listen}"
    typography: "{typography.filter}"
    width: "104px"
    height: "48px"
  search:
    backgroundColor: "{colors.surface}"
    textColor: "{colors.ink}"
    rounded: "12px"
    width: "350px"
    height: "48px"
  filter-active:
    backgroundColor: "{colors.band}"
    textColor: "{colors.on-primary}"
    rounded: "{rounded.filter}"
    typography: "{typography.filter}"
    height: "36px"
  tab-active:
    backgroundColor: "{colors.surface}"
    textColor: "{colors.accent-text}"
    typography: "{typography.tab}"
    width: "96px"
    height: "68px"
  question:
    backgroundColor: "{colors.surface}"
    textColor: "{colors.ink}"
    rounded: "{rounded.question}"
    typography: "{typography.question}"
    width: "350px"
    height: "272px"
  route:
    backgroundColor: "{colors.surface}"
    textColor: "{colors.ink}"
    width: "390px"
    height: "182px"
---

# Design System: Kotodama · Papan Stasiun

Gunakan [kotodama.html](exports/kotodama.html) untuk membandingkan tampilan dan interaksi. [Peta cakupan](redesign/REDESIGN.md) menghubungkan fitur aplikasi dengan papan FigCraft. [Rencana implementasi](redesign/PLAN-IMPLEMENTASI.md) menjelaskan urutan pengerjaan.

## Overview

**Papan keberangkatan**

Beranda menampilkan jumlah kartu, komposisi dan durasi sesi di atas ilustrasi kereta. Jalur JLPT menampilkan empat stasiun dan status jadwal. Rincian per stasiun, tanggal ujian dan perbandingan hari ada di Progres. Latihan lain membuka empat pilihan. Tombol utama tetap tepat di atas tab bawah.

Saat latihan, jalur itu menyusut menjadi penanda nomor soal. Kata Jepang menempati pusat layar. Di Ringkasan, jalur memperlihatkan perubahan sejak awal sesi dan daftar di bawahnya menunjukkan kartu yang perlu diulang.

- Satu tombol utama untuk langkah berikutnya.
- Posisi ditandai dengan bentuk dan angka.
- Baris rapat untuk daftar, ruang lapang untuk membaca huruf Jepang.

[FigCraft](kotodama.figcraft) dan [sumber prototipe](prototype/index.html) memakai [tata letak yang sama](prototype/boards.js). Halaman *Screens* memuat 134 tampilan, termasuk 25 ringkasan tambahan khusus FigCraft. HTML menghitung hasil saat sesi berlangsung. Empat papan di *Design System* memperlihatkan token, ikon, kontrol, dan papan stasiun.

Di [Progres](exports/progres.png), letakkan tabel materi tepat di bawah tujuan ujian. Kolom *Dikuasai* menghitung kartu yang sudah mencapai tahap penguasaan. *Baru/hari* menunjukkan target pengenalan kartu. Kelompokkan dua tombol latihan dengan jarak 8 px setelah tabel. Beri ruang 12–20 px sebelum *Statistik latihan*. Saat dibuka, tampilkan jadwal, retensi, akurasi partikel dan aktivitas. Jika label tujuh hari tidak muat berjajar, susun tiap hari pada baris tersendiri.

## Colors

[Generator](build-figcraft.js) membaca Indigo Ink dari [tema aplikasi](../crates/app/src/main.rs). Nama dasar di atas mengikuti Indigo Terang. Akhiran `-dusk` menandai pasangan Indigo Gelap. *Ikuti HP* memilih salah satunya.

Gunakan `band` untuk papan hari ini dan `primary` untuk tombol. Teks aksi di permukaan terang maupun gelap memakai `accent-text`. Pasangkan `ok-text` dan `err-text` dengan latarnya masing-masing, ikon, dan judul. Gunakan `learn-bg` untuk jawaban yang dibuka lewat *Saya belum tahu*.

## Typography

FigCraft memakai Roboto untuk teks Latin dan Yu Gothic UI untuk teks Jepang. Prototipe memakai font yang tersedia di perangkat. Tinggi baris pada papan mengikuti ukuran huruf × 1,32, dibulatkan ke atas. Gunakan angka tabular untuk hitungan dan beri ruang tersendiri bagi furigana. Skala ukuran pada papan adalah 12, 14, 16, 20, 24, 32, 48 dan 72 px. Huruf utama pada soal pendek berukuran 72 px. Jumlah kartu memakai 48 px. Di layar pendek, karakter soal dapat mengecil hingga 62 px sebelum penyesuaian lebar.

## Layout

Pada papan 390 × 844 px, sisakan 48 px di atas dan 34 px di bawah. Bilah judul setinggi 56 px. Isi selebar 350 px diapit margin 20 px. Empat tab menempati 68 px tepat di atas area gestur.

Di Beranda, sejajarkan awal teks dengan tepi kiri kedua tombol. Jalur setinggi 182 px pada papan acuan menempatkan nama stasiun 8 px di bawah baris penanda. Gunakan titik tengah horizontal yang sama untuk setiap pasangan. Sisakan 16 px di antara dua tombol setinggi 56 px. Keduanya tetap di atas tab saat konten digulir.

Di layar pendek, isi bisa digulir sementara menu atau tombol sesi tetap di bawah. Bidang sentuh minimal 48 × 48 px pada papan acuan.

Untuk jendela lanskap yang pendek, ikuti [contoh dan batas ukuran di panduan implementasi](redesign/REDESIGN.md#penyesuaian-untuk-jendela-pendek-dan-lanskap). Pertahankan konten utama di kiri, tindakan di kanan, dan urutan fokus sesuai urutan baca.

## Elevation & Depth

Warna permukaan dan garis 1 px memisahkan isi tanpa bayangan. Lembar bawah meredupkan latar dan menonaktifkan kontrol di belakangnya.

## Shapes

Lingkaran besar bertitik menandai posisi sekarang. Kotak menandai ujian di ujung jalur. Lima persegi panjang kecil di samping kata menunjukkan tahap belajar. Ikon garis memakai ujung bulat. Kereta dan papan nama tersusun dari bentuk vektor yang bisa diedit.

## Components

| Komponen | Pemakaian |
| --- | --- |
| Tombol sesi | *Mulai latihan* berada tepat di atas tab. *Uji kartu ini* dan *Lanjut* menempel di bawah layar. Tindakan kedua memakai teks atau garis tepi. |
| Soal | Susun bacaan dalam satu kolom. Gunakan kisi 2 × 2 untuk pilihan kanji dan partikel. |
| Pencarian dan filter | Tempatkan ikon di kiri kolom pencarian. Filter aktif setinggi 36 px berada di dalam bidang sentuh 48 px. |
| Tab dan suara | Sepuluh komponen induk mencakup empat tab dalam keadaan aktif dan biasa serta dua varian *Dengar*. Latar oval di belakang ikon dan teks tebal menandai tab aktif. |
| Fokus | Garis fokus 3 px memakai `indicator` atau `on-primary` pada tombol indigo. Saat lembar Cerita Saya terbuka, Tab tetap di dalam lembar. Saat ditutup, fokus kembali ke pemicu. |

## Do's and Don'ts

### Do

- **Do** · Pertahankan urutan Jawaban di kiri dan Pilihanmu di kanan saat membandingkan dua kartu.
- **Do** · Periksa label, bacaan Jepang, dan jangkauan ibu jari pada 320 × 640 serta 390 × 844 dalam kedua tema.

### Don't

- **Don't** · Jangan tampilkan empat pilihan lagi setelah pengguna menjawab.
- **Don't** · Jangan beri label “Belum tepat” untuk “Saya belum tahu”. Tampilkan “Ini jawabannya” dan satu jawaban di tengah.
