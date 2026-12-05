# PLAN v0.10.0 — Beranda Baru + Tab Progres

Status: **LULUS** (05 Des 2026), dirilis sebagai `v0.10.1`.
Desain acuan: `design/exports/proposals/P01 Beranda (Usulan).png` dan `P02 Progres (Usulan).png` (arsip; halaman FigCraft Usulan sudah dilebur ke layar utama).

Aturan: centang `[x]` hanya bila sudah selesai **dan** ada buktinya (output perintah, file, atau tes di HP). Jangan commit/tag/push sebelum Kautsar menulis `LULUS` (AGENTS §1).

---

## Keputusan

| ID | Keputusan | Status |
|---|---|---|
| K-1 | Bottom nav jadi 4 tab: Beranda · Telusuri · **Progres** · Pengaturan | Terkunci (desain LULUS) |
| K-2 | Beranda hanya punya satu CTA utama. Ada sesi aktif → "Lanjutkan sesi · x / y". Tidak ada → "Mulai latihan". "Mulai sesi baru" jadi tautan, memakai mode yang sedang dipilih. | Terkunci (desain LULUS) |
| K-3 | Pemilih mode ditaruh **di atas** CTA. Pemilih ini hanya mengatur sesi baru, tidak mengubah sesi yang sedang dilanjutkan. | Terkunci (05 Des 2026) |
| K-4 | Tombol cepat "Kilat 5 soal" = sesi SRS biasa dengan `session_size = 5`. Streak ikut naik secara alami karena aturan streak sudah "≥ 1 event per hari". | Terkunci (05 Des 2026) |
| K-5 | Heatmap mencakup 16 minggu. Dihitung: semua event latihan. Tidak dihitung: `mark_known`, `unmark_known`, `reset_due` (dikoreksi saat implementasi, lihat catatan Fase 1). | Terkunci (05 Des 2026) |
| K-6 | Retensi 30 hari = % jawaban benar dari event `srs_counted = 1` dalam 30 hari terakhir. Label "target 90%" hanya muncul saat mode FSRS. | Terkunci (05 Des 2026) |
| K-7 | Kartu lemah di Progres menampilkan "salah N×". Teks "tertukar dengan X" **tidak ditampilkan**: jawaban pilihan tidak disimpan di `reviews`, dan tidak ada daftar pasangan kanji mirip statis. | Dikoreksi saat implementasi |
| K-8 | **Temuan bug lama:** `compute_streak` ([streak.rs](../crates/core/src/streak.rs)) menghitung **semua** event, termasuk `mark_known`, `unmark_known`, dan `reset_due`. Padahal SPEC §7 menyebut `mark_known` "tanpa mengotori streak". Usulan: streak memakai filter yang sama dengan K-5. | Terkunci (05 Des 2026) |
| K-9 | Tidak ada migrasi SQLite dan tidak ada field backup baru. Semua angka diturunkan dari `reviews`, `CardState`, dan konten. | Terkunci (D-005) |
| K-10 | `main.rs` **tidak** dipecah total di rilis ini. Hanya yang disentuh yang diekstrak: bottom nav jadi satu fungsi, layar Progres di modul baru. Pemecahan penuh dicatat sebagai backlog. | Terkunci (05 Des 2026) |
| K-11 | 4 perbaikan kecil hasil pemeriksaan web ikut v0.10.0 (lihat Fase 3b) | Terkunci (05 Des 2026) |
| K-12 | Font: aplikasi & FigCraft memakai font sistem (Roboto di Android); Inter tidak dibundel | Terkunci (05 Des 2026) |

K-1..K-10 dicatat sebagai **D-033**, K-11..K-12 sebagai **D-034** di `docs/DECISIONS.md`.

---

## Fase 0 — Desain & Rencana

- [x] Brainstorming UI/UX dan rekomendasi (05 Des 2026)
- [x] Desain P01 Beranda + P02 Progres di FigCraft, halaman **Usulan** (lulus audit kontras & safe layout, PNG sudah diinspeksi)
- [x] Desain LULUS oleh Kautsar
- [x] Dokumen rencana ini
- [x] Konfirmasi keputusan K-3..K-8 dan K-10 (05 Des 2026)
- [x] Catat D-033 di `docs/DECISIONS.md` + baris v0.10.0 di `docs/ROADMAP.md`

## Fase 1 — Core: modul statistik murni (`crates/core/src/stats.rs`)

