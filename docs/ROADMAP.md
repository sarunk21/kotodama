# ROADMAP.md — Urutan kerja, checkpoint, gerbang

Aturan utama (dari `AGENTS.md` §7): satu milestone aktif pada satu waktu. Milestone berikutnya baru dimulai setelah Kautsar menulis **"LULUS Mx"**. Jika gerbang gagal: berhenti dan laporkan; jangan memakai fallback sendiri.

Status saat ini:

| Milestone | Isi | Status |
|---|---|---|
| M0 | Spike: buktikan stack di HP asli | **LULUS** (27 Nov 2026) |
| M1 | Core + drill kana + progres + backup (vertical slice) | **LULUS** (28 Nov 2026) |
| M2 | Pipeline konten + kanji + kotoba + telusuri → **MVP** | **LULUS** (28 Nov 2026, `v0.3.0`–`v0.3.3`) |
| M3 | Mnemonik + kalimat/furigana + listening + About lengkap | **LULUS** (28 Nov 2026, `v0.4.0`–`v0.4.3`) |
| M4 | Hardening, performa, ukuran, rilis bertanda tangan | **LULUS** (28 Nov 2026, `v0.5.0`) |
| Post-M4 (`v0.6.0`–`v0.9.1`) | FSRS, Active Recall, Notif 14-hari, Mode Motor, Partikel N5, 307 Mnemonik WaniKani-Indo | **LULUS** (29 Nov – 02 Des 2026, `v0.9.1`) |
| `v0.10.0` | Beranda satu-CTA + tab Progres (D-033, `docs/PLAN-v0.10.0.md`) | **LULUS** (05 Des 2026, `v0.10.1`) |
| `v0.11.0`–`v0.11.6` | Backup otomatis, status belajar, kanji di kata, akurasi partikel, target JLPT, pasangan tertukar, Mode Motor tanya-jawab, paket pribadi CSV, terjemahan contoh, cek pembaruan, kata dari deck (rincian di bagian *Rilis `v0.11.x`* bawah) | **LULUS** (`v0.11.6`, 05 Des 2026) |
| `v0.11.7` | Perbaikan dari audit web (lanjut sesi tidak menghitung dobel, hitungan "dilatih", "Latihan sekarang" setelah impor CSV), tes regresi contoh tidak pantas, mesin konjugasi di core; Batalkan jawaban dicabut (D-042) | APK dibangun di branch `claude/epic-fermi-mm0w1z`, **menunggu tes HP + `LULUS`** |
| `v0.11.8` | Perbaikan UI per layar (F) + aturan konsistensi UI (G) + sinkron FigCraft | Rencana (butuh `trunk` untuk cek visual) |
| `v0.11.9` | Dikte (H) | Rencana |
| `v0.12.0` | Drill konjugasi & pola kalimat N5 di tab Pola (D-043) | Selesai di kode dan diuji di browser; **APK terpasang di HP (06 Des 2026), menunggu tes HP + `LULUS`** |
| `v0.12.x` (UI) | Kritik & audit UI/UX tahap 1–6 dan A–D (D-046): kicker dihapus, Beranda 2×2 + ubin Tata bahasa, baris Telusuri kompak, tema *Ikuti HP*, label heatmap, golongan kata kerja, ARIA, target sentuh 44 px, sinkron FigCraft | Selesai di kode dan diuji di browser; **belum ada APK, menunggu tes HP + `LULUS`** |
| `v0.13.0` | Mode Baca + Simulasi JLPT | Rencana |
| M5 | PWA persisten + offline | MENUNGGU / BERIKUTNYA |

Bukti per checkpoint ditulis di `docs/CHECKPOINT-Mx.md` (format di `AGENTS.md` §7). Fakta terverifikasi ditulis di `docs/VERIFIED.md`.

Catatan: `design/kotodama.figcraft`, `docs/DESIGN.md`, dan `docs/CSV-IMPORT.md` dibuat atas permintaan Kautsar di luar gerbang milestone. Artefak itu tidak mengubah status M0 dan tidak boleh dianggap sebagai fitur yang sudah disetujui.

