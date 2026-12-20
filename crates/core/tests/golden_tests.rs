use kotodama_core::anki_csv::{export_cards_csv, parse_anki_csv};
use kotodama_core::backup::{export_backup, merge_reviews, parse_backup};
use kotodama_core::card::{Card, Kind, QType, ReviewEvent, SessionKind};
use kotodama_core::drill::{
    DrillConfig, DrillQuestion, SessionState, advance_session, build_free_practice_session,
    build_missed_review_session, build_session, make_mark_known_event, new_cards_learned_today,
    submit_answer, submit_typed_answer,
};
use kotodama_core::load_kana_seed;
use kotodama_core::srs::SrsMode;
use kotodama_core::srs::{
    INTERVAL_DAYS, MASTERED_STAGE, MAX_STAGE, MS_PER_DAY, derive_state, due_day_start,
    local_day_index,
};
use kotodama_core::streak::compute_streak;
use std::collections::{BTreeMap, HashSet};

fn ev(guid: &str, ts: i64, correct: u8, srs_counted: u8, sid: &str) -> ReviewEvent {
    ReviewEvent {
        card_guid: guid.to_string(),
        ts,
        correct,
        qtype: "kana_to_romaji".to_string(),
        hinted: 0,
        srs_counted,
        session_id: sid.to_string(),
    }
}

#[test]
fn golden_kana_seed_is_exact_208_unique_guids() {
    let cards = load_kana_seed().expect("load 208 kana cards");
    assert_eq!(cards.len(), 208);

    let guids: HashSet<&str> = cards.iter().map(|c| c.guid.as_str()).collect();
    assert_eq!(guids.len(), 208, "all kana guids must be unique");

    let hira = cards
        .iter()
        .filter(|c| c.kana_script_tag() == Some("hiragana"))
        .count();
    let kata = cards
        .iter()
        .filter(|c| c.kana_script_tag() == Some("katakana"))
        .count();
    assert_eq!(hira, 104);
    assert_eq!(kata, 104);
}

#[test]
fn golden_srs_progression_reset_cap_and_retry_ignored() {
    let base = 1_700_000_000_000_i64;
    let g = "kotodama:kana:hira:あ";

    // New card
    let st0 = derive_state::<ReviewEvent>(&[], base);
    assert_eq!(st0.stage, 0);
    assert!(st0.is_new);
    assert!(!st0.is_due);
    assert!(st0.due_at.is_none());

    // 1st correct -> stage 1, due +1 day
    let e1 = ev(g, base, 1, 1, "s1");
    let st1 = derive_state(std::slice::from_ref(&e1), base);
    assert_eq!(st1.stage, 1);
    assert_eq!(st1.due_at, Some(due_day_start(base, INTERVAL_DAYS[0], 0)));
    assert!(!st1.mastered);

    // 2nd & 3rd correct -> stage 3 (mastered), due +7 days
    let e2 = ev(g, base + MS_PER_DAY, 1, 1, "s2");
    let e3 = ev(g, base + 4 * MS_PER_DAY, 1, 1, "s3");
    let st3 = derive_state(&[e1.clone(), e2.clone(), e3.clone()], base + 4 * MS_PER_DAY);
    assert_eq!(st3.stage, MASTERED_STAGE);
    assert!(st3.mastered);
    assert_eq!(
        st3.due_at,
        Some(due_day_start(base + 4 * MS_PER_DAY, INTERVAL_DAYS[2], 0))
    );

    // Wrong answer resets stage to 1, due +1 day
    let t_wrong = base + 12 * MS_PER_DAY;
    let e4_wrong = ev(g, t_wrong, 0, 1, "s4");
    // Retry right after with srs_counted = 0 MUST be ignored for stage & due_at
    let e4_retry = ev(g, t_wrong + 5_000, 1, 0, "s4");
    let st_after_wrong = derive_state(
        &[
            e1.clone(),
            e2.clone(),
            e3.clone(),
            e4_wrong.clone(),
            e4_retry.clone(),
        ],
        t_wrong + 10_000,
    );
    assert_eq!(st_after_wrong.stage, 1);
    assert_eq!(st_after_wrong.due_at, Some(due_day_start(t_wrong, 1, 0)));
    assert!(!st_after_wrong.is_due);

    // Next day: now due!
    let st_due = derive_state(
        &[
            e1.clone(),
            e2.clone(),
            e3.clone(),
            e4_wrong.clone(),
            e4_retry,
        ],
        t_wrong + MS_PER_DAY,
    );
    assert!(st_due.is_due);

    // Cap at MAX_STAGE (5)
    let many_correct: Vec<ReviewEvent> = (0..8)
        .map(|i| ev(g, base + i * MS_PER_DAY, 1, 1, &format!("cap{i}")))
        .collect();
    let st_max = derive_state(&many_correct, base + 10 * MS_PER_DAY);
    assert_eq!(st_max.stage, MAX_STAGE);
    assert_eq!(
        st_max.due_at,
        Some(due_day_start(base + 7 * MS_PER_DAY, INTERVAL_DAYS[4], 0))
    );
}

#[test]
fn golden_chapter_session_new_cards_follow_daily_quota() {
    use kotodama_core::drill::build_subset_srs_session;
    let cards = load_kana_seed().expect("kana");
    let chapter: Vec<_> = cards.iter().skip(10).take(12).cloned().collect();
    let now = 1_795_700_000_000_i64;
    // Two other cards were already introduced today.
    let revs = vec![
        ev(&cards[0].guid, now - 60_000, 1, 1, "t"),
        ev(&cards[1].guid, now - 50_000, 1, 1, "t"),
    ];
    let sess = build_subset_srs_session(
        &chapter,
        &cards,
        &revs,
        SessionKind::Kana,
        now,
        20,
        3,
        "ch".into(),
        SrsMode::Classic,
        false,
        420,
        5,
    )
    .expect("chapter session");
    assert_eq!(sess.questions.len(), 12, "over-quota cards are still asked");
    let counted = sess.questions.iter().filter(|q| !q.practice).count();
    assert_eq!(counted, 3, "5 per day minus 2 already introduced");
}

#[test]
fn golden_study_day_turns_at_four_for_quota_and_streak() {
    use kotodama_core::drill::new_cards_learned_today;
    const HOUR: i64 = 3_600_000;
    let tz = 420; // WIB
    let midnight = 20_442 * MS_PER_DAY - i64::from(tz) * 60_000;
    // 23:00 and 01:00 the next night are one study day.
    let evs = [
        ev("a", midnight + 23 * HOUR, 1, 1, "s1"),
        ev("b", midnight + MS_PER_DAY + HOUR, 1, 1, "s2"),
    ];
    let next_morning = midnight + MS_PER_DAY + 10 * HOUR;
    assert_eq!(compute_streak(&evs, next_morning, tz, &[]), 1);
    assert_eq!(new_cards_learned_today(&evs, next_morning, tz), 0);
    assert_eq!(
        new_cards_learned_today(&evs, midnight + MS_PER_DAY + 3 * HOUR, tz),
        2
    );
}

#[test]
fn golden_due_at_starts_study_day_at_four_local() {
    use kotodama_core::srs::derive_state_with_mode;
    const HOUR: i64 = 3_600_000;
    let tz = 420; // WIB
    // 00:00 WIB of some local day.
    let midnight = 20_442 * MS_PER_DAY - i64::from(tz) * 60_000;
    let g = "kotodama:kana:hira:あ";
    for mode in [SrsMode::Classic, SrsMode::Fsrs] {
        // Answered 21:00: due at 04:00 on a later morning, never at 21:00.
        let night = [ev(g, midnight + 21 * HOUR, 1, 1, "n")];
        let next_four = midnight + MS_PER_DAY + 4 * HOUR;
        let due = derive_state_with_mode(&night, next_four, mode, tz)
            .due_at
            .unwrap_or(0);
        assert!(due >= next_four, "{mode:?} due before the next morning");
        assert_eq!((due - next_four) % MS_PER_DAY, 0, "{mode:?} not at 04:00");
        assert!(!derive_state_with_mode(&night, due - 1, mode, tz).is_due);
        assert!(derive_state_with_mode(&night, due, mode, tz).is_due);
        // Answered 02:00 still belongs to the previous study day: due at 04:00 today.
        let late = [ev(g, midnight + 2 * HOUR, 0, 1, "l")];
        let st = derive_state_with_mode(&late, midnight + 2 * HOUR, mode, tz);
        assert_eq!(
            st.due_at,
            Some(midnight + 4 * HOUR),
            "{mode:?} late-night answer"
        );
    }
}

#[test]
fn golden_streak_respects_local_timezone_and_yesterday() {
    // UTC+7 (420 min): 2026-11-27 00:30 WIB = 2026-11-26 17:30 UTC
    let tz = 420;
    let day0 = 1_795_700_000_000_i64;
    let events = vec![
        ev("a", day0 - 2 * MS_PER_DAY, 1, 1, "s1"),
        ev("a", day0 - MS_PER_DAY, 1, 1, "s2"),
        ev("a", day0, 1, 1, "s3"),
    ];
    assert_eq!(compute_streak(&events, day0, tz, &[]), 3);
    // Yesterday still counts as active streak
    assert_eq!(compute_streak(&events, day0 + MS_PER_DAY, tz, &[]), 3);
    // Missing 2 days breaks streak
    assert_eq!(compute_streak(&events, day0 + 2 * MS_PER_DAY, tz, &[]), 0);
}

#[test]
fn golden_drill_deterministic_no_dup_options_ji_zu_safe_and_retry() {
    let cards = load_kana_seed().expect("load kana");
    let cfg = DrillConfig {
        session_size: 20,
        new_per_day: 20,
        tz_offset_minutes: 420,
        ..DrillConfig::default()
    };
    let now = 1_795_700_000_000_i64;

    let s1 = build_session(
        &cards,
        &[],
        SessionKind::Kana,
        now,
        &cfg,
        42,
        "sess1".into(),
    )
    .expect("session 1");
    let s2 = build_session(
        &cards,
        &[],
        SessionKind::Kana,
        now,
        &cfg,
        42,
        "sess1".into(),
    )
    .expect("session 2");
    assert_eq!(s1, s2, "same seed must produce identical session");
    assert_eq!(s1.questions.len(), 20);

    // Check every question has 4 unique option labels, 1 correct, and ji/zu rule holds
    for q in &s1.questions {
        assert_eq!(q.options.len(), 4);
        let uniq: HashSet<&str> = q.options.iter().map(|o| o.label.as_str()).collect();
        assert_eq!(uniq.len(), 4, "duplicate option label in {:?}", q);
        assert_eq!(q.options.iter().filter(|o| o.is_correct).count(), 1);
        if q.qtype == QType::RomajiToKana {
            for opt in &q.options {
                assert!(!matches!(opt.label.as_str(), "ぢ" | "づ" | "ヂ" | "ヅ"));
            }
        }
    }

    // Wrong answer appends 1 retry at end with srs_counted = 0,
    // guaranteed DIFFERENT correct option position, and flipped qtype
    let mut sess = s1;
    let prev_correct_idx = sess.questions[0]
        .options
        .iter()
        .position(|o| o.is_correct)
        .expect("prev correct");
    let prev_qtype = sess.questions[0].qtype;
    let wrong_idx = sess.questions[0]
        .options
        .iter()
        .position(|o| !o.is_correct)
        .expect("wrong option");
    let (ok, first_ev) =
        submit_answer(&mut sess, wrong_idx, now + 1000, &cards, 777).expect("submit");
    assert!(!ok);
    assert_eq!(first_ev.srs_counted, 1);
    assert_eq!(sess.questions.len(), 21);
    assert!(sess.questions[20].is_retry);

    let retry_correct_idx = sess.questions[20]
        .options
        .iter()
        .position(|o| o.is_correct)
        .expect("retry correct");
    assert_ne!(
        retry_correct_idx, prev_correct_idx,
        "retry must move correct answer to a different position"
    );
    assert_ne!(
        sess.questions[20].qtype, prev_qtype,
        "retry should flip kana qtype when non-ambiguous"
    );

    // Jump to retry question and answer correctly -> srs_counted must be 0
    advance_session(&mut sess);
    sess.current_index = 20;
    let (ok2, retry_ev) =
        submit_answer(&mut sess, retry_correct_idx, now + 2000, &cards, 888).expect("retry");
    assert!(ok2);
    assert_eq!(retry_ev.srs_counted, 0);
    advance_session(&mut sess);
    assert!(sess.finished);
}

