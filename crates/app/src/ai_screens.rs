//! AI sheets and screens (mockup A1 to A6). State and requests stay in `main.rs`.

use crate::{ICON_BACK, i18n};
use kotodama_core::card::Card;
use leptos::prelude::*;
use std::collections::HashSet;

pub const ICON_CHECK: &str = r#"<svg class="ic" viewBox="0 0 24 24" aria-hidden="true"><path d="M5 12.5l4.5 4.5L19 7.5"/></svg>"#;

pub fn tool_bar(title: &'static str, on_back: impl Fn() + 'static) -> impl IntoView {
    view! {
        <header class="app-bar">
            <div class="app-bar-left">
                <button class="icon-btn" aria-label=i18n::ACTION_BACK on:click=move |_| on_back()>
                    <span inner_html=ICON_BACK></span>
                </button>
                <h1 class="app-title">{title}</h1>
            </div>
        </header>
    }
}

fn sheet(
    on_close: impl Fn() + 'static,
    children: impl IntoView + 'static,
) -> impl IntoView + 'static {
    view! {
        <div class="sheet-backdrop">
            <div class="sheet-scrim" aria-hidden="true" on:click=move |_| on_close()></div>
            <div class="sheet-panel" role="dialog" aria-modal="true" aria-labelledby="ai-sheet-title" on:click=move |ev| ev.stop_propagation()>
                {children}
            </div>
        </div>
    }
}

fn sheet_row(
    title: &'static str,
    sub: String,
    on_tap: impl Fn() + 'static,
) -> impl IntoView + 'static {
    view! {
        <button class="mod-row" on:click=move |_| on_tap()>
            <span><div class="t">{title}</div><div class="s">{crate::components::mixed_text(sub)}</div></span>
            <span class="go">{i18n::LESSON_ROW_MAKE}</span>
        </button>
    }
}

/// A1: the one door to AI help on a card. `other` is the word it was last mistaken for.
pub fn help_sheet(
    term: String,
    other: Option<String>,
    on_story: impl Fn() + 'static,
    on_example: impl Fn() + 'static,
    on_confuse: impl Fn() + 'static,
    on_close: impl Fn() + 'static,
) -> impl IntoView + 'static {
    sheet(
        on_close,
        view! {
            <div class="sheet-title" id="ai-sheet-title">{i18n::ai_help_title(&term)}</div>
            <div class="sheet-rows">
                {sheet_row(i18n::AI_HELP_STORY, i18n::AI_HELP_STORY_SUB.to_string(), on_story)}
                {sheet_row(i18n::AI_HELP_EXAMPLE, i18n::AI_HELP_EXAMPLE_SUB.to_string(), on_example)}
                {other.map(|o| sheet_row(i18n::AI_HELP_CONFUSE, i18n::ai_help_confuse_sub(&o), on_confuse))}
            </div>
            <p class="sheet-fine">{i18n::AI_HELP_FINE}</p>
        },
    )
}

/// A6: shown instead of an error when an AI action is tapped without a key.
pub fn need_key_sheet(
    on_open: impl Fn() + 'static,
    on_close: impl Fn() + Copy + 'static,
) -> impl IntoView + 'static {
    sheet(
        on_close,
        view! {
            <div class="sheet-title" id="ai-sheet-title">{i18n::AI_KEY_SHEET_TITLE}</div>
            <p class="sheet-text">{i18n::AI_KEY_SHEET_BODY}</p>
            <button class="btn btn-primary" on:click=move |_| on_open()>{i18n::AI_KEY_SHEET_OPEN}</button>
            <button class="btn btn-link" on:click=move |_| on_close()>{i18n::WEAK_NOTE_LATER}</button>
        },
    )
}

pub fn delete_key_sheet(
    on_delete: impl Fn() + 'static,
    on_close: impl Fn() + Copy + 'static,
) -> impl IntoView + 'static {
    sheet(
        on_close,
        view! {
            <div class="sheet-title" id="ai-sheet-title">{i18n::AI_KEY_DELETE_TITLE}</div>
            <p class="sheet-text">{i18n::AI_KEY_DELETE_BODY}</p>
            <button class="btn btn-secondary danger-text" on:click=move |_| on_delete()>{i18n::SETTINGS_AI_CLEAR}</button>
            <button class="btn btn-link" on:click=move |_| on_close()>{i18n::ACTION_CANCEL}</button>
        },
    )
}

