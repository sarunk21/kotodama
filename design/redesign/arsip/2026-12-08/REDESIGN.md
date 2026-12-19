# Redesign Kotodama: Papan Stasiun (usulan inti)

Status: **usulan**. Arah dan 5 layar inti disetujui Kautsar (8 Des 2026); 11 layar lainnya menunggu tinjauan. Ini dokumen desain saja dan belum mengubah aplikasi. File FigCraft (`design/kotodama.figcraft`) dan prototipe lama tetap 1:1 dengan aplikasi yang berjalan, sesuai AGENTS.md §2. Hasil akhirnya baru masuk FigCraft saat implementasi.

- Mockup: [`index.html`](index.html), berisi sistem desain, 5 layar inti, dan 11 layar lainnya, masing-masing 390×844. Nomor layar mengikuti katalog FigCraft yang sekarang.
- Arah visual: Papan Stasiun (駅名標), dipilih Kautsar pada 8 Des 2026.
- Batasan yang dikunci: palet Indigo Ink tetap, font sistem tetap. Motivasi utamanya target JLPT dan laju harian. Tidak ada fitur yang wajib dipertahankan.

---

## 0. Sumber data (keputusan 8 Des 2026)

- **Kotoba N5–N1 dari deck Nihongo to Japan (NTJ)**, dipasang di HP lewat layar "Pasang paket data", bukan ditanam ke APK. Hasil cek situs nihongotojapan.com/id: footer hanya berbunyi "© Nihongo to Japan", halaman Ketentuan layanan kosong, dan kartu kosakata dijual sebagai fasilitas paket berbayar. Tidak ada lisensi untuk menyebarkan ulang, jadi Q-09 dan D-037 tetap berlaku: data NTJ tidak masuk repo, APK, atau backup. Kautsar memilih jalur ini.
- **Kanji N5–N1 tetap dari OpenJLPT/EDRDG** (CC BY-SA 4.0). CSV NTJ tidak berisi kartu kanji. Jumlah di `content-src/openjlpt/`: N3 387, N2 398, N1 1.345. N5/N4 mengikuti angka aplikasi (108/199).
- **Isi paket:** N5 698, N4 804, N3 835, N2 476, N1 646 kartu (total 3.459), dalam 189 pelajaran. N2 jauh lebih kecil dari daftar kosakata JLPT biasa karena deck mengikuti materi pelajaran.
- **Progres lama:** guid kotoba `kotodama:kotoba:<kata>:<bacaan>` tetap dipakai bila kata dan bacaan cocok. Jumlah yang tidak cocok perlu dihitung dulu sebelum migrasi.
- **Pekerjaan implementasi (belum dimulai):**
  - Importir menerima N3–N1 (sekarang ditolak, lihat D-037), dan level dibaca dari file.
  - Arti Indonesia untuk sekitar 2.100 kanji N3–N1 (ditulis sendiri atau lewat AI BYOK, tidak disalin).
  - Target ujian per level di core.
  - Mesin konjugasi diperluas ke bentuk N4, dan drill pola memakai kartu 〜 dari paket untuk N3–N1.
  - Keputusan baru di DECISIONS.md yang menggantikan sebagian D-037 dan Q-05.

## 1. Kritik desain sekarang

| # | Temuan | Dampak |
|---|---|---|
| K1 | Semua blok berbentuk kartu putih yang sama: radius besar dan bayangan 3 px di bawah. Beranda punya 7 kartu dengan bobot visual yang setara. | Mata tidak tahu harus mulai dari mana. Tidak ada hierarki. |
| K2 | Beranda tidak menjawab pertanyaan inti, yaitu apakah aku masih sesuai jadwal ke ujian. Tanggal JLPT tersimpan di Pengaturan tapi tidak dipakai di Beranda. | Fitur target ujian tidak terasa manfaatnya. |
| K3 | Segmen Campur/Kana/Kanji/Kotoba di atas tombol Mulai memaksa satu keputusan sebelum belajar. Padahal pilihan default (Campur) hampir selalu benar. | Satu ketukan ekstra dan beban berpikir setiap hari. |
| K4 | Grid ubin 2×2 (Mode Motor, Dengar, Kilat 5, Tata bahasa) memberi bobot yang sama pada empat hal dengan frekuensi pakai yang sangat berbeda. | Kesan dasbor, bukan satu langkah berikutnya. |
| K5 | Umpan balik dan ringkasan menyisakan ruang kosong besar di bawah. | Ruang yang bisa dipakai untuk mengajar, seperti contoh atau beda kata mirip, terbuang. |
| K6 | Ringkasan menampilkan centang hijau berapa pun skornya. | Melanggar prinsip "angka jujur". |
| K7 | Ringkasan punya dua sampai tiga tombol berbobot sama ("Kembali ke Beranda", "Mulai sesi baru"). | Tidak ada satu aksi yang jelas. |
| K8 | Warna tahap SRS bercampur antara hijau, biru, dan abu-abu, berbeda di tiap layar. | Tahap kartu tidak terbaca konsisten. |
| K9 | Label kecil di atas judul (eyebrow) dipakai di hampir semua kartu ("HARI INI", "CONTOH KALIMAT"). | Template, menambah teks tanpa menambah info. |
| K10 | Kartu baru langsung diuji tanpa diperlihatkan dulu. | Menebak hal yang belum pernah dilihat itu frustrasi dan lemah secara pedagogi (lihat §3). |

