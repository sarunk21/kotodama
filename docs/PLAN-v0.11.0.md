# PLAN v0.11.0 → v0.13.0 — Perbaikan UI, Fitur Cepat, Fitur Besar

Status: **IMPLEMENTASI** (05 Des malam: E selesai di kode; F, G, H **belum** dikerjakan karena `trunk` tidak ada di container cloud sehingga UI tidak bisa diperiksa visual; v0.12 baru mesin konjugasi di core) (A–D, paket pribadi, terjemahan contoh, dan cek pembaruan **LULUS** di `v0.11.4`, kata khusus deck LULUS di `v0.11.6`; E–H belum dikerjakan). Seluruh item disetujui Kautsar (05 Des 2026). Dikerjakan **setelah** `v0.10.0` ([PLAN-v0.10.0.md](PLAN-v0.10.0.md)) LULUS.

## Versi

| Rilis | `versionName` | `versionCode` (D-013: `minor*1000 + patch`) |
|---|---|---|
| Fitur cepat + keamanan data | `0.11.0` | `11000` |
| Konjugasi & pola N5 | `0.12.0` | `12000` |
| Mode Baca + Simulasi JLPT | `0.13.0` | `13000` |

Perbaikan setelah build sudah dikirim ke HP menaikkan patch (mis. `0.11.1` → `11001`).

Aturan sama: centang `[x]` hanya bila selesai **dan** ada bukti. Jangan commit/tag/push sebelum `LULUS` (AGENTS §1). Tiap rilis wajib lewat Fase Verifikasi di bawah.

---

## v0.11.0 — Fitur cepat + keamanan data (tanpa migrasi SQLite)

### A. Backup otomatis berkala
- [x] Keputusan (05 Des 2026): mingguan, dibuat setelah sesi selesai, di `Dokumen/Kotodama`, 3 berkas terakhir
- [x] API tulis tanpa dialog: `Filesystem.writeFile`/`readdir`/`deleteFile` dengan `Directory.Documents` (README `@capacitor/filesystem` 8.1.6); Android ≤10 butuh izin penyimpanan. Penulisan di HP belum diuji
- [x] Logika rotasi berkas (`auto_backups_to_delete`, hanya berkas `kotodama-auto-*`)
- [x] Pengaturan: toggle + "Backup terakhir: <tanggal>" + tombol "Backup sekarang"
- [x] `deepseek_api_key` disaring di `export_backup` (core) + tes regresi

### B. Status SRS di Detail Kartu
Catatan web (05 Des): stage + "N review · N salah" **sudah ada**, tetapi di kartu paling bawah. Yang kurang: jadwal ulang & posisi.
- [x] Pindahkan status ke dekat hero; tambahkan jadwal ulang berikutnya (`due_at` → tanggal lokal)
- [x] Kartu baru → "Belum pernah dilatih"; kartu ditandai hafal → "Dikuasai" + "Sudah hafal. Tidak dijadwalkan ulang."
- [x] Mode FSRS: tambahkan retrievability (`retrievability_pct`)

### C. "Kanji di kata ini" di Detail Kotoba
- [x] Fungsi core: kanji yang ada di `term` ∩ kartu kanji di konten (+ tes)
- [x] Chip per kanji (glyph + arti + stage), ketuk → Detail Kanji lewat `detail_stack` (Back kembali ke kotoba)

### D. Akurasi per partikel (tab Progres)
- [x] Fungsi core: akurasi per partikel dari event `kotodama:particle:*` (+ tes)
- [x] Kartu "Partikel" di tab Progres: per partikel % benar + jumlah soal; partikel terlemah di atas
- [x] Tombol "Latih partikel terlemah" (sesi partikel yang difilter)

Bukti (05 Des 2026): golden test `golden_v0110_particle_accuracy_kanji_in_word_and_dates`; web 390×844: status "Belum pernah dilatih" / "Jadwal ulang: besok" / "Tidak dijadwalkan ulang", chip kanji 44 px lalu Back ke kotoba, kartu Partikel dan latihan partikel terlemah. FigCraft disinkronkan di Fase Verifikasi.

### E. Batalkan jawaban di Drill
- [x] Keputusan desain: event penanda `void:<ts_target>` (D-041); baris lama tidak dihapus
- [x] Tombol "Batalkan jawaban" hanya di layar umpan balik, sebelum `Lanjut` (memulihkan snapshot sesi + soal ulang yang ditambahkan). Belum diuji di HP
- [x] Tes: `golden_v0117_void_marker_neutralizes_answer_in_srs_streak_and_merge` (SRS, streak, merge backup lama)

