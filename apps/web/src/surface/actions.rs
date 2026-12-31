// @verify=SURFACE-CAPS.7.1 — build_action_carries_timestamp_and_nonce
#![forbid(unsafe_code)]
//! Click-time A2UI surface action payloads.
//!
//! A `Button` declares `action: {event: {name, context}}`. Clicking it builds the payload for
//! `POST /api/copilot/conversations/{id}/surface/actions`:
//!
//! ```json
//! {"surface_id": "...", "name": "submit", "source_component_id": "submit", "context": {...},
//!  "timestamp": "2026-12-26T12:00:00.000Z", "action_nonce": "..."}
//! ```
//!
//! `context` is resolved against the **current** data model at click time, so a value typed
//! into a bound field after render is included in the action. Every payload carries a fresh
//! UTC ISO-8601 `timestamp` and a distinct `action_nonce`; the server refuses a missing,
//! malformed, stale or future timestamp and a replayed nonce. A Button whose `action.event`
//! has no non-empty `name` has no payload and renders disabled ([`event_name`] returns `None`).
//!
//! The pure payload builder compiles and is unit-tested on the host target. The optional
//! [`post_surface_action`] helper (wasm32 only) POSTs through the web `Client`; the canvas host
//! (S3.2) wires either that helper or its own call around the [`SurfaceAction`] value.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]

use std::fmt;
use std::sync::atomic::{AtomicU64, Ordering};

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::surface::bind;

/// Why a Button could not produce an action payload.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ActionError {
    /// The Button has no `action.event.name` string, or the name is empty.
    MissingEvent,
    /// The Button's `action.event.context` is not a JSON object.
    InvalidContext,
}

impl fmt::Display for ActionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MissingEvent => write!(f, "button has no action event name"),
            Self::InvalidContext => write!(f, "button action context is not an object"),
        }
    }
}

impl std::error::Error for ActionError {}

/// The payload of one surface action, as the server route expects it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SurfaceAction {
    /// The id of the surface the action came from (`createSurface.surfaceId`).
    pub surface_id: String,
    /// The declared event name (`action.event.name`).
    pub name: String,
    /// The id of the Button component that emitted the action.
    pub source_component_id: String,
    /// The resolved action context object (always a JSON object).
    pub context: Value,
    /// The click time as a UTC ISO-8601 timestamp (RFC 3339 with a `Z` offset).
    pub timestamp: String,
    /// A fresh, bounded replay nonce (unique per click payload).
    pub action_nonce: String,
}

impl SurfaceAction {
    /// The JSON payload sent to `POST /api/copilot/conversations/{id}/surface/actions`.
    pub fn payload(&self) -> Value {
        serde_json::to_value(self).unwrap_or(Value::Null)
    }
}

/// The declared event name of a Button component, or `None` when it is missing or empty.
///
/// A Button with no event name renders disabled; the same check gates [`build_action`].
pub fn event_name(component: &Value) -> Option<&str> {
    component
        .get("action")
        .and_then(|action| action.get("event"))
        .and_then(|event| event.get("name"))
        .and_then(Value::as_str)
        .filter(|name| !name.is_empty())
}

/// A fresh UTC ISO-8601 timestamp for the click payload.
fn click_timestamp() -> String {
    chrono::Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Millis, true)
}

static ACTION_NONCE_SEQUENCE: AtomicU64 = AtomicU64::new(0);

/// A fresh action nonce: the click's UTC microseconds plus a per-process sequence counter, so
/// two clicks in the same instant still carry distinct nonces (bounded well under 128 chars).
fn fresh_action_nonce() -> String {
    let sequence = ACTION_NONCE_SEQUENCE.fetch_add(1, Ordering::Relaxed);
    let micros = chrono::Utc::now().timestamp_micros();
    format!("{micros:x}-{sequence:x}")
}

