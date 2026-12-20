use crate::card::{CardState, ReviewEvent};
use serde::{Deserialize, Serialize};
use std::borrow::Borrow;

pub const INTERVAL_DAYS: [i64; 5] = [1, 3, 7, 14, 30];
pub const MAX_STAGE: u8 = 5;
pub const MASTERED_STAGE: u8 = 3;
pub const MS_PER_DAY: i64 = 86_400_000;
/// A study day starts at 04:00 local time, so late-night answers belong to the day before.
pub const DAY_ROLLOVER_HOURS: i64 = 4;
const ROLLOVER_MS: i64 = DAY_ROLLOVER_HOURS * 3_600_000;

/// Selectable SRS scheduler algorithm (v0.6.0).
/// Both modes derive 100% deterministically from the exact same `reviews` event log.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SrsMode {
    #[default]
    Classic,
    Fsrs,
}

impl SrsMode {
    pub fn from_setting(s: &str) -> Self {
        if s.eq_ignore_ascii_case("fsrs") {
            SrsMode::Fsrs
        } else {
            SrsMode::Classic
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            SrsMode::Classic => "classic",
            SrsMode::Fsrs => "fsrs",
        }
    }
}

/// Derives deterministic Classic SRS state (SPEC.md §7) with days counted in UTC.
pub fn derive_state<E: Borrow<ReviewEvent>>(events: &[E], now_ms: i64) -> CardState {
    derive_state_with_mode(events, now_ms, SrsMode::Classic, 0)
}

/// Derives deterministic SRS state using either Classic Stage 0–5 or FSRS DSR (v0.6.0).
/// A scheduled card falls due at the start (04:00 local) of its due day (D-071).
/// Takes events or references to them, so callers can group the log without copying it.
pub fn derive_state_with_mode<E: Borrow<ReviewEvent>>(
    events: &[E],
    now_ms: i64,
    mode: SrsMode,
    tz_offset_minutes: i32,
) -> CardState {
    match mode {
        SrsMode::Classic => derive_classic(events, now_ms, tz_offset_minutes),
        SrsMode::Fsrs => derive_fsrs(events, now_ms, tz_offset_minutes),
    }
}

/// Start (04:00 local) of the study day `days` after the study day of `last_ts`.
pub fn due_day_start(last_ts: i64, days: i64, tz_offset_minutes: i32) -> i64 {
    let day = study_day_index(last_ts, tz_offset_minutes).saturating_add(days);
    day.saturating_mul(MS_PER_DAY)
        .saturating_sub((tz_offset_minutes as i64) * 60_000)
        .saturating_add(ROLLOVER_MS)
}

/// Study day of a moment: like `local_day_index`, but the day turns at 04:00.
pub fn study_day_index(ts_ms: i64, tz_offset_minutes: i32) -> i64 {
    local_day_index(ts_ms.saturating_sub(ROLLOVER_MS), tz_offset_minutes)
}

/// Answered questions only: manual actions (mark known, reschedule) are not practice.
fn practice_count(counted: &[&ReviewEvent]) -> u32 {
    counted
        .iter()
        .filter(|e| crate::streak::is_practice(e))
        .count() as u32
}

