//! Centralized Indonesian UI strings (AGENTS.md §4b & §8).

pub const APP_NAME: &str = "Kotodama";
pub const APP_VERSION: &str = "0.9.1";
pub const HOME_KICKER: &str = "ことだま · LATIHAN HARIAN";
pub const BROWSE_KICKER: &str = "探索 · KOLEKSI KARTU";
pub const SETTINGS_KICKER: &str = "設定 · PREFERENSI";

// Bottom navigation (3 tabs)
pub const NAV_HOME: &str = "Beranda";
pub const NAV_BROWSE: &str = "Telusuri";
pub const NAV_SETTINGS: &str = "Pengaturan";

// Kana script sub-filter
pub const KANA_ALL: &str = "Semua";
pub const KANA_HIRA: &str = "Hiragana";
pub const KANA_KATA: &str = "Katakana";

// Browse & Card Detail
pub const BROWSE_TITLE: &str = "Telusuri";
pub const BROWSE_SEARCH_PLACEHOLDER: &str = "Cari kata, bacaan, romaji, arti…";
pub const BROWSE_FILTER_ALL: &str = "Semua";
pub const BROWSE_FILTER_LEECH: &str = "Lemah";
pub const BROWSE_LOAD_MORE: &str = "Muat 50 kartu lagi";
pub const BROWSE_EMPTY: &str = "Tidak ada kartu yang cocok dengan pencarian.";
pub const DETAIL_TITLE: &str = "Detail Kartu";
pub const DETAIL_MEANING: &str = "ARTI";
pub const DETAIL_RESET_DUE: &str = "Uji Lagi di Sesi Berikutnya";
pub const DETAIL_RESET_DUE_OK: &str =
    "Kartu dijadwalkan ulang — akan muncul di sesi drill berikutnya.";
pub const DETAIL_MARK_KNOWN: &str = "Tandai Sudah Hafal";
pub const DETAIL_UNMARK_KNOWN: &str = "Batalkan Status Hafal";
pub const DETAIL_MARKED_OK: &str = "Kartu ditandai sudah hafal penuh (5/5).";
pub const DETAIL_UNMARKED_OK: &str = "Status hafal dibatalkan — kartu kembali ke Baru.";
pub const SETTINGS_SECTION_NOTIF: &str = "PENGINGAT HARIAN (OFFLINE)";
pub const SETTINGS_NOTIF_ENABLE: &str = "Aktifkan pengingat harian";
pub const SETTINGS_NOTIF_TIME: &str = "Jam pengingat";
pub const SETTINGS_NOTIF_DAYS: &str = "Hari aktif";
pub const SETTINGS_NOTIF_MSG: &str = "Pesan pengingat";
pub const SETTINGS_NOTIF_DEFAULT_MSG: &str = "Waktunya latihan 5 menit di Kotodama!";
pub const SETTINGS_NOTIF_SAVE: &str = "Simpan Jadwal";
pub const SETTINGS_NOTIF_TEST: &str = "Tes Notifikasi";
pub const SETTINGS_NOTIF_SMART_HINT: &str = "Otomatis dilewati jika kamu sudah latihan hari ini.";
pub const SETTINGS_NOTIF_STATUS_SKIPPED: &str =
    "Hari ini sudah latihan ✓ · Pengingat hari ini dilewati";
pub const SETTINGS_NOTIF_STATUS_ACTIVE: &str = "Belum latihan hari ini · Pengingat aktif";
pub const SETTINGS_SECTION_ADVANCED: &str = "Preferensi Lanjutan";
pub const DETAIL_OPEN_NOTE_AI: &str = "+ Catatan Pribadi & ✨ AI";
pub const BROWSE_ALL_KNOWN_MSG: &str = "Semua kartu di sini sudah ditandai hafal ✓";
pub const DETAIL_USER_NOTE_EYEBROW: &str = "CERITA SAYA (MNEMONIK PRIBADI)";
pub const DETAIL_BUILTIN_MNEMONIC_EYEBROW: &str = "JEMBATAN KELEDAI (KOMPONEN)";
pub const DRILL_RELATED_KOTOBA_EYEBROW: &str = "CONTOH KOTOBA";
pub const DETAIL_USER_NOTE_PLACEHOLDER: &str =
    "Tulis 1 kalimat cerita untuk mengingat kartu ini (maks. 280 karakter)…";
