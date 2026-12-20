//! Centralized Indonesian UI strings (AGENTS.md §4b & §8).

use std::fmt::Display;

pub const APP_NAME: &str = "Kotodama";
pub const APP_VERSION: &str = "0.14.0";

// Bottom navigation (4 tabs)
pub const NAV_HOME: &str = "Beranda";
pub const NAV_BROWSE: &str = "Telusuri";
pub const NAV_PROGRESS: &str = "Progres";
/// The soft hyphen lets the tab label break as "Peng-aturan" on narrow phones at large text.
pub const NAV_SETTINGS: &str = "Peng\u{00AD}aturan";

// Kana script sub-filter
pub const KANA_HIRA: &str = "Hiragana";
pub const KANA_KATA: &str = "Katakana";

// Browse & Card Detail
pub const BROWSE_TITLE: &str = "Telusuri";
pub const BROWSE_SEARCH_LABEL: &str = "Cari kartu";
pub const BROWSE_SEARCH_PLACEHOLDER: &str = "Cari kata, bacaan, romaji, arti";
pub const BROWSE_FILTER_ALL: &str = "Semua";
pub const BROWSE_FILTER_LEECH: &str = "Lemah";
pub const BROWSE_LOAD_MORE: &str = "Muat 50 kartu lagi";
pub const BROWSE_EMPTY_LEECH: &str =
    "Belum ada kartu lemah. Kartu yang sering salah muncul di sini.";
pub const BROWSE_EMPTY: &str = "Tidak ada kartu yang cocok. Coba kata atau arti lain.";
pub const DETAIL_TITLE: &str = "Kartu";
pub const DETAIL_TITLE_KANJI: &str = "Kanji";
pub const DETAIL_MEANING: &str = "Arti";
pub const DETAIL_RESET_DUE: &str = "Ulangi di sesi berikutnya";
pub const DETAIL_RESET_DUE_OK: &str = "Kartu akan muncul lagi di sesi berikutnya.";
pub const DETAIL_MARK_KNOWN: &str = "Tandai hafal";
pub const DETAIL_UNMARK_KNOWN: &str = "Batalkan hafal";
pub const DETAIL_MARKED_OK: &str = "Kartu ditandai hafal.";
pub const DETAIL_UNMARKED_OK: &str = "Tanda hafal dibatalkan. Kartu kembali jadi kartu baru.";
pub const SETTINGS_NOTIF_ENABLE: &str = "Pengingat harian";
pub const SETTINGS_NOTIF_TIME: &str = "Jam pengingat";
pub const SETTINGS_NOTIF_DAYS: &str = "Hari aktif";
pub const SETTINGS_NOTIF_MSG: &str = "Pesan pengingat";
pub const SETTINGS_NOTIF_DEFAULT_MSG: &str = "Waktunya latihan 5 menit di Kotodama!";
pub const SETTINGS_NOTIF_SAVE: &str = "Simpan jadwal";
pub const SETTINGS_NOTIF_TEST: &str = "Tes notifikasi";
pub const SETTINGS_NOTIF_SMART_HINT: &str = "Tidak dikirim kalau hari itu kamu sudah latihan.";
pub const SETTINGS_NOTIF_STATUS_SKIPPED: &str = "Sudah latihan hari ini, jadi pengingat dilewati";
pub const SETTINGS_NOTIF_STATUS_ACTIVE: &str = "Belum latihan hari ini, pengingat aktif";
pub const SETTINGS_NOTIF_STATUS_REST: &str = "Hari ini libur, jadi pengingat dilewati";
pub const SETTINGS_REST: &str = "Hari libur";
pub const SETTINGS_REST_NONE: &str = "Tidak ada";
pub fn rest_hint(today: &str) -> String {
    format!(
        "Pilih dalam 7 hari ke depan, mulai hari ini ({today}). Streak tidak putus di hari libur."
    )
}
pub const SETTINGS_SECTION_ADVANCED: &str = "Pengaturan lanjutan";
pub const DETAIL_AI_ROW: &str = "Bantuan AI";
pub const DETAIL_AI_ROW_SUB: &str = "Buat cerita atau contoh kalimat";
pub const DETAIL_AI_ROW_GO: &str = "Buka";
pub const BROWSE_ALL_KNOWN_MSG: &str = "Semua kartu di sini sudah hafal ✓";
pub const DETAIL_USER_NOTE_EYEBROW: &str = "Cerita Saya";
pub const DETAIL_BUILTIN_MNEMONIC_EYEBROW: &str = "Cara mengingat";
pub const DRILL_RELATED_KOTOBA_EYEBROW: &str = "Contoh kotoba";
pub const DETAIL_USER_NOTE_PLACEHOLDER: &str =
    "Tulis satu kalimat cerita untuk mengingat kartu ini…";
pub const DETAIL_USER_NOTE_SAVE: &str = "Simpan cerita";
pub const DETAIL_USER_NOTE_SAVED: &str = "Cerita tersimpan di HP.";
pub const DETAIL_USER_NOTE_DELETED: &str = "Cerita dihapus.";
pub const USER_NOTE_MAX: usize = 360;
pub fn note_count(n: usize) -> String {
    format!("{n}/{USER_NOTE_MAX}")
}
pub const HOME_LISTENING_UNAVAILABLE: &str =
    "HP ini belum punya suara Jepang. Unduh dulu di pengaturan text-to-speech Android.";
pub const DRILL_LISTENING_BADGE: &str = "Dengar";
pub const DRILL_LISTENING_BTN: &str = "Putar suara";
pub const SETTINGS_FURIGANA: &str = "Furigana kalimat contoh";
pub const SETTINGS_FURI_SMART: &str = "Anti-Manja";
pub const SETTINGS_FURI_ALWAYS: &str = "Selalu";
pub const SETTINGS_FURI_TAP: &str = "Ketuk";
pub const SETTINGS_FURI_OFF: &str = "Mati";
pub const COMMUTE_TITLE: &str = "Mode Motor";
pub const SETTINGS_SRS_MODE: &str = "Cara menjadwalkan ulang";
pub const SETTINGS_SRS_CLASSIC: &str = "Klasik 0–5";
pub const SETTINGS_SRS_FSRS: &str = "FSRS Adaptif";
pub const SETTINGS_TYPING_MODE: &str = "Ketik bacaan (kartu tahap 2 ke atas)";
pub const DRILL_CLOZE_BADGE: &str = "Isi kalimat";
pub const DRILL_TYPING_LABEL: &str = "Jawaban dalam romaji";
pub const PARTICLE_AI_FOCUS_LABEL: &str = "Fokus soal partikel";
pub const DRILL_TYPING_PLACEHOLDER: &str = "Ketik romaji (mis. gakusei)…";
pub const DRILL_TYPING_HINT: &str = "Ketik nn untuk ん dan huruf ganda untuk っ.";
pub const DRILL_TYPING_SUBMIT: &str = "Periksa jawaban";
pub const DRILL_SHOW_MCQ: &str = "Tampilkan 4 pilihan";
pub const DETAIL_COMPONENTS_EYEBROW: &str = "Komponen";
pub const LESSON_AI_SAVED_OK: &str = "Kartu tersimpan di bab ini dan bisa dilatih tanpa internet.";
pub const SETTINGS_AI_SAVE: &str = "Simpan key";
pub const SETTINGS_AI_TEST: &str = "Tes koneksi";
pub const SETTINGS_AI_CLEAR: &str = "Hapus key";
pub const SETTINGS_AI_SAVED_OK: &str = "API key tersimpan di HP. Key tidak ikut ke Backup JSON.";
pub const SETTINGS_AI_CLEARED_OK: &str = "API key dihapus.";

// Leech & CSV delete
pub const SETTINGS_DELETE_CSV: &str = "Hapus kartu dari CSV";
pub const SETTINGS_DELETE_CSV_CONFIRM: &str = "Hapus kartu";
pub const SETTINGS_DELETE_CSV_OK: &str = "Kartu CSV dihapus. Riwayat latihan tetap ada.";

// Home screen
pub const HOME_START_DRILL: &str = "Mulai latihan";
pub const HOME_DONE_TITLE: &str = "Selesai untuk hari ini";
pub const HOME_ADD_QUOTA: &str = "Tambah 10 kartu baru";
pub const HOME_RESUME_FREE: &str = "Lanjutkan latihan bebas";
pub const HOME_RESUME_MISSED: &str = "Lanjutkan ulangi yang salah";
pub const HOME_RESUME_LISTEN: &str = "Lanjutkan latihan Dengar";
pub const HOME_RESUME_PARTICLE: &str = "Lanjutkan latihan partikel";
pub const HOME_RESUME_CONJ: &str = "Lanjutkan latihan konjugasi";
pub const HOME_RESUME_GRAMMAR: &str = "Lanjutkan latihan pola";
pub const HOME_RESUME_LEECH: &str = "Lanjutkan kartu lemah";
pub const HOME_FREE_PRACTICE: &str = "Latihan bebas";