---

## M0 — Spike (gerbang stack)

**Tujuan:** membuktikan Leptos CSR + Capacitor + plugin SQLite/TTS bekerja di HP asli Kautsar, sebelum menulis fitur. **Bukan** menulis aplikasi; kode spike boleh dibuang.

**Dalam scope:** proyek minimal, satu halaman uji, glue, build release.
**Di luar scope:** kartu, SRS, konten, desain, apa pun dari SPEC fitur.

Tugas:
- T0.1 Inisialisasi repo + workspace (`crates/app` saja cukup), `.gitignore`, `docs/VERIFIED.md`.
- T0.2 Leptos CSR "hello" + `trunk serve` jalan di browser.
- T0.3 Capacitor: `init`, `add android`, `webDir` menunjuk hasil Trunk; `cap sync`; app terbuka di HP asli.
- T0.4 Glue + esbuild: `kd.tts.speak` memanggil plugin TTS; tombol di UI memanggil via binding wasm-bindgen (verifikasi pola async binding).
- T0.5 Cek `kd.tts.isJapaneseAvailable()` di HP; catat hasil.
- T0.6 SQLite: buka DB, buat tabel uji, tulis baris, **tutup app total**, buka lagi, baca baris.
- T0.7 Halaman uji `<ruby>` (kanji + furigana) — cek tampilan.
- T0.8 Halaman uji daftar 50 item + animasi sederhana (transform/opacity) — ukur jank.
- T0.9 Simulasi renderer dimatikan: simpan state di DB, kill app dari recent apps, buka lagi, state kembali.
- T0.10 Release build: aktifkan R8 + shrinkResources; ukur ukuran APK dan `.wasm`; catat.
- T0.11 Catat semua versi (Rust, Trunk, Capacitor, plugin, Android Studio, Node) dan hasil ke `docs/VERIFIED.md`.

Checkpoint (semua wajib, dengan bukti):

| CP | Kriteria | Bukti |
|---|---|---|
| CP0.1 | App Leptos tampil di HP asli lewat Capacitor | foto/screenshot + versi |
| CP0.2 | TTS Jepang bunyi (atau terbukti tidak ada suara Jepang di HP) | hasil `isJapaneseAvailable` + deskripsi |
| CP0.3 | Data SQLite bertahan setelah app ditutup total | langkah + hasil baca |
| CP0.4 | `<ruby>` tampil benar | screenshot |
| CP0.5 | 50 item + animasi tanpa jank terasa; persen jank terukur | output `dumpsys gfxinfo` |
| CP0.6 | State sesi selamat setelah kill | langkah + hasil |
| CP0.7 | Release APK ter-minify terpasang & jalan; ukuran APK < 10 MB (tanpa aset) | ukuran byte + `.wasm` size |
| CP0.8 | `docs/VERIFIED.md` terisi semua `[UNVERIFIED → M0]` dari ARCHITECTURE §2, §5, §8 | file |

**Gerbang M0:** jika CP0.1, CP0.2 (atau bukti HP tak punya suara Jepang → catat opsi), CP0.3, atau CP0.7 gagal → **BERHENTI**, laporkan, tunggu keputusan Kautsar tentang fallback (DECISIONS §2). Jangan lanjut M1.

---

## M1 — Core + drill kana (vertical slice)

**Tujuan:** satu fitur utuh dari ujung ke ujung di HP: drill kana dengan SRS, progres persisten, backup.
**Fitur:** F-01, F-02, F-03, F-04, F-05.
**Di luar scope:** kanji/kotoba, pipeline konten, mnemonik, kalimat, TTS di drill, About lengkap, PWA persisten.