pub const DETAIL_USER_NOTE_SAVE: &str = "Simpan Cerita";
pub const DETAIL_USER_NOTE_SAVED: &str = "Cerita pribadi tersimpan di perangkat.";
pub const HOME_LISTENING_TITLE: &str = "Drill Pendengaran Kotoba";
pub const HOME_LISTENING_UNAVAILABLE: &str =
    "Suara Jepang (TTS ja-JP) tidak tersedia di perangkat ini.";
pub const DRILL_LISTENING_BADGE: &str = "Dengar";
pub const DRILL_LISTENING_BTN: &str = "Putar Suara Jepang";
pub const SETTINGS_FURIGANA: &str = "Furigana kalimat contoh";
pub const SETTINGS_FURI_SMART: &str = "Anti-Manja";
pub const SETTINGS_FURI_ALWAYS: &str = "Selalu";
pub const SETTINGS_FURI_TAP: &str = "Ketuk";
pub const SETTINGS_FURI_OFF: &str = "Mati";
pub const COMMUTE_KICKER: &str = "通勤 · AUDIO SHADOWING";
pub const COMMUTE_TITLE: &str = "Mode Motor";
pub const HOME_COMMUTE_TITLE: &str = "Mode Motor (Shadowing)";
pub const SETTINGS_SRS_MODE: &str = "Algoritma SRS";
pub const SETTINGS_SRS_CLASSIC: &str = "Klasik 0–5";
pub const SETTINGS_SRS_FSRS: &str = "FSRS Adaptif";
pub const SETTINGS_TYPING_MODE: &str = "Mode ketik bacaan (Stage 2+)";
pub const DRILL_CLOZE_BADGE: &str = "Cloze";
pub const DRILL_TYPING_PLACEHOLDER: &str = "Ketik romaji (mis. gakusei)…";
pub const DRILL_TYPING_HINT: &str = "Tip: ketik nn untuk ん · huruf ganda untuk っ";
pub const DRILL_TYPING_SUBMIT: &str = "Periksa Jawaban";
pub const DRILL_SHOW_MCQ: &str = "Tampilkan 4 Opsi";
pub const DETAIL_COMPONENTS_EYEBROW: &str = "KOMPONEN KANJI";
pub const LESSON_AI_BTN: &str = "✨ Tambah Kartu AI (DeepSeek)";
pub const LESSON_AI_SAVE: &str = "Simpan ke Bab";
pub const LESSON_AI_SAVED_OK: &str = "Kartu AI tersimpan lokal di bab ini (siap drill offline).";
pub const DETAIL_AI_MNEMONIC_BTN: &str = "✨ Buat Cerita AI";
pub const DETAIL_AI_EXAMPLE_BTN: &str = "✨ Buat Kalimat + Furigana AI";
pub const SETTINGS_AI_KEY_LBL: &str = "DeepSeek API Key (disimpan lokal saja)";
pub const SETTINGS_AI_SAVE: &str = "Simpan Kunci";
pub const SETTINGS_AI_TEST: &str = "Tes Koneksi";
pub const SETTINGS_AI_CLEAR: &str = "Hapus Kunci";
pub const SETTINGS_AI_SAVED_OK: &str = "API Key DeepSeek tersimpan lokal (tidak ikut Backup JSON).";
pub const SETTINGS_AI_CLEARED_OK: &str = "API Key DeepSeek dihapus.";
pub const AI_NEED_KEY: &str = "Atur DeepSeek API Key dulu di menu Pengaturan.";

// Leech & CSV delete
pub const SETTINGS_DELETE_CSV: &str = "Hapus Kartu CSV Kustom";
pub const SETTINGS_DELETE_CSV_CONFIRM: &str = "Ya, Hapus";
pub const SETTINGS_DELETE_CSV_OK: &str = "Kartu CSV kustom dihapus. Riwayat SRS tetap aman.";

