# ARCHITECTURE.md — Arsitektur & Cara Membangun Kotodama (`v0.9.1`)

Menjawab **BAGAIMANA** Kotodama dibangun. Spesifikasi fitur ada di [SPEC.md](SPEC.md); aturan desain di [DESIGN.md](DESIGN.md).

## 1. Gambaran Sistem

```
┌─────────────────────────── Android (Capacitor 8) / Browser (PWA) ───────────────────────────┐
│  WebView (Portrait-Locked)                                                                   │
│   ┌────────────────────────── WASM (Rust) ──────────────────────────┐    ┌────────────────┐  │
│   │ crates/app (Leptos 0.8 CSR) ── memakai ─► crates/core (murni)   │◄──►│ glue/index.js  │  │
│   │ UI (main.rs, i18n.rs) + platform/mod.rs (async wasm-bindgen)    │    │  (window.kd.*) │  │
│   └─────────────────────────────────────────────────────────────────┘    └───────┬────────┘  │
│                                                                                  │           │
│   content.json (read-only static asset, cache-busted ?v=...)                     ▼           │
│   ┌───────────────────────────────────────────────────────────────────────────────────────┐  │
│   │ Capacitor Plugins & Native Android Layer:                                             │  │
│   │ • @capacitor-community/sqlite (kotodama DB + migrations 001..002)                     │  │
│   │ • @capacitor-community/text-to-speech & @capacitor/local-notifications                │  │
│   │ • @capacitor/filesystem, @capacitor/share, @capacitor/app, CapacitorHttp (DeepSeek)   │  │
│   │ • Native Java: CommuteAudioPlugin.java ◄──► CommuteAudioService.java (ForegroundSvc)  │  │
│   └───────────────────────────────────────────────────────────────────────────────────────┘  │
└──────────────────────────────────────────────────────────────────────────────────────────────┘
```

---

## 2. Stack Teknologi Terverifikasi

| Komponen | Pilihan | Versi Terpasang (`package.json` / `Cargo.toml`) |
| :--- | :--- | :--- |
| Bahasa & Target | Rust + `wasm32-unknown-unknown` | `rustc 1.100.0` |
| UI Framework | Leptos CSR | `0.8.23` (`wasm-bindgen 0.2.130`) |
| Bundler Web & JS | Trunk + esbuild | `trunk 0.22.2`, `esbuild ^0.28.2` |
| Native Wrapper | Capacitor Android | `@capacitor/core ^8.6.3`, `@capacitor/android ^8.6.3`, **JDK 21** |
| Database Lokal | `@capacitor-community/sqlite` | `^8.1.1` (R8 minified) |
| TTS & Audio | `@capacitor-community/text-to-speech` + `CommuteAudioService` | `^8.0.2` + Android `TextToSpeech` & `MediaSession` |
| Notifikasi & File | `@capacitor/local-notifications`, `@capacitor/filesystem`, `@capacitor/share`, `@capacitor/app` | `^8.3.1`, `^8.1.6`, `^8.0.3`, `^8.1.2` |

---

## 3. Struktur Direktori Repo Aktual

```
kotodama/
├── AGENTS.md                        # Aturan wajib agent + peta skills
├── .agents/skills/                  # 3 workspace skills (apk-release, figcraft-sync, content-pipeline)
├── Cargo.toml                       # Workspace: crates/core, crates/app, xtask
├── crates/
│   ├── core/                        # Logika murni (tanpa DOM/WASM/jam sistem)
│   │   ├── src/
│   │   │   ├── lib.rs  card.rs  srs.rs  drill.rs  prng.rs  backup.rs
│   │   │   └── streak.rs  anki_csv.rs  furigana.rs  particles.rs  romaji_ime.rs
│   │   └── tests/golden.rs          # 22 golden tests terpadu
│   └── app/                         # Leptos CSR (WASM)
│       ├── index.html  Trunk.toml
│       ├── assets/                  # content.json (~1.05 MB) + glue.js (hasil esbuild)
│       └── src/
│           ├── main.rs              # Seluruh layar, state, handler, & inline CSS Indigo Ink
│           ├── i18n.rs              # Seluruh teks UI Bahasa Indonesia + APP_VERSION
│           └── platform/mod.rs      # Binding async wasm-bindgen ke window.kd.*
├── xtask/src/main.rs                # Generator deterministik content.json + content.report.md
├── content-src/
│   ├── openjlpt/                    # Sumber JSON OpenJLPT + LICENSE (gitignored)
│   ├── seed/                        # kana.json, id-meanings.json, kanji-deck-order.json,
│   │                                # kanji-components.json, kanji-mnemonics.json
│   └── content.report.md            # Laporan hasil build-content terakhir
├── glue/index.js                    # Implementasi window.kd.* + fallback web dev
├── migrations/                      # 001_init.sql, 002_custom_cards.sql (IMMUTABLE)
├── android/app/src/main/
│   ├── AndroidManifest.xml          # Portrait lock, FOREGROUND_SERVICE_MEDIA_PLAYBACK, TTS queries
│   └── java/com/kotodama/app/
│       ├── MainActivity.java        # Registrasi CommuteAudioPlugin
│       ├── CommuteAudioPlugin.java  # Bridge Capacitor -> CommuteAudioService + cek suara offline
│       └── CommuteAudioService.java # ForegroundService + MediaSession + Dual TTS ja-JP/id-ID
├── design/                          # build-figcraft.js, kotodama.figcraft, exports/, prototype/
├── docs/                            # SPEC, ARCHITECTURE, DESIGN, DECISIONS, ROADMAP, VERIFIED, SOURCES, BUILDING
└── package.json  capacitor.config.ts
```

