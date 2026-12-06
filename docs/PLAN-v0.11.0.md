# PLAN v0.11.0 → v0.13.0 — Perbaikan UI, Fitur Cepat, Fitur Besar

Status (audit 05 Des 2026): **IMPLEMENTASI**. A–D, paket pribadi, terjemahan contoh, cek pembaruan, dan kata dari deck **LULUS** sampai `v0.11.6`. E (batalkan jawaban) selesai di kode, menunggu tes HP + `LULUS` (`v0.11.7`). F, G, H **belum dikerjakan**: container cloud tidak punya `trunk`, sehingga UI tidak bisa diperiksa visual. Mesin konjugasi `v0.12` sudah ada di core. Seluruh item disetujui Kautsar (05 Des 2026). Dikerjakan **setelah** `v0.10.0` ([PLAN-v0.10.0.md](PLAN-v0.10.0.md)) LULUS.

## Versi

| Rilis | `versionName` | `versionCode` (D-013: `minor*1000 + patch`) |
|---|---|---|
| Fitur cepat + keamanan data (A–D, paket pribadi, deck) | `0.11.0`–`0.11.6` | `11000`–`11006` (**LULUS**) |
| Batalkan jawaban (E) + konten | `0.11.7` | `11007` |
| Perbaikan UI (F) + konsistensi UI (G) | `0.11.8` | `11008` |
| Dikte (H) | `0.11.9` | `11009` |
| Konjugasi & pola N5 | `0.12.0` | `12000` |
| Mode Baca + Simulasi JLPT | `0.13.0` | `13000` |

Perbaikan setelah build sudah dikirim ke HP menaikkan patch (mis. `0.11.1` → `11001`). Pemecahan rilis (audit 05 Des): satu rilis = satu tema yang bisa diuji di HP dalam satu sesi; F+G menyentuh hampir semua layar sehingga dipisah dari E dan H.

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

### E. Batalkan jawaban di Drill (`v0.11.7`)

> **Dicabut 06 Des 2026 (D-042):** tombolnya tidak ikut dirilis. Catatan di bawah adalah riwayat; hanya pembacaan penanda `void:` dan perbaikan hitung ganda / "dilatih" / "Latihan sekarang" yang tetap berlaku.
- [x] Keputusan desain: event penanda `void:<ts_target>` (D-041); baris lama tidak dihapus
- [x] Tombol "Batalkan jawaban" hanya di layar umpan balik, sebelum `Lanjut` (memulihkan snapshot sesi + soal ulang yang ditambahkan). Belum diuji di HP
- [x] Tes: `golden_v0117_void_marker_neutralizes_answer_in_srs_streak_and_merge` (SRS, streak, merge backup lama)
- [x] Uji browser (`trunk serve`, Playwright 390×844, 05 Des malam): batal pada jawaban salah → soal sama, penghitung kembali `1 / 11` → `1 / 10`; batal pada jawaban benar → soal sama; 4 jawaban dibatalkan + 1 dijawab benar → Beranda "1 hari", "9 baru" (hanya 1 yang dihitung); hanya dibatalkan → "0 hari", "10 baru"; tombol hanya muncul di layar umpan balik
- [x] **Bug ditemukan & diperbaiki lewat uji ini:** ekspor Backup JSON (manual dan otomatis) memakai daftar yang sudah disaring `effective_reviews`, sehingga penanda `void:` hilang dari berkas (melanggar D-041). Kini keduanya memuat log mentah dari `db_load_reviews` (diuji: backup berisi 5 review + 4 penanda; impor ke sesi kosong menghasilkan "1 hari / 9 baru" yang sama; backup tanpa penanda tetap terbaca)
- [x] あそこ (web): contoh "あそこに駅があります。 / Di sana ada stasiun."
- [x] Dua bug dari audit web diperbaiki (belum diuji di HP): batal jawaban kini memulihkan catatan `confused:<guid>`; sesi yang disimpan di layar umpan balik dilanjutkan ke soal berikutnya (`SessionState.answered`, `#[serde(default)]`), sehingga satu soal tidak terhitung dua kali (bug lama). Tes `golden_v0117_answered_question_cannot_be_answered_twice`
- [x] Dua temuan kecil dari audit web diperbaiki: "N× dilatih" tidak lagi menghitung tandai hafal / batalkan hafal / jadwalkan ulang; "Latihan sekarang" setelah impor CSV langsung memulai sesi. Tes `golden_v0117_manual_actions_are_not_counted_as_practice`
- [ ] Tes HP + `LULUS` Kautsar untuk `v0.11.7` (tanpa Batalkan jawaban)

