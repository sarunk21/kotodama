# Audit `v0.12.0` — antarmuka yang tidak cocok dengan keadaan sebenarnya

Dipicu temuan Kautsar (06 Des 2026): soal konjugasi menampilkan petunjuk "Ketuk kalimat untuk menampilkan furigana" padahal furigana sudah tampil.

## Rencana

| # | Area | Yang dicari | Cara |
|---|------|-------------|------|
| 1 | Teks antarmuka (`i18n.rs`) | Petunjuk, janji, dan angka tertulis yang tidak sesuai perilaku | Baca semua string dan telusuri pemakaiannya |
| 2 | Logika layar (`main.rs`) | Tombol/petunjuk yang tampil tanpa syarat, label salah jenis sesi, aksi tanpa efek | Baca per layar |
| 3 | Data furigana dan soal | Ruby menutupi okurigana, bacaan salah, soal membocorkan jawaban, pengecoh yang ikut benar | Skrip atas `content.json`, bank partikel, dan drill baru |
| 4 | Browser 390×844 | Konfirmasi temuan per mode furigana dan jenis drill | Jalankan aplikasi web |

Kategori temuan: **P1** menyesatkan hasil belajar atau data; **P2** salah/menyesatkan tapi tidak merusak data; **P3** kosmetik.

Audit ini tidak mengubah kode. Perbaikan dikerjakan setelah daftar temuan disetujui.

## Status perbaikan (06 Des 2026, disetujui Kautsar: "kerjakan 1-3")

| ID | Status |
|----|--------|
| F1 | Selesai. Ternyata ada dua sebab: jawaban latihan tidak dicatat, dan soal partikel tidak punya data ringkasan sehingga tombol ulangnya juga mustahil. Diulang di browser |
| F2, F5, F6, F7, F9 | Selesai di kode; F5–F7 dan inti core lolos tes, F2 dan F9 belum diulang di aplikasi |
| F3 | Selesai (D-044) |
| F4 | Selesai (D-045, mengubah D-027 atas persetujuan Kautsar) |
| Kartu partikel (usul A) | Selesai; diperiksa di browser 390×844. F10 ikut beres untuk panduan partikel, belum untuk umpan balik drill |
| F8, F10–F15 | Belum |

## Temuan

Bukti: **browser** = diulang di aplikasi web (390×844, data kosong); **kode** = dibaca dari sumber, belum diulang di aplikasi; **skrip** = hitungan atas data.

### P1: menyesatkan hasil belajar atau data

| ID | Temuan | Bukti | Usul perbaikan |
|----|--------|-------|----------------|
| F1 | Sesi latihan (partikel, latihan bebas, kartu tertukar, ulang salah, konjugasi/pola saat kuota habis) tidak mencatat jawaban salah di sesi. Ringkasan menulis "Semua benar di sesi ini." | browser: 13 salah dari 20 soal partikel, ringkasan tetap "Semua benar" | Catat `wrong_guids` juga untuk soal latihan (event SRS tetap `srs_counted = 0`, tanpa soal ulang); tambah tes core |
| F2 | Soal bacaan (`KanjiInWordReading`, `TermToReading`) menampilkan tombol "Dengar" sebelum dijawab. Pada kanji dalam kata, yang diucapkan adalah jawabannya | kode | Sembunyikan tombol sampai dijawab untuk kedua tipe |
| F3 | Latihan "Dengar" memilih kata tanpa melihat jadwal, dihitung SRS, dan kata barunya tidak dibatasi kuota harian. Mengulang sesi menaikkan tahap berkali-kali dalam sehari | kode (`build_listening_session`) | Hanya kartu jatuh tempo dan kuota baru yang dihitung; sisanya latihan |
| F4 | "Latih bab/grup/level": kartu yang sedang dipelajari tetapi belum jatuh tempo ikut dihitung SRS. SPEC §10.1 menyebut sisa subset sebagai latihan bebas | kode (`build_subset_srs_session`) | Tandai kartu belum jatuh tempo sebagai latihan (`srs_counted = 0`). **Perlu keputusan**: apakah kartu baru di bab tetap tanpa batas kuota |

### P2: salah atau menyesatkan, data aman