/// A2: an editable draft that is only stored when the user saves it.
#[allow(clippy::too_many_arguments)]
pub fn story_screen(
    term: String,
    sub: String,
    draft: ReadSignal<String>,
    set_draft: WriteSignal<String>,
    busy: ReadSignal<bool>,
    on_redo: impl Fn() + 'static,
    on_save: impl Fn() + 'static,
    on_discard: impl Fn() + 'static,
    on_back: impl Fn() + 'static,
) -> impl IntoView {
    view! {
        {tool_bar(i18n::DETAIL_USER_NOTE_EYEBROW, on_back)}
        <main class="content">
            <section class="mod mod-pad">
                <div class="term-line"><span lang="ja" class="w jp">{term}</span><span class="r">{sub}</span></div>
            </section>
            <section class="mod mod-pad">
                <div class="row-between">
                    <span class="mod-tab">{i18n::AI_DRAFT_TAB}</span>
                    <button class="btn-tap" disabled=move || busy.get() on:click=move |_| on_redo()>{i18n::AI_DRAFT_REDO}</button>
                </div>
                <textarea
                    class="note-area"
                    rows="6"
                    maxlength=i18n::USER_NOTE_MAX.to_string()
                    aria-label=i18n::AI_DRAFT_TAB
                    placeholder=move || if busy.get() { i18n::AI_CONTACTING } else { i18n::DETAIL_USER_NOTE_PLACEHOLDER }
                    disabled=move || busy.get()
                    prop:value=move || draft.get()
                    on:input=move |ev| set_draft.set(event_target_value(&ev))
                ></textarea>
                <div class="draft-meta">
                    <span>{i18n::AI_DRAFT_HINT}</span>
                    <span class="num">{move || i18n::note_count(draft.get().chars().count())}</span>
                </div>
            </section>
        </main>
        <div class="footer-cta">
            <button
                class="btn btn-primary"
                disabled=move || busy.get() || draft.get().trim().is_empty()
                on:click=move |_| on_save()
            >{i18n::AI_DRAFT_SAVE}</button>
            <button class="btn btn-link" on:click=move |_| on_discard()>{i18n::AI_DRAFT_DISCARD}</button>
        </div>
    }
}

fn mask_key(key: &str) -> String {
    let chars: Vec<char> = key.chars().collect();
    let tail: String = chars[chars.len().saturating_sub(4)..].iter().collect();
    format!("sk-••••••••{tail}")
}

/// A5. `status` is `None` until the key has been tested in this app run.
#[allow(clippy::too_many_arguments)]
pub fn settings_screen(
    key: String,
    input: ReadSignal<String>,
    set_input: WriteSignal<String>,
    status: ReadSignal<Option<Result<(), String>>>,
    testing: ReadSignal<bool>,
    on_save: impl Fn() + 'static,
    on_test: impl Fn() + 'static,
    on_delete: impl Fn() + 'static,
    on_back: impl Fn() + 'static,
) -> impl IntoView {
    let body = if key.is_empty() {
        view! {
            <div class="mod-pad">
                <label class="field-label" for="ai-key">{i18n::AI_KEY_FIELD}</label>
                <input
                    id="ai-key"
                    class="field-input"
                    type="password"
                    placeholder="sk-..."
                    prop:value=move || input.get()
                    on:input=move |ev| set_input.set(event_target_value(&ev))
                />
                <button class="btn btn-primary mt-10" on:click=move |_| on_save()>{i18n::SETTINGS_AI_SAVE}</button>
            </div>
        }
        .into_any()
    } else {
        view! {
            <div class="mod-pad">
                <span class="field-label">{i18n::AI_KEY_FIELD}</span>
                <div class="field-input masked num">{mask_key(&key)}</div>
            </div>
            <button class="mod-row key-status" disabled=move || testing.get() on:click=move |_| on_test()>
                <span>
                    {move || match status.get() {
                        _ if testing.get() => view! { <span class="st-wait">{i18n::AI_TESTING}</span> }.into_any(),
                        Some(Ok(())) => view! { <span class="st-ok"><span inner_html=ICON_CHECK></span>{i18n::AI_CONNECTED}</span> }.into_any(),
                        Some(Err(e)) => view! { <span class="st-err">{e}</span> }.into_any(),
                        None => view! { <span class="st-wait">{i18n::AI_NOT_TESTED}</span> }.into_any(),
                    }}
                </span>
                <span class="go">{move || if status.get().is_some() { i18n::AI_TEST_AGAIN } else { i18n::SETTINGS_AI_TEST }}</span>
            </button>
            <button class="mod-row weak" on:click=move |_| on_delete()>
                <span><div class="t">{i18n::SETTINGS_AI_CLEAR}</div></span>
            </button>
        }
        .into_any()
    };
    view! {
        {tool_bar(i18n::SETTINGS_AI, on_back)}
        <main class="content">
            <p class="screen-intro">{i18n::AI_SETTINGS_INTRO}</p>
            <section class="mod">{body}</section>
            <section class="mod mod-pad">
                <span class="mod-tab">{i18n::AI_KNOW_TAB}</span>
                <p class="body-text">{i18n::AI_KNOW_LOCAL}</p>
                <p class="body-text mt-10">{i18n::AI_KNOW_SENT}</p>
            </section>
        </main>
    }
}

