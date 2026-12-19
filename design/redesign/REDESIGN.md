# Kotodama · Acuan implementasi Papan Stasiun

**Mulai dari [kotodama.html](../exports/kotodama.html).** Ini acuan visual dan interaksi untuk revisi kedua, disatukan pada 19 Desember 2026. Salin berkas itu saja untuk mencobanya di HP. [Alamat lama](index.html) membuka prototipe yang sama dari dalam repo.

Aplikasi v0.13.0 sudah menerapkan sebagian rancangan awal. Revisi kedua memperbarui komposisi dan jangkauan satu tangan. Perubahan di folder desain belum mengubah APK.

![Beranda, kartu baru, soal, umpan balik dan ringkasan](../alur-latihan.png)

## Pegangan saat dua contoh berbeda

| Keputusan | Acuan |
| --- | --- |
| Urutan isi, penempatan tombol dan transisi | [Prototipe luring](../exports/kotodama.html). Mulai dari Beranda agar penghitung mengikuti sesi. |
| Ukuran, warna, huruf dan bentuk | [Sistem desain](../DESIGN.md) dan empat papan di [kotodama.figcraft](../kotodama.figcraft). [Panduan Android](../../docs/DESIGN.md) memuat area aman, tema dan ekspor. |
| Fitur, cakupan level, hitungan dan penyimpanan | [Keputusan produk](../../docs/DECISIONS.md), [spesifikasi](../../docs/SPEC.md) dan kode aplikasi. Pertahankan perilaku yang belum diperagakan di HTML. |
| Label dan data | [i18n.rs](../../crates/app/src/i18n.rs), [main.rs](../../crates/app/src/main.rs) dan hasil perhitungan [drill.rs](../../crates/core/src/drill.rs). Tanggal, skor, jumlah kartu, level dan durasi di gambar adalah contoh. |
| Urutan pekerjaan | [PLAN-IMPLEMENTASI.md](PLAN-IMPLEMENTASI.md). Gunakan matriks di bawah untuk memeriksa cakupan. |

Jika nomor soal di FigCraft berbeda dari antrean interaktif, ikuti urutan di HTML dan gunakan data sesi aplikasi untuk angkanya. Bila kontrol aplikasi belum punya contoh, pertahankan aksesnya dan gunakan komponen terdekat pada sistem desain. Catat perbedaan di sini sebelum menambahkan perilaku baru.

## Lima layar inti

| Layar | Keputusan untuk revisi kedua |
| --- | --- |
| 01 Beranda | Tampilkan beban hari ini, durasi, jalur JLPT dan status jadwal. *Latihan lain* membuka pilihan tambahan. Tombol utama tetap di atas tab. |
| 17 Kartu baru | Kenalkan arti, bacaan, contoh, audio dan cerita sebelum menguji. Pertahankan urutan pengenalan dari sesi aplikasi. |
| 02 Latihan | Huruf Jepang dominan. Pilihan bacaan satu kolom, kanji dan partikel dalam kisi. Pertahankan *Saya belum tahu*. |
| 03 Umpan balik | Jawaban di kiri dan pilihan pengguna di kanan. Jika pengguna belum tahu, tampilkan jawaban tanpa pilihan fiktif. *Cerita Saya* mengikuti kartu yang diuji. Setelah disimpan, tampilkan cuplikan dan aksi *Ubah*. Catatan prototipe hanya bertahan sampai halaman dimuat ulang. Gunakan *Lihat ringkasan* pada langkah terakhir. |
| 04 Ringkasan | Tampilkan skor putaran pertama, kemajuan yang benar-benar terjadi dan kartu yang terlewat. Tawarkan ulang salah bila ada. Beranda mempertahankan hasil setelah sesi. |

## Audit cakupan aplikasi v0.13.0

Kolom pertama mengikuti 16 varian `Screen` di [main.rs](../../crates/app/src/main.rs). Nomor merujuk ke [ekspor FigCraft](../exports/screens/). Kolom terakhir mencakup fitur yang hanya dicontohkan sebagian atau membutuhkan data dan layanan asli. Uji bagian ini pada aplikasi saat implementasi.

