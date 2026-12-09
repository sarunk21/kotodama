//! Shared building blocks of the "Papan Stasiun" redesign (REDESIGN.md section 5e).
//! Text always comes from the caller, which reads it from `i18n.rs`.

// station_plate, band_*, and route_line are first used by the phase 3 and 4 screens (PLAN-IMPLEMENTASI.md).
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
            <span>{text}</span>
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

/// One station on the exam route. `at` is the position in percent (the first and last stop are pinned to the ends).
pub struct RouteStop {
    pub name: String,
    pub detail: String,
    pub at: u32,
    pub kind: StopKind,
}

/// Exam route: filled line up to `done_pct`, a station for each stop.
pub fn route_line(done_pct: u32, stops: Vec<RouteStop>) -> impl IntoView {
    let last = stops.len().saturating_sub(1);
    view! {
        <div class="route">
            <div class="route-line"></div>
            <div class="route-done" style=format!("width:{}%", done_pct.min(100))></div>
            {stops.into_iter().enumerate().map(|(i, s)| {
                let left = if i == 0 {
                    "left:9px".to_string()
                } else if i == last {
                    "left:calc(100% - 9px)".to_string()
                } else {
                    format!("left:{}%", s.at)
                };
                let st_class = match s.kind {
                    StopKind::Done => "route-st ok",
                    StopKind::Now => "route-st now",
                    StopKind::Todo => "route-st",
                    StopKind::End => "route-st end",
                };
                let lb_class = if i == 0 {
                    "route-lb first"
                } else if i == last {
                    "route-lb last"
                } else {
                    "route-lb"
                };
                view! {
                    <div class=st_class style=left.clone()></div>
                    <div class=lb_class style=left><b>{s.name}</b>{s.detail}</div>
                }
            }).collect_view()}
        </div>
    }
}
