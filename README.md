# Kotodama (ことだま)

Aplikasi Android untuk latihan harian bahasa Jepang: kana, kanji, kotoba JLPT N5 sampai N4, dan partikel N5. Latihan berjalan tanpa akun, tanpa iklan, dan tanpa internet. Progres tersimpan di HP.

Antarmukanya berbahasa Indonesia. Saya membuatnya untuk belajar sendiri, 5 sampai 15 menit sehari.

[Unduh APK dari halaman rilis](https://github.com/sarunk21/kotodama/releases/latest) (Android 7.0 ke atas).

## Tampilan

Tangkapan layar dari aplikasi yang berjalan di layar 390 x 844, dengan data awal tanpa riwayat latihan.

| Beranda | Latihan | Konjugasi | Pola |
| :---: | :---: | :---: | :---: |
| <img src="docs/screenshots/beranda.png" width="200"> | <img src="docs/screenshots/latihan.png" width="200"> | <img src="docs/screenshots/konjugasi.png" width="200"> | <img src="docs/screenshots/pola.png" width="200"> |

Untuk mencoba desain terbaru, unduh [kotodama.html](design/exports/kotodama.html) dan buka di peramban. Berkas ini bisa digunakan secara luring. Untuk menerapkannya ke aplikasi, mulai dari [acuan desain dan cakupan fitur](design/redesign/REDESIGN.md) serta [rencana implementasi](design/redesign/PLAN-IMPLEMENTASI.md).

## Isi

| Materi | Jumlah |
| --- | --- |
| Kana (hiragana dan katakana) | 208 kartu |
| Kanji N5 dan N4 | 307 kartu, masing-masing dengan cerita pengingat |
| Kotoba N5 dan N4 | 1.304 kartu dengan arti bahasa Indonesia |
| Komponen kanji | 149, dengan bacaan dan suara |
| Partikel | panduan 12 partikel inti dan 36 soal isian |

## Fitur

### Latihan

- Mode Campur, Kana, Kanji, atau Kotoba, dengan saringan level dan jenis kana.
- Dua jadwal ulang yang bisa diganti kapan saja: Klasik (1, 3, 7, 14, 30 hari) atau FSRS.
- Kartu yang mulai hafal bisa muncul sebagai kalimat rumpang atau soal ketik bacaan (romaji berubah jadi hiragana saat diketik).
- Opsi jawaban bisa disembunyikan dulu supaya kamu mengingat sebelum memilih.
- Salah memilih kanji menampilkan perbandingan dua kanji. Daftar kartu lemah mencatat kanji yang tertukar.
- Sesi lima soal untuk hari yang sibuk.
- Latihan konjugasi (bentuk ます, て, ない, た) dan pola kalimat N5, dibuka dari Telusuri, tab Pola.

### Progres

- Aktivitas 16 minggu, kartu jatuh tempo 7 hari ke depan, jumlah hafal per jenis, dan retensi 30 hari.
- Daftar kartu lemah dengan tombol untuk melatih semuanya.
- Akurasi per partikel, dan latihan untuk pasangan kartu yang sering tertukar.
- Hitung mundur ke tanggal ujian JLPT dengan saran jumlah kartu baru per hari.

### Telusuri

- Cari lewat kata, bacaan, romaji, atau arti.
- Latih per grup kana, per level kanji, atau per bab kotoba.
- Tandai kartu yang sudah kamu kuasai, satu per satu atau sekaligus.
- Furigana pada contoh kalimat bisa disembunyikan otomatis untuk kanji yang sudah hafal.
- Tulis cerita pengingatmu sendiri di tiap kartu.

### Audio

- Mode Motor memutar kata Jepang, memberi jeda untuk menirukan, lalu membacakan artinya. Pemutaran tetap jalan saat layar mati dan bisa dikendalikan dari tombol headset atau interkom helm.
- Mode tanya jawab: arti dibacakan dulu, kamu menjawab dalam jeda, lalu bahasa Jepangnya diputar.
- Latihan dengar tanpa teks soal.
- Suara diambil dari mesin text-to-speech di HP. Pilihan dan kualitasnya bergantung pada perangkat.

### Data milikmu

- Impor kartu dari ekspor CSV Anki ([format yang didukung](docs/CSV-IMPORT.md)).
- Paket pribadi: berkas CSV milikmu menimpa arti dan contoh kata bawaan N5 dan N4 serta menambahkan kata yang belum ada, hanya di HP-mu. Latihan bisa dibatasi ke kata dari berkasmu saja.
- Backup ke berkas JSON berisi riwayat latihan, catatan, pengaturan, serta kartu hasil impor dan AI. Impor menggabungkannya dengan data yang sudah ada.
- Cek pembaruan dari halaman rilis GitHub, lalu unduh APK barunya lewat browser.
- Backup otomatis mingguan ke folder Dokumen/Kotodama, tiga berkas terakhir disimpan.
- Pengingat harian lokal yang melewati hari ketika kamu sudah latihan.

## Privasi dan AI opsional

Kotodama tidak punya server, akun, atau pelacak.

Aplikasi hanya memakai internet untuk dua hal:

- Cek pembaruan: menanyakan rilis terbaru ke GitHub saat aplikasi dibuka. Tidak ada data latihan yang dikirim, dan bisa dimatikan di Pengaturan.
- Bantuan AI lewat DeepSeek, hanya kalau kamu memasukkan API key sendiri. Saat dipakai, teks kartu yang diproses dikirim ke DeepSeek. Key disimpan di HP dan tidak ikut diekspor ke backup.

## Keterbatasan yang diketahui

- Terjemahan Indonesia untuk contoh kalimat bawaan masih draf dan belum diperiksa satu per satu.
- Contoh kalimat berasal dari Tatoeba dan belum semuanya dikurasi.
- Versi web hanya untuk pengembangan: datanya hilang saat halaman ditutup.
- Aplikasi dibuat dan diuji untuk Android. Tidak ada versi iOS.

## Membangun dari sumber

Dibuat dengan Rust ([Leptos](https://leptos.dev) ke WebAssembly) dan [Capacitor](https://capacitorjs.com). Logika belajar ada di `crates/core` sebagai Rust murni, antarmuka di `crates/app`.

Untuk menjalankan versi web, siapkan Rust, Trunk, dan Node.js, lalu:

```powershell
rustup target add wasm32-unknown-unknown
```

```powershell
npm install
```

```powershell
npx esbuild glue/index.js --bundle --minify --format=iife --outfile=crates/app/assets/glue.js
```

```powershell
trunk serve --config crates/app/Trunk.toml
```

Menjalankan tes:

```powershell
cargo test --workspace
```

Cara membuat APK ada di [docs/BUILDING.md](docs/BUILDING.md).

## Dokumentasi

- [SPEC.md](docs/SPEC.md): apa yang dibangun
- [ARCHITECTURE.md](docs/ARCHITECTURE.md): susunan kode
- [DESIGN.md](docs/DESIGN.md): bahasa visual
- [DECISIONS.md](docs/DECISIONS.md): keputusan dan alasannya
- [ROADMAP.md](docs/ROADMAP.md): status rilis
- [AGENTS.md](AGENTS.md): aturan untuk AI agent yang mengerjakan repo ini

## Kontribusi

Pesan commit mengikuti [Conventional Commits](https://www.conventionalcommits.org/), misalnya `feat(progres): tampilkan kanji yang tertukar` atau `fix(backup): sertakan kartu impor`.

## Lisensi dan sumber data

Kode berlisensi [MIT](LICENSE). Data belajar punya lisensinya sendiri:

- Daftar kata dan kanji dari [OpenJLPT](https://github.com/evanclan/OpenJLPT) serta [EDRDG](https://www.edrdg.org/) (JMdict, KANJIDIC2, KRADFILE): CC BY-SA 4.0.
- Contoh kalimat dari [Tatoeba](https://tatoeba.org/): CC BY 2.0 FR.
- Kartu kana, arti dan terjemahan bahasa Indonesia, serta cerita pengingat kanji ditulis untuk proyek ini.

Rincian dan atribusi lengkap ada di [docs/SOURCES.md](docs/SOURCES.md).
