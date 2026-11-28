# ARCHITECTURE.md — Cara membangun Kotodama

Menjawab **BAGAIMANA**. Fitur ada di `SPEC.md`; urutan kerja di `ROADMAP.md`. Label `[VERIFIED]` / `[UNVERIFIED]` sama seperti `AGENTS.md` §3.

## 1. Gambaran

```
┌───────────────────────────── Android (Capacitor) / Browser (PWA) ─────────────────────────────┐
│  Webview                                                                                       │
│   ┌───────────────────────── WASM (Rust) ─────────────────────────┐    ┌─────────────────┐    │
│   │  crates/app (Leptos CSR)  ── memakai ──►  crates/core (murni) │◄──►│  glue.js (kd.*) │    │
│   │  UI, state, platform/ (binding async ke kd.*)                 │    └────────┬────────┘    │
│   └───────────────────────────────────────────────────────────────┘             │             │
│                                                                    Plugin Capacitor (SQLite,   │
│   content.json (read-only, di-bundle)                              TTS, filesystem/share)      │
└────────────────────────────────────────────────────────────────────────────────────────────────┘
```

## 2. Stack dan status verifikasi

| Komponen | Pilihan | Status |
|---|---|---|
| Bahasa | Rust (edisi sesuai toolchain stabil terbaru) | — |
| UI | Leptos, mode **CSR** (client-side rendering), target `wasm32-unknown-unknown` | Leptos mendukung mobile via wrapper webview/PWA `[VERIFIED: diskusi maintainer]`; kombinasi Leptos CSR + Capacitor di proyek ini `[UNVERIFIED → M0]` |
| Build web | Trunk | `[UNVERIFIED]` opsi persisnya (mis. optimasi wasm) → baca dokumentasi Trunk di M0 |
| Shell Android | Capacitor | webview, plugin matang `[VERIFIED]`; ikuti versi mayor terbaru yang kompatibel plugin `[UNVERIFIED → M0]` |
| SQLite | `@capacitor-community/sqlite` | ada, gratis `[VERIFIED]`; kompatibilitas versi dengan Capacitor terpasang `[UNVERIFIED → M0]` |
| TTS | `@capacitor-community/text-to-speech` | ada; API: `speak`, `stop`, `getSupportedLanguages`, `getSupportedVoices`, `isLanguageSupported`, `openInstall` (Android) `[VERIFIED]`; Android 11+ butuh deklarasi `queries` TTS_SERVICE di manifest `[VERIFIED]`; suara Jepang tersedia di HP Kautsar `[UNVERIFIED → M0]` |
| Bundler JS untuk glue | esbuild | `[UNVERIFIED]` cukup; boleh alternatif jika terbukti lebih sederhana (catat di DECISIONS) |
| Serialisasi | `serde`, `serde_json` | umum |

Fakta pasti vs asumsi harus dicatat di `docs/VERIFIED.md` selama M0.

## 3. Struktur repo

```
kotodama/
├── AGENTS.md  DECISIONS.md  SPEC.md  ARCHITECTURE.md  ROADMAP.md
├── Cargo.toml                 # workspace: crates/core, crates/app, xtask
├── crates/
│   ├── core/                  # logika murni (SRS, drill, backup, tipe konten)
│   │   ├── src/lib.rs  card.rs  srs.rs  drill.rs  prng.rs  backup.rs  streak.rs
│   │   └── tests/             # golden tests
│   └── app/                   # Leptos CSR
│       ├── index.html  Trunk.toml
│       ├── assets/            # content.json (hasil pipeline), glue.js (hasil esbuild)
│       └── src/
│           ├── main.rs  i18n.rs  state.rs
│           ├── platform/      # binding async ke glue (db.rs, tts.rs, files.rs)
│           ├── pages/         # home.rs drill.rs summary.rs browse.rs detail.rs settings.rs about.rs
│           └── components/
├── xtask/                     # pipeline konten (cargo xtask build-content)
├── content-src/               # sumber mentah (di-gitignore) + SOURCES.md + seed/kana.json
├── design/                    # kotodama.figcraft, build-figcraft.js, exports/
├── glue/                      # JS: import plugin Capacitor → window.kd
├── migrations/                # 001_init.sql, ...
├── docs/                      # VERIFIED.md, DESIGN.md, CSV-IMPORT.md, IDEAS.md, CHECKPOINT-Mx.md, ISSUES.md
├── android/                   # dibuat oleh Capacitor (di-commit)
├── capacitor.config.ts
└── package.json
```

## 4. Aturan crate

`crates/core`:
- Tanpa `web-sys`, `js-sys`, `wasm-bindgen`, tanpa akses jam/zona waktu sistem, tanpa `rand`. Waktu (`now_ms`, `tz_offset_minutes`) dan `seed` adalah parameter.
- PRNG ber-seed buatan sendiri (mis. xorshift) di `prng.rs`.
- Semua tipe publik `Serialize/Deserialize` bila dipakai lintas batas.
- Tidak ada `unwrap()` di kode non-tes. Error memakai enum error sendiri.
- Harus bisa dites di mesin biasa: `cargo test -p core`.