## 2. Yang diubah redesign (5 layar inti)

**Sistem**
- Modul memakai garis tipis 1 px tanpa bayangan. Judul modul jadi tab kecil di kiri atas.
- Indigo penuh hanya untuk posisi sekarang dan langkah berikutnya.
- Satu tangga indigo 5 langkah untuk tahap SRS di semua layar.
- Seluruh ukuran pada grid 4/8 px. Satu tombol utama per layar, di zona jempol.

**Beranda**
- Jalur ke JLPT berisi empat stasiun (Kana, Kanji N5, Kotoba N5, Ujian) dengan posisi hari ini, laju yang dibutuhkan, dan status jadwal.
- Papan "Hari ini" memuat jumlah kartu, rinciannya, perkiraan menit, pita kemarin dan besok, serta satu tombol.
- Sisanya tampil sebagai baris tipis: kartu lemah, Mode Motor, Pola dan partikel.

**Kartu baru (layar baru)**
- Kartu baru diperlihatkan dulu: arti, bacaan, contoh kotoba, tombol dengar.
- Ada ajakan menulis cerita sendiri.
- Kartu diuji beberapa soal kemudian.

**Latihan**
- Satu soal per layar, dengan pilihan bernomor 1–4.
- Tambahan "Saya belum tahu" supaya tidak perlu menebak.

**Umpan balik**
- Jawaban dan pilihanmu ditaruh berdampingan, lengkap dengan arti.
- Disusul contoh kalimat dan ajakan menulis cerita untuk membedakan kata yang tertukar.
- Pesan "Kartu ini muncul lagi sebelum sesi selesai" menggantikan "(jumlah soal +1)".

**Ringkasan**
- Skor jujur, tanpa centang hijau kalau ada yang salah.
- Ruas jalur yang bertambah hari ini dan daftar kartu yang tertukar.
- Satu aksi utama sesuai hasil, ditambah perkiraan beban besok.

## 3. Best practice belajar (dari riset) dan penerapannya

| Prinsip | Bukti | Di Kotodama |
|---|---|---|
| Latihan mengingat lebih kuat daripada membaca ulang | Karpicke & Roediger 2008; Dunlosky dkk. 2013 | Telusuri bukan cara belajar. Ajakan ke latihan selalu lebih menonjol daripada ajakan menelusuri. |
| Jarak ulangan disesuaikan dengan tanggal ujian | Cepeda dkk. 2008 | Jalur ke JLPT dan "perlu N kartu baru per hari" dihitung mundur dari tanggal ujian. |
| Perlihatkan dulu, baru uji, untuk hal yang arbitrer seperti kanji | Pola pelajaran WaniKani; efek generasi | Layar Kartu baru. |
| Umpan balik langsung dan singkat, lalu ditanya ulang di sesi yang sama | Riset umpan balik; ulang-salah | Kartu salah diulang sebelum sesi selesai (sudah ada), sekarang dijelaskan dengan bahasa jelas. |
| Pisahkan kata yang mirip (待/持, 行/来) sampai stabil, lalu buat kartu kontras | Riset interferensi | Umpan balik berdampingan dan "tertukar dengan …" di ringkasan. Usul fitur F3. |
| Cerita buatan sendiri lebih awet daripada mnemonik pemberian | Efek generasi | "Tulis ceritamu" di Kartu baru dan Umpan balik. Mnemonik bawaan tetap ada, tapi bukan inti. |
| 5–10 kartu baru per hari dan target retensi ≤90% | Opsi dek Anki; FSRS | Laju harian di Beranda, diusulkan batas atas wajar. |
| Streak pemaaf yang tidak menyorot streak putus | Riset motivasi | Chip streak kecil dan tenang. Usul jeda libur (F7). |
| Heatmap bukan metrik utama | | Heatmap turun ke Progres, tidak di Beranda. |
| Furigana hanya untuk kanji yang belum dikuasai | | Usul F9. |

Sumber lengkap (38 URL) ada di laporan riset sesi ini, antara lain pubmed 18276894, pubmed 19076480, aft.org (Dunlosky), docs.ankiweb.net/deck-options.html, knowledge.wanikani.com/wanikani/srs-stages/, dan jlpt.jp/e/faq/.

