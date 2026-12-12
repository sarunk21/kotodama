//! Data pack screens (mockup 08, 09 and I3). State and file handling stay in `main.rs`.

use crate::ai_screens::{ICON_CHECK, tool_bar};
use crate::components::{EmptyAction, empty_state};
use crate::{i18n, illustrations};
use kotodama_core::card::Card;
use kotodama_core::pack::PackEntry;
use leptos::prelude::*;
use std::collections::BTreeSet;

/// One picked CSV that parsed, waiting to be installed.
#[derive(Debug, Clone)]
pub struct PackFile {
    pub name: String,
    pub level: String,
    pub entries: Vec<PackEntry>,
}

/// Distinct deck lessons named by the entries.
pub fn lesson_count<'a>(entries: impl Iterator<Item = &'a PackEntry>) -> usize {
    entries
        .filter_map(|e| e.card.as_ref())
        .filter_map(|c| c.tags.iter().find(|t| t.starts_with("Pelajaran ")))
        .collect::<BTreeSet<_>>()
        .len()
}

pub fn pick_screen(
    files: ReadSignal<Vec<PackFile>>,
    rejected: ReadSignal<Option<String>>,
    on_pick: impl Fn() + Copy + Send + 'static,
    on_install: impl Fn() + Copy + Send + 'static,
    on_back: impl Fn() + Copy + Send + 'static,
) -> impl IntoView + 'static {
    view! {
        {tool_bar(i18n::PACK_TITLE, on_back)}
        {move || match rejected.get() {
            Some(reason) => {
                let action: EmptyAction = (i18n::PACK_OTHER_FILE, Box::new(on_pick));
                view! {
                    <main class="content text-center">
                        {empty_state(illustrations::ILL_TICKET, 180, i18n::PACK_ERROR_TITLE, i18n::PACK_ERROR_BODY, Some(action))}
                        <p class="muted-sm">{reason}</p>
                    </main>
                }
                .into_any()
            }
            None => {
                let picked = files.get();
                let total: usize = picked.iter().map(|f| f.entries.len()).sum();
                let count = picked.len();
                view! {
                    <main class="content">
                        <p class="screen-intro">{i18n::PACK_INTRO}</p>
                        {(count > 0).then(|| view! {
                            <section class="mod">
                                <button class="mod-row" on:click=move |_| on_pick()>
                                    <span><div class="t">{i18n::pack_files_picked(count)}</div></span>
                                    <span class="go">{i18n::PACK_CHANGE_FILES}</span>
                                </button>
                                {picked.into_iter().map(|file| {
                                    let lessons = lesson_count(file.entries.iter());
                                    view! {
                                        <div class="mod-row static">
                                            <span>
                                                <div class="t">{i18n::pack_level_name(&file.level)}</div>
                                                <div class="s">{i18n::pack_file_counts(file.entries.len(), lessons)}</div>
                                                <div class="s">{file.name}</div>
                                            </span>
                                            <span class="st-ok" inner_html=ICON_CHECK></span>
                                        </div>
                                    }
                                }).collect_view()}
                            </section>
                        })}
                        <section class="mod mod-pad">
                            <p class="body-text"><b>{i18n::PACK_LOCAL_TITLE}</b>" "{i18n::PACK_LOCAL_BODY}</p>
                        </section>
                    </main>
                    <div class="footer-cta">
                        <button class="btn btn-primary" on:click=move |_| { if count > 0 { on_install() } else { on_pick() } }>
                            {if count > 0 { i18n::pack_install_count(total) } else { i18n::PACK_CHOOSE.to_string() }}
                        </button>
                        <button class="btn btn-link" on:click=move |_| on_back()>{i18n::ACTION_LATER}</button>
                    </div>
                }
                .into_any()
            }
        }}
    }
}

/// What the finished install screen reports.
#[derive(Debug, Clone, Default)]
pub struct PackSummary {
    pub levels: String,
    pub lessons: usize,
}

pub fn done_screen(
    summary: PackSummary,
    counts: ReadSignal<(usize, usize)>,
    exam_line: String,
    on_target: impl Fn() + 'static,
    on_lessons: impl Fn() + 'static,
    on_start: impl Fn() + 'static,
    on_back: impl Fn() + Copy + 'static,
) -> impl IntoView + 'static {
    let levels = summary.levels;
    view! {
        {tool_bar(i18n::PACK_DONE_TITLE, on_back)}
        <main class="content">
            <div class="text-center">
                {move || {
                    // Words the pack changed or added, matching the two rows below.
                    let (matched, added) = counts.get();
                    empty_state(
                        illustrations::ILL_SIGN,
                        180,
                        i18n::pack_done_count(matched + added),
                        i18n::pack_done_body(&levels),
                        None,
                    )
                }}
            </div>
            <section class="mod">
                <div class="mod-row static">
                    <span><div class="t">{i18n::PACK_MATCHED}</div></span>
                    <span>{move || i18n::fmt_num(counts.get().0)}</span>
                </div>
                <div class="mod-row static">
                    <span><div class="t">{i18n::PACK_ADDED}</div></span>
                    <span>{move || i18n::fmt_num(counts.get().1)}</span>
                </div>
            </section>
            <section class="mod">
                <button class="mod-row" on:click=move |_| on_target()>
                    <span><div class="t">{i18n::PACK_TARGET}</div><div class="s">{exam_line}</div></span>
                    <span class="go">{i18n::DETAIL_STORY_CHANGE}</span>
                </button>
                <button class="mod-row" on:click=move |_| on_lessons()>
                    <span><div class="t">{i18n::PACK_SEE_LESSONS}</div><div class="s">{i18n::pack_lessons_line(summary.lessons)}</div></span>
                    <span class="go">{i18n::PACK_OPEN}</span>
                </button>
            </section>
        </main>
        <div class="footer-cta">
            <button class="btn btn-primary" on:click=move |_| on_start()>{i18n::PACK_START}</button>
        </div>
    }
}