// Home screen
pub const HOME_RESUME_EYEBROW: &str = "LANJUTKAN SESI";
pub const HOME_STAT_DUE: &str = "Jatuh Tempo";
pub const HOME_STAT_DUE_SUB: &str = "siap diulang";
pub const HOME_STAT_NEW: &str = "Kartu Baru";
pub const HOME_STAT_NEW_SUB: &str = "kuota hari ini";
pub const HOME_STAT_STREAK: &str = "Streak";
pub const HOME_STAT_STREAK_SUB: &str = "hari beruntun";
pub const HOME_SESSION_EYEBROW: &str = "SESI HARIAN";
pub const HOME_START_DRILL: &str = "Mulai Drill";
pub const HOME_DONE_TITLE: &str = "Selesai untuk hari ini";
pub const HOME_DONE_SUB: &str =
    "Kuota harian sudah beres. Kamu tetap bisa tambah kartu atau latihan bebas.";
pub const HOME_ADD_QUOTA: &str = "Tambah +10 Kartu Baru";
pub const HOME_FREE_PRACTICE: &str = "Latihan Bebas (Tanpa SRS)";
pub const HOME_PROGRESS_TITLE: &str = "Progres Penguasaan";

// Mode pills
pub const MODE_MIXED: &str = "Campur";
pub const MODE_KANA: &str = "Kana";
pub const MODE_KANJI: &str = "Kanji";
pub const MODE_KOTOBA: &str = "Kotoba";
pub const LEVEL_ALL: &str = "Semua";
pub const LEVEL_N5: &str = "N5";
pub const LEVEL_N4: &str = "N4";
pub const DETAIL_RELATED_KOTOBA: &str = "KATA TERKAIT";

// Drill screen
pub const DRILL_RECALL_BTN: &str = "Ingat dulu, lalu ketuk untuk buka 4 opsi";
pub const DRILL_RETRY_BADGE: &str = "Ulangi";
pub const DRILL_FREE_BADGE: &str = "Latihan Bebas";
pub const DRILL_CORRECT: &str = "Benar";
pub const DRILL_WRONG: &str = "Belum tepat";
pub const DRILL_NEXT: &str = "Lanjut";
pub const DRILL_FINISH: &str = "Lihat Ringkasan";
pub const DRILL_CLOSE_LABEL: &str = "Simpan & kembali ke Beranda";
pub const DRILL_SPEAK_LABEL: &str = "Dengarkan pelafalan Jepang";
pub const DRILL_EXAMPLE_EYEBROW: &str = "CONTOH KALIMAT";
pub const DRILL_NOTE_EYEBROW: &str = "CATATAN";

// Summary screen
pub const SUMMARY_TITLE: &str = "Ringkasan Sesi";
pub const SUMMARY_BADGE: &str = "Selesai";
pub const SUMMARY_SAVED_NOTE: &str = "Semua jawaban tersimpan aman di perangkat";
pub const SUMMARY_MISSED_HEADER: &str = "KARTU YANG SALAH";
pub const SUMMARY_ALL_PERFECT: &str = "Sempurna! Tidak ada kartu yang salah di sesi ini.";
pub const SUMMARY_BACK_HOME: &str = "Kembali ke Beranda";
pub const SUMMARY_START_AGAIN: &str = "Mulai Sesi Baru";