## 4. Rekomendasi fitur

### Tambah (urut nilai dibanding usaha)
| ID | Fitur | Usaha | Alasan |
|---|---|---|---|
| F1 | **Rencana harian dari tanggal ujian**: jalur, laju yang dibutuhkan, status sesuai/terlambat | M | Inti motivasi yang kamu pilih. |
| F2 | **Kartu baru: lihat dulu, baru diuji** (sudah disetujui di audit) | S | Pedagogi dasar. |
| F3 | **Urutan kata mirip**: jangan kenalkan 待 dan 持 di hari yang sama, lalu buat kartu kontras setelah stabil | M | Sumber salah terbesar di kanji N5. |
| F4 | **"Saya belum tahu"** di soal | S | Data lebih jujur daripada tebakan. |
| F5 | **Kartu lemah mengajak menulis cerita sendiri** (setelah 8 kali salah) | S | Leech butuh cara baru, bukan ulangan yang sama. |
| F6 | **Ringkasan dengan satu aksi** dan perkiraan beban besok | S | Menutup sesi dengan jelas. |
| F7 | **Jeda streak** (hari libur yang direncanakan tidak memutus streak) | S | Motivasi tanpa rasa bersalah. |
| F8 | **Mode Motor default dengar pasif**: shadowing hanya opsi saat berhenti | M | Keselamatan berkendara. |
| F9 | **Furigana otomatis** hanya untuk kanji yang belum dikuasai | M | Bantu baca tanpa menopang selamanya. |
| F10 | **Bacaan pendek bertingkat** dari kata yang sudah dikuasai | L | Transfer ke membaca nyata. Nanti saja. |

### Gabung (fitur yang dobel)
| Fitur sekarang | Usul |
|---|---|
| **Kilat 5 soal**, **Dengar**, dan **Latihan bebas** adalah tiga pintu ke latihan di luar jadwal | Gabung jadi satu **Latihan bebas** dengan pilihan: jumlah (5 / 10 / 20), tipe (biasa / dengar saja), dan sumber (semua / bab / kartu lemah). Beranda cukup satu baris. |
| **Segmen Campur/Kana/Kanji/Kotoba** di Beranda dan filter yang sama di Latihan bebas | Hapus dari Beranda. Latihan harian selalu campur, dan filter hanya ada di Latihan bebas. |
| **Kartu lemah** di Beranda dan di Progres | Satu sumber: baris di Beranda. Progres hanya menautkan ke sana. |
| **"Mulai sesi baru"** di Beranda dan di Ringkasan | Hanya di Ringkasan, sebagai aksi kedua. |

### Turunkan atau hapus
| Fitur | Usul | Alasan |
|---|---|---|
| Heatmap di posisi utama | Turunkan ke bawah layar Progres | Bukan ukuran kemajuan. |
| Label "jaga streak" di Kilat 5 | Hapus | Mendorong latihan demi streak, bukan demi ingatan. |
| Mnemonik bawaan sebagai metode utama | Tetap ada, tapi tampil setelah "Tulis ceritamu" | Efek generasi lebih kuat. |
| Pitch accent (kalau direncanakan) | Tunda | Prioritas rendah di N5. |

Tidak ada fitur yang diusulkan dihapus total. Semua yang digabung tetap bisa diakses.

## 5. Copy deck (5 layar inti)

Aturan: bahasa Indonesia biasa, huruf kapital hanya di awal kalimat, tanpa emoji, tanpa label huruf besar. Tombol menyebut aksinya. Pesan salah menyebut apa yang terjadi dan apa selanjutnya.