// Mode pills
pub const MODE_KANA: &str = "Kana";
pub const MODE_KANJI: &str = "Kanji";
pub const MODE_KOTOBA: &str = "Kotoba";
pub const DETAIL_RELATED_KOTOBA: &str = "Kata terkait";

// Drill screen
pub const DRILL_RECALL_BTN: &str = "Tampilkan pilihan";
pub const DRILL_RECALL_HINT: &str = "Jawab dalam hati dulu";
pub const INS_MEANING: &str = "Apa artinya?";
pub const INS_PICK_KANJI: &str = "Mana kanjinya?";
pub const INS_PICK_TERM: &str = "Mana katanya?";
pub const INS_READING: &str = "Bagaimana cara membacanya?";
pub const INS_WORD_READING: &str = "Bagaimana cara baca seluruh kata ini?";
pub const INS_CLOZE: &str = "Kata apa yang hilang?";
pub const INS_PARTICLE: &str = "Partikel apa yang hilang?";
pub const INS_PATTERN: &str = "Pola apa yang hilang?";
pub const INS_LISTENING: &str = "Apa arti kata yang kamu dengar?";
pub fn ins_kana_to_romaji(script: &str) -> String {
    format!("Apa romaji huruf {script} ini?")
}
pub fn ins_romaji_to_kana(script: &str) -> String {
    format!("Mana {script} untuk bunyi ini?")
}
pub const DRILL_RETRY_BADGE: &str = "Ulangi";
pub const DRILL_FREE_BADGE: &str = "Latihan bebas";
pub const FEEDBACK_REQUEUE: &str = "Kartu ini muncul lagi sebelum sesi selesai.";
pub const FEEDBACK_UNKNOWN_TITLE: &str = "Ini jawabannya";
pub const MINI_PLAY: &str = "Putar";
pub const MINI_PAUSE: &str = "Jeda";
pub const MINI_STOP: &str = "Hentikan Mode Motor";
pub const DRILL_CORRECT: &str = "Benar";
pub const DRILL_WRONG: &str = "Belum tepat";
pub const DRILL_NEXT: &str = "Lanjut";
pub const DRILL_FINISH: &str = "Lihat ringkasan";
pub const DRILL_CLOSE_LABEL: &str = "Keluar dari latihan";
pub const DRILL_SPEAK_LABEL: &str = "Dengarkan pelafalan Jepang";
pub const DRILL_EXAMPLE_EYEBROW: &str = "Contoh kalimat";
pub const DRILL_NOTE_EYEBROW: &str = "Catatan";

// Summary screen
pub const SUMMARY_TITLE: &str = "Ringkasan";
pub const SUMMARY_MISSED_HEADER: &str = "Perlu diulang";
pub const SUMMARY_START_AGAIN: &str = "Mulai sesi baru";

// Settings screen
pub const SETTINGS_TITLE: &str = "Pengaturan";
pub const SETTINGS_PICK_VOICE: &str = "Suara";
pub const SETTINGS_VOICE_JP: &str = "Suara Jepang (Drill & Motor)";
pub const SETTINGS_VOICE_ID: &str = "Suara Indonesia (Mode Motor)";
pub const SETTINGS_VOICE_DEFAULT: &str = "Bawaan HP";
pub const SETTINGS_VOICE_CUSTOM: &str = "Diatur";
pub const SETTINGS_VOICE_TEST: &str = "Tes";
pub const SETTINGS_NOTIF_SCHEDULE: &str = "Jadwal pengingat";
pub const SETTINGS_DATA: &str = "Data dan backup";
pub const SETTINGS_ABOUT: &str = "Tentang";
pub const SETTINGS_FOLD_OPEN: &str = "Buka";
pub const SETTINGS_FOLD_CLOSE: &str = "Tutup";
pub fn voice_label(n: usize, offline: bool) -> String {
    if offline {
        format!("Suara {n}")
    } else {
        format!("Suara {n} (Online)")
    }
}
pub const SETTINGS_SECTION_DAILY: &str = "Sesi";
pub const SETTINGS_SECTION_TARGET: &str = "Target";
pub const SETTINGS_EXAM_TARGET: &str = "Target ujian";
pub const SETTINGS_EXAM_CHANGE: &str = "Ubah";
pub const SETTINGS_SECTION_LOOK: &str = "Tampilan";
pub const SETTINGS_NEW_PER_DAY: &str = "Kartu baru per hari";
pub const SETTINGS_SESSION_SIZE: &str = "Soal per sesi";
pub const SETTINGS_SECTION_OTHER: &str = "Lainnya";
pub const SETTINGS_THEME_AUTO: &str = "Ikuti HP";
pub const SETTINGS_THEME_WASHI: &str = "Terang";
pub const SETTINGS_THEME_DUSK: &str = "Gelap";
pub const SETTINGS_RECALL_FIRST: &str = "Sembunyikan pilihan dulu";
pub const SETTINGS_RECALL_OFF: &str = "Mati";
pub const SETTINGS_RECALL_TAP: &str = "Ketuk";
pub const SETTINGS_RECALL_2S: &str = "2 dtk";
pub const SETTINGS_RECALL_3S: &str = "3 dtk";
pub const SETTINGS_AUTO_TTS: &str = "Bacakan soal otomatis";
pub const BROWSE_ALL_LESSONS: &str = "← Semua Pelajaran";
pub const KANA_GROUP_BASIC: &str = "Dasar 46";
pub const KANA_GROUP_DAKUTEN: &str = "Dakuten 25";
pub const KANA_GROUP_YOON: &str = "Yōon 33";
pub const EXIT_BACK_TOAST: &str = "Tekan sekali lagi untuk keluar";
pub const SETTINGS_IMPORT_CSV: &str = "Impor kartu (CSV Anki)";
pub const SETTINGS_EXPORT_CSV: &str = "Ekspor kartu (CSV)";
pub const SETTINGS_EXPORT_JSON: &str = "Ekspor Backup JSON";
pub const SETTINGS_IMPORT_JSON: &str = "Impor Backup JSON (digabung)";
pub const SETTINGS_STORAGE_MODE: &str = "Penyimpanan";
pub const SETTINGS_STORAGE_OFFLINE: &str = "Di HP ini, tanpa internet";
pub const SETTINGS_ABOUT_CONTENT: &str = "Isi aplikasi";
pub const SETTINGS_ABOUT_CONTENT_VAL: &str = "208 Kana · 307 Kanji · 1.304 Kotoba";
pub const SETTINGS_ABOUT_LICENSE: &str = "Atribusi & Lisensi";
pub const SETTINGS_ABOUT_LICENSE_BODY: &str = "OpenJLPT (CC BY-SA 4.0) · EDRDG JMdict & KANJIDIC2 (CC BY-SA 4.0) · Kalimat contoh & furigana Tatoeba (CC BY 2.0 FR). Catatan pribadi ikut dicadangkan di Backup JSON.";
pub const SETTINGS_EXPORT_OK: &str = "File berhasil diekspor.";
pub const SETTINGS_IMPORT_CANCELLED: &str = "Impor dibatalkan.";
pub const LOADING_DB: &str = "Memuat progres…";

// CSV Import screens (08 & 09)
pub const CSV_TITLE: &str = "Impor CSV Anki";
pub const CSV_BADGE_LOCAL: &str = "Lokal";
pub const CSV_STAT_UNIQUE: &str = "Kartu Unik";
pub const CSV_STAT_UNIQUE_SUB: &str = "kata + arti";
pub const CSV_STAT_MERGED: &str = "Digabung";
pub const CSV_STAT_MERGED_SUB: &str = "baris kembar";
pub const CSV_STAT_ERROR: &str = "Gagal";
pub const CSV_STAT_ERROR_SUB: &str = "baris ditolak";
pub const CSV_WARN_TITLE: &str = "Hanya untuk pemakaian pribadi";
pub const CSV_WARN_BODY: &str = "Kalau lisensi file ini belum jelas, pakai untuk dirimu sendiri. Impor tidak menimpa progres lama.";
pub const CSV_PREVIEW_EYEBROW: &str = "Pratinjau";
pub const CSV_CANCEL: &str = "Batal";
pub const CSV_DONE_TITLE: &str = "Impor selesai";
pub const CSV_DONE_SUB: &str = "Kartu tersimpan di HP. Progres lama tetap utuh.";
pub const CSV_DONE_START: &str = "Mulai latihan";