---

## 4. Kontrak Glue (`window.kd.*`) — 1:1 dengan `platform/mod.rs`

Semua panggilan native dari Rust melewati `crates/app/src/platform/mod.rs` ke `window.kd.*` di `glue/index.js`:

| Namespace | Fungsi | Peran |
| :--- | :--- | :--- |
| `kd.db` | `open()`, `exec(sql, paramsJson)`, `query(sql, paramsJson)`, `execBatch(stmtsJson)` | Koneksi SQLite `kotodama`, migrasi idempoten `001..002`, & transaksi batch untuk bulk mark/AI |
| `kd.files` | `saveText(filename, text)`, `pickText()`, `pickFile(accept)` | Ekspor JSON/Share sheet Android & pemilih berkas JSON/CSV |
| `kd.tts` | `setPreferredVoiceJp(name)`, `isJapaneseAvailable()`, `speak(text)`, `speakSequence(itemsJson, pauseMs)`, `stop()` | TTS cepat di layar Drill & Detail Kartu (mendukung suara `ja-JP` pilihan user) |
| `kd.app` | `onBack(cb)`, `exitApp()`, `loadContent()` | Listener tombol Back Android (debounce 120 ms) + pemuat `./content.json?v=...` (`no-store`) |
| `kd.ai` | `chatJson(apiKey, systemPrompt, userPrompt)` | Panggilan HTTPS DeepSeek (`deepseek-chat` JSON mode) via `CapacitorHttp` bebas CORS |
| `kd.notif` | `syncSchedule(enabled, hour, minute, daysCsv, bodyText, skipToday)`, `sendTest(bodyText)` | Penjadwalan `@capacitor/local-notifications` 14 hari ke depan + *auto-skip* hari ini |
| `kd.commute` | `onState(cb)`, `start(...)`, `pause()`, `resume()`, `next()`, `prev()`, `stop()`, `updateConfig(...)`, `listVoices()`, `testVoice(...)`, `checkOfflineVoices()`, `openTtsSettings()` | Kontrol Mode Motor *hands-free*, manajemen `CommuteAudioService`, katalog suara lokal `ja-JP`/`id-ID`, & cek ketersediaan suara offline |

---

## 5. Native Android Audio Service (`CommuteAudioService.java`)

Untuk mendukung **Mode Motor** saat layar mati dan kontrol tombol *headset*/intercom Bluetooth:
1. Berjalan sebagai `ForegroundService` bertipe `mediaPlayback` dengan `MediaSessionCompat` (tombol Play/Pause/Next/Previous pada layar kunci & perangkat Bluetooth).
2. Mengelola dua instansi/jalur `android.speech.tts.TextToSpeech` dengan kecepatan terpisah: **Jepang (`0.85x–1.2x`)** dan **Indonesia (`1.0x–1.6x`)**, serta dukungan pemilihan `Voice` offline spesifik.
3. Mengatur `AudioFocusRequest` (`AUDIOFOCUS_GAIN` + *transient duck/pause*) dan mendaftarkan receiver `AudioManager.ACTION_AUDIO_BECOMING_NOISY` agar otomatis **jeda** bila earphone/Bluetooth terputus.
4. Menyinkronkan state langsung (`active`, `playing`, `index`, `total`, `completedCount`, `phase`, `currentGuid`) kembali ke UI Leptos melalui event `commuteState` → `kd.commute.onState`.

---

## 6. Pipeline Konten (`cargo run -p kotodama-xtask -- build-content`)

1. Membaca `content-src/seed/kana.json`, `kanji-deck-order.json`, `id-meanings.json`, `kanji-components.json`, `kanji-mnemonics.json`, serta JSON `content-src/openjlpt/`.
2. Menormalkan dan menautkan `related_kotoba` (maks. 3 kotoba per kanji), `components` (149/149 ber-`reading_kana`), dan `mnemonic_id` (307/307 WaniKani-Indo).
3. Memvalidasi seluruh invarian (208 kana, GUID unik, semua kanji punya mnemonik & arti Indonesia) dan menghasilkan `crates/app/assets/content.json` (`1.819` kartu, hash deterministik FNV-1a 64: `a8d8346299f764b5`) serta `content-src/content.report.md`.
4. **Wajib Cache-Buster:** setelah membangun ulang `content.json`, perbarui query `?v=...` pada `fetch('./content.json?v=...')` di `glue/index.js`.

---

## 7. Aturan Performa WebView, Build & Rilis

- Animasi CSS dibatasi hanya `transform` dan `opacity`; hindari `backdrop-filter` atau `box-shadow` berat pada daftar gulir.
- Daftar kartu besar di `Telusuri` dipaginasi per **50 kartu**.
- Rilis Android memakai R8 (`minifyEnabled true`, `shrinkResources true`) dan **JDK 21**, dengan target ukuran APK `< 10 MB` (`v0.9.1`: **9.31 MB**).
- Skema penomoran `versionCode`: `minor * 1000 + patch * 10` (mis. `v0.9.1` = `9010`).
- Panduan perintah build lengkap ada di [BUILDING.md](BUILDING.md) dan `.agents/skills/kotodama-apk-release/SKILL.md`.