| Layar aplikasi | Contoh visual | Yang harus tetap bekerja di aplikasi |
| --- | --- | --- |
| `Home` | 01, 18, 20–21, 76–78, 123–125 | Latihan lain, pengantar, jadwal tertinggal, tanpa tanggal, kuota tambahan, sesi tersimpan lintas buka aplikasi, latihan bebas dan kartu lemah. |
| `Drill` | 02–03, 14, 17, 23–24, 26, 28–30, 34–35, 39, 47–65, 86–97 | Ketik romaji, dengar, ingat, isi kalimat, pola dan konjugasi. Jaga pemilihan pengecoh, antrean, audio, sesi tersimpan dan tombol kembali. |
| `Summary` | 04, 19, 66–69, 98–122 | Hitungan awal, pembeda SRS dan latihan bebas, pengulangan hanya kartu terlewat, tujuan kembali sesuai jenis sesi. |
| `Browse` | 05, 11–12, 16, 36–37 | Pencarian, filter, batas target JLPT, pilihan banyak, daftar kosong, latihan kelompok dan akses tindakan AI. |
| `Detail` | 06, 13, 25, 27, 41, 70–75, 79–85 | Kotoba berpindah lewat bilah atas, kanji lewat pita. Pertahankan status hafal, retensi, kanji mirip, catatan dan kartu asal saat kembali. |
| `Progress` | 15, 22, 126–134 | Satu halaman bergulir dengan statistik yang dapat dibuka dan ditutup. Uji riwayat kosong, retensi, pasangan tertukar dan pintasan latihan. |
| `Settings` | 07, 33, 42–43 | Tema otomatis, tanggal, hari libur, pengingat, furigana, suara, mode ketik, pilihan SRS, pembaruan serta backup dan pemulihan. |
| `Commute` | 10 | Pilihan bab dan suara, putar, jeda, hentikan, pemutar mini, layar mati serta tombol headset. HTML hanya menyimulasikan pemutaran. |
| `CsvPreview` | 08 | Pratinjau data nyata, konflik, berkas tidak valid dan pembatalan. |
| `CsvDone` | 09 | Jumlah impor aktual dan kelanjutan ke latihan tanpa kehilangan riwayat. |
| `Pack` | 44 | Pemilihan beberapa berkas, pengenalan level, kesalahan dan pembatalan. |
| `PackDone` | 45 | Hasil penggabungan, tautan target ujian dan daftar bab sesuai isi paket. |
| `AiSettings` | 32 | Tanpa kunci, tes, simpan, hapus dan kegagalan koneksi. Kunci tetap lokal dan dikecualikan dari backup. |
| `AiDraft` | 31, 46 | Bantuan dari kartu asal, sunting, buat ulang, buang dan simpan draf. |
| `AiCards` | 38 | Pilih jumlah, tinjau hasil dan simpan kartu pilihan. |
| `AiBatch` | 40 | Progres per item, penghentian, kegagalan sebagian dan hasil yang sudah tersimpan. |

HTML memiliki 109 tampilan yang dipakai ulang. FigCraft memiliki 134 tampilan karena 98–122 adalah 25 variasi Ringkasan tambahan. Implementasikan satu tampilan Ringkasan berbasis data. Variasi itu berguna sebagai kasus uji.

## Progres

[Progres](../exports/progres.png) menyatukan tujuan JLPT dan tabel materi di atas dua tombol latihan. *Latih kartu lemah* mencontohkan dua dari delapan kartu. *Bedakan 2 pasang kata* membuka dua soal dengan pembahasan. *Statistik latihan* membuka rincian di bawah tombol dalam HTML dan mengarah ke papan 22 di FigCraft. *Latih は* mencontohkan satu soal partikel. Kedua contoh singkat ini kembali ke Progres dan tidak mengubah sesi harian.

Pada [layar kecil](../exports/progres-kecil.png), letakkan jumlah kartu N4 di bawah *Telusuri semua* agar label tombol tetap utuh. Saat pengguna kembali dari latihan singkat, pulihkan fokus dan posisi tombol asal. Jika orientasi berubah, pastikan seluruh tombol masih terlihat. Pada [Statistik latihan dalam tema gelap](../exports/progres-statistik-gelap.png), angka dan nama hari tetap terbaca saat tombol disentuh.

Pada contoh ini, setelah satu kartu baru diperkenalkan, jumlah kartu yang dikuasai tetap 148 dari 674 di Progres, Ringkasan dan detail bab. Aplikasi menghitung penguasaan dari riwayat tiap kartu. Gunakan data aktual untuk jumlah soal, pasangan yang tertukar, partikel terlemah dan angka pada tabel.

## Beranda ringkas

[Beranda](../exports/beranda.png) memakai satu tombol utama sesuai keadaan sesi. *Latihan lain* membuka kartu lemah, Mode Motor, pola dan partikel, serta latihan bebas. Saat sesi tertunda, pilihan terakhir menjadi *Mulai sesi baru*. Setelah sesi selesai, latihan bebas menjadi tindakan utama dan pilihan terakhir beralih ke penambahan kuota. Menutup lembar mengembalikan keadaan sebelumnya.

Di layar kecil, pertahankan area sentuh minimal 48 dp dan beri ruang sendiri untuk teks di atas rel. *Latihan lain* dan tombol utama tetap di atas tab, berjarak 16 dp pada papan acuan. Sisakan ruang gestur sesuai perangkat. Saat teks membesar, bagian di atas tombol bisa digulir. Setelah lembar ditutup, kembalikan fokus ke *Latihan lain*. [Audit Beranda](../audit-beranda.html) merekam kondisi sebelum penyederhanaan.