// Beranda (v0.10.0)
pub const HOME_RESUME_EYEBROW_BTN: &str = "Lanjutkan sesi";
pub const HOME_START_NEW: &str = "Mulai sesi baru";
pub const HOME_LEECH_SUB: &str = "Sering salah, latih sebelum kartu baru";
pub const HOME_QUICK_COMMUTE: &str = "Mode Motor";

// Progres tab (v0.10.0)
pub const PROGRESS_ACTIVITY: &str = "Aktivitas 16 minggu";
pub const PROGRESS_FORECAST: &str = "Jatuh tempo 7 hari ke depan";
pub const PROGRESS_TODAY: &str = "Hari ini";
pub const PROGRESS_COL_SUBJECT: &str = "Materi";
pub const PROGRESS_COL_MASTERED: &str = "Dikuasai";
/// The zero-width space lets the column header wrap after the slash at large text.
pub const PROGRESS_COL_PACE: &str = "Baru/\u{200B}hari";
pub const PROGRESS_DONE: &str = "Selesai";
pub const PROGRESS_TABLE_LABEL: &str = "Kemajuan per materi";
pub const PROGRESS_NO_PACE: &str = "tidak ada target";
pub const STOP_DONE: &str = "selesai";
pub const STOP_NOW: &str = "sedang dipelajari";
pub const PROGRESS_STATS: &str = "Statistik latihan";
pub const PROGRESS_STATS_SUB: &str = "Jadwal, partikel dan aktivitas";
pub const PROGRESS_BROWSE_ALL: &str = "Telusuri semua";
pub const PROGRESS_RETENTION: &str = "Retensi 30 hari";
pub const PROGRESS_NO_DATA: &str = "Belum ada data";
pub const PROGRESS_EMPTY_TITLE: &str = "Perjalanan belum dimulai";
pub const PROGRESS_EMPTY_SUB: &str =
    "Grafik, retensi, dan kisi aktivitas muncul setelah sesi pertama.";
pub const WEEKDAYS_SHORT: [&str; 7] = ["Sen", "Sel", "Rab", "Kam", "Jum", "Sab", "Min"];

pub fn streak_label(days: u32) -> String {
    format!("{days} hari berturut")
}
pub fn streak_best(days: u32, best: u32) -> String {
    format!("{days} hari berturut · terbaik {best}")
}
pub const DRILL_UNKNOWN: &str = "Saya belum tahu";
pub const SUMMARY_TO_HOME: &str = "Ke Beranda";
pub fn summary_time(minutes: u32, new_cards: usize) -> String {
    if new_cards > 0 {
        format!("{minutes} menit. {new_cards} kartu baru sudah dikenalkan.")
    } else {
        format!("{minutes} menit.")
    }
}
pub fn route_progress(before: usize, after: usize, total: usize) -> String {
    if after > before {
        format!("{before} → {after} dari {total}")
    } else {
        format!("{after} dari {total}")
    }
}
pub fn summary_tomorrow(n: usize, missed_back: usize) -> String {
    if missed_back > 0 {
        format!("Besok sekitar {n} kartu. {missed_back} kartu di atas ikut masuk.")
    } else {
        format!("Besok sekitar {n} kartu.")
    }
}
pub const FREE_TITLE: &str = "Latihan bebas";
pub const FREE_ROW_SUB: &str = "Pilih jumlah, tipe, dan sumber soal";
pub const FREE_COUNT: &str = "Jumlah soal";
pub const FREE_TYPE: &str = "Tipe";
pub const FREE_TYPE_NORMAL: &str = "Biasa";
pub const FREE_TYPE_LISTEN: &str = "Dengar saja";
pub const FREE_SOURCE: &str = "Sumber";
pub const FREE_SOURCE_ALL: &str = "Semua";
pub const FREE_SOURCE_WEAK: &str = "Kartu lemah";
pub const WELCOME_TITLE: &str = "Mulai dari kana";
pub const WELCOME_BODY: &str =
    "Kotodama melatih kana, kanji, kotoba, dan pola. Semua latihan jalan tanpa internet.";
pub const WELCOME_START: &str = "Mulai dari kana";
pub const WELCOME_SKIP: &str = "Aku sudah bisa kana";
pub const WEAK_NOTE_BODY: &str =
    "Ulangan yang sama belum menolong. Tulis cerita pendek dengan kata-katamu sendiri.";
pub const WEAK_NOTE_WRITE: &str = "Tulis cerita";
pub const WEAK_NOTE_LATER: &str = "Nanti saja";
pub fn weak_note_title(wrong: u32) -> String {
    format!("{wrong} kali salah")
}
pub const DETAIL_NAV_LABEL: &str = "Pindah kartu";
pub const KANJI_KUN: &str = "Kun";
pub const KANJI_ON: &str = "On";
pub const KANJI_STROKES: &str = "Goresan";
pub const KANJI_ALIKE_GO: &str = "Bandingkan";
pub const KANJI_ALIKE_CONFUSED: &str = "Pernah tertukar dengan kanji ini";
pub const KANJI_STORY_EMPTY: &str = "Belum ada cerita. Tulis dengan kata-katamu sendiri.";
pub const KANJI_STORY_EDIT: &str = "Ubah cerita";
pub const KANJI_BUILTIN_SUB: &str = "Gambaran arti dan cara ingat bacaan";
pub fn kanji_number(order: u32, total: usize) -> String {
    format!("#{order} dari {total}")
}
pub fn strokes_radical(strokes: i32, radical: &str) -> String {
    format!("{strokes} · radikal {radical}")
}
pub fn kanji_alike_title(term: &str, meaning: &str) -> String {
    format!("{term} {meaning}")
}
pub fn kanji_alike_part(glyph: &str, name: &str) -> String {
    format!("Mirip, bedanya di {glyph}: {name}")
}
pub fn weak_note_confused(wrong: u32, other: &str) -> String {
    format!("{wrong} kali salah, terakhir tertukar dengan {other}")
}
pub fn weak_note_pair_body(term: &str, other: &str) -> String {
    format!(
        "Ulangan yang sama belum menolong. Tulis cerita pendek yang membedakan {term} dari {other}."
    )
}
// Data pack screens (08, 09, I2, I3).
pub const PACK_TITLE: &str = "Paket data";
pub const PACK_INTRO: &str =
    "Pilih file CSV dari deck Anki Nihongo to Japan, N5 sampai N1. Boleh sekaligus. Cukup sekali.";
pub const PACK_CHOOSE: &str = "Pilih file CSV";
pub const PACK_CHANGE_FILES: &str = "Ganti";
pub const PACK_LOCAL_TITLE: &str = "Hanya di HP ini.";
pub const PACK_LOCAL_BODY: &str =
    "Paket tidak ikut Backup JSON. Kalau pindah HP, pasang lagi dari file yang sama.";
pub const ACTION_LATER: &str = "Nanti saja";
pub const PACK_DONE_TITLE: &str = "Paket terpasang";
pub const PACK_MATCHED: &str = "Cocok dengan kata bawaan";
pub const PACK_ADDED: &str = "Kata baru";
pub const PACK_TARGET: &str = "Target ujian";
pub const PACK_SEE_LESSONS: &str = "Lihat pelajaran";
pub const PACK_OPEN: &str = "Buka";
pub const PACK_START: &str = "Mulai latihan";
pub const PACK_ERROR_TITLE: &str = "File ini bukan paket Kotodama";
pub const PACK_ERROR_BODY: &str =
    "Pilih file CSV deck Nihongo to Japan, N5 sampai N1. Paket yang sudah terpasang tetap aman.";
pub const PACK_OTHER_FILE: &str = "Pilih file lain";
pub const PACK_GET: &str = "Pasang paket data";
pub const PACK_MISSING_BODY: &str =
    "Kata-kata berasal dari paket data Nihongo to Japan yang kamu pasang sendiri.";
