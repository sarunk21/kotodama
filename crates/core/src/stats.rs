//! Progress statistics derived purely from the `reviews` event log (v0.10.0, D-033).

use crate::card::{Card, Kind, ReviewEvent};
use crate::drill::group_reviews_by_card;
use crate::particles::ParticleItem;
use crate::srs::{SrsMode, derive_state_with_mode, local_day_index, study_day_index};
use crate::streak::{best_streak, compute_streak, is_practice};
use std::collections::BTreeMap;

/// Full Monday-first weeks shown before the current (partial) week in the heatmap.
const HEAT_PAST_WEEKS: usize = 15;
const RETENTION_WINDOW_DAYS: i64 = 30;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProgressStats {
    pub has_practice: bool,
    pub streak: u32,
    pub best_streak: u32,
    /// Practice events per local day, oldest first; starts on a Monday and ends today.
    pub heat: Vec<u32>,
    /// Cards due per day; index 0 is today and includes everything overdue.
    pub forecast: [u32; 7],
    /// `(kind, mastered, total)` for Kana, Kanji, Kotoba.
    pub mastery: [(Kind, usize, usize); 3],
    /// Share of correct SRS answers in the last 30 days.
    pub retention_pct: Option<u8>,
    /// Number of SRS answers behind `retention_pct`.
    pub retention_n: u32,
    /// `(card_guid, total_wrong)` for leech cards, most-missed first.
    pub leeches: Vec<(String, u32)>,
}

