# SPEC.md — Spesifikasi produk Kotodama

Dokumen ini menjawab **APA** yang dibangun. Cara membangunnya ada di `ARCHITECTURE.md`; urutannya di `ROADMAP.md`. Label `[VERIFIED]` / `[UNVERIFIED]` sama seperti di `AGENTS.md` §3.

## 1. Ringkasan

Kotodama adalah aplikasi belajar bahasa Jepang untuk **satu pengguna** (self-learner, ~1 jam/hari) yang menargetkan JLPT N5 → N4 (N3+ nanti). Fungsinya: **drill kartu kana, kanji, dan kotoba** dengan pengulangan berjarak (SRS interval sederhana). Offline penuh, tanpa akun, tanpa server.

Platform: Android (APK/AAB via Capacitor) dan web (PWA, persisten baru di M5). Bahasa antarmuka: Indonesia.

## 2. Tujuan dan non-tujuan

Tujuan:
1. Drill harian yang cepat dan bebas gesekan di HP.
2. Progres tahan lama (tidak hilang saat app di-kill; bisa dibackup/dipulihkan).
3. Konten bersumber jelas, berlisensi, dan tertata atribusinya.
4. Ringan: APK kecil, tidak patah-patah di HP low-end.

Non-tujuan (jangan dibangun): akun, cloud sync, multi-user, AI generatif di dalam app, ilustrasi, gamifikasi berat. Daftar lengkap: `DECISIONS.md` §3 dan Backlog di §4 bawah.

## 3. Pengguna dan konteks

- Satu pengguna: Kautsar. Sesi pendek berulang (5–15 menit), satu tangan, di HP.
- Tidak ada kelas, tidak ada papan peringkat.

## 4. Daftar fitur dan fase

| ID | Fitur | Fase |
|---|---|---|
| F-01 | Drill kana (hiragana + katakana, 208 kartu) | M1 |
| F-02 | Mesin SRS interval (event-log, stage/due diturunkan) | M1 |
| F-03 | Penyimpanan progres persisten (review log) | M1 |
| F-04 | Ekspor/impor progres JSON | M1 |
| F-05 | Resume sesi drill setelah app di-kill | M1 |
| F-06 | Pipeline konten `cargo xtask build-content` → `content.json` | M2 |
| F-07 | Drill kanji (N5+N4) | M2 |
| F-08 | Drill kotoba (N5+N4) | M2 |
| F-09 | Telusuri kartu (daftar, cari, filter) | M2 |
| F-13 | Halaman About / atribusi data (versi dasar di M2, lengkap di M3) | M2 |
| F-10 | Mnemonik kanji (original Indonesia, status draft/curated) | M3 |
| F-11 | Kalimat contoh + furigana | M3 |
| F-12 | Soal listening (TTS) | M3 |
| F-14 | Hardening, ukuran, performa, rilis bertanda tangan | M4 |
| F-15 | PWA persisten + offline | M5 |
| F-16 | Impor CSV Anki (usulan; lihat `CSV-IMPORT.md`) | Belum dijadwalkan |

**MVP = akhir M2** (F-01..F-09 + F-13 dasar): bisa dipakai harian untuk kana, kanji, kotoba dengan SRS dan backup.

Backlog (DILARANG dibangun tanpa permintaan): B-01 skenario percakapan, B-02 shadowing, B-03 bacaan AI, B-04 materi partikel, B-05 ilustrasi/foto, B-06 XP, B-07 jawaban ketik, B-08 kurasi terjemahan Indonesia, B-09 FSRS, B-10 N3+.

## 5. Konten dan sumber data

Semua konten dihasilkan oleh pipeline (`ARCHITECTURE.md` §7) dari sumber di bawah. Jangan menambah sumber tanpa persetujuan Kautsar.

