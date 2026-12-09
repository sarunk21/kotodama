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
| D-022 | **Generator AI Opsional (DeepSeek BYOK):** fitur opt-in memakai API key pribadi Kautsar (disimpan lokal di `settings`, dikecualikan dari Backup JSON) via `CapacitorHttp`. | Tetap 100% offline-first untuk drill; AI hanya membantu membuat kartu, mnemonik, atau kalimat saat diminta. |
| D-023 | **Palet Final Indigo Ink (`v0.2.6`–`v0.5.0`):** migrasi dari Washi Soft / Warm Dusk ke **Indigo Terang** (`#F4F6FA`/`#2B57B8`) & **Indigo Gelap** (`#0E131D`/`#3D6EE6`) + ikon launcher `あ` putih di atas `#2B57B8`. | Kontras tinggi WCAG 2.1 AA/AAA lebih nyaman untuk sesi malam & siang hari. |
| D-024 | **Dual SRS Engine: Klasik + FSRS (`v0.6.0`):** pengguna dapat berpindah antara SRS Klasik (`1·3·7·14·30` hari) dan **FSRS DSR** (retensi 90%) kapan saja tanpa migrasi DB. | Keduanya diturunkan 100% deterministik dari event log `reviews` yang sama (`D-005`). |
| D-025 | **Active Recall Stage 2+ & Konfirmasi Keluar (`v0.6.0`):** kartu Kotoba Stage 2+ naik level ke Cloze (`【 ＿＿ 】`), tersedia mode Ketik Romaji→Hiragana IME internal + fallback 4 opsi, serta sheet konfirmasi keluar drill. | Mengurangi tebakan pasif pilihan ganda & mencegah *swipe back* tidak sengaja. |
| D-026 | **Pengingat Harian Offline 14-Hari + Smart Auto-Skip (`v0.7.0`–`v0.8.0`):** penjadwalan lokal via `@capacitor/local-notifications` yang otomatis melewati jadwal hari ini bila sudah latihan. | Menjaga kebiasaan harian tanpa server push & tanpa mengganggu saat target hari ini sudah tercapai. |
| D-027 | **Unified Subset SRS & Bulk Known (`v0.7.0`–`v0.9.1`):** 1 tombol `Latih` di Kotoba/Kana/Kanji selalu memperbarui SRS, ditambah `✓ Tandai Semua Hafal` & *Multi-Select* (`execBatch`) untuk seluruh pool bab/grup/level. | Menghilangkan duplikasi tombol "Latih SRS vs Latihan Bebas" dan mempercepat melewati materi yang sudah dikuasai. |
| D-028 | **Native Android `CommuteAudioService` / Mode Motor (`v0.9.0`):** `ForegroundService` (`mediaPlayback`) + `MediaSession` + Dual TTS `ja-JP`/`id-ID` berkecepatan independen + pemilih suara lokal + streak otomatis `>= 5` kartu. | Mengatasi limitasi WebView TTS saat layar mati dan memberi kendali *headset*/Bluetooth saat berkendara. |
| D-029 | **Furigana Pintar (*Anti-Manja*, `v0.9.0`):** default `"smart"` menyembunyikan furigana hanya pada Kanji yang sudah mencapai `MASTERED_STAGE` (tetap bisa diketuk untuk intip). | Mendorong pembacaan kanji mandiri tanpa menyulitkan kanji yang masih baru. |
| D-030 | **149 Komponen Bersuara, Kanji Confuser, & 36 Partikel N5 (`v0.9.0`):** tiap radikal punya `reading_kana` & TTS; salah pilih kanji memunculkan perbandingan 2 kolom `KANJI TERTUKAR`; tab `Partikel` memuat panduan 12 partikel + 36 soal bebas ambigu. | Memperkuat pembedaan visual kanji tertukar dan penguasaan partikel dasar N5. |
| D-031 | **307 Mnemonik WaniKani-Indo Offline & Batch AI (`v0.9.1`):** seluruh 307 kanji memiliki `mnemonic_id` 2 baris (`Visual:` + `Bacaan:`) bebas template robotik di `content.json`, ditambah Batch AI Generator (15 kartu/chunk) di Telusuri. | Memberi jembatan hafalan instan 100% offline untuk seluruh kanji N5–N4. |
| D-032 | **Navigasi Flashcard Detail & Umpan Balik Kanji Bersih (`v0.9.1`):** `‹ Sebelumnya / Berikutnya ›`, *swipe* horizontal, `✓ Hafal & Lanjut ›`, sembunyikan 4 opsi MCQ setelah menjawab, & tampilkan hingga 3 `CONTOH KOTOBA` tap-to-speak. | Mempercepat penelusuran kartu satu per satu dalam bab/level & membersihkan layar umpan balik. |
| D-033 | **Beranda Satu-CTA + Tab Progres (`v0.10.0`, rencana di `docs/PLAN-v0.10.0.md`):** bottom nav 4 tab (Beranda · Telusuri · Progres · Pengaturan); Beranda punya satu CTA (Lanjutkan sesi / Mulai latihan), pemilih mode di atas CTA dan hanya mengatur sesi baru; tombol cepat `Kilat 5 soal` = sesi SRS biasa `session_size = 5`; tab Progres (heatmap 16 minggu, perkiraan jatuh tempo 7 hari, hafal per jenis, retensi 30 hari, kartu lemah) diturunkan dari `reviews` tanpa migrasi; heatmap & streak menghitung semua event latihan (termasuk `srs_counted = 0` dan `shadowing`) kecuali `mark_known`/`unmark_known`/`reset_due` (memperbaiki `compute_streak`); label target 90% hanya di mode FSRS; teks "tertukar dengan X" hanya dari daftar pasangan mirip statis (D-021); `main.rs` tidak dipecah total, hanya bottom nav & layar Progres yang diekstrak. | Disetujui Kautsar 05 Des 2026. Beranda lama punya 7 blok & 2 CTA yang bersaing; data progres sudah ada di event log tetapi tidak terlihat; streak lama bertentangan dengan SPEC §7. |
| D-034 | **Perbaikan kecil web-audit + font sistem (`v0.10.0`):** hapus teks internal di Pengaturan ("(F-13)", "M3", "docs/ISSUES.md"), N5 di atas N4, pemisah ribuan, label Anti-Manja hanya bila ada furigana tersembunyi; aplikasi & FigCraft memakai font sistem (Inter tidak dibundel). | Disetujui Kautsar 05 Des 2026. Temuan pemeriksaan `trunk serve`; Inter di desain tidak pernah tampil di HP, sehingga desain ≠ aplikasi. |
| D-035 | **Tertukar dengan & kartu di backup (`v0.10.0`):** kanji yang terakhir salah dipilih disimpan per kartu di tabel `settings` (kunci `confused:<guid>`), tanpa migrasi SQLite; Progres menampilkannya di daftar kartu lemah. Backup JSON mendapat field `custom_cards` (`#[serde(default)]`); impor hanya menambah kartu yang belum ada. Merevisi K-7. | Riwayat lama tidak menyimpan pilihan yang salah, jadi data terkumpul mulai versi ini. `custom_cards` sudah dijanjikan SPEC tetapi belum diekspor. |
| D-036 | **Backup otomatis (`v0.11.1`):** mingguan, dipicu saat layar Ringkasan, ditulis ke `Dokumen/Kotodama` lewat `Directory.Documents`, simpan 3 berkas. Izin penyimpanan hanya dideklarasikan untuk Android ≤10 (`requestLegacyExternalStorage`). Dipilih Kautsar. | Folder Dokumen tetap ada setelah uninstall. Berkas berisi riwayat dan catatan, tanpa API key. Di Android 11+, pemasangan ulang tidak bisa merotasi berkas milik pemasangan lama. |
| D-037 | **Paket pribadi (`v0.11.3`):** deck NTJ milik orang lain, jadi tidak ditanam. Pengguna memuatnya sendiri di HP (migrasi `003_private_pack.sql`); dikecualikan dari Backup JSON; `NTJ_*_anki_id.csv` di-gitignore. Terjemahan contoh bawaan yang berbahasa Inggris disembunyikan saat dimuat. Baris N1–N3 ditolak importir. | Repo dan APK publik; N1–N3 sebelumnya diam-diam dilabeli N5. Setelah pasang ulang aplikasi, berkas harus dipilih lagi. |
| D-038 | **Terjemahan contoh bawaan (`v0.11.4`):** ditulis untuk proyek ini dari kalimat Jepangnya, tanpa menyalin deck NTJ, disimpan per guid di `content-src/seed/example-id.json` (draf). Pipeline gagal bila kalimat sumber berubah. Satu kalimat vulgar diganti kalimat buatan sendiri. Menggantikan penyembunyian teks Inggris di D-037. | Gaya terjemahan disetujui Kautsar. Belum diperiksa baris per baris oleh penutur. |
| D-039 | **Cek pembaruan (`v0.11.4`):** `releases/latest` GitHub; hanya APK dari rilis repo ini yang ditawarkan; unduh lewat browser, tanpa izin pemasang di aplikasi. Aktif bawaan, bisa dimatikan, diam bila offline. | Android tidak mengizinkan pemasangan diam-diam untuk APK di luar toko. Ini permintaan jaringan kedua selain DeepSeek. Pembaruan hanya terpasang bila tanda tangan APK rilis sama. |
| D-040 | **Kata dari deck (`v0.11.6`):** kartu tambahan dibentuk saat berjalan dari `private_packs` (tidak ditulis ke `custom_cards`). Entri kana digabung dengan kata bawaan berbacaan sama hanya bila ada kata arti yang sama. Contoh buatan AI disalin dari kartu asli, bukan dari isi paket. Disetujui Kautsar. | Progres kartu hasil impor CSV yang kini tersembunyi tetap tersimpan, tetapi tidak berpindah ke kartu bawaan. Sebagian kecil ejaan kana bisa masih tampil ganda. Paket lama perlu dipilih ulang. |
| D-041 | **Batalkan jawaban & mesin konjugasi (`v0.11.7` / `v0.12.0`, draf):** (1) "Batalkan jawaban" tidak menghapus baris `reviews`; ia menambah event penanda `qtype = "void:<ts_target>"` (`srs_counted = 0`, `ts` > target, `session_id` sama). `effective_reviews` membuang penanda + event target saat data dimuat dan setelah impor; log mentah di SQLite/backup tetap append-only sehingga merge backup lama tidak menghidupkan lagi jawaban yang dibatalkan. Tanpa migrasi SQLite. (2) `crates/core/src/conjugation.rs`: konjugasi deterministik ます/て/ない/た untuk kata kerja (godan/ichidan/する/来る) dan い/な-adj; kelas kata kerja ditentukan dari bacaan + daftar pengecualian milik proyek karena `content.json` tidak punya tag kelas kata. | Belum disetujui Kautsar (menunggu `LULUS`). Kata benda する (散歩, 掃除, …) tidak dikonjugasi sebagai kata kerja. Adjektiva belum punya sumber daftar: perlu keputusan. |
| D-042 | **Tombol "Batalkan jawaban" dicabut sebelum rilis `v0.11.7`:** jawaban pertama final, karena tombol muncul setelah jawaban benar terlihat sehingga bisa dipakai memalsukan hafalan. Menggantikan bagian (1) D-041 untuk UI; `effective_reviews` (pembacaan penanda `void:`) dipertahankan agar data/backup yang sudah memuatnya tetap benar. | Diputuskan Kautsar (06 Des 2026). Salah ketuk tidak bisa dibatalkan. |
| D-043 | **Konjugasi & pola N5 (`v0.12.0`):** item SRS virtual (hanya event di `reviews`, tanpa baris kartu dan tanpa migrasi) dengan prefix guid `kotodama:conj:` / `kotodama:grammar:`; kuota baru dihitung per jenis drill memakai angka "kartu baru per hari" dan tidak mengurangi kuota kosakata; bila tidak ada yang jatuh tempo atau kuota habis, drill jalan sebagai latihan tanpa dihitung. Kelas kata diturunkan di core (lihat PLAN). Chip Telusuri "Partikel" diganti "Pola" dan menampung partikel, konjugasi, dan pola kalimat. | Dipilih agent atas instruksi "lanjut v0.12" (06 Des 2026); menunggu `LULUS`. Kartu CSV pribadi berakhiran い tidak dianggap kata sifat. |
| D-044 | **Latihan Dengar mengikuti jadwal (`v0.12.0`):** hanya kata jatuh tempo dan kata baru dalam kuota harian yang masuk SRS; sisanya ditanyakan sebagai latihan (`srs_counted = 0`, field `practice` di soal, `#[serde(default)]`). Kartu panduan partikel dirombak: tanpa kotak dalam, kalimat 22 px, partikel disorot. | Disetujui Kautsar 06 Des 2026 ("kerjakan 1-3"); menunggu `LULUS`. Mengulang Dengar sebelumnya bisa menaikkan tahap berkali-kali sehari. |
| D-045 | **"Latih" bab/grup/level mengikuti jadwal (`v0.12.0`, mengubah D-027):** tetap satu tombol; hanya kartu jatuh tempo dan kartu baru yang masuk SRS (kartu baru tetap tanpa batas kuota). Kartu yang belum jatuh tempo tetap ditanyakan, sebagai latihan (`srs_counted = 0`). | Disetujui Kautsar 06 Des 2026 ("Ya, ubah, build, pasang"). Sebelumnya mengulang tombol yang sama bisa membuat kartu hafal dalam sehari. Riwayat lama tidak diubah. |
| D-046 | **Kritik & audit UI/UX (`v0.12.x`, setelah D-045):** (1) kicker di atas judul layar dihapus dan label kecil memakai *sentence case*; (2) pengaturan `theme` menerima nilai ketiga `auto` (*Ikuti HP*) yang mengikuti `prefers-color-scheme` dan ikut berubah langsung; nilai `washi`/`dusk` lama tetap berlaku dan Backup JSON tidak berubah; (3) `ProgressStats.retention_n` (jumlah jawaban) ditambahkan sebagai nilai turunan, tidak disimpan; (4) target sentuh minimal 44 px dan status kontrol diumumkan lewat ARIA (`aria-pressed`, `role=switch` + `aria-checked`, `aria-expanded`); (5) sesi ulang memakai lencana `Ulangi`, bukan `Latihan bebas`; (6) teks Beranda memakai "N soal per sesi" / "semua muat dalam satu sesi". Tanpa migrasi SQLite. |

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
| 2026-11-29 | `@capacitor/local-notifications ^8.3.1` | `glue/`, `android/` | Pengingat harian offline 14-hari + *Smart Auto-Skip* (`D-026`) | MIT | Tambahan minimal (~3 KB di glue.js) |