pub fn pack_missing_title(level: &str) -> String {
    format!("Kotoba {level} belum terpasang")
}
pub fn pack_rejected(name: &str, reason: &str) -> String {
    format!("{name}: {reason}")
}
pub fn pack_files_picked(count: usize) -> String {
    format!("{count} file dipilih")
}
pub fn pack_level_name(level: &str) -> String {
    format!("Kotoba {level}")
}
pub fn pack_file_counts(cards: usize, lessons: usize) -> String {
    format!("{} kartu · {lessons} pelajaran", fmt_num(cards))
}
pub fn pack_install_count(cards: usize) -> String {
    format!("Pasang {} kartu", fmt_num(cards))
}
pub fn pack_done_count(cards: usize) -> String {
    format!("{} kata terpasang", fmt_num(cards))
}
pub fn pack_done_body(levels: &str) -> String {
    format!(
        "Kotoba {levels} siap. Kata yang sama digabung jadi satu kartu, dan progres lama tetap utuh."
    )
}
pub fn pack_lessons_line(lessons: usize) -> String {
    format!("{lessons} pelajaran di tab Kotoba")
}
pub const INTRO_NEW_CARD: &str = "Kartu baru";
pub const INTRO_READING: &str = "Bacaan";
pub const INTRO_EXAMPLE: &str = "Contoh";
pub const INTRO_STORY_EMPTY: &str = "Belum ada. Tulis dengan kata-katamu sendiri.";
pub const INTRO_TEST: &str = "Uji kartu ini";
pub fn intro_counter(n: usize, of: usize) -> String {
    format!("{n} dari {of}")
}
pub fn intro_label(term: &str) -> String {
    format!("Kartu baru {term}")
}
pub const TODAY_TITLE: &str = "Hari ini";
pub const HOME_MORE_LABEL: &str = "Latihan lain";
pub const TODAY_ALL_DONE: &str = "Semua beres.";
pub const ROUTE_KANA: &str = "Kana";
pub const ROUTE_EXAM: &str = "Ujian";
pub const ROUTE_ON_TRACK: &str = "Sesuai jadwal";
pub const ROUTE_ALL_SEEN: &str = "Semua kartu sudah dilihat";
pub const ROUTE_NO_DATE: &str = "Tanggal ujian belum diatur";
pub const ROUTE_SET_DATE: &str = "Atur tanggal";
pub const ROUTE_TOO_MUCH: &str =
    "Lebih dari 20 kartu baru sehari terlalu berat. Mundurkan tanggal ujian.";
pub const ROW_COMMUTE_SUB: &str = "Dengar kartu tanpa melihat layar";
pub const ROW_GRAMMAR: &str = "Pola dan partikel";
pub const ROW_GRAMMAR_SUB: &str = "Partikel, konjugasi, pola kalimat";
/// "N4", or "N4 sampai N1" for a run of levels.
pub fn level_span(first: &str, last: &str) -> String {
    if first == last {
        first.to_string()
    } else {
        format!("{first} sampai {last}")
    }
}
pub fn route_title(level: &str) -> String {
    format!("Jalur ke JLPT {level}")
}
pub fn route_station(kind: &str, level: &str) -> String {
    format!("{kind} {level}")
}
pub fn route_days(days: i64) -> String {
    if days <= 0 {
        "Hari ujian".to_string()
    } else {
        format!("{days} hari")
    }
}
pub fn route_need(per_day: usize) -> String {
    format!("Perlu {per_day} kartu baru per hari")
}
pub fn route_behind(short: usize) -> String {
    format!("Terlambat {short} kartu")
}
pub fn route_date(day: u32, month: u32, year: i64) -> String {
    let m = MONTHS_SHORT
        .get((month as usize).wrapping_sub(1))
        .copied()
        .unwrap_or("");
    format!("{day} {m} {year}")
}
pub fn today_count(ready: usize) -> String {
    format!("{ready} kartu")
}
pub fn today_mix(due: usize, new: usize) -> String {
    format!("{due} ulangan · {new} baru")
}
pub fn today_minutes(minutes: u32) -> String {
    format!("Sekitar {minutes} menit")
}
pub fn today_short(day: u32, month: u32) -> String {
    let m = MONTHS_SHORT
        .get((month as usize).wrapping_sub(1))
        .copied()
        .unwrap_or("");
    format!("{TODAY_TITLE} · {day} {m}")
}
pub fn today_done_detail(answers: usize, minutes: u32) -> String {
    if minutes == 0 {
        format!("{answers} jawaban hari ini.")
    } else {
        format!("{answers} jawaban dalam {minutes} menit.")
    }
}
pub const BAND_NEXT_TOMORROW: &str = "Kartu berikutnya besok";
pub fn leech_banner_title(count: usize) -> String {
    format!("{count} kartu lemah")
}
pub fn err_save_backup_cards(e: impl Display) -> String {
    format!("Gagal menyimpan kartu dari backup: {e}")
}
pub const DETAIL_STATUS: &str = "Status belajar";
pub const DETAIL_NEVER_PRACTICED: &str = "Belum pernah dilatih";
pub const DETAIL_NOT_SCHEDULED: &str = "Sudah hafal. Tidak dijadwalkan ulang.";
pub const DETAIL_KANJI_IN_WORD: &str = "Kanji di kata ini";
pub const MONTHS_SHORT: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "Mei", "Jun", "Jul", "Agu", "Sep", "Okt", "Nov", "Des",
];
pub const PROGRESS_PARTICLES: &str = "Partikel";
pub const PROGRESS_PARTICLE_WEAKEST: &str = "Latih terlemah";
/// `ahead` is the number of local days until the review; zero or less means today.
pub fn next_review(ahead: i64, weekday: &str, day: u32, month: &str) -> String {
    match ahead {
        ..=0 => "Jadwal ulang: hari ini".to_string(),
        1 => format!("Jadwal ulang: besok ({weekday}, {day} {month})"),
        n => format!("Jadwal ulang: {n} hari lagi ({weekday}, {day} {month})"),
    }
}
pub fn particle_name(particle: &str) -> String {
    format!("Partikel {particle}")
}
pub fn particle_score(correct: u32, total: u32) -> String {
    let pct = (correct * 100 + total / 2).checked_div(total).unwrap_or(0);
    format!("{correct} dari {total} benar · {pct}%")
}
pub const HEAT_LESS: &str = "Sedikit";
pub const HEAT_MORE: &str = "Banyak";
pub const HEAT_DAY_MON: &str = "Sen";
pub const HEAT_DAY_WED: &str = "Rab";
pub const HEAT_DAY_FRI: &str = "Jum";
pub fn verb_group(v: kotodama_core::conjugation::VerbClass) -> &'static str {
    use kotodama_core::conjugation::VerbClass;
    match v {
        VerbClass::Godan => "Golongan 1 · godan",
        VerbClass::Ichidan => "Golongan 2 · ichidan",
        VerbClass::Suru | VerbClass::Kuru => "Golongan 3 · tak beraturan",
    }
}
pub fn heat_label(active: usize, days: usize) -> String {
    format!("{active} hari latihan dalam {days} hari terakhir")
}
pub fn retention_with_target(pct: u8, target: u8, n: u32) -> String {
    format!("{pct}% dari {n} jawaban · target FSRS {target}%")
}
pub fn retention_plain(pct: u8, n: u32) -> String {
    format!("{pct}% dari {n} jawaban")
}

/// Formats a count with Indonesian thousands separators (`1819` -> `1.819`).
pub fn fmt_num(n: usize) -> String {
    let digits = n.to_string();
    let mut out = String::with_capacity(digits.len() + digits.len() / 3);
    for (i, ch) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push('.');
        }
        out.push(ch);
    }
    out
}

// Screen text moved out of main.rs.
pub const KANA_GROUP_NAME_BASIC: &str = "Dasar";
pub const KANA_GROUP_NAME_DAKUTEN: &str = "Dakuten";
pub const KANA_GROUP_NAME_YOON: &str = "Yōon";
pub const LESSON_EYEBROW_OTHER: &str = "Koleksi kotoba";
pub const MNEMONIC_TAG_VISUAL: &str = "Gambaran arti";
pub const MNEMONIC_TAG_READING: &str = "Cara ingat bacaan";
pub const AI_BATCH_NOTHING: &str = "Semua kartu di sini sudah memiliki Cerita Saya.";
pub const AI_NO_VALID_CARDS: &str = "DeepSeek tidak mengembalikan kartu yang valid.";
pub const AI_EXAMPLE_SAVED: &str = "Contoh kalimat tersimpan.";
pub const LESSON_NAME_OTHER: &str = "Koleksi Kotoba";
pub const CAB_CANCEL_SELECT: &str = "Batal pilih";
pub const CAB_UNMARK: &str = "Belum Hafal";
pub const CAB_RESET_SELECTION: &str = "Reset";
pub const CAB_SELECT_ALL: &str = "Semua";
pub const BROWSE_PARTICLE: &str = "Pola";
pub const GRAMMAR_EYEBROW: &str = "Konjugasi dan pola kalimat";
pub const GRAMMAR_EMPTY: &str = "Belum ada kata kerja atau kata sifat di pilihan kartu ini.";
pub const AI_BATCH_STOP: &str = "Hentikan";
pub const KANJI_CTA_N5: &str = "Latih kanji N5";
pub const KANJI_CTA_N4: &str = "Latih kanji N4";
pub const KANJI_CTA_ALL: &str = "Latih semua kanji";
pub const KANJI_STORY_N5: &str = "Cerita AI kanji N5";
pub const KANJI_STORY_N4: &str = "Cerita AI kanji N4";
pub const KANJI_STORY_ALL: &str = "Cerita AI semua kanji";
pub const LEVEL_ALL: &str = "Semua";
pub const KANJI_FILTER_ALL: &str = "Semua";
pub const AI_STORY_REGENERATE: &str = "Buat ulang cerita AI";
pub const PARTICLE_EYEBROW: &str = "Partikel N5";
pub const PARTICLE_CTA: &str = "Latih partikel";
pub const PARTICLE_AI_ROW: &str = "Buat soal baru dengan AI";
pub const PARTICLE_AI_ROW_SUB: &str = "Kalimat baru dari kata yang sudah kamu pelajari";
pub const PARTICLE_AI_GO: &str = "Buat";
// Pola tab, levels N4 and up.
pub const CONJ_N4_ROW: &str = "Konjugasi bentuk N4";
pub const CONJ_N4_ROW_SUB: &str = "Potensial, pasif, kausatif, ば";
pub const PATTERN_MISSING_BODY: &str =
    "Pola berasal dari paket data Nihongo to Japan yang kamu pasang sendiri.";