| Konten | Sumber | Lisensi | Catatan |
|---|---|---|---|
| Kana (208) | Tabel tulisan tangan di `content-src/seed/kana.json` | milik proyek | 208 = 104 hiragana + 104 katakana; per skrip: dasar 46 + dakuten/handakuten 25 + yoon 33. Angka diturunkan, cek saat pipeline. |
| Kosakata & kanji N5/N4 | **OpenJLPT** (kosakata + kanji N5–N1, JSON/CSV/SQLite) | CC BY-SA 4.0 `[VERIFIED sumber README]` | Dibangun dari sumber hulu; cek ulang lisensi turunan SEBELUM publish ke publik. Untuk pemakaian pribadi tidak menghalangi. |
| Data kamus (hulu OpenJLPT: JMdict/KANJIDIC2/KRADFILE) | EDRDG | CC BY-SA; pemakaian komersial diizinkan; app wajib mencantumkan atribusi dan tautan lisensi `[VERIFIED]` | Frekuensi KANJIDIC dilarang dipakai (D-016). |
| Kalimat contoh (M3) | **Tatoeba** | CC BY 2.0 FR | Atribusi + author per kalimat. |
| Komponen kanji (M3) | KRADFILE / KANJIDIC2 | CC BY-SA 4.0 (EDRDG) | Untuk komponen mnemonik. |
| Mnemonik (M3) | Original Indonesia | milik proyek | Status `draft` sampai dikurasi Kautsar. |
| Kosakata N5 dari CSV Anki (usulan F-16) | `docs/NTJ_N5_anki_id.csv` | **belum diketahui** | Jangan dipublikasikan. Pemakaian pribadi saja sampai Q-09 dijawab. Lihat `CSV-IMPORT.md`. |

Cakupan awal: **N5 + N4** (Q-07). Jumlah kartu per jenis TIDAK ditulis di sini; dicatat oleh pipeline di `content.report.md` dan `docs/VERIFIED.md` pada M2 (angka dari berbagai sumber berbeda-beda, jangan dikarang).

Aturan data:
- Label JLPT: `jlpt_source` (apa kata sumber) dan `jlpt_display` (yang ditampilkan). Default `jlpt_display = jlpt_source`. Re-tag massal dilarang.
- Arti: default Inggris dari sumber (Q-01). Kolom `meaning_id` opsional; hanya diisi manual oleh Kautsar.
- Pencocokan kalimat ke kata HARUS berdasarkan **lemma**, bukan substring (日 di 日本 bukan target 日). Maks. 3 kalimat per kata.

## 6. Model data

### 6.1 Konten (`content.json`, read-only)

```jsonc
{
  "schema_version": 1,
  "built_at": "2026-11-26T00:00:00Z",
  "sources": [{ "name": "OpenJLPT", "version": "...", "license": "CC BY-SA 4.0", "url": "..." }],
  "cards": [
    {
      "guid": "kotodama:kanji:日",
      "kind": "kanji",                // kana | kanji | kotoba
      "term": "日",
      "reading_kana": "にち",        // bacaan utama untuk ditampilkan
      "reading_romaji": "nichi",
      "meaning_en": "day; sun",
      "meaning_id": null,
      "jlpt_source": "N5",
      "jlpt_display": "N5",
      "deck_order": 27,               // opsional: urutan indeks kartu fisik (1..310) untuk kanji (D-018)
      "tags": [],
      "related_kotoba": ["kotodama:kotoba:ntj:sentence:v.gakusei:id"] // khusus kind=kanji, maks. 3 GUID
    }
  ],
  "mnemonics": [],                    // M3
  "sentences": []                     // M3
}
```

Format `guid` (IMMUTABLE setelah ada progres):
- Kana: `kotodama:kana:hira:あ`, `kotodama:kana:kata:キャ`
- Kanji: `kotodama:kanji:<glyph>`
- Kotoba: `kotodama:kotoba:jmdict:<ent_seq>` jika sumber menyediakan id JMdict; jika tidak, `kotodama:kotoba:<term>:<reading_kana>` `[UNVERIFIED — cek field OpenJLPT di M2]`.

Invariant (dites di xtask): `guid` unik; setiap kartu punya `term`, `reading_kana`, dan minimal satu `meaning_*`; tidak ada guid berubah antar build untuk kartu yang sama.

Jika F-16 disetujui, kartu impor CSV memakai `guid = "kotodama:kotoba:<GUID sumber>"` dan menyimpan `source_ref` serta `source_name`. Dua field itu **belum** bagian skema final; lihat `CSV-IMPORT.md` §4 dan Q-13.

### 6.2 Progres pengguna (SQLite lokal)

