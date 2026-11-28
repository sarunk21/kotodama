# DECISIONS.md — Keputusan final, penolakan, pertanyaan terbuka

Status keputusan: **FINAL** kecuali Kautsar mengubahnya. AI agent dilarang mengubah keputusan di sini; hanya boleh mengusulkan.

## 1. Keputusan final (ADR ringkas)

| ID | Keputusan | Alasan |
|---|---|---|
| D-001 | Nama aplikasi **Kotodama** (言霊). Package ID usulan `com.kotodama.app`. | Dipilih Kautsar 25 Nov 2026. Catatan: nama dipakai produk lain ("Kotodama Quest" RPG belajar Jepang, add-on Anki, beberapa app Android). Keunikan package ID dipastikan saat publish. Judul listing disarankan "Kotodama — Belajar Bahasa Jepang". |
| D-002 | **Rebuild dari nol.** Repo baru `kotodama`. Repo lama "Kotoba Quiz" tidak disentuh dan tidak dijadikan basis kode. | Kautsar ingin bersih; warisan (migrasi immutable lama, tabel `card_assets`, crate `scraper`) tidak dibawa. |
| D-003 | **Stack: Rust (Leptos CSR → WASM) + Capacitor (Android) + PWA (web).** Build web dengan Trunk. | Lihat §2. Kautsar ingin codebase Rust. Capacitor = jalur Android paling rendah risiko (plugin SQLite & TTS tersedia, APK kecil). |
| D-004 | Kotodama **terpisah dari Irodori**. Fokus: drill kotoba, kana, kanji. | Keputusan Kautsar. Tidak ada impor konten Irodori kecuali diminta. |
| D-005 | Progres belajar disimpan sebagai **event log** (`reviews`). Stage/due/mastery/streak DITURUNKAN. | Algoritma bisa diganti tanpa migrasi data; mudah dites. |
| D-006 | **Konten (read-only) dipisah dari data pengguna.** Konten = `content.json` di-bundle; pengguna = SQLite lokal. | Update konten tidak bisa menimpa progres. |
| D-007 | SRS = **interval sederhana** (1/3/7/14/30 hari), bukan FSRS. | Cukup untuk 1 pengguna, mudah dites. FSRS = Backlog. |
| D-008 | **Tanpa AI generatif di dalam app** (tidak ada generate gambar, tidak ada DeepSeek/LLM saat runtime). | Prinsip offline-first dan tanpa biaya/kunci API. Bacaan AI = Backlog. |
| D-009 | **Tanpa terjemahan mesin** dan **tanpa menyalin mnemonik** karya pihak lain. Mnemonik = original Indonesia, status `draft` sampai dikurasi Kautsar. | Kualitas + lisensi. |
| D-010 | Tanpa ilustrasi/foto di MVP. | Mengurangi ukuran dan lisensi. Backlog B-05. |
| D-011 | Persistensi web (PWA) ditunda ke **M5**. Sebelum itu build web hanya untuk pengembangan (store in-memory, TIDAK persisten). | Android adalah target harian; hindari kompleksitas SQLite-WASM/IndexedDB lebih awal. |
| D-012 | Label JLPT = **label tampil**, bukan otoritas. Simpan `jlpt_source` dan `jlpt_display` terpisah. JLPT resmi tidak menerbitkan daftar kosakata/kanji. | Daftar komunitas berbeda-beda antar sumber. |
| D-013 | Versi Android: `versionCode = minor*1000 + patch` (0.2.3 → 2003). Setiap build yang dikirim ke Kautsar menaikkan versi. | Aturan lama yang tetap berlaku. |
| D-014 | Rahasia (keystore, password, API key) tidak pernah di repo/chat/log. | Keamanan. |
| D-015 | `guid` kartu **IMMUTABLE** setelah ada progres pengguna. Format di SPEC §6.1. | Penghubung tunggal antara konten dan progres. |
| D-016 | Frekuensi kanji dari KANJIDIC **tidak dipakai**. | Lisensi frekuensi KANJIDIC melarang pemakaian komersial tanpa izin penulisnya; hindari risiko. |
| D-017 | **Drill Kanji dalam Konteks Kotoba (M2/F-07):** `kanji_to_reading` terisolasi diganti `kanji_in_word_reading` (kanji disorot dalam kata utuh → pilih bacaan utuh; fallback jika `related_kotoba` kosong); setiap kanji ditautkan deterministik ke maks. 3 `related_kotoba` (prioritas level sama & sumber NTJ); mode `Campur` memakai *Smart Pairing* lembut (1–2 kotoba terkait di antrean baru berikutnya, tanpa gating keras ala WaniKani). | Lebih cepat hafal bacaan & arti kanji secara nyata, menghindari bacaan kanji terisolasi yang ambigu/jukujikun, tanpa menambah friksi unlock. |
| D-018 | **Urutan Kanji Sinkron Kartu Fisik + Tandai Sudah Hafal (M2):** urutan default kartu baru Kanji mengikuti indeks tematik kartu fisik N5 (1–108) & N4 (109–310) di `content-src/seed/kanji-deck-order.json`; di Detail Kartu tersedia aksi **"Tandai Sudah Hafal"** (mencatat event log lompat ke Stage 3, tetap mematuhi `D-005`). | Selaras dengan belajar kartu fisik Kautsar tanpa mengulang kanji yang sudah hafal. |
| D-019 | **Mode "Ingat Dulu / Tutup Opsi" (`recall_first`, default `false`):** pengaturan opsional di mana kartu Drill tampil polos dulu, ketuk sekali baru 4 opsi muncul. | Mengubah pilihan ganda pasif menjadi *active recall* sejati tanpa mengorbankan kecepatan satu tangan. |
| D-020 | **Kartu Lemah / Sering Salah (Leech):** diturunkan otomatis di `crates/core` dari event log `reviews` (mis. ≥ 2 kesalahan pada 3 review terakhir) tanpa migrasi DB baru; tersedia sebagai filter di Telusuri & opsi latihan fokus. | Mengatasi ~10% kartu yang paling sering salah secara terarah. |
| D-021 | **Distraktor Cerdas Kanji (M2):** pemilihan distraktor kanji mengutamakan kanji mirip bentuk/kelompok tematik yang sama (mis. `右/左`, `売/買`, `待/持`, `開/閉`, `休/体`) secara deterministik. | Melatih pembedaan visual kanji secara nyata (*variation theory*) dibanding distraktor acak semata. |