| ID | Temuan | Bukti | Usul perbaikan |
|----|--------|-------|----------------|
| F5 | Partikel `p19` (家族＿出かけます, jawaban と): pengecoh で juga benar. `p08` (日本語＿勉強します, jawaban を): で juga benar | baca bank partikel | Ganti pengecoh で |
| F6 | `p03` (今日＿とても暑いですね): pengecoh から masih bisa dibaca gramatikal | baca bank partikel, kasus lemah | Ganti pengecoh から |
| F7 | Soal partikel buatan AI: bila pengecoh dari AI kurang dari 3, isian cadangan を/で/と bisa sama dengan jawaban | kode | Saring cadangan agar tidak memuat jawaban atau kembar |
| F8 | 155 dari 1.288 kalimat contoh berisi kanji tanpa furigana sama sekali, di mode apa pun | skrip | Perlu sumber bacaan berlisensi; jangan diisi tebakan. Minimal didata dulu |
| F9 | Sesi "ulang yang salah" tidak disimpan sebelum soal pertama dilanjutkan, dan tidak menghentikan Mode Motor | kode (`start_missed_review`) | Samakan dengan fungsi mulai sesi lain |

### P3: kosmetik

| ID | Temuan | Bukti |
|----|--------|-------|
| F10 | Contoh kalimat di umpan balik dan panduan partikel punya kotak "ketuk" walau tidak ada furigana tersembunyi | kode |
| F11 | Tombol tutup drill berlabel "Simpan & kembali ke Beranda", padahal bisa kembali ke Telusuri/Progres | kode |
| F12 | "Latih semua" kartu lemah hanya mengambil sebanyak ukuran sesi; tidak ada pesan bila tidak ada kartu lemah | kode |
| F13 | Saklar "Ketik bacaan" juga mengatur ketik konjugasi/pola; label "Cloze" berbahasa Inggris; label itu menimpa penanda "Ulangi"/"Latihan bebas" | kode |
| F14 | "Ekspor kartu (CSV)" hanya mengekspor kartu buatan sendiri bila ada, selain itu kartu bawaan | kode |
| F15 | Mode Motor sumber "Dipelajari" memutar 20 kata N5 bila belum ada yang dipelajari, tanpa keterangan | kode |

### Desain: kartu panduan partikel (permintaan Kautsar saat audit)

Keluhan: furigana membuat huruf renggang, kotak di dalam kotak, kepala kartu mengulang partikel.

- Penyebab renggang: ruby `わたし` lebih lebar daripada `私` pada teks 16 px.
- Usul A (rekomendasi): tanpa kotak dalam; kalimat 21–22 px; partikel di dalam kalimat disorot; kepala kartu cukup partikel, cara baca, dan fungsinya. Furigana memakai warna redup.
- Usul B: dua belas partikel dalam satu daftar dengan garis pemisah.
- Menunggu pilihan. Bila dikerjakan, FigCraft dan prototipe ikut disinkronkan (AGENTS §2).

## Belum dicek

- F2–F4, F7, F9–F15 belum diulang di aplikasi.
- Suara, notifikasi, Mode Motor, impor/ekspor file hanya bisa diuji di HP.
- 22 kalimat pola dan konjugasi tidak diperiksa ulang oleh penutur Jepang.

## Audit tampilan layar latihan (06 Des 2026)

Diperiksa di browser 390×844 dengan data kosong: soal kana, kanji, kotoba, partikel, konjugasi, pola, Dengar, pilihan tersembunyi, umpan balik, lembar keluar, ringkasan. Tema terang untuk sebagian besar layar; tema gelap untuk konjugasi dan Dengar. Belum ada perubahan kode.

### P1: mengganggu belajar

| ID | Temuan | Usul |
|----|--------|------|
| D1 | Pilihan jawaban berhuruf Jepang hanya 16 px (一, 二, 子, 上 sulit dibedakan sekilas), sedangkan soal berbahasa Indonesia bisa 64 px. DESIGN.md §3 meminta karakter Jepang jadi bintang | Pilihan berupa satu huruf/kanji: kisi 2×2, 34–40 px. Pilihan kata: satu kolom, 24 px |
| D2 | Umpan balik menulis jawaban benar dan pilihan salah 13 px; 一 terbaca seperti tanda pisah; pada soal kana jawaban yang sama muncul tiga kali | Spanduk cukup "Benar/Belum tepat". Jawaban ditulis besar sekali; bila salah, pilihanmu dan jawaban berdampingan |
| D3 | Ringkasan memotong kata Jepang di tengah: "いま / す", "ないでくだ / さい" | Susun kata di atas, arti di bawahnya |
| D4 | Kalimat rumpang rata tengah dan patah di "読みま / す。"; kolom kosong partikel tampil "【 _ _ 】" putus-putus, beda dengan soal pola | Rata kiri, aturan pemenggalan Jepang, satu bentuk kotak kosong untuk semua soal |

