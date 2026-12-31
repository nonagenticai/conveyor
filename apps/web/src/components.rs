//! Shared, single-owner components. A screen never re-implements another's pill or age.

use std::cell::RefCell;
use std::collections::HashMap;

use chrono::{DateTime, Utc};
use leptos::prelude::*;
use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;

use crate::api::{ApiError, FieldError};

/// The one canonical sentence for an [`ApiError`]. A screen must not paraphrase the server:
/// `Invalid` carries the per-field refusals (field, detail and machine code) beside the
/// top-level sentence, and `Schema` names the response that did not match the client model.
pub fn error_text(error: &ApiError) -> String {
    error.to_string()
}

/// The field-level refusals of a 422 (`errors[]`), empty for every other error class.
pub fn field_errors(error: &ApiError) -> &[FieldError] {
    match error {
        ApiError::Invalid { errors, .. } => errors,
        _ => &[],
    }
}

#[component]
pub fn StatusPill(status: String) -> impl IntoView {
    let tone = match status.as_str() {
        "succeeded" | "approved" | "active" | "ok" | "released" => "ok",
        "running" | "started" => "run",
        "waiting_approval" | "pending" | "queued" | "input" => "wait",
        "failed" | "rejected" | "expired" | "cancelled" => "bad",
        _ => "muted",
    };
    let label = status.replace('_', " ");
    view! { <span class=format!("pill {tone}")>{label}</span> }
}

#[component]
pub fn ErrorPanel(error: ApiError, on_retry: Callback<()>) -> impl IntoView {
    // A response-shape mismatch is a contract state, not a network outage: the heading and
    // `data-state` say so while the retry control stays available (the server may have been
    // redeployed with the contract the console expects).
    let schema = error.is_schema();
    let heading = if schema {
        "The server's answer did not match the contract"
    } else {
        "That did not load"
    };
    let state = match &error {
        ApiError::Schema { .. } => "schema",
        ApiError::Invalid { errors, .. } if !errors.is_empty() => "invalid",
        _ => "error",
    };
    let text = error_text(&error);
    let fields: Vec<FieldError> = field_errors(&error).to_vec();
    view! {
        <div class="panel problem" role="alert" data-state=state>
            <h2>{heading}</h2>
            <p>{text}</p>
            {(!fields.is_empty()).then(|| view! {
                <ul class="field-errors" data-testid="field-errors">
                    {fields.into_iter().map(|error| view! {
                        <li data-field=error.field.clone() data-code=error.code.clone()>
                            <span class="mono">{error.field.clone()}</span>
                            ": "
                            {error.detail.clone()}
                            {(!error.code.is_empty()).then(|| format!(" [{}]", error.code))}
                        </li>
                    }).collect_view()}
                </ul>
            })}
            <button class="btn" on:click=move |_| on_retry.run(())>"Try again"</button>
        </div>
    }
}

type KeydownListener = (web_sys::Window, Closure<dyn FnMut(web_sys::KeyboardEvent)>);

thread_local! {
    /// Window `keydown` listeners owned by mounted components, keyed by a stable id so a
    /// remount replaces its predecessor instead of stacking a second listener.
    static WINDOW_KEYDOWN: RefCell<HashMap<&'static str, KeydownListener>> =
        RefCell::new(HashMap::new());
}

/// Install a window `keydown` listener that is removed when the calling component unmounts.
///
/// The closure is stored thread-locally (the wasm target is single-threaded), so the
/// `on_cleanup` callback captures only the `&'static str` key and satisfies `Send + Sync`.
pub fn window_keydown(key: &'static str, handler: impl FnMut(web_sys::KeyboardEvent) + 'static) {
    remove_window_keydown(key);
    let Some(window) = web_sys::window() else {
        return;
    };
    let closure = Closure::<dyn FnMut(web_sys::KeyboardEvent)>::new(handler);
    let _ = window.add_event_listener_with_callback("keydown", closure.as_ref().unchecked_ref());
    WINDOW_KEYDOWN.with(|listeners| {
        listeners.borrow_mut().insert(key, (window, closure));
    });
    on_cleanup(move || remove_window_keydown(key));
}