/// A3: results are ticked by default; words already in the lesson cannot be picked.
#[allow(clippy::too_many_arguments)]
pub fn cards_screen(
    lesson: String,
    existing: HashSet<String>,
    hint: ReadSignal<String>,
    set_hint: WriteSignal<String>,
    count: ReadSignal<usize>,
    set_count: WriteSignal<usize>,
    preview: ReadSignal<Vec<Card>>,
    unchecked: ReadSignal<HashSet<String>>,
    set_unchecked: WriteSignal<HashSet<String>>,
    busy: ReadSignal<bool>,
    on_generate: impl Fn() + Copy + Send + 'static,
    on_save: impl Fn(Vec<Card>) + Copy + Send + 'static,
    on_back: impl Fn() + 'static,
) -> impl IntoView {
    let existing = StoredValue::new(existing);
    let picked = move || {
        let off = unchecked.get();
        existing.with_value(|have| {
            preview
                .get()
                .into_iter()
                .filter(|c| !have.contains(&c.term) && !off.contains(&c.guid))
                .collect::<Vec<_>>()
        })
    };
    let seg = move |n: usize, label: &'static str| {
        view! {
            <button
                class=move || if count.get() == n { "seg-btn active" } else { "seg-btn" }
                aria-pressed=move || (count.get() == n).to_string()
                on:click=move |_| set_count.set(n)
            >{label}</button>
        }
    };
    view! {
        {tool_bar(i18n::AI_CARDS_TITLE, on_back)}
        <main class="content">
            <section class="mod mod-pad">
                <label class="field-label" for="ai-theme">{i18n::AI_CARDS_THEME}" "<span class="muted">{i18n::OPTIONAL_HINT}</span></label>
                <input
                    id="ai-theme"
                    class="field-input"
                    type="text"
                    placeholder=i18n::LESSON_AI_HINT_PLACEHOLDER
                    prop:value=move || hint.get()
                    on:input=move |ev| set_hint.set(event_target_value(&ev))
                />
                <span class="field-label mt-14">{i18n::AI_CARDS_COUNT}</span>
                <div class="seg-group">{seg(5, i18n::LESSON_AI_COUNT_5)}{seg(10, i18n::LESSON_AI_COUNT_10)}</div>
            </section>
            {move || (!preview.get().is_empty()).then(|| view! {
                <section class="mod">
                    <span class="mod-tab">{i18n::ai_cards_result(&lesson)}</span>
                    {preview.get().into_iter().map(|c| {
                        let have = existing.with_value(|set| set.contains(&c.term));
                        let guid = c.guid.clone();
                        let guid_tap = c.guid.clone();
                        let on = move || !have && !unchecked.with(|off| off.contains(&guid));
                        let on_aria = on.clone();
                        let meaning = c.display_meaning().to_string();
                        let reading = crate::extra_reading(&c.term, &c.reading_kana);
                        view! {
                            <button
                                class="mod-row pick-row"
                                role="checkbox"
                                aria-checked=move || on_aria().to_string()
                                disabled=have
                                on:click=move |_| set_unchecked.update(|off| {
                                    if !off.remove(&guid_tap) {
                                        off.insert(guid_tap.clone());
                                    }
                                })
                            >
                                <span class=move || if on() { "check on" } else { "check" } inner_html=ICON_CHECK></span>
                                <span class="pick-text">
                                    <div class="term-line"><span lang="ja" class="w jp">{c.term.clone()}</span><span lang="ja" class="r jp">{reading}</span></div>
                                    <div class="s">{meaning}</div>
                                </span>
                                {have.then(|| view! { <span class="st-wait">{i18n::AI_CARDS_EXISTS}</span> })}
                            </button>
                        }
                    }).collect_view()}
                </section>
            })}
        </main>
        <div class="footer-cta">
            {move || {
                if preview.get().is_empty() {
                    view! {
                        <button class="btn btn-primary" disabled=move || busy.get() on:click=move |_| on_generate()>
                            {move || if busy.get() { i18n::AI_CONTACTING } else { i18n::LESSON_AI_SUBMIT }}
                        </button>
                    }.into_any()
                } else {
                    let n = picked().len();
                    view! {
                        <button class="btn btn-primary" disabled=n == 0 on:click=move |_| on_save(picked())>
                            {i18n::ai_cards_save(n)}
                        </button>
                        <button class="btn btn-link" disabled=move || busy.get() on:click=move |_| on_generate()>
                            {move || if busy.get() { i18n::AI_CONTACTING } else { i18n::AI_CARDS_AGAIN }}
                        </button>
                    }.into_any()
                }
            }}
        </div>
    }
}

