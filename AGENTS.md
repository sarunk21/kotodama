# Kotodama (`ことだま`) — Aturan Wajib & Panduan AI Agent

Proyek: **Kotodama** (`言霊`), aplikasi drill **kana, kanji, kotoba, & partikel N5** untuk satu pengguna (Kautsar). Offline-first. Target: Android (Capacitor 8) + PWA.
Dokumen ini mengikat semua AI agent yang mengerjakan repo ini.

---

## 1. Gerbang Tes Internal & Checklist QA (Wajib)
- Setelah setiap perubahan fitur, perbaikan bug, atau rilis baru selesai di-build dan lulus tes otomatis, **JANGAN** langsung `git commit`, `git tag`, atau `git push` sebelum pengguna menyelesaikan tes internal di perangkat dan memberi persetujuan eksplisit (mis. `"LULUS"` atau perintah push langsung).
- Setiap kali menyelesaikan perubahan apa pun, **selalu sertakan Checklist Tes Internal yang ringkas dan spesifik** berisi langkah konkret apa saja yang harus diuji pengguna di perangkat (alur UI yang berubah, edge case, serta pengecekan kompatibilitas data/backup).

## 2. Sinkronisasi Desain FigCraft 1:1 dengan Aplikasi Asli
- Setiap kali memperbarui `design/build-figcraft.js`, `design/kotodama.figcraft`, hasil export PNG (`design/exports/`), atau `design/prototype/index.html`, jangan hanya mengganti token warna.
- Wajib audit langsung terhadap `crates/app/src/main.rs` dan `crates/app/src/i18n.rs` agar seluruh layar, kicker, label, versi, tombol, dan fitur cocok **1:1** dengan aplikasi yang berjalan.
- Setelah re-export PNG, wajib inspeksi visual file PNG hasilnya sebelum melaporkan selesai.

---

## 3. Hierarki Sumber Kebenaran & Anti-Halusinasi
Urutan baca wajib sebelum menulis kode atau merombak arsitektur:
1. Instruksi terbaru dari Kautsar + `AGENTS.md` (ini)
2. `docs/DECISIONS.md` — keputusan final (D-001..D-032), dependency log, pertanyaan yang sudah dikunci
3. `docs/SPEC.md` — **APA** yang dibangun (fitur, model data, skema SQLite, SRS, tipe soal)
4. `docs/ARCHITECTURE.md` — **BAGAIMANA** dibangun (arsitektur crate, native Java `CommuteAudioService`, kontrak `window.kd.*`, pipeline konten)
5. `docs/DESIGN.md` — bahasa visual **Indigo Ink**, token warna, safe area, 14 layar FigCraft
6. `docs/ROADMAP.md` & `docs/VERIFIED.md` — status milestone & bukti terverifikasi

Aturan anti-halusinasi:
- **Jangan mengarang** nama API, nama method plugin, versi crate/paket, field data, atau isi lisensi. Verifikasi di kode sumber / dokumentasi resmi dan catat fakta penting di `docs/VERIFIED.md`.
- **Jangan mengarang atau menyalin data belajar berhak cipta.** Arti, bacaan, kalimat, komponen, dan mnemonik harus berasal dari sumber berlisensi di `docs/SOURCES.md` (`OpenJLPT`/`EDRDG` CC BY-SA 4.0, `Tatoeba` CC BY 2.0 FR), ditulis asli Bahasa Indonesia milik proyek, atau atas permintaan eksplisit pengguna via AI BYOK. Dilarang menyalin mnemonik Heisig/WaniKani/KanjiDamage/Koohii atau melakukan scraping.
- **Jangan klaim selesai tanpa bukti.** Sebutkan hanya hasil perintah, tes (`cargo test`, `cargo clippy`, `figcraft-cli`), dan file yang benar-benar diverifikasi pada sesi ini.

---

## 4. Invarian Teknis Inti (`v0.9.1+`)
- **`crates/core` murni Rust:** tanpa `web-sys`, `js-sys`, `wasm-bindgen`, jam sistem, atau RNG global. Waktu (`now_ms`, `tz_offset_minutes`) dan `seed` dikirim sebagai parameter.
- **Kontrak Native (`window.kd.*`):** UI Rust di `crates/app` memanggil native Android hanya melalui `crates/app/src/platform/mod.rs` → `glue/index.js` (`kd.db`, `kd.files`, `kd.tts`, `kd.app`, `kd.ai`, `kd.notif`, `kd.commute`), yang pada Mode Motor terhubung ke `CommuteAudioPlugin.java` & `CommuteAudioService.java`.
- **Event-log & Imutabilitas:**
  - Progres belajar diturunkan dari event log `reviews` (termasuk `srs_counted = 0` untuk latihan bebas / ulang salah).
  - **IMMUTABLE:** format `guid` kartu, file migrasi SQLite yang sudah terpasang (`migrations/001_init.sql`, `migrations/002_custom_cards.sql`), dan kompatibilitas mundur Backup JSON (`#[serde(default)]` pada field baru). Perubahan skema SQLite wajib memakai file migrasi baru.
- **Kualitas & Bahasa UI:**
  - Teks antarmuka berbahasa Indonesia dan terpusat di `crates/app/src/i18n.rs`. Kode, komentar, dan identifier memakai bahasa Inggris.
  - Dilarang `unwrap()` / `expect()` di jalur runtime UI WASM (`crates/app`).
  - Wajib lolos `cargo fmt --check`, `cargo test --workspace`, dan `cargo clippy` (`-D warnings`) untuk host maupun `wasm32-unknown-unknown`.
- **Kebersihan Git & Rahasia:**
  - Dilarang commit/stage: `docs/NTJ_N5_anki_id.csv`, `kradfile-u.txt`, `*.apk`, `*.aab`, `*.keystore`, `target/`, `node_modules/`, `android/app/src/main/assets/public`, serta API key pribadi (`DeepSeek` key hanya disimpan lokal di tabel `settings` dan dikecualikan dari Backup JSON).

---

## 5. Peta Skills Development Kotodama

| Kategori Tugas | Skill yang Dipakai | Lokasi |
| :--- | :--- | :--- |
| **Build, Sign & Rilis APK Android** | `kotodama-apk-release` | `.agents/skills/kotodama-apk-release/SKILL.md` |
| **Sync FigCraft 1:1, Export PNG & Prototype** | `kotodama-figcraft-sync` | `.agents/skills/kotodama-figcraft-sync/SKILL.md` |
| **Pipeline Konten, Seed & `content.json`** | `kotodama-content-pipeline` | `.agents/skills/kotodama-content-pipeline/SKILL.md` |
| **Diskusi Desain & Arsitektur** | `grill-me`, `domain-modeling`, `doc-coauthoring`, `handoff` | `~/.agents/skills/` |
| **Implementasi, TDD & Debugging** | `implement`, `tdd`, `diagnosing-bugs`, `code-review`, `ponytail*` | `~/.agents/skills/` & `~/.gemini/config/skills/` |
| **UI/UX & Design System** | `design`, `design-system`, `frontend-design`, `ui-styling`, `ui-ux-pro-max`, `prototype`, `webapp-testing` | `~/.agents/skills/` |
| **Desain SRS & Pembelajaran** | `duo-memory-and-decay`, `duo-difficulty-calibration`, `duo-streak-mechanics`, `duo-mobile-engineering`, `cognitive-load-analyser` | `~/.gemini/config/skills/` |
| **Proyek Full-Stack Cloud Lain** | `vercel-plugin/*`, `supabase/*` | `~/.gemini/config/plugins/` |