### F. Perbaikan UI (dari audit, 05 Des 2026)
- [ ] **Detail Kartu (06/13):** footer satu aksi "✓ Hafal & Lanjut ›"; "Tandai Sudah Hafal" ke menu ⋯; badge app bar diganti stage; ruang kosong diisi status SRS (B)
- [ ] **Bab Kotoba (11):** "Latih Bab Ini" satu-satunya tombol utama; Tandai Semua Hafal / Pilih Beberapa / Mnemonik AI ke menu ⋯; tombol kembali di app bar
- [ ] **Panduan Partikel (12):** daftar ringkas, contoh kalimat terbuka saat diketuk
- [ ] **Ringkasan Sesi (04):** "Streak +1 · Besok N kartu"; "Ulangi yang salah" tombol kedua; "Sesi baru" tautan
- [ ] **Pengaturan (07):** kelompok Belajar · Audio · Pengingat · Data & Backup · AI · Tentang; jadwal pengingat tersimpan otomatis (hapus "Simpan Jadwal")
- [ ] **Telusuri (05):** baris ~60 px (kata + bacaan · arti dalam 2 baris, titik SRS di kanan); pil filter bisa digulir horizontal
- [ ] Emoji di label UI (👁️ 🔊 ✨ 🎧) diganti ikon SVG set `svg.ic`
- [ ] Temuan dari pemeriksaan versi web (lihat bagian **Temuan Web** di bawah)

---

### G. Aturan konsistensi UI (dipakai semua layar)
- [ ] Satu tombol utama per layar; aksi massal & AI masuk menu ⋯ (Bab, Kanji, Detail)
- [ ] Tombol kembali selalu di app bar (bukan pil "← Semua Pelajaran")
- [ ] Footer Detail sama di semua jalur masuk (Telusuri, Kata Terkait, Progres)
- [ ] Opsi jawaban Drill di zona ibu jari (didorong ke bawah layar)
- [ ] Angka pakai pemisah ribuan (`1.819`) lewat satu helper format
- [ ] Ikon SVG, bukan emoji, di semua label & tombol
- [ ] Data kosong tidak ditampilkan ("Radikal —" disembunyikan)
- [x] ~~Font: putuskan bundel Inter **atau** desain memakai font sistem (Roboto) agar FigCraft = aplikasi~~ → dipindah ke v0.10.0 (K-11/K-12)

### H. Dikte (ide tambahan, 05 Des 2026)
- [ ] Soal dengar kata (TTS) lalu ketik bacaannya; pakai ulang mode `Listening` dan IME romaji → hiragana yang sudah ada
- [ ] Keputusan: kapan muncul (stage minimal, mode `Dengar` saja atau juga `Campur`); fallback bila suara Jepang tidak tersedia
- [ ] Tes core pemilihan tipe soal

---

## v0.12.0 — Konjugasi & pola tata bahasa N5

- [ ] Keputusan: sumber daftar kata kerja/sifat (dari kotoba OpenJLPT yang ada + aturan konjugasi milik proyek), kelompok (godan/ichidan/irregular), bentuk yang diuji (ます, て, ない, た, + い/な-adj)
- [x] Mesin konjugasi deterministik di `crates/core/src/conjugation.rs` (+ `golden_v0120_conjugation_groups_and_exceptions`: tiap kelompok, 行く, する, 来る, ある, いい, 変える/帰る). Bug klasifikasi 変える terdeteksi lewat uji ke `content.json` dan sudah diperbaiki
- [ ] Tipe soal baru (`QType`) untuk konjugasi; ketik (IME romaji) + fallback 4 opsi
- [ ] Pola tata bahasa N5 (～たい, ～てください, ～ましょう, ～ています …) sebagai kalimat rumpang, konten asli milik proyek
- [ ] Masuk SRS dengan guid baru (format guid lama tidak berubah)

## v0.13.0 — Mode Baca Kalimat + Simulasi JLPT

- [ ] **Mode Baca Kalimat:** fungsi core memilih kalimat `example_jp` yang semua kanjinya sudah `MASTERED_STAGE`; tampil tanpa furigana, ketuk untuk intip, terjemahan setelah dijawab
- [ ] **Simulasi JLPT berwaktu:** campuran kosakata, kanji, partikel, konjugasi, mendengar; timer; hasil per bagian (tidak masuk SRS, `srs_counted = 0`)

## Ide tambahan, versi belum ditentukan (05 Des 2026)