#[test]
fn golden_backup_round_trip_and_merge_dedupe() {
    let base = 1_795_700_000_000_i64;
    let g = "kotodama:kana:hira:あ";
    let reviews = vec![
        ev(g, base, 1, 1, "s1"),
        ev(g, base + MS_PER_DAY, 1, 1, "s2"),
    ];
    let mut settings = BTreeMap::new();
    settings.insert("new_per_day".to_string(), "10".to_string());

    let json = export_backup(
        "2026-11-28T00:00:00Z".into(),
        "0.2.0".into(),
        settings.clone(),
        reviews.clone(),
        vec![],
        vec![],
    )
    .expect("export");

    let parsed = parse_backup(&json).expect("parse");
    assert_eq!(parsed.settings, settings);
    assert_eq!(parsed.reviews, reviews);

    // Derived SRS state identical after round-trip
    assert_eq!(
        derive_state(&reviews, base + 5 * MS_PER_DAY),
        derive_state(&parsed.reviews, base + 5 * MS_PER_DAY)
    );

    // Merge deduplicates identical (card_guid, ts, session_id)
    let merged = merge_reviews(&reviews, &parsed.reviews);
    assert_eq!(merged.len(), 2);

    // Reject unknown format/version
    assert!(
        parse_backup(r#"{"format":"other","version":1,"exported_at":"","app_version":""}"#)
            .is_err()
    );
    assert!(
        parse_backup(
            r#"{"format":"kotodama-backup","version":99,"exported_at":"","app_version":""}"#
        )
        .is_err()
    );
}

const SAMPLE_ANKI_CSV: &str = r#"#columns:Front,Back,Tags,Deck,GUID
"<div><ruby>学生<rt>がくせい</rt></ruby></div><div>gakusei</div>","<div>pelajar, mahasiswa</div>","N5","NTJ::Pelajaran 05 Salam","g_gakusei_1"
"<div><ruby>学生<rt>がくせい</rt></ruby></div><div>gakusei</div>","<div>pelajar, mahasiswa</div>","N5","NTJ::Pelajaran 05 Salam","g_gakusei_dup"
"<div><ruby>先生<rt>せんせい</rt></ruby></div><div>sensei</div>","<div>guru, dosen</div>","N5","NTJ::Pelajaran 05 Salam","g_sensei"
"<div><ruby>学校<rt>がっこう</rt></ruby></div><div>gakkou</div>","<div>sekolah</div>","N5","NTJ::Pelajaran 05 Salam","g_gakkou"
"<div><ruby>日本<rt>にほん</rt></ruby></div><div>nihon</div>","<div>Jepang</div>","N5","NTJ::Pelajaran 05 Salam","g_nihon"
"<div>ありがとう</div><div>arigatou</div>","<div>terima kasih</div>","N5","NTJ::Pelajaran 06 Dasar","g_arigatou"
"#;

#[test]
fn golden_anki_csv_parses_sample_fixture() {
    let preview = parse_anki_csv(SAMPLE_ANKI_CSV, "Sample N5").expect("parse sample csv");
    assert_eq!(preview.total_rows, 6);
    assert_eq!(preview.unique_cards, 5);
    assert_eq!(preview.merged_duplicates, 1);
    assert_eq!(preview.lessons_count, 2);
    assert!(preview.errors.is_empty(), "errors: {:?}", preview.errors);

    // Spot check kanji + <ruby> card 学生
    let gakusei = preview
        .cards
        .iter()
        .find(|c| c.term == "学生")
        .expect("gakusei card");
    assert_eq!(gakusei.term, "学生");
    assert_eq!(gakusei.reading_kana, "がくせい");
    assert_eq!(gakusei.reading_romaji, "gakusei");
    assert_eq!(gakusei.display_meaning(), "pelajar, mahasiswa");

    // Round-trip CSV export produces valid header + 5 data lines
    let exported = export_cards_csv(&preview.cards);
    assert!(exported.starts_with("GUID,Kind,Term,"));
    assert_eq!(exported.lines().count(), 6);

    // Dangerous HTML is rejected per row
    let bad = "#columns:Front,Back,Tags,Deck,GUID\n\"<div><script>alert(1)</script></div>\",\"<div>x</div>\",t,d,g1\n";
    let bad_res = parse_anki_csv(bad, "bad").expect("parse bad");
    assert_eq!(bad_res.errors.len(), 1);
    assert_eq!(bad_res.unique_cards, 0);
}

#[test]
fn golden_free_practice_never_counts_for_srs() {
    let cards = load_kana_seed().expect("load kana");
    let now = 1_795_700_000_000_i64;
    let mut sess =
        build_free_practice_session(&cards, &[], SessionKind::Kana, now, 10, 99, "fp1".into())
            .expect("free practice");
    assert_eq!(sess.questions.len(), 10);
    let (_, ev) = submit_answer(&mut sess, 0, now + 500, &cards, 123).expect("answer");
    assert_eq!(
        ev.srs_counted, 0,
        "free practice must record srs_counted = 0"
    );
}

#[test]
fn golden_mark_known_and_leech_and_single_card_session() {
    use kotodama_core::drill::{
        build_leech_session, build_single_card_session, make_mark_known_event,
    };

    let cards = load_kana_seed().expect("load kana");
    let now = 1_795_700_000_000_i64;
    let g0 = cards[0].guid.clone();
    let g1 = cards[1].guid.clone();

    // mark_known jumps straight to MAX_STAGE (5/5 full dots, v0.8.2)
    let mk = make_mark_known_event(g0.clone(), now);
    let st_mk = derive_state(&[mk], now);
    assert_eq!(st_mk.stage, kotodama_core::srs::MAX_STAGE);
    assert!(st_mk.mastered);

    // 2 consecutive wrong answers mark card as leech -> picked by build_leech_session
    let leech_evs = vec![
        ev(&g1, now - 2000, 0, 1, "ls1"),
        ev(&g1, now - 1000, 0, 1, "ls2"),
    ];
    let st_leech = derive_state(&leech_evs, now);
    assert!(st_leech.is_leech);

    let ls = build_leech_session(&cards, &leech_evs, now, 10, 7, "leech1".into())
        .expect("leech session");
    assert_eq!(ls.questions.len(), 1);
    assert_eq!(ls.questions[0].card_guid, g1);

    // Single-card session has 1 question with is_retry=true
    let sc =
        build_single_card_session(&cards[0], &cards, now, 11, "sc1".into()).expect("single card");
    assert_eq!(sc.questions.len(), 1);
    assert!(sc.questions[0].is_retry);
}

#[test]
fn golden_reset_due_and_lesson_scoped_drill() {
    use kotodama_core::drill::{
        build_lesson_free_session, build_lesson_srs_session, make_mark_known_event,
        make_reset_due_event,
    };

    let preview = parse_anki_csv(SAMPLE_ANKI_CSV, "Sample N5").expect("parse sample");
    let all_kotoba = preview.cards;
    let lesson_cards: Vec<_> = all_kotoba
        .iter()
        .filter(|c| c.tags.iter().any(|t| t.starts_with("Pelajaran 05")))
        .cloned()
        .collect();
    assert!(!lesson_cards.is_empty());

    let now = 1_795_700_000_000_i64;
    let g0 = lesson_cards[0].guid.clone();

    // Mark known -> stage 3, not due; then reset_due -> stage 1, immediately due, total_wrong stays 0
    let mk = make_mark_known_event(g0.clone(), now - 10_000);
    let rd = make_reset_due_event(g0.clone(), now - 1_000);
    let st = derive_state(&[mk, rd], now);
    assert_eq!(st.stage, 1);
    assert!(st.is_due, "reset_due must make card immediately due");
    assert_eq!(st.total_wrong, 0, "reset_due must not inflate total_wrong");
    assert!(!st.is_leech);

    // Lesson SRS session selects only cards from lesson_cards and counts for SRS
    let srs_sess = build_lesson_srs_session(
        &lesson_cards,
        &all_kotoba,
        &[],
        now,
        20,
        42,
        "les_srs_1".into(),
    )
    .expect("lesson srs");
    assert_eq!(srs_sess.questions.len(), lesson_cards.len().min(20));
    let lesson_guids: HashSet<&str> = lesson_cards.iter().map(|c| c.guid.as_str()).collect();
    for q in &srs_sess.questions {
        assert!(lesson_guids.contains(q.card_guid.as_str()));
        assert!(!q.is_retry);
        assert_eq!(q.options.len(), 4);
    }

    // Lesson Free session marks all questions is_retry = true (srs_counted = 0)
    let free_sess =
        build_lesson_free_session(&lesson_cards, &all_kotoba, now, 10, 77, "fp_les_1".into())
            .expect("lesson free");
    assert_eq!(free_sess.questions.len(), lesson_cards.len().min(10));
    assert!(free_sess.questions.iter().all(|q| q.is_retry));
}

#[test]
fn golden_m2_content_bundle_kanji_deck_order_and_in_word_reading() {
    use kotodama_core::card::{Kind, QType};
    use kotodama_core::parse_content_json;

    let raw = include_str!("../../app/assets/content.json");
    let cards = parse_content_json(raw).expect("parse content.json");
    assert_eq!(cards.len(), 1819);

    let kana_cnt = cards.iter().filter(|c| c.kind == Kind::Kana).count();
    let kanji_cnt = cards.iter().filter(|c| c.kind == Kind::Kanji).count();
    let kotoba_cnt = cards.iter().filter(|c| c.kind == Kind::Kotoba).count();
    assert_eq!(kana_cnt, 208);
    assert_eq!(kanji_cnt, 307);
    assert_eq!(kotoba_cnt, 1304);

    // Unique GUIDs invariant (CP2.2)
    let unique: HashSet<&str> = cards.iter().map(|c| c.guid.as_str()).collect();
    assert_eq!(unique.len(), cards.len());

    // Kanji drill follows physical card deck_order (D-018: #1 一, #2 二, #3 三...)
    let now = 1_795_700_000_000_i64;
    let cfg = DrillConfig {
        session_size: 10,
        new_per_day: 10,
        tz_offset_minutes: 420,
        ..DrillConfig::default()
    };
    let sess = build_session(
        &cards,
        &[],
        SessionKind::Kanji,
        now,
        &cfg,
        42,
        "k_m2_1".into(),
    )
    .expect("kanji session");
    assert_eq!(sess.questions.len(), 10);
    assert_eq!(sess.questions[0].card_guid, "kotodama:kanji:一");
    assert_eq!(sess.questions[1].card_guid, "kotodama:kanji:二");
    assert_eq!(sess.questions[2].card_guid, "kotodama:kanji:三");
    assert!(
        sess.questions
            .iter()
            .any(|q| q.qtype == QType::KanjiInWordReading),
        "Kanji session should include at least one KanjiInWordReading question (D-017)"
    );
    for q in &sess.questions {
        assert_eq!(q.options.len(), 4);
        let uniq_opts: HashSet<&str> = q.options.iter().map(|o| o.label.as_str()).collect();
        assert_eq!(uniq_opts.len(), 4);
    }
}

#[test]
fn golden_m3_furigana_parser_and_listening_session() {
    use kotodama_core::card::QType;
    use kotodama_core::drill::build_listening_session;
    use kotodama_core::furigana::{parse_furigana, strip_furigana};
    use kotodama_core::parse_content_json;

    let segs = parse_furigana("もうスミスさんに{会|あ}われましたね。");
    assert_eq!(segs.len(), 3);
    assert_eq!(segs[0].base, "もうスミスさんに");
    assert_eq!(segs[0].reading, None);
    assert_eq!(segs[1].base, "会");
    assert_eq!(segs[1].reading.as_deref(), Some("あ"));
    assert_eq!(segs[2].base, "われましたね。");
    assert_eq!(
        strip_furigana("もうスミスさんに{会|あ}われましたね。"),
        "もうスミスさんに会われましたね。"
    );

    let raw = include_str!("../../app/assets/content.json");
    let cards = parse_content_json(raw).expect("parse content.json");
    let now = 1_795_700_000_000_i64;
    let cfg = kotodama_core::drill::DrillConfig {
        session_size: 10,
        new_per_day: 3,
        ..Default::default()
    };
    let sess = build_listening_session(&cards, &[], now, &cfg, 123, "listen_1".into())
        .expect("listening session");
    assert_eq!(sess.questions.len(), 10);
    // Only the daily new-card quota counts toward SRS.
    assert_eq!(sess.questions.iter().filter(|q| !q.practice).count(), 3);

    // A word learned a minute ago is not due, so hearing it again does not move its stage.
    let learned = sess.questions[0].card_guid.clone();
    let revs = [ev(&learned, now - 60_000, 1, 1, "s0")];
    let spent = kotodama_core::drill::DrillConfig {
        new_per_day: 0,
        ..cfg
    };
    let mut again = build_listening_session(&cards, &revs, now, &spent, 5, "listen_2".into())
        .expect("practice listening session");
    assert!(again.questions.iter().all(|q| q.practice));
    assert_eq!(again.questions[0].card_guid, learned);
    let wrong = again.questions[0]
        .options
        .iter()
        .position(|o| !o.is_correct)
        .expect("wrong option");
    let (_, event) =
        kotodama_core::drill::submit_answer(&mut again, wrong, now, &cards, 1).expect("answer");
    assert_eq!(event.srs_counted, 0);
    assert_eq!(again.wrong_guids, vec![learned]);
    for q in &sess.questions {
        assert_eq!(q.qtype, QType::Listening);
        assert_eq!(q.options.len(), 4);
    }
}

#[test]
fn golden_m4_corrupt_imports_never_panic_or_corrupt_state() {
    use kotodama_core::parse_content_json;

    // 1. Corrupt / truncated JSON backup returns explicit Err
    assert!(parse_backup("").is_err());
    assert!(parse_backup("{broken json").is_err());
    assert!(parse_backup("[]").is_err());

    // 2. Corrupt content.json returns explicit Err
    assert!(parse_content_json("{not valid").is_err());

    // 3. Malformed / empty / XSS CSV never panics and isolates errors cleanly
    let empty_csv = parse_anki_csv("", "empty").expect("empty csv ok");
    assert_eq!(empty_csv.unique_cards, 0);

    let bad_csv = "#columns:Front,Back,Tags,Deck,GUID\n\"<img src=x onerror=alert(1)>\",\"arti\",tag,deck,g1\n\"ok\",\"\",\"tag\",\"deck\",\"g2\"\n";
    let res = parse_anki_csv(bad_csv, "bad").expect("bad csv handled");
    assert_eq!(res.unique_cards, 0);
    assert_eq!(res.errors.len(), 2);
}

#[test]
fn golden_v060_fsrs_interval_growth_and_lapse_recovery() {
    use kotodama_core::srs::{SrsMode, derive_state_with_mode};

    let t0 = 1_795_700_000_000_i64;
    // 1. First correct answer initializes FSRS stability > 1 day and retrievability ~100%
    let e1 = vec![ev("kanji:学", t0, 1, 1, "s1")];
    let st1 = derive_state_with_mode(&e1, t0, SrsMode::Fsrs, 0);
    assert!(st1.stability_days.unwrap_or(0.0) >= 2.0);
    assert_eq!(st1.retrievability_pct, Some(100));
    assert!(!st1.is_due);

    // 2. Subsequent timely correct reviews grow stability smoothly to mastered
    let e3 = vec![
        ev("kanji:学", t0, 1, 1, "s1"),
        ev("kanji:学", t0 + 2 * MS_PER_DAY, 1, 1, "s2"),
        ev("kanji:学", t0 + 7 * MS_PER_DAY, 1, 1, "s3"),
        ev("kanji:学", t0 + 18 * MS_PER_DAY, 1, 1, "s4"),
    ];
    let st3 = derive_state_with_mode(&e3, t0 + 18 * MS_PER_DAY, SrsMode::Fsrs, 0);
    assert!(
        st3.mastered,
        "FSRS should reach mastered after consistent reviews"
    );
    assert!(st3.stability_days.unwrap_or(0.0) > 10.0);

    // 3. Lapse drops stability proportionally but recovers cleanly on next successes (no ease hell)
    let mut e_lapse = e3;
    e_lapse.push(ev("kanji:学", t0 + 35 * MS_PER_DAY, 0, 1, "s5"));
    let st_lapse = derive_state_with_mode(&e_lapse, t0 + 35 * MS_PER_DAY, SrsMode::Fsrs, 0);
    assert!(st_lapse.stability_days.unwrap_or(99.0) < st3.stability_days.unwrap_or(0.0));
    assert_eq!(st_lapse.total_wrong, 1);

    e_lapse.push(ev("kanji:学", t0 + 37 * MS_PER_DAY, 1, 1, "s6"));
    e_lapse.push(ev("kanji:学", t0 + 42 * MS_PER_DAY, 1, 1, "s7"));
    let st_rec = derive_state_with_mode(&e_lapse, t0 + 42 * MS_PER_DAY, SrsMode::Fsrs, 0);
    assert!(
        st_rec.stability_days.unwrap_or(0.0) > st_lapse.stability_days.unwrap_or(0.0) * 1.5,
        "FSRS should recover stability smoothly after lapse"
    );
}

#[test]
fn golden_v060_romaji_ime_and_answer_check() {
    use kotodama_core::romaji_ime::{
        check_reading_answer, romaji_to_hiragana_final, romaji_to_hiragana_live,
    };

    assert_eq!(romaji_to_hiragana_live("gakusei"), "がくせい");
    assert_eq!(romaji_to_hiragana_live("gakkou"), "がっこう");
    assert_eq!(romaji_to_hiragana_live("konnichiwa"), "こんいちわ");
    assert_eq!(romaji_to_hiragana_live("konnnichiwa"), "こんにちわ");
    assert_eq!(romaji_to_hiragana_live("shashin"), "しゃしn");
    assert_eq!(romaji_to_hiragana_final("shashin"), "しゃしん");
    assert_eq!(romaji_to_hiragana_live("kitte"), "きって");
    assert_eq!(romaji_to_hiragana_live("tsukue"), "つくえ");
    assert_eq!(romaji_to_hiragana_live("n'"), "ん");

    assert!(check_reading_answer("gakusei", "がくせい"));
    assert!(check_reading_answer("ガクセイ", "がくせい"));
    assert!(check_reading_answer("shashin", "しゃしん"));
    assert!(check_reading_answer("sensei", "せんせい"));
    assert!(!check_reading_answer("gakko", "がっこう"));

    // A typed answer may follow the romaji the card shows, even where IME rules read it otherwise.
    let raw = include_str!("../../app/assets/content.json");
    let cards = kotodama_core::parse_content_json(raw).expect("parse content.json");
    for (term, typed, ok) in [
        ("女", "onna", true),
        ("コーヒー", "koohii", true),
        ("こんにちは", "konnichiwa", true),
        ("女", "onnna", true),
        ("女", "otoko", false),
    ] {
        let card = cards
            .iter()
            .find(|c| c.term == term && c.kind == kotodama_core::card::Kind::Kotoba)
            .expect(term);
        let mut sess = SessionState {
            session_id: "t".into(),
            kind: SessionKind::Kotoba,
            started_at: 0,
            questions: vec![DrillQuestion {
                card_guid: card.guid.clone(),
                qtype: kotodama_core::card::QType::TermToReading,
                prompt: card.term.clone(),
                prompt_sub: String::new(),
                answer: card.reading_kana.clone(),
                options: Vec::new(),
                is_retry: false,
                practice: false,
                cloze_translation: None,
                grammar_tip: None,
                allow_typing: true,
                intro_before: Vec::new(),
            }],
            current_index: 0,
            correct_count: 0,
            wrong_guids: Vec::new(),
            finished: false,
            answered: false,
        };
        let (got, _) = submit_typed_answer(&mut sess, typed, 1, &cards, 1).expect("typed");
        assert_eq!(got, ok, "{term} {typed}");
    }
}

#[test]
fn golden_v060_cloze_sentence_stage2_and_kanji_components() {
    use kotodama_core::card::{Kind, QType};
    use kotodama_core::parse_content_json;

    let raw = include_str!("../../app/assets/content.json");
    let cards = parse_content_json(raw).expect("parse content.json");

    // 1. All 307 Kanji cards must have curated Indonesian components
    let kanji_cards: Vec<_> = cards.iter().filter(|c| c.kind == Kind::Kanji).collect();
    assert_eq!(kanji_cards.len(), 307);
    let with_comp = kanji_cards
        .iter()
        .filter(|c| !c.components.is_empty())
        .count();
    assert_eq!(with_comp, 307, "All 307 Kanji N5-N4 must have components");

    // 2. Stage 2+ Kotoba with example_jp containing term produces QType::ClozeSentence
    let now = 1_795_700_000_000_i64;
    let kotoba_with_ex: Vec<_> = cards
        .iter()
        .filter(|c| {
            c.kind == Kind::Kotoba
                && c.example_jp
                    .as_deref()
                    .is_some_and(|ex| kotodama_core::furigana::strip_furigana(ex).contains(&c.term))
        })
        .take(20)
        .collect();
    assert!(kotoba_with_ex.len() >= 10);

    let mut stage2_reviews = Vec::new();
    for c in &kotoba_with_ex {
        // Two correct reviews spaced so card is stage 2 and due now
        stage2_reviews.push(ev(&c.guid, now - 10 * MS_PER_DAY, 1, 1, "s1"));
        stage2_reviews.push(ev(&c.guid, now - 5 * MS_PER_DAY, 1, 1, "s2"));
    }

    let cfg = DrillConfig {
        session_size: 20,
        new_per_day: 0,
        tz_offset_minutes: 420,
        typing_mode: true,
        ..DrillConfig::default()
    };
    let sess = build_session(
        &cards,
        &stage2_reviews,
        SessionKind::Kotoba,
        now,
        &cfg,
        77,
        "v060_cloze".into(),
    )
    .expect("stage 2 kotoba session");

    let cloze_qs: Vec<_> = sess
        .questions
        .iter()
        .filter(|q| q.qtype == QType::ClozeSentence)
        .collect();
    assert!(
        !cloze_qs.is_empty(),
        "Stage 2+ Kotoba with example_jp should generate ClozeSentence questions"
    );
    for cq in cloze_qs {
        assert!(cq.prompt.contains("【 ＿＿ 】"));
        assert_eq!(cq.options.len(), 4);
    }

    // Verify Cloze preserves furigana on non-target words
    let blanked = kotodama_core::furigana::blank_term_preserving_furigana(
        "{私|わたし}は{学生|がくせい}です。",
        "学生",
    );
    assert_eq!(blanked, "{私|わたし}は【 ＿＿ 】です。");

    let typing_qs: Vec<_> = sess.questions.iter().filter(|q| q.allow_typing).collect();
    assert!(
        !typing_qs.is_empty(),
        "Stage 2+ session with typing_mode=true should enable allow_typing on reading questions"
    );
}

#[test]
fn golden_v070_mark_and_unmark_known_classic_fsrs_and_backup() {
    use kotodama_core::drill::{make_mark_known_event, make_unmark_known_event};
    use kotodama_core::srs::{SrsMode, derive_state_with_mode};

    let t0 = 1_795_800_000_000_i64;
    let guid = "kotodama:kanji:学".to_string();

    // 1. Mark known -> mastered in both Classic & FSRS
    let e_mark = make_mark_known_event(guid.clone(), t0);
    let st_c1 = derive_state_with_mode(std::slice::from_ref(&e_mark), t0, SrsMode::Classic, 0);
    let st_f1 = derive_state_with_mode(std::slice::from_ref(&e_mark), t0, SrsMode::Fsrs, 0);
    assert!(st_c1.mastered && st_c1.stage >= 3);
    assert!(st_f1.mastered && st_f1.stage >= 3);

    // 2. Unmark known -> reverts cleanly to Stage 0 (New), zero wrong count, not leech
    let e_unmark = make_unmark_known_event(guid.clone(), t0 + 1_000);
    let seq = vec![e_mark.clone(), e_unmark.clone()];
    let st_c2 = derive_state_with_mode(&seq, t0 + 2_000, SrsMode::Classic, 0);
    let st_f2 = derive_state_with_mode(&seq, t0 + 2_000, SrsMode::Fsrs, 0);
    assert_eq!(st_c2.stage, 0);
    assert!(st_c2.is_new && !st_c2.mastered && !st_c2.is_leech && st_c2.total_wrong == 0);
    assert_eq!(st_f2.stage, 0);
    assert!(st_f2.is_new && !st_f2.mastered && !st_f2.is_leech && st_f2.total_wrong == 0);

    // 3. Subsequent normal review after unmark grows normally
    let mut seq3 = seq.clone();
    seq3.push(ev(&guid, t0 + 5_000, 1, 1, "s_after"));
    let st_c3 = derive_state_with_mode(&seq3, t0 + 5_000, SrsMode::Classic, 0);
    let st_f3 = derive_state_with_mode(&seq3, t0 + 5_000, SrsMode::Fsrs, 0);
    assert_eq!(st_c3.stage, 1);
    assert!(!st_c3.is_new);
    assert!(!st_f3.is_new && st_f3.stability_days.unwrap_or(0.0) >= 2.0);

    // 4. Backup JSON round-trip preserves unmark_known cleanly
    let json = export_backup(
        "0.7.0".into(),
        "2026-11-29T12:00:00Z".into(),
        Default::default(),
        seq,
        Vec::new(),
        Vec::new(),
    )
    .expect("export backup");
    let parsed = parse_backup(&json).expect("parse backup");
    assert_eq!(parsed.reviews.len(), 2);
    assert_eq!(parsed.reviews[1].qtype, "unmark_known");
}

#[test]
fn golden_v080_has_studied_today_and_subset_srs() {
    use kotodama_core::drill::{
        build_subset_srs_session, has_studied_today, make_mark_known_event, make_reset_due_event,
        make_unmark_known_event, submit_answer,
    };
    use kotodama_core::srs::{MS_PER_DAY, SrsMode, derive_state_with_mode};

    let t0 = 1_795_800_000_000_i64; // local day T
    let tz = 420; // WIB UTC+7

    // 1. Manual mark/unmark/reset actions alone do NOT count as "studied today"
    let manual_only = vec![
        make_mark_known_event("kotodama:kotoba:k1".into(), t0),
        make_unmark_known_event("kotodama:kotoba:k1".into(), t0 + 1_000),
        make_reset_due_event("kotodama:kotoba:k2".into(), t0 + 2_000),
    ];
    assert!(!has_studied_today(&manual_only, t0 + 5_000, tz));

    // 2. A Free Practice drill (srs_counted = 0) DOES count as studied today
    let mut with_free = manual_only.clone();
    with_free.push(ev("kotodama:kotoba:k1", t0 + 10_000, 1, 0, "fp_1"));
    assert!(has_studied_today(&with_free, t0 + 12_000, tz));

    // 3. Yesterday's drill does NOT count as studied today
    let yesterday_only = vec![ev(
        "kotodama:kotoba:k1",
        t0 - MS_PER_DAY,
        1,
        1,
        "s_yesterday",
    )];
    assert!(!has_studied_today(&yesterday_only, t0, tz));

    // 4. mark_known permanently skips SRS even +365 days later in both Classic & FSRS
    let mk_only = vec![make_mark_known_event("kotodama:kanji:学".into(), t0)];
    let future_365 = t0 + 365 * MS_PER_DAY;
    let st_c_365 = derive_state_with_mode(&mk_only, future_365, SrsMode::Classic, 0);
    let st_f_365 = derive_state_with_mode(&mk_only, future_365, SrsMode::Fsrs, 0);
    assert!(st_c_365.mastered && st_c_365.due_at.is_none() && !st_c_365.is_due);
    assert!(st_f_365.mastered && st_f_365.due_at.is_none() && !st_f_365.is_due);

    // 5. build_subset_srs_session excludes mark_known cards and advances Stage 1 cards to Stage 2
    let cards = kotodama_core::load_kana_seed().expect("load seed");
    let subset_cards: Vec<_> = cards.iter().take(6).cloned().collect();
    let mut revs: Vec<ReviewEvent> = subset_cards
        .iter()
        .map(|c| ev(&c.guid, t0, 1, 1, "s_init"))
        .collect();
    revs.push(make_mark_known_event(
        subset_cards[0].guid.clone(),
        t0 + 100,
    ));

    // A minute later nothing is due, so the whole subset is practice and the schedule stays put.
    let early = build_subset_srs_session(
        &subset_cards,
        &cards,
        &revs,
        SessionKind::Kana,
        t0 + 60_000,
        10,
        42,
        "sub_0".into(),
        SrsMode::Classic,
        false,
        420,
        usize::MAX,
    )
    .expect("practice subset session");
    assert!(early.questions.iter().all(|q| q.practice));

    let due_at = t0 + 2 * MS_PER_DAY;
    let mut sess = build_subset_srs_session(
        &subset_cards,
        &cards,
        &revs,
        SessionKind::Kana,
        due_at,
        10,
        42,
        "sub_1".into(),
        SrsMode::Classic,
        false,
        420,
        usize::MAX,
    )
    .expect("subset SRS session should be built");

    assert_eq!(sess.questions.len(), 5);
    assert!(sess.questions.iter().all(|q| !q.is_retry && !q.practice));
    assert!(
        sess.questions
            .iter()
            .all(|q| q.card_guid != subset_cards[0].guid)
    );

    let target_guid = sess.questions[0].card_guid.clone();
    let correct_idx = sess.questions[0]
        .options
        .iter()
        .position(|o| o.is_correct)
        .unwrap();
    let (ok, new_ev) = submit_answer(&mut sess, correct_idx, due_at + 10_000, &cards, 99).unwrap();
    assert!(ok);
    assert_eq!(new_ev.srs_counted, 1);

    revs.push(new_ev);
    let card_revs: Vec<_> = revs
        .iter()
        .filter(|e| e.card_guid == target_guid)
        .cloned()
        .collect();
    let st = derive_state_with_mode(&card_revs, due_at + 10_000, SrsMode::Classic, 0);
    assert_eq!(st.stage, 2);

    // 6. If ALL cards in subset are marked known, build_subset_srs_session returns None
    let all_mk: Vec<ReviewEvent> = subset_cards
        .iter()
        .map(|c| make_mark_known_event(c.guid.clone(), t0 + 200))
        .collect();
    assert!(
        build_subset_srs_session(
            &subset_cards,
            &cards,
            &all_mk,
            SessionKind::Kana,
            t0 + 300,
            10,
            7,
            "sub_none".into(),
            SrsMode::Classic,
            false,
            420,
            usize::MAX,
        )
        .is_none()
    );
}

#[test]
fn golden_v081_kanji_tts_readings_extraction() {
    use kotodama_core::drill::extract_kanji_tts_readings;

    assert_eq!(
        extract_kanji_tts_readings("ひと-、ひと.つ · イチ、イツ"),
        vec!["ひとつ".to_string(), "イチ".to_string()]
    );
    assert_eq!(
        extract_kanji_tts_readings("ふた、ふた.つ、ふたたび · ニ、ジ"),
        vec!["ふた".to_string(), "ニ".to_string()]
    );
    assert_eq!(
        extract_kanji_tts_readings("まな.ぶ · ガク"),
        vec!["まなぶ".to_string(), "ガク".to_string()]
    );
    assert_eq!(extract_kanji_tts_readings("シ"), vec!["シ".to_string()]);
    assert!(extract_kanji_tts_readings("").is_empty());
}

#[test]
fn golden_v082_mark_known_full_stage5_excluded_everywhere_and_quota_safe() {
    use kotodama_core::drill::{
        build_free_practice_session, build_leech_session_with_mode, build_subset_srs_session,
        compute_home_summary, make_mark_known_event, prune_session_known_cards,
    };
    use kotodama_core::srs::{MAX_STAGE, SrsMode, derive_state_with_mode};
    use std::collections::HashSet;

    let cards = load_kana_seed().expect("load kana");
    let t0 = 1_795_900_000_000_i64;
    let hiragana: Vec<_> = cards
        .iter()
        .filter(|c| c.kana_script_tag() == Some("hiragana"))
        .cloned()
        .collect();
    assert_eq!(hiragana.len(), 104);

    // 1. Even a previously-leech card becomes Stage 5 (5/5), non-leech, due_at=None when marked known
    let g0 = hiragana[0].guid.clone();
    let seq = vec![
        ev(&g0, t0 - 3_000, 0, 1, "s1"),
        ev(&g0, t0 - 2_000, 0, 1, "s2"),
        make_mark_known_event(g0.clone(), t0 - 1_000),
    ];
    for mode in [SrsMode::Classic, SrsMode::Fsrs] {
        let st = derive_state_with_mode(&seq, t0, mode, 0);
        assert_eq!(st.stage, MAX_STAGE);
        assert!(st.mastered && st.due_at.is_none() && !st.is_due && !st.is_leech);
    }
    assert!(
        build_leech_session_with_mode(&cards, &seq, t0, 10, 1, "leech".into(), SrsMode::Classic, 0)
            .is_none()
    );

    // 2. Marking ALL 104 Hiragana known does NOT consume daily new quota for Katakana
    let all_hira_known: Vec<ReviewEvent> = hiragana
        .iter()
        .enumerate()
        .map(|(i, c)| make_mark_known_event(c.guid.clone(), t0 + i as i64))
        .collect();
    let cfg = DrillConfig {
        session_size: 20,
        new_per_day: 10,
        tz_offset_minutes: 420,
        ..DrillConfig::default()
    };
    let summary_all =
        compute_home_summary(&cards, &all_hira_known, SessionKind::Kana, t0 + 500, &cfg);
    assert_eq!(
        summary_all.new_remaining, 10,
        "mark_known must not exhaust daily new quota"
    );

    // 3. No Hiragana card appears in Free Practice, Subset SRS, or Daily SRS when all Hiragana are known
    assert!(
        build_free_practice_session(
            &hiragana,
            &all_hira_known,
            SessionKind::Kana,
            t0 + 500,
            20,
            11,
            "fp".into()
        )
        .is_none()
    );
    assert!(
        build_subset_srs_session(
            &hiragana,
            &cards,
            &all_hira_known,
            SessionKind::Kana,
            t0 + 500,
            20,
            11,
            "sub".into(),
            SrsMode::Classic,
            false,
            420,
            usize::MAX,
        )
        .is_none()
    );
    let mut sess = build_session(
        &cards,
        &all_hira_known,
        SessionKind::Kana,
        t0 + 500,
        &cfg,
        7,
        "s_kana".into(),
    )
    .expect("Katakana should still be available");
    let hira_guids: HashSet<String> = hiragana.iter().map(|c| c.guid.clone()).collect();
    assert!(
        sess.questions
            .iter()
            .all(|q| !hira_guids.contains(&q.card_guid))
    );

    // 4. prune_session_known_cards removes newly marked-known cards from an active session
    let first_q_guid = sess.questions[0].card_guid.clone();
    let mut newly_known = HashSet::new();
    newly_known.insert(first_q_guid.clone());
    assert!(prune_session_known_cards(&mut sess, &newly_known));
    assert!(sess.questions.iter().all(|q| q.card_guid != first_q_guid));
}

#[test]
fn golden_v090_smart_anti_manja_commute_playlist_and_shadowing_streak() {
    use kotodama_core::drill::{
        CommuteSource, build_commute_playlist, has_studied_today, make_mark_known_event,
        make_shadowing_streak_event,
    };
    use kotodama_core::furigana::{clean_id_for_tts, should_hide_furigana_for_base};
    use kotodama_core::srs::{SrsMode, derive_state_with_mode};
    use std::collections::HashSet;

    // 1. Smart Anti-Manja furigana hides reading ONLY when ALL Kanji in base are mastered
    let mut mastered: HashSet<char> = HashSet::new();
    mastered.insert('学');
    assert!(should_hide_furigana_for_base("学", &mastered));
    assert!(!should_hide_furigana_for_base("学生", &mastered));
    mastered.insert('生');
    assert!(should_hide_furigana_for_base("学生", &mastered));
    assert!(!should_hide_furigana_for_base("ひらがな", &mastered));

    // 2. Indonesian TTS normalization preserves disambiguating context without reading punctuation
    assert_eq!(clean_id_for_tts("panas (cuaca)"), "panas, cuaca");
    assert_eq!(clean_id_for_tts("makan / menyantap"), "makan, menyantap");
    assert_eq!(
        clean_id_for_tts("ada; memiliki (benda mati)"),
        "ada, memiliki, benda mati"
    );

    // 3. Commute playlist skips mark_known cards, uses reading_kana for jp_tts, and strips furigana
    let preview = parse_anki_csv(SAMPLE_ANKI_CSV, "NTJ").expect("parse sample");
    let kotoba = preview.cards;
    assert!(kotoba.len() >= 2);
    let t0 = 1_796_000_000_000_i64;
    let revs = vec![
        make_mark_known_event(kotoba[0].guid.clone(), t0),
        ev(&kotoba[1].guid, t0 + 1_000, 1, 1, "s1"),
    ];

    let learned_pl = build_commute_playlist(
        &kotoba,
        &revs,
        &CommuteSource::Learned,
        t0 + 2_000,
        SrsMode::Classic,
        false,
        42,
    );
    assert_eq!(learned_pl.len(), 1);
    assert_eq!(learned_pl[0].guid, kotoba[1].guid);
    assert_eq!(learned_pl[0].jp_tts, kotoba[1].reading_kana.trim());

    // 4. Shadowing streak event counts toward has_studied_today & streak, but never alters SRS stage
    let sh_ev = make_shadowing_streak_event(kotoba[1].guid.clone(), t0 + 5_000);
    assert_eq!(sh_ev.srs_counted, 0);
    assert!(has_studied_today(
        std::slice::from_ref(&sh_ev),
        t0 + 6_000,
        420
    ));
    let st_only_sh = derive_state_with_mode(
        std::slice::from_ref(&sh_ev),
        t0 + 6_000,
        SrsMode::Classic,
        0,
    );
    assert_eq!(st_only_sh.stage, 0);
}

#[test]
fn golden_v090_kanji_component_readings_and_particle_cloze_unambiguous() {
    use kotodama_core::card::Kind;
    use kotodama_core::drill::build_particle_drill_session;
    use kotodama_core::particles::builtin_n5_particles;
    use std::collections::HashSet;

    // 1. Every Kanji component in bundled content.json has a non-empty Japanese reading_kana
    let raw =
        std::fs::read_to_string("../../crates/app/assets/content.json").expect("read content.json");
    let all = kotodama_core::parse_content_json(&raw).expect("parse content.json");
    let kanji_cards: Vec<_> = all.iter().filter(|c| c.kind == Kind::Kanji).collect();
    assert_eq!(kanji_cards.len(), 307);
    for kc in &kanji_cards {
        assert!(
            !kc.components.is_empty(),
            "Kanji {} missing components",
            kc.term
        );
        for comp in &kc.components {
            assert!(
                !comp.reading_kana.trim().is_empty(),
                "Component {} on Kanji {} missing reading_kana",
                comp.glyph,
                kc.term
            );
        }
    }

    // 2. All 36 built-in N5 particle questions have 4 unique options, grammar tip, and never pair へ+に
    let builtin = builtin_n5_particles();
    assert_eq!(builtin.len(), 36);
    let sess = build_particle_drill_session(&[], None, 1_796_000_000_000, 36, 99, "part_1".into())
        .expect("particle session");
    assert_eq!(sess.questions.len(), 36);
    // Every guide example writes its particle in plain text, so the card can mark it.
    for g in kotodama_core::particles::n5_particle_guides() {
        let marks: usize = kotodama_core::furigana::parse_furigana(g.example_furigana)
            .iter()
            .filter(|s| s.reading.is_none())
            .map(|s| s.base.matches(g.particle).count())
            .sum();
        let expected = if matches!(g.particle, "が" | "に") {
            2
        } else {
            1
        };
        assert_eq!(marks, expected, "{}", g.particle);
    }
    // Practice answers still show up in the summary, without queueing a retry.
    let mut practice = sess.clone();
    let wrong = practice.questions[0]
        .options
        .iter()
        .position(|o| !o.is_correct)
        .expect("wrong option");
    kotodama_core::drill::submit_answer(&mut practice, wrong, 1, &[], 1).expect("answer");
    assert_eq!(practice.wrong_guids.len(), 1);
    assert_eq!(practice.questions.len(), 36);
    let missed = &practice.wrong_guids[0];
    assert!(kotodama_core::grammar::missed_summary(missed, &practice.questions, &[]).is_some());
    let retry = kotodama_core::drill::build_missed_review_session(
        &practice.wrong_guids,
        &practice.questions,
        &[],
        2,
        3,
        "fp_missed_2".into(),
    )
    .expect("a missed particle can be asked again");
    assert_eq!(&retry.questions[0].card_guid, missed);
    assert_eq!(
        kotodama_core::particles::fill_distractors("で", &["で".into(), "を".into()]),
        ["を", "と", "に"]
    );
    for q in &sess.questions {
        assert_eq!(q.options.len(), 4);
        let uniq: HashSet<&str> = q.options.iter().map(|o| o.label.as_str()).collect();
        assert_eq!(uniq.len(), 4);
        assert!(q.grammar_tip.as_deref().is_some_and(|t| !t.is_empty()));
        if q.answer == "へ" {
            assert!(
                !uniq.contains("に"),
                "へ question must never include に distractor"
            );
        }
    }
}

#[test]
fn golden_v091_all_307_kanji_have_offline_mnemonics() {
    use kotodama_core::{card::Kind, parse_content_json};

    let raw = include_str!("../../app/assets/content.json");
    let cards = parse_content_json(raw).expect("content.json parses");
    let kanji: Vec<_> = cards.iter().filter(|c| c.kind == Kind::Kanji).collect();
    assert_eq!(kanji.len(), 307);
    for kc in kanji {
        let mn = kc.mnemonic_id.as_deref().unwrap_or("").trim();
        assert!(
            !mn.is_empty(),
            "Kanji {} missing offline mnemonic_id",
            kc.term
        );
        assert!(
            mn.contains("Visual:") && mn.contains("Bacaan:"),
            "Kanji {} mnemonic_id must contain Visual: and Bacaan: lines, got: {}",
            kc.term,
            mn
        );
        assert!(
            !mn.contains("Gabungan ")
                && !mn.contains("Perpaduan ")
                && !mn.contains("Bentuk dasar "),
            "Kanji {} mnemonic_id still uses robotic template: {}",
            kc.term,
            mn
        );
        assert!(
            mn.chars().count() <= 360,
            "Kanji {} mnemonic_id too long ({})",
            kc.term,
            mn.chars().count()
        );
    }
}

#[test]
fn golden_v0100_progress_stats() {
    use kotodama_core::stats::{compute_progress, weekday_mon0};
    use kotodama_core::streak::best_streak;

    let cards = load_kana_seed().expect("kana");
    let tz = 7 * 60;
    let now = 1_700_000_000_000_i64;
    let a = cards[0].guid.as_str();
    let b = cards[1].guid.as_str();

    // Empty log: no practice, no retention, nothing scheduled.
    let empty = compute_progress(&cards, &[], now, tz, SrsMode::Classic, &[]);
    assert!(!empty.has_practice);
    assert_eq!(empty.retention_pct, None);
    assert_eq!(empty.forecast, [0; 7]);
    assert_eq!(empty.mastery[0], (Kind::Kana, 0, 208));
    assert_eq!(
        empty.heat.len() % 7,
        weekday_mon0(local_day_index(now, tz)) + 1
    );

    // Manual "mark_known" never creates streak or activity (bug fixed in v0.10.0).
    let marked = vec![make_mark_known_event(a.to_string(), now)];
    assert_eq!(compute_streak(&marked, now, tz, &[]), 0);
    let st = compute_progress(&cards, &marked, now, tz, SrsMode::Classic, &[]);
    assert!(!st.has_practice);
    assert_eq!(st.mastery[0].1, 1);
    assert_eq!(st.forecast, [0; 7], "marked-known cards are never due");

    // Three-day run, a gap, then an older single day. Free practice (srs_counted=0) still counts.
    let events = vec![
        ev(b, now - 10 * MS_PER_DAY, 0, 0, "old"),
        ev(a, now - 2 * MS_PER_DAY, 1, 1, "s1"),
        ev(b, now - MS_PER_DAY, 0, 1, "s2"),
        ev(b, now - MS_PER_DAY + 1_000, 0, 1, "s2"),
        ev(a, now, 1, 1, "s3"),
    ];
    assert_eq!(compute_streak(&events, now, tz, &[]), 3);
    assert_eq!(best_streak(&events, tz, &[]), 3);
    let st = compute_progress(&cards, &events, now, tz, SrsMode::Classic, &[]);
    assert_eq!(st.heat.last(), Some(&1));
    assert_eq!(st.heat[st.heat.len() - 2], 2);
    assert_eq!(st.retention_pct, Some(50));
    assert_eq!(st.retention_n, 4);
    assert_eq!(st.leeches, vec![(b.to_string(), 2)]);
    // `b` is stage 1 (due in 1 day from yesterday = today); `a` is stage 2 (due in 3 days).
    assert_eq!(st.forecast, [1, 0, 0, 1, 0, 0, 0]);
}

#[test]
fn golden_v0100_backup_keeps_custom_cards() {
    let cards = parse_anki_csv(SAMPLE_ANKI_CSV, "Sample N5")
        .expect("csv")
        .cards;
    assert!(!cards.is_empty());
    let json = export_backup(
        "2026-12-05T00:00:00Z".into(),
        "0.10.0".into(),
        Default::default(),
        vec![],
        vec![],
        cards.clone(),
    )
    .expect("export");
    assert_eq!(parse_backup(&json).expect("parse").custom_cards, cards);

    // A backup written before the field existed still imports.
    let old = r#"{"format":"kotodama-backup","version":1,"exported_at":"x","app_version":"0.9.1"}"#;
    assert!(parse_backup(old).expect("old").custom_cards.is_empty());
}

#[test]
fn golden_v0110_particle_accuracy_kanji_in_word_and_dates() {
    use kotodama_core::drill::build_particle_drill_session;
    use kotodama_core::particles::builtin_n5_particles;
    use kotodama_core::stats::{civil_from_days, kanji_in_word, particle_accuracy};

    let bank = builtin_n5_particles();
    let first = bank[0].clone();
    let other = bank
        .iter()
        .find(|i| i.particle != first.particle)
        .expect("second particle")
        .clone();
    let hit = |id: &str, ts: i64, ok: u8| ReviewEvent {
        card_guid: format!("kotodama:particle:{id}"),
        ts,
        correct: ok,
        qtype: "particle_cloze".into(),
        hinted: 0,
        srs_counted: 0,
        session_id: "p".into(),
    };
    let revs = vec![
        hit(&first.id, 1, 1),
        hit(&other.id, 2, 0),
        hit(&other.id, 3, 1),
        hit("gone", 4, 0),
    ];
    let acc = particle_accuracy(&revs, &bank);
    assert_eq!(acc.len(), 2);
    assert_eq!(
        (acc[0].particle.as_str(), acc[0].correct, acc[0].total),
        (other.particle.as_str(), 1, 2)
    );

    let only = build_particle_drill_session(&[], Some(&other.particle), 0, 36, 1, "p2".into())
        .expect("filtered session");
    let ids: Vec<&str> = bank
        .iter()
        .filter(|i| i.particle == other.particle)
        .map(|i| i.id.as_str())
        .collect();
    assert_eq!(only.questions.len(), ids.len());
    assert!(
        only.questions
            .iter()
            .all(|q| ids.iter().any(|id| q.card_guid.ends_with(id)))
    );

    let content = kotodama_core::parse_content_json(include_str!("../../app/assets/content.json"))
        .expect("content");
    let found: Vec<&str> = kanji_in_word("日月の日", &content)
        .iter()
        .map(|c| c.term.as_str())
        .collect();
    assert_eq!(found, ["日", "月"]);

    assert_eq!(civil_from_days(0), (1970, 1, 1));
    assert_eq!(civil_from_days(20_792), (2026, 12, 5));
    assert_eq!(civil_from_days(11_016), (2000, 2, 29));
}

#[test]
fn golden_v0110_auto_backup_schedule_rotation_and_secret() {
    use kotodama_core::backup::{
        auto_backup_due, auto_backup_file_name, auto_backups_to_delete, export_backup,
    };
    const DAY: i64 = 86_400_000;
    assert!(auto_backup_due(None, 0));
    assert!(!auto_backup_due(Some(10 * DAY), 16 * DAY));
    assert!(auto_backup_due(Some(10 * DAY), 17 * DAY));
    assert!(
        auto_backup_due(Some(20 * DAY), 17 * DAY),
        "clock moved back"
    );

    let names: Vec<String> = (1..=5)
        .map(|d| auto_backup_file_name(20_000 * DAY + d * DAY, 420))
        .chain([
            "catatan.txt".to_string(),
            "kotodama-backup-1.json".to_string(),
        ])
        .collect();
    assert!(
        names[0].starts_with("kotodama-auto-2024-10-05-"),
        "{}",
        names[0]
    );
    assert_eq!(auto_backups_to_delete(&names, 3), names[..2].to_vec());
    assert!(auto_backups_to_delete(&names[..2], 3).is_empty());

    let settings = [("deepseek_api_key", "sk-secret"), ("theme", "washi")]
        .into_iter()
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect();
    let json = export_backup(
        String::new(),
        String::new(),
        settings,
        vec![],
        vec![],
        vec![],
    )
    .expect("export");
    assert!(!json.contains("sk-secret") && json.contains("washi"));
}

#[test]
fn golden_v0110_jlpt_plan_and_confused_pairs() {
    use kotodama_core::drill::{build_confused_pairs_session, find_confused_card};
    use kotodama_core::stats::{jlpt_plan, parse_iso_day};
    let cards = kotodama_core::parse_content_json(include_str!("../../app/assets/content.json"))
        .expect("content");

    assert_eq!(parse_iso_day("1970-01-01"), Some(0));
    assert_eq!(parse_iso_day("2026-12-05"), Some(20_792));
    assert_eq!(parse_iso_day("2026-02-29"), None);
    assert_eq!(parse_iso_day(""), None);

    let now = 20_792 * 86_400_000;
    let n5 = jlpt_plan(&cards, &[], "N5", now, 0, 20_802);
    assert_eq!((n5.days_left, n5.total, n5.unstudied), (10, 990, 990));
    assert_eq!(n5.per_day, 99);
    assert_eq!(jlpt_plan(&cards, &[], "N4", now, 0, 20_802).total, 1819);

    // The daily queue holds nothing above the exam target.
    let mixed: Vec<Card> = ["N5", "N4", "N3"]
        .iter()
        .map(|level| {
            let mut card = cards[0].clone();
            card.guid = format!("kotodama:kotoba:{level}-sample");
            card.jlpt_display = level.to_string();
            card
        })
        .collect();
    let size = |target| kotodama_core::stats::daily_scope(mixed.clone(), target).len();
    assert_eq!((size("N5"), size("N4"), size("N3")), (1, 2, 3));

    // New cards go level by level, whatever order the list has.
    let by_level: Vec<Card> = cards
        .iter()
        .take(6)
        .zip(["N4", "N4", "N4", "N5", "N4", "N4"])
        .map(|(card, level)| Card {
            jlpt_display: level.to_string(),
            ..card.clone()
        })
        .collect();
    let cfg = DrillConfig {
        session_size: 10,
        new_per_day: 1,
        ..DrillConfig::default()
    };
    let first = build_session(&by_level, &[], SessionKind::Mixed, now, &cfg, 1, "s".into());
    assert_eq!(
        first.map(|s| s.questions[0].card_guid.clone()),
        Some(by_level[3].guid.clone())
    );

    let kana = |term: &str| {
        cards
            .iter()
            .find(|c| c.kind == Kind::Kana && c.term == term)
            .expect("kana")
    };
    let (a, o) = (kana("ア"), kana("オ"));
    let hit = find_confused_card(&cards, &a.guid, &a.reading_romaji, &o.reading_romaji)
        .expect("confused");
    assert_eq!(hit.term, "オ", "same script as the target");

    let pairs = vec![(a.guid.clone(), o.guid.clone())];
    let sess =
        build_confused_pairs_session(&cards, &pairs, now, 10, 7, "p".to_string()).expect("session");
    assert_eq!(sess.questions.len(), 2);
    for (q, partner) in sess.questions.iter().zip([o, a]) {
        assert!(q.is_retry && !q.allow_typing);
        assert_eq!(q.options.iter().filter(|x| x.is_correct).count(), 1);
        assert!(
            q.options
                .iter()
                .any(|x| x.label == partner.reading_romaji || x.label == partner.term),
            "{q:?}"
        );
    }
}

#[test]
fn golden_v0113_private_pack_overlays_builtin_words() {
    use kotodama_core::pack::{apply_private_pack, parse_pack_csv};
    // Synthetic rows in the Anki export shape; no third-party deck content.
    let csv = "#separator:Comma\n#columns:Front,Back,Tags,Deck,GUID\n\
\"<div><ruby>辞書<rt>じしょ</rt></ruby></div><div>jisho</div>\",\"<div>kamus uji</div><div><ruby>辞書<rt>じしょ</rt></ruby>を <ruby>買<rt>か</rt></ruby>う。</div><div style=\"\"color:#826453\"\">Membeli kamus.</div>\",TEST::N5,Test::N5,t:1\n\
\"<div>上級</div><div>じょうきゅう</div><div>joukyuu</div>\",\"<div>tingkat atas</div>\",TEST::N3,Test::N3,t:2\n";
    let (level, entries) = parse_pack_csv(csv).expect("pack");
    assert_eq!((level.as_str(), entries.len()), ("N5", 2));
    let level_of = |i: usize| entries[i].card.as_ref().map(|c| c.jlpt_display.as_str());
    assert_eq!((level_of(0), level_of(1)), (Some("N5"), Some("N3")));
    assert_eq!(
        entries[0].example_jp.as_deref(),
        Some("{辞書|じしょ}を {買|か}う。")
    );

    let content = kotodama_core::parse_content_json(include_str!("../../app/assets/content.json"))
        .expect("content");
    let plain = apply_private_pack(&content, &[], true);
    assert_eq!((plain.matched, plain.added), (0, 0));
    assert_eq!(plain.cards.len(), content.len(), "no pack, nothing hidden");
    let plain = plain.cards;
    assert!(
        plain
            .iter()
            .filter(|c| c.kind == Kind::Kotoba)
            .all(|c| c.example_jp.is_some() == c.example_id.is_some()),
        "every bundled example has an Indonesian translation"
    );

    let view = apply_private_pack(&content, &entries, false);
    // 辞書 is bundled; 上級 (N3) only exists in the file.
    assert_eq!((view.matched, view.added), (1, 1));
    assert!(view.shadowed.contains("kotodama:kotoba:t:1"));
    let packed = view.cards;
    assert_eq!(packed.len(), content.len() + 1);
    assert_eq!(packed.last().map(|c| c.jlpt_display.as_str()), Some("N3"));
    let (before, after) = content
        .iter()
        .zip(&packed)
        .find(|(c, _)| c.term == "辞書")
        .expect("word");
    assert_eq!(before.guid, after.guid);
    assert_eq!(after.display_meaning(), "kamus uji");
    assert_eq!(after.example_id.as_deref(), Some("Membeli kamus."));
}

#[test]
fn golden_v0116_pack_adds_deck_words_and_filters_to_the_deck() {
    use kotodama_core::backup::export_backup;
    use kotodama_core::card::Kind;
    use kotodama_core::pack::{PACK_SOURCE, apply_private_pack, parse_pack_csv};
    let header = "#separator:Comma\n#columns:Front,Back,Tags,Deck,GUID\n";
    let row = |word: &str, reading: &str, meaning: &str, level: &str, guid: &str| {
        format!(
            "\"<div>{word}</div><div>{reading}</div><div>x</div>\",\"<div>{meaning}</div>\",TEST::{level},Test::{level},{guid}\n"
        )
    };
    // A made-up word so it cannot match the bundled list; repeated across both levels.
    let n5 = [
        header.to_string(),
        row("辞書", "じしょ", "kamus uji", "N5", "t:1"),
        row("ぬぺぽ", "ぬぺぽ", "satu", "N5", "t:2"),
    ]
    .concat();
    let n4 = [
        header.to_string(),
        row("ぬぺぽ", "ぬぺぽ", "dua", "N4", "t:3"),
    ]
    .concat();
    let mut pack = parse_pack_csv(&n4).expect("n4").1;
    pack.extend(parse_pack_csv(&n5).expect("n5").1);

    // Kana spelling of a built-in kanji word: merged only when the meanings agree.
    let kana = |meaning: &str| {
        let csv = [
            header.to_string(),
            row("ねこ", "ねこ", meaning, "N5", "t:9"),
        ]
        .concat();
        parse_pack_csv(&csv).expect("kana").1
    };

    let content = kotodama_core::parse_content_json(include_str!("../../app/assets/content.json"))
        .expect("content");
    let same = apply_private_pack(&content, &kana("kucing uji"), false);
    assert_eq!((same.matched, same.added), (1, 0));
    let other = apply_private_pack(&content, &kana("zzz"), false);
    assert_eq!((other.matched, other.added), (0, 1));
    let all = apply_private_pack(&content, &pack, false);
    assert_eq!((all.matched, all.added), (1, 1));
    assert_eq!(all.cards.len(), content.len() + 1);
    let extra = all.cards.last().expect("extra");
    assert_eq!(
        extra.guid, "kotodama:kotoba:t:2",
        "same guid as a CSV import"
    );
    assert_eq!(extra.display_meaning(), "satu; dua");
    assert_eq!(extra.source_name.as_deref(), Some(PACK_SOURCE));
    assert!(all.shadowed.contains("kotodama:kotoba:t:3"));
    assert!(!all.shadowed.contains(&extra.guid));

    let deck = apply_private_pack(&content, &pack, true);
    let words: Vec<&str> = deck
        .cards
        .iter()
        .filter(|c| c.kind == Kind::Kotoba)
        .map(|c| c.term.as_str())
        .collect();
    assert_eq!(words, ["辞書", "ぬぺぽ"]);
    let others = |cards: &[kotodama_core::card::Card]| {
        cards.iter().filter(|c| c.kind != Kind::Kotoba).count()
    };
    assert_eq!(others(&deck.cards), others(&content), "kana and kanji stay");

    let json = export_backup(
        String::new(),
        String::new(),
        Default::default(),
        Vec::new(),
        Vec::new(),
        vec![extra.clone()],
    )
    .expect("backup");
    assert!(!json.contains("ぬぺぽ"), "pack words stay out of backups");
}

#[test]
fn golden_v0117_void_marker_neutralizes_answer_in_srs_streak_and_merge() {
    use kotodama_core::card::{effective_reviews, is_void_marker, void_marker_for};

    let day = MS_PER_DAY;
    let t0 = 100 * day;
    let right = ev("g1", t0, 1, 1, "s1");
    let wrong = ev("g1", t0 + 1000, 0, 1, "s1");
    let marker = void_marker_for(&wrong, t0 + 2000);
    assert!(is_void_marker(&marker));
    assert_eq!(marker.srs_counted, 0);
    assert!(marker.ts > wrong.ts);

    // Raw log keeps both events; the effective log drops the wrong answer and the marker.
    let raw = vec![right.clone(), wrong.clone(), marker.clone()];
    let eff = effective_reviews(raw.clone());
    assert_eq!(eff, vec![right.clone()]);
    let st = derive_state(&eff, t0 + 3000);
    assert_eq!(st.stage, 1);
    assert_eq!(st.total_wrong, 0);

    // A marker alone (even for a missing target) never counts as practice.
    assert_eq!(
        compute_streak(std::slice::from_ref(&marker), t0 + 2000, 0, &[]),
        0
    );
    // Void markers are harmless without a target and unparsable ones are dropped.
    let mut bad = marker.clone();
    bad.qtype = "void:abc".into();
    assert_eq!(
        effective_reviews(vec![right.clone(), bad]),
        vec![right.clone()]
    );

    // Re-importing an older backup that still holds the voided event must not resurrect it.
    let merged = merge_reviews(&raw, std::slice::from_ref(&wrong));
    assert_eq!(effective_reviews(merged), vec![right]);
}

#[test]
fn golden_v0117_bundled_content_has_no_vulgar_example() {
    // W-1: あそこ once shipped with a vulgar Tatoeba sentence; the seed override must keep it out.
    let content = include_str!("../../app/assets/content.json");
    assert!(!content.contains("アソコ"));
    assert!(!content.contains("かゆいんです"));
}

#[test]
fn golden_v0120_conjugation_groups_and_exceptions() {
    use kotodama_core::conjugation::{
        Form, VerbClass, WordClass, classify_verb, conjugate, conjugate_verb,
    };

    // (term, reading, class, ます, て, ない, た)
    let verbs: [(&str, &str, VerbClass, &str, &str, &str, &str); 17] = [
        (
            "食べる",
            "たべる",
            VerbClass::Ichidan,
            "食べます",
            "食べて",
            "食べない",
            "食べた",
        ),
        (
            "見る",
            "みる",
            VerbClass::Ichidan,
            "見ます",
            "見て",
            "見ない",
            "見た",
        ),
        (
            "着る",
            "きる",
            VerbClass::Ichidan,
            "着ます",
            "着て",
            "着ない",
            "着た",
        ),
        (
            "飲む",
            "のむ",
            VerbClass::Godan,
            "飲みます",
            "飲んで",
            "飲まない",
            "飲んだ",
        ),
        (
            "遊ぶ",
            "あそぶ",
            VerbClass::Godan,
            "遊びます",
            "遊んで",
            "遊ばない",
            "遊んだ",
        ),
        (
            "死ぬ",
            "しぬ",
            VerbClass::Godan,
            "死にます",
            "死んで",
            "死なない",
            "死んだ",
        ),
        (
            "書く",
            "かく",
            VerbClass::Godan,
            "書きます",
            "書いて",
            "書かない",
            "書いた",
        ),
        (
            "泳ぐ",
            "およぐ",
            VerbClass::Godan,
            "泳ぎます",
            "泳いで",
            "泳がない",
            "泳いだ",
        ),
        (
            "話す",
            "はなす",
            VerbClass::Godan,
            "話します",
            "話して",
            "話さない",
            "話した",
        ),
        (
            "待つ",
            "まつ",
            VerbClass::Godan,
            "待ちます",
            "待って",
            "待たない",
            "待った",
        ),
        (
            "会う",
            "あう",
            VerbClass::Godan,
            "会います",
            "会って",
            "会わない",
            "会った",
        ),
        (
            "帰る",
            "かえる",
            VerbClass::Godan,
            "帰ります",
            "帰って",
            "帰らない",
            "帰った",
        ),
        (
            "切る",
            "きる",
            VerbClass::Godan,
            "切ります",
            "切って",
            "切らない",
            "切った",
        ),
        (
            "行く",
            "いく",
            VerbClass::Godan,
            "行きます",
            "行って",
            "行かない",
            "行った",
        ),
        (
            "する",
            "する",
            VerbClass::Suru,
            "します",
            "して",
            "しない",
            "した",
        ),
        (
            "勉強する",
            "べんきょうする",
            VerbClass::Suru,
            "勉強します",
            "勉強して",
            "勉強しない",
            "勉強した",
        ),
        (
            "来る",
            "くる",
            VerbClass::Kuru,
            "来ます",
            "来て",
            "来ない",
            "来た",
        ),
    ];
    for (term, reading, class, masu, te, nai, ta) in verbs {
        assert_eq!(classify_verb(term, reading), Some(class), "class of {term}");
        for (form, want) in [
            (Form::Masu, masu),
            (Form::Te, te),
            (Form::Nai, nai),
            (Form::Ta, ta),
        ] {
            assert_eq!(
                conjugate_verb(term, class, form).as_deref(),
                Some(want),
                "{term} {form:?}"
            );
        }
    }

    // Kana-only spellings and the irregular negative of ある.
    assert_eq!(
        conjugate_verb("くる", VerbClass::Kuru, Form::Nai).as_deref(),
        Some("こない")
    );
    assert_eq!(
        conjugate_verb("くる", VerbClass::Kuru, Form::Te).as_deref(),
        Some("きて")
    );
    assert_eq!(
        conjugate_verb("ある", VerbClass::Godan, Form::Nai).as_deref(),
        Some("ない")
    );
    assert_eq!(
        conjugate_verb("いく", VerbClass::Godan, Form::Te).as_deref(),
        Some("いって")
    );
    assert_eq!(classify_verb("大きい", "おおきい"), None);
    // Same reading, different group: 変える is ichidan, 帰る is godan.
    assert_eq!(classify_verb("変える", "かえる"), Some(VerbClass::Ichidan));
    assert_eq!(classify_verb("帰る", "かえる"), Some(VerbClass::Godan));

    // い-adjectives: いい is irregular, かわいい is not.
    let adj = |t: &str, f: Form| conjugate(t, WordClass::IAdjective, f);
    assert_eq!(adj("大きい", Form::Nai).as_deref(), Some("大きくない"));
    assert_eq!(adj("高い", Form::Ta).as_deref(), Some("高かった"));
    assert_eq!(adj("安い", Form::Te).as_deref(), Some("安くて"));
    assert_eq!(adj("いい", Form::Nai).as_deref(), Some("よくない"));
    assert_eq!(adj("いい", Form::Ta).as_deref(), Some("よかった"));
    assert_eq!(
        adj("かっこいい", Form::Nai).as_deref(),
        Some("かっこよくない")
    );
    assert_eq!(adj("かわいい", Form::Nai).as_deref(), Some("かわいくない"));
    assert_eq!(adj("高い", Form::Masu), None);

    // な-adjectives.
    let na = |t: &str, f: Form| conjugate(t, WordClass::NaAdjective, f);
    assert_eq!(na("きれい", Form::Nai).as_deref(), Some("きれいじゃない"));
    assert_eq!(na("静か", Form::Ta).as_deref(), Some("静かだった"));
    assert_eq!(na("元気", Form::Te).as_deref(), Some("元気で"));
    assert_eq!(conjugate("", WordClass::NaAdjective, Form::Te), None);
}

#[test]
fn golden_v0117_answered_question_cannot_be_answered_twice() {
    use kotodama_core::drill::{SessionState, advance_session, build_missed_review_session};
    let cards = load_kana_seed().expect("load kana");
    let guids: Vec<String> = cards.iter().take(2).map(|c| c.guid.clone()).collect();
    let mut sess = build_missed_review_session(&guids, &[], &cards, 1_000, 7, "s".to_string())
        .expect("session");

    submit_answer(&mut sess, 0, 2_000, &cards, 1).expect("first answer");
    // Saved on the feedback screen, then resumed.
    let json = serde_json::to_string(&sess).expect("json");
    let mut resumed: SessionState = serde_json::from_str(&json).expect("parse");
    assert!(resumed.answered);
    assert!(submit_answer(&mut resumed, 0, 3_000, &cards, 1).is_none());

    advance_session(&mut resumed);
    assert!(!resumed.answered);
    assert!(submit_answer(&mut resumed, 0, 4_000, &cards, 1).is_some());

    // Sessions saved before this field existed still load.
    let old = json.replace(",\"answered\":true", "");
    assert!(
        !serde_json::from_str::<SessionState>(&old)
            .expect("old")
            .answered
    );
}

#[test]
fn golden_v0117_manual_actions_are_not_counted_as_practice() {
    use kotodama_core::card::ReviewEvent;
    use kotodama_core::srs::{SrsMode, derive_state_with_mode};
    let ev = |ts: i64, correct: u8, qtype: &str| ReviewEvent {
        card_guid: "k".to_string(),
        ts,
        correct,
        qtype: qtype.to_string(),
        hinted: 0,
        srs_counted: 1,
        session_id: "s".to_string(),
    };
    let events = [
        ev(1, 0, "kana_to_romaji"),
        ev(2, 1, "mark_known"),
        ev(3, 1, "unmark_known"),
        ev(4, 1, "reset_due"),
    ];
    for mode in [SrsMode::Classic, SrsMode::Fsrs] {
        let st = derive_state_with_mode(&events, 10, mode, 0);
        assert_eq!((st.total_reviews, st.total_wrong), (1, 1));
    }
}

#[test]
fn golden_v0120_conjugation_and_grammar_drills() {
    use kotodama_core::grammar::*;
    let cards = kotodama_core::parse_content_json(include_str!("../../app/assets/content.json"))
        .expect("bundled content");
    let cfg = DrillConfig {
        session_size: 2000,
        new_per_day: 2000,
        typing_mode: true,
        ..DrillConfig::default()
    };
    let now = 1_800_000_000_000_i64;

    let mut conj = build_conjugation_session(&cards, false, &[], now, &cfg, 7, "conj_t".into())
        .expect("conjugation session");
    assert!(conj.questions.len() > 500);
    for q in &conj.questions {
        assert_eq!(q.options.len(), 4, "{}", q.card_guid);
        assert_eq!(q.options.iter().filter(|o| o.is_correct).count(), 1);
        assert!(!q.allow_typing && !q.is_retry);
    }
    let answer_of = |term: &str, form: &str| {
        let card = cards.iter().find(|c| c.term == term)?;
        let guid = format!("{CONJ_PREFIX}{form}:{}", card.guid);
        item_summary(&guid, &cards).map(|s| s.1)
    };
    assert_eq!(answer_of("行く", "te").as_deref(), Some("いって"));
    assert_eq!(answer_of("帰る", "nai").as_deref(), Some("かえらない"));
    assert_eq!(answer_of("いい", "ta").as_deref(), Some("よかった"));
    assert_eq!(answer_of("静か", "nai").as_deref(), Some("しずかじゃない"));
    for noun in ["勉強", "先生", "お手洗い"] {
        if let Some(card) = cards.iter().find(|c| c.term == noun) {
            assert_eq!(word_class(card), None, "{noun}");
        }
    }

    // Furigana sits on the kanji only.
    let miseru = cards.iter().find(|c| c.term == "見せる").expect("見せる");
    let q = question_for_guid(
        &format!("{CONJ_PREFIX}te:{}", miseru.guid),
        &cards,
        &mut kotodama_core::prng::Prng::new(1),
    )
    .expect("question");
    assert_eq!(q.prompt, "{見|み}せる");

    // Typing unlocks at stage 2, and では is accepted for じゃ.
    let shizuka = cards.iter().find(|c| c.term == "静か").expect("静か");
    let nai = format!("{CONJ_PREFIX}nai:{}", shizuka.guid);
    let day = 86_400_000_i64;
    let history = [
        ev(&nai, now - 30 * day, 1, 1, "a"),
        ev(&nai, now - 20 * day, 1, 1, "b"),
    ];
    let one = DrillConfig {
        session_size: 1,
        new_per_day: 0,
        ..cfg.clone()
    };
    let mut typed =
        build_conjugation_session(&cards, false, &history, now, &one, 7, "conj_k".into())
            .expect("due item");
    assert_eq!(typed.questions[0].card_guid, nai);
    assert!(typed.questions[0].allow_typing);
    let (ok, _) = submit_typed_answer(&mut typed, "shizukadehanai", now, &cards, 1).expect("typed");
    assert!(ok);

    // N4 forms, one verb of each paradigm.
    use kotodama_core::conjugation::{Form, VerbClass, conjugate_verb};
    let n4_table = [
        (
            "書く",
            VerbClass::Godan,
            ["書ける", "書かれる", "書かせる", "書けば"],
        ),
        (
            "買う",
            VerbClass::Godan,
            ["買える", "買われる", "買わせる", "買えば"],
        ),
        (
            "食べる",
            VerbClass::Ichidan,
            ["食べられる", "食べられる", "食べさせる", "食べれば"],
        ),
        (
            "勉強する",
            VerbClass::Suru,
            ["勉強できる", "勉強される", "勉強させる", "勉強すれば"],
        ),
        (
            "来る",
            VerbClass::Kuru,
            ["来られる", "来られる", "来させる", "来れば"],
        ),
    ];
    for (term, class, want) in n4_table {
        for (form, want) in Form::N4.into_iter().zip(want) {
            assert_eq!(
                conjugate_verb(term, class, form).as_deref(),
                Some(want),
                "{term} {form:?}"
            );
        }
    }
    assert_eq!(
        conjugate_verb("ある", VerbClass::Godan, Form::Potential),
        None
    );
    assert_eq!(
        conjugate_verb("ある", VerbClass::Godan, Form::Ba).as_deref(),
        Some("あれば")
    );
    let n4 = build_conjugation_session(&cards, true, &[], now, &cfg, 7, "conj_n4_t".into())
        .expect("N4 session");
    for q in &n4.questions {
        assert_eq!(q.options.len(), 4, "{}", q.card_guid);
        assert_eq!(q.options.iter().filter(|o| o.is_correct).count(), 1);
    }

    // A wrong first answer is retried and rebuilt by the missed review.
    let guid = conj.questions[0].card_guid.clone();
    let (ok, event) = submit_typed_answer(&mut conj, "zzz", now, &cards, 1).expect("answer");
    assert!(!ok);
    assert_eq!(
        (event.qtype.as_str(), event.srs_counted),
        ("conjugation", 1)
    );
    let missed =
        build_missed_review_session(&[guid], &[], &cards, now, 1, "m".into()).expect("missed");
    assert_eq!(missed.questions.len(), 1);
    // Virtual items never eat the vocabulary new-card quota.
    assert_eq!(new_cards_learned_today(&[event], now, 420), 0);

    let gram = build_grammar_session(&[], now, &cfg, 7, "gram_t".into()).expect("grammar");
    assert_eq!(gram.questions.len(), 22);
    assert!(gram.questions.iter().all(|q| q.options.len() == 4));

    // With the quota used up the drill still runs, as uncounted practice.
    let none = DrillConfig {
        new_per_day: 0,
        ..cfg
    };
    let practice = build_grammar_session(&[], now, &none, 7, "gram_p".into()).expect("practice");
    assert!(practice.questions.iter().all(|q| q.is_retry));
}

#[test]
fn golden_leech_session_not_due_is_practice_only() {
    use kotodama_core::drill::build_leech_session;

    let cards = load_kana_seed().expect("load kana");
    let now = 1_795_700_000_000_i64;
    let g = cards[1].guid.clone();
    let mut revs = vec![
        ev(&g, now - 2000, 0, 1, "w1"),
        ev(&g, now - 1000, 0, 1, "w2"),
    ];
    let before = derive_state(&revs, now);
    assert!(before.is_leech && !before.is_due);

    // Repeating "Latih kartu lemah" within the hour must not advance the schedule.
    for i in 0..3 {
        let t = now + 600_000 * (i + 1);
        let mut s = build_leech_session(&cards, &revs, t, 10, 7 + i as u64, format!("L{i}"))
            .expect("leech session");
        assert!(s.questions[0].practice);
        let idx = s.questions[0]
            .options
            .iter()
            .position(|o| o.is_correct)
            .expect("correct option");
        let (_, e) = submit_answer(&mut s, idx, t, &cards, 1).expect("answer");
        assert_eq!(e.srs_counted, 0);
        revs.push(e);
    }
    let after = derive_state(&revs, now + 3_600_000);
    assert_eq!(after.stage, before.stage);
    assert!(!after.mastered);

    // Once due, the leech answer counts again.
    let due_t = before.due_at.expect("due_at");
    let s = build_leech_session(&cards, &revs, due_t, 10, 9, "Ldue".into()).expect("due leech");
    assert!(!s.questions[0].practice);
}

#[test]
fn golden_distractors_are_never_also_correct() {
    use kotodama_core::parse_content_json;

    let cards = parse_content_json(include_str!("../../app/assets/content.json"))
        .expect("parse content.json");
    let now = 1_800_000_000_000_i64;
    let cfg = DrillConfig {
        session_size: 20,
        new_per_day: 20,
        ..DrillConfig::default()
    };
    let mut checked = 0;
    for kind in [SessionKind::Kotoba, SessionKind::Kanji] {
        for seed in 0..300_u64 {
            let Some(s) = build_session(&cards, &[], kind, now, &cfg, seed, "amb".into()) else {
                continue;
            };
            for q in &s.questions {
                let Some(target) = cards.iter().find(|c| c.guid == q.card_guid) else {
                    continue;
                };
                for o in q.options.iter().filter(|o| !o.is_correct) {
                    let also_right = cards.iter().any(|c| {
                        c.kind == target.kind
                            && c.guid != target.guid
                            && match q.qtype {
                                QType::MeaningToTerm | QType::MeaningToKanji => {
                                    c.term == o.label
                                        && c.display_meaning() == target.display_meaning()
                                }
                                QType::TermToMeaning | QType::KanjiToMeaning => {
                                    c.term == target.term && c.display_meaning() == o.label
                                }
                                QType::KanjiInWordReading => {
                                    c.term == q.prompt && c.reading_kana == o.label
                                }
                                _ => false,
                            }
                    });
                    assert!(
                        !also_right,
                        "seed {seed}: {:?} prompt {:?} offers {:?} as wrong but it is right",
                        q.qtype, q.prompt, o.label
                    );
                    checked += 1;
                }
            }
        }
    }
    assert!(checked > 1000);
}

#[test]
fn golden_schedule_status_and_minutes() {
    use kotodama_core::card::ReviewEvent;
    use kotodama_core::stats::{
        DEFAULT_SECONDS_PER_QUESTION, ScheduleStatus, avg_seconds_per_question, estimate_minutes,
        new_cards_last_week, schedule_status,
    };
    let day = 86_400_000_i64;
    let now = 20_792 * day + 12 * 3_600_000;
    let ev = |guid: &str, ts: i64, sid: &str| ReviewEvent {
        card_guid: guid.into(),
        ts,
        correct: 1,
        qtype: "meaning".into(),
        hinted: 0,
        srs_counted: 1,
        session_id: sid.into(),
    };

    // No history: behind by the whole week's quota, default pace.
    assert_eq!(schedule_status(&[], now, 0, 3), ScheduleStatus::Behind(21));
    assert_eq!(
        avg_seconds_per_question(&[], now),
        DEFAULT_SECONDS_PER_QUESTION
    );

    // 21 distinct cards in the window with per_day 3: on track; a second answer is not a new card.
    let mut revs: Vec<ReviewEvent> = (0..21)
        .map(|i| ev(&format!("c{i}"), now - (i % 7) * day, "s"))
        .collect();
    revs.push(ev("c0", now - 1000, "s2"));
    assert_eq!(new_cards_last_week(&revs, now, 0).iter().sum::<u32>(), 21);
    assert_eq!(schedule_status(&revs, now, 0, 3), ScheduleStatus::OnTrack);
    assert_eq!(schedule_status(&revs, now, 0, 4), ScheduleStatus::Behind(7));

    // A card first answered 8 days ago is outside the window.
    let old = vec![ev("x", now - 8 * day, "s")];
    assert_eq!(new_cards_last_week(&old, now, 0), [0; 7]);

    // Gaps: 10 s, then a 10-minute pause capped at 120 s, then 20 s -> (10+120+20)/3 = 50 s.
    let t = now - 1000 * 3600;
    let paced = vec![
        ev("a", t, "p"),
        ev("b", t + 10_000, "p"),
        ev("c", t + 610_000, "p"),
        ev("d", t + 630_000, "p"),
    ];
    assert_eq!(avg_seconds_per_question(&paced, now), 50);
    // Same gaps add up to 150 s today.
    assert_eq!(kotodama_core::stats::minutes_today(&paced, now, 0), 3);
    assert_eq!(kotodama_core::stats::minutes_today(&[], now, 0), 0);

    let yesterday = vec![ev("y", now - day, "s"), ev("z", now - 2 * day, "s")];
    assert_eq!(
        kotodama_core::stats::answers_on_day(&yesterday, now, 0, 1),
        1
    );
    assert_eq!(
        kotodama_core::stats::answers_on_day(&yesterday, now, 0, 0),
        0
    );

    assert_eq!(estimate_minutes(0, 22), 0);
    assert_eq!(estimate_minutes(10, 22), 4);
    assert_eq!(estimate_minutes(1, 5), 1);
}

#[test]
fn golden_unknown_answer_is_wrong_and_repeats_the_card() {
    use kotodama_core::drill::submit_unknown;
    let cards = load_kana_seed().expect("load kana");
    let cfg = DrillConfig {
        session_size: 5,
        new_per_day: 5,
        tz_offset_minutes: 0,
        ..DrillConfig::default()
    };
    let now = 1_795_700_000_000_i64;
    let mut s =
        build_session(&cards, &[], SessionKind::Kana, now, &cfg, 3, "u".into()).expect("session");
    let before = s.questions.len();
    let guid = s.questions[s.current_index].card_guid.clone();
    let (ok, ev) = submit_unknown(&mut s, now, &cards, 9).expect("answer");
    assert!(!ok);
    assert_eq!((ev.correct, ev.srs_counted), (0, 1));
    assert_eq!(s.correct_count, 0);
    assert_eq!(s.wrong_guids, vec![guid.clone()]);
    assert_eq!(s.questions.len(), before + 1);
    assert!(
        s.questions
            .last()
            .is_some_and(|q| q.is_retry && q.card_guid == guid)
    );
    // A second tap on the same question does nothing.
    assert!(submit_unknown(&mut s, now, &cards, 9).is_none());
}

#[test]
fn golden_new_cards_are_introduced_before_and_spread_through_session() {
    let cards = load_kana_seed().expect("load kana");
    let now = 1_795_700_000_000_i64;
    let cfg = DrillConfig {
        session_size: 20,
        new_per_day: 5,
        tz_offset_minutes: 0,
        ..DrillConfig::default()
    };
    // 10 kana already studied a day ago (due), the rest new.
    let seen: Vec<&str> = cards.iter().take(10).map(|c| c.guid.as_str()).collect();
    let reviews: Vec<ReviewEvent> = seen
        .iter()
        .map(|g| ReviewEvent {
            card_guid: (*g).into(),
            ts: now - 3 * MS_PER_DAY,
            correct: 1,
            qtype: "meaning".into(),
            hinted: 0,
            srs_counted: 1,
            session_id: "old".into(),
        })
        .collect();
    let s = build_session(
        &cards,
        &reviews,
        SessionKind::Kana,
        now,
        &cfg,
        7,
        "s".into(),
    )
    .expect("session");
    let is_new = |g: &str| !seen.contains(&g);
    let new_idx: Vec<usize> = (0..s.questions.len())
        .filter(|&i| is_new(&s.questions[i].card_guid))
        .collect();
    assert_eq!(new_idx.len(), 5);
    assert!(
        new_idx[0] < s.questions.len() - 5,
        "new cards must not all sit at the end"
    );
    for &t in &new_idx {
        let guid = &s.questions[t].card_guid;
        let hosts: Vec<usize> = (0..s.questions.len())
            .filter(|&i| s.questions[i].intro_before.contains(guid))
            .collect();
        assert_eq!(hosts.len(), 1, "each new card is introduced exactly once");
        assert!(hosts[0] <= t && t - hosts[0] <= 4);
    }
    // Due cards never get an introduction.
    assert!(
        s.questions
            .iter()
            .flat_map(|q| &q.intro_before)
            .all(|g| is_new(g))
    );
}

#[test]
fn planned_rest_days_keep_the_streak() {
    use kotodama_core::streak::{best_streak, parse_rest_days};
    let tz = 420;
    let day0 = 1_800_000_000_000_i64;
    let today = local_day_index(day0, tz);
    let event = |ts: i64| ReviewEvent {
        card_guid: "kotodama:kana:hira:a".into(),
        ts,
        correct: 1,
        qtype: "kana_to_romaji".into(),
        hinted: 0,
        srs_counted: 1,
        session_id: "s".into(),
    };
    // Practised 3 and 2 days ago, then yesterday off, today not done yet.
    let events = [event(day0 - 3 * MS_PER_DAY), event(day0 - 2 * MS_PER_DAY)];
    assert_eq!(compute_streak(&events, day0, tz, &[]), 0);
    let rest = parse_rest_days(&format!("{}, x,", today - 1));
    assert_eq!(rest, vec![today - 1]);
    assert_eq!(compute_streak(&events, day0, tz, &rest), 2);
    // A rest day adds nothing, and one practised after it continues the run.
    let after = [events[0].clone(), events[1].clone(), event(day0)];
    assert_eq!(compute_streak(&after, day0, tz, &rest), 3);
    assert_eq!(best_streak(&after, tz, &rest), 3);
    assert_eq!(best_streak(&after, tz, &[]), 2);
    // Only rest days and no practice is still no streak.
    assert_eq!(compute_streak(&[], day0, tz, &rest), 0);
}

#[test]
fn look_alike_kanji_are_learned_apart_then_contrasted() {
    let kanji = |term: &str, meaning: &str, order: u32, parts: &[&str]| -> Card {
        let components: Vec<_> = parts
            .iter()
            .map(|g| serde_json::json!({"glyph": g, "name_id": g, "reading_kana": ""}))
            .collect();
        serde_json::from_value(serde_json::json!({
            "guid": format!("kotodama:kanji:{term}"),
            "kind": "kanji",
            "term": term,
            "reading_kana": meaning,
            "reading_romaji": meaning,
            "meaning_en": meaning,
            "meaning_id": meaning,
            "jlpt_source": "N5",
            "jlpt_display": "N5",
            "tags": ["strokes:9"],
            "deck_order": order,
            "components": components,
        }))
        .expect("test card")
    };
    let cards = vec![
        kanji("待", "tunggu", 1, &["寸", "土", "彳"]),
        kanji("持", "pegang", 2, &["寸", "土", "扌"]),
        kanji("春", "semi", 3, &["日", "大", "一"]),
        kanji("秋", "gugur", 4, &["禾", "火", "丿"]),
        kanji("海", "laut", 5, &["水", "毎", "母"]),
        kanji("空", "langit", 6, &["穴", "工", "儿"]),
    ];
    let cfg = DrillConfig {
        session_size: 3,
        new_per_day: 3,
        tz_offset_minutes: 420,
        ..DrillConfig::default()
    };
    let now = 1_800_000_000_000_i64;
    let guids = |s: &kotodama_core::drill::SessionState| -> Vec<String> {
        s.questions.iter().map(|q| q.card_guid.clone()).collect()
    };

    // 持 steps aside for 春 and 秋 on the day 待 is introduced.
    let first = build_session(&cards, &[], SessionKind::Kanji, now, &cfg, 1, "s1".into())
        .expect("first day");
    let met = guids(&first);
    assert!(met.contains(&"kotodama:kanji:待".to_string()));
    assert!(!met.contains(&"kotodama:kanji:持".to_string()));

    // Both mastered and due: each question offers the other kanji's answer.
    let known: Vec<ReviewEvent> = ["待", "持"]
        .iter()
        .flat_map(|t| {
            (0..3).map(move |i| ReviewEvent {
                card_guid: format!("kotodama:kanji:{t}"),
                ts: now - (60 - i * 10) * MS_PER_DAY,
                correct: 1,
                qtype: "kanji_to_meaning".into(),
                hinted: 0,
                srs_counted: 1,
                session_id: "old".into(),
            })
        })
        .collect();
    let review = build_session(
        &cards,
        &known,
        SessionKind::Kanji,
        now,
        &cfg,
        7,
        "s2".into(),
    )
    .expect("review day");
    for (guid, partner) in [("待", "持"), ("持", "待")] {
        let q = review
            .questions
            .iter()
            .find(|q| q.card_guid.ends_with(guid))
            .expect("due kanji");
        let other = cards.iter().find(|c| c.term == partner).expect("partner");
        assert!(
            q.options.iter().any(|o| !o.is_correct
                && (o.label == other.term
                    || o.label == other.reading_kana
                    || o.label == other.display_meaning())),
            "{guid} should be contrasted with {partner}: {:?}",
            q.options
        );
    }
}