Tugas:
- T1.1 `crates/core`: tipe `Card`, `Kind`, `QType`, `ReviewEvent`, `CardState`; PRNG ber-seed.
- T1.2 `srs.rs`: `derive_state(events, now_ms)` sesuai SPEC §7 + golden test (reset salah, MAX_STAGE, `srs_counted=0` diabaikan).
- T1.3 `streak.rs`: streak dari events + `tz_offset_minutes` + tes.
- T1.4 `drill.rs`: penyusunan sesi (SPEC §8.3) + distraktor (SPEC §8.2, kasus ji/zu) + tes deterministik.
- T1.5 `backup.rs`: ekspor/impor + tes round-trip (SPEC §10).
- T1.6 `content-src/seed/kana.json` (208 kartu, tulis tangan; romaji Hepburn dengan aturan ji/zu) + loader; tes jumlah = 208 dan guid unik.
- T1.7 `migrations/001_init.sql` + migrasi runner di glue + `platform/db.rs`.
- T1.8 UI: Beranda (due/baru/streak), Drill, Ringkasan sesi, Pengaturan (new_per_day, session_size, ekspor, impor).
- T1.9 Tulis review ke DB per jawaban; `sessions.state_json`; resume (F-05).
- T1.10 Ekspor/impor via `kd.files` (pilih & verifikasi plugin file/share; catat di VERIFIED).
- T1.11 Aturan performa ARCHITECTURE §9 diterapkan; ukur ulang jank.

Checkpoint:

| CP | Kriteria | Bukti |
|---|---|---|
| CP1.1 | `cargo test -p core` hijau; golden test SRS + sesi + backup ada | output tes |
| CP1.2 | 208 kartu kana termuat, guid unik | output tes |
| CP1.3 | Drill 20 soal di HP, benar/salah tercatat ke DB | screenshot + query baris `reviews` |
| CP1.4 | Kill app di tengah sesi → resume ke soal yang sama, tanpa review hilang | langkah + hasil |
| CP1.5 | Ekspor → install ulang/hapus data → impor → stage/due/streak identik | perbandingan sebelum/sesudah |
| CP1.6 | Jawaban salah diulang 1x di akhir sesi dan tidak mengubah stage (srs_counted=0) | query DB |
| CP1.7 | Besok (atau dengan jam disimulasikan di tes): kartu due muncul sesuai interval | golden test + uji manual |
| CP1.8 | Tidak ada jank terasa; ukuran APK dicatat | `gfxinfo`, byte |

**Gerbang M1:** Kautsar memakai drill kana di HP minimal 3 hari dan menulis "LULUS M1".

---

## M2 — Pipeline konten + kanji + kotoba (MVP)

**Tujuan:** drill harian lengkap untuk kana, kanji, kotoba N5/N4 dengan SRS dan backup. **Akhir M2 = MVP.**
**Fitur:** F-06, F-07, F-08, F-09, F-13 (dasar).
**Di luar scope:** mnemonik, kalimat, furigana, listening, ilustrasi.

Tugas:
- T2.1 Jawab/konfirmasi Q-01, Q-05, Q-07 dengan Kautsar sebelum mulai (bahasa arti, sumber, level).
- T2.2 Unduh OpenJLPT ke `content-src/` (atau minta Kautsar), catat di `SOURCES.md` (versi, URL, lisensi, hash). Verifikasi lisensi dan struktur field (cek ada/tidaknya id JMdict untuk guid kotoba) → `VERIFIED.md`.
- T2.3 `xtask build-content` sesuai ARCHITECTURE §7 + validasi + urutan `deck_order` dari `content-src/seed/kanji-deck-order.json` (D-018) + penautan deterministik `related_kotoba` (maks. 3 GUID kotoba per kanji, prioritas level sama & sumber NTJ) + `content.report.md` + tes determinisme.
- T2.4 Skema `content.json` di `core`; loader di app; muat sekali saat start.
- T2.5 Soal kanji dan kotoba di `drill.rs` (semua qtype SPEC §8.1 termasuk `kanji_in_word_reading`, *Smart Pairing* lembut di mode Campur, distraktor mirip D-021, *Kartu Lemah* D-020, `mark_known` D-018, serta opsi `recall_first` D-019) + tes distraktor per kind/level.
- T2.6 Beranda: tombol Kana/Kanji/Kotoba/Campur; hitungan due/baru per kind.
- T2.7 Layar Telusuri (paginasi, cari, filter level) + Detail kartu (stage saat ini, riwayat).
- T2.8 About dasar: atribusi OpenJLPT + EDRDG + versi konten (teks lisensi resmi disalin dari sumbernya).
- T2.9 Catat jumlah kartu per kind/level di `VERIFIED.md` (dari `content.report.md`).
- T2.10 Uji performa daftar besar (ARCHITECTURE §9).
- T2.11 (Usulan, hanya jika Q-09..Q-13 dijawab) Implementasi `xtask import-anki-csv` sesuai `CSV-IMPORT.md`; tambahkan tes parser RFC 4180, validasi GUID, dan laporan impor. Jangan mengimpor arti Indonesia sebelum Q-10 diputuskan.