/// Remove a previously installed window `keydown` listener (no-op when none is registered).
pub fn remove_window_keydown(key: &'static str) {
    let entry = WINDOW_KEYDOWN.with(|listeners| listeners.borrow_mut().remove(key));
    if let Some((window, closure)) = entry {
        let _ =
            window.remove_event_listener_with_callback("keydown", closure.as_ref().unchecked_ref());
    }
}

#[component]
pub fn Empty(message: String) -> impl IntoView {
    view! { <p class="empty">{message}</p> }
}

/// A stat tile. One component, so the measure screens cannot drift apart.
#[component]
pub fn Tile(label: String, value: String, detail: String) -> impl IntoView {
    view! {
        <div class="tile">
            <div class="tk">{label}</div>
            <div class="tv">{value}</div>
            <div class="td">{detail}</div>
        </div>
    }
}

/// A destination whose backend slice has not landed: named, explained, never a fake control.
#[component]
pub fn Planned(title: String, detail: String) -> impl IntoView {
    view! {
        <div class="panel planned-panel">
            <h2>{title}</h2>
            <p class="muted">{detail}</p>
        </div>
    }
}

/// The design's headline cache ratio: `hits ÷ (hits + misses)`. `None` when nothing was
/// cacheable — a write is a first fill, not a miss, and `unknown` is its own bucket.
pub fn hit_rate(hits: i64, misses: i64) -> Option<f64> {
    let cached = hits + misses;
    (cached > 0).then_some(hits as f64 / cached as f64)
}

pub fn fmt_pct(value: Option<f64>) -> String {
    match value {
        Some(value) => format!("{}%", (value * 100.0).round() as i64),
        None => "—".to_owned(),
    }
}

/// Thousands separators without a locale dependency.
pub fn fmt_int(value: i64) -> String {
    let digits = value.unsigned_abs().to_string();
    let mut out = String::with_capacity(digits.len() + digits.len() / 3);
    for (index, byte) in digits.bytes().enumerate() {
        if index > 0 && (digits.len() - index).is_multiple_of(3) {
            out.push(',');
        }
        out.push(byte as char);
    }
    if value < 0 { format!("-{out}") } else { out }
}

/// `1.2k` / `4.2M` — the compact form the tiles and tables use.
pub fn fmt_compact(value: i64) -> String {
    let magnitude = value.unsigned_abs();
    if magnitude < 1_000 {
        return value.to_string();
    }
    let (scaled, unit) = if magnitude < 1_000_000 {
        (value as f64 / 1_000.0, "k")
    } else if magnitude < 1_000_000_000 {
        (value as f64 / 1_000_000.0, "M")
    } else {
        (value as f64 / 1_000_000_000.0, "G")
    };
    if scaled.abs() >= 100.0 {
        format!("{scaled:.0}{unit}")
    } else {
        format!("{scaled:.1}{unit}")
    }
}

/// A short identifier: eight characters, or `—` when absent.
pub fn short_id(value: Option<&str>) -> String {
    value
        .filter(|value| !value.is_empty())
        .map(|value| value.chars().take(8).collect())
        .unwrap_or_else(|| "—".to_owned())
}

/// A compact, human age. Approvals never expire, so age is the only pressure the UI applies.
pub fn age(at: Option<DateTime<Utc>>) -> String {
    let Some(at) = at else {
        return "—".to_owned();
    };
    let seconds = (Utc::now() - at).num_seconds().max(0);
    match seconds {
        0..=59 => "just now".to_owned(),
        60..=3_599 => format!("{} min", seconds / 60),
        3_600..=86_399 => {
            let hours = seconds / 3_600;
            let minutes = (seconds % 3_600) / 60;
            if minutes == 0 {
                format!("{hours} h")
            } else {
                format!("{hours} h {minutes} m")
            }
        }
        _ => {
            let days = seconds / 86_400;
            let hours = (seconds % 86_400) / 3_600;
            if hours == 0 {
                format!("{days} d")
            } else {
                format!("{days} d {hours} h")
            }
        }
    }
}