pub const PATTERN_AI_ROW: &str = "Buat soal isi kalimat dengan AI";
pub const PATTERN_AI_ROW_SUB: &str = "Dari pola yang sudah kamu pelajari";
pub const PATTERN_AI_NONE: &str = "Latih dulu beberapa pola, lalu buat soalnya.";
pub fn pattern_missing_title(level: &str) -> String {
    format!("Pola {level} belum terpasang")
}
pub fn pattern_title(level: &str) -> String {
    format!("Pola {level}")
}
pub fn pattern_count(count: usize) -> String {
    format!("{} pola", fmt_num(count))
}
pub fn pattern_mastered(mastered: usize, total: usize) -> String {
    format!("{} dari {} dikuasai", fmt_num(mastered), fmt_num(total))
}
pub fn pattern_source(lessons: usize) -> String {
    format!("Dari paket Nihongo to Japan · {lessons} pelajaran")
}
pub fn pattern_drill(level: &str) -> String {
    format!("Latih pola {level}")
}
pub const CONJ_ROW: &str = "Konjugasi";
pub const CONJ_ROW_SUB: &str = "Bentuk ます、て、ない、た";
pub const PATTERN_ROW: &str = "Pola kalimat";
pub const PATTERN_ROW_SUB: &str = "〜たい、〜てください, dan lainnya";
pub const ROW_PRACTICE: &str = "Latih";
pub const PARTICLE_AI_EYEBROW: &str = "Soal partikel baru (DeepSeek)";
pub const PARTICLE_AI_FOCUS_PLACEHOLDER: &str = "Fokus opsional (mis. に vs で, を, waktu)…";
pub const PARTICLE_AI_BUSY: &str = "Membuat soal AI…";
pub const PARTICLE_AI_SUBMIT: &str = "Buat & simpan";
pub const PARTICLE_GUIDE_EYEBROW: &str = "Panduan 12 partikel N5";
pub const LESSON_CTA: &str = "Latih bab ini";
pub fn lesson_name(num: impl Display) -> String {
    format!("Pelajaran {num}")
}
pub fn lesson_stats(total: impl Display, mastered: impl Display) -> String {
    format!("{total} kata · {mastered} dikuasai")
}
pub const LESSON_NAV_LABEL: &str = "Pindah pelajaran";
pub const LESSON_PREV: &str = "Pelajaran sebelumnya";
pub const LESSON_NEXT: &str = "Pelajaran berikutnya";
pub const LESSON_LEGEND_MASTERED: &str = "Dikuasai";
pub const LESSON_LEGEND_LEARNING: &str = "Belajar";
pub const LESSON_LEGEND_NEW: &str = "Baru";
pub const LESSON_MARK_ALL: &str = "Tandai semua hafal";
pub const LESSON_MARK_ALL_SUB: &str = "Untuk kata yang sudah kamu tahu";
pub const LESSON_ROW_PICK: &str = "Pilih";
pub const LESSON_ROW_OPEN: &str = "Buka";
pub const LESSON_ROW_MAKE: &str = "Buat";
pub const LESSON_AI_ROW: &str = "Tambah kartu (AI)";
pub const LESSON_AI_ROW_SUB: &str = "Kartu baru dari kata di pelajaran ini";
pub const LESSON_AI_COUNT_5: &str = "5 kartu";
pub const LESSON_AI_COUNT_10: &str = "10 kartu";
pub const LESSON_AI_HINT_PLACEHOLDER: &str = "mis. percakapan di stasiun";
pub const AI_CONTACTING: &str = "Menghubungi DeepSeek…";
pub const LESSON_AI_SUBMIT: &str = "Buat kartu";
pub const STAGE_NEW: &str = "Baru";
pub const STAGE_MASTERED: &str = "Dikuasai";
pub const STAGE_LEARNING: &str = "Sedang belajar";
/// Learning label that says what the stage dots mean (`stage` is 1..=5).
pub fn stage_learning(stage: u8) -> String {
    format!("Tahap {stage} dari 5")
}
pub const DETAIL_PREV: &str = "Sebelumnya";
pub const DETAIL_NEXT: &str = "Berikutnya";
pub const ACTION_LISTEN: &str = "Dengar";
pub const DETAIL_USER_NOTE_EMPTY: &str = "Belum ada. Tulis dengan kata-katamu sendiri.";
pub const DETAIL_USER_NOTE_WRITE: &str = "Tulis";
pub const DETAIL_BUILTIN_STORY_SHOW: &str = "Lihat cerita bawaan";
pub const DETAIL_BUILTIN_STORY_HIDE: &str = "Sembunyikan cerita bawaan";
pub const FURIGANA_HINT_SMART: &str =
    "Ketuk kalimat untuk melihat furigana kanji yang sudah kamu hafal.";
