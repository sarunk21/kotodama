# AGENTS.md — Aturan wajib untuk AI agent

Proyek: **Kotodama** (言霊), aplikasi drill **kana, kanji, kotoba** untuk satu pengguna (Kautsar). Offline-first. Target: Android (Capacitor) + PWA.
Dokumen ini mengikat semua AI agent yang mengerjakan repo ini. Pekerjaan yang melanggar aturan di bawah dianggap belum selesai.

## 1. Urutan baca (wajib, sebelum menulis kode apa pun)

1. `AGENTS.md` (ini)
2. `DECISIONS.md` — keputusan final, hal yang ditolak, pertanyaan terbuka
3. `SPEC.md` — APA yang dibangun
4. `ARCHITECTURE.md` — BAGAIMANA dibangun
5. `ROADMAP.md` — URUTAN kerja, checkpoint, gerbang

Setelah itu kerjakan HANYA milestone yang berstatus `AKTIF` di `ROADMAP.md`.

## 2. Hierarki sumber kebenaran

1. Instruksi terbaru dari Kautsar
2. `DECISIONS.md`
3. `SPEC.md`
4. `ARCHITECTURE.md`
5. `ROADMAP.md`
6. Pengetahuan umum / data latihanmu (PALING RENDAH)

Jika dua dokumen bertentangan: ikuti yang lebih tinggi, lalu **laporkan konflik** ke Kautsar. Jangan memilih diam-diam.

## 3. Aturan anti-halusinasi (keras)

1. **Jangan mengarang** nama API, nama method plugin, versi crate/paket, field data, atau isi lisensi. Jika tidak yakin: baca dokumentasi resmi (via tool pencarian/fetch), atau tulis `TODO(verify)` di kode dan tanya Kautsar.
2. Fakta di dokumen ini berlabel:
   - `[VERIFIED]` = sudah dicek dari sumber (riset 25 Nov 2026) — tetap catat versi aktual yang kamu pakai.
   - `[UNVERIFIED]` = asumsi. **Wajib dibuktikan** (dokumentasi resmi atau percobaan nyata) sebelum dibangun di atasnya. Hasilnya dicatat di `docs/VERIFIED.md` (format di bagian 9).
3. **Jangan pin versi dari ingatan.** Pakai `cargo add <crate>` / `npm i <pkg>` (versi terbaru yang kompatibel), lalu catat versi hasilnya di `docs/VERIFIED.md`.
4. **Jangan mengarang data belajar.** Arti, bacaan, kalimat, mnemonik harus datang dari sumber berlisensi di `SPEC.md` §5 atau dari Kautsar. Dilarang: terjemahan mesin, menyalin mnemonik Heisig/WaniKani/KanjiDamage/Koohii, scraping.
5. Jika tool/jaringan tidak tersedia untuk mengunduh sumber data: **berhenti dan minta** Kautsar menaruh file di `content-src/`. Jangan menggantinya dengan data buatanmu.
6. **Jangan klaim selesai tanpa bukti.** "Build hijau" / "tsc lolos" bukan bukti aplikasi bekerja. Bukti = output perintah, tes yang lulus, atau hasil di perangkat asli sesuai checkpoint di `ROADMAP.md`.
7. Jika hasil tes/perangkat tidak bisa kamu jalankan sendiri: tulis "BELUM DIBUKTIKAN — butuh Kautsar menjalankan X", jangan menyatakan lulus.

## 4. Disiplin scope

1. Hanya kerjakan tugas milestone `AKTIF`. Fitur di `SPEC.md` §4 kolom "Fase" lain, dan seluruh Backlog, **dilarang dibangun** kecuali Kautsar meminta.
2. Jangan menambah dependency tanpa mencatatnya di `DECISIONS.md` bagian "Dependency Log": alasan, lisensi, dampak ukuran. Prioritaskan standar library dan dependency yang sudah ada.
3. Jangan refactor besar di luar tugas. Satu tugas = satu perubahan yang bisa direview (commit kecil).
4. Jangan mengubah hal "IMMUTABLE" (guid kartu, migrasi yang sudah dipasang ke perangkat Kautsar, format backup versi yang sudah dirilis).
5. Jangan menaruh rahasia di repo atau log: keystore, password keystore, token. Lihat `ARCHITECTURE.md` §10.
6. Jangan memperluas fitur "biar bagus". Jika menurutmu ada perbaikan: tulis di `docs/IDEAS.md`, jangan dikerjakan.

