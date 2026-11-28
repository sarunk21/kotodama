# CHECKPOINT-M0.md — Bukti Gerbang M0 (Spike Stack)

Status: **SEMUA CHECKPOINT TERBUKTI DI PERANGKAT ASLI — MENUNGGU KONFIRMASI "LULUS M0" DARI KAUTSAR**

## Perangkat & Versi Alat Terverifikasi
- Perangkat uji: Android `2407FPN8EG` (`rothko_global`, serial `UCEE7HCYK7GQ4TJZ`)
- Versi build uji: `0.1.1` (`versionCode 1001`, 8,58 MB) → `0.1.2` (`versionCode 1002`, perbaikan center ikon `Q-06`)
- Rust / Cargo: `1.100.0` (`wasm32-unknown-unknown`), Trunk `0.22.2`
- Leptos: `0.8.23` (`csr`), `wasm-bindgen 0.2.130`
- Node / npm: `v26.13.1` / `12.0.2`, `esbuild 0.28.2`
- Capacitor: `8.6.3`, `@capacitor-community/sqlite 8.1.1`, `@capacitor-community/text-to-speech 8.0.2`, `@capacitor/app 8.1.2`
- JDK: Microsoft OpenJDK `21.0.13.1`, Gradle `8.14.3`

## Daftar Checkpoint M0

| CP | Kriteria | Status | Bukti |
|---|---|---|---|
| CP0.1 | App Leptos tampil di HP asli lewat Capacitor | **LULUS** | Terpasang & berjalan di `2407FPN8EG` (`adb install -r` sukses, tombol reaktif WASM berfungsi) |
| CP0.2 | TTS Jepang bunyi (atau terbukti tidak ada suara Jepang di HP) | **LULUS** | Diuji langsung oleh Kautsar di HP asli (`ja-JP` aktif + `TTS_SERVICE` di `AndroidManifest.xml`) |
| CP0.3 | Data SQLite bertahan setelah app ditutup total | **LULUS** | Diuji di `v0.1.1` setelah perbaikan `CapacitorSQLite.createConnection` + `isDBOpen` + `open`; data tetap ada setelah kill app |
| CP0.4 | `<ruby>` tampil benar | **LULUS** | Diuji di HP asli (`学生`, `留学生`, `ねこ先生`) |
| CP0.5 | 50 item + animasi tanpa jank terasa; persen jank terukur | **LULUS** | `adb shell dumpsys gfxinfo com.kotodama.app`: **1068 frame, Janky frames 14 (1,31%)**, p50 `7ms`, p90 `10ms`, p95 `12ms`, GPU p99 `7ms` |
| CP0.6 | State sesi selamat setelah kill | **LULUS** | Counter & timestamp otomatis dimuat kembali dari SQLite setelah kill total |
| CP0.7 | Release APK ter-minify terpasang & jalan; ukuran < 10 MB | **LULUS** | `app-release-0.1.1.apk`: **8.997.867 byte (8,58 MB < 10 MB)**; `.wasm`: **166.416 byte (~162,5 KB)** |
| CP0.8 | `docs/VERIFIED.md` terisi semua `[UNVERIFIED → M0]` | **LULUS** | Semua fakta stack, versi, ukuran, dan hasil perangkat tercatat di `docs/VERIFIED.md` |

## Masalah yang Ditemukan & Diselesaikan di M0
1. Capacitor v8 mewajibkan **JDK 21** → pasang Microsoft OpenJDK 21.
2. R8 `minifyReleaseWithR8` membutuhkan 6 aturan `-dontwarn` anotasi compile-only Google Tink (`android/app/proguard-rules.pro`).
3. Raw `CapacitorSQLite` v8 tidak memiliki method `isConnection` (hanya ada di wrapper `SQLiteConnection`) → diperbaiki ke `createConnection` + `isDBOpen` + `open` di `glue/index.js`.
4. `versionCode` disesuaikan ke aturan `D-013` (`0.1.1` = `1001`, `0.1.2` = `1002`), dan ikon `あ` (`Q-06`) disempurnakan posisi vertikalnya agar center optis.
