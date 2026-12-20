//! Progres tab (v0.10.0, D-033). Pure view over `kotodama_core::stats`.

use crate::components::{empty_state, mixed_text};
use crate::i18n::{self, fmt_num};
use crate::{illustrations, platform};
use kotodama_core::card::{Card, Kind, ReviewEvent};
use kotodama_core::srs::{SrsMode, local_day_index, study_day_index};
use kotodama_core::stats::{
    ParticleAccuracy, ProgressStats, civil_from_days, jlpt_plan, kind_mastery, level_in_target,
    parse_iso_day, weekday_mon0,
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

pub const KEY_JLPT_LEVEL: &str = "jlpt_target_level";

/// Levels from easiest to hardest, each with the setting that holds its exam date.
pub const LEVELS: [(&str, &str); 5] = [
    ("N5", "jlpt_target_date"),
    ("N4", "jlpt_target_date_n4"),
    ("N3", "jlpt_target_date_n3"),
    ("N2", "jlpt_target_date_n2"),
    ("N1", "jlpt_target_date_n1"),
];

fn target_entry(settings: &BTreeMap<String, String>) -> (&'static str, &'static str) {
    let picked = settings.get(KEY_JLPT_LEVEL);
    LEVELS
        .into_iter()
        .find(|(level, _)| picked.is_some_and(|v| v == level))
        .unwrap_or(LEVELS[0])
}

/// The app has kanji up to N4, so a higher target still names that station N4.
pub fn kanji_level(level: &'static str) -> &'static str {
    if matches!(level, "N5" | "N4") {
        level
    } else {
        "N4"
    }
}

pub fn target_level(settings: &BTreeMap<String, String>) -> &'static str {
    target_entry(settings).0
}

/// `(level, exam day)` from settings: the level picked in Progres and its date, if set.
pub fn exam_target(settings: &BTreeMap<String, String>) -> (&'static str, Option<i64>) {
    let (level, key) = target_entry(settings);
    (level, settings.get(key).and_then(|d| parse_iso_day(d)))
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
    let (level, date_key) = target_entry(settings);
    // N5 and N4 ship with the app; words for higher levels come from the user's files.
    let missing: Vec<&'static str> = LEVELS
        .iter()
        .map(|(lv, _)| *lv)
        .filter(|lv| level_in_target(lv, level) && !cards.iter().any(|c| c.jlpt_display == *lv))
        .collect();
    let date = settings.get(date_key).cloned().unwrap_or_default();
    let plan = parse_iso_day(&date).map(|target| {
        jlpt_plan(
            cards,
            reviews,
            level,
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
            <div class="seg-group mt-10">{LEVELS.iter().map(|(lv, _)| level_btn(lv, *lv == level)).collect_view()}</div>
            {(!missing.is_empty()).then(|| view! { <div class="muted-sm mt-6">{i18n::jlpt_missing(&missing.join(", "))}</div> })}
            <div class="muted-sm mt-10">{i18n::jlpt_date_label(level)}</div>
            {date_field(date.clone(), move |day| on_set(date_key, day))}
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

/// Exam date with a calendar drawn by the app: the Android date dialog ignores the app theme.
fn date_field<F>(value: String, on_pick: F) -> impl IntoView
where
    F: Fn(String) + Copy + Send + 'static,
{
    let today = local_day_index(platform::now_ms(), platform::tz_offset_minutes());
    let chosen = parse_iso_day(&value);
    let label = chosen.map_or_else(
        || i18n::DATE_PICK.to_string(),
        |day| {
            let (y, m, d) = civil_from_days(day);
            i18n::route_date(d, m, y)
        },
    );
    let (now_year, now_month, _) = civil_from_days(today);
    let (start_year, start_month, _) = civil_from_days(chosen.unwrap_or(today));
    let (open, set_open) = signal(false);
    let (shown, set_shown) = signal((start_year, start_month));
    let first_of = |y: i64, m: u32| parse_iso_day(&format!("{y:04}-{m:02}-01"));
    let calendar = move || {
        let (year, month) = shown.get();
        let next = if month == 12 {
            (year + 1, 1)
        } else {
            (year, month + 1)
        };
        let prev = if month == 1 {
            (year - 1, 12)
        } else {
            (year, month - 1)
        };
        let first = first_of(year, month).unwrap_or(today);
        let length = first_of(next.0, next.1).map_or(31, |n| n - first);
        let blanks = weekday_mon0(first);
        view! {
            <div class="cal">
                <div class="cal-head">
                    <button type="button" class="icon-btn cal-prev" aria-label=i18n::DATE_PREV_MONTH disabled=(year, month) <= (now_year, now_month) on:click=move |_| set_shown.set(prev) inner_html=crate::ICON_CHEVRON></button>
                    <span class="cal-title">{i18n::month_title(month, year)}</span>
                    <button type="button" class="icon-btn" aria-label=i18n::DATE_NEXT_MONTH on:click=move |_| set_shown.set(next) inner_html=crate::ICON_CHEVRON></button>
                </div>
                <div class="cal-grid">
                    {i18n::WEEKDAYS_SHORT.iter().map(|w| view! { <span class="cal-week">{*w}</span> }).collect_view()}
                    {(0..blanks).map(|_| view! { <span></span> }).collect_view()}
                    {(0..length).map(|offset| {
                        let day = first + offset;
                        let (y, m, d) = civil_from_days(day);
                        let on = chosen == Some(day);
                        view! {
                            <button type="button" class="cal-day" class:active=on class:today={day == today} aria-pressed=on.to_string() aria-label=i18n::route_date(d, m, y) disabled=day < today on:click=move |_| {
                                platform::haptic_tap();
                                set_open.set(false);
                                on_pick(format!("{y:04}-{m:02}-{d:02}"));
                            }>{d}</button>
                        }
                    }).collect_view()}
                </div>
            </div>
        }
    };
    view! {
        <button type="button" class="field-input pick-field mt-6" aria-expanded=move || open.get().to_string() on:click=move |_| set_open.update(|v| *v = !*v)>
            <span class="pick-val">{label}</span>
            <span class="pick-ic" inner_html=crate::ICON_CHEVRON></span>
        </button>
        {move || open.get().then(calendar)}
    }
}

/// Exam level, days left and exam date for the board at the top of Progres.
pub struct RouteHead {
    pub title: String,
    pub countdown: Option<String>,
    pub date: Option<String>,
}

/// Station-by-station progress for the exam level, counted the same way as Beranda,
/// and one row folding the level outside it.
pub fn route_summary<B>(
    cards: &[Card],
    reviews: &[ReviewEvent],
    settings: &BTreeMap<String, String>,
    mode: SrsMode,
    on_browse: B,
) -> (RouteHead, AnyView, Option<AnyView>)
where
    B: Fn() + Copy + Send + 'static,
{
    let (level, exam_day) = exam_target(settings);
    let (now, tz) = (platform::now_ms(), platform::tz_offset_minutes());
    let head = RouteHead {
        title: format!("JLPT {level}"),
        countdown: exam_day.map(|day| i18n::jlpt_countdown(day - local_day_index(now, tz))),
        date: exam_day.map(|day| {
            let (y, m, d) = civil_from_days(day);
            i18n::route_date(d, m, y)
        }),
    };
    let rows = [
        (Kind::Kana, i18n::MODE_KANA),
        (Kind::Kanji, i18n::MODE_KANJI),
        (Kind::Kotoba, i18n::MODE_KOTOBA),
    ]
    .map(|(kind, name)| {
        let (done, total) = kind_mastery(cards, reviews, kind, level, now, mode);
        let finished = total > 0 && done >= total;
        let pace = match exam_day {
            Some(day) if !finished => {
                let of_kind: Vec<Card> = cards.iter().filter(|c| c.kind == kind).cloned().collect();
                let plan = jlpt_plan(&of_kind, reviews, level, now, tz, day);
                (plan.days_left > 0 && plan.per_day > 0).then(|| plan.per_day.to_string())
            }
            _ => None,
        };
        view! {
            <div class="ptab-row" role="row">
                <span class="ptab-name" role="rowheader">{name}</span>
                <span class="ptab-num" role="cell" aria-label=i18n::count_of(done, total)>{format!("{}/{}", fmt_num(done), fmt_num(total))}</span>
                {if finished {
                    view! { <span class="ptab-pace ok" role="cell">{i18n::PROGRESS_DONE}</span> }.into_any()
                } else {
                    let spoken = pace.clone().unwrap_or_else(|| i18n::PROGRESS_NO_PACE.to_string());
                    view! { <span class="ptab-pace" role="cell" aria-label=spoken>{pace.unwrap_or_else(|| "-".to_string())}</span> }.into_any()
                }}
            </div>
        }
    })
    .into_iter()
    .collect_view()
    .into_any();

    // Everything the exam target does not count, folded into one row.
    let beyond = |kind| {
        let (all_done, all) = kind_mastery(cards, reviews, kind, "N1", now, mode);
        let (done, total) = kind_mastery(cards, reviews, kind, level, now, mode);
        (all_done - done, all - total)
    };
    let (kotoba, kanji) = (beyond(Kind::Kotoba), beyond(Kind::Kanji));
    let names: Vec<&str> = LEVELS
        .iter()
        .map(|(lv, _)| *lv)
        .filter(|lv| !level_in_target(lv, level) && cards.iter().any(|c| c.jlpt_display == *lv))
        .collect();
    let span = match (names.first(), names.last()) {
        (Some(first), Some(last)) => i18n::level_span(first, last),
        _ => String::new(),
    };
    let others = (kotoba.1 + kanji.1 > 0).then(|| {
        view! {
            <button class="ptab-more" on:click=move |_| on_browse()>
                <b>{i18n::PROGRESS_BROWSE_ALL}</b>
                <span>{i18n::other_levels_line(&span, kotoba, kanji)}</span>
                <span class="ptab-go" inner_html=crate::ICON_CHEVRON></span>
            </button>
        }
        .into_any()
    });
    (head, rows, others)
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
    (head, route_rows, other_levels): (RouteHead, AnyView, Option<AnyView>),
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
            </main>
        }
        .into_any();
    }

    let today = study_day_index(platform::now_ms(), platform::tz_offset_minutes());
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
            <button class="ptile primary" on:click=move |_| on_leech_all()>
                <span><b>{i18n::leech_banner_title(leech_total)}</b><small>{mixed_text(sub)}</small></span>
                <span class="ptile-go" inner_html=crate::ICON_NEXT></span>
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
            <button class="ptile" on:click=move |_| on_pairs()>
                <span><b>{format!("{} ({})", i18n::PROGRESS_PAIRS, pairs.len())}</b><small>{mixed_text(sample)}</small></span>
                <span class="ptile-go" inner_html=crate::ICON_NEXT></span>
            </button>
        }
    });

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

    let (stats_open, set_stats_open) = signal(false);
    view! {
        <main class="content prog">
            <section class="sum-board">
                <div class="prog-top">
                    <h1 class="sum-title">{i18n::NAV_PROGRESS}</h1>
                    <span class="prog-date">{head.date}</span>
                </div>
                <div class="sum-row">
                    <div class="sum-score">
                        <b>{head.title}</b>
                        <span>{head.countdown}</span>
                    </div>
                    <div class="sum-train" inner_html=illustrations::ILL_TRAIN_NIGHT></div>
                </div>
            </section>
            <section class="ptab">
                <div role="table" aria-label=i18n::PROGRESS_TABLE_LABEL>
                    <div class="ptab-row ptab-head" role="row">
                        <span class="ptab-name" role="columnheader">{i18n::PROGRESS_COL_SUBJECT}</span>
                        <span class="ptab-num" role="columnheader">{i18n::PROGRESS_COL_MASTERED}</span>
                        <span class="ptab-pace" role="columnheader">{i18n::PROGRESS_COL_PACE}</span>
                    </div>
                    {route_rows}
                </div>
                {other_levels}
            </section>
            {weak_row}
            {pairs_row}
            <section class="pfold">
                <button class="pfold-head" aria-expanded=move || stats_open.get().to_string() on:click=move |_| set_stats_open.update(|v| *v = !*v)>
                    <span class="pfold-ic" inner_html=crate::ICON_CHART></span>
                    <span><b>{i18n::PROGRESS_STATS}</b><small>{i18n::PROGRESS_STATS_SUB}</small></span>
                    <span class=move || if stats_open.get() { "pfold-go open" } else { "pfold-go" } inner_html=crate::ICON_CHEVRON></span>
                </button>
                {move || stats_open.get().then(|| view! {
                    <div class="pfold-body">
                        <div class="row-between"><span class="eyebrow">{i18n::PROGRESS_RETENTION}</span><span class="muted-sm">{retention.clone()}</span></div>
                        <div class="eyebrow mt-10">{i18n::PROGRESS_FORECAST}</div>
                        <div class="fc-row mt-10">{bars.clone()}</div>
                        {particle_card.clone()}
                        <div class="row-between mt-10">
                            <span class="eyebrow">{i18n::PROGRESS_ACTIVITY}</span>
                            <span class="muted-sm accent-text">{i18n::streak_best(stats.streak, stats.best_streak)}</span>
                        </div>
                        <div class="heat-wrap mt-10">
                            <div class="heat-days" aria-hidden="true">
                                <span>{i18n::HEAT_DAY_MON}</span><span></span><span>{i18n::HEAT_DAY_WED}</span><span></span><span>{i18n::HEAT_DAY_FRI}</span><span></span><span></span>
                            </div>
                            <div class="heat-grid" role="img" aria-label=heat_label.clone()>{heat_cells.clone()}</div>
                        </div>
                        <div class="heat-legend" aria-hidden="true">
                            <span>{i18n::HEAT_LESS}</span>
                            <i class="heat-cell"></i><i class="heat-cell heat-1"></i><i class="heat-cell heat-2"></i><i class="heat-cell heat-3"></i><i class="heat-cell heat-4"></i>
                            <span>{i18n::HEAT_MORE}</span>
                        </div>
                    </div>
                })}
            </section>
        </main>
    }
    .into_any()
}