```sql
-- migrations/001_init.sql  (IMMUTABLE setelah terpasang di perangkat Kautsar)
CREATE TABLE reviews (
  id           INTEGER PRIMARY KEY AUTOINCREMENT,
  card_guid    TEXT    NOT NULL,
  ts           INTEGER NOT NULL,          -- unix ms UTC
  correct      INTEGER NOT NULL CHECK (correct IN (0,1)),
  qtype        TEXT    NOT NULL,          -- lihat §8.1
  hinted       INTEGER NOT NULL DEFAULT 0,
  srs_counted  INTEGER NOT NULL DEFAULT 1,-- 1 = jawaban pertama kartu itu dalam sesi
  session_id   TEXT    NOT NULL
);
CREATE INDEX idx_reviews_card ON reviews(card_guid, ts);
CREATE INDEX idx_reviews_ts   ON reviews(ts);

CREATE TABLE sessions (
  id         TEXT PRIMARY KEY,
  started_at INTEGER NOT NULL,
  ended_at   INTEGER,
  kind       TEXT NOT NULL,               -- kana | kanji | kotoba | mixed
  state_json TEXT                         -- snapshot untuk resume (F-05), NULL jika selesai
);

CREATE TABLE settings (key TEXT PRIMARY KEY, value TEXT NOT NULL);
CREATE TABLE user_notes (card_guid TEXT PRIMARY KEY, note TEXT NOT NULL, updated_at INTEGER NOT NULL); -- M3
CREATE TABLE schema_migrations (version INTEGER PRIMARY KEY, applied_at INTEGER NOT NULL);
```

Kartu tidak punya baris di DB. Kartu = konten; progres = turunan dari `reviews`.

## 7. Algoritma SRS (deterministik, fungsi murni di `crates/core`)

Konstanta (ubah hanya lewat `DECISIONS.md`):

```
INTERVAL_DAYS = [1, 3, 7, 14, 30]   // untuk stage 1..=5
MAX_STAGE     = 5
MASTERED_STAGE = 3
```

Turunan state sebuah kartu dari event-nya (diurutkan `ts` naik, **hanya event dengan `srs_counted = 1`**):

```
stage = 0 (baru), last_ts = None
untuk setiap event:
    jika correct: stage = min(stage + 1, MAX_STAGE)
    selain itu:   stage = 1
    last_ts = event.ts
due_at  = last_ts + INTERVAL_DAYS[stage-1] * 86_400_000   (jika stage >= 1)
mastered = stage >= MASTERED_STAGE
```

Aturan:
- Kartu **baru** = tidak punya event `srs_counted=1`.
- **Due** = `now_ms >= due_at`.
- Jawaban salah dalam sesi: kartu diulang SEKALI lagi di akhir sesi; jawaban ulang dicatat dengan `srs_counted = 0` (tidak mengubah stage).
- `hinted = 1` tetap dihitung untuk SRS pada MVP (belum ada hint di MVP; kolom disiapkan untuk M3).
- **Streak** = jumlah hari lokal berturut-turut (sampai hari ini/kemarin) yang punya ≥1 event. Dihitung dari `reviews` dengan `tz_offset_minutes` dari parameter; `core` tidak membaca zona waktu sistem.
- **Kartu Lemah (Leech, D-020)** = diturunkan dari `reviews` (kartu dengan ≥2 jawaban salah pada 3 event `srs_counted=1` terakhir, atau total salah ≥3 dan belum mastered). Tidak memerlukan kolom DB baru.
- **Tandai Sudah Hafal (D-018)** = aksi manual di Detail Kartu untuk kanji/kartu yang sudah dikuasai dari kartu fisik; mencatat 1 event `qtype = "mark_known"` (`correct = 1, srs_counted = 1`) yang langsung mengangkat `stage = max(stage, MASTERED_STAGE)`.
- Semua fungsi menerima `now_ms` sebagai argumen.

Wajib ada golden test: urutan event → (stage, due_at) yang dihitung tangan, termasuk reset saat salah, batas MAX_STAGE, dan event `srs_counted=0` diabaikan.

## 8. Mesin drill

### 8.1 Jenis soal (`qtype`)