| Tempat | Sekarang | Usulan | Catatan |
|---|---|---|---|
| Beranda, judul blok | HARI INI / 24 kartu siap | **Hari ini** · Selasa, 8 Des | Tanggal menggantikan eyebrow |
| Beranda, rincian | 14 ulangan + 10 baru | 24 kartu: 14 ulangan, 10 baru. Sekitar 9 menit. | Perkiraan menit dihitung dari rata-rata detik per kartu |
| Beranda, jalur | (tidak ada) | Jalur ke JLPT N5 · Minggu, 4 Juli 2027 | Tab modul |
| Beranda, laju | (tidak ada) | Perlu 10 kartu baru per hari | |
| Beranda, status | (tidak ada) | Sesuai jadwal / Terlambat 3 hari / Lebih cepat 2 hari | Selalu dengan ikon |
| Beranda, pita | (tidak ada) | ‹ Kemarin 18 kartu · Besok sekitar 20 › | |
| Beranda, kartu lemah | Latih | **8 kartu lemah**: Sering salah, latih sebelum kartu baru → **Latih** | Teks tetap |
| Beranda, Mode Motor | tanpa layar | Dengar kartu tanpa melihat layar → **Putar** | |
| Beranda, pola | Tata bahasa · konjugasi dan pola | **Pola dan partikel**: Partikel, konjugasi, pola kalimat → **Buka** | Nama sama dengan tab Pola |
| Beranda, selesai | Selesai untuk hari ini | **Hari ini selesai.** Besok sekitar 20 kartu. | |
| Kartu baru, tab | (layar baru) | Kartu baru · Kanji N5 | |
| Kartu baru, tombol | (layar baru) | **Uji kartu ini** | Bukan "Lanjut", supaya jelas soal menyusul |
| Kartu baru, cerita | Cerita Saya (hanya di Detail kartu) | **Tulis ceritamu**: Cerita buatan sendiri lebih mudah diingat | |
| Latihan, progres | (format sekarang belum dicek) | 7 dari 24 | |
| Latihan, lewati | (tidak ada) | Saya belum tahu | Dicatat sebagai salah |
| Latihan, bacaan | (teks soal sekarang belum dicek) | Bagaimana cara membacanya? | Pertanyaan langsung |
| Umpan balik, judul | Belum tepat | **Belum tepat** | Tetap |
| Umpan balik, ulang | Kartu ini diulang di akhir sesi (jumlah soal +1). | Kartu ini muncul lagi sebelum sesi selesai. | Tanpa rumus. Penghitung soal naik sendiri. |
| Umpan balik, label | Jawaban / Pilihanmu | Jawaban / Pilihanmu | Tetap, sekarang berdampingan |
| Umpan balik, cerita | (tidak ada) | Tulis ceritamu untuk 行く: Bantu bedakan dengan 来る | |
| Ringkasan, judul | Ringkasan sesi + centang | **22 dari 24 benar** | Centang hanya kalau 24/24 |
| Ringkasan, sub | (tidak ada) | 9 menit. 10 kartu baru sudah dikenalkan. | |
| Ringkasan, daftar | Perlu diulang | Perlu diulang (2) · "tertukar dengan 来る" | |
| Ringkasan, besok | (tidak ada) | Besok sekitar 20 kartu. Dua kartu di atas ikut masuk. | |
| Ringkasan, aksi | Kembali ke Beranda / Mulai sesi baru | **Ulangi 2 kartu salah** (utama), Ke Beranda (teks) | Kalau semua benar: **Ke Beranda** saja |
| Ringkasan, semua benar | Semua benar di sesi ini. | 24 dari 24 benar. | Angkanya sudah cukup |

## 5b. Sebelas layar lainnya

| Layar | Perubahan utama |
|---|---|
| 05 Telusuri | Filter terpilih memakai indigo lembut. Kata panduan (が – せ) di atas daftar. Tahap memakai tangga indigo. "Pilih" pindah ke tekan lama baris. Chevron per baris dihapus. |
| 11 Bab kotoba | Satu bab adalah satu pelajaran deck NTJ (N5: 47 pelajaran). Satu tombol utama "Latih bab ini" dengan bar sebaran tahap. "Hafal semua (674)" jadi "Tandai semua hafal" lewat langkah pilih. Tambah kartu dan Cerita AI digabung jadi baris "Bantuan AI". |
| 12 Pola dan partikel | Tab level N5–N1 di atas. N5 tetap materi buatan proyek. Satu tombol utama "Latih partikel". Konjugasi dan pola kalimat jadi baris. Panduan 12 partikel jadi daftar yang bisa dibuka. |
| 12b Pola N3–N1 | Kartu pola 〜 dari paket data (N3 135, N2 82, N1 90), dikelompokkan per pelajaran, dengan tombol "Latih pola N3" dan soal isi kalimat lewat AI. Tanpa paket: ajakan "Pasang paket data". N4 hampir tidak punya kartu pola di NTJ (1 kartu), jadi tab N4 berisi konjugasi bentuk N4 (potensial, pasif, kausatif, kondisional) yang perlu mesin konjugasi diperluas di core. |
| 16 Kanji | Lima level N5–N1 jadi tab bergaris bawah. N1 (sekitar 1.345 kanji) diberi penanda posisi per 100. Sel kanji utuh diwarnai tangga tahap. Satu tombol utama "Latih kanji N5". |
| 06 Detail kartu | Sebelumnya/berikutnya pindah ke app bar. "Tandai hafal" dan "Hafal & lanjut" digabung jadi "Tandai hafal" (tetap pakai konfirmasi). Cerita Saya jadi baris sendiri. |
| 13 Detail kanji | Glyph besar. Blok "Catatan" yang mengulang bacaan dihapus. Ada baris pembanding kanji mirip (待/持). Cerita bawaan disembunyikan di bawah ajakan menulis cerita sendiri. |
| 15 Progres | Jalur dan laju per jenis untuk level target di atas, level lain dilipat jadi satu baris, heatmap paling bawah. Semua angka dari sumber yang sama dengan Beranda. Desain lama menampilkan Kana 172/208 di Progres tapi 208/208 di Beranda. |
| 07 Pengaturan | Grup baru "Target" di atas, berisi target ujian (level dan tanggal) dan kartu baru per hari. Baris baru "Paket data". Tema jadi baris "Tampilan". Pilihan terpilih memakai indigo lembut. |
| 08 Pasang paket data | Menggantikan Impor CSV. Lima file NTJ (N5–N1) dipilih sekaligus, dengan jumlah kartu dan pelajaran per level. Muncul saat pertama pakai dan bisa dibuka lagi dari Pengaturan → Paket data. |
| 09 Paket terpasang | Jumlah kartu, berapa yang cocok dengan progres lama dan berapa yang baru, lalu ajakan mengatur target ujian. Tombol "Mulai latihan". |
| 10 Mode Motor | Default "Dengar saja", "Ikut bacakan" disarankan hanya saat berhenti. Tombol putar 80 px, lompat 56 px. Status suara offline jadi baris pengaturan. |