pub const FURIGANA_HINT_TAP: &str = "Ketuk kalimat untuk melihat furigana.";
pub const ACTION_CLOSE: &str = "Tutup";
pub const DRILL_TARGET_KANJI: &str = "Kanji target";
pub const DRILL_PARTICLE_BADGE: &str = "Partikel N5";
pub const DRILL_PARTICLE_NOTE: &str = "Catatan partikel";
pub const DRILL_PARTICLE_CLOZE_BADGE: &str = "Partikel";
pub const DRILL_CONJ_BADGE: &str = "Konjugasi";
pub const DRILL_PATTERN_BADGE: &str = "Pola N5";
/// Deck pattern questions carry their level in the guid; the built-in bank is N5.
pub fn pattern_badge(guid: &str) -> &'static str {
    [
        ("_N3_", "Pola N3"),
        ("_N2_", "Pola N2"),
        ("_N1_", "Pola N1"),
    ]
    .into_iter()
    .find(|(mark, _)| guid.contains(mark))
    .map_or(DRILL_PATTERN_BADGE, |(_, label)| label)
}
pub const DRILL_GRAMMAR_NOTE: &str = "Catatan bentuk";
pub fn confuser_ai_sub(right: &str, wrong: &str) -> String {
    format!("Bandingkan {right} dengan {wrong}")
}
pub const CONFUSER_SAVED: &str = "Trik pembeda disimpan ke Cerita Saya.";
pub const CONFUSER_SAVE: &str = "Simpan ke Cerita Saya";
pub const CONFUSER_AI_BUSY: &str = "Membuat trik pembeda AI…";
pub const CONFUSER_AI: &str = "Cara membedakan (AI)";
pub const QUIT_TITLE: &str = "Keluar dari latihan?";
pub const QUIT_BODY: &str = "Jawabanmu tersimpan. Sesi ini bisa dilanjutkan dari Beranda.";
pub const QUIT_CONTINUE: &str = "Lanjutkan latihan";
pub const QUIT_SAVE: &str = "Keluar";
pub const SUMMARY_DONE: &str = "Latihan selesai";
pub const SUMMARY_FREE_NOTE: &str = "Latihan bebas tidak mengubah jadwal ulang";
pub const SUMMARY_BACK_LESSON: &str = "Kembali ke pelajaran";
pub const SUMMARY_BACK_BROWSE: &str = "Kembali ke Telusuri";
pub const SUMMARY_AGAIN_LESSON: &str = "Latih bab ini lagi";
pub const SUMMARY_AGAIN_GROUP: &str = "Latih grup ini lagi";
pub const SUMMARY_AGAIN_PARTICLE: &str = "Latih partikel lagi";
pub const SUMMARY_AGAIN_CONJ: &str = "Latih konjugasi lagi";
pub const SUMMARY_AGAIN_PATTERN: &str = "Latih pola lagi";
pub const SUMMARY_HOME: &str = "Ke Beranda";
pub const VOICE_SAMPLE_JA: &str = "こんにちは、おはようございます。";
pub const VOICE_SAMPLE_ID: &str = "Selamat pagi, tetap semangat belajar bahasa Jepang.";
pub const SRS_FSRS: &str = "FSRS";
pub const SRS_CLASSIC: &str = "Klasik";
pub const ANSWER_TYPING: &str = "Ketik";
pub const ANSWER_CHOICE: &str = "Pilihan";
pub const FOLD_CLOSE: &str = "Tutup";
pub const SETTINGS_AI: &str = "AI (DeepSeek)";
pub const FOLD_ACTIVE: &str = "Aktif";
pub const FOLD_OPTIONAL: &str = "Opsional";
pub const API_KEY_MISSING: &str = "Isi API key dulu.";
pub const AI_TESTING: &str = "Menguji…";
pub const CSV_PICK: &str = "Pilih .csv";
pub const COMMUTE_PHASE_JP: &str = "Memutar bahasa Jepang";
pub const COMMUTE_PHASE_PAUSE: &str = "Giliranmu menirukan";
pub const COMMUTE_PHASE_ID: &str = "Memutar artinya";
pub const COMMUTE_PHASE_EXAMPLE_JP: &str = "Memutar contoh kalimat";
pub const COMMUTE_PHASE_EXAMPLE_ID: &str = "Memutar arti kalimat";
pub const COMMUTE_PHASE_PAUSED: &str = "Dijeda";
pub const COMMUTE_PHASE_WAITING: &str = "Menyiapkan suara…";
pub const COMMUTE_PHASE_READY: &str = "Siap diputar";
pub const COMMUTE_EMPTY_ACTIVE: &str = "Belum ada kartu aktif di playlist ini.";
pub const ACTION_BACK: &str = "Kembali";
pub const COMMUTE_DOWNLOAD_VOICE: &str = "Unduh suara";
pub const COMMUTE_EMPTY: &str = "Belum ada kartu di playlist ini.";
pub const ACTION_PREVIOUS: &str = "Sebelumnya";
pub const ACTION_NEXT: &str = "Berikutnya";
pub const COMMUTE_STOP: &str = "⏹ Stop";
pub const COMMUTE_FROM_START: &str = "Mulai dari #1";
pub const COMMUTE_BACKGROUND_NOTE: &str = "Layar boleh mati. Kendalikan dari tombol intercom helm.";
pub const COMMUTE_SOURCE: &str = "Sumber";
pub const COMMUTE_SOURCE_LEARNED: &str = "Dipelajari";
pub const COMMUTE_SOURCE_LESSON: &str = "Per bab";
pub const COMMUTE_SOURCE_LEECH: &str = "Lemah";
pub const COMMUTE_OPTIONS: &str = "Audio dan jeda";
pub const COMMUTE_RATE_JA: &str = "Kecepatan suara Jepang";
pub const COMMUTE_RATE_ID: &str = "Kecepatan suara Indonesia";
pub const COMMUTE_PAUSE: &str = "Jeda untuk menirukan";
pub const COMMUTE_PAUSE_2: &str = "2 dtk";
pub const COMMUTE_PAUSE_2_5: &str = "2.5 dtk";
pub const COMMUTE_PAUSE_3: &str = "3 dtk";
pub const COMMUTE_PAUSE_4: &str = "4 dtk";
pub const COMMUTE_REPEAT: &str = "Ulang bahasa Jepang · Timer berhenti";
pub const COMMUTE_REPEAT_1: &str = "1x JP";
pub const COMMUTE_REPEAT_2: &str = "2x JP";
pub const COMMUTE_TIMER_OFF: &str = "Off";
pub const COMMUTE_EXAMPLES: &str = "Ikut bacakan kalimat contoh";
pub const COMMUTE_SHUFFLE: &str = "Acak urutan playlist";
pub const COMMUTE_VOICES: &str = "Suara Jepang & Indonesia";
pub const COMMUTE_CHANGE: &str = "Ganti ▸";
pub const CSV_FIX_ERRORS: &str = "Perbaiki error CSV sebelum impor.";
pub const COMMUTE_MINI_ACTIVE: &str = "Mode Motor aktif";
pub const KNOWN_ONE_TITLE: &str = "Tandai kartu sudah hafal?";
pub const KNOWN_ONE_BODY: &str =
    "Kartu ini tidak akan muncul lagi di latihan. Bisa dibatalkan kapan saja.";
pub const KNOWN_MANY_BODY: &str =
    "Kartu yang dipilih tidak akan muncul lagi di latihan. Bisa dibatalkan kapan saja.";
pub const UNKNOWN_ONE_TITLE: &str = "Batalkan status hafal?";
pub const UNKNOWN_ONE_BODY: &str = "Kartu kembali jadi kartu baru dan muncul lagi di latihan.";
pub const UNKNOWN_MANY_BODY: &str =
    "Kartu yang dipilih kembali jadi kartu baru dan muncul lagi di latihan.";
pub const ACTION_CANCEL: &str = "Batal";
pub fn lesson_eyebrow(num: impl Display) -> String {
    format!("PELAJARAN {num}")
}
pub fn err_open_db(e: impl Display) -> String {
    format!("Gagal membuka database lokal: {e}")
}
pub fn err_save_settings(e: impl Display) -> String {
    format!("Gagal menyimpan pengaturan: {e}")
}
pub fn particle_ai_saved(added: impl Display) -> String {
    format!("{added} soal partikel AI baru tersimpan untuk latihan offline!")
}
pub fn ai_batch_interrupted(saved_total: impl Display, e: impl Display) -> String {
    format!("AI berhenti di tengah jalan ({saved_total} tersimpan): {e}")
}
pub fn ai_batch_stopped(saved_total: impl Display) -> String {
    format!("Dihentikan. {saved_total} cerita sudah tersimpan.")
}
pub fn ai_batch_saved(saved_total: impl Display) -> String {
    format!("{saved_total} cerita baru tersimpan.")
}
pub fn err_save_ai_cards(e: impl Display) -> String {
    format!("Gagal menyimpan kartu AI: {e}")
}
pub fn marked_known_count(cnt: impl Display) -> String {
    format!("{cnt} kartu ditandai hafal.")
}
pub fn unmarked_known_count(cnt: impl Display) -> String {
    format!("Tanda hafal dibatalkan untuk {cnt} kartu.")
}
pub fn err_save_local(e: impl Display) -> String {
    format!("Gagal menyimpan ke HP, perubahan ini bisa hilang saat aplikasi ditutup. ({e})")
}
pub fn err_save_known(e: impl Display) -> String {
    format!("Gagal menyimpan tanda hafal: {e}")
}
pub fn err_csv_rejected(e: impl Display) -> String {
    format!("CSV ditolak: {e}")
}
pub fn err_csv_pick(e: impl Display) -> String {
    format!("Gagal memilih CSV: {e}")
}
pub fn err_csv_save(e: impl Display) -> String {
    format!("Gagal menyimpan kartu CSV: {e}")
}
pub fn err_csv_export(e: impl Display) -> String {
    format!("Ekspor CSV gagal: {e}")
}
pub fn err_export(e: impl Display) -> String {
    format!("Ekspor gagal: {e}")
}
pub fn err_backup_json(e: impl Display) -> String {
    format!("Gagal membuat JSON backup: {e}")
}
pub fn backup_merged(added_count: impl Display) -> String {
    format!("Backup digabung: {added_count} riwayat baru.")
}
pub fn err_backup_rejected(e: impl Display) -> String {
    format!("Backup ditolak: {e}")
}
pub fn err_file_pick(e: impl Display) -> String {
    format!("Gagal memilih berkas: {e}")
}
pub fn question_count(count: impl Display) -> String {
    format!("{count} soal")
}
pub fn card_count(total: impl Display) -> String {
    format!("{total} kartu")
}
pub fn selected_count(count: impl Display) -> String {
    format!("{count} dipilih")
}
pub fn ai_batch_progress(done: impl Display, total: impl Display) -> String {
    format!("{done} dari {total} kartu")
}
pub fn drill_group_cta(script: impl Display, group: impl Display) -> String {
    format!("Latih {script} · {group}")
}
pub fn mastered_ratio(mastered: impl Display, total: impl Display) -> String {
    format!("{mastered}/{total} hafal")
}
pub fn learning_extra(learning: impl Display) -> String {
    format!("· +{learning} belajar")
}
pub fn mark_all_known(count: impl Display) -> String {
    format!("Hafal semua ({count})")
}
pub fn unmark_all_known(count: impl Display) -> String {
    format!("Batalkan hafal ({count})")
}
pub fn kanji_story_missing(count: impl Display) -> String {
    format!("Cerita AI kanji ({count})")
}
pub fn particle_bank_with_ai(total: impl Display, custom: impl Display) -> String {
    format!("{total} soal isi partikel dalam kalimat (36 bawaan, {custom} dari AI).")
}
pub fn particle_bank(total: impl Display) -> String {
    format!("{total} soal isi partikel dalam kalimat.")
}
pub fn particle_reading(romaji: impl Display) -> String {
    format!("dibaca {romaji}")
}
pub fn learning_plus(learning: impl Display) -> String {
    format!("+{learning} belajar")
}
pub fn lesson_story_label(lesson: impl Display) -> String {
    format!("Cerita AI {lesson}")
}
pub fn story_missing(count: impl Display) -> String {
    format!("Cerita AI ({count})")
}
pub fn mark_known_count(count: impl Display) -> String {
    format!("Tandai hafal ({count})")
}
pub fn unmark_known_count(count: impl Display) -> String {
    format!("Batalkan hafal ({count})")
}
pub fn review_totals(reviews: impl Display, wrong: impl Display) -> String {
    format!("Dilatih {reviews} kali, salah {wrong} kali")
}
pub fn retention_line(retention: impl Display, stability: impl Display) -> String {
    format!("Peluang masih ingat {retention}% · tahan {stability:.1} hari")
}
pub const FEEDBACK_ANSWER_LABEL: &str = "Jawaban";
pub const FEEDBACK_CHOICE_LABEL: &str = "Pilihanmu";
pub const FEEDBACK_TYPED_LABEL: &str = "Ketikanmu";
/// Big figure and its unit for the summary board: "1 dari 3" over "benar".
pub fn score_parts(correct: impl Display, total: impl Display) -> (String, &'static str) {
    (format!("{correct} dari {total}"), "benar")
}
pub fn retry_wrong(count: impl Display) -> String {
    format!("Ulangi {count} kartu salah")
}
pub fn csv_card_summary(count: impl Display) -> String {
    format!("{count} kartu CSV")
}
pub fn card_count_plain(count: impl Display) -> String {
    format!("{count} kartu")
}
pub fn csv_delete_confirm(count: impl Display) -> String {
    format!("Hapus {count} kartu CSV? Riwayat latihan tetap ada.")
}
pub fn err_commute_start(e: impl Display) -> String {
    format!("Gagal memulai Mode Motor: {e}")
}
pub fn commute_heard(count: impl Display) -> String {
    format!("Sudah didengar: {count} kartu (minimal 5 untuk menjaga streak)")
}
pub fn commute_resume_from(number: impl Display) -> String {
    format!("Lanjut dari kata #{number}")
}
pub fn commute_options_summary(
    ja_rate: impl Into<f64>,
    id_rate: impl Into<f64>,
    pause_ms: impl Into<f64>,
) -> String {
    let (ja, id, pause) = (ja_rate.into(), id_rate.into(), pause_ms.into() / 1000.0);
    format!("{ja:.1}× JP · {id:.1}× ID · {pause:.1} dtk").replace('.', ",")
}
pub fn csv_draft_summary(kb: impl Display, rows: impl Display, lessons: impl Display) -> String {
    format!("{kb} KB · {rows} baris data · {lessons} pelajaran")
}
pub fn csv_guid(guid: impl Display) -> String {
    format!("GUID: {guid}")
}
pub fn csv_import_count(count: impl Display) -> String {
    format!("Impor {count} kartu")
}
pub fn csv_added(count: impl Display) -> String {
    format!("{count} kartu ditambahkan")
}
pub fn known_many_title(count: impl Display) -> String {
    format!("Tandai {count} kartu sudah hafal?")
}
pub fn known_many_ok(count: impl Display) -> String {
    format!("Tandai {count} hafal")
}
pub fn unknown_many_title(count: impl Display) -> String {
    format!("Batalkan status hafal {count} kartu?")
}
pub fn unknown_many_ok(count: impl Display) -> String {
    format!("Batalkan {count} kartu")
}