Checkpoint:

| CP | Kriteria | Bukti |
|---|---|---|
| CP2.1 | Build konten deterministik (dua kali → hash sama) | hash |
| CP2.2 | Invarian: guid unik, tiap kartu punya arti+bacaan, kana=208 | output validasi |
| CP2.3 | `content.report.md` terisi dan diperiksa Kautsar (jumlah masuk akal, anomali ditinjau) | file |
| CP2.4 | Drill kanji dan kotoba berfungsi di HP, semua qtype tampil benar | screenshot |
| CP2.5 | Telusuri 1.000+ kartu tanpa lag; pencarian bekerja | `gfxinfo` |
| CP2.6 | Backup/restore (M1) masih lulus dengan konten baru | uji ulang CP1.5 |
| CP2.7 | About berisi atribusi + tautan lisensi dari teks resmi | screenshot |
| CP2.8 | Kautsar memakai app 7 hari; masalah dicatat di `docs/ISSUES.md`, bug blocker nol | ISSUES.md |

**Gerbang M2:** Kautsar menulis "LULUS M2 (MVP)".

---

## M3 — Mnemonik, kalimat + furigana, listening

**Fitur:** F-10, F-11, F-12, F-13 (lengkap).
**Prasyarat:** jawab Q-02 (font), Q-04 (mnemonik lama).

Tugas:
- T3.1 Migrasi `002_user_notes` (tabel `user_notes`) bila belum.
- T3.2 Skema mnemonik: 1 kalimat cerita + komponen (glyph + nama) + status `draft|curated`; badge "DRAF — butuh kurasi" untuk draft. Komponen dari KRADFILE/KANJIDIC2 (verifikasi tiap klaim komponen terhadap sumber). Isi cerita: hanya dari Kautsar atau draf yang ditandai `draft` — jangan menyalin pihak lain (D-009).
- T3.3 Tampilan mnemonik di soal kanji; "Cerita saya" (maks. 280 karakter, 1 kalimat); tidak pernah tampil di soal listening.
- T3.4 Pipeline kalimat Tatoeba: lemma-match, maks. 3/kata, atribusi + author; tautan Tatoeba bila author kosong.
- T3.5 Furigana: pilih alat build-time (kandidat: lindera atau kuromoji — verifikasi, catat di DECISIONS); format token `kanji(bacaan)`; parser → `<ruby>`; mode `always|tap|off` (default `tap`); ukuran `rt` minimal `max(0.5em, 10px)`; override manual untuk kesalahan.
- T3.6 `SentenceCard`: tampil hanya setelah dijawab, kartu mastered, maks. 1×/hari/kata; terjemahan disembunyikan sampai setelah jawab; tanpa autoplay.
- T3.7 Soal listening (`kd.tts`); jika suara Jepang tidak tersedia, soal listening dinonaktifkan dengan pesan jelas (bukan error).
- T3.8 About lengkap (Tatoeba, KRADFILE/KANJIDIC2, ajakan lapor kesalahan furigana).

