# Kotodama · Kritik kedua dan hasil revisi Android

Penilaian desain Android melalui FigCraft MCP dan pemeriksaan alur prototipe, 18 Desember 2026. Berkas acuan `55974C7B42D8ED284BAC4881D47796FB6D24774FA8CDCD54B7AE67E571E329BE`. Ruang lingkupnya adalah rancangan 75 keadaan, empat papan, dan HTML pendamping. Penilaian tidak mengukur perilaku APK.

## Hasil revisi

**Satu soal yang terlewat kini memengaruhi antrean dan hasil.** Pada contoh tiga kartu, salah menjawab 行く lalu benar pada 駅 dan 先生 menghasilkan 2 dari 3. 行く muncul lagi satu kali di akhir sesi. Tombol *Ulangi 1 kartu salah* hanya membuka 行く. Memperbaiki jawaban di putaran tambahan tidak menghapus kesalahan pertama.

[Periksa setiap layer](audit-layers.html) · [Coba latihan secara luring](exports/kotodama.html) · [Buka berkas desain](kotodama.figcraft)

![Lima contoh dari Beranda hingga Ringkasan](alur-latihan.png)

Beranda menempatkan beban hari ini dan perkiraan durasi pada papan keberangkatan. Empat stasiun tetap menunjukkan jarak menuju ujian di bawahnya. Tindakan utama kini tetap berada di atas empat tab, termasuk saat pengguna menggulir. Layar 76 menawarkan sesi tertunda, 77 menandai sesi selesai dan 78 memperlihatkan target tanpa tanggal.

## Penilaian sebelum revisi kedua

**26/40.** Pengguna dapat membedakan bacaan yang benar dari pilihannya. Namun ketika ia selesai atau terputus, aplikasi contoh tidak menggambarkan konsekuensi dari tindakannya. Nilai sebelumnya 22/40 memakai berkas lebih lama. Kenaikan empat poin merupakan pertimbangan desain dan belum diuji bersama pengguna.

| H | Heuristik | Nilai | Temuan untuk naik satu tingkat |
| --- | --- | --- | --- |
| 1 | Status sistem | 2/4 | F1, F14 → 3 |
| 2 | Kesesuaian tugas | 3/4 | F8 → 4 |
| 3 | Kendali pengguna | 2/4 | F3, F13 → 3 |
| 4 | Konsistensi | 3/4 | F9, F15 → 4 |
| 5 | Pencegahan kesalahan | 3/4 | F10 → 4 |
| 6 | Mengenali pilihan | 3/4 | F7 → 4 |
| 7 | Efisiensi | 2/4 | F4, F5 → 3 |
| 8 | Hierarki visual | 3/4 | F6, F12 → 4 |
| 9 | Pemulihan | 2/4 | F2 → 3 |
| 10 | Bantuan | 3/4 | F11 → 4 |

## Yang layak dipertahankan

Empat stasiun mengaitkan latihan harian dengan target JLPT. Huruf Jepang besar dan posisi *Jawaban* di kiri memudahkan pemula membandingkan pilihan tanpa mengingat layar sebelumnya. Untuk Kautsar yang belajar dengan satu tangan di sela aktivitas, urutan tindakan perlu konsisten sejak membuka Beranda. Ketika ia terputus, tampilan berikutnya perlu menyatakan posisi yang disimpan.

## Temuan lengkap

P1 memengaruhi hasil, P2 menghambat kelancaran dan P3 menyangkut detail visual. F1, F2 dan F3 menjadi prioritas revisi. Dua pengujian utama adalah menjawab salah lalu mengulang hanya kartu itu, serta menutup dan melanjutkan sesi di pertanyaan yang sama.