// Automatic weekly backup (v0.11.0).
pub const AUTO_BACKUP_TOGGLE: &str = "Backup otomatis mingguan";
pub const AUTO_BACKUP_NOW: &str = "Backup sekarang";
pub const AUTO_BACKUP_NOTE: &str =
    "Tersimpan di folder Dokumen/Kotodama, 3 berkas terakhir. API key tidak ikut.";
pub const AUTO_BACKUP_NEVER: &str = "Belum pernah backup otomatis.";
pub const AUTO_BACKUP_OK: &str = "Backup tersimpan di Dokumen/Kotodama.";

pub const UPDATE_TOGGLE: &str = "Cek pembaruan saat dibuka";
pub const UPDATE_NOTE: &str =
    "Aplikasi menanyakan rilis terbaru ke GitHub. Tidak ada data latihan yang dikirim.";
pub const UPDATE_CHECK_NOW: &str = "Cek pembaruan sekarang";
pub const UPDATE_DOWNLOAD: &str = "Unduh pembaruan";
pub const UPDATE_HOW: &str =
    "APK diunduh lewat browser. Buka berkasnya, lalu pilih Pasang. Progres tetap tersimpan.";
pub const UPDATE_NONE: &str = "Belum ada versi yang lebih baru.";
pub const UPDATE_FAILED: &str = "Gagal mengecek pembaruan. Periksa internet, lalu coba lagi.";
pub fn update_available(version: &str) -> String {
    format!("Versi {version} sudah tersedia")
}

pub fn auto_backup_last(day: u32, month: &str, year: i64) -> String {
    format!("Backup terakhir: {day} {month} {year}")
}

pub fn err_auto_backup(e: impl Display) -> String {
    format!("Backup otomatis gagal: {e}. Coba Ekspor backup secara manual.")
}

// JLPT target date (v0.11.0).
pub const JLPT_EYEBROW: &str = "Target ujian JLPT";
pub fn jlpt_date_label(level: &str) -> String {
    format!("Tanggal ujian {level}")
}
pub const JLPT_PICK_HINT: &str =
    "Isi tanggal ujian untuk melihat hitung mundur dan laju kartu baru.";
pub const JLPT_CLEAR: &str = "Hapus target";
pub fn jlpt_missing(levels: &str) -> String {
    format!(
        "Belum ada kartu {levels}. Kosakatanya bisa ditambah dari CSV di Data dan backup; kanji baru sampai N4."
    )
}
pub const DATE_PICK: &str = "Pilih tanggal";
pub const DATE_PREV_MONTH: &str = "Bulan sebelumnya";
pub const DATE_NEXT_MONTH: &str = "Bulan berikutnya";
pub fn month_title(month: u32, year: i64) -> String {
    let m = MONTHS_SHORT
        .get((month as usize).wrapping_sub(1))
        .copied()
        .unwrap_or("");
    format!("{m} {year}")
}

pub fn jlpt_countdown(days: i64) -> String {
    match days {
        0 => "Hari ujian".to_string(),
        d if d < 0 => "Tanggal ujian sudah lewat".to_string(),
        d => format!("{d} hari lagi"),
    }
}

pub fn jlpt_remaining(unstudied: usize, total: usize) -> String {
    format!(
        "{} dari {} kartu belum dipelajari",
        fmt_num(unstudied),
        fmt_num(total)
    )
}

pub fn jlpt_pace(per_day: usize, current: usize) -> String {
    format!(
        "Perlu sekitar {} kartu baru per hari. Pengaturanmu sekarang {}.",
        fmt_num(per_day),
        fmt_num(current)
    )
}

pub const JLPT_ALL_SEEN: &str = "Semua kartu di level ini sudah pernah dipelajari.";

// Mistaken pairs (v0.11.0).
pub const PROGRESS_PAIRS: &str = "Sering tertukar";

pub fn confused_pair(card: &str, other: &str) -> String {
    format!("{card} dikira {other}")
}

// Motor mode question and answer (v0.11.0).
pub const COMMUTE_QUIZ: &str = "Tanya jawab (arti dulu)";
pub const COMMUTE_FOLLOW_LABEL: &str = "Cara putar";
pub const COMMUTE_FOLLOW_OFF: &str = "Dengar saja";
pub const COMMUTE_FOLLOW_ON: &str = "Ikut bacakan";
pub const COMMUTE_FOLLOW_HINT: &str = "Ikut bacakan hanya disarankan saat berhenti.";
pub const COMMUTE_PHASE_ASK: &str = "Memutar pertanyaan";
pub const COMMUTE_PHASE_ANSWER: &str = "Giliranmu menjawab";
pub const COMMUTE_QUIZ_HIDDEN: &str = "Apa bahasa Jepangnya?";