/// One word of a running story batch: guid, term, meaning.
pub type BatchItem = (String, String, String);

/// A4. `step` is how many words go out in one request.
pub fn batch_screen(
    label: String,
    step: usize,
    items: ReadSignal<Vec<BatchItem>>,
    saved: ReadSignal<HashSet<String>>,
    progress: ReadSignal<Option<(usize, usize)>>,
    on_stop: impl Fn() + Copy + Send + 'static,
    on_back: impl Fn() + Copy + Send + 'static,
) -> impl IntoView {
    view! {
        {tool_bar(i18n::AI_BATCH_TITLE, on_back)}
        <main class="content">
            <section class="mod mod-pad">
                <div class="row-between">
                    <h2 class="mod-title">{i18n::batch_heading(&label)}</h2>
                    <span class="muted-sm num">{move || i18n::count_of(saved.with(HashSet::len), items.with(Vec::len))}</span>
                </div>
                <p class="muted-sm">{i18n::AI_BATCH_SUB}</p>
                <div class="progress-track mt-10">
                    <div class="progress-fill" style=move || {
                        let total = items.with(Vec::len).max(1);
                        format!("width:{}%", saved.with(HashSet::len) * 100 / total)
                    }></div>
                </div>
            </section>
            <section class="mod">
                {move || {
                    let running = progress.get().map(|(done, _)| done);
                    let ok = saved.get();
                    items.get().into_iter().enumerate().map(|(i, (guid, term, meaning))| {
                        let state = if ok.contains(&guid) {
                            view! { <span class="st-ok"><span inner_html=ICON_CHECK></span>{i18n::AI_BATCH_SAVED}</span> }.into_any()
                        } else {
                            match running {
                                Some(done) if i >= done && i < done + step => view! { <span class="st-now">{i18n::AI_BATCH_NOW}</span> }.into_any(),
                                Some(done) if i >= done => view! { <span class="st-wait">{i18n::AI_BATCH_WAIT}</span> }.into_any(),
                                _ => view! { <span class="st-wait">{i18n::AI_BATCH_NONE}</span> }.into_any(),
                            }
                        };
                        view! {
                            <div class="mod-row static">
                                <div class="term-line"><span lang="ja" class="w jp">{term}</span><span class="r">{meaning}</span></div>
                                {state}
                            </div>
                        }
                    }).collect_view()
                }}
            </section>
        </main>
        <div class="footer-cta">
            {move || if progress.get().is_some() {
                view! {
                    <button class="btn btn-secondary" on:click=move |_| on_stop()>{i18n::AI_BATCH_STOP}</button>
                    <p class="muted-sm text-center">{i18n::AI_BATCH_KEEP}</p>
                }.into_any()
            } else {
                view! { <button class="btn btn-primary" on:click=move |_| on_back()>{i18n::ACTION_DONE}</button> }.into_any()
            }}
        </div>
    }
}