// Settings screen
pub const SETTINGS_TITLE: &str = "Pengaturan";
pub const SETTINGS_SECTION_DAILY: &str = "SESI HARIAN";
pub const SETTINGS_NEW_PER_DAY: &str = "Kartu baru per hari";
pub const SETTINGS_SESSION_SIZE: &str = "Ukuran sesi drill";
pub const SETTINGS_THEME: &str = "Tema warna";
pub const SETTINGS_THEME_WASHI: &str = "Indigo Terang";
pub const SETTINGS_THEME_DUSK: &str = "Indigo Gelap";
pub const SETTINGS_RECALL_FIRST: &str = "Ingat dulu (buka 4 opsi)";
pub const SETTINGS_RECALL_OFF: &str = "Mati";
pub const SETTINGS_RECALL_TAP: &str = "Ketuk";
pub const SETTINGS_RECALL_2S: &str = "2 dtk";
pub const SETTINGS_RECALL_3S: &str = "3 dtk";
pub const SETTINGS_AUTO_TTS: &str = "TTS otomatis (soal & umpan balik)";
pub const BROWSE_ALL_LESSONS: &str = "← Semua Pelajaran";
pub const KANA_GROUP_BASIC: &str = "Dasar 46";
pub const KANA_GROUP_DAKUTEN: &str = "Dakuten 25";
pub const KANA_GROUP_YOON: &str = "Yōon 33";
pub const EXIT_BACK_TOAST: &str = "Tekan sekali lagi untuk keluar";
pub const SETTINGS_SECTION_CARDS: &str = "KOLEKSI KARTU (CSV)";
pub const SETTINGS_IMPORT_CSV: &str = "Impor CSV Anki (.csv)";
pub const SETTINGS_EXPORT_CSV: &str = "Ekspor Kartu CSV (.csv)";
pub const SETTINGS_SECTION_BACKUP: &str = "BACKUP PROGRES (JSON)";
pub const SETTINGS_EXPORT_JSON: &str = "Ekspor Backup JSON";
pub const SETTINGS_IMPORT_JSON: &str = "Impor Backup JSON (Merge)";
pub const SETTINGS_SECTION_ABOUT: &str = "TENTANG";
pub const SETTINGS_STORAGE_MODE: &str = "Penyimpanan";
pub const SETTINGS_STORAGE_OFFLINE: &str = "SQLite lokal · Offline penuh";
pub const SETTINGS_ABOUT_CONTENT: &str = "Bundel Konten";
pub const SETTINGS_ABOUT_CONTENT_VAL: &str = "M3 · 208 Kana · 307 Kanji · 1.304 Kotoba";
pub const SETTINGS_ABOUT_LICENSE: &str = "Atribusi & Lisensi (F-13)";
pub const SETTINGS_ABOUT_LICENSE_BODY: &str = "OpenJLPT (CC BY-SA 4.0) · EDRDG JMdict & KANJIDIC2 (CC BY-SA 4.0) · Kalimat contoh & furigana Tatoeba (CC BY 2.0 FR). Catatan pribadi ikut dicadangkan di Backup JSON. Temukan salah baca furigana? Laporkan di docs/ISSUES.md.";
pub const SETTINGS_EXPORT_OK: &str = "Berkas berhasil diekspor.";
pub const SETTINGS_IMPORT_CANCELLED: &str = "Impor dibatalkan.";
pub const LOADING_DB: &str = "Memuat progres lokal...";

// CSV Import screens (08 & 09)
pub const CSV_TITLE: &str = "Impor CSV Anki";
pub const CSV_BADGE_LOCAL: &str = "Lokal";
pub const CSV_STAT_UNIQUE: &str = "Kartu Unik";
pub const CSV_STAT_UNIQUE_SUB: &str = "term + arti";
pub const CSV_STAT_MERGED: &str = "Digabung";
pub const CSV_STAT_MERGED_SUB: &str = "duplikat sama";
pub const CSV_STAT_ERROR: &str = "Error";
pub const CSV_STAT_ERROR_SUB: &str = "baris gagal";
pub const CSV_WARN_TITLE: &str = "Pemakaian Pribadi Saja";
pub const CSV_WARN_BODY: &str = "Pastikan berkas CSV hanya dipakai pribadi bila lisensinya belum terverifikasi. Kartu diimpor lokal tanpa menimpa progres lama.";
pub const CSV_PREVIEW_EYEBROW: &str = "PRATINJAU PARSING";
pub const CSV_CANCEL: &str = "Batal";
pub const CSV_DONE_TITLE: &str = "Impor Selesai";
pub const CSV_DONE_SUB: &str = "Tersimpan lokal di SQLite. Progres belajar lama tetap utuh.";
pub const CSV_DONE_GO_HOME: &str = "Mulai Drill di Beranda";