## 2. Dasar keputusan D-003 (ringkas, agar agent tidak membuka ulang debat)

Ditolak dan alasannya:

- **Tauri v2 (Android):** pengalaman Kautsar sendiri bermasalah (cdylib link GNU, symlink `.so`, signing); satu contoh proyek mengukur APK debug Tauri ~119 MB karena binary Rust mobile vs APK Capacitor ~3,5 MB pada proyek yang sama. Penilaian komunitas: mobile Tauri lebih muda dari Capacitor.
- **Dioxus (web+mobile):** renderer mobile-nya juga webview (renderer native masih eksperimental) → tidak lebih cepat dari Capacitor; mobile berstatus Tier 2; plugin TTS/SQLite harus ditulis sendiri via JNI.
- **Leptos tanpa wrapper:** Leptos mendukung mobile lewat wrapper webview (Capacitor/Tauri/Cordova) atau PWA — artinya jalur Capacitor memang jalur yang didukung.
- **SQLite-WASM untuk web:** wrapper Rust-nya masih versi 0.1.x dan butuh Web Workers, OPFS, header COOP/COEP → ditunda ke M5.
- **FSRS:** over-engineering untuk MVP.

Risiko yang diterima (dan cara mengujinya di M0):

- Leptos CSR + Capacitor belum terbukti end-to-end untuk proyek ini `[UNVERIFIED]`.
- Webview Android bisa lebih lambat dari browser dan bervariasi antar perangkat → aturan performa di ARCHITECTURE §9.
- Template Capacitor mengirim release tanpa minify secara default → wajib mengaktifkan R8 + shrinkResources.

**Fallback (hanya dengan persetujuan Kautsar):** UI TypeScript (React) di atas Capacitor + plugin yang sama; logika `core` dipertahankan sebagai WASM atau ditulis ulang. Agent dilarang mengaktifkan fallback sendiri.

## 3. Ditolak / di luar scope (jangan dibangun)

- Generate ilustrasi AI, bacaan AI saat runtime, chat AI.
- Akun pengguna, sinkronisasi cloud, backend server.
- Scraping konten belajar (melanggar ToS sumber).
- Terjemahan Indonesia hasil mesin untuk kalimat contoh.
- Re-tag massal label JLPT.
- Kunci API di dalam repo.
- Tauri, Dioxus, Electron.

## 4. Dependency Log (agent wajib menambah baris di sini)

