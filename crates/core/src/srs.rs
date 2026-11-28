use crate::card::{CardState, ReviewEvent};

pub const INTERVAL_DAYS: [i64; 5] = [1, 3, 7, 14, 30];
pub const MAX_STAGE: u8 = 5;
pub const MASTERED_STAGE: u8 = 3;
pub const MS_PER_DAY: i64 = 86_400_000;

/// Derives deterministic SRS state for a single card from its review events (SPEC.md §7).
pub fn derive_state(events: &[ReviewEvent], now_ms: i64) -> CardState {
    let mut counted: Vec<&ReviewEvent> = events.iter().filter(|e| e.srs_counted == 1).collect();
    counted.sort_by_key(|e| e.ts);

    let mut stage: u8 = 0;
    let mut last_ts: Option<i64> = None;
    let mut total_wrong: u32 = 0;
    let mut manual_due = false;

    for ev in &counted {
        if ev.qtype == "mark_known" && ev.correct == 1 {
            stage = stage.max(MASTERED_STAGE);
            manual_due = false;
        } else if ev.qtype == "reset_due" {
            stage = 1;
            manual_due = true;
        } else if ev.correct == 1 {
            stage = (stage + 1).min(MAX_STAGE);
            manual_due = false;
        } else {
            stage = 1;
            total_wrong += 1;
            manual_due = false;
        }
        last_ts = Some(ev.ts);
    }

    let due_at = if manual_due {
        last_ts
    } else if stage >= 1 {
        let idx = (stage as usize)
            .saturating_sub(1)
            .min(INTERVAL_DAYS.len() - 1);
        last_ts.map(|ts| ts.saturating_add(INTERVAL_DAYS[idx] * MS_PER_DAY))
    } else {
        None
    };

    let mastered = stage >= MASTERED_STAGE;
    let is_new = counted.is_empty();
    let is_due = due_at.is_some_and(|d| now_ms >= d);

    // Leech (D-020): >= 2 wrong in last 3 counted events, or >= 3 total wrong and not mastered
    let recent_wrong = counted
        .iter()
        .rev()
        .take(3)
        .filter(|e| e.correct == 0)
        .count();
    let is_leech = recent_wrong >= 2 || (total_wrong >= 3 && !mastered);

    CardState {
        stage,
        last_ts,
        due_at,
        mastered,
        is_new,
        is_due,
        is_leech,
        total_reviews: counted.len() as u32,
        total_wrong,
    }
}

/// Returns the local day index (days since unix epoch in user's local timezone).
pub fn local_day_index(ts_ms: i64, tz_offset_minutes: i32) -> i64 {
    let shifted = ts_ms.saturating_add((tz_offset_minutes as i64) * 60_000);
    shifted.div_euclid(MS_PER_DAY)
}