/// Build the action payload for a Button click.
///
/// * `surface_id` — the surface's id.
/// * `component_id` — the Button component's id.
/// * `component` — the Button's component object from `createSurface.components`.
/// * `data_model` — the data model **at click time**.
///
/// Every `@path` binding in `action.event.context` is resolved against `data_model` now. An
/// absent/`null` context resolves to `{}`; a non-object context is [`ActionError::InvalidContext`].
pub fn build_action(
    surface_id: &str,
    component_id: &str,
    component: &Value,
    data_model: &Value,
) -> Result<SurfaceAction, ActionError> {
    let name = event_name(component)
        .ok_or(ActionError::MissingEvent)?
        .to_owned();
    let raw_context = component
        .get("action")
        .and_then(|action| action.get("event"))
        .and_then(|event| event.get("context"));
    let context = match raw_context {
        None | Some(Value::Null) => Map::new(),
        Some(Value::Object(map)) => {
            let raw = Value::Object(map.clone());
            match bind::resolve_context(&raw, data_model) {
                Value::Object(resolved) => resolved,
                _ => return Err(ActionError::InvalidContext),
            }
        }
        Some(_) => return Err(ActionError::InvalidContext),
    };
    Ok(SurfaceAction {
        surface_id: surface_id.to_owned(),
        name,
        source_component_id: component_id.to_owned(),
        context: Value::Object(context),
        timestamp: click_timestamp(),
        action_nonce: fresh_action_nonce(),
    })
}

