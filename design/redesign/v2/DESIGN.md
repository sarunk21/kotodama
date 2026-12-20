# Kotodama · Papan Stasiun v2

**Peninjauan 22 layar · tahap 1–7.** [Buka simulasi](prototype/index.html) di browser. Berkas HTML tunggal dapat disalin ke HP dan dibuka tanpa server. Di HP, menu Pratinjau memuat pintasan layar, Coba 5 soal, tema, sumber, dan Atur ulang. Di desktop, panel sebelah kiri memuat kontrol yang sama.

**Mulai latihan** menjalankan 24 soal bacaan kotoba N5. **Coba 5 soal** memulai sesi pendek dari lima kartu pertama. Pilihan layar bernomor membuka contoh dan mengganti simulasi saat ini. Untuk menguji jeda, gunakan tombol keluar di dalam latihan dan pilih Lanjutkan di Beranda.

[Dokumen FigCraft](kotodama-v2.figcraft) menampilkan empat papan sistem desain dan 22 layar dalam dua tema. Ada 23 variasi tambahan untuk jalur JLPT, latihan, kana, kanji, bab, impor dan Mode Motor. [Lihat seluruh layar terang](exports/preview.png). Tautan FigCraft melompati soal di antara cuplikan. Contoh Ringkasan memakai 22 dari 24 dan contoh Semua benar memakai 24 dari 24. Hanya HTML yang menghitung seluruh sesi secara dinamis. Tema gelap di FigCraft merupakan referensi visual. Editor cerita dan pelafalan dijalankan di HTML.

## Prinsip tampilan

- Warna mengikuti Indigo Ink pada `crates/app/src/main.rs`. Biru pekat menandai posisi, identitas kartu baru dan tindakan utama. Informasi kemarin dan besok memakai teks sekunder tanpa panah. Papan hari ini menonjolkan jumlah dan durasi.
- Jalur JLPT dapat dibuka dalam halaman yang sama. Empat titik menunjukkan posisi belajar. Penguasaan per materi, kebutuhan kartu baru, dan kuota pengguna memiliki label tersendiri. Perubahan tampilan tidak mereset sesi.
- Contoh kalender memakai 8 Desember 2026 hingga 4 Juli 2027, berjarak 208 hari. Angka penguasaan dan kebutuhan adalah data demonstrasi. Kebutuhan 3 kartu per hari mengilustrasikan sisa 593 kartu yang belum diperkenalkan dibagi 208 hari, dibulatkan ke atas. Target pribadi 10 kartu per hari terpisah. Sesi 24 soal pada 22 detik per soal dibulatkan ke 9 menit. Statistik tersebut tidak membaca riwayat pengguna.
- Judul atas 20 px, tombol utama 16 px, pilihan bacaan 22 px, furigana dan navigasi 12 px pada skala standar. Huruf sistem dipakai di HTML. Generator memilih Segoe UI dan Yu Gothic UI dari Windows untuk lapisan FigCraft. Margin utama 20 px menjadi 12 px saat ruang sempit. Area ketuk minimum 44 × 44 px.
- Dalam latihan, pilihan langsung mengikuti soal. Audio tersedia saat pengenalan dan setelah menjawab. Jawaban salah disandingkan dengan pilihan sebenarnya. “Saya belum tahu” mendapat penjelasan tanpa pembanding palsu. Kesalahan pertama menambah satu soal ulangan di akhir. Ulangan tidak mengubah skor awal. Aksi mengulangi kartu dari Ringkasan memulai latihan tambahan tersendiri.
- Catatan Cerita Saya, pilihan tema, dan sesi hanya bertahan selama halaman terbuka. Atur ulang menghapus catatan dan sesi contoh. Tidak ada akses ke SQLite, layanan Android, kunci AI, sinkronisasi, atau backup pengguna. Dengar memerlukan suara Jepang lokal pada browser. Bila tidak tersedia, bacaan tetap ditampilkan.

## Peta 22 layar

Dasar perbandingan meliputi katalog `design/build-figcraft.js`, keputusan D-052 sampai D-070, `main.rs`, `i18n.rs`, `progress.rs` dan `crates/core/src/drill.rs`. Katalog lama masih menggunakan beberapa contoh dari versi sebelumnya. Dokumen ini memisahkan usulan v2 dari versi aplikasi 0.13.0. Nomor mengacu ke katalog desain. Tanda panah berarti tujuan alur, termasuk kembali ke keadaan layar yang sama.

