use crate::card::ReviewEvent;
use crate::srs::local_day_index;
use std::collections::BTreeSet;

/// True for real study activity (SRS, free practice, retries, Mode Motor), false for the manual
/// bookkeeping actions that must not pollute streak or activity statistics (SPEC.md §7, D-033).
pub fn is_practice(ev: &ReviewEvent) -> bool {
    !matches!(
        ev.qtype.as_str(),
        "mark_known" | "unmark_known" | "reset_due"
    ) && !crate::card::is_void_marker(ev)
}

fn practice_days(events: &[ReviewEvent], tz_offset_minutes: i32) -> BTreeSet<i64> {
    events
        .iter()
        .filter(|e| is_practice(e))
        .map(|e| local_day_index(e.ts, tz_offset_minutes))
        .collect()
}

/// Computes consecutive local days (up to today or yesterday) with >= 1 practice event (SPEC.md §7).
pub fn compute_streak(events: &[ReviewEvent], now_ms: i64, tz_offset_minutes: i32) -> u32 {
    let days = practice_days(events, tz_offset_minutes);
    let today = local_day_index(now_ms, tz_offset_minutes);
    let mut cursor = if days.contains(&today) {
        today
    } else if days.contains(&(today - 1)) {
        today - 1
    } else {
        return 0;
    };

    let mut streak = 0_u32;
    while days.contains(&cursor) {
        streak += 1;
        cursor -= 1;
    }
    streak
}

/// Longest run of consecutive local practice days ever.
pub fn best_streak(events: &[ReviewEvent], tz_offset_minutes: i32) -> u32 {
    let (mut best, mut run, mut prev) = (0_u32, 0_u32, None);
    for day in practice_days(events, tz_offset_minutes) {
        run = if prev == Some(day - 1) { run + 1 } else { 1 };
        best = best.max(run);
        prev = Some(day);
    }
    best
}