/// POST one surface action through the web API client (wasm32 only).
///
/// The route re-emits the conversation's current surface and refuses
/// `422 unknown_surface_action` unless the event is declared on that component.
#[cfg(target_arch = "wasm32")]
pub async fn post_surface_action(
    client: &crate::api::Client,
    conversation_id: &str,
    action: &SurfaceAction,
) -> Result<Value, crate::api::ApiError> {
    let path = format!("/api/copilot/conversations/{conversation_id}/surface/actions");
    client.post(&path, action.payload()).await
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn button(event: &str, context: Value) -> Value {
        json!({
            "id": "submit",
            "component": "Button",
            "child": "submit-label",
            "action": {"event": {"name": event, "context": context}},
        })
    }

    #[test]
    fn builds_the_exact_wire_payload() {
        let component = button("submit", json!({"objective": {"@path": "/objective"}}));
        let data_model = json!({"objective": "Ship the portal"});
        let action = build_action("surface-intake-1", "submit", &component, &data_model)
            .expect("named button builds an action");
        assert_eq!(action.surface_id, "surface-intake-1");
        assert_eq!(action.name, "submit");
        assert_eq!(action.source_component_id, "submit");
        assert_eq!(action.context, json!({"objective": "Ship the portal"}));
        assert!(!action.timestamp.is_empty());
        assert!(!action.action_nonce.is_empty());
        let payload = action.payload();
        let keys: std::collections::BTreeSet<&str> = payload
            .as_object()
            .expect("payload object")
            .keys()
            .map(String::as_str)
            .collect();
        assert_eq!(
            keys,
            [
                "action_nonce",
                "context",
                "name",
                "source_component_id",
                "surface_id",
                "timestamp"
            ]
            .into_iter()
            .collect(),
            "the wire payload carries exactly the six expected fields: {payload}"
        );
        assert_eq!(
            payload,
            json!({
                "surface_id": "surface-intake-1",
                "name": "submit",
                "source_component_id": "submit",
                "context": {"objective": "Ship the portal"},
                "timestamp": action.timestamp,
                "action_nonce": action.action_nonce,
            })
        );
    }

    /// SURFACE-CAPS.7.1 — a built click payload carries a fresh timestamp and nonce.
    #[test]
    fn build_action_carries_timestamp_and_nonce() {
        let component = button("submit", json!({"objective": {"@path": "/objective"}}));
        let data_model = json!({"objective": "Ship the portal"});
        let first = build_action("surface-intake-1", "submit", &component, &data_model)
            .expect("first click builds an action");
        let second = build_action("surface-intake-1", "submit", &component, &data_model)
            .expect("second click builds an action");

        for action in [&first, &second] {
            let parsed = chrono::DateTime::parse_from_rfc3339(&action.timestamp)
                .expect("the payload timestamp is UTC ISO-8601");
            assert_eq!(
                parsed.offset().local_minus_utc(),
                0,
                "the timestamp is UTC: {}",
                action.timestamp
            );
            assert!(
                chrono::Utc::now() - parsed.with_timezone(&chrono::Utc)
                    < chrono::Duration::minutes(5),
                "the timestamp is fresh: {}",
                action.timestamp
            );
            assert!(
                !action.action_nonce.is_empty() && action.action_nonce.len() <= 128,
                "the nonce is non-empty and bounded: {}",
                action.action_nonce
            );
            let payload = action.payload();
            assert_eq!(payload["timestamp"], action.timestamp);
            assert_eq!(payload["action_nonce"], action.action_nonce);
        }
        assert_ne!(
            first.action_nonce, second.action_nonce,
            "two click payloads carry distinct nonces"
        );
    }

    #[test]
    fn resolves_context_at_click_time_not_render_time() {
        let component = button(
            "answer",
            json!({
                "answer": {"@path": "/answer"},
                "approval_id": "approval-1",
            }),
        );
        let before = json!({"answer": ""});
        let after = json!({"answer": "typed later"});
        assert_eq!(
            build_action("s-1", "answer", &component, &before)
                .unwrap()
                .context,
            json!({"answer": "", "approval_id": "approval-1"})
        );
        assert_eq!(
            build_action("s-1", "answer", &component, &after)
                .unwrap()
                .context,
            json!({"answer": "typed later", "approval_id": "approval-1"})
        );
    }

    #[test]
    fn resolves_nested_context_and_unresolved_bindings_become_null() {
        let component = button(
            "open",
            json!({
                "nested": {"items": [{"@path": "/items/0"}]},
                "missing": {"@path": "/absent"},
            }),
        );
        let action = build_action("s-1", "open", &component, &json!({"items": ["first"]})).unwrap();
        assert_eq!(
            action.context,
            json!({"nested": {"items": ["first"]}, "missing": null})
        );
    }

    #[test]
    fn absent_or_null_context_builds_an_empty_object() {
        let without_context = json!({
            "id": "go",
            "component": "Button",
            "child": "go-label",
            "action": {"event": {"name": "go"}},
        });
        let action = build_action("s-1", "go", &without_context, &json!({})).unwrap();
        assert_eq!(action.context, json!({}));
        let null_context = button("go", Value::Null);
        let action = build_action("s-1", "go", &null_context, &json!({})).unwrap();
        assert_eq!(action.context, json!({}));
    }

    #[test]
    fn a_non_object_context_is_refused() {
        let component = button("go", json!(["not", "an", "object"]));
        assert_eq!(
            build_action("s-1", "go", &component, &json!({})),
            Err(ActionError::InvalidContext)
        );
    }

    #[test]
    fn missing_or_empty_event_name_is_disabled() {
        let empty = button("", json!({}));
        assert_eq!(event_name(&empty), None);
        assert_eq!(
            build_action("s-1", "submit", &empty, &json!({})),
            Err(ActionError::MissingEvent)
        );
        let missing_action = json!({"id": "go", "component": "Button", "child": "label"});
        assert_eq!(event_name(&missing_action), None);
        assert_eq!(
            build_action("s-1", "go", &missing_action, &json!({})),
            Err(ActionError::MissingEvent)
        );
        let non_string = json!({"action": {"event": {"name": 5}}});
        assert_eq!(event_name(&non_string), None);
        assert_eq!(event_name(&button("submit", json!({}))), Some("submit"));
    }
}
