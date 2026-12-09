//! Progress statistics derived purely from the `reviews` event log (v0.10.0, D-033).

use crate::card::{Card, Kind, ReviewEvent};
use crate::drill::group_reviews_by_card;
use crate::particles::ParticleItem;
use crate::srs::{SrsMode, derive_state_with_mode, local_day_index};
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

/// Countdown and new-card pace for an N5 target, or N4 (which includes N5).
pub fn jlpt_plan(
    cards: &[Card],
    reviews: &[ReviewEvent],
    include_n4: bool,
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
        let in_scope = card.jlpt_display == "N5" || (include_n4 && card.jlpt_display == "N4");
        if !in_scope {
            continue;
        }
        total += 1;
        let evs = by_card.get(card.guid.as_str()).map(Vec::as_slice);
        if derive_state_with_mode(evs.unwrap_or(&[]), now_ms, SrsMode::Classic).is_new {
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
) -> ProgressStats {
    let today = local_day_index(now_ms, tz_offset_minutes);
    let mut heat = vec![0_u32; HEAT_PAST_WEEKS * 7 + weekday_mon0(today) + 1];
    let first_day = today - (heat.len() as i64 - 1);
    let (mut answered, mut correct) = (0_u32, 0_u32);
    let mut has_practice = false;
    for ev in reviews.iter().filter(|e| is_practice(e)) {
        has_practice = true;
        let day = local_day_index(ev.ts, tz_offset_minutes);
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
        let st = derive_state_with_mode(evs, now_ms, mode);
        if let Some(m) = mastery.iter_mut().find(|m| m.0 == card.kind) {
            m.1 += usize::from(st.mastered);
            m.2 += 1;
        }
        if let Some(due) = st.due_at {
            let ahead = (local_day_index(due, tz_offset_minutes) - today).max(0);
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
        streak: compute_streak(reviews, now_ms, tz_offset_minutes),
        best_streak: best_streak(reviews, tz_offset_minutes),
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
