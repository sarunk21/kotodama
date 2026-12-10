//! Progres tab (v0.10.0, D-033). Pure view over `kotodama_core::stats`.

use crate::components::empty_state;
use crate::i18n::{self, fmt_num};
use crate::{illustrations, platform};
use kotodama_core::card::{Card, Kind, ReviewEvent};
use kotodama_core::srs::{SrsMode, local_day_index};
use kotodama_core::stats::{
    ParticleAccuracy, ProgressStats, jlpt_plan, kind_mastery, parse_iso_day, weekday_mon0,
};
use leptos::prelude::*;
use std::collections::BTreeMap;

const PAIR_PREVIEW: usize = 3;
const FSRS_TARGET_PCT: u8 = 90;

/// Heatmap shade (0..=4) for a day's practice count.
fn heat_level(count: u32) -> u8 {
    match count {
        0 => 0,
        1..=5 => 1,
        6..=15 => 2,
        16..=30 => 3,
        _ => 4,
    }
}

/// `settings` key holding the kanji last picked by mistake for `guid`.
pub fn confused_key(guid: &str) -> String {
    format!("confused:{guid}")
}

const KEY_JLPT_DATE_N5: &str = "jlpt_target_date";
const KEY_JLPT_DATE_N4: &str = "jlpt_target_date_n4";
pub const KEY_JLPT_LEVEL: &str = "jlpt_target_level";

/// `(include_n4, exam day)` from settings: the level picked in Progres and its date, if set.
pub fn exam_target(settings: &BTreeMap<String, String>) -> (bool, Option<i64>) {
    let n4 = settings.get(KEY_JLPT_LEVEL).is_some_and(|v| v == "N4");
    let key = if n4 {
        KEY_JLPT_DATE_N4
    } else {
        KEY_JLPT_DATE_N5
    };
    (n4, settings.get(key).and_then(|d| parse_iso_day(d)))
}

/// Exam countdown card, one target date per level; `on_set(key, value)` persists the date and level.
pub fn target_card<F>(
    cards: &[Card],
    reviews: &[ReviewEvent],
    settings: &BTreeMap<String, String>,
    new_per_day: usize,
    on_set: F,
) -> impl IntoView + use<F>
where
    F: Fn(&'static str, String) + Copy + Send + 'static,
{
    let n4 = settings.get(KEY_JLPT_LEVEL).is_some_and(|v| v == "N4");
    let date_key = if n4 {
        KEY_JLPT_DATE_N4
    } else {
        KEY_JLPT_DATE_N5
    };
    let date = settings.get(date_key).cloned().unwrap_or_default();
    let plan = parse_iso_day(&date).map(|target| {
        jlpt_plan(
            cards,
            reviews,
            n4,
            platform::now_ms(),
            platform::tz_offset_minutes(),
            target,
        )
    });
    let level_btn = move |label: &'static str, active: bool| {
        view! {
            <button
                type="button"
                class=if active { "seg-btn active" } else { "seg-btn" }
                aria-pressed=active.to_string()
                on:click=move |_| on_set(KEY_JLPT_LEVEL, label.to_string())
            >{label}</button>
        }
    };
    view! {
        <div class="card">
            <div class="row-between">
                <span class="eyebrow">{i18n::JLPT_EYEBROW}</span>
                {plan.as_ref().map(|p| view! { <span class="muted-sm accent-text">{i18n::jlpt_countdown(p.days_left)}</span> })}
            </div>
            <div class="seg-group mt-10">{level_btn("N5", !n4)}{level_btn("N4", n4)}</div>
            <label class="muted-sm mt-10 jlpt-date">
                <span>{i18n::jlpt_date_label(if n4 { "N4" } else { "N5" })}</span>
                <input class="field-input" type="date" prop:value=date.clone() on:change=move |ev| on_set(date_key, event_target_value(&ev)) />
            </label>
            {match plan {
                None => view! { <div class="muted-sm mt-10">{i18n::JLPT_PICK_HINT}</div> }.into_any(),
                Some(p) => view! {
                    <div class="setting-val-ink mt-10">{i18n::jlpt_remaining(p.unstudied, p.total)}</div>
                    {(p.days_left > 0).then(|| view! {
                        <div class="muted-sm mt-6">{if p.unstudied == 0 { i18n::JLPT_ALL_SEEN.to_string() } else { i18n::jlpt_pace(p.per_day, new_per_day) }}</div>
                    })}
                    <button type="button" class="btn btn-secondary btn-compact mt-10" on:click=move |_| on_set(date_key, String::new())>{i18n::JLPT_CLEAR}</button>
                }.into_any(),
            }}
        </div>
    }
}