- [x] (`v0.11.1`) **Target tanggal JLPT:** hitung mundur + saran kartu baru per hari dari sisa kartu yang belum dipelajari
- [x] (`v0.11.1`, memakai kunci `confused:<guid>` yang sudah ada) **Latihan pasangan tertukar:** turunkan "pilih X, jawabannya Y" lalu latih berdampingan. Perlu keputusan cara menyimpan pilihan yang salah tanpa merusak kompatibilitas backup
- [x] (`v0.11.1`) **Mode Motor tanya-jawab:** arti diputar dulu, jeda untuk menjawab, baru bahasa Jepang (perubahan `CommuteAudioService`)

## Backlog besar (belum dijadwalkan)

- [ ] **Menulis kanji / urutan goresan:** cek lisensi KanjiVG (CC BY-SA 3.0) & dampak ukuran APK (< 10 MB) sebelum mulai
- [ ] Pecah `crates/app/src/main.rs` per layar (6.785 baris, satu komponen `App`)
- [ ] "Menit belajar per hari" di Progres (perlu `db_load_sessions`)

---

## Fase Verifikasi (tiap rilis)

- [ ] `cargo fmt --check`, `cargo test --workspace`, `cargo clippy -D warnings` (host + wasm32)
- [ ] Sinkron FigCraft 1:1 (skill `kotodama-figcraft-sync`) + `DESIGN.md`
- [ ] Naikkan versi di semua tempat: `APP_VERSION`, `versionName`, `versionCode` (D-013), `version` di tiga `crates/*/Cargo.toml` + `Cargo.lock`, `package.json` + `package-lock.json`, cache key `?v=` bila aset berubah
- [ ] `SPEC.md`, `DECISIONS.md`, `VERIFIED.md` diperbarui
- [ ] Build APK (skill `kotodama-apk-release`) + checklist tes di HP + `LULUS`

---

## Temuan Web

Hasil pemeriksaan manual aplikasi asli lewat build web (`trunk serve`), dibandingkan dengan FigCraft.

Diperiksa 05 Des 2026 di `trunk serve` (viewport 390×844, data kosong karena web memakai store in-memory D-011). Layar yang dicek: Beranda (kosong & ada sesi aktif), Drill, Umpan Balik salah/benar, dialog keluar, Telusuri (Kanji grid, Kotoba, Bab N5, Partikel), Detail Kanji, Detail Kotoba, Pengaturan, Mode Motor. **Belum dicek:** Ringkasan Sesi, Impor CSV, tema gelap, soal Kanji/Kotoba/ketik.

### W-1. Konten (prioritas tinggi)
- [ ] **Terjemahan contoh kalimat berbahasa Inggris.** ~1.075 dari 1.288 contoh kalimat (semua kotoba, deteksi otomatis) berisi teks Inggris, mis. 三つ → "Three coffees, please." Penyebab: `crates/xtask/src/main.rs:166` mengisi `example_id` dari `e.en` Tatoeba. **Keputusan (05 Des 2026): (a) dulu, sisanya (b).**
  - [ ] (a) Minta izin unduh ekspor Tatoeba (`sentences` bahasa `ind` + `links`, CC BY 2.0 FR); catat versi, URL, hash di `SOURCES.md`
  - [ ] (a) Pipeline: petakan `tatoeba_id` OpenJLPT → terjemahan `ind`; bila kata punya beberapa contoh, **pilih contoh yang punya terjemahan Indonesia** (OpenJLPT menyediakan >1 contoh per kata)
  - [ ] (a) Laporan cakupan di `content.report.md` (berapa yang terisi Indonesia, berapa sisa)
  - [x] (`v0.11.4`) (b) Semua 1.288 contoh diterjemahkan langsung dari bahasa Jepang ke `content-src/seed/example-id.json` (draf, D-038); (a) tidak diperlukan lagi
  - [ ] Kautsar memeriksa terjemahan draf saat latihan
- [x] (`v0.11.4`) Cek pembaruan dari GitHub Releases (D-039)
- [x] (`v0.11.6`) Kata khusus deck + saklar `Hanya kata dari deckku` (D-040)
  - [x] (`v0.11.3`) Sementara belum terisi: sembunyikan terjemahan yang bukan Indonesia (jangan tampilkan teks Inggris)
  - [x] (`v0.11.3`) Paket pribadi dari CSV pengguna (D-037). Koreksi hitungan: **semua** 1.288 contoh kotoba bawaan berbahasa Inggris, bukan ~1.075
  - [ ] CSV NTJ tetap lokal pribadi: hanya dipakai sebagai acuan gaya, tidak di-commit/di-bundle