### F. Perbaikan UI (dari audit, 05 Des 2026) — rilis `v0.11.8`

> Prasyarat: `trunk serve` + Playwright 390×844 untuk cek visual tiap layar; sinkron FigCraft 1:1 (skill `kotodama-figcraft-sync`, AGENTS §2). Sebelum mulai, putuskan pemecahan `main.rs` (lihat Backlog).
- [ ] **Detail Kartu (06/13):** footer satu aksi "✓ Hafal & Lanjut ›"; "Tandai Sudah Hafal" ke menu ⋯; badge app bar diganti stage; ruang kosong diisi status SRS (B)
- [ ] **Bab Kotoba (11):** "Latih Bab Ini" satu-satunya tombol utama; Tandai Semua Hafal / Pilih Beberapa / Mnemonik AI ke menu ⋯; tombol kembali di app bar
- [ ] **Panduan Partikel (12):** daftar ringkas, contoh kalimat terbuka saat diketuk
- [ ] **Ringkasan Sesi (04):** "Streak +1 · Besok N kartu"; "Ulangi yang salah" tombol kedua; "Sesi baru" tautan
- [ ] **Pengaturan (07):** kelompok Belajar · Audio · Pengingat · Data & Backup · AI · Tentang; jadwal pengingat tersimpan otomatis (hapus "Simpan Jadwal")
- [ ] **Telusuri (05):** baris ~60 px (kata + bacaan · arti dalam 2 baris, titik SRS di kanan); pil filter bisa digulir horizontal
- [ ] Emoji di label UI (👁️ 🔊 ✨ 🎧) diganti ikon SVG set `svg.ic`
- [x] ~~**Beranda (01):** ruang kosong ~60 px~~ — sudah tidak ada: cek `trunk serve` 390×844 (05 Des malam), kartu "Hari ini" langsung di bawah app bar
- [ ] **Drill (02/03):** penghitung soal ulang jangan mengubah penyebut diam-diam: tampil "1 / 10 · +1 ulang" (dari W-3)
- [ ] **Umpan balik Kana:** tambah kana mirip (mis. あ/お), seperti Kanji Confuser (dari W-3; opsional)
- [ ] **Detail Kanji:** bagian CATATAN jangan mengulang bacaan & goresan yang sudah di hero (dari W-4)
- [ ] **Telusuri (05):** legenda 3 kotak kecil di "0/307 hafal" diberi label atau dihapus (dari W-4)
- [ ] Temuan lain dari pemeriksaan versi web dipetakan di bagian **Temuan Web** di bawah (sudah dilebur ke F/G, tidak ada yang tertinggal)

---

### G. Aturan konsistensi UI (dipakai semua layar) — rilis `v0.11.8`
- [ ] Satu tombol utama per layar; aksi massal & AI masuk menu ⋯ (Bab, Kanji, Detail)
- [ ] Tombol kembali selalu di app bar (bukan pil "← Semua Pelajaran")
- [ ] Footer Detail sama di semua jalur masuk (Telusuri, Kata Terkait, Progres; dari W-4)
- [ ] Opsi jawaban Drill di zona ibu jari (didorong ke bawah layar; dari W-3)
- [ ] Angka pakai pemisah ribuan (`1.819`) lewat satu helper format
- [ ] Ikon SVG, bukan emoji, di semua label & tombol (termasuk 🎧 Mode Motor di Beranda, dari W-2)
- [ ] Data kosong tidak ditampilkan ("Radikal —" disembunyikan; dari W-4)
- [x] ~~Font: putuskan bundel Inter **atau** desain memakai font sistem (Roboto) agar FigCraft = aplikasi~~ → dipindah ke v0.10.0 (K-11/K-12)

### H. Dikte (ide tambahan, 05 Des 2026) — rilis `v0.11.9`
- [ ] Soal dengar kata (TTS) lalu ketik bacaannya; pakai ulang mode `Listening` dan IME romaji → hiragana yang sudah ada
- [ ] Keputusan: kapan muncul (stage minimal, mode `Dengar` saja atau juga `Campur`); fallback bila suara Jepang tidak tersedia
- [ ] Tes core pemilihan tipe soal

---

## v0.12.0 — Konjugasi & pola tata bahasa N5