/// A pattern card with its SRS stage and whether it is mastered.
pub type PatternRow = (Card, u8, bool);

/// Deck pattern cards of one level, grouped by lesson (mockup 12b).
pub fn pattern_view(
    level: &'static str,
    groups: Vec<(String, Vec<PatternRow>)>,
    busy: ReadSignal<bool>,
    on_drill: impl Fn(Vec<Card>) + 'static,
    on_ai: impl Fn(&'static str, Vec<String>) + 'static,
    on_open: impl Fn(String, Vec<String>) + Copy + 'static,
) -> impl IntoView + 'static {
    let rows = || groups.iter().flat_map(|(_, rows)| rows.iter());
    let total = rows().count();
    let mastered = rows().filter(|r| r.2).count();
    let touched = rows().filter(|r| r.1 > 0 || r.2).count();
    let all_cards: Vec<Card> = rows().map(|r| r.0.clone()).collect();
    let guids: Vec<String> = all_cards.iter().map(|c| c.guid.clone()).collect();
    // The AI row asks about patterns already started, weakest first.
    let mut studied: Vec<(u8, String)> = rows()
        .filter(|r| r.1 > 0)
        .map(|r| (r.1, r.0.term.clone()))
        .collect();
    studied.sort_by_key(|(stage, _)| *stage);
    let ai_terms: Vec<String> = studied.into_iter().take(8).map(|(_, term)| term).collect();
    let pct = |n: usize| (n * 100).checked_div(total).unwrap_or(0);
    let lessons = groups.len();
    let list = groups
        .into_iter()
        .map(|(lesson, rows)| {
            let count = rows.len();
            let items = rows
                .into_iter()
                .map(|(card, stage, done)| {
                    let guid = card.guid.clone();
                    let context = guids.clone();
                    let label = if stage == 0 {
                        i18n::STAGE_NEW.to_string()
                    } else if done {
                        i18n::STAGE_MASTERED.to_string()
                    } else {
                        i18n::stage_learning(stage)
                    };
                    view! {
                        <button class="card-row" on:click=move |_| on_open(guid.clone(), context.clone())>
                            <div style="min-width:0;flex:1;">
                                <div class="row-term" lang="ja">{card.term.clone()}</div>
                                <div class="row-meaning">{card.display_meaning().to_string()}</div>
                            </div>
                            <div class=if done { "stage-row row-stage mastered" } else { "stage-row row-stage" }>
                                <span>{label}</span>
                                <span class="dots">
                                    {(0..5_u8).map(|d| view! { <span class=if d < stage { "dot on" } else { "dot" }></span> }).collect_view()}
                                </span>
                            </div>
                        </button>
                    }
                })
                .collect_view();
            view! {
                <div class="guide-words"><span>{lesson}</span><span>{i18n::pattern_count(count)}</span></div>
                <div class="opt-stack">{items}</div>
            }
        })
        .collect_view();
    view! {
        <section class="mod">
            <div class="mod-pad">
                <div class="row-between">
                    <h2 class="mod-title">{i18n::pattern_title(level)}</h2>
                    <span class="muted-sm">{i18n::pattern_mastered(mastered, total)}</span>
                </div>
                <p class="muted-sm">{i18n::pattern_source(lessons)}</p>
                <div class="progress-track mt-10">
                    <div class="progress-fill-learning" style=format!("width:{}%;", pct(touched))></div>
                    <div class="progress-fill" style=format!("width:{}%;", pct(mastered))></div>
                </div>
                <button class="btn btn-primary mt-10" on:click=move |_| on_drill(all_cards.clone())>{i18n::pattern_drill(level)}</button>
            </div>
            <button class="mod-row" on:click=move |_| on_ai(level, ai_terms.clone())>
                <span><div class="t">{i18n::PATTERN_AI_ROW}</div><div class="s">{i18n::PATTERN_AI_ROW_SUB}</div></span>
                <span class="go">{move || if busy.get() { i18n::PARTICLE_AI_BUSY } else { i18n::PARTICLE_AI_GO }}</span>
            </button>
        </section>
        {list}
    }
}