/// Station-by-station progress for the exam level, counted the same way as Beranda,
/// and one row folding the level outside it.
pub fn route_summary<B>(
    cards: &[Card],
    reviews: &[ReviewEvent],
    settings: &BTreeMap<String, String>,
    mode: SrsMode,
    on_browse: B,
) -> (AnyView, Option<AnyView>)
where
    B: Fn() + Copy + Send + 'static,
{
    let (n4, exam_day) = exam_target(settings);
    let level = if n4 { "N4" } else { "N5" };
    let (now, tz) = (platform::now_ms(), platform::tz_offset_minutes());
    let title = match exam_day {
        Some(day) => format!(
            "{} · {}",
            i18n::route_title(level),
            i18n::jlpt_countdown(day - local_day_index(now, tz))
        ),
        None => i18n::route_title(level),
    };
    let rows = [
        (Kind::Kana, i18n::MODE_KANA.to_string()),
        (Kind::Kanji, i18n::route_station(i18n::MODE_KANJI, level)),
        (Kind::Kotoba, i18n::route_station(i18n::MODE_KOTOBA, level)),
    ]
    .map(|(kind, name)| {
        let (done, total) = kind_mastery(cards, reviews, kind, n4, now, mode);
        let counts = format!("{}/{}", fmt_num(done), fmt_num(total));
        let line = if total > 0 && done >= total {
            i18n::route_line_done(&counts)
        } else if let Some(day) = exam_day {
            let of_kind: Vec<Card> = cards.iter().filter(|c| c.kind == kind).cloned().collect();
            let plan = jlpt_plan(&of_kind, reviews, n4, now, tz, day);
            if plan.days_left > 0 && plan.per_day > 0 {
                i18n::route_line_pace(&counts, plan.per_day)
            } else {
                counts
            }
        } else {
            counts
        };
        let pct = (done * 100).checked_div(total).unwrap_or(0);
        view! {
            <div class="mt-10">
                <div class="row-between">
                    <span class="setting-val-ink">{name}</span>
                    <span class="muted-sm">{line}</span>
                </div>
                <div class="progress-track mt-6"><div class="progress-fill" style=format!("width:{pct}%;")></div></div>
            </div>
        }
    })
    .into_iter()
    .collect_view();
    let route = view! {
        <section class="mod mod-pad">
            <span class="mod-tab">{title}</span>
            {rows}
        </section>
    }
    .into_any();

    // The app ships N5 and N4 only, so "other levels" is N4 while the exam is N5.
    let n4_only = |kind| {
        let (all_done, all) = kind_mastery(cards, reviews, kind, true, now, mode);
        let (n5_done, n5) = kind_mastery(cards, reviews, kind, false, now, mode);
        (all_done - n5_done, all - n5)
    };
    let (kotoba, kanji) = (n4_only(Kind::Kotoba), n4_only(Kind::Kanji));
    let others = (!n4 && kotoba.1 + kanji.1 > 0).then(|| {
        view! {
            <section class="mod">
                <button class="mod-row" on:click=move |_| on_browse()>
                    <span><div class="t">{i18n::PROGRESS_OTHER_LEVELS}</div><div class="s">{i18n::other_levels_line("N4", kotoba, kanji)}</div></span>
                    <span class="go">{i18n::PROGRESS_OTHER_GO}</span>
                </button>
            </section>
        }
        .into_any()
    });
    (route, others)
}