`crates/app`: bergantung pada `core`. Satu-satunya tempat yang boleh menyentuh DOM dan `platform/`.

`xtask`: bergantung pada tipe di `core` (skema `content.json` didefinisikan sekali di `core`).

## 5. Kontrak glue (satu-satunya jalur ke native)

`window.kd` disediakan `glue/index.js`. Semua fungsi **async** (Promise). Error = reject dengan `{ code: string, message: string }`. UI/Rust tidak boleh memanggil `window.Capacitor` langsung.

| Fungsi | Argumen | Hasil |
|---|---|---|
| `kd.db.open()` | — | `void` (membuka DB + menjalankan migrasi dari `migrations/`) |
| `kd.db.exec(sql, params[])` | string, array | `{ changes: number, lastId: number }` |
| `kd.db.query(sql, params[])` | string, array | `Row[]` (objek kolom→nilai) |
| `kd.db.transaction(stmts[])` | `[{sql, params}]` | `void` (atomik) |
| `kd.tts.isJapaneseAvailable()` | — | `boolean` |
| `kd.tts.speak(text)` | string | `void` (lang `ja-JP`) |
| `kd.tts.stop()` | — | `void` |
| `kd.files.saveText(filename, text)` | string, string | `{ location: string }` atau memunculkan share sheet |
| `kd.files.pickText()` | — | `string \| null` (isi file yang dipilih untuk impor) |
| `kd.files.pickFile()` | — | `{ name: string, text: string } \| null` (usulan F-16; belum bagian kontrak final) |
| `kd.app.onPause(cb)` | fungsi | `void` (untuk menyimpan state sesi) |

Nama method plugin yang persis (mis. cara membuka koneksi SQLite, API filesystem/share) **wajib dibaca dari dokumentasi resmi plugin saat M0/M1** `[UNVERIFIED]`. Kontrak di atas adalah antarmuka glue kita, bukan antarmuka plugin; implementasi glue yang menyesuaikan.

Binding Rust (pola; contoh TTS):

```rust
#[wasm_bindgen::prelude::wasm_bindgen(js_namespace = ["kd", "tts"])]
extern "C" {
    #[wasm_bindgen(catch, js_name = speak)]
    pub async fn speak(text: &str) -> Result<(), wasm_bindgen::JsValue>;
}
```

(Bentuk `js_namespace` bersarang dan async extern `[UNVERIFIED → M0]`; verifikasi dengan dokumentasi wasm-bindgen sebelum dipakai massal.)

Di build web: `glue` menyediakan implementasi in-memory untuk `kd.db` (TIDAK persisten, hanya pengembangan) dan Web Speech untuk `kd.tts` jika tersedia. Persistensi web = M5.

## 6. Penyimpanan

- **Konten**: `content.json` di-bundle ke `assets/`, dimuat sekali saat start ke memori (struct `core`). Tidak disimpan di SQLite.
- **Progres**: SQLite lokal via `kd.db`. Skema di `SPEC.md` §6.2.
- **Migrasi**: file `migrations/NNN_nama.sql`, dijalankan berurutan, dicatat di `schema_migrations`. **Sekali migrasi terpasang di perangkat Kautsar, file itu IMMUTABLE.** Perubahan skema = migrasi baru.
- **Settings**: tabel `settings` (key/value teks).
- State sesi untuk resume: `sessions.state_json`, diperbarui setiap jawaban dan saat `onPause`.

## 7. Pipeline konten (`cargo xtask build-content`)

Input: `content-src/` (diunduh manual atau oleh xtask dari rilis resmi sumber; **dilarang scraping**). `content-src/SOURCES.md` mencatat: nama, URL, versi/tanggal, lisensi, hash file.

Langkah:
1. Baca OpenJLPT (N5/N4 sesuai Q-07) + `seed/kana.json`.
2. Normalisasi → skema `content.json` (SPEC §6.1). Hitung `guid` sesuai SPEC §6.1.
3. Validasi (gagal build jika pelanggaran): `guid` unik, field wajib terisi, tidak ada kartu tanpa arti, tidak ada duplikat `(term, reading)` dalam kind yang sama, kana = tepat 208.
4. Tulis `crates/app/assets/content.json` dan `content.report.md` (jumlah per kind/level, anomali, versi sumber).
5. Deterministik: input sama → output byte-identik (urutkan kartu secara stabil).

Jika F-16 disetujui, tambahkan langkah opsional sebelum langkah 2: `cargo xtask import-anki-csv` membaca CSV Anki dan menulis sumber perantara di `content-src/`. Aturan parsing dan validasi ada di `CSV-IMPORT.md`. Jangan mengimpor arti Indonesia tanpa keputusan Q-10.

Sandbox tanpa internet: berhenti dan minta Kautsar menaruh file sumber (AGENTS.md §3.5).

## 7a. Desain dan prototipe

Sumber visual ada di `docs/DESIGN.md`. Berkas FigCraft dibuat ulang dengan skrip Node tanpa dependency:

```bash
node design/build-figcraft.js
figcraft-cli run "$TEMP/kotodama-figcraft-script.json"
figcraft-cli export design/kotodama.figcraft --page Screens -o design/exports/screens --format png --scale 2
```

FigCraft adalah alat desain, bukan dependency runtime. Jangan menambah `package.json` hanya untuk skrip ini.

## 8. Build dan perintah

```bash
# prasyarat: rustup target add wasm32-unknown-unknown; cargo install trunk; Node 20+; Android Studio; JDK sesuai syarat Capacitor
cargo test -p core                                   # logika murni
cargo xtask build-content                            # (M2+)
npx esbuild glue/index.js --bundle --format=iife --outfile=crates/app/assets/glue.js
(cd crates/app && trunk serve)                       # dev web
(cd crates/app && trunk build --release)             # output ke dist/
npx cap sync android
npx cap open android                                 # run di perangkat asli
```

`capacitor.config.ts`: `appId: 'com.kotodama.app'`, `appName: 'Kotodama'`, `webDir: 'crates/app/dist'`. Pastikan path `dist` hasil Trunk sama dengan `webDir` `[UNVERIFIED → M0]`.

Profil release Rust (ukuran): `opt-level = "z"`, `lto = true`, `codegen-units = 1`, `panic = "abort"`; optimasi `wasm-opt` lewat Trunk (opsi persis: baca dokumentasi Trunk) `[UNVERIFIED]`.

## 9. Aturan performa (webview Android)

Risiko `[VERIFIED]`: webview Android bisa lebih lambat dari browser; ada laporan jank animasi di banyak perangkat; webview lama dan CSS mahal (`backdrop-filter`, `box-shadow` besar) bikin patah-patah; renderer bisa dimatikan saat memori ketat.

Aturan:
1. Animasi hanya `transform` dan `opacity`. Tanpa `backdrop-filter`, tanpa `box-shadow` besar, tanpa `filter` di konten yang di-scroll.
2. Daftar > 100 item wajib dipaginasi atau di-virtualisasi.
3. Simpan state sesi di DB **setiap jawaban** (renderer bisa dimatikan).
4. Tidak ada listener yang bocor: setiap `addListener` punya cleanup.
5. Tidak mengirim payload besar lewat jembatan native (content.json dimuat sebagai aset statis, bukan lewat plugin).
6. Ukur di HP paling lemah milik Kautsar: `adb shell dumpsys gfxinfo com.kotodama.app` (persen frame jank), cold start, memori puncak.

Anggaran ukuran (TARGET, diukur lalu dicatat di `docs/VERIFIED.md`):
- APK release tanpa aset media: < 10 MB.
- `.wasm` setelah optimasi: ukur di M0, tetapkan batas sesudahnya (jangan mengarang angka).
- Aktifkan R8: `minifyEnabled true` dan `shrinkResources true` di blok `release` pada `android/app/build.gradle` (template default mengirim tanpa minify `[VERIFIED]`).
- Uji APK release (bukan debug); bug R8/plugin sering hanya muncul di release `[VERIFIED]`.
- Waspadai plugin native yang membawa banyak ABI/model (satu proyek melonjak 5,1 → 27,7 MB karena satu plugin).

## 10. Rilis, versi, signing

- Versi: SemVer; `versionCode = minor*1000 + patch` (D-013). Naikkan versi untuk setiap build yang dikirim ke Kautsar.
- Keystore dan password di luar repo; password dibaca dari file/env di luar repo (D-014). Jangan pernah mencetak password ke log.
- AAB untuk toko; APK untuk instal langsung.
- Verifikasi sebelum dikirim: tanda tangan valid, `versionName/versionCode` benar, bukan debuggable, ukuran sesuai, SHA-256 dicatat.
- Perangkat: instal sebagai update di atas versi sebelumnya (jangan uninstall; data lokal hilang).

## 11. Strategi pengujian

1. `core`: unit test + **golden test** SRS dan penyusunan sesi (seed tetap → keluaran tetap). Tes round-trip backup. Tes distraktor (tidak ada duplikat, kasus ji/zu).
2. `xtask`: tes validasi invarian konten; tes determinisme build.
3. Manual di perangkat: daftar di `ROADMAP.md` per checkpoint.
4. Tidak ada klaim "berfungsi" tanpa bukti sesuai checkpoint.

## 12. Gaya kode

`cargo fmt`, `cargo clippy -- -D warnings`. Nama identifier dan komentar bahasa Inggris. String UI hanya di `i18n.rs`. Error ditangani eksplisit; UI menampilkan pesan Indonesia yang bisa ditindaklanjuti, bukan stack trace.

## 13. Kebijakan dependency

Sebelum menambah dependency: (1) cek apakah standar library/dependency yang ada cukup; (2) cek lisensi kompatibel; (3) ukur dampak ukuran `.wasm`/APK; (4) catat di `DECISIONS.md` §4. Crate di `core` dibatasi: `serde`, `serde_json`, (opsional) `thiserror`. Penambahan lain butuh persetujuan Kautsar.