### P2: membingungkan

| ID | Temuan | Usul |
|----|--------|------|
| D5 | Umpan balik partikel: furigana hilang dan partikel jawaban tidak disorot | Pakai penyorotan yang sudah ada di kartu panduan partikel |
| D6 | Batang progres penuh sebelum soal terakhir dijawab; penghitung berubah 10 → 11 setelah salah; ringkasan "dari 10" padahal penghitung terakhir 16 | Batang dihitung dari soal terjawab; soal ulang ditandai terpisah |
| D7 | Ringkasan: centang hijau walau akurasi 40%; pesan backup menutupi tombol utama; empat aksi bertumpuk; dua baris "ませんか" tanpa pembeda yang jelas | Ikon netral; pesan di atas tombol; dua aksi utama saja |
| D8 | Kartu soal bergaya sama dengan tombol pilihan (tepi bawah tebal); pilihan berhenti di tengah layar, sepertiga bawah kosong, tombol "Lanjut" jauh di bawah | Kartu soal tanpa tepi tombol; pilihan ditempel di bawah |
| D9 | Umpan balik kanji: "Catatan" mengulang bacaan, goresan, radikal; kotak di dalam kotak; furigana komponen 9 px; baris contoh dan komponen 39–43 px (< 44 px) | Hapus pengulangan, ratakan kotak, naikkan ukuran |
| D10 | Teks Jepang berada di halaman `lang="id"` tanpa `lang="ja"`. Risiko: bentuk huruf Han versi Cina dan pemenggalan salah di Android (belum dicek di HP) | `lang="ja"` pada elemen berteks Jepang |

### P3: kosmetik

| ID | Temuan | Usul |
|----|--------|------|
| D11 | Ukuran soal ditentukan jumlah huruf: "satu" 64 px, "bertemu" 32 px | Ukuran menurut bahasa soal |
| D12 | Nomor 1–4 pada pilihan tidak punya fungsi (tidak ada pintasan papan ketik) | Hapus |
| D13 | Label soal huruf kapital semua dengan susunan berbeda-beda; titik tahap tanpa keterangan dan titik kosongnya hampir tak terlihat (kontras 1,32:1 di tema gelap) | Kalimat biasa, satu pola; titik diberi angka "1/5" |

**Status (06 Des 2026, disetujui Kautsar "Ya, kerjakan"):** D1–D4, D8, D12 selesai di kode, diperiksa di browser 390×844 (terang & gelap), FigCraft dan prototipe disinkronkan. D5–D7, D9–D11, D13 belum. `lang="ja"` baru dipasang pada pilihan, kalimat rumpang, nilai umpan balik, dan ringkasan (sebagian D10).

Yang sudah baik: kontras teks utama dan tombol lolos AA di tema gelap, target pilihan 58 px, umpan balik memakai ikon + teks + warna, lembar keluar jelas.

Belum dilihat: mode ketik (butuh kartu tahap 2), panel kanji tertukar, soal bacaan kanji, cloze kotoba, tampilan di HP.

## Audit teks layar latihan (06 Des 2026)

Sumber teks: `prompt_sub` di `crates/core/src/drill.rs` dan `grammar.rs`, konstanta `DRILL_*`, `QUIT_*`, `SUMMARY_*`, `CONFUSER_*`, `FURIGANA_HINT_*` di `crates/app/src/i18n.rs`. Diperiksa dengan antislop-copywriting. Belum ada perubahan.

### P1: menyesatkan

| ID | Sekarang | Masalah | Usul |
|----|----------|---------|------|
| T1 | "Kanji 学 dalam kata · Pilih bacaan" | Jawabannya bacaan seluruh kata (`word_card.reading_kana`), tapi kalimatnya bisa dibaca "bacaan kanji 学 saja" | "Bagaimana cara baca seluruh kata ini?" |
| T2 | "Pilih kata/kanji yang tepat" | Satu teks untuk dua jenis soal; garis miring menandakan teks tidak tahu sedang menanyakan apa | Pisah: "Mana kanjinya?" dan "Mana katanya?" |
| T3 | Tombol "Ingat dulu, lalu ketuk untuk melihat pilihan" | Petunjuk dijadikan label tombol; tombol harus menyebut aksinya | Tombol "Tampilkan pilihan", petunjuk kecil di atasnya: "Jawab dalam hati dulu" |

