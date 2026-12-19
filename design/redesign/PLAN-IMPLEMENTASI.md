# Rencana implementasi Papan Stasiun · Revisi kedua

**Mulai dari [prototipe Kotodama](../exports/kotodama.html) dan [peta 16 layar](REDESIGN.md).** Acuan disatukan pada 19 Desember 2026. Aplikasi dasar adalah v0.13.0. Periksa perubahan di cabang kerja saat implementasi dimulai. Gunakan komponen dan perilaku yang sudah ada.

| Tahap | Status |
| --- | --- |
| Sinkronisasi acuan, arsip mockup, audit fitur | Selesai di folder desain |
| Penerapan revisi kedua pada UI Rust | Belum dimulai |
| Verifikasi APK revisi kedua di perangkat | Menunggu implementasi |

## Batas perubahan

- Ikuti [sistem desain](../DESIGN.md) untuk ukuran dan [panduan Android](../../docs/DESIGN.md) untuk area aman dan tema. Periksa [keputusan produk](../../docs/DECISIONS.md) untuk aturan belajar.
- Pertahankan fitur v0.13.0 yang belum lengkap di HTML. Kode demo, contoh tiga kartu, jumlah kartu, tanggal dan nilai progres hanya dipakai untuk pengujian desain.
- Gunakan [main.rs](../../crates/app/src/main.rs) untuk tampilan dan `APP_CSS`, [components.rs](../../crates/app/src/components.rs) untuk komponen bersama, serta [i18n.rs](../../crates/app/src/i18n.rs) untuk teks UI. Gunakan fungsi dan data yang sudah ada di [drill.rs](../../crates/core/src/drill.rs).
- Jaga perhitungan SRS, log `reviews`, identitas kartu, migrasi yang sudah terpasang, kompatibilitas backup dan kontrak native. Hindari menyimpan kunci AI dalam berkas contoh, log dan backup.

## 1. Komponen dan tata letak

- [ ] Cocokkan token Indigo Terang dan Indigo Gelap. Periksa juga *Ikuti HP*. Pakai font sistem. Pada papan 390 × 844, gunakan judul 20 px, tombol 16 px, teks tab 12 px dan karakter soal pendek 72 px.
- [ ] Terapkan target sentuh 48 × 48, tombol utama tinggi 56 px dan radius 16 px. Sisakan area gestur perangkat. Periksa filter dan kalender tujuh kolom pada 320 px. Jaga agar bidang aktif bertetangga tidak bertumpuk.
- [ ] Sesuaikan `route_line`, `station_plate`, `empty_state`, tombol suara dan tab aktif dengan papan DS-01–04. Pertahankan bentuk lingkaran saat layar menyempit dan indikator fokus untuk keyboard atau TalkBack.
- [ ] Uji tombol bawah bersama menu, keyboard, lembar terbuka dan pemutar mini Mode Motor. Pastikan item terakhir tetap bisa digulir sampai terlihat.

## 2. Prioritas pertama di aplikasi · Beranda sampai Ringkasan

| Langkah | Perubahan | Syarat penerimaan |
| --- | --- | --- |
| 01, 76–78, 123–125 | Di `Screen::Home`, tempatkan beban dan durasi di atas jalur JLPT. Satukan empat pintasan dalam *Latihan lain*. Pertahankan tombol utama di atas tab. | Uji 3, 24 dan 100 kartu. Teks dan kereta tidak bertumpuk. Lembar dapat ditutup tanpa mengubah sesi atau tanggal. |
| 17, 02 | Di `Screen::Drill`, kenalkan kartu baru lalu tampilkan soal. | Audio dan contoh tetap tersedia sesuai mode. Empat pilihan dan *Saya belum tahu* dapat dijangkau pada 320 × 640. |
| 03, 23–24, 34–35, 86–97 | Tampilkan hasil sesuai ketukan. | Kesalahan pertama masuk antrean satu kali. *Saya belum tahu* tidak menampilkan pilihan fiktif. *Lihat ringkasan* hanya muncul jika tidak ada soal berikutnya. |
| 26 → 76 | Konfirmasi keluar lalu lanjutkan melalui Beranda. | Posisi, jawaban dan antrean pulih tanpa duplikasi. Uji juga saat aplikasi dibuka kembali dan saat keluar di layar umpan balik. |
| 04, 19, 98–122 | Gunakan satu `Screen::Summary` yang mengikuti data sesi. | Skor mengikuti percobaan pertama. Ulangi hanya kartu yang salah. Jangan menambah progres SRS karena latihan ulang. Beranda menampilkan progres terkini. |