Fungsi murni: `now_ms`, `tz_offset_minutes` dikirim sebagai parameter, tanpa jam sistem (AGENTS §4).

- [x] `activity_by_day(reviews, now_ms, tz, days) -> Vec<u32>` untuk heatmap (filter K-5)
- [x] `best_streak(reviews, tz) -> u32`
- [x] `due_forecast(states, now_ms, tz, days = 7) -> Vec<usize>` (kartu yang sudah lewat jatuh tempo masuk ke "hari ini"; kartu `known_suspended` dikecualikan)
- [x] `mastery_by_kind(cards, states) -> [(Kind, mastered, total)]`
- [x] `retention_pct(reviews, now_ms, window_days = 30) -> Option<u8>` (`None` bila belum ada review)
- [x] `leech_list(cards, states) -> Vec<(guid, total_wrong)>`, urut dari yang paling sering salah
- [x] (K-8) Filter jenis event di `compute_streak`, plus tes regresi: `mark_known` saja tidak menambah streak
- [x] Golden test untuk tiap fungsi di `crates/core/tests/golden_tests.rs` (batas hari menurut zona waktu, data kosong, kartu yang sudah ditandai hafal)
- [x] `cargo test --workspace` hijau

Catatan implementasi (05 Des 2026): fungsi digabung dalam `compute_progress` (satu struct `ProgressStats`) + `streak::{is_practice, best_streak}`; 23 golden test hijau. **Koreksi K-5/K-8:** filternya hanya membuang `mark_known`/`unmark_known`/`reset_due`; event `srs_counted = 0` (latihan bebas, ulang salah, partikel, Mode Motor `shadowing`) **tetap dihitung**, karena drill partikel mengandalkannya untuk streak.

## Fase 2 — App: tab Progres (layar baru)

- [x] `Screen::Progress` + modul view baru (mis. `crates/app/src/progress.rs`)
- [x] Bottom nav diekstrak jadi satu fungsi 4 tab, menggantikan 3 blok `<nav class="bottom-nav">` yang sekarang diduplikasi
- [x] Ikon `ICON_CHART` (BarChart)
- [x] String baru di `i18n.rs` (`NAV_PROGRESS`, `PROGRESS_KICKER`, judul tiap kartu, label kosong)
- [x] Kartu heatmap, perkiraan 7 hari, hafal per jenis + retensi, kartu lemah
- [x] "Latih semua" memanggil `start_leech_drill` yang sudah ada
- [x] Ketuk baris kartu lemah → Detail Kartu, lalu tombol Back kembali ke **Progres** (sekarang Detail selalu kembali ke Telusuri, jadi perlu target kembali)
- [x] Tombol Back Android di Progres → Beranda
- [x] State kosong: belum ada review → teks ajakan + tombol "Mulai latihan", bukan grafik kosong
- [ ] Perhitungan pakai `Memo` agar tidak dihitung ulang tiap render (**sengaja tidak dikerjakan**: statistik dihitung saat layar dibuka, sama seperti Beranda; tambahkan bila terasa lambat di HP)

Bukti (05 Des 2026, web 390×844): state kosong, heatmap/perkiraan/hafal/retensi/kartu lemah, "Latih semua", baris → Detail → Back kembali ke Progres. Tombol Back **Android** baru ada di kode, diuji di Fase 6.

## Fase 3 — App: Beranda baru

- [x] Hapus 3 kotak statistik dan badge "1.819 kartu"
- [x] Chip streak di app bar (ikon api + "N hari")
- [x] Kartu "Hari ini": jumlah siap, rincian "X ulangan + Y baru · sesi berisi N soal"
- [x] Pemilih mode dipindah ke atas CTA (K-3)
- [x] Logika satu CTA (K-2) + tautan "Mulai sesi baru"
- [x] Baris kartu lemah dipindah ke bawah kartu "Hari ini", gaya peringatan merah (sudah ada `start_leech_drill`, hanya pindah posisi dan gaya)
- [x] 3 tombol cepat: Mode Motor · Dengar · Kilat 5 soal (K-4)
- [x] Kartu progres ringkas + "Lihat progres" → `Screen::Progress`
- [x] Mini-player: ganti emoji 🎧 dengan ikon SVG
- [x] Tidak ada string UI baru yang di-hardcode di `main.rs`; semua lewat `i18n.rs`

## Fase 3b — Perbaikan kecil dari pemeriksaan web (K-11)