// Private study pack (v0.11.3).
pub const PACK_INSTALL: &str = "Pasang paket pribadi (CSV)";
pub const PACK_PICK: &str = "Buka";
pub const PACK_REMOVE: &str = "Hapus paket pribadi";
pub const PACK_NOTE: &str = "Arti dan contoh dari berkasmu menimpa kartu bawaan, dan kata yang belum ada ditambahkan. Hanya tersimpan di HP ini dan tidak ikut backup. Satu berkas per level (N5 sampai N1).";
pub const PACK_DECK_ONLY: &str = "Hanya kata dari deckku";
pub const PACK_DECK_ONLY_NOTE: &str = "Kotoba bawaan yang tidak ada di deck disembunyikan, hanya untuk level yang berkasnya terpasang. Progresnya tidak dihapus.";
pub const PACK_REPICK: &str = "Pilih ulang berkas CSV agar kata khusus deckmu ikut ditambahkan.";
pub const PACK_NONE: &str = "Belum ada paket terpasang.";
pub const PACK_REMOVED: &str = "Paket dihapus. Kartu kembali ke data bawaan.";

pub fn pack_status(levels: &str, updated: usize, added: usize) -> String {
    format!(
        "Terpasang: {levels} · {} kartu diperbarui · {} kata tambahan",
        fmt_num(updated),
        fmt_num(added)
    )
}

pub fn err_pack(e: impl Display) -> String {
    format!("Paket gagal dipasang: {e}")
}

pub fn session_counter(current: impl Display, total: impl Display) -> String {
    format!("{current} dari {total}")
}

pub const FB_STORY_SUB: &str = "Tulis cara mengingatnya dengan kata-katamu sendiri";
pub fn fb_story_for(term: impl Display) -> String {
    format!("Cerita Saya untuk {term}")
}
pub fn fb_story_sub_vs(other: impl Display) -> String {
    format!("Tulis cara membedakannya dari {other}")
}

pub fn weak_top(term: &str) -> String {
    format!("Paling sering: {term}")
}
pub fn weak_top_confused(term: &str, other: &str) -> String {
    format!("Paling sering: {term} tertukar dengan {other}")
}
pub fn other_levels_line(level: &str, kotoba: (usize, usize), kanji: (usize, usize)) -> String {
    format!(
        "{level}: {} dari {} kotoba, {} dari {} kanji",
        fmt_num(kotoba.0),
        fmt_num(kotoba.1),
        fmt_num(kanji.0),
        fmt_num(kanji.1)
    )
}

pub const KANJI_ORDER_NOTE: &str = "Urutan kartu fisik";
pub const KANJI_MARK_ALL_SUB: &str = "Untuk kanji yang sudah kamu tahu";
pub fn mastered_of(total: usize) -> String {
    format!("dari {} dikuasai", fmt_num(total))
}

pub const BROWSE_BY_READING: &str = "urut bacaan";
pub fn guide_range(first: char, last: char) -> String {
    if first == last {
        first.to_string()
    } else {
        format!("{first} – {last}")
    }
}
pub fn missed_confused(meaning: &str, other: &str) -> String {
    format!("{meaning} · tertukar dengan {other}")
}

pub const COMMUTE_VOICE_ROW: &str = "Suara offline";
pub const COMMUTE_VOICE_READY: &str = "Jepang, Indonesia";
pub const LESSON_HELP_ROW: &str = "Bantuan AI";
pub fn lesson_help_sub(words: usize) -> String {
    format!(
        "Tambah kartu, buat cerita untuk {} kata di pelajaran ini",
        fmt_num(words)
    )
}
pub fn position_of(position: usize, total: usize) -> String {
    format!("{position} dari {total}")
}

// AI sheets and screens (A1 to A6).
pub const DETAIL_STORY_CHANGE: &str = "Ubah";
pub fn meaning_and_reading(meaning: &str, reading: &str) -> String {
    if reading.is_empty() {
        meaning.to_string()
    } else {
        format!("{meaning} · {reading}")
    }
}
pub fn ai_help_title(term: &str) -> String {
    format!("Bantuan AI untuk {term}")
}
pub const AI_HELP_STORY: &str = "Buat cerita";
pub const AI_HELP_STORY_SUB: &str = "Draf untuk Cerita Saya. Kamu cek dulu sebelum disimpan.";
pub const AI_HELP_EXAMPLE: &str = "Buat contoh kalimat";
pub const AI_HELP_EXAMPLE_SUB: &str = "Kalimat pendek beserta artinya";
pub const AI_HELP_CONFUSE: &str = "Cara membedakan";
pub fn ai_help_confuse_sub(other: &str) -> String {
    format!("Dengan kata yang sering tertukar: {other}")
}
pub const AI_HELP_FINE: &str =
    "Memakai API key DeepSeek-mu. Kata, bacaan, dan arti kartu ini dikirim ke DeepSeek.";
pub const AI_KEY_SHEET_TITLE: &str = "Butuh API key DeepSeek";
pub const AI_KEY_SHEET_BODY: &str =
    "Bantuan AI memakai key DeepSeek milikmu. Pasang sekali di Pengaturan, lalu kembali ke sini.";
pub const AI_KEY_SHEET_OPEN: &str = "Buka Pengaturan AI";
pub const AI_KEY_DELETE_TITLE: &str = "Hapus API key?";
pub const AI_KEY_DELETE_BODY: &str = "Fitur AI berhenti sampai kamu memasang key lagi. Cerita dan kartu yang sudah tersimpan tetap ada.";
pub const AI_DRAFT_TAB: &str = "Draf dari DeepSeek";
pub const AI_DRAFT_REDO: &str = "Buat ulang";
pub const AI_DRAFT_HINT: &str = "Ubah sesukamu. Baru tersimpan setelah kamu menekan Simpan.";
pub const AI_DRAFT_SAVE: &str = "Simpan ke Cerita Saya";
pub const AI_DRAFT_DISCARD: &str = "Buang draf";
pub const AI_KEY_FIELD: &str = "API key DeepSeek";
pub const AI_CONNECTED: &str = "Tersambung";
pub const AI_NOT_TESTED: &str = "Belum dites";
pub const AI_TEST_AGAIN: &str = "Tes lagi";
pub const AI_SETTINGS_INTRO: &str =
    "Fitur AI tidak wajib. Tanpa key, semua latihan tetap jalan tanpa internet.";
pub const AI_KNOW_TAB: &str = "Yang perlu kamu tahu";
pub const AI_KNOW_LOCAL: &str = "Key hanya disimpan di HP ini dan tidak ikut Backup JSON.";
pub const AI_KNOW_SENT: &str = "Saat kamu memakai fitur AI, data kartu yang diminta dikirim ke DeepSeek. Biayanya ditagih DeepSeek ke akunmu.";
pub const AI_OFFLINE: &str =
    "Tidak ada internet. Bantuan AI butuh koneksi; latihan tetap bisa jalan.";
pub const AI_BAD_REPLY: &str = "Jawaban DeepSeek tidak bisa dipakai. Coba lagi.";
pub const AI_CARDS_TITLE: &str = "Tambah kartu";
pub const AI_CARDS_THEME: &str = "Tema";
pub const OPTIONAL_HINT: &str = "(opsional)";
pub const AI_CARDS_COUNT: &str = "Jumlah";
pub fn ai_cards_result(lesson: &str) -> String {
    format!("Hasil · {lesson}")
}
pub const AI_CARDS_EXISTS: &str = "Sudah ada di bab";
pub fn ai_cards_save(n: usize) -> String {
    format!("Simpan {n} kartu ke bab")
}
pub const AI_CARDS_AGAIN: &str = "Buat lagi";
pub const AI_BATCH_TITLE: &str = "Cerita AI";
/// The batch label without the screen title it starts with: "Cerita AI kanji N5" reads "Kanji N5".
pub fn batch_heading(label: &str) -> String {
    let rest = label.strip_prefix(AI_BATCH_TITLE).unwrap_or(label).trim();
    let mut chars = rest.chars();
    chars
        .next()
        .map(|c| c.to_uppercase().chain(chars).collect())
        .unwrap_or_default()
}
pub const AI_BATCH_SUB: &str = "Membuat cerita untuk kata yang belum punya Cerita Saya.";
pub const AI_BATCH_SAVED: &str = "Tersimpan";
pub const AI_BATCH_NOW: &str = "Sedang dibuat";
pub const AI_BATCH_WAIT: &str = "Menunggu";
pub const AI_BATCH_NONE: &str = "Belum dibuat";
pub const AI_BATCH_KEEP: &str = "Cerita yang sudah tersimpan tetap ada.";
pub const AI_BATCH_SEE: &str = "Lihat";
pub const ACTION_DONE: &str = "Selesai";
pub fn count_of(done: usize, total: usize) -> String {
    format!("{done} dari {total}")
}

#[cfg(test)]
mod tests {
    #[test]
    fn fmt_num_groups_thousands() {
        assert_eq!(super::fmt_num(0), "0");
        assert_eq!(super::fmt_num(307), "307");
        assert_eq!(super::fmt_num(1819), "1.819");
        assert_eq!(super::fmt_num(1_234_567), "1.234.567");
    }
}
