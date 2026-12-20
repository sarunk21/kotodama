//! Shared building blocks of the "Papan Stasiun" redesign (REDESIGN.md section 5e).
//! Text always comes from the caller, which reads it from `i18n.rs`.

// station_plate and band_* are first used by the phase 3 and 4 screens (PLAN-IMPLEMENTASI.md).
#![allow(dead_code)]

use leptos::prelude::*;

const ARROW_LEFT: &str = r#"<svg class="ic" viewBox="0 0 24 24" aria-hidden="true"><path d="M19 12H5M11 6l-6 6 6 6"/></svg>"#;
const ARROW_RIGHT: &str = r#"<svg class="ic" viewBox="0 0 24 24" aria-hidden="true"><path d="M5 12h14M13 6l6 6-6 6"/></svg>"#;

/// Label and tap handler of the single button under an empty state.
pub type EmptyAction = (&'static str, Box<dyn Fn() + 'static>);

/// Illustration, title, text and at most one action, for empty and milestone states.
pub fn empty_state(
    illustration: &'static str,
    width_px: u32,
    title: impl Into<String>,
    body: impl Into<String>,
    action: Option<EmptyAction>,
) -> impl IntoView {
    view! {
        <div class="empty-state">
            <div class="empty-ill" style=format!("width:{width_px}px") inner_html=illustration></div>
            <h2>{title.into()}</h2>
            <p>{body.into()}</p>
            {action.map(|(label, on_tap)| view! {
                <button class="btn btn-primary" on:click=move |_| on_tap()>{label}</button>
            })}
        </div>
    }
}

/// Station name board: level circle top left, `centre` in the middle, optional blue band below.
pub fn station_plate(
    label: String,
    level: String,
    centre: impl IntoView + 'static,
    band: Option<AnyView>,
) -> impl IntoView {
    view! {
        <section class="sign" aria-label=label>
            <div class="sign-top"><span class="sign-lv">{level}</span>{centre}</div>
            {band}
        </section>
    }
}

/// Band under a station board. Holds `band_step` buttons and/or `band_info`.
pub fn sign_band(label: String, children: impl IntoView + 'static) -> AnyView {
    view! { <nav class="sign-band" aria-label=label>{children}</nav> }.into_any()
}

/// Tappable end of the band (at least 44 px high): previous or next neighbour.
pub fn band_step(
    text: String,
    aria: String,
    forward: bool,
    on_tap: impl Fn() + 'static,
) -> impl IntoView {
    view! {
        <button
            class=if forward { "band-step fwd" } else { "band-step" }
            aria-label=aria
            on:click=move |_| on_tap()
        >
            {(!forward).then(|| view! { <span inner_html=ARROW_LEFT></span> })}
            <span lang="ja">{text}</span>
            {forward.then(|| view! { <span inner_html=ARROW_RIGHT></span> })}
        </button>
    }
}

/// Read-only text on the band (not a button).
pub fn band_info(children: impl IntoView + 'static) -> impl IntoView {
    view! { <span class="band-info">{children}</span> }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum StopKind {
    Done,
    Now,
    Todo,
    End,
}

/// One station on the exam route.
pub struct RouteStop {
    pub name: String,
    pub detail: String,
    /// What a screen reader says in place of `detail`.
    pub spoken: String,
    pub kind: StopKind,
}

/// Exam route: stations spread across the width, the line filled up to the current one.
pub fn route_rail(stops: Vec<RouteStop>) -> impl IntoView {
    const FIRST: f32 = 10.26;
    const LAST: f32 = 89.74;
    let n = stops.len();
    let at = |i: usize| FIRST + (LAST - FIRST) * i as f32 / n.saturating_sub(1).max(1) as f32;
    let reach = stops
        .iter()
        .position(|s| s.kind != StopKind::Done)
        .unwrap_or(n.saturating_sub(1));
    let fill = format!("left:{FIRST}%;width:{}%", at(reach) - FIRST);
    view! {
        <div class="rail">
            <div class="rail-line"></div>
            // Hidden text with the labels' shape: Android grows text, not em lengths, so this sets the height.
            <div class="rail-size" aria-hidden="true"><b>"0"</b>"0"</div>
            <div class="rail-done" style=fill></div>
            {stops.into_iter().enumerate().map(|(i, s)| {
                let left = format!("left:{}%", at(i));
                let (dot, now) = match s.kind {
                    StopKind::Done => ("rail-st ok", false),
                    StopKind::Now => ("rail-st now", true),
                    StopKind::Todo => ("rail-st", false),
                    StopKind::End => ("rail-st end", false),
                };
                view! {
                    <div class=dot style=left.clone()></div>
                    <div class=if now { "rail-lb now" } else { "rail-lb" } style=left>
                        <b>{s.name}</b><span aria-hidden="true">{s.detail}</span><span class="sr-only">{s.spoken}</span>
                    </div>
                }
            }).collect_view()}
        </div>
    }
}

fn is_japanese(c: char) -> bool {
    matches!(c, '\u{3005}' | '\u{3040}'..='\u{30FF}' | '\u{3400}'..='\u{4DBF}' | '\u{4E00}'..='\u{9FFF}' | '\u{FF66}'..='\u{FF9F}')
}

/// Splits text into runs, each flagged true when it is Japanese.
fn japanese_runs(text: &str) -> Vec<(bool, String)> {
    let mut runs: Vec<(bool, String)> = Vec::new();
    for c in text.chars() {
        let ja = is_japanese(c);
        match runs.last_mut() {
            Some((last, run)) if *last == ja => run.push(c),
            _ => runs.push((ja, c.to_string())),
        }
    }
    runs
}

/// Indonesian text with Japanese words inside: each Japanese run gets `lang="ja"`
/// so a screen reader reads it with a Japanese voice.
pub fn mixed_text(text: String) -> impl IntoView {
    japanese_runs(&text)
        .into_iter()
        .map(|(ja, run)| {
            if ja {
                view! { <span lang="ja">{run}</span> }.into_any()
            } else {
                run.into_any()
            }
        })
        .collect_view()
}

#[cfg(test)]
mod tests {
    use super::japanese_runs;

    #[test]
    fn japanese_runs_split_mixed_text() {
        let runs = japanese_runs("あ dikira こ · 食べる");
        let flags: Vec<bool> = runs.iter().map(|r| r.0).collect();
        assert_eq!(flags, [true, false, true, false, true]);
        assert_eq!(runs[4].1, "食べる");
        assert_eq!(japanese_runs("コーヒー")[0].1, "コーヒー");
        assert!(japanese_runs("").is_empty());
    }
}
