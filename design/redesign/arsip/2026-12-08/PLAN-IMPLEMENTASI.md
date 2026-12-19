# Plan implementasi redesign "Papan Stasiun"

Untuk agent pelaksana (model lebih murah). Baca seluruh dokumen ini sebelum mulai. Kerjakan **satu tugas per giliran**, berurutan. Jangan melompat fase.

## A. Aturan yang tidak boleh dilanggar

1. Baca `AGENTS.md` di root repo. Aturannya mengikat. Yang paling sering dilanggar:
   - **Jangan `git commit`, `git tag`, atau `git push`** sebelum Kautsar menulis "LULUS" setelah tes di HP.
   - Teks UI berbahasa Indonesia dan **hanya** di `crates/app/src/i18n.rs`. Tidak ada string UI langsung di `main.rs`.
   - Dilarang `unwrap()` dan `expect()` di `crates/app`.
   - `crates/core` murni Rust: tanpa jam sistem, tanpa RNG global. Waktu dan seed masuk sebagai parameter.
   - Jangan ubah format guid, file migrasi `001`/`002`, atau bentuk Backup JSON. Field baru di struct yang ikut backup wajib `#[serde(default)]`. Skema SQLite baru wajib file migrasi baru.
   - Jangan stage: `docs/NTJ_N5_anki_id.csv`, `kradfile-u.txt`, `*.apk`, `*.aab`, `*.keystore`, `target/`, `node_modules/`, `android/app/src/main/assets/public`.
2. **Sumber desain:** `design/redesign/index.html` (mockup, buka di browser) dan `design/redesign/REDESIGN.md` (alasan dan copy deck). Kalau mockup dan REDESIGN.md bertentangan, berhenti dan tanya.
3. **Jangan mengarang** nama fungsi, field, atau API. Cari dulu dengan grep. Kalau tidak ada, tulis di laporan, jangan dibuat diam-diam di core.
4. **Gerbang setiap tugas** (semua harus lulus, tempel hasilnya di laporan):
   ```
   cargo fmt --check
   cargo test --workspace
   cargo clippy --workspace --all-targets -- -D warnings
   cargo clippy -p kotodama-app --target wasm32-unknown-unknown -- -D warnings
   ```
   Cek nama paket di `crates/app/Cargo.toml` sebelum menjalankan baris terakhir.
5. **Lihat hasilnya.** Setelah perubahan UI, jalankan app web (`trunk serve` di `crates/app`, lihat `.claude/launch.json` kalau ada), buka layar yang diubah di lebar 360 px dan 320 px, terang dan gelap, lalu bandingkan dengan mockup. Ambil screenshot.
6. **Laporan akhir tiap tugas:** file yang diubah, hasil gerbang, screenshot, dan **Checklist Tes Internal** (langkah konkret yang harus Kautsar coba di HP).
7. **Berhenti dan tanya** kalau: tugas butuh keputusan yang belum ada di `docs/DECISIONS.md`; perubahan menyentuh skema data atau backup; atau tes lama gagal dan perbaikannya mengubah perilaku.

## B. Peta kode (diverifikasi 9 Des 2026)

| Yang dicari | Lokasi |
|---|---|
| Enum layar | `crates/app/src/main.rs:45` (`Home, Browse, Progress, Detail, Drill, Summary, Settings, Commute, CsvPreview, CsvDone`) |
| Render tiap layar | `main.rs`, di dalam `fn App()`: `Screen::Home` sekitar baris 3134, `Progress` 3374, `Browse` 3417, `Detail` 4461, `Drill` 5011, `Summary` 5809, `Settings` 5962, `Commute` 6527, `CsvPreview` 6961, `CsvDone` 7038 |
| Navigasi bawah | `fn bottom_nav`, `main.rs:430` |
| CSS app | `const APP_CSS`, `main.rs:7217` sampai akhir file; tema `.theme-washi` (terang) dan `.theme-dusk` (gelap) |
| Teks UI | `crates/app/src/i18n.rs` |
| Rencana JLPT | `crates/core/src/stats.rs:63` `jlpt_plan()`, struct `JlptPlan { days_left, unstudied, total, per_day }` |
| Ringkasan Beranda | `crates/core/src/drill.rs:218` `compute_home_summary()` |
| Sesi latihan | `drill.rs`: `build_session`, `submit_answer`, `advance_session`, `build_missed_review_session` |
| Kartu lemah | `CardState.is_leech` (`card.rs:246`), `build_leech_session` (`drill.rs:1223`) |
| Batas kartu baru | `new_per_day` (default 10), `drill.rs:17` |
| Cerita Saya | string `DETAIL_USER_NOTE_*` di `i18n.rs:49`; cari tempat simpannya dengan grep `DETAIL_USER_NOTE` di `main.rs` |