**Contoh uji di prototipe.** Mulai latihan, uji 行く dan pilih くる. Pada 駅, keluar lalu lanjutkan. Pilih えき untuk 駅 dan せんせい untuk 先生. Ketika 行く muncul kembali, pilih いく. Hasil yang diharapkan adalah **2 dari 3**, dengan hanya 行く pada daftar ulang. Angka di aplikasi mengikuti kartu yang benar-benar disajikan.

## 3. Cakupan fitur lain

- [ ] **Telusuri dan Detail** · 05–06, 11–13, 16, 25, 27, 36–37, 41, 70–75 dan 79–85. Jaga pembatasan level, pencarian, pilihan banyak, status hafal, catatan dan posisi kembali. Kotoba memakai bilah atas. Kanji tetap memakai pita.
- [ ] **Jenis latihan** · 14, 18, 20–21, 28–30, 39 dan 47–69. Periksa pengantar, sesi per kelompok, partikel, kanji, kana, dengar, ketik, ingat, isian, pola, kartu lemah dan latihan bebas. Uji keluar dari lembar serta ketukan di luar lembar.
- [ ] **Progres** · 15 dan 22 menjadi satu halaman dengan statistik yang bisa dibuka dan ditutup. Pisahkan penguasaan dan target harian. Hubungkan contoh 126–134 ke sesi pasangan dan partikel aplikasi. Periksa hari pertama, riwayat panjang, retensi, teks besar dan kelanjutan sesi harian setelah latihan tambahan.
- [ ] **Pengaturan dan data** · 07–09, 33, 42–45. Uji kalender, hari libur, notifikasi, tema, suara, furigana, SRS, CSV, paket, backup JSON dan pemulihan. Uji berkas rusak dengan salinan data khusus tes.
- [ ] **Mode Motor** · 10. Verifikasi pemutar mini, audio saat layar mati, jeda, tombol headset dan penghentian layanan di perangkat.
- [ ] **AI** · 31–32, 38, 40 dan 46. Periksa tanpa kunci, saat luring, saat dibatalkan dan saat sebagian item gagal. Pertahankan pilihan menyimpan atau membuang draf.

## 4. Verifikasi dan serah terima

Dari root repo, periksa acuan sebelum mengubah aplikasi.

```powershell
node design/build-figcraft.js --check
```

Perintah ini memeriksa kecocokan data, HTML mandiri, tautan lama, nama PNG, ukuran kontrol dan kontras pada papan. Untuk pembaruan visual ikuti [regenerasi FigCraft](../../docs/DESIGN.md), periksa PNG aktual dan bandingkan dengan aplikasi. Lakukan perbandingan pada 320 × 640, 360 × 740 dan 390 × 844 di dua tema. Ulangi dengan teks diperbesar, TalkBack dan animasi dikurangi.

Setelah perubahan aplikasi, jalankan pemeriksaan Rust berikut.

```powershell
cargo fmt --check
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo clippy -p kotodama-app --target wasm32-unknown-unknown -- -D warnings
```

Catat bukti aktual di [VERIFIED.md](../../docs/VERIFIED.md). Bedakan hasil uji HTML, simulasi FigCraft dan aplikasi di HP. Untuk tes internal, coba satu sesi sempurna, satu sesi seluruhnya salah, satu sesi terputus dan pemulihan dari salinan backup lama. Periksa bahwa progres dan kartu pribadi tetap utuh.