| kind | qtype | Prompt → pilihan |
|---|---|---|
| kana | `kana_to_romaji` | tampil kana → pilih romaji |
| kana | `romaji_to_kana` | tampil romaji → pilih kana |
| kanji | `kanji_to_meaning` | tampil kanji → pilih arti |
| kanji | `kanji_in_word_reading` | tampil kotoba dengan kanji target disorot + arti kata (mis. `【学】生`) → pilih bacaan utuh (`がくせい`); fallback ke `kanji_to_reading` hanya jika `related_kotoba` kosong |
| kanji | `meaning_to_kanji` | tampil arti → pilih kanji |
| kotoba | `term_to_meaning` | tampil kata → pilih arti |
| kotoba | `meaning_to_term` | tampil arti → pilih kata |
| kotoba | `term_to_reading` | hanya jika term memuat kanji → pilih bacaan |
| (M3) | `listen_to_meaning` / `listen_to_term` | TTS dibunyikan → pilih; **tidak pernah menampilkan mnemonik** |

Semua soal MVP = **pilihan ganda 4 opsi**. Jawaban ketik = Backlog B-07.

### 8.2 Distraktor (deterministik dengan seed)

- Ambil 3 distraktor dari `kind` yang sama; utamakan `jlpt_display` sama (kana: skrip dan baris yang sama; kanji: utamakan pasangan mirip bentuk / kelompok tematik `deck_order` berdekatan sesuai D-021).
- Tidak ada opsi dengan teks tampilan identik dengan jawaban benar atau dengan opsi lain.
- Kasus khusus kana: romaji `ji` dan `zu` berlaku ganda (じ/ぢ, ず/づ; ジ/ヂ, ズ/ヅ). Simpan `romaji = "ji"/"zu"` untuk keduanya. `romaji_to_kana` **mengecualikan** ぢ づ ヂ ヅ dari target dan distraktor. Untuk `kana_to_romaji`, pastikan tidak ada dua opsi bertuliskan sama.
- Acak urutan opsi dengan PRNG ber-seed (diimplementasi di `core`, bukan crate `rand`).

### 8.3 Penyusunan sesi

Input: `kind` (atau `mixed`), `now_ms`, pengaturan, seed.
1. Ambil kartu **due** (urut `due_at` terlama), maks. `session_size` (default 20).
2. Sisa kuota diisi kartu **baru** sampai batas `new_per_day` (default 10, Q-03) yang dihitung dari kartu yang event pertamanya jatuh pada hari lokal ini.
   - **Smart Pairing (mode `mixed` / Campur):** jika kartu baru yang diambil adalah `kanji` yang memiliki `related_kotoba`, prioritaskan 1–2 kartu `kotoba` terkait yang masih baru pada slot kartu baru berikutnya (tetap dalam batas `new_per_day`, tanpa mengunci kartu lain).
3. Urutan: due dulu, lalu baru.
4. Setiap soal memilih `qtype` yang valid untuk kartu itu (rotasi deterministik berdasarkan seed).
5. Jika tidak ada due dan tidak ada kuota baru: tampilkan layar "Selesai untuk hari ini" (bukan sesi kosong).

### 8.4 Alur satu soal

tampil prompt → (jika `recall_first = true`, 4 opsi disembunyikan sampai pengguna mengetuk kartu untuk *active recall*, D-019) → pengguna memilih → umpan balik benar/salah segera (warna + ikon + teks, bukan hanya warna) → tampil jawaban benar + info kartu → tombol Lanjut. Setiap jawaban **ditulis ke DB seketika** (bukan di akhir sesi) dan `sessions.state_json` diperbarui (resume).

## 9. Layar dan navigasi

Navigasi bawah: **Beranda**, **Telusuri**, **Pengaturan**.

| Layar | Isi | Fase |
|---|---|---|
| Beranda | jumlah due, kuota baru hari ini, streak, tombol mulai: Kana / Kanji / Kotoba / Campur | M1 (kana) → M2 (semua) |
| Drill | soal + 4 opsi + umpan balik + progres sesi (n/total) | M1 |
| Ringkasan sesi | benar/salah, daftar kartu yang salah | M1 |
| Telusuri | daftar kartu per kind, cari, filter level; daftar dipaginasi | M2 |
| Detail kartu | term, bacaan, arti, level, stage saat ini, riwayat singkat | M2 |
| Pengaturan | `new_per_day`, `session_size`, ekspor, impor, mode furigana (M3), About | M1 |
| Impor CSV (usulan F-16) | pilih berkas, pratinjau, peringatan lisensi, hasil impor | Belum dijadwalkan |
| About | atribusi semua sumber + tautan lisensi + versi app + versi konten | M2 dasar, M3 lengkap |