Baris di atas akan bergeser setelah diedit. Selalu grep ulang, jangan percaya nomor baris.

## C. Keputusan (dikunci 9 Des 2026)

Sudah dicatat di `docs/DECISIONS.md`. Baca barisnya sebelum mengerjakan tugas terkait.

| ID | Keputusan | Dipakai di |
|---|---|---|
| D-047 | "Sesuai jadwal" jika kartu baru 7 hari terakhir ≥ `per_day × 7`; selain itu "Terlambat" dengan angka kekurangannya | T3.1, T3.5 |
| D-048 | "Saya belum tahu" = jawaban salah biasa, diulang di sesi yang sama, umpan balik tanpa teks "Belum tepat" | T3.3, T3.4 |
| D-049 | Laju kartu baru maksimal 20 per hari; lebih dari itu, sarankan mundurkan target | T3.1 |
| D-050 | Menit = jumlah kartu × rata-rata detik per soal (selisih `ts` dalam sesi, 7 hari, tiap selisih maks 120 detik; default 22 detik) | T3.1 |

Fungsi D-047 dan D-050 ditulis di `crates/core/src/stats.rs` dengan tes golden baru di `crates/core/tests/golden_tests.rs` (minimal: tanpa riwayat, sesuai, terlambat, jeda panjang dipotong).

## D. Fase dan tugas

Versi: semua fase 1 sampai 4 masuk `v0.13.0`. Setiap fase berakhir dengan build APK (skill `kotodama-apk-release`), checklist QA, dan menunggu LULUS sebelum fase berikutnya.

### Fase 0. Persiapan
- **T0.1** Pastikan `v0.12.1` sudah LULUS dan di-commit (tanya Kautsar). Kalau belum, berhenti.
- **T0.2** Branch `redesign/papan-stasiun` dibuat dari commit `239be1f` (v0.12.1), bukan dari `main`, karena `main` belum memuat v0.12.1. Selesai 9 Des 2026.
- **T0.3** Baca D-047 sampai D-050 di `docs/DECISIONS.md`.

### Fase 1. Token dan gaya dasar (tanpa ubah perilaku)
Tujuan: tampilan seluruh app berpindah ke bahasa visual baru, logika tidak disentuh.

- **T1.1 Token.** Di `APP_CSS`, tambahkan token baru dari mockup (`index.html` baris 9 sampai 20) ke `.theme-washi`, dan nilai gelapnya (REDESIGN.md §6) ke `.theme-dusk`: `--line-strong`, `--indigo-soft`, `--on-indigo-muted`, `--ok-soft`, `--weak`, `--weak-soft`, tangga `--st0` sampai `--st4`, spasi `--s1` sampai `--s8`, radius `--r-module`, `--r-control`, `--r-chip`. **Jangan hapus token lama**; petakan yang setara (`--surface` = `--module`, `--border` = `--line`, `--primary` = `--indigo`, `--accent-text` = `--indigo-strong`). Selesai jika: gerbang lulus, tampilan belum berubah.
- **T1.2 Modul tanpa bayangan.** Ganti gaya kartu putih yang dipakai di semua layar: garis 1 px `--line`, radius 10, tanpa `box-shadow`, tanpa garis bawah tebal. Cari semua `box-shadow` di `APP_CSS` dan hapus yang dipakai kartu/modul. Selesai jika: grep `box-shadow` hanya tersisa untuk fokus atau lembar bawah.
- **T1.3 Label modul jadi tab.** Label kecil di atas modul memakai gaya `.tab` mockup (12 px, 600, `--muted`, padding 12/16/0). Hapus kicker yang masih tersisa (D-046 sudah menghapus sebagian).
- **T1.4 Tombol dan baris.** Samakan `.btn` (tinggi 52, radius 10), `.btn-primary`, `.btn-secondary`, `.btn-text`, dan baris daftar `.row` (tinggi minimal 56, garis atas 1 px, aksi teks indigo di kanan) dengan mockup baris 57 sampai 70.
- **T1.5 Tangga tahap SRS.** Semua tempat yang mewarnai tahap kartu (Telusuri, Detail, Progres) memakai `--st0` sampai `--st4`. Grep warna hijau/abu yang dipakai untuk tahap.
- **T1.6 Cek gelap.** Buka setiap layar di tema gelap. Teks harus terbaca; ukur kontras pasangan yang ragu dengan skrip kontras.

