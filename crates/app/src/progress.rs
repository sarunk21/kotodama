//! Progres tab (v0.10.0, D-033). Pure view over `kotodama_core::stats`.

use crate::i18n::{self, fmt_num};
use crate::{ICON_CHEVRON, platform};
use kotodama_core::card::{Card, Kind};
use kotodama_core::srs::{SrsMode, local_day_index};
use kotodama_core::stats::{ProgressStats, weekday_mon0};
use leptos::prelude::*;
use std::collections::BTreeMap;

const LEECH_PREVIEW: usize = 5;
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

pub fn view<S, L, O>(
    stats: ProgressStats,
    cards: &[Card],
    settings: &BTreeMap<String, String>,
    srs_mode: SrsMode,
    on_start: S,
    on_leech_all: L,
    on_open: O,
) -> impl IntoView + use<S, L, O>
where
    S: Fn() + Copy + Send + 'static,
    L: Fn() + Copy + Send + 'static,
    O: Fn(String, Vec<String>) + Copy + Send + 'static,
{
    let header = view! {
        <header class="app-bar">
            <div class="title-block">
                <div class="app-kicker">{i18n::PROGRESS_KICKER}</div>
                <h1 class="app-title">{i18n::NAV_PROGRESS}</h1>
            </div>
        </header>
    };

    if !stats.has_practice {
        return view! {
            {header}
            <main class="content">
                <div class="card">
                    <div class="card-title">{i18n::PROGRESS_EMPTY_TITLE}</div>
                    <div class="muted-sm">{i18n::PROGRESS_EMPTY_SUB}</div>
                    <button class="btn btn-primary mt-14" on:click=move |_| on_start()>{i18n::HOME_START_DRILL}</button>
                </div>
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

    let mastery = stats
        .mastery
        .iter()
        .map(|&(kind, done, total)| {
            let name = match kind {
                Kind::Kana => i18n::MODE_KANA,
                Kind::Kanji => i18n::MODE_KANJI,
                Kind::Kotoba => i18n::MODE_KOTOBA,
            };
            let pct = (done * 100).checked_div(total).unwrap_or(0);
            view! {
                <div class="mt-10">
                    <div class="row-between">
                        <span class="setting-val-ink">{name}</span>
                        <span class="muted-sm">{format!("{} / {}", fmt_num(done), fmt_num(total))}</span>
                    </div>
                    <div class="progress-track mt-6"><div class="progress-fill" style=format!("width:{pct}%;")></div></div>
                </div>
            }
        })
        .collect_view();

    let retention = match stats.retention_pct {
        Some(p) if srs_mode == SrsMode::Fsrs => i18n::retention_with_target(p, FSRS_TARGET_PCT),
        Some(p) => format!("{p}%"),
        None => i18n::PROGRESS_NO_DATA.to_string(),
    };

    let leech_total = stats.leeches.len();
    let leech_guids: Vec<String> = stats.leeches.iter().map(|(g, _)| g.clone()).collect();
    let leech_rows = stats
        .leeches
        .iter()
        .take(LEECH_PREVIEW)
        .filter_map(|(guid, wrong)| {
            let card = cards.iter().find(|c| &c.guid == guid)?;
            let sub = match settings.get(&confused_key(guid)) {
                Some(other) => i18n::leech_row_confused(*wrong, other),
                None => i18n::leech_row_sub(*wrong, card.display_meaning()),
            };
            let (guid, context) = (guid.clone(), leech_guids.clone());
            Some(view! {
                <button class="leech-row" on:click=move |_| on_open(guid.clone(), context.clone())>
                    <span class="leech-term">{card.term.clone()}</span>
                    <span class="muted-sm leech-sub">{sub}</span>
                    <span class="accent-text" inner_html=ICON_CHEVRON></span>
                </button>
            })
        })
        .collect_view();

    view! {
        {header}
        <main class="content">
            <div class="card">
                <div class="row-between">
                    <span class="eyebrow">{i18n::PROGRESS_ACTIVITY}</span>
                    <span class="muted-sm accent-text">{i18n::streak_best(stats.streak, stats.best_streak)}</span>
                </div>
                <div class="heat-grid mt-10" role="img" aria-label=heat_label>{heat_cells}</div>
            </div>
            <div class="card">
                <div class="eyebrow">{i18n::PROGRESS_FORECAST}</div>
                <div class="fc-row mt-10">{bars}</div>
            </div>
            <div class="card">
                <div class="eyebrow">{i18n::PROGRESS_MASTERY}</div>
                {mastery}
                <div class="divider"></div>
                <div class="row-between">
                    <span class="setting-val-ink">{i18n::PROGRESS_RETENTION}</span>
                    <span class="muted-sm accent-text">{retention}</span>
                </div>
            </div>
            {(leech_total > 0).then(|| view! {
                <div class="card">
                    <div class="row-between">
                        <span class="eyebrow danger-text">{format!("{} ({leech_total})", i18n::PROGRESS_LEECH)}</span>
                        <button class="btn btn-secondary btn-compact" on:click=move |_| on_leech_all()>{i18n::PROGRESS_LEECH_ALL}</button>
                    </div>
                    {leech_rows}
                </div>
            })}
        </main>
    }
    .into_any()
}