- [x] (diverifikasi 05 Des, tes `golden_v0117_bundled_content_has_no_vulgar_example`) **Contoh kalimat tidak pantas.** あそこ memakai 「先生、アソコがかゆいんです。」 (konotasi vulgar). Perlu daftar blokir/kurasi di pipeline + tinjau ulang kalimat lain.
- [x] ~~Label Anti-Manja "Kanji hafal tanpa furigana" tampil walau kanjinya belum hafal (三 stage 0) → hanya tampil bila memang ada furigana yang disembunyikan.~~ → dipindah ke v0.10.0 (K-11/K-12)

### W-2. Beranda
- [ ] Konfirmasi masalah v0.10.0: sesi aktif "Soal 3 dari 11" bersaing dengan "Siap latihan 8 soal" + tombol Mulai Drill (sudah ditangani PLAN-v0.10.0).
- [ ] Ruang kosong ~60 px antara app bar dan kotak statistik.
- [x] ~~Angka tanpa pemisah ribuan: "1819 kartu", "0 / 1819" (seharusnya 1.819).~~ → dipindah ke v0.10.0 (K-11/K-12)
- [ ] Ikon Mode Motor masih emoji 🎧 abu-abu, beda gaya dengan ikon speaker di sebelahnya.

### W-3. Drill & Umpan Balik
- [ ] Penghitung bertambah saat salah ("1 / 10" → "1 / 11") karena soal ulang ditambahkan; membingungkan. Usulan: tampilkan "1 / 10 · +1 ulang".
- [ ] 4 opsi berada di tengah layar (y 323–580), ~260 px kosong di bawah; opsi di luar zona ibu jari. Usulan: opsi didorong ke bawah.
- [ ] Umpan balik Kana kosong (hanya glyph + romaji); bisa ditambah kana mirip (mis. あ/お) seperti Kanji Confuser.

### W-4. Telusuri & Detail
- [ ] Filter ke-6 "Lemah" tersembunyi di luar layar (pil terpotong); tidak ada petunjuk bisa digulir.
- [ ] Bab Kotoba punya **5 tombol** (Latih, Tandai Semua Hafal, Pilih Beberapa, Tambah Kartu AI, Mnemonik AI) — lebih padat dari desain; "✓ Hafal Semua (307)" di layar Kanji juga mencolok untuk aksi massal.
- [x] ~~Koleksi Kotoba menampilkan N4 di atas N5 (urutan terbalik).~~ → dipindah ke v0.10.0 (K-11/K-12)
- [ ] Detail Kanji: "Radikal —" tampil kosong; bagian CATATAN mengulang bacaan & goresan yang sudah ada di hero.
- [ ] Detail Kotoba (dibuka dari Kata Terkait): footer hanya "Tandai Sudah Hafal" sebagai tombol utama, tanpa navigasi; tidak konsisten dengan footer Detail dari Telusuri.
- [ ] Legenda 3 kotak kecil di "0/307 hafal" tidak jelas artinya.

### W-5. Pengaturan
- [x] ~~Teks internal bocor ke UI: "Atribusi & Lisensi (F-13)", "Bundel Konten M3 · …", "Laporkan di docs/ISSUES.md".~~ → dipindah ke v0.10.0 (K-11/K-12)

### W-6. FigCraft tidak sinkron dengan aplikasi (melanggar AGENTS §2)

> Disinkronkan penuh di PLAN-v0.10.0 Fase 4. Di v0.11.0 cukup sinkron ulang layar yang diubah.
- [ ] 01 Beranda: aplikasi punya garis bawah app bar, tombol dengan tepi bawah 3D (`--primary-edge`), angka tanpa pemisah ribuan.
- [ ] 05 Telusuri: Kanji tampil sebagai **grid** + panel aksi; filter "Lemah" tidak ada di desain.
- [ ] 06/13 Detail: aplikasi memisah ARTI ke kartu sendiri, punya CATATAN & kartu status SRS di bawah; desain tidak.
- [ ] 07 Pengaturan: desain tidak punya Kartu baru per hari, Ukuran sesi, pemilih Suara JP/ID, Koleksi CSV, Backup JSON, Tentang.
- [ ] 10 Mode Motor: sumber playlist di aplikasi "Dipelajari / Per Bab / Lemah", desain "Jatuh Tempo + Baru"; tata letak kontrol berbeda.
- [ ] 11 Bab: aplikasi punya 5 tombol aksi, desain 4.
- [x] ~~Font: desain Inter, aplikasi tidak membundel Inter (jatuh ke font sistem).~~ → dipindah ke v0.10.0 (K-11/K-12)
- [ ] Sinkronkan ulang seluruh layar Screens setelah v0.10.0 (skill `kotodama-figcraft-sync`).