- [x] Keputusan (D-043): kata kerja dari kartu kosakata yang artinya diawali "to " dan berakhiran okurigana baris u; kata sifat い dari kartu OpenJLPT berakhiran い (dengan daftar pengecualian); kata sifat な dari daftar milik proyek. Bentuk: ます, て, ない, た (kata sifat tanpa ます)
- [x] Mesin konjugasi deterministik di `crates/core/src/conjugation.rs` (+ `golden_v0120_conjugation_groups_and_exceptions`: tiap kelompok, 行く, する, 来る, ある, いい, 変える/帰る). Bug klasifikasi 変える terdeteksi lewat uji ke `content.json` dan sudah diperbaiki
- [x] Tipe soal `conjugation`: ketik romaji (tahap 2 ke atas, bila saklar ketik aktif) atau 4 opsi; じゃない dan ではない sama-sama diterima
- [x] 11 pola N5, 22 kalimat rumpang asli milik proyek (`crates/core/src/grammar.rs`), tipe soal `grammar_cloze`; pengecoh sengaja tidak gramatikal di posisinya
- [x] Masuk SRS: guid `kotodama:conj:<bentuk>:<guid kartu>` dan `kotodama:grammar:<id>`; tidak memakan kuota kartu baru kosakata; tanpa migrasi SQLite
- [ ] Tes HP + `LULUS` Kautsar untuk `v0.12.0`

## v0.13.0 — Mode Baca Kalimat + Simulasi JLPT

- [ ] **Mode Baca Kalimat:** fungsi core memilih kalimat `example_jp` yang semua kanjinya sudah `MASTERED_STAGE`; tampil tanpa furigana, ketuk untuk intip, terjemahan setelah dijawab
- [ ] **Simulasi JLPT berwaktu:** campuran kosakata, kanji, partikel, konjugasi, mendengar; timer; hasil per bagian (tidak masuk SRS, `srs_counted = 0`)

## Ide tambahan, versi belum ditentukan (05 Des 2026)

- [x] (`v0.11.1`) **Target tanggal JLPT:** hitung mundur + saran kartu baru per hari dari sisa kartu yang belum dipelajari
- [x] (`v0.11.1`, memakai kunci `confused:<guid>` yang sudah ada) **Latihan pasangan tertukar:** turunkan "pilih X, jawabannya Y" lalu latih berdampingan. Perlu keputusan cara menyimpan pilihan yang salah tanpa merusak kompatibilitas backup
- [x] (`v0.11.1`) **Mode Motor tanya-jawab:** arti diputar dulu, jeda untuk menjawab, baru bahasa Jepang (perubahan `CommuteAudioService`)

## Backlog besar (belum dijadwalkan)

- [ ] **Menulis kanji / urutan goresan:** cek lisensi KanjiVG (CC BY-SA 3.0) & dampak ukuran APK (< 10 MB) sebelum mulai
- [ ] Pecah `crates/app/src/main.rs` per layar (7.352 baris pada audit 05 Des; komponen `App` satu closure ±7.000 baris, ±91 signal bersama). **Rekomendasi:** dilakukan sebagai langkah pertama `v0.11.8`, bertahap dan tanpa mengubah perilaku: (1) pindahkan tipe/enum/helper murni (baris 1–375) ke modul; (2) kumpulkan signal bersama ke satu struct `Ui` (semua `Copy`); (3) satu fungsi `view_<layar>(ui: Ui)` per `Screen` (Home, Progress, Browse, Detail, Drill, Summary, Settings, Commute, Csv*), mulai dari layar yang paling sering diubah F (Detail, Browse, Settings, Summary). Gerbang tiap langkah: `cargo test`, clippy host+wasm32, dan perbandingan screenshot 390×844 sebelum/sesudah identik. Langkah (3) mengubah D-033 ("main.rs tidak dipecah total"), jadi perlu persetujuan Kautsar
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
- [ ] **Terjemahan contoh kalimat berbahasa Inggris.** ~1.075 dari 1.288 contoh kalimat (semua kotoba, deteksi otomatis) berisi teks Inggris, mis. 三つ → "Three coffees, please." Penyebab: `crates/xtask/src/main.rs:166` mengisi `example_id` dari `e.en` Tatoeba. **Keputusan awal (05 Des 2026): (a) Tatoeba dulu, sisanya (b). Digantikan di `v0.11.4`: seluruh 1.288 contoh memakai (b) (D-038), jadi jalur (a) dibatalkan.**
  - ~~(a) Minta izin unduh ekspor Tatoeba~~ — tidak diperlukan (D-038)
  - ~~(a) Pipeline petakan `tatoeba_id` → terjemahan `ind`~~ — tidak diperlukan
  - ~~(a) Laporan cakupan Indonesia di `content.report.md`~~ — tidak diperlukan; semua contoh sudah berbahasa Indonesia
  - [x] (`v0.11.4`) (b) Semua 1.288 contoh diterjemahkan langsung dari bahasa Jepang ke `content-src/seed/example-id.json` (draf, D-038)
  - [ ] Kautsar memeriksa terjemahan draf saat latihan (status draf tetap sampai diperiksa)