fn derive_classic<E: Borrow<ReviewEvent>>(
    events: &[E],
    now_ms: i64,
    tz_offset_minutes: i32,
) -> CardState {
    let mut counted: Vec<&ReviewEvent> = events
        .iter()
        .map(Borrow::borrow)
        .filter(|e| e.srs_counted == 1)
        .collect();
    counted.sort_by_key(|e| e.ts);

    let mut stage: u8 = 0;
    let mut last_ts: Option<i64> = None;
    let mut total_wrong: u32 = 0;
    let mut manual_due = false;
    let mut known_suspended = false;

    for ev in &counted {
        if ev.qtype == "unmark_known" {
            stage = 0;
            last_ts = None;
            manual_due = false;
            known_suspended = false;
            continue;
        } else if ev.qtype == "mark_known" && ev.correct == 1 {
            stage = MAX_STAGE;
            manual_due = false;
            known_suspended = true;
        } else if ev.qtype == "reset_due" {
            stage = 1;
            manual_due = true;
            known_suspended = false;
        } else if ev.correct == 1 {
            stage = (stage + 1).min(MAX_STAGE);
            manual_due = false;
            known_suspended = false;
        } else {
            stage = 1;
            total_wrong += 1;
            manual_due = false;
            known_suspended = false;
        }
        last_ts = Some(ev.ts);
    }

    let due_at = if known_suspended {
        None
    } else if manual_due {
        last_ts
    } else if stage >= 1 {
        let idx = (stage as usize)
            .saturating_sub(1)
            .min(INTERVAL_DAYS.len() - 1);
        last_ts.map(|ts| due_day_start(ts, INTERVAL_DAYS[idx], tz_offset_minutes))
    } else {
        None
    };

    let mastered = stage >= MASTERED_STAGE;
    let is_new = stage == 0;
    let is_due = due_at.is_some_and(|d| now_ms >= d);

    let recent_wrong = counted
        .iter()
        .rev()
        .take(3)
        .filter(|e| e.correct == 0 && e.qtype != "unmark_known" && e.qtype != "reset_due")
        .count();
    let is_leech = !known_suspended && (recent_wrong >= 2 || (total_wrong >= 3 && !mastered));

    CardState {
        stage,
        last_ts,
        due_at,
        mastered,
        is_new,
        is_due,
        is_leech,
        total_reviews: practice_count(&counted),
        total_wrong,
        stability_days: None,
        difficulty: None,
        retrievability_pct: None,
    }
}