Akhir fase 1: build APK, QA, tunggu LULUS.

### Fase 2. Komponen bersama
Buat sebagai fungsi Leptos kecil di `main.rs` (ikuti pola `fold_row` dan `bottom_nav`). Teks dari `i18n.rs`.

- **T2.1 `station_plate`**: papan nama stasiun (REDESIGN.md §5e "Papan nama stasiun"). Garis 2 px indigo, radius 12, lingkaran level kiri atas, isi tengah, pita indigo bawah dengan sisi kiri dan kanan. Bagian pita yang bisa diketuk tinggi minimal 44 px dan punya `aria-label`. Panah digambar SVG, bukan karakter.
- **T2.2 `route_line`**: jalur ke JLPT (mockup `.route`, baris 90 sampai 100). Input: daftar stasiun `(nama, angka, status)` dan persen selesai.
- **T2.3 Ilustrasi garis.** Salin lima SVG ilustrasi dari mockup (Papan nama, Rel kosong, Karcis, Kereta tiba, Buku catatan) ke konstanta string di file baru `crates/app/src/illustrations.rs`. Tambahkan CSS `.ill` dari mockup (baris 279 sampai 285). Semua warna lewat `currentColor` dan token, jadi satu SVG untuk dua tema. Tandai `aria-hidden="true"`.
- **T2.4 `empty_state`**: ilustrasi + judul + paragraf + satu tombol (mockup `.empty`, baris 293 sampai 296). Ukuran ilustrasi dikirim sebagai parameter.

Selesai jika: komponen dipakai minimal di satu layar dan gerbang lulus.

### Fase 3. Lima layar inti
Satu tugas = satu layar. Ikuti mockup bagian "Lima layar inti" dan copy deck REDESIGN.md §5 **persis kata per kata**.

- **T3.1 Beranda** (`Screen::Home`). Mengikuti D-047, D-049, D-050.
  - Atas: modul jalur ke JLPT (`route_line`) dari `jlpt_plan`. Stasiun: Kana, Kanji level target, Kotoba level target, Ujian. Bawahnya "Perlu N kartu baru per hari" dan status jadwal.
  - Tengah: papan "Hari ini" (`station_plate` versi papan): jumlah kartu, rincian ulangan/baru, menit, pita kemarin/besok (informasi, bukan tombol), satu tombol "Mulai latihan".
  - Bawah: baris kartu lemah (merah, hanya jika ada), Mode Motor, Pola dan partikel.
  - Hapus dari Beranda: segmen Campur/Kana/Kanji/Kotoba, grid ubin 2×2, Kilat 5, Dengar. Fiturnya tetap ada di tempat lain (lihat T4.6); jangan hapus kodenya, cukup pintu masuknya dipindah.
  - Varian I6 (hari ini selesai): ilustrasi Kereta tiba 150 px di papan, tombol jadi "Latihan bebas" sekunder.
- **T3.2 Kartu baru (F2).** Saat kartu berstatus baru muncul pertama kali di sesi, tampilkan dulu layar perkenalan (mockup "Kartu baru"): papan dengan glyph, Dengar, arti/kun/on, contoh, baris Cerita Saya, tombol "Uji kartu ini". Kartu baru diuji setelah 2 sampai 4 soal lain.
  - Cek dulu apakah `SessionState` di core punya cara menyisipkan fase perkenalan. Kalau perlu ubah core, tulis rancangan singkat (struct dan fungsi yang berubah) di laporan dan **tunggu persetujuan** sebelum menulis kodenya. Perkenalan tidak menghasilkan event `reviews`.