Setiap tombol/elemen interaktif minimal 44×44 px.

## 10. Backup (ekspor/impor)

Format `kotodama-backup` (JSON), versi 1:

```jsonc
{
  "format": "kotodama-backup",
  "version": 1,
  "exported_at": "2026-11-26T10:00:00Z",
  "app_version": "0.1.0",
  "settings": { "new_per_day": "10" },
  "reviews": [{ "card_guid": "...", "ts": 0, "correct": 1, "qtype": "...", "hinted": 0, "srs_counted": 1, "session_id": "..." }],
  "user_notes": []
}
```

Impor: validasi `format` dan `version` (tolak jika tidak dikenal); mode **merge** (dedupe berdasarkan `(card_guid, ts, session_id)`); review dengan `card_guid` yang tidak ada di konten tetap disimpan tetapi diabaikan di UI. Wajib ada tes round-trip (ekspor → data baru → impor → state turunan identik).

Mekanisme berbagi/menyimpan file di Android: plugin Capacitor untuk filesystem/share `[UNVERIFIED — pilih & verifikasi di M1]`.

## 11. Desain UI

Tema **"Washi Soft"** (low-glare, tidak terlalu terang & tidak terlalu gelap) + mode alternatif **"Warm Dusk"** (mid-dark):
- **Washi Soft (default):** latar `#EFECE5`, kartu `#F7F4EE`, tinta `#23201D`, CTA utama `#AE3B20`, teks aksen `#8F2E17`, indikator `#C74B2D` (non-teks). Seluruh pasangan teks lulus WCAG AA/AAA.
- **Warm Dusk (opsional):** latar `#24221F`, kartu `#2E2B27`, tinta `#EAE5DC`, CTA `#D86448`, teks aksen `#E88267`.
- **Safe Layout mobile (390×844):** top safe area 48 px, bottom safe area 34 px, gutter 20 px, target sentuh ≥ 44×44 px.
- **Ikon:** 12 ikon vektor SVG outline 24×24 px; ikon aplikasi `あ` krem di atas vermilion lembut (`Q-06`).
- **Beranda:** 1 tombol CTA utama + 4 pil mode (*Campur · Kana · Kanji · Kotoba*) + banner *Lanjutkan sesi*.
- **Drill:** tanpa bottom nav, tombol `×` langsung simpan & kembali, 4 opsi **1 kolom vertikal**, tanpa romaji/pitch accent di soal (tampil di Umpan Balik & Detail).
- **Font Jepang:** font sistem (`Q-02`), tanpa bundel font agar APK ringan.
- Tidak ada animasi berat; aturan performa di `ARCHITECTURE.md` §9.

Detail token, kontras WCAG, ikon, safe layout, dan prototipe ada di `DESIGN.md`. Berkas desain: `design/kotodama.figcraft`. Pratinjau PNG: `design/exports/`. Prototipe interaktif browser: `design/prototype/index.html`.

## 12. Persyaratan non-fungsional

- **Offline penuh** untuk semua fitur MVP.
- **Latensi jawaban**: umpan balik < 100 ms setelah ketuk (target, diukur di M4).
- **Ukuran**: target APK release < 10 MB tanpa aset media (target; diukur di M0 dan M4).
- **Ketahanan**: app di-kill kapan saja → tidak ada review yang hilang, sesi bisa dilanjutkan.
- **Aksesibilitas**: target sentuh ≥ 44 px, kontras teks memadai, umpan balik tidak hanya warna.
- **Privasi**: tidak ada telemetri, tidak ada jaringan di runtime MVP.

## 13. Atribusi (wajib di About)

- OpenJLPT (CC BY-SA 4.0) + nama sumber hulunya (JMdict/KANJIDIC2/KRADFILE, EDRDG, CC BY-SA) dengan tautan ke lisensi dan situs EDRDG.
- Tatoeba (CC BY 2.0 FR) + author per kalimat bila ada.
- Versi data dan tanggal build konten.
- Teks atribusi yang disarankan EDRDG: cek halaman lisensi resmi EDRDG saat M2 `[UNVERIFIED — salin teks resmi, jangan menulis ulang dari ingatan]`.