| No. | Layar | Masuk → tindakan → tujuan | Tahap dan batas |
|---|---|---|---|
| 01 | Beranda | Awal atau keluar → buka jalur, mulai, lanjut → 17, 02, 04 | 3 · Jalur ringkas dan diperluas. Empat pintasan membuka latihan, materi atau pemutar. |
| 17 | Kartu baru | Materi baru → lihat contoh, dengar, tulis cerita → 02 untuk kata yang sama | 3 · Nomor kartu baru terpisah dari progres sesi. |
| 02 | Latihan | 01, 17 atau 03 → pilih bacaan atau belum tahu → 03 | 3 · Penghitung utama tetap. Ulangan memakai penghitung sendiri. |
| 03 | Umpan balik | 02 → bandingkan, dengar, lanjut → 17, 02 atau 04 | 3 · Keluar setelah menjawab melanjutkan ke langkah berikutnya. |
| 04 | Ringkasan | Akhir antrean → latihan tambahan atau kembali → 02 atau 01 | 3 · Skor sempurna langsung menuju 19. |
| 18 | Pengantar | Pengguna baru → mulai kana atau lewati → 17 atau 01 | 4 · Gunakan kartu kana sejak awal. |
| 14 | Umpan balik kanji | 02 → bandingkan jawaban → 02 atau 04 | 4 · Detail komponen tetap di 13 sesuai D-054. |
| 19 | Semua benar | Soal terakhir → lihat penutup → 01 | 4 · Tanpa ajakan ulang. |
| 20 | Latihan bebas | 01 → atur jumlah, tipe, sumber → 02 atau batal ke 01 | 4 · Di aplikasi, cabang kartu lemah menggunakan ukuran pengaturan dan mendahului tipe dengar. V2 menghormati tipe dan membatasi jumlah sesuai ketersediaan. |
| 21 | Kartu lemah | 01 → tulis cerita atau tunda → 06 atau 02 | 4 · Pertahankan identitas kartu. |
| 05 | Telusuri | Navigasi → cari dan saring → 06, 11, 12, 16 | 5 · Kembalikan posisi hasil dan filter. |
| 11 | Bab kotoba | 05 → pilih bab, buka atau latih → 06 atau 02 | 5 · Konfirmasi aksi massal. |
| 12 | Partikel | 01 atau 05 → buka panduan atau latihan → 02 | 5 · Tab Pola tanpa kotak pencarian. |
| 16 | Kanji | 05 → pilih sel → 13 | 5 · Target N5 tanpa tab N4. |
| 06 | Detail kartu | 05, 11 atau 21 → pindah kartu, cerita, konfirmasi → konteks asal | 5 · Navigasi kotoba lewat bilah atas. |
| 13 | Detail kanji | 16 atau kartu terkait → lihat pembeda atau cerita → konteks asal | 5 · Papan dan pita kanji tetap tersedia. |
| 15 | Progres | Navigasi → baca jalur, retensi, prakiraan → gulir ke 22 | 6 · Editor target tetap di lembar terpisah. |
| 22 | Progres bawah | Gulir 15 → pilih latihan kartu atau pasangan → 02 | 6 · Bagian halaman yang sama. |
| 07 | Pengaturan | Navigasi → pilih tema, suara atau data → 08 atau kembali | 6 · Pengaturan dan menu Pratinjau berbagi tema. |
| 08 | Impor CSV | Data 07 → pratinjau contoh, impor atau batal → 09 atau 07 | 6 · Tanpa berkas pribadi. |
| 09 | Impor selesai | 08 → buka hasil atau kembali → 05 atau 01 | 6 · Angka mengikuti contoh pratinjau. |
| 10 | Mode Motor | 01 → buka, putar, jeda → 01 | 6 · Perangkat dan interkom diuji terpisah pada tahap APK. |

## Catatan audit dan keputusan v2