## Penyesuaian untuk jendela pendek dan lanskap

Gunakan [prototipe luring](../exports/kotodama.html) untuk memeriksa perubahan saat jendela diubah ukurannya. Papan FigCraft tetap menjadi acuan potret 390 × 844. Kedua tata letak memakai data dan tujuan tombol yang sama.

- **Potret pendek**. Saat tinggi area aplikasi kurang dari 590 px, kereta tampil lebih kecil di samping beban sesi. Daftar *Latihan lain* bisa digulir tanpa menggeser tombol tutup. Di [Ringkasan pada lebar 320 px](../exports/ringkasan-320.png), ketiga kartu yang perlu diulang terlihat di atas tombol.
- **[Beranda lanskap](../exports/beranda-lanskap.png)**. Pada jendela lanskap selebar minimal 600 px dan setinggi maksimal 540 px, letakkan papan di kiri, jalur dan tombol di kanan, serta navigasi di tepi kanan. Tampilkan empat pilihan *Latihan lain* dalam dua kolom.
- **[Latihan lanskap](../exports/latihan-lanskap.png)**. Letakkan kartu, arti dan bacaan di kiri. Contoh, catatan dan tombol aksi di kanan. Pada tinggi jendela hingga 332 px, susun jawaban dua kali dua sesuai urutan baca. Pertahankan antrean, pilihan jawaban dan draf cerita saat pengguna memutar HP. Bagian contoh dan catatan dapat digulir sendiri.

- **[Progres lanskap](../exports/progres-lanskap.png)** memakai dua kolom mulai lebar 540 px pada jendela lanskap setinggi maksimal 540 px. Tujuan ujian dan tabel berada di kiri, latihan dan statistik di kanan, navigasi di tepi kanan.
- **[Progres di tablet](../exports/progres-tablet.png)** memakai dua kolom dalam kedua orientasi pada layar sentuh selebar minimal 600 px. Jika tingginya minimal 680 px, buka statistik sejak awal. Pertahankan pilihan pengguna setelah ia membuka atau menutupnya.
- **Pasangan kata dan [contoh partikel](../exports/partikel-lanskap.png)** mengikuti ukuran jendela Progres. Pada dua kolom, letakkan soal di kiri dan pilihan jawaban di kanan. Setelah dijawab, tampilkan hasil di kiri dan pembahasan beserta tombol lanjut di kanan. Pada satu kolom, letakkan pilihan di bawah soal. Jika teks besar memerlukan ruang tambahan, izinkan gulir vertikal. Saat kembali, arahkan fokus ke tombol latihan asal.

Penyesuaian dua kolom mencakup Beranda, *Latihan lain*, Progres, contoh pasangan kata dan partikel, pengenalan kartu, soal harian, [umpan balik](../exports/umpan-balik-lanskap.png) dan Ringkasan. Layar pendamping lainnya memakai tata letak potret yang bisa digulir. Ukuran di atas mengikuti piksel CSS prototipe. Saat menerapkan di Android, gunakan ruang jendela yang tersedia setelah memperhitungkan area sistem.

## Dari rancangan awal ke revisi kedua

- **F1–F6 dalam usulan awal** tercakup oleh alur harian, pengenalan, pengaturan kartu mirip, *Saya belum tahu*, kartu lemah dan Ringkasan. Untuk F3, ikuti D-061 tentang kanji mirip.
- **F7–F9** tetap mencakup hari libur, Mode Motor dan furigana. F10 tentang bacaan bertingkat tetap usulan terpisah. Piktogram kartu tetap dibatalkan.
- **A1–A6** mencakup bantuan, draf, penambahan kartu, pembuatan massal, pengaturan dan kondisi tanpa kunci. Pertahankan akses opsional, termasuk saat layanan tidak tersedia.
- **I1–I8** mencakup pengantar, ilustrasi dan keadaan khusus. Periksa juga kondisi memuat, data kosong, galat dan pembatalan di tiap alur.
- Kode F1–F15 di [kritik kedua](../KRITIK.md) adalah nomor temuan audit yang terpisah dari usulan awal.

## Pemeliharaan dan arsip

Sunting [boards.js](../prototype/boards.js) untuk komposisi bersama dan [prototype.js](../prototype/prototype.js) untuk perilaku contoh. [Generator](../build-figcraft.js) menghasilkan HTML luring serta perintah FigCraft dari sumber tersebut. Ikuti [langkah regenerasi](../../docs/DESIGN.md) lalu jalankan `node design/build-figcraft.js --check`.

[Mockup awal](arsip/2026-12-08/index.html), [catatan desain](arsip/2026-12-08/REDESIGN.md) dan [rencana lama](arsip/2026-12-08/PLAN-IMPLEMENTASI.md) disimpan untuk riwayat. Instruksi versi, cabang dan ukuran di arsip hanya berlaku untuk pekerjaan terdahulu.
