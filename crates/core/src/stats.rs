//! Progress statistics derived purely from the `reviews` event log (v0.10.0, D-033).

use crate::card::{Card, Kind, ReviewEvent};
use crate::drill::group_reviews_by_card;
use crate::srs::{SrsMode, derive_state_with_mode, local_day_index};
use crate::streak::{best_streak, compute_streak, is_practice};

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
    /// `(card_guid, total_wrong)` for leech cards, most-missed first.
    pub leeches: Vec<(String, u32)>,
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
        leeches,
    }
}
