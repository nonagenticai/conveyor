//! Shared helpers for the Merqi growth console screens (sales pipeline, marketing/GTM and the
//! strategy rooms).
//!
//! Every row on those screens comes from a served registry action through the one action client.
//! This module only classifies a failed read (a client refusal shown verbatim vs a transport or
//! server error with the shared retry panel) and renders a record as a table. It names no action
//! and holds no fixture row.

use leptos::prelude::*;
use serde_json::Value;

use crate::api::ApiError;
use crate::components::ErrorPanel;

/// The engine's typed refusal, with the status it answered and its own sentence unchanged.
pub fn refusal_text(error: &ApiError) -> String {
    match error {
        ApiError::Unauthenticated => "401: not signed in".to_owned(),
        ApiError::Forbidden(detail) => format!("403: {detail}"),
        ApiError::NotFound(detail) => format!("404: {detail}"),
        ApiError::Conflict(detail) => format!("409: {detail}"),
        ApiError::Precondition { detail, .. } => format!("412: {detail}"),
        ApiError::Invalid { detail, errors } if !errors.is_empty() => {
            let fields: Vec<String> = errors
                .iter()
                .map(|error| format!("{}: {} [{}]", error.field, error.detail, error.code))
                .collect();
            format!("422: {detail} · {}", fields.join(" · "))
        }
        ApiError::Invalid { detail, .. } => format!("422: {detail}"),
        ApiError::Server {
            status,
            detail,
            request_id,
            ..
        } => match request_id {
            Some(id) => format!("{status}: {detail} · request {id}"),
            None => format!("{status}: {detail}"),
        },
        ApiError::Schema { .. } => error.to_string(),
        ApiError::Network(detail) => detail.clone(),
    }
}

/// A 4xx answer is a refusal (the server's sentence, shown verbatim); a 5xx or a transport
/// failure is an error (the shared retry panel).
pub fn is_refusal(error: &ApiError) -> bool {
    match error {
        ApiError::Unauthenticated
        | ApiError::Forbidden(_)
        | ApiError::NotFound(_)
        | ApiError::Conflict(_)
        | ApiError::Precondition { .. }
        | ApiError::Invalid { .. } => true,
        ApiError::Server { status, .. } => *status < 500,
        ApiError::Schema { .. } | ApiError::Network(_) => false,
    }
}

/// Render a read failure: a refusal notice (`Refused · 403: ...`) or the shared error panel
/// with a retry. `testid` names the state for the Playwright four-state spec.
pub fn read_error(error: ApiError, retry: Callback<()>, testid: &'static str) -> AnyView {
    if is_refusal(&error) {
        view! {
            <p class="notice" role="alert" data-testid=testid>
                {format!("Refused · {}", refusal_text(&error))}
            </p>
        }
        .into_any()
    } else {
        view! {
            <div data-testid=testid>
                <ErrorPanel error=error on_retry=retry/>
            </div>
        }
        .into_any()
    }
}

/// A scalar or nested JSON value as table cell text: strings verbatim, booleans yes/no, arrays
/// joined, objects as compact JSON, empty strings and null as `—`.
pub fn cell_text(value: &Value) -> String {
    match value {
        Value::Null => "—".to_owned(),
        Value::String(text) if text.trim().is_empty() => "—".to_owned(),
        Value::String(text) => text.clone(),
        Value::Bool(flag) => {
            if *flag {
                "yes".to_owned()
            } else {
                "no".to_owned()
            }
        }
        Value::Number(number) => number.to_string(),
        Value::Array(items) => {
            let parts: Vec<String> = items.iter().map(cell_text).collect();
            if parts.is_empty() {
                "—".to_owned()
            } else {
                parts.join(", ")
            }
        }
        other => serde_json::to_string(other).unwrap_or_default(),
    }
}

/// A field as display text: `—` when absent or blank.
pub fn field_text(row: &Value, key: &str) -> String {
    match row.get(key) {
        Some(value) => cell_text(value),
        None => "—".to_owned(),
    }
}

/// A nested field as display text, following `keys`; `—` when any step is absent.
pub fn nested_text(row: &Value, keys: &[&str]) -> String {
    let mut current = row;
    for key in keys {
        match current.get(*key) {
            Some(next) => current = next,
            None => return "—".to_owned(),
        }
    }
    cell_text(current)
}

/// One record object as a key/value table; nested values are rendered by `cell_text`.
pub fn detail_table(row: &Value, testid: &'static str) -> AnyView {
    let mut entries: Vec<(String, String)> = Vec::new();
    if let Some(object) = row.as_object() {
        for (key, value) in object {
            entries.push((key.clone(), cell_text(value)));
        }
    }
    view! {
        <div class="tablewrap">
            <table class="table" data-testid=testid>
                <thead><tr><th>"Field"</th><th>"Value"</th></tr></thead>
                <tbody>
                    {entries.into_iter().map(|(key, value)| view! {
                        <tr>
                            <th class="mono">{key}</th>
                            <td>{value}</td>
                        </tr>
                    }).collect_view()}
                </tbody>
            </table>
        </div>
    }
    .into_any()
}

/// Read a form input's current string value from a DOM event.
pub fn input_value(event: &web_sys::Event) -> String {
    use wasm_bindgen::JsCast;
    event
        .target()
        .and_then(|target| target.dyn_into::<web_sys::HtmlInputElement>().ok())
        .map(|input| input.value())
        .unwrap_or_default()
}

/// Read a select's current string value from a DOM event.
pub fn select_value(event: &web_sys::Event) -> String {
    use wasm_bindgen::JsCast;
    event
        .target()
        .and_then(|target| target.dyn_into::<web_sys::HtmlSelectElement>().ok())
        .map(|select| select.value())
        .unwrap_or_default()
}