/// `(card, mistaken_for)` guid pairs recorded under `confused:` settings keys.
pub fn confused_pairs(
    cards: &[Card],
    settings: &BTreeMap<String, String>,
) -> Vec<(String, String)> {
    settings
        .iter()
        .filter_map(|(key, term)| {
            let guid = key.strip_prefix("confused:")?;
            let card = cards.iter().find(|c| c.guid == guid)?;
            let other = cards
                .iter()
                .find(|c| c.kind == card.kind && c.guid != card.guid && &c.term == term)?;
            Some((card.guid.clone(), other.guid.clone()))
        })
        .collect()
}

#[allow(clippy::too_many_arguments)] // one view, each argument is a distinct input
pub fn view<S, L, P, C>(
    stats: ProgressStats,
    cards: &[Card],
    settings: &BTreeMap<String, String>,
    particles: Vec<ParticleAccuracy>,
    target: AnyView,
    (route, other_levels): (AnyView, Option<AnyView>),
    srs_mode: SrsMode,
    on_start: S,
    on_leech_all: L,
    on_particle: P,
    on_pairs: C,
) -> impl IntoView + use<S, L, P, C>
where
    S: Fn() + Copy + Send + 'static,
    L: Fn() + Copy + Send + 'static,
    P: Fn(String) + Copy + Send + 'static,
    C: Fn() + Copy + Send + 'static,
{
    let header = view! {
        <header class="app-bar">
            <div class="title-block">
                <h1 class="app-title">{i18n::NAV_PROGRESS}</h1>
            </div>
        </header>
    };

    if !stats.has_practice {
        return view! {
            {header}
            <main class="content">
                {empty_state(
                    illustrations::ILL_RAIL,
                    200,
                    i18n::PROGRESS_EMPTY_TITLE,
                    i18n::PROGRESS_EMPTY_SUB,
                    Some((i18n::HOME_START_DRILL, Box::new(on_start))),
                )}
                {target}
            </main>
        }
        .into_any();
    }

    let today = local_day_index(platform::now_ms(), platform::tz_offset_minutes());
    let active_days = stats.heat.iter().filter(|&&c| c > 0).count();
    let heat_label = i18n::heat_label(active_days, stats.heat.len());
    let heat_cells = stats
        .heat
        .iter()
        .map(|&c| view! { <i class=format!("heat-cell heat-{}", heat_level(c))></i> })
        .collect_view();

    let peak = stats.forecast.iter().copied().max().unwrap_or(0).max(1);
    let bars = stats
        .forecast
        .iter()
        .enumerate()
        .map(|(i, &n)| {
            let day = if i == 0 {
                i18n::PROGRESS_TODAY
            } else {
                i18n::WEEKDAYS_SHORT[weekday_mon0(today + i as i64)]
            };
            let height = n * 48 / peak;
            view! {
                <div class=if i == 0 { "fc-col now" } else { "fc-col" }>
                    <span class="fc-num">{fmt_num(n as usize)}</span>
                    <div class="fc-bar" style=format!("height:{height}px;")></div>
                    <span class="fc-day">{day}</span>
                </div>
            }
        })
        .collect_view();

    let retention = match stats.retention_pct {
        Some(p) if srs_mode == SrsMode::Fsrs => {
            i18n::retention_with_target(p, FSRS_TARGET_PCT, stats.retention_n)
        }
        Some(p) => i18n::retention_plain(p, stats.retention_n),
        None => i18n::PROGRESS_NO_DATA.to_string(),
    };

    let leech_total = stats.leeches.len();
    let term = |g: &str| {
        cards
            .iter()
            .find(|c| c.guid == g)
            .map(|c| c.term.clone())
            .unwrap_or_default()
    };
    let weak_row = stats.leeches.first().map(|(guid, _)| {
        let top = term(guid);
        let sub = match settings.get(&confused_key(guid)) {
            Some(other) => i18n::weak_top_confused(&top, other),
            None => i18n::weak_top(&top),
        };
        view! {
            <button class="mod-row" on:click=move |_| on_leech_all()>
                <span><div class="t">{i18n::leech_banner_title(leech_total)}</div><div class="s">{sub}</div></span>
                <span class="go">{i18n::ROW_PRACTICE}</span>
            </button>
        }
    });
    let pairs = confused_pairs(cards, settings);
    let pairs_row = (!pairs.is_empty()).then(|| {
        let sample = pairs
            .iter()
            .take(PAIR_PREVIEW)
            .map(|(a, b)| i18n::confused_pair(&term(a), &term(b)))
            .collect::<Vec<_>>()
            .join(" · ");
        view! {
            <button class="mod-row" on:click=move |_| on_pairs()>
                <span><div class="t">{format!("{} ({})", i18n::PROGRESS_PAIRS, pairs.len())}</div><div class="s">{sample}</div></span>
                <span class="go">{i18n::ROW_PRACTICE}</span>
            </button>
        }
    });
    let weak_card = (weak_row.is_some() || pairs_row.is_some())
        .then(|| view! { <section class="mod">{weak_row}{pairs_row}</section> });

    let particle_card = particles.first().map(|p| p.particle.clone()).map(|weakest| {
        let rows = particles
            .iter()
            .map(|p| view! {
                <div class="row-between mt-10">
                    <span class="setting-val-ink">{i18n::particle_name(&p.particle)}</span>
                    <span class="muted-sm">{i18n::particle_score(p.correct, p.total)}</span>
                </div>
            })
            .collect_view();
        view! {
            <div class="card">
                <div class="row-between">
                    <span class="eyebrow">{i18n::PROGRESS_PARTICLES}</span>
                    <button class="btn btn-secondary btn-compact" on:click=move |_| on_particle(weakest.clone())>{i18n::PROGRESS_PARTICLE_WEAKEST}</button>
                </div>
                {rows}
            </div>
        }
    });

    view! {
        {header}
        <main class="content">
            {route}
            {target}
            <section class="mod mod-pad">
                <span class="mod-tab">{i18n::PROGRESS_RETENTION}</span>
                <div class="setting-val-ink">{retention}</div>
            </section>
            <div class="card">
                <div class="eyebrow">{i18n::PROGRESS_FORECAST}</div>
                <div class="fc-row mt-10">{bars}</div>
            </div>
            {weak_card}
            {particle_card}
            {other_levels}
            <div class="card">
                <div class="row-between">
                    <span class="eyebrow">{i18n::PROGRESS_ACTIVITY}</span>
                    <span class="muted-sm accent-text">{i18n::streak_best(stats.streak, stats.best_streak)}</span>
                </div>
                <div class="heat-wrap mt-10">
                    <div class="heat-days" aria-hidden="true">
                        <span>{i18n::HEAT_DAY_MON}</span><span></span><span>{i18n::HEAT_DAY_WED}</span><span></span><span>{i18n::HEAT_DAY_FRI}</span><span></span><span></span>
                    </div>
                    <div class="heat-grid" role="img" aria-label=heat_label>{heat_cells}</div>
                </div>
                <div class="heat-legend" aria-hidden="true">
                    <span>{i18n::HEAT_LESS}</span>
                    <i class="heat-cell"></i><i class="heat-cell heat-1"></i><i class="heat-cell heat-2"></i><i class="heat-cell heat-3"></i><i class="heat-cell heat-4"></i>
                    <span>{i18n::HEAT_MORE}</span>
                </div>
            </div>
        </main>
    }
    .into_any()
}