Catatan: tidak ada layar "Tata bahasa" terpisah di aplikasi. Isinya ada di 12 (tab Pola), dan baris "Pola dan partikel" di Beranda menautkan ke sana.

### Copy deck tambahan

| Tempat | Sekarang | Usulan |
|---|---|---|
| Telusuri, cari | Cari kata, bacaan, romaji, arti… | Cari kata, bacaan, romaji, arti |
| Bab, hafal semua | Hafal semua (674) | Tandai semua hafal |
| Bab, AI | Tambah kartu (AI) · Cerita AI (674) | Bantuan AI: Tambah kartu, buat cerita untuk 674 kata |
| Partikel, AI | Buat soal baru (AI) | Buat soal baru dengan AI: Kalimat baru dari kata yang sudah kamu pelajari |
| Kanji, latih | Latih semua kanji | Latih kanji N5 (mengikuti tab) |
| Kanji, ringkas | 0/307 hafal | 41 dari 108 dikuasai |
| Detail kartu, nav | ‹ Sebelumnya · 2 / 16 · Berikutnya › | ikon ‹ · 2 dari 16 · ikon › |
| Detail kartu, aksi | Tandai hafal / Hafal & lanjut › | Tandai hafal |
| Detail kartu, statistik | 3× dilatih · 1× salah | Dilatih 3 kali, salah 1 kali |
| Detail kartu, AI | Catatan & bantuan AI | Cerita Saya / Bantuan AI (dua baris) |
| Detail kanji, mengingat | Cara mengingat · Ubah / AI | Cara mengingat: Cerita Saya dulu, lalu "Lihat cerita bawaan" |
| Detail kanji, mirip | (tidak ada) | 持 memegang: Mirip, sama 土 + 寸, tapi sisi kirinya 扌 (tangan) |
| Progres, laju | Hafal per jenis | Jalur ke JLPT N5 · 208 hari lagi; "perlu 9 per hari" |
| Progres, streak | 6 hari beruntun · terbaik 14 | 6 hari berturut · terbaik 14 (satu istilah dengan Beranda) |
| Pengaturan, grup | Sesi harian | Target / Sesi / Lainnya |
| Pengaturan, suara | Default HP | Bawaan HP |
| Mode Motor, jumlah | 20 kata | 20 kartu (satu istilah dengan layar lain) |
| Paket data, judul | Impor CSV Anki | Paket data |
| Paket data, pengantar | (tidak ada) | Kotoba diambil dari deck Anki Nihongo to Japan milikmu. Pilih kelima file CSV sekali saja; datanya disimpan di HP ini. |
| Paket data, catatan | Hanya untuk pemakaian pribadi | **Hanya di HP ini**: Paket tidak ikut Backup JSON dan tidak dibagikan. Progres lama untuk kata yang sama tetap dipakai. |
| Paket data, aksi | Impor 623 kartu / Batal | Pasang 3.459 kartu / Nanti saja |
| Paket terpasang, aksi | Latihan sekarang | Mulai latihan |
| Pengaturan, target | (tanggal JLPT di bagian lain) | Target ujian: JLPT N5 · Minggu, 4 Juli 2027 |
| Mode Motor, mode | (shadowing selalu aktif) | Cara putar: Dengar saja / Ikut bacakan |
| Mode Motor, catatan | Tetap jalan saat layar mati dan bisa dikendalikan dari intercom helm. | Layar boleh mati. Kendalikan dari tombol intercom helm. |
| Mode Motor, audio | Atur audio & timer · 1.0x JP · 1.2x ID · 2.5d | Audio dan jeda · 1,0× JP · 1,2× ID · 2,5 dtk (desimal koma) |

