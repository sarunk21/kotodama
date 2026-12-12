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

/// Rest days the learner planned, stored as comma separated local day indices.
pub fn parse_rest_days(csv: &str) -> Vec<i64> {
    csv.split(',')
        .filter_map(|d| d.trim().parse().ok())
        .collect()
}

/// Consecutive practice days up to today or yesterday (SPEC.md §7). A day in `rest` never breaks
/// the run and adds nothing to it unless it was practised.
pub fn compute_streak(
    events: &[ReviewEvent],
    now_ms: i64,
    tz_offset_minutes: i32,
    rest: &[i64],
) -> u32 {
    let days = practice_days(events, tz_offset_minutes);
    let today = local_day_index(now_ms, tz_offset_minutes);
    // Today is still open, so an unpractised today does not break anything yet.
    let mut cursor = if days.contains(&today) {
        today
    } else {
        today - 1
    };
    let mut streak = 0_u32;
    loop {
        if days.contains(&cursor) {
            streak += 1;
        } else if !rest.contains(&cursor) {
            return streak;
        }
        cursor -= 1;
    }
}

/// Longest run of practice days ever, bridging planned rest days.
pub fn best_streak(events: &[ReviewEvent], tz_offset_minutes: i32, rest: &[i64]) -> u32 {
    let (mut best, mut run, mut prev) = (0_u32, 0_u32, None);
    for day in practice_days(events, tz_offset_minutes) {
        let joined = prev.is_some_and(|p| (p + 1..day).all(|d| rest.contains(&d)));
        run = if joined { run + 1 } else { 1 };
        best = best.max(run);
        prev = Some(day);
    }
    best
}
