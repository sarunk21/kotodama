# Peninjauan Papan Stasiun v2 · 14 Desember 2026

[Simulasi HTML](prototype/index.html) · [FigCraft](kotodama-v2.figcraft) · [Gambaran 22 layar](exports/preview.png) · [Audit dan keputusan](DESIGN.md)

## Hasil pemeriksaan lokal

| Pemeriksaan | Hasil |
|---|---|
| Materi | `node prepare-data.js` menyertakan 1.819 kartu, 12 panduan partikel dan masing-masing 12 contoh soal partikel serta pola. Latihan contoh memakai sebagian soal. |
| Generator | `node build-figcraft.js` menyelesaikan 4.167 perintah. FigCraft CLI melaporkan 3.949 node, 28 variabel, 4 papan sistem desain dan 67 frame layar. |
| Navigasi | `node verify-figcraft.js` membaca kembali berkas native melalui konversi JSON. Dari titik awal Beranda dan Pengantar, 45 frame terang dapat dicapai melalui 179 interaksi. Ada 22 referensi gelap. Nama dan jumlah PNG sesuai frame, tanpa posisi frame yang sama. |
| Inspeksi visual | Seluruh 67 PNG layar 780 × 1688 dan empat papan lebar 900 px ditinjau lewat lembar kontak. Koordinat vektor diperbaiki setelah temuan tumpang tindih ilustrasi. Pratinjau gabungan diperiksa. Hash 72 PNG sama pada ekspor terakhir. |
| Tata letak | `node verify.js` lulus di Chromium untuk 320 × 640, 390 × 844 dan 1180 × 960, skala teks 100% dan 130%, dua tema. Tombol minimal 44 × 44 px. Generator memeriksa area y 48–810 pada frame 390 × 844. |
| Warna | 2.338 sampel teks HTML menghasilkan rasio minimum 4,59:1. Pengukuran ini terbatas pada warna teks dan latar CSS yang diuji. |
| Sesi | 24 soal, kesalahan di soal 7 dan 19, lanjut setelah keluar, dua ulangan benar, skor tetap 22/24. Sesi pendek diuji dengan 0, 1 dan 5 kesalahan. Jawaban salah saat ulangan tidak memperpanjang antrean. |
| Alur tambahan | `node verify-flows.js` lulus untuk kana, kanji, Cerita Saya, latihan bebas, sumber kosong, suara tiruan, kuota, pencarian, pemulihan posisi, tandai hafal, cakupan N5/N4, tiga latihan tata bahasa, tanggal, pengaturan, CSV dan pemutar. Tidak ada akses jaringan pada skenario tes. |
| Kode acuan | `cargo fmt --check`, `cargo test --workspace --offline` (4 + 2 + 42 tes), `cargo clippy --workspace --all-targets --offline -- -D warnings` dan `cargo clippy -p kotodama-app --target wasm32-unknown-unknown --offline -- -D warnings` lulus. |
| Isolasi | SHA-256 berkas asli `design/build-figcraft.js`, `design/kotodama.figcraft` dan `design/prototype/index.html` tetap sama. Tidak ada perubahan pada kode aplikasi, migrasi, atau data belajar asli. |

## Checklist tes internal di HP

1. Buka HTML, ganti tema dan perbesar huruf. Uji baca furigana, geser filter Telusuri dan buka rincian jalur JLPT.
2. Pilih Pratinjau → Coba 5 soal. Salah sekali, pilih “Saya belum tahu” sekali, keluar lalu lanjutkan. Jika tiga lainnya benar, skor awal tetap 3/5 setelah dua ulangan benar. Ulangi dengan semua benar untuk melihat penutup kereta.
3. Buka Pengantar, kenali あ dan uji huruf yang sama. Coba Latihan bebas dengan 20 soal dari 8 kartu lemah. Coba Dengar saja dengan dan tanpa suara Jepang lokal.
4. Cari “eki”, masuk ke 駅 dan kembali. Periksa hasil pencarian. Coba batalkan penandaan hafal massal. Ubah N5 ke N4 dan lihat pilihan level kanji.
5. Ganti tanggal ujian lalu bandingkan Beranda dan Progres. Coba pemutar dalam keadaan berhenti, termasuk jeda dan simulasi suara tidak tersedia.
6. Batalkan impor CSV contoh, lalu impor dan periksa tiga hasilnya. Muat ulang dan pastikan catatan serta hasil impor hilang. Data dan backup aplikasi asli harus tetap utuh.

## Batas verifikasi

Pengujian menggunakan Chromium desktop dan emulasi ukuran layar. Sentuhan di HP, skala font Android, TalkBack, suara Jepang asli serta interkom belum diuji. Prototipe tidak menjalankan SRS asli, layanan Android atau pemulihan backup. Uji kompatibilitas backup lama memerlukan aplikasi dan data uji terpisah. Tidak ada build APK, commit, tag, atau push.