## 5. Pertanyaan terbuka & status keputusan (OWNER: Kautsar)

Keputusan yang sudah dikunci Kautsar pada 27 Nov 2026 (sesi `/grill-me`):

| ID | Pertanyaan | Status & Keputusan |
|---|---|---|
| Q-01 | Bahasa arti kartu | **TERKUNCI (Diperbarui 28 Nov 2026):** Semua 307 Kanji & 1.304 Kotoba OpenJLPT memiliki arti Bahasa Indonesia kurasi offline di `content-src/seed/id-meanings.json` (digabung ke `meaning_id` saat `xtask build-content`, `meaning_en` tetap disimpan sebagai cadangan); kartu CSV NTJ memakai arti Indonesia bertanda sumber `NTJ`. |
| Q-02 | Font Jepang | **TERKUNCI:** Font sistem (tanpa bundel font agar APK tetap ringan). |
| Q-03 | Kartu baru per hari (default) | **TERKUNCI (Diperbarui `v0.9.0`):** 10 kartu baru/hari; ukuran sesi mikro default **15 soal** (`session_size`, dapat diubah 10/15/20/30). |
| Q-04 | Apakah 79 mnemonik draf N5 dari repo lama dibawa di M3? | **TERKUNCI (Diperbarui `v0.9.1`):** Tidak dibawa; M3 mulai dengan "Cerita Saya" (`user_notes`), lalu di `v0.9.1` dilengkapi **307 mnemonik kanji offline asli gaya WaniKani-Indo** (`content-src/seed/kanji-mnemonics.json`). |
| Q-05 | Sumber kotoba | **TERKUNCI:** OpenJLPT + tambahan CSV NTJ pribadi (tanpa JMdict langsung). |
| Q-06 | Ikon aplikasi/launcher | **TERKUNCI (Diperbarui `v0.2.6`):** karakter `あ` putih `#FFFFFF` di atas Indigo Ink `#2B57B8` (dengan Android adaptive safe zone 66%). |
| Q-07 | Cakupan level MVP | **TERKUNCI:** N5 + N4. |
| Q-08 | Mode web (PWA) persisten | **TERKUNCI:** M5 (D-011). |
| Q-09 | Lisensi berkas `docs/NTJ_N5_anki_id.csv` & distribusi | **TERKUNCI:** Pemakaian pribadi saja; jangan dipublikasikan sebelum lisensi terverifikasi. |
| Q-10 | Arti Indonesia dari CSV NTJ | **TERKUNCI:** Dipakai sebagai `meaning_id` dengan penanda sumber `NTJ` (Opsi C di `CSV-IMPORT.md` §9). |
| Q-11 | Jalur impor CSV | **TERKUNCI (Diperbarui 28 Nov 2026):** Impor CSV Anki (`.csv`) + Ekspor Kartu CSV langsung di dalam aplikasi mulai `v0.2.1` (migrasi `002_custom_cards.sql`), terpisah dari Backup Progres JSON (`F-04`). |
| Q-12 | Posisi CSV NTJ terhadap OpenJLPT | **TERKUNCI:** Tambahan di samping OpenJLPT, ditandai sumber `NTJ`. |
| Q-13 | Tambah `source_ref` dan `source_name` ke skema kartu? | **TERKUNCI:** Ya, diizinkan untuk kartu impor CSV pribadi. |
| D-022 | Generator kartu AI kontekstual per bab (DeepSeek API, opsional pasca-M2) | **TERKUNCI (28 Nov 2026):** Fitur opt-in pasca-M2 memakai DeepSeek API key milik Kautsar sendiri (disimpan lokal di `settings`, tidak pernah masuk repo). Hanya dipanggil saat tombol Generate ditekan ketika online; kartu hasil generate langsung disimpan ke `custom_cards` SQLite agar drill tetap 100% offline. |