- [x] Pengaturan: hapus teks internal "(F-13)", "M3" di Bundel Konten, dan "docs/ISSUES.md"
- [x] Koleksi Kotoba: N5 di atas N4
- [x] Helper format angka dengan pemisah ribuan (`1.819`), dipakai di Beranda, Telusuri, Progres
- [x] Label Anti-Manja hanya tampil bila ada furigana yang benar-benar disembunyikan
- [x] Font (K-12): `font-family` di `APP_CSS` diganti font sistem (hapus Inter)

Bukti Fase 3 (web 390×844): Beranda kosong, sesi aktif, kuota habis, banner kartu lemah, 3 tombol cepat, tema gelap. Teks baru sudah dipindah ke `i18n.rs`.

## Fase 4 — Sinkronisasi desain (skill `kotodama-figcraft-sync`)

- [x] P01 menggantikan `01 Beranda` di halaman Screens; P02 menjadi layar `15 Progres`
- [x] Bottom nav 4 tab di semua layar yang punya nav (01, 05, 07, 11, 12, 15)
- [x] Badge versi `v0.10.0` di layar Pengaturan
- [x] `FONT_UI` di `build-figcraft.js` diganti font sistem menjadi `Roboto` (tersedia di FigCraft: `OFL-roboto.txt`) + catat di DESIGN.md
- [x] Hapus halaman Usulan (atau kosongkan) setelah dipindahkan
- [x] `docs/DESIGN.md`: katalog 15 layar + bottom nav 4 tab
- [x] `design/prototype/index.html` disesuaikan
- [x] **Audit 1:1 penuh semua layar Screens** terhadap aplikasi yang berjalan (`trunk serve`), memperbaiki ketidaksinkronan yang ditemukan 05 Des (PLAN-v0.11.0 W-6):
  - [x] 05 Telusuri: tambah filter "Lemah"; layar baru **Telusuri — Kanji** (grid + panel aksi)
  - [x] 06/13 Detail: kartu ARTI terpisah, CATATAN, kartu status SRS di bawah
  - [x] 07 Pengaturan: Kartu baru per hari, Ukuran sesi, Suara JP/ID, Koleksi CSV, Backup JSON, Tentang (layar dibuat lebih panjang atau dipecah 2 artboard)
  - [x] 10 Mode Motor: sumber "Dipelajari / Per Bab / Lemah", tata letak kontrol sesuai aplikasi
  - [x] 11 Bab: 5 tombol aksi seperti di aplikasi
  - [x] Detail umum: tepi bawah 3D tombol (`--primary-edge`), garis bawah app bar
- [x] Tidak menggambar ulang layar dalam bentuk usulan v0.11.0; layar digambar **apa adanya** di v0.10.0
- [x] Export ulang PNG + inspeksi visual

Bukti (05 Des 2026): `node design/build-figcraft.js` lolos audit kontras (22 pasangan) dan safe layout (157 target); PNG `design/exports/screens/` (17 artboard) diekspor ulang dan diperiksa; prototipe 16 layar dirender dengan stub DOM. Layar 02–04, 08, 09, 14 hanya diperiksa visual dan tidak dibandingkan ulang satu per satu dengan aplikasi (08–09 butuh berkas CSV di HP).

## Fase 5 — Verifikasi & build

- [x] `cargo fmt --check`
- [x] `cargo clippy -D warnings` (host + `wasm32-unknown-unknown`)
- [x] `cargo test --workspace`
- [x] Naikkan versi: `APP_VERSION = "0.10.0"`, `versionName "0.10.0"`, `versionCode 10000` (D-013), cache key `glue.js?v=`
- [x] Update `docs/SPEC.md` (fitur F-26 Progres, F-27 Beranda baru) + `docs/VERIFIED.md`
- [x] Build APK release lewat skill `kotodama-apk-release`

Bukti (05 Des 2026): semua perintah di atas lulus; APK `android/app/build/outputs/apk/release/app-release-0.10.0.apk` (9.781.072 byte). Belum dipasang ke HP (tidak ada perangkat tersambung).

## Fase 5b — Pengaturan ringkas & daftar suara TTS (tambahan 05 Des 2026)

- [x] Pengaturan: tiga grup; `Pilih suara`, `Jadwal pengingat`, `Data (CSV & Backup)`, `Tentang` dilipat (satu terbuka sekaligus)
- [x] Suara TTS: satu baris per suara (`tidy_voices` + tes `tidy_voices_lists_each_speaker_once`); suara yang sedang dipilih tetap tampil
- [x] FigCraft layar 07 diperbarui, artboard 17 dihapus, prototipe dan `DESIGN.md`/`SPEC.md` disesuaikan
- [x] APK dibangun ulang