Istilah: aksi memakai **hafal** ("Tandai hafal"), sesuai PRODUCT.md dan aplikasi sekarang. Label tahap tetap **Dikuasai** (`STAGE_MASTERED`). Kalau mau satu istilah saja, ini keputusan terpisah karena mengubah label tahap di seluruh aplikasi.

## 5c. Fitur AI (DeepSeek, BYOK)

Aplikasi sekarang punya tujuh titik AI yang tersebar: tombol "Buatkan cerita (AI)" dan "Buatkan contoh kalimat (AI)" di detail kartu, "Cara membedakan (AI)" untuk kata yang tertukar, "Tambah kartu (AI)" di bab, "Cerita AI" massal per bab dan per level kanji, "Buat soal baru (AI)" di partikel, dan API key di Pengaturan. Redesign sebelumnya baru menyebutnya sebagai baris "Bantuan AI". Layar A1–A6 di mockup menggambarnya:

| Layar | Isi |
|---|---|
| A1 Bantuan AI | Satu lembar dari detail kartu: Buat cerita, Buat contoh kalimat, Cara membedakan (hanya kalau ada pasangan tertukar). Baris kecil menyebut data apa yang dikirim ke DeepSeek. |
| A2 Draf cerita | Draf bisa diedit, tidak tersimpan otomatis, batas 360 karakter. Aksi: Simpan ke Cerita Saya, Buat ulang, Buang draf. |
| A3 Tambah kartu | Tema opsional, jumlah 5/10, hasil berupa daftar yang bisa dicentang. Kata yang sudah ada di bab tidak bisa dipilih. Tombol menyebut jumlahnya: "Simpan 4 kartu ke bab". |
| A4 Cerita AI satu bab | Kemajuan per kata (3 dari 8, Tersimpan / Sedang dibuat / Menunggu). "Hentikan" tidak membuang yang sudah tersimpan. |
| A5 Pengaturan AI | Key tersamar, status "Tersambung" sebagai baris, Tes lagi, Hapus key. Penjelasan data dan biaya ditulis sekali di sini. |
| A6 Tanpa key | Lembar "Butuh API key DeepSeek" dengan tombol langsung ke A5, menggantikan pesan galat setelah tombol AI ditekan. |

Pembuat soal partikel memakai pola yang sama dengan A3 (fokus opsional, jumlah, pratinjau soal sebelum disimpan).

### Copy AI

| Sekarang | Usulan | Alasan |
|---|---|---|
| Catatan & bantuan AI | Cerita Saya / Bantuan AI (dua baris) | Dua hal berbeda dalam satu label |
| Buatkan cerita (AI) · Buatkan contoh kalimat (AI) · Cara membedakan (AI) | Satu lembar "Bantuan AI untuk 先生": Buat cerita, Buat contoh kalimat, Cara membedakan | Label "(AI)" tidak perlu diulang di tiap tombol |
| Edit / AI · Ubah / AI | Tulis (Cerita Saya) dan Bantuan AI terpisah | Garis miring menggabungkan dua aksi |
| Isi API key DeepSeek dulu di Pengaturan. | Lembar A6: Butuh API key DeepSeek + Buka Pengaturan AI | Langsung ada jalan keluarnya |
| AI masih membuat cerita… | Membuat cerita untuk kata yang belum punya Cerita Saya. 3 dari 8. | Kemajuan nyata, bukan menunggu tanpa angka |
| AI berhenti di tengah jalan ({n} tersimpan): {e} | Berhenti di kata ke-4. 3 cerita tersimpan. Coba lagi untuk melanjutkan. | Pesan teknis {e} dipindah ke log, bukan ke layar |
| Gagal membaca JSON DeepSeek: {e} · Format soal dari AI tidak sesuai. Coba lagi. | Jawaban DeepSeek tidak bisa dipakai. Coba lagi. | "JSON" istilah teknis; satu pesan untuk semua galat format |
| {added} soal partikel AI baru tersimpan untuk latihan offline! | {added} soal baru tersimpan. Bisa dilatih tanpa internet. | Tanpa tanda seru |
| Tersambung ke DeepSeek. API key aktif. | Tersambung (baris status di A5) | Status tetap terlihat, bukan toast yang hilang |
| API key DeepSeek (hanya disimpan di HP ini) | Label: API key DeepSeek. Catatan terpisah: Key hanya disimpan di HP ini dan tidak ikut Backup JSON. | Label pendek, penjelasan di bawah |
| Menghubungi DeepSeek… | Tetap | Sudah jelas |

## 5d. Audit copy dan UX (semua layar mockup)

