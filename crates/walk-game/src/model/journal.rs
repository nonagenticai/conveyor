//! The HUD's connection, activity journal and queue decisions (#3547 BGG.6).
//!
//! The runtime supplies the session facts and the action outputs; these helpers turn them into
//! the HUD's connection line, one journal row per `events.list` event, a governed record route
//! for the aggregates that have one, and the pending counts for the approval and meeting queues.
//! Plain data so the native tests drive every branch without a browser.

use serde_json::Value;

/// The session and stream facts the HUD connection line is built from.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Presence {
    /// `/api/me` answered and a tenant is active.
    pub signed_in: bool,
    /// The principal's display name, when known.
    pub principal: Option<String>,
    /// The active tenant's slug (or id when no slug is known).
    pub tenant: String,
    /// Whether an SSE stream is currently open.
    pub stream_open: bool,
    /// The subscribed topic, when a stream was opened.
    pub stream_topic: Option<String>,
    /// The last stream transport error, when one was recorded.
    pub stream_failed: bool,
}

/// The HUD's connection/identity line: who is signed in, their tenant, and the stream state.
pub fn connection_label(presence: &Presence) -> String {
    if !presence.signed_in {
        return "Signed out · Offline".to_string();
    }
    let who = presence
        .principal
        .as_deref()
        .map(str::trim)
        .filter(|name| !name.is_empty())
        .unwrap_or("Signed in");
    let tenant = presence.tenant.trim();
    let stream = if presence.stream_failed {
        "Stream error"
    } else if presence.stream_open {
        "Live"
    } else {
        "Idle"
    };
    if tenant.is_empty() {
        format!("{who} · {stream}")
    } else {
        format!("{who} @ {tenant} · {stream}")
    }
}

/// One event's readable label: `run.finished` → `Run finished`.
pub fn event_label(event_type: &str) -> String {
    let text: String = event_type
        .chars()
        .map(|ch| if ch == '.' || ch == '_' { ' ' } else { ch })
        .collect();
    let text = text.trim();
    let mut chars = text.chars();
    match chars.next() {
        Some(first) => {
            let mut label: String = first.to_uppercase().collect();
            label.push_str(chars.as_str());
            label
        }
        None => "Event".to_string(),
    }
}

/// The governed record route for an event's aggregate, when the census has one.
///
/// Only record aggregates with a stable screen path get a link; an aggregate without a page
/// (for example the tenant-wide Andon state) stays a plain row rather than guessing a destination.
pub fn event_route(aggregate_type: &str, aggregate_id: &str) -> Option<String> {
    let id = aggregate_id.trim();
    if id.is_empty() {
        return None;
    }
    match aggregate_type {
        "run" => Some(format!("/runs/{id}")),
        "card" => Some(format!("/card/{id}")),
        "meeting" => Some(format!("/meetings/{id}")),
        "project" => Some(format!("/projects/{id}")),
        "approval" => Some("/approvals".to_string()),
        _ => None,
    }
}

/// The short aggregate reference for a journal row: the first eight characters of an id.
pub fn short_id(id: &str) -> &str {
    let trimmed = id.trim();
    trimmed.get(..8).unwrap_or(trimmed)
}

/// The pending approval count from an `approvals.list` page, or `None` when unreadable.
pub fn pending_approvals(page: &Value) -> Option<usize> {
    let items = page.get("items")?.as_array()?;
    Some(
        items
            .iter()
            .filter(|item| {
                item.get("status")
                    .and_then(Value::as_str)
                    .is_none_or(|status| status == "pending")
            })
            .count(),
    )
}

/// The pending meeting count from a `meetings.list` page: scheduled or live meetings.
pub fn pending_meetings(page: &Value) -> Option<usize> {
    let items = page.get("items")?.as_array()?;
    Some(
        items
            .iter()
            .filter(|item| {
                matches!(
                    item.get("status").and_then(Value::as_str),
                    Some("scheduled" | "live")
                )
            })
            .count(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn the_connection_line_names_principal_tenant_and_stream_state() {
        let signed_out = Presence::default();
        assert_eq!(connection_label(&signed_out), "Signed out · Offline");

        let live = Presence {
            signed_in: true,
            principal: Some("Alice".into()),
            tenant: "nonagentic".into(),
            stream_open: true,
            stream_topic: Some("governed_asset:a1".into()),
            stream_failed: false,
        };
        assert_eq!(connection_label(&live), "Alice @ nonagentic · Live");

        let idle = Presence {
            stream_open: false,
            ..live.clone()
        };
        assert_eq!(connection_label(&idle), "Alice @ nonagentic · Idle");

        let failed = Presence {
            stream_open: false,
            stream_failed: true,
            ..live
        };
        assert_eq!(
            connection_label(&failed),
            "Alice @ nonagentic · Stream error"
        );
    }

    #[test]
    fn event_labels_humanise_the_event_type() {
        assert_eq!(event_label("run.finished"), "Run finished");
        assert_eq!(event_label("card.status_changed"), "Card status changed");
        assert_eq!(event_label(""), "Event");
    }

    #[test]
    fn event_routes_cover_only_governed_record_aggregates() {
        assert_eq!(event_route("run", "r1"), Some("/runs/r1".to_string()));
        assert_eq!(event_route("card", "c1"), Some("/card/c1".to_string()));
        assert_eq!(
            event_route("meeting", "m1"),
            Some("/meetings/m1".to_string())
        );
        assert_eq!(
            event_route("project", "p1"),
            Some("/projects/p1".to_string())
        );
        assert_eq!(
            event_route("approval", "a1"),
            Some("/approvals".to_string())
        );
        assert_eq!(event_route("andon_state", "t1"), None);
        assert_eq!(event_route("run", "  "), None);
    }

    #[test]
    fn queue_counts_filter_to_pending_statuses() {
        let approvals = json!({"items": [
            {"id": "a1", "status": "pending"},
            {"id": "a2", "status": "approved"},
            {"id": "a3", "status": "pending"},
        ]});
        assert_eq!(pending_approvals(&approvals), Some(2));
        assert_eq!(pending_approvals(&json!({})), None);

        let meetings = json!({"items": [
            {"id": "m1", "status": "scheduled"},
            {"id": "m2", "status": "live"},
            {"id": "m3", "status": "closed"},
            {"id": "m4", "status": "cancelled"},
        ]});
        assert_eq!(pending_meetings(&meetings), Some(2));
        assert_eq!(pending_meetings(&json!({"items": "no"})), None);
    }

    #[test]
    fn short_ids_are_clamped_to_eight_characters() {
        assert_eq!(short_id("0123456789abcdef"), "01234567");
        assert_eq!(short_id("abc"), "abc");
    }
}