Checkpoint:

| CP | Kriteria | Bukti |
|---|---|---|
| CP3.1 | Semua kalimat lolos validasi: lemma-match benar, ≤3/kata, atribusi terisi | output validasi |
| CP3.2 | Sampel 50 kalimat acak diperiksa Kautsar: salah baca furigana tercatat | daftar |
| CP3.3 | Mnemonik tampil di kanji, tidak di listening | screenshot |
| CP3.4 | Listening berfungsi atau dinonaktifkan dengan pesan | screenshot |
| CP3.5 | Regresi M1/M2 (CP1.5, CP2.6) lulus | uji ulang |

**Gerbang M3:** "LULUS M3".

---

## M4 — Hardening & rilis

**Fitur:** F-14.

Tugas:
- T4.1 Audit performa penuh di HP paling lemah (cold start, jank, memori); perbaiki.
- T4.2 Audit ukuran: pecah APK/AAB, `.wasm`, `content.json`; kompres; tetapkan batas permanen di VERIFIED.
- T4.3 Penanganan error/kosong di semua layar (konten gagal dimuat, DB gagal dibuka, impor korup).
- T4.4 Aksesibilitas: target ≥ 44 px, kontras, umpan balik non-warna.
- T4.5 Ikon aplikasi (Q-06), nama tampil, splash.
- T4.6 Build rilis bertanda tangan (keystore di luar repo), verifikasi ARCHITECTURE §10, SHA-256 dicatat.
- T4.7 `README.md` build/rilis untuk Kautsar.
- T4.8 (Opsional, D-022) Generator kartu Kotoba kontekstual per bab menggunakan DeepSeek API key milik pengguna (disimpan lokal di `settings` SQLite, opt-in saat online, hasil disimpan ke `custom_cards` untuk drill 100% offline).

Checkpoint: CP4.1 jank < ambang yang Kautsar setujui (ukur & catat); CP4.2 APK/AAB sesuai anggaran; CP4.3 uji korupsi impor tidak merusak data; CP4.4 update APK di atas versi lama mempertahankan progres; CP4.5 regresi semua CP sebelumnya.

**Gerbang M4:** "LULUS M4".

---

## M5 — PWA persisten

**Fitur:** F-15. **Prasyarat:** jawab Q-08.

Tugas:
- T5.1 Evaluasi dua opsi persistensi web dan catat hasil di DECISIONS: (A) implementasi web plugin SQLite komunitas (jeep-sqlite/sql.js; butuh aset wasm) vs (B) IndexedDB di balik kontrak `kd.db` yang sama. Pilih berdasarkan percobaan, bukan asumsi.
- T5.2 Implementasi `kd.db` web persisten sesuai opsi terpilih.
- T5.3 Service worker + manifest (offline, instal).
- T5.4 Format backup identik dengan Android (impor lintas platform).

Checkpoint: CP5.1 data web bertahan setelah browser ditutup; CP5.2 offline penuh; CP5.3 ekspor dari Android → impor di web → state identik; CP5.4 regresi.

---

## Rilis Pasca-M4 yang Sudah Lulus (`v0.6.0` → `v0.9.1`)

- **`v0.6.0`:** Dual SRS (**FSRS Adaptif** DSR), Kalimat Cloze Stage 2+, Mode Ketik Romaji→Hiragana IME, & Konfirmasi Keluar Drill.
- **`v0.7.0`–`v0.8.2`:** Pengingat Harian Offline 14-hari (*Smart Auto-Skip*), *Unified Subset SRS*, *Multi-Select CAB*, Progressive Disclosure UI, Portrait lock, & perbaikan persistensi `mark_known`.
- **`v0.9.0`:** Native Android **Mode Motor** (`CommuteAudioService` + `MediaSession` + Dual TTS `ja-JP`/`id-ID` + Pemilih Suara), Furigana Pintar (*Anti-Manja*), 149 Komponen Kanji Bersuara, Kanji Confuser, & 36 Soal Partikel N5.
- **`v0.9.1`:** **307 Mnemonik Kanji Offline Gaya WaniKani-Indo** (`👁️ Visual Arti` + `🔊 Jembatan Bacaan`), `✓ Tandai Semua Hafal` + *Multi-Select*, Navigasi Flashcard Detail (`‹ Sebelumnya / Berikutnya ›` + Swipe + `✓ Hafal & Lanjut ›`), Batch AI Generator (15/chunk), & `CONTOH KOTOBA` pada soal Kanji (**22/22 golden tests hijau**).