| ID | P | H | Lokasi | Masalah | Tindakan |
| --- | --- | --- | --- | --- | --- |
| F1 | P1 | H1 | 02 → 03 → 04 | Satu jawaban yang salah langsung menghasilkan 22 dari 24 benar. | Hitung skor dari sesi yang dijalankan dan tandai akhir sesi. |
| F2 | P1 | H9 | 04 Ulangi | Ulangi 2 kartu salah hanya mengembalikan pengguna ke 行く. | Susun antrean dari kartu yang benar-benar terlewat. |
| F3 | P1 | H3 | 26 Keluar | Pesan menjanjikan sesi bisa dilanjutkan tetapi Beranda tidak mengingat posisi. | Simpan posisi dan tampilkan Lanjutkan sesi dengan hitungan. |
| F4 | P2 | H7 | 01 Beranda | Target tahunan mendapat posisi pertama dan tombol mulai berada di tengah, jauh dari tombol sesi berikutnya. | Dahulukan beban hari ini. Tempatkan tindakan utama di atas menu bawah. |
| F5 | P2 | H7 | 06, 11, 13, 17, 22, 23, 28, 29, 33, 41, 74, 75 | 42 dari 485 kontrol kurang dari 48 unit di papan Android. | Perbesar bidang suara, navigasi, kalender dan latihan. |
| F6 | P2 | H8 | Sistem desain | Ada 19 ukuran font dan 63 gaya tersimpan. Sejumlah ukuran hanya berbeda 1–2 px. | Batasi skala tipografi dan bobot serta pisahkan ukuran karakter belajar. |
| F7 | P2 | H6 | 04 Ringkasan | Dua lingkaran kemajuan hampir bertumpuk sehingga selisih sulit dibaca. | Gunakan perubahan angka yang jelas dan satu penanda posisi. |
| F8 | P2 | H2 | 03, 23, 24, 34, 35 | Label Lanjut langsung menutup latihan ketika contoh berikutnya adalah ringkasan. | Gunakan Lihat ringkasan pada pertanyaan terakhir. |
| F9 | P2 | H4 | 74 dan 75 | Dari detail 行く atau 待つ, konfirmasi hafal menampilkan latar kartu 先生. | Buat lembar yang memuat kartu asal. |
| F10 | P2 | H5 | 25 dan 06 | Tanda hafal diperbarui tetapi baris status tetap menyebut hitungan latihan lama saja. | Perlihatkan dampaknya terhadap jadwal latihan. |
| F11 | P2 | H10 | 15 dan 22 | Bagian bawah Progres hanya bisa ditemukan lewat alat peninjau prototipe. | Sambungkan konten secara vertikal di HTML agar bisa digulir. |
| F12 | P3 | H8 | DS-03 | Contoh tombol suara dan posisi nomor kurang konsisten dengan kontrol latihan. | Samakan tinggi dan perataan kontrol melalui komponen bersama. |
| F13 | P2 | H3 | 20 dan 21 | Lembar penuh hanya bisa ditutup dengan mengetuk area gelap atau mengambil tindakan. | Pastikan tombol Kembali dan penutupan lewat peredup berfungsi. |
| F14 | P2 | H1 | 01 dan 19 | Setelah sesi selesai, Beranda masih menampilkan jumlah kartu awal. | Sediakan keadaan Semua beres dan langkah berikutnya. |
| F15 | P3 | H4 | Tema gelap | Gambar kereta pada web bergantung pada salinan dari layar lain. | Gunakan warna dua tema dari sumber gambar yang sama. |

Audit awal mencakup 5.152 simpul termasuk dua halaman. FigCraft mencatat nol temuan tinggi, satu sedang dan 427 rendah. Peringatan teratas adalah variasi ukuran huruf. Semua 25 cabang pilihan di lima contoh soal memiliki tujuan. Audit struktur saja tidak dapat memastikan apakah skor sesuai ketukan. Pengujian alur harus memeriksa isi hasil juga.

Kriteria penerimaan untuk uji perangkat adalah tindakan utama bisa dijangkau dengan ibu jari, setiap jawaban memiliki akibat yang terlihat dan sesi yang dihentikan bisa diteruskan.

## Audit dan bukti setelah revisi

Indeks memuat semua simpul sebelum revisi kedua, termasuk 5.150 layer di dalam papan serta dua halaman. Pengguna dapat menyaring layar atau mencari ID, teks dan aturan. ID 411 merujuk ke Beranda lama. Sebanyak 762 baris menerima saran menurut fungsi, dimensi, atau ukuran teks. Penanda ini dapat beririsan dengan temuan otomatis. Pemeriksaan struktur seluruh pohon dan tinjauan visual per layar memiliki cakupan berbeda.