## Fase 5c — Copy, UI, dan layout (tambahan 05 Des 2026)

- [x] Copy semua layar dirapikan (istilah seragam, huruf kalimat, tanpa emoji hias)
- [x] Ringkasan: daftar kartu salah jadi satu daftar ringkas; tombol sekunder berdampingan
- [x] Telusuri: 6 filter muat satu baris (44 px); tombol `Pilih Beberapa` ganda dihapus; bacaan dan label sumber yang berulang disembunyikan
- [x] Mode Motor `Ganti` membuka `Pilih suara` di Pengaturan
- [x] FigCraft, prototipe, `DESIGN.md` disesuaikan; APK dibangun ulang

## Fase 5d — Teks UI pindah ke `i18n.rs` (tambahan 05 Des 2026)

- [x] Teks layar di `main.rs` dipindah ke `crates/app/src/i18n.rs` tanpa mengubah kata
- [x] Dikecualikan: prompt AI, penanda sumber/tag yang dipakai logika, kata kunci warna toast, CSS/SVG
- [x] Tes, lint, cek web, APK dibangun ulang

## Fase 5e — Sinkronisasi versi (05 Des 2026)

- [x] `0.10.0` di `APP_VERSION`, `versionName`, tiga `crates/*/Cargo.toml`, `Cargo.lock`, `package.json`, `package-lock.json`; `versionCode 10000`; cache key `?v=0100`

## Fase 5f — Sisa fitur & celah backup (tambahan 05 Des 2026, D-035)

- [x] Progres: `salah N× · tertukar dengan <kanji>` pada kartu lemah (hanya kesalahan pilih kanji, terkumpul mulai versi ini)
- [x] Backup JSON kini memuat `custom_cards` (kartu CSV & AI); backup lama tetap bisa diimpor; golden test
- [x] FigCraft & prototipe disesuaikan, APK dibangun ulang sebagai `0.10.1`

## Fase 6 — Tes internal di HP (Kautsar)

- [ ] Beranda: ada sesi aktif → CTA "Lanjutkan sesi"; tidak ada → "Mulai latihan"
- [ ] Ganti mode lalu "Mulai sesi baru" → sesi berjalan di mode yang dipilih
- [ ] Kilat 5 soal → sesi berisi 5 soal, streak naik di hari yang belum latihan
- [ ] Kartu lemah muncul hanya bila jumlahnya > 0
- [ ] Progres: heatmap cocok dengan hari-hari yang benar-benar dipakai latihan
- [ ] Progres: perkiraan "hari ini" masuk akal (mencakup semua jenis kartu dan yang jatuh tempo nanti hari ini, jadi bisa lebih besar dari angka ulangan di Beranda)
- [ ] Progres → kartu lemah → Detail → Back kembali ke Progres
- [ ] Back Android: Progres → Beranda; double-back di Beranda tetap keluar dari aplikasi
- [ ] Mode Motor tetap jalan dan mini-player tetap muncul dengan nav 4 tab
- [ ] Update APK di atas v0.9.1: progres, streak, dan sesi aktif tidak hilang
- [ ] Ekspor/impor Backup JSON masih cocok (tidak ada field baru)
- [ ] Tema Indigo Gelap: semua kartu Progres terbaca
- [ ] Progres: setelah salah pilih kanji dua kali, baris kartu lemah menampilkan `tertukar dengan`
- [ ] Ekspor Backup lalu impor: jumlah kartu CSV/AI tetap, tidak ada kartu dobel
- [x] Kautsar menulis `LULUS v0.10.1` (05 Des 2026; butir di atas tidak dilaporkan satu per satu)

- [ ] Pengaturan: tiap lipatan bisa dibuka/ditutup; impor/ekspor CSV & Backup jalan dari dalam `Data`
- [ ] Daftar suara: tidak ada suara dobel; tombol `Tes` berbunyi; pilihan suara lama tetap terpakai

## Fase 7 — Rilis

- [x] Commit + tag `v0.10.1` (hanya setelah LULUS; `v0.10.0` tidak pernah dirilis)

---

## Setelah v0.10.0

Semua perbaikan UI dan fitur lanjutan dipindah ke [PLAN-v0.11.0.md](PLAN-v0.11.0.md).