/// FSRS-4.5 DSR (Difficulty, Stability, Retrievability) scheduler targeting 90% retention.
/// Computed purely from the existing binary (`correct = 0 | 1`) event-sourced review log.
fn derive_fsrs<E: Borrow<ReviewEvent>>(
    events: &[E],
    now_ms: i64,
    tz_offset_minutes: i32,
) -> CardState {
    let mut counted: Vec<&ReviewEvent> = events
        .iter()
        .map(Borrow::borrow)
        .filter(|e| e.srs_counted == 1)
        .collect();
    counted.sort_by_key(|e| e.ts);

    if counted.is_empty() {
        return CardState {
            stage: 0,
            last_ts: None,
            due_at: None,
            mastered: false,
            is_new: true,
            is_due: false,
            is_leech: false,
            total_reviews: 0,
            total_wrong: 0,
            stability_days: None,
            difficulty: None,
            retrievability_pct: None,
        };
    }

    let mut stability: f64 = 0.0;
    let mut difficulty: f64 = 5.0; // 1.0 (easiest) .. 10.0 (hardest)
    let mut last_ts: Option<i64> = None;
    let mut total_wrong: u32 = 0;
    let mut manual_due = false;
    let mut known_suspended = false;

    for ev in &counted {
        if ev.qtype == "unmark_known" {
            stability = 0.0;
            difficulty = 5.0;
            last_ts = None;
            manual_due = false;
            known_suspended = false;
            continue;
        }
        if ev.qtype == "mark_known" && ev.correct == 1 {
            stability = stability.max(30.0);
            difficulty = difficulty.min(4.0);
            manual_due = false;
            known_suspended = true;
            last_ts = Some(ev.ts);
            continue;
        }
        if ev.qtype == "reset_due" {
            stability = stability.clamp(0.5, 1.0);
            manual_due = true;
            known_suspended = false;
            last_ts = Some(ev.ts);
            continue;
        }

        known_suspended = false;
        if let Some(prev_ts) = last_ts {
            let elapsed_days = ((ev.ts - prev_ts).max(0) as f64) / (MS_PER_DAY as f64);
            let retrievability = fsrs_retrievability(elapsed_days, stability);
            if ev.correct == 1 {
                // Mean-reversion of difficulty downward on success
                difficulty = (difficulty - 0.35 + 0.08 * (4.5 - difficulty)).clamp(1.0, 10.0);
                // FSRS stability growth: harder cards grow slower, near-forgetting recall yields biggest boost
                let d_factor = (11.0 - difficulty).max(1.0);
                let s_decay = stability.max(0.5).powf(-0.18);
                let r_boost = ((1.0 - retrievability) * 1.9).exp() - 1.0;
                let gain = 1.0 + 0.42 * d_factor * s_decay * r_boost.max(0.15);
                stability = (stability * gain).clamp(1.0, 365.0);
                manual_due = false;
            } else {
                total_wrong += 1;
                // Difficulty rises, stability shrinks proportionally (avoids SM-2 ease hell)
                difficulty = (difficulty + 0.85).clamp(1.0, 10.0);
                let d_pen = difficulty.powf(-0.25);
                let s_keep = (stability.max(0.5) + 1.0).powf(0.25);
                let r_pen = (1.0 - retrievability).max(0.05).exp();
                stability = (0.75 * d_pen * s_keep * r_pen).clamp(0.5, stability.min(5.0));
                manual_due = false;
            }
        } else if ev.correct == 1 {
            stability = 2.4;
            difficulty = 4.6;
            manual_due = false;
        } else {
            total_wrong += 1;
            stability = 0.6;
            difficulty = 6.2;
            manual_due = false;
        }

        last_ts = Some(ev.ts);
    }

    if last_ts.is_none() {
        return CardState {
            stage: 0,
            last_ts: None,
            due_at: None,
            mastered: false,
            is_new: true,
            is_due: false,
            is_leech: false,
            total_reviews: practice_count(&counted),
            total_wrong,
            stability_days: None,
            difficulty: None,
            retrievability_pct: None,
        };
    }

    // For desired retention R = 0.90, FSRS interval I = round(S * 9 * (1/0.9 - 1)) = round(S)
    let interval_days = (stability.round() as i64).clamp(1, 365);
    let due_at = if known_suspended {
        None
    } else if manual_due {
        last_ts
    } else {
        last_ts.map(|ts| due_day_start(ts, interval_days, tz_offset_minutes))
    };

    let elapsed_now = last_ts
        .map(|ts| ((now_ms - ts).max(0) as f64) / (MS_PER_DAY as f64))
        .unwrap_or(0.0);
    let r_now = fsrs_retrievability(elapsed_now, stability);
    let retrievability_pct = (r_now * 100.0).round().clamp(0.0, 100.0) as u8;

    let stage: u8 = if stability >= 30.0 {
        5
    } else if stability >= 14.0 {
        4
    } else if stability >= 7.0 {
        3
    } else if stability >= 2.5 {
        2
    } else {
        1
    };

    let mastered = stage >= MASTERED_STAGE;
    let is_due = due_at.is_some_and(|d| now_ms >= d);

    let recent_wrong = counted
        .iter()
        .rev()
        .take(3)
        .filter(|e| e.correct == 0 && e.qtype != "unmark_known" && e.qtype != "reset_due")
        .count();
    let is_leech = !known_suspended && (recent_wrong >= 2 || (total_wrong >= 3 && !mastered));

    CardState {
        stage,
        last_ts,
        due_at,
        mastered,
        is_new: false,
        is_due,
        is_leech,
        total_reviews: practice_count(&counted),
        total_wrong,
        stability_days: Some((stability * 10.0).round() as f32 / 10.0),
        difficulty: Some((difficulty * 10.0).round() as f32 / 10.0),
        retrievability_pct: Some(retrievability_pct),
    }
}

fn fsrs_retrievability(elapsed_days: f64, stability_days: f64) -> f64 {
    let s = stability_days.max(0.1);
    (1.0 + elapsed_days.max(0.0) / (9.0 * s)).powi(-1)
}

/// Returns the local day index (days since unix epoch in user's local timezone).
pub fn local_day_index(ts_ms: i64, tz_offset_minutes: i32) -> i64 {
    let shifted = ts_ms.saturating_add((tz_offset_minutes as i64) * 60_000);
    shifted.div_euclid(MS_PER_DAY)
}