---

## Rilis `v0.11.x` yang Sudah Lulus (`v0.11.0` → `v0.11.6`)

Bukti per rilis ada di `docs/VERIFIED.md` (tabel tanggal 05 Des 2026). Semua rilis ini tanpa perubahan skema SQLite kecuali `v0.11.3`.

- **`v0.11.0`:** status belajar di Detail Kartu (tahap, jadwal ulang, peluang ingat FSRS), chip `Kanji di kata ini`, akurasi per partikel di Progres + `Latih partikel terlemah` (F-29..F-31).
- **`v0.11.1`:** backup otomatis mingguan ke `Dokumen/Kotodama` (D-036), target tanggal JLPT, latihan pasangan tertukar, Mode Motor tanya-jawab (F-32..F-35).
- **`v0.11.2`:** tanggal target JLPT terpisah untuk N5 dan N4.
- **`v0.11.3`:** paket pribadi dari CSV pengguna (migrasi `003_private_pack.sql`, D-037), arti di umpan balik, importir menolak N1–N3 (F-36).
- **`v0.11.4`:** 1.288 contoh kotoba berbahasa Indonesia (draf, D-038) dan cek pembaruan GitHub (D-039) (F-37, F-38). Kautsar menyatakan LULUS.
- **`v0.11.5`:** dibatalkan, tidak pernah dipasang (umpan balik salah sudah sesuai SPEC).
- **`v0.11.6`:** kata khusus deck dan saklar `Hanya kata dari deckku` (D-040, F-39). Kautsar menyatakan LULUS.

---

## Fase Lanjutan N4 (`v1.0+` — Bulan ke-4 ke Atas / Masuk Materi N4)

Fitur berikut sengaja dijadwalkan untuk fase N4 setelah materi dasar N5 (Kana, Kanji N5, Kotoba NTJ, Mode Motor Shadowing, Anti-Manja Furigana, Komponen Kanji Bersuara, Kanji Confuser, dan Partikel N5 di `v0.9.0`) selesai dikuasai:

1. **Conjugation Speed Drill (Mini-Game Refleks Kata Kerja N4)**
   - Latihan perubahan bentuk kata kerja Jepang dengan timer cepat (mis. 5 detik/soal): `Te-form` (て), `Nai-form` (ない), `Ta-form` (た), `Potential` (可能形), `Pasif` (受身形), dan `Kausatif` (使役形).
   - Membutuhkan metadata kelas kata kerja (`godan` / `ichidan` / `suru` / `kuru`) pada kartu Kotoba serta engine konjugasi deterministik di `kotodama-core`.
2. **Pairing Kata Kerja Transitif vs Intransitif & Keigo Dasar (N4)**
   - Latihan menjodohkan pasangan kata kerja Transitif vs Intransitif (*Jidou-shi* vs *Tadou-shi*, mis. 開ける vs 開く, 閉める vs 閉まる) yang sering menjadi jebakan JLPT N4.
   - Modul pengenalan bahasa sopan (*Keigo* dasar: *Sonkeigo* & *Kenjougo* tingkat N4) berbasis konteks situasi.

---

## Template tugas untuk agent

```
Tugas: T<m>.<n>
Fitur: F-xx
Baca dulu: AGENTS.md, bagian SPEC/ARCHITECTURE yang disebut
Batasan: jangan menyentuh <...>
Selesai bila: <checkpoint terkait>
Laporan: format AGENTS.md §6
```