/// Parses `YYYY-MM-DD` into a local day index; rejects dates that do not exist.
pub fn parse_iso_day(s: &str) -> Option<i64> {
    let mut parts = s.split('-');
    let y: i64 = parts.next()?.parse().ok()?;
    let m: u32 = parts.next()?.parse().ok()?;
    let d: u32 = parts.next()?.parse().ok()?;
    if parts.next().is_some() || !(1970..=9999).contains(&y) {
        return None;
    }
    // Days from civil date (Howard Hinnant's algorithm), checked by converting back.
    let year = y - i64::from(m <= 2);
    let era = year.div_euclid(400);
    let yoe = year - era * 400;
    let mp = i64::from((m + 9) % 12);
    let doy = (153 * mp + 2) / 5 + i64::from(d) - 1;
    let day = era * 146_097 + yoe * 365 + yoe / 4 - yoe / 100 + doy - 719_468;
    (civil_from_days(day) == (y, m, d)).then_some(day)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JlptPlan {
    /// Days from today to the exam; zero or negative once it has arrived.
    pub days_left: i64,
    pub unstudied: usize,
    pub total: usize,
    /// New cards a day needed to see every card before the exam day.
    pub per_day: usize,
}

/// 5 for "N5" down to 1 for "N1"; anything else counts as N5.
pub fn level_rank(level: &str) -> u8 {
    match level {
        "N1" => 1,
        "N2" => 2,
        "N3" => 3,
        "N4" => 4,
        _ => 5,
    }
}

/// True when an exam target counts this level: an N3 target counts N5, N4 and N3.
pub fn level_in_target(level: &str, target: &str) -> bool {
    level_rank(level) >= level_rank(target)
}

/// The cards the daily queue draws from: only what the exam target counts. Cards above it
/// keep their history and return when the target is raised.
pub fn daily_scope(cards: Vec<Card>, target: &str) -> Vec<Card> {
    cards
        .into_iter()
        .filter(|c| level_in_target(&c.jlpt_display, target))
        .collect()
}

/// Countdown and new-card pace for the cards an exam target counts.
pub fn jlpt_plan(
    cards: &[Card],
    reviews: &[ReviewEvent],
    target: &str,
    now_ms: i64,
    tz_offset_minutes: i32,
    target_day: i64,
) -> JlptPlan {
    let mut by_card: BTreeMap<&str, Vec<ReviewEvent>> = BTreeMap::new();
    for ev in reviews {
        by_card
            .entry(ev.card_guid.as_str())
            .or_default()
            .push(ev.clone());
    }
    let (mut total, mut unstudied) = (0_usize, 0_usize);
    for card in cards {
        if !level_in_target(&card.jlpt_display, target) {
            continue;
        }
        total += 1;
        let evs = by_card.get(card.guid.as_str()).map(Vec::as_slice);
        if derive_state_with_mode(
            evs.unwrap_or(&[]),
            now_ms,
            SrsMode::Classic,
            tz_offset_minutes,
        )
        .is_new
        {
            unstudied += 1;
        }
    }
    let days_left = target_day - local_day_index(now_ms, tz_offset_minutes);
    let per_day = unstudied.div_ceil(usize::try_from(days_left.max(1)).unwrap_or(1));
    JlptPlan {
        days_left,
        unstudied,
        total,
        per_day,
    }
}

/// Most new cards a day the app asks for, however close the exam is (D-049).
pub const MAX_NEW_PER_DAY: usize = 20;
/// Seconds per question when there is no history to measure (D-050).
pub const DEFAULT_SECONDS_PER_QUESTION: u32 = 22;
const PACE_WINDOW_DAYS: i64 = 7;
const MAX_QUESTION_SECONDS: i64 = 120;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScheduleStatus {
    OnTrack,
    /// Cards short of `per_day * 7` over the last 7 local days.
    Behind(usize),
}

/// New cards introduced per local day over the last 7 days, oldest first, today last.
/// A card counts on the day of its first counted answer.
pub fn new_cards_last_week(
    reviews: &[ReviewEvent],
    now_ms: i64,
    tz_offset_minutes: i32,
) -> [u32; 7] {
    let today = study_day_index(now_ms, tz_offset_minutes);
    let mut first: BTreeMap<&str, i64> = BTreeMap::new();
    for ev in reviews
        .iter()
        .filter(|e| is_practice(e) && e.srs_counted == 1)
    {
        let slot = first.entry(ev.card_guid.as_str()).or_insert(ev.ts);
        *slot = (*slot).min(ev.ts);
    }
    let mut out = [0_u32; 7];
    for ts in first.into_values() {
        let age = today - study_day_index(ts, tz_offset_minutes);
        if (0..PACE_WINDOW_DAYS).contains(&age) {
            out[(PACE_WINDOW_DAYS - 1 - age) as usize] += 1;
        }
    }
    out
}

/// "Sesuai jadwal" when the last 7 days introduced at least `per_day * 7` new cards (D-047).
pub fn schedule_status(
    reviews: &[ReviewEvent],
    now_ms: i64,
    tz_offset_minutes: i32,
    per_day: usize,
) -> ScheduleStatus {
    let done: usize = new_cards_last_week(reviews, now_ms, tz_offset_minutes)
        .iter()
        .map(|&n| n as usize)
        .sum();
    let want = per_day.saturating_mul(7);
    if done >= want {
        ScheduleStatus::OnTrack
    } else {
        ScheduleStatus::Behind(want - done)
    }
}

/// Average seconds per question over the last 7 days: gaps between answers inside one session,
/// each capped at 120 s so a pause does not count; 22 s when nothing can be measured (D-050).
pub fn avg_seconds_per_question(reviews: &[ReviewEvent], now_ms: i64) -> u32 {
    let since = now_ms - PACE_WINDOW_DAYS * 86_400_000;
    let mut by_session: BTreeMap<&str, Vec<i64>> = BTreeMap::new();
    for ev in reviews.iter().filter(|e| is_practice(e) && e.ts >= since) {
        by_session
            .entry(ev.session_id.as_str())
            .or_default()
            .push(ev.ts);
    }
    let (mut sum, mut n) = (0_i64, 0_i64);
    for ts in by_session.values_mut() {
        ts.sort_unstable();
        for w in ts.windows(2) {
            sum += ((w[1] - w[0]) / 1000).clamp(0, MAX_QUESTION_SECONDS);
            n += 1;
        }
    }
    if n == 0 {
        DEFAULT_SECONDS_PER_QUESTION
    } else {
        u32::try_from((sum + n / 2) / n).unwrap_or(DEFAULT_SECONDS_PER_QUESTION)
    }
}

/// Minutes spent answering today, from the gaps inside each session (capped like the pace).
/// 0 when nothing can be measured.
pub fn minutes_today(reviews: &[ReviewEvent], now_ms: i64, tz_offset_minutes: i32) -> u32 {
    let today = study_day_index(now_ms, tz_offset_minutes);
    let mut by_session: BTreeMap<&str, Vec<i64>> = BTreeMap::new();
    for ev in reviews
        .iter()
        .filter(|e| is_practice(e) && study_day_index(e.ts, tz_offset_minutes) == today)
    {
        by_session
            .entry(ev.session_id.as_str())
            .or_default()
            .push(ev.ts);
    }
    let secs: i64 = by_session
        .values_mut()
        .map(|ts| {
            ts.sort_unstable();
            ts.windows(2)
                .map(|w| ((w[1] - w[0]) / 1000).clamp(0, MAX_QUESTION_SECONDS))
                .sum::<i64>()
        })
        .sum();
    u32::try_from((secs + 59) / 60).unwrap_or(0)
}

/// SRS answers given `days_ago` local days before today (0 = today).
pub fn answers_on_day(
    reviews: &[ReviewEvent],
    now_ms: i64,
    tz_offset_minutes: i32,
    days_ago: i64,
) -> usize {
    let day = study_day_index(now_ms, tz_offset_minutes) - days_ago;
    reviews
        .iter()
        .filter(|e| {
            is_practice(e) && e.srs_counted == 1 && study_day_index(e.ts, tz_offset_minutes) == day
        })
        .count()
}

/// `(mastered, total)` for one kind. Kana has no level; Kanji and Kotoba count up to `target`.
pub fn kind_mastery(
    cards: &[Card],
    reviews: &[ReviewEvent],
    kind: Kind,
    target: &str,
    now_ms: i64,
    mode: SrsMode,
) -> (usize, usize) {
    let by_card = group_reviews_by_card(reviews);
    let (mut mastered, mut total) = (0, 0);
    for card in cards.iter().filter(|c| c.kind == kind) {
        let in_scope = kind == Kind::Kana || level_in_target(&card.jlpt_display, target);
        if !in_scope {
            continue;
        }
        total += 1;
        let evs = by_card.get(card.guid.as_str()).map(Vec::as_slice);
        // Only stage and mastery are read, so the day boundary does not matter.
        mastered +=
            usize::from(derive_state_with_mode(evs.unwrap_or(&[]), now_ms, mode, 0).mastered);
    }
    (mastered, total)
}

/// Minutes for `cards` questions at `secs_per_question`, at least 1 when there is work.
pub fn estimate_minutes(cards: usize, secs_per_question: u32) -> u32 {
    if cards == 0 {
        return 0;
    }
    let secs = cards as u64 * u64::from(secs_per_question);
    u32::try_from(secs.div_ceil(60)).unwrap_or(u32::MAX).max(1)
}

/// Weekday of a local day index, Monday = 0 (day 0 = 1970-01-01, a Thursday).
pub fn weekday_mon0(day: i64) -> usize {
    (day + 3).rem_euclid(7) as usize
}

pub fn compute_progress(
    cards: &[Card],
    reviews: &[ReviewEvent],
    now_ms: i64,
    tz_offset_minutes: i32,
    mode: SrsMode,
    rest_days: &[i64],
) -> ProgressStats {
    let today = study_day_index(now_ms, tz_offset_minutes);
    let mut heat = vec![0_u32; HEAT_PAST_WEEKS * 7 + weekday_mon0(today) + 1];
    let first_day = today - (heat.len() as i64 - 1);
    let (mut answered, mut correct) = (0_u32, 0_u32);
    let mut has_practice = false;
    for ev in reviews.iter().filter(|e| is_practice(e)) {
        has_practice = true;
        let day = study_day_index(ev.ts, tz_offset_minutes);
        if let Ok(i) = usize::try_from(day - first_day)
            && let Some(slot) = heat.get_mut(i)
        {
            *slot += 1;
        }
        if ev.srs_counted == 1 && day <= today && today - day < RETENTION_WINDOW_DAYS {
            answered += 1;
            correct += u32::from(ev.correct == 1);
        }
    }

    let by_card = group_reviews_by_card(reviews);
    let mut forecast = [0_u32; 7];
    let mut mastery = [
        (Kind::Kana, 0, 0),
        (Kind::Kanji, 0, 0),
        (Kind::Kotoba, 0, 0),
    ];
    let mut leeches = Vec::new();
    for card in cards {
        let evs = by_card
            .get(card.guid.as_str())
            .map(Vec::as_slice)
            .unwrap_or(&[]);
        let st = derive_state_with_mode(evs, now_ms, mode, tz_offset_minutes);
        if let Some(m) = mastery.iter_mut().find(|m| m.0 == card.kind) {
            m.1 += usize::from(st.mastered);
            m.2 += 1;
        }
        if let Some(due) = st.due_at {
            let ahead = (study_day_index(due, tz_offset_minutes) - today).max(0);
            if let Some(slot) = forecast.get_mut(ahead as usize) {
                *slot += 1;
            }
        }
        if st.is_leech {
            leeches.push((card.guid.clone(), st.total_wrong));
        }
    }
    leeches.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));

    ProgressStats {
        has_practice,
        streak: compute_streak(reviews, now_ms, tz_offset_minutes, rest_days),
        best_streak: best_streak(reviews, tz_offset_minutes, rest_days),
        heat,
        forecast,
        mastery,
        retention_pct: (correct * 100 + answered / 2)
            .checked_div(answered)
            .map(|p| p.min(100) as u8),
        retention_n: answered,
        leeches,
    }
}