## 4b. Aturan teknis inti (ringkas; detail di ARCHITECTURE.md)

- `crates/core` **murni**: tanpa `web-sys`/`js-sys`/`wasm-bindgen`, tanpa baca jam sistem, tanpa RNG global. Waktu dan seed dikirim sebagai parameter.
- Semua panggilan native (SQLite, TTS, file) hanya lewat kontrak glue di `ARCHITECTURE.md` §5. Dilarang memanggil `window.Capacitor` langsung dari komponen UI.
- Progres belajar = **event log** (`reviews`). Dilarang menyimpan counter "benar/salah" sebagai sumber kebenaran.
- Teks UI berbahasa Indonesia, tersimpan di satu modul (`crates/app/src/i18n.rs`). Kode, komentar, nama identifier: bahasa Inggris.

## 5. Protokol kerja per tugas

1. Baca tugas di `ROADMAP.md` (ID `T<milestone>.<n>`).
2. Nyatakan asumsi yang kamu pakai. Jika ada asumsi yang menyentuh `Open Questions` (`DECISIONS.md` §5): **berhenti dan tanya**, jangan memutuskan sendiri.
3. Implementasi kecil → tes → commit.
4. Format commit: `T1.3: tambah SRS apply() + golden test` (ID tugas di depan).
5. Setelah tugas: laporan singkat dengan format bagian 6.

## 6. Format laporan setelah tugas

```
Tugas: T1.3
Selesai: ya / sebagian / tidak
Perubahan: <file utama>
Bukti: <perintah + ringkasan output>  (atau "BELUM DIBUKTIKAN — butuh Kautsar: ...")
Asumsi baru: <jika ada>
Konflik dokumen: <jika ada>
Pertanyaan: <jika ada>
```

## 7. Checkpoint dan gerbang

- Setiap milestone punya checkpoint `CPx.y` di `ROADMAP.md`. Setelah semuanya selesai, tulis `docs/CHECKPOINT-Mx.md` berisi: daftar CP + bukti + versi alat + masalah yang diketahui.
- **Milestone berikutnya tidak boleh dimulai** sampai Kautsar menulis "LULUS Mx" secara eksplisit.
- Jika gerbang gagal: berhenti, laporkan, tunggu keputusan. Jangan diam-diam memakai fallback.

## 8. Definition of Done (semua tugas)

- [ ] Sesuai `SPEC.md` (ID fitur disebut di commit/laporan)
- [ ] `cargo fmt --check` dan `cargo clippy -- -D warnings` bersih
- [ ] `cargo test` hijau (untuk `core` dan `xtask`)
- [ ] Tidak ada `unwrap()`/`expect()` di jalur runtime UI (boleh di tes dan xtask)
- [ ] Tidak ada teks UI hardcode di luar `i18n.rs`
- [ ] Tidak ada dependency baru tanpa catatan
- [ ] Bukti sesuai checkpoint terlampir

## 9. Format `docs/VERIFIED.md`

Satu baris per fakta yang diverifikasi:

```
| Tanggal | Hal | Hasil | Cara verifikasi | Versi |
| 2026-11-26 | TTS plugin: ja-JP didukung di HP Kautsar | YA | isLanguageSupported({lang:'ja-JP'}) di perangkat | plugin x.y.z |
```

## 10. Glosarium

- **card** — satu unit belajar (kana / kanji / kotoba), punya `guid` stabil.
- **kind** — `kana` | `kanji` | `kotoba`.
- **review event** — satu jawaban pengguna terhadap satu card (baris di `reviews`).
- **stage** — tingkat penguasaan 0..5 yang DITURUNKAN dari review events.
- **due** — waktu card berikutnya harus direview.
- **mastered** — stage ≥ `MASTERED_STAGE` (lihat SPEC §7).
- **session** — satu putaran drill (default maks. 20 soal).
- **content pack** — file `content.json` hasil pipeline, read-only, di-bundle ke app.
- **glue** — file JS kecil yang menjembatani Rust/WASM ke plugin Capacitor.
- **gerbang (gate)** — keputusan lulus/gagal Kautsar di akhir milestone.