- **T3.3 Latihan (F4).** Mengikuti D-048. Pilihan bernomor 1 sampai 4, papan soal tanpa pita, tombol teks "Saya belum tahu" di bawah. Satu soal per layar.
- **T3.4 Umpan balik.** Kotak "Belum tepat" + "Kartu ini muncul lagi sebelum sesi selesai." (ganti teks "(jumlah soal +1)"), jawaban dan pilihanmu berdampingan dengan arti, contoh kalimat, baris "Cerita Saya untuk X / Tulis cara membedakannya dari Y". Tanpa ilustrasi.
- **T3.5 Ringkasan (F6).** Skor jujur "N dari M benar" tanpa centang hijau jika ada salah; ruas jalur bertambah hari ini; daftar kartu tertukar; satu tombol utama sesuai hasil; "Besok sekitar N kartu". Varian semua benar: ilustrasi Kereta tiba 180 px (I4).

Akhir fase 3: build APK, QA, tunggu LULUS.

### Fase 4. Layar lain dan keadaan kosong
Ikuti mockup bagian "Layar lainnya" (05 sampai 16) dan "Ilustrasi di layar" (I1 sampai I8). Aturan ilustrasi ada di REDESIGN.md §5e "Ilustrasi"; **jangan tambah ilustrasi di tempat yang tidak ada di tabelnya**.

- **T4.1 Telusuri** (05, 11, 12, 16): filter bisa digeser, baris daftar baru, varian I2 (paket belum dipasang, Rel kosong 200 px), pencarian tanpa hasil = teks satu baris tanpa gambar.
- **T4.2 Detail kartu dan kanji** (06, 13): `station_plate` dengan pita kanji sebelum/berikutnya menggantikan panah app bar; Cerita Saya kosong = satu baris "Belum ada cerita / Tulis" (I5).
- **T4.3 Progres** (15): jalur per kategori, heatmap turun ke bawah, varian I7 (belum ada riwayat).
- **T4.4 Pengaturan** (07): baris daftar baru. Tanpa ilustrasi.
- **T4.5 Impor dan paket** (08, 09, I3): layar 09 pakai Papan nama 180 px menggantikan centang; galat file = Karcis 180 px.
- **T4.6 Latihan bebas gabungan** (REDESIGN.md §4 "Gabung"): satu pintu dengan pilihan jumlah 5/10/20, tipe biasa/dengar saja, sumber semua/bab/kartu lemah. Kilat 5 dan Dengar dipanggil dari sini.
- **T4.7 Kartu lemah (F5, I8):** kartu yang sudah jadi leech menampilkan ajakan menulis cerita dengan Buku catatan 140 px, tombol "Tulis cerita" dan "Nanti saja".
- **T4.8 Pengantar (I1):** hanya saat pertama kali buka (belum ada event `reviews` dan belum ada kartu terpelajari). Papan nama 300 px, "Mulai dari kana" dan "Aku sudah bisa kana".
- **T4.9 Mode Motor** (10): restyle saja, tanpa ilustrasi, perilaku tidak berubah.

Akhir fase 4: build APK, QA lengkap semua layar, tunggu LULUS.

### Fase 5. Sinkron desain (wajib oleh AGENTS.md §2)
- **T5.1** Ikuti skill `.agents/skills/kotodama-figcraft-sync/SKILL.md`: perbarui `design/build-figcraft.js`, export PNG, `design/prototype/index.html`, dan `docs/DESIGN.md` supaya 1:1 dengan app yang sudah jadi. Inspeksi PNG hasil export sebelum lapor.

### Di luar plan ini (kerjakan terpisah nanti)
- Paket data N3 sampai N1 dan importirnya (REDESIGN.md §0).
- F3 urutan kata mirip, F7 jeda streak, F8 Mode Motor dengar pasif, F9 furigana otomatis, F10 bacaan bertingkat.
- Fitur AI A1 sampai A6.
- Piktogram kartu: **dibatalkan**, jangan dibangun. Arsip ada di `design/redesign/arsip/piktogram/`.

## E. Templat laporan tiap tugas

```
Tugas: T3.1 Beranda
File diubah: crates/app/src/main.rs, crates/app/src/i18n.rs
Gerbang: fmt OK, test 39 lulus, clippy host OK, clippy wasm OK
Screenshot: (terang 360 px, gelap 360 px, 320 px)
Beda dengan mockup: (sebutkan, atau "tidak ada")
Yang belum dicek: ...
Checklist Tes Internal:
1. Buka app, Beranda menampilkan jalur ... dengan angka ...
2. ...
```