Sudah diperbaiki di mockup:
- Satu nama dan satu aksi untuk mnemonik pribadi: **Cerita Saya** dan **Tulis cerita**. Sebelumnya ada "Tulis ceritamu", "Tulis ceritaku", dan "Cerita Saya" di layar berbeda.
- Klaim "cerita buatan sendiri lebih mudah diingat/lebih awet" muncul di tiga layar. Sekarang cukup "Belum ada. Tulis dengan kata-katamu sendiri." Alasannya dijelaskan sekali di layar pengantar (bukan di tiap kartu).
- Kartu baru punya dua penghitung berdampingan (titik 3 dari 10 dan "3 dari 24"). Titik dihapus; tab modul menyebut "Kartu baru 3 dari 10".
- Baris "Bantuan AI" di detail kartu menjanjikan "terjemahan Indonesia", padahal AI tidak menerjemahkan. Diganti "Buat cerita atau contoh kalimat".
- Paket data menyebut "disimpan di HP ini" dua kali. Pengantar dipendekkan jadi "Pilih kelima file CSV dari deck Anki Nihongo to Japan. Cukup sekali."
- Baris kanji mirip dipendekkan: "Mirip, tapi sisi kirinya 扌 (tangan)".
- Tidak ada tanda pisah panjang (em dash) di mockup maupun dokumen ini.

Masih jadi rekomendasi untuk implementasi:
- **Titik tengah (·) terlalu sering** dipakai untuk menggabungkan info (tab modul, baris meta). Di layar padat ini wajar, tapi batasi satu per baris.
- **Subjudul baris di Beranda** ("Dengar kartu tanpa melihat layar") berguna minggu pertama, lalu jadi bacaan berulang. Usul: tampil sampai fitur pernah dibuka sekali.
- **Pesan galat teknis** (`{e}`, "JSON", "Respons AI kosong.") jangan tampil ke layar. Satu pesan: apa yang gagal dan apa yang bisa dilakukan; detail teknis ke log.
- **Hafal vs Dikuasai** masih dua istilah (aksi vs label tahap). Keputusan terpisah.

## 5e. Ikon dan ilustrasi

### Satu keluarga garis
Ikon UI dan ilustrasi memakai aturan yang sama. Yang berbeda hanya ukuran dan banyaknya detail.

- Tebal garis di layar selalu 2 px, di ukuran berapa pun (`vector-effect: non-scaling-stroke`). Tab aktif di navigasi 2,5 px.
- Ujung dan sudut garis membulat. Tanpa bayangan, tanpa gradien.
- Garis memakai warna teks atau indigo (`currentColor`). Satu bidang indigo lembut, paling banyak satu bidang indigo penuh. Karena semua warna lewat token, satu file SVG ikut mode gelap.
- Tidak ada emoji atau karakter Unicode sebagai ikon. Status bar, panah, dan sinyal digambar.

| Jenis | Ukuran | Contoh |
|---|---|---|
| Ikon UI | 16 sampai 22 px | navigasi, Dengar, centang |
| Ilustrasi | 140 sampai 300 px | papan nama, rel kosong, karcis, kereta tiba, buku catatan |

Sumber ikon UI untuk implementasi: **Tabler Icons** (MIT, 6.916 ikon, grid 24, garis 2 px, ujung membulat; terverifikasi di repo resminya Desember 2026). Hanya untuk ikon UI; ilustrasi digambar sendiri.

### Piktogram kartu: dibatalkan (9 Des 2026)
Kautsar memutuskan kartu tidak memakai gambar. Kartu baru, latihan, dan umpan balik cukup berisi kata, bacaan, arti, dan contoh kalimat. Layar G1 (kotoba bergambar), G2 (kanji "Dari gambar"), dan G3 (latihan pilih gambar) dihapus dari mockup, begitu juga versi gelapnya.

Hasil kerja yang sudah ada (156 SVG, daftar `n5-piktogram.tsv`, lembar `uji-piktogram.html`) dipindah ke `arsip/piktogram/`, tidak dihapus, kalau suatu saat dipakai lagi.

### Papan nama stasiun (komponen)
Diambil dari papan nama di peron Jepang (駅名標): nama tempat di tengah, lingkaran level di kiri atas, pita indigo penuh di bawah berisi yang sebelum dan sesudahnya. Garis tepi 2 px indigo, sudut 12 px.