### P2: janggal atau tidak konsisten

| ID | Sekarang | Masalah | Usul |
|----|----------|---------|------|
| T4 | "Hiragana · Pilih romaji", "Dengarkan suara · Pilih arti yang tepat" | Dua potong digabung titik tengah (ciri template); "Dengarkan suara" mengulang tombol "Putar suara" | "Apa romaji huruf hiragana ini?", "Apa arti kata yang kamu dengar?" |
| T5 | "Pilih arti yang tepat", "Pilih bacaan yang tepat", "Pilih partikel yang tepat" | "yang tepat" pengisi: jawaban benar memang cuma satu. Lima pola kalimat berbeda untuk satu tindakan | Satu pola tanya: "Apa artinya?", "Bagaimana cara bacanya?", "Partikel apa yang hilang?", "Kata apa yang hilang?", "Pola apa yang hilang?" |
| T6 | Semua instruksi ditampilkan HURUF KAPITAL lewat CSS `.eyebrow`; juga "CATATAN PARTIKEL", "KANJI TARGET", "SERING TERTUKAR", "PERLU DIULANG" | Kapital semua dipakai di setiap label, jadi tidak ada yang menonjol | Huruf biasa; instruksi soal 13 px redup di atas soal |
| T7 | Lembar keluar: isi "Jawabanmu tersimpan…", tombol "Simpan & keluar"; tombol ✕ berlabel "Simpan & kembali ke Beranda" | Menyimpan sudah terjadi otomatis; label ✕ salah tujuan (F11) | Tombol "Keluar"; label ✕ "Keluar dari latihan" |
| T8 | Banner "Pilihanmu / Jawaban", panel tertukar "PILIHANMU / JAWABAN BENAR" | Dua istilah untuk hal yang sama di satu layar | Samakan: "Pilihanmu" dan "Jawaban" |
| T9 | "Anti-Manja: furigana disembunyikan untuk kanji yang sudah hafal. Ketuk untuk mengintip." | Label + titik dua, pasif, dua kalimat di bawah setiap soal | "Ketuk kalimat untuk melihat furigana kanji yang sudah kamu hafal." |
| T10 | Lencana "Cloze" | Istilah Inggris (F13) | "Isi kalimat" |

### P3: kosmetik

| ID | Sekarang | Usul |
|----|----------|------|
| T11 | "Tip: ketik nn untuk ん · huruf ganda untuk っ" | "Ketik nn untuk ん dan huruf ganda untuk っ." |
| T12 | Ringkasan: judul "Ringkasan sesi" + lencana "Selesai" | Hapus lencana; judulnya sudah cukup |
| T13 | Tahap "Belajar" di samping titik | "Sedang belajar", sama dengan istilah di Beranda |

### Catatan teknis

- Teks instruksi soal ditulis di `crates/core`, padahal AGENTS §4 meminta teks antarmuka terpusat di `i18n.rs`. Usul: core menyimpan jenis soal saja, app memilih teksnya dari `i18n.rs` berdasarkan `qtype` (dan aksara untuk kana).
- `prompt_sub` ikut tersimpan di sesi yang belum selesai, jadi sesi lama tetap menampilkan teks lama bila teksnya tetap dibaca dari situ. Dengan usul di atas, teks baru langsung berlaku.

**Status (06 Des 2026, disetujui Kautsar "Ya, kerjakan semua"):** T1–T13 selesai, bersama panggung soal tanpa kotak, `:focus-visible`, `prefers-reduced-motion`, dan kalimat furigana sebagai tombol (`aria-pressed`). Instruksi soal kini dari `i18n.rs` menurut `qtype`; konjugasi masih memakai `prompt_sub` core. Diperiksa di browser 390×844 terang & gelap, FigCraft layar 02, 03, 14 diekspor ulang dan diperiksa.

Yang sudah baik: "Benar"/"Belum tepat" lembut tapi jelas, "Ulangi 8 yang salah" menyebut aksinya, "Periksa jawaban", "Lihat ringkasan", "Lanjutkan latihan".