| Pemeriksaan | Sebelum | Sesudah |
| --- | ---: | ---: |
| Papan sistem desain | 4 | 4 |
| Tampilan dan variasi | 75 | 122 |
| Simpul termasuk halaman | 5.152 | 8.837 |
| Gaya tersimpan | 63 | 32 |
| Ukuran huruf | 19 | 8 |
| Kontrol aktif | 485 | 681 |
| Bidang sentuh di bawah 48 × 48 pada papan 390 × 844 | 42 | 0 |
| Interaksi dengan tujuan atau aksi kembali | 301 | 472 |
| Temuan FigCraft tinggi / sedang / rendah | 0 / 1 / 427 | 0 / 1 / 363 |

Jumlah tampilan mencakup delapan kemungkinan hasil tiga kartu dan 19 kemungkinan hasil latihan ulang. HTML memakai ulang layar, sehingga pemilihnya hanya berisi 97 tampilan. Rancangan juga memakai sepuluh komponen induk untuk navigasi dan suara. Empat puluh pasangan teks dan latar yang diperiksa generator memenuhi batas kontras AA. Angka ini hanya mencakup pasangan yang diuji.

- **F1–F3, F8, F14.** FigCraft menyimpan pilihan, daftar kartu yang terlewat, tujuan untuk melanjutkan sesi dan label tindakan terakhir. Simulasi data interaksi hasil baca ulang MCP mencakup delapan kombinasi harian dan 26 kombinasi latihan ulang beserta 234 kali keluar dan melanjutkan sesi. Semua tujuan dan skor sesuai. Prototipe HTML juga lulus delapan kombinasi harian dan tujuh latihan ulang dengan semua jawaban benar.
- **F4–F7, F12, F15.** Papan harian mendapat ilustrasi kereta di depan gunung yang menggunakan warna dari dua tema. Tombol utama setinggi 56 px, soal singkat memakai karakter 72 px dan kemajuan sesi menggunakan satu penanda. Penyesuaian terakhir menjaga bentuk lingkaran, ruang di bawah karakter dan angka 149/674 sesudah sesi.
- **F9–F11, F13.** Detail, konfirmasi dan catatan menggunakan kata yang dipilih. Status hafal di HTML menyebut perubahan jadwal. Bagian Progres dapat digulir sampai latihan partikel. Lembar 20 dan 21 dapat ditutup lewat ikon Tutup. Di HTML pada 320 × 640, ketukan di luar lembar dan Escape juga berhasil.
- **Pemeriksaan visual.** Ekspor 122 PNG layar dan empat PNG sistem desain telah diperiksa. Seluruh 97 tampilan HTML diperiksa di Chromium pada 320 × 640, 360 × 740, 390 × 844 serta 390 × 888. Uji mencakup kedua tema, simulasi backup, impor dan ekspor, berpindah dari umpan balik, menyunting cerita, mencari kata, dan mengulang kesalahan. Peninjauan visual akhir memberikan keputusan **ship** untuk rancangan.

## Batas yang perlu diketahui

- Pada papan FigCraft, nomor, panjang jalur soal, menit, jumlah jawaban harian dan beberapa label pendamping merupakan contoh tetap. Untuk melihat penghitung yang mengikuti antrean, gunakan HTML. Simulasi membaca aksi tersimpan dari MCP. Pemutaran di editor FigCraft dan pemakaian pada HP tetap perlu diperiksa.
- Satu catatan sedang terkait delapan ukuran huruf. Skala dipertahankan untuk membedakan teks antarmuka dengan huruf Jepang. Catatan rendah mencakup 212 garis tepi, 85 bobot teks dan 66 tanda titik. Periksa garis halus di HP saat cahaya terang. Kalender sempit di web menyesuaikan tujuh kolom dengan lebar layar sehingga bidang sentuh dapat lebih kecil dari ukuran di papan Android.
- Data contoh bertahan selama tab terbuka. Pengaturan, audio, AI, cadangan, impor, dan latihan di luar sesi harian hanya memperagakan sebagian alur. Memuat ulang menghapus perubahan sementara. Tidak ada perubahan pada data pengguna, mesin SRS maupun APK.
- Sumber rancangan adalah label dan warna aplikasi v0.13.0 dan data belajar proyek. Kereta, gunung, jalur, ikon dan papan nama berasal dari [bentuk vektor proyek](prototype/boards.js). PNG merupakan ekspor FigCraft. Pratinjau di atas menyusun lima ekspor asli.