/// Calendar date `(year, month 1..=12, day 1..=31)` of a local day index.
pub fn civil_from_days(day: i64) -> (i64, u32, u32) {
    // Howard Hinnant's days-from-civil inverse, valid for the proleptic Gregorian calendar.
    let z = day + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (yoe + era * 400 + i64::from(m <= 2), m, d)
}

/// Kanji cards for each distinct kanji written in `term`, in reading order.
pub fn kanji_in_word<'a>(term: &str, cards: &'a [Card]) -> Vec<&'a Card> {
    let mut found: Vec<&Card> = Vec::new();
    for ch in term.chars() {
        let hit = cards
            .iter()
            .find(|c| c.kind == Kind::Kanji && c.term.chars().eq([ch]));
        if let Some(card) = hit
            && !found.iter().any(|f| f.guid == card.guid)
        {
            found.push(card);
        }
    }
    found
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParticleAccuracy {
    pub particle: String,
    pub correct: u32,
    pub total: u32,
}

/// Answers from the particle bank grouped by particle, weakest first.
pub fn particle_accuracy(reviews: &[ReviewEvent], items: &[ParticleItem]) -> Vec<ParticleAccuracy> {
    let by_id: BTreeMap<&str, &str> = items
        .iter()
        .map(|i| (i.id.as_str(), i.particle.as_str()))
        .collect();
    let mut tally: BTreeMap<&str, (u32, u32)> = BTreeMap::new();
    for ev in reviews.iter().filter(|e| is_practice(e)) {
        let particle = ev
            .card_guid
            .strip_prefix("kotodama:particle:")
            .and_then(|id| by_id.get(id));
        if let Some(p) = particle {
            let slot = tally.entry(p).or_default();
            slot.0 += u32::from(ev.correct == 1);
            slot.1 += 1;
        }
    }
    let mut out: Vec<ParticleAccuracy> = tally
        .into_iter()
        .map(|(p, (correct, total))| ParticleAccuracy {
            particle: p.to_string(),
            correct,
            total,
        })
        .collect();
    // Compare ratios by cross-multiplying; on a tie the better-sampled particle goes first.
    out.sort_by(|a, b| {
        (u64::from(a.correct) * u64::from(b.total))
            .cmp(&(u64::from(b.correct) * u64::from(a.total)))
            .then_with(|| b.total.cmp(&a.total))
    });
    out
}