| Layar | Risiko saat digunakan | Keputusan yang bisa diuji |
|---|---|---|
| 01, 15, 22 | Kebutuhan minimum bisa disalahartikan sebagai kuota pribadi. Prakiraan besok juga mudah dianggap sebagai tombol. | Rincian memisahkan dua angka. Prakiraan berupa teks. Ganti tanggal lewat Ubah di Progres lalu buka rincian Beranda. |
| 17, 02, 03, 04, 19 | Menambah penyebut saat salah membuat sesi tampak makin panjang. Audio saat soal bacaan bisa memberi jawaban. | Pertahankan skor percobaan pertama. Tampilkan pelafalan sebelum dan sesudah soal. Saat semua benar, tutup dengan ilustrasi kereta. |
| 18, 20, 21 | Pemula bisa masuk ke kotoba sebelum mengenal kana. Latihan kartu lemah berisiko terasa seperti hukuman. | Mulai dengan lima hiragana. Tawarkan Cerita Saya atau lanjut latihan. Saat meminta 20 soal dari 8 kartu lemah, tampilkan 8 sebelum mulai. |
| 05, 11, 12, 16 | Filter yang tersembunyi, daftar panjang dan tombol massal memudahkan salah pilih. | Filter aktif dapat digeser. Posisi hasil kembali setelah detail ditutup. Konfirmasi menyebut jumlah kartu yang berubah. Tab Pola langsung memuat panduan. |
| 06, 13, 14 | Pita ganda menyita ruang contoh. Komponen kanji dapat mengalihkan perhatian ketika pengguna baru saja keliru. | Tombol pindah kotoba di bilah atas. Kanji memakai pita sendiri. Bandingkan 日 dan 目 di layar 14, lalu lihat komponen di 13. |
| 07, 08, 09 | Pengguna bisa mengira setiap baris CSV berhasil atau mengubah backup saat mencoba fitur. | Pratinjau memisahkan tiga baris valid, satu duplikat dan satu baris tanpa bacaan. Hasil dapat ditelusuri. Backup dan AI hanya dijelaskan. |
| 10 | Masuk ke pemutar bisa terkesan langsung memulai audio. | Buka membawa pengguna ke Siap diputar. Putar, jeda, sebelumnya, berikutnya dan sumber mengubah simulasi. Periksa ketika berhenti. |

## Batas simulasi

- Daftar berisi 1.819 kartu dari proyek. Target N5 menampilkan 990 kartu. Target N4 menambahkan 199 kanji dan 630 kotoba. Target lebih tinggi belum memiliki materi tersendiri. Status hafal, riwayat, pasangan yang tertukar dan statistik memakai data contoh. Sesi harian memakai dek pilihan agar pengujian dapat diulang.
- FigCraft memiliki titik awal Beranda dan Pengantar. Tautan menghubungkan cuplikan pilihan. Gunakan HTML untuk antrean lengkap, gulir, filter, konfirmasi, cerita, kalender tanggal bawaan browser dan simulasi perubahan pengaturan. Nomor 15 dan 22 memperlihatkan dua posisi gulir. Dalam FigCraft ketuk tab Progres lagi untuk berpindah ke bagian bawah.
- Impor hanya menampilkan tiga kartu yang sudah disertakan dalam data contoh. Mode Motor menyimulasikan waktu dan perubahan status tanpa menghidupkan audio, Bluetooth atau layanan latar belakang. Dengar pada kartu dan latihan Dengar saja memakai suara Jepang lokal jika tersedia. Pengingat, backup, bantuan AI dan opsi lanjutan tidak mengubah HP.
- Isian, sesi, penanda hafal, dan hasil impor hilang saat memuat ulang. Berkas HTML dapat dijalankan sendiri. Aplikasi 0.13.0 tetap memakai desain sebelumnya.

## Sumber dan reproduksi

Kartu dipilih dari `crates/app/assets/content.json` memakai `prepare-data.js`. Panduan dan contoh soal memakai particles.rs, grammar.rs serta golden_tests.rs di crates/core. Ilustrasi papan dan kereta berasal dari crates/app/src/illustrations.rs. Atribusi dan lisensi mengikuti [SOURCES.md](../../../docs/SOURCES.md). Data [OpenJLPT](https://github.com/evanclan/OpenJLPT) dan [EDRDG](https://www.edrdg.org/) memakai CC BY-SA 4.0. Contoh kalimat [Tatoeba](https://tatoeba.org/) memakai CC BY 2.0 FR. Arti dan terjemahan Indonesia berasal dari Kotodama. Identitas sumber kartu ikut dalam data HTML.

Gunakan Node.js, Playwright dan Chromium yang tersedia. `browser.js` mendukung `CHROME_PATH` bila lokasi browser berbeda. Gunakan `NODE_PATH` bila Playwright berada di luar jalur modul Node. Atur `FIGCRAFT_CLI` bila CLI ada di luar lokasi Windows bawaan. Dari direktori ini jalankan sesuai kebutuhan.

```powershell
node prepare-data.js
node build-figcraft.js
node verify.js
node verify-flows.js
node verify-figcraft.js
node preview.js
```

Generator membaca geometri prototipe pada ukuran referensi, menyusun lapisan teks, bentuk, ikon vektor, dan interaksi, lalu mengekspor PNG. Jalankan ulang setelah mengubah sumber HTML. Salin dahulu bila ada suntingan manual pada dokumen v2 yang ingin dipertahankan. Generator menulis ulang keluaran v2 saja. Lihat [bukti dan tes internal](QA.md).
