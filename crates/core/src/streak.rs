use crate::card::ReviewEvent;
use crate::srs::local_day_index;
use std::collections::HashSet;

/// Computes consecutive local days (up to today or yesterday) with >= 1 review event (SPEC.md §7).
pub fn compute_streak(events: &[ReviewEvent], now_ms: i64, tz_offset_minutes: i32) -> u32 {
    if events.is_empty() {
        return 0;
    }
    let days: HashSet<i64> = events
        .iter()
        .map(|e| local_day_index(e.ts, tz_offset_minutes))
        .collect();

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