Hanya dipakai di layar yang memang punya posisi "sebelum dan sesudah", supaya tetap berarti:
- **Beranda, kartu Hari ini:** pita berisi kemarin dan besok (informasi, bukan tombol).
- **11 Bab kotoba:** nama pelajaran; pita pindah ke pelajaran sebelum atau berikutnya.
- **13 Detail kanji:** kanji besar; pita pindah ke kanji sebelum atau berikutnya di level itu, menggantikan panah di app bar.
- **I1 Pengantar:** versi ilustrasi (かな ke かんじ).
- **Kartu baru (行):** lingkaran level, jenis kartu (Kanji/Kotoba), glyph; pita kiri membuka lagi kartu baru sebelumnya, pita kanan menyebut urutan hari ini (3 dari 10).
- **Soal latihan (02):** bingkai papan yang sama (2 px indigo) tanpa pita, karena soal tidak punya sebelum dan sesudah yang perlu ditampilkan.

Bagian pita yang berupa tombol tingginya 44 px dan tiap sisinya punya label; panah digambar, bukan karakter teks. Tidak dipakai untuk modul daftar, umpan balik, atau ringkasan.

### Ilustrasi
Lima ilustrasi garis (keputusan 9 Des 2026: tetap gaya garis indigo, tidak memakai gaya karakter gemuk ala aplikasi belajar populer). Semua digambar sendiri sebagai SVG inline, 1 sampai 2 KB per gambar, warna lewat `currentColor` dan token sehingga satu file ikut mode gelap.

Aturan penempatan:
- Hanya untuk momen keadaan: pertama kali, kosong, selesai, galat. Tidak pernah di layar tugas (Kartu baru, Latihan, Umpan balik), di daftar, di Pengaturan, atau di Mode Motor.
- Makin sering keadaannya terlihat, makin kecil gambarnya. Keadaan yang muncul hampir setiap hari tidak diberi gambar.
- Satu layar paling banyak satu ilustrasi. Satu ilustrasi selalu berarti hal yang sama.

| Ilustrasi | Artinya | Dipakai di | Ukuran |
|---|---|---|---|
| Papan nama stasiun | Kamu di stasiun ini | I1 Pengantar, 09 Paket terpasang (menggantikan centang) | 300, 180 px |
| Rel kosong | Belum ada data | I2 Telusuri tanpa paket, 12b Pola N3 tanpa paket, I7 Progres hari pertama | 200 px |
| Karcis tanpa tujuan | Tidak bisa dibaca | I3 File paket tidak dikenali | 180 px |
| Kereta tiba | Sampai tujuan | I4 Ringkasan semua benar, I6 Beranda setelah latihan hari ini selesai | 180, 150 px |
| Buku catatan | Tulis dengan kata-katamu | I8 Kartu lemah (8 kali salah, F5) | 140 px |
| (tanpa gambar) | Keadaan yang sering | Pencarian tanpa hasil, Cerita Saya kosong, filter Lemah kosong, Ringkasan dengan salah | teks saja |

Perubahan dari putaran sebelumnya: karcis pindah dari pencarian kosong (terlalu sering, orang sedang mengetik) ke galat file paket; buku catatan pindah dari Cerita Saya kosong (ada di hampir setiap kartu) ke kartu lemah; ditambah I6, I7, I8, dan papan nama di layar 09.

Gambar dari layanan AI generatif (misalnya lewat gflow-cli) tidak dipakai: alat itu tidak resmi dan memakai sesi akun Google pengguna, hak atas hasilnya diatur ketentuan Google Labs, gambar raster butuh versi mode gelap, dan gayanya sulit seragam.

## 6. Belum dicakup di putaran ini
- Mode gelap sudah digambar di bagian "Mode gelap" mockup: Beranda, Kartu baru, Umpan balik. Layar lain belum. Pemetaannya:
  - dasar `#0E131D`, modul `#161E2E`, indigo lembut `#202B40`, garis `#26334B`;
  - tinta `#F1F5FB`, redup `#96A6C0`;
  - indigo pekat (teks tautan) `#8AB0FF`, tombol `#3D6EE6`;
  - pita papan dan tombol utama tetap `#2B57B8`; putih di atasnya kontras 6,65;
  - tangga st0 sampai st4: `#26334B`, `#2E4470`, `#4A6BB0`, `#6B9BFF`, `#8AB0FF`;
  - token `--pt-hi` `#E8EDF5` (sisa piktogram, tidak dipakai lagi).
  
  Hasilnya: kartu baru, latihan, umpan balik, dan ringkasan terbaca.
- Lebar 320 px sudah dicek dengan skrip: tidak ada elemen yang keluar dari layar. Dua hal diperbaiki: baris filter Telusuri sekarang bisa digeser, tidak terpotong; ilustrasi I1 ikut lebar layar.
- Lembar pilih banyak (tekan lama) dan lembar konfirmasi.
- Keadaan kosong, memuat, dan galat untuk layar inti, serta varian soal ketik dan isi kalimat.
- Rumus pasti status "sesuai jadwal" dan perkiraan menit. Ini perlu keputusan di `crates/core` saat implementasi.