| Tanggal | Dependency | Dipakai di | Alasan | Lisensi | Dampak ukuran |
|---|---|---|---|---|---|
| 2026-11-27 | `leptos 0.8.23` (csr) + `wasm-bindgen 0.2.130` + `wasm-bindgen-futures 0.4.80` + `js-sys 0.3.107` + `serde 1.0.229` + `serde_json 1.0.154` + `console_error_panic_hook 0.1.7` | `crates/app` | UI Leptos CSR + binding async ke `window.kd` + serialisasi | MIT / Apache-2.0 | Total `.wasm` release M0: 166.416 byte |
| 2026-11-27 | `@capacitor/core 8.6.3`, `@capacitor/cli 8.6.3`, `@capacitor/android 8.6.3`, `@capacitor/app 8.1.2`, `@capacitor-community/sqlite 8.1.1`, `@capacitor-community/text-to-speech 8.0.2`, `esbuild 0.28.2` | `glue/`, `android/` | Shell Android + SQLite lokal + TTS Jepang + bundler glue | MIT | `glue.js` minified: 23.078 byte; APK M0: 8,58 MB |
| 2026-11-28 | `@capacitor/filesystem 8.1.6`, `@capacitor/share 8.0.3` | `glue/`, `android/` | Ekspor/berbagi berkas backup JSON lokal (F-04) | MIT | Tambahan minimal (~2 KB di glue.js) |

## 5. Pertanyaan terbuka & status keputusan (OWNER: Kautsar)

Keputusan yang sudah dikunci Kautsar pada 27 Nov 2026 (sesi `/grill-me`):

| ID | Pertanyaan | Status & Keputusan |
|---|---|---|
| Q-01 | Bahasa arti kartu | **TERKUNCI (Diperbarui 28 Nov 2026):** Semua 307 Kanji & 1.304 Kotoba OpenJLPT memiliki arti Bahasa Indonesia kurasi offline di `content-src/seed/id-meanings.json` (digabung ke `meaning_id` saat `xtask build-content`, `meaning_en` tetap disimpan sebagai cadangan); kartu CSV NTJ memakai arti Indonesia bertanda sumber `NTJ`. |
| Q-02 | Font Jepang | **TERKUNCI:** Font sistem (tanpa bundel font agar APK tetap ringan). |
| Q-03 | Kartu baru per hari (default) | **TERKUNCI:** 10 kartu baru/hari (`session_size` default 20 soal). |
| Q-04 | Apakah 79 mnemonik draf N5 dari repo lama dibawa di M3? | **TERKUNCI (M3, 28 Nov 2026):** Tidak dibawa; M3 mulai bersih dengan fitur "Cerita Saya" (mnemonik pribadi maks. 280 karakter di SQLite `user_notes` + Backup JSON). |
| Q-05 | Sumber kotoba | **TERKUNCI:** OpenJLPT + tambahan CSV NTJ pribadi (tanpa JMdict langsung). |
| Q-06 | Ikon aplikasi/launcher | **TERKUNCI:** `あ` krem `#FAF8F4` di atas vermilion lembut `#AE3B20` (dengan Android adaptive safe zone 66%). |
| Q-07 | Cakupan level MVP | **TERKUNCI:** N5 + N4. |
| Q-08 | Mode web (PWA) persisten | **TERKUNCI:** M5 (D-011). |
| Q-09 | Lisensi berkas `docs/NTJ_N5_anki_id.csv` & distribusi | **TERKUNCI:** Pemakaian pribadi saja; jangan dipublikasikan sebelum lisensi terverifikasi. |
| Q-10 | Arti Indonesia dari CSV NTJ | **TERKUNCI:** Dipakai sebagai `meaning_id` dengan penanda sumber `NTJ` (Opsi C di `CSV-IMPORT.md` §9). |
| Q-11 | Jalur impor CSV | **TERKUNCI (Diperbarui 28 Nov 2026):** Impor CSV Anki (`.csv`) + Ekspor Kartu CSV langsung di dalam aplikasi mulai `v0.2.1` (migrasi `002_custom_cards.sql`), terpisah dari Backup Progres JSON (`F-04`). |
| Q-12 | Posisi CSV NTJ terhadap OpenJLPT | **TERKUNCI:** Tambahan di samping OpenJLPT, ditandai sumber `NTJ`. |
| Q-13 | Tambah `source_ref` dan `source_name` ke skema kartu? | **TERKUNCI:** Ya, diizinkan untuk kartu impor CSV pribadi. |
| D-022 | Generator kartu AI kontekstual per bab (DeepSeek API, opsional pasca-M2) | **TERKUNCI (28 Nov 2026):** Fitur opt-in pasca-M2 memakai DeepSeek API key milik Kautsar sendiri (disimpan lokal di `settings`, tidak pernah masuk repo). Hanya dipanggil saat tombol Generate ditekan ketika online; kartu hasil generate langsung disimpan ke `custom_cards` SQLite agar drill tetap 100% offline. |