- [x] (`v0.11.4`) Cek pembaruan dari GitHub Releases (D-039)
- [x] (`v0.11.6`) Kata khusus deck + saklar `Hanya kata dari deckku` (D-040)
- [x] (`v0.11.3`) Sementara belum terisi: sembunyikan terjemahan yang bukan Indonesia (digantikan D-038 di `v0.11.4`)
- [x] (`v0.11.3`) Paket pribadi dari CSV pengguna (D-037). Koreksi hitungan: **semua** 1.288 contoh kotoba bawaan berbahasa Inggris, bukan ~1.075
- [x] CSV NTJ tetap lokal pribadi: `.gitignore` memuat `NTJ_*_anki_id.csv` (diperiksa 05 Des 2026); `docs/NTJ_N5_anki_id.csv` tidak ter-track
- [x] (diverifikasi 05 Des, tes `golden_v0117_bundled_content_has_no_vulgar_example`) **Contoh kalimat tidak pantas.** あそこ memakai 「先生、アソコがかゆいんです。」 (konotasi vulgar). Perlu daftar blokir/kurasi di pipeline + tinjau ulang kalimat lain.
- [x] ~~Label Anti-Manja "Kanji hafal tanpa furigana" tampil walau kanjinya belum hafal (三 stage 0) → hanya tampil bila memang ada furigana yang disembunyikan.~~ → dipindah ke v0.10.0 (K-11/K-12)

### W-2. Beranda
- [x] Sesi aktif bersaing dengan "Siap latihan" + Mulai Drill → ditangani `v0.10.0` (satu CTA, D-033)
- [ ] Ruang kosong ~60 px → **F: Beranda (01)**
- [x] ~~Pemisah ribuan~~ → v0.10.0
- [x] Ikon Mode Motor emoji 🎧 → sudah ikon SVG (cek `trunk serve` 05 Des malam). Sisa emoji di label lain tetap di **G: ikon SVG**

### W-3. Drill & Umpan Balik
- [ ] Penghitung "1 / 10" → "1 / 11" → **F: Drill (02/03)**
- [ ] Opsi di tengah layar, di luar zona ibu jari → **G: opsi di zona ibu jari**
- [ ] Umpan balik Kana kosong → **F: Umpan balik Kana** (opsional)

### W-4. Telusuri & Detail
- [ ] Filter "Lemah" → pada 390 px keenam pil kini terlihat (cek 05 Des malam) tetapi mepet tepi; tetap **F: Telusuri (05)** (pil bisa digulir untuk layar sempit)
- [ ] Bab Kotoba 5 tombol; "✓ Hafal Semua (307)" mencolok → **F: Bab Kotoba (11)** + **G: satu tombol utama**
- [x] ~~N4 di atas N5~~ → v0.10.0
- [ ] "Radikal —" kosong → **G: data kosong disembunyikan**; CATATAN mengulang hero → **F: Detail Kanji**
- [ ] Footer Detail Kotoba dari Kata Terkait tanpa navigasi → **G: footer Detail sama di semua jalur**
- [ ] Legenda 3 kotak kecil di "0/307 hafal" → **F: Telusuri (05)**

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

---

## Re-audit visual 05 Des 2026 (malam, `trunk serve` lokal di container)

`trunk 0.22.2` + `wasm-bindgen-cli 0.2.130` berhasil dipasang di container lewat `cargo install` (unduhan GitHub diblokir proxy, jadi `trunk` memakai `wasm-bindgen` dari PATH). Build web: `npm ci && npx esbuild glue/index.js --bundle --minify --format=iife --outfile=crates/app/assets/glue.js`, lalu `trunk serve` di `crates/app`. Screenshot Playwright 390×844 untuk Beranda, Telusuri (Semua, Kotoba), dan Pengaturan sudah diperiksa:
- Beranda: satu CTA, tanpa ruang kosong, ikon SVG (temuan W-2 basi).
- Telusuri: enam pil filter semua terlihat; Kotoba menampilkan 2 koleksi (N5 di atas N4).
- Pengaturan: sudah ada bagian lipat (Pengaturan lanjutan, AI, Data & backup); item F "Pengaturan" perlu dibaca ulang terhadap layar ini sebelum dikerjakan, bukan dikerjakan dari audit lama.
- **Belum diperiksa:** Bab Kotoba, Detail Kartu, Panduan Partikel, Drill/umpan balik, Ringkasan Sesi, tema gelap. Item F lain tetap `[ ]` sampai layar-layar ini dibandingkan dengan kondisi sekarang.
