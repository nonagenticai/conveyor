//! Records and player replies for the in-game inbox.

use serde::Deserialize;
use serde_json::{Value, json};

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub(crate) struct ApprovalPage {
    pub items: Vec<Approval>,
    pub next_cursor: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub(crate) struct Approval {
    pub id: String,
    pub gate: String,
    pub description: Option<String>,
    pub target: Option<String>,
    pub proposed_answer: Option<String>,
    pub requested_by_label: Option<String>,
    #[serde(default)]
    pub requires_answer: bool,
    pub allowed_decisions: Option<Vec<String>>,
}

impl Approval {
    /// The decisions this request offers, in submission order.
    ///
    /// A request with no `allowed_decisions` row — or an empty one — offers the default
    /// approve/reject pair. A request that names decisions offers exactly those, so the panel
    /// presents every decision the stage authorises (#2147, G1970.P3.1).
    pub fn offered_decisions(&self) -> Vec<String> {
        match self.allowed_decisions.as_deref() {
            None | Some([]) => vec!["approve".to_owned(), "reject".to_owned()],
            Some(allowed) => allowed.to_vec(),
        }
    }

    pub fn allows(&self, decision: &str) -> bool {
        self.offered_decisions()
            .iter()
            .any(|value| value == decision)
    }

    pub fn answer(&self, decision: &str, body: &str) -> Result<Value, &'static str> {
        if !self.allows(decision) {
            return Err("This request does not accept that decision.");
        }
        let note = body.trim();
        if self.requires_answer && note.is_empty() {
            return Err("Enter an answer before responding.");
        }
        Ok(json!({
            "approval_id": self.id, "decision": decision,
            "note": (!note.is_empty()).then_some(note),
        }))
    }
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub(crate) struct NotificationPage {
    pub items: Vec<Notification>,
    pub next_cursor: Option<String>,
}

/// One delivery row as `notifications.list` answers it (the server's `DeliveryOut`).
///
/// The registry carries no per-delivery read acknowledgement: "unread" is the delivery state
/// itself, and `notifications.list {unread: true}` narrows to the live states (`pending`/`sent`).
/// [`NotificationPreference`] is the separate channel-preference document `notifications.update`
/// upserts.
#[derive(Clone, Debug, PartialEq, Deserialize)]
pub(crate) struct Notification {
    pub id: String,
    pub message_id: String,
    pub channel_kind: String,
    pub recipient_ref: String,
    pub state: String,
    pub attempts: i32,
    pub last_error: Option<String>,
    pub sent_at: Option<String>,
    pub delivered_at: Option<String>,
    pub expires_at: Option<String>,
    pub created_at: String,
}

impl Notification {
    /// The server's own unread rule: a delivery the recipient is not known to have received.
    pub fn is_unread(&self) -> bool {
        matches!(self.state.as_str(), "pending" | "sent")
    }
}

/// One channel preference as `notifications.update` stores it for the calling user.
#[derive(Clone, Debug, PartialEq, Deserialize)]
pub(crate) struct NotificationPreference {
    pub channel_kind: String,
    pub enabled: bool,
    pub quiet_hours: Value,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub(crate) struct Position {
    pub id: String,
    pub title: String,
    pub status: String,
    pub holder_user_id: Option<String>,
    pub binding_id: Option<String>,
    /// The position's free-form metadata. The dev seed stamps every agent seat with
    /// `{"station": <room slug>, "role": <role>}`; the game joins a figure to its seat by
    /// `meta.station`, never by name. Absent on rows the server answers without it.
    #[serde(default)]
    pub meta: Value,
}

/// Ambiguous authored aliases cannot select one position on behalf of
/// another. Each active position still has its own generated desk.
pub(crate) fn station_map(
    value: &Value,
) -> Result<std::collections::BTreeMap<String, Position>, String> {
    let rows = value
        .get("items")
        .unwrap_or(value)
        .as_array()
        .ok_or("Unreadable positions")?;
    let mut result = std::collections::BTreeMap::new();
    let mut ambiguous = std::collections::BTreeSet::new();
    for row in rows {
        let Ok(position) = serde_json::from_value::<Position>(row.clone()) else {
            continue;
        };
        if !matches!(position.status.as_str(), "active" | "open")
            || !super::population::safe_record_id(&position.id)
        {
            continue;
        }
        let generated = format!("position:{}", position.id);
        // An alias repeating the generated key is the same claim, not a rival one.
        let alias = position.station().filter(|room| *room != generated);
        let keys = [Some(generated.as_str()), alias];
        for key in keys
            .into_iter()
            .flatten()
            .filter(|k| !k.is_empty() && position.matches_station(k))
        {
            if result.insert(key.to_owned(), position.clone()).is_some() {
                ambiguous.insert(key.to_owned());
            }
        }
    }
    for key in ambiguous {
        result.remove(&key);
    }
    Ok(result)
}

impl Position {
    /// The building room this seat belongs to, when its metadata names one.
    pub fn station(&self) -> Option<&str> {
        self.meta.get("station").and_then(Value::as_str)
    }

    /// Generated desks are addressed by exact tenant position ID. Metadata
    /// aliases can only refer to authored rooms, never another tenant record.
    pub fn matches_station(&self, room: &str) -> bool {
        if let Some(id) = room.strip_prefix("position:") {
            self.status == "active" && id == self.id && super::population::safe_record_id(id)
        } else {
            !room.contains(':') && self.station() == Some(room)
        }
    }

    pub fn accepts_messages(&self) -> bool {
        self.status != "closed"
            && (self.holder_user_id.is_some()
                || self.binding_id.is_some()
                || self.station().is_some())
    }

    pub fn message(&self, intent: &str, body: &str) -> Result<Value, &'static str> {
        let body = body.trim();
        if body.is_empty() {
            return Err("Enter a message before sending.");
        }
        Ok(json!({"to_position_id": self.id, "intent": intent, "body": body}))
    }
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub(crate) struct Notes {
    pub messages: Vec<Note>,
    pub next_cursor: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub(crate) struct Note {
    pub id: String,
    pub from_position_id: Option<String>,
    pub to_position_id: Option<String>,
    pub thread_id: Option<String>,
    pub intent: Option<String>,
    pub body: String,
    pub created_at: String,
}

impl Note {
    pub fn reply(&self, body: &str) -> Result<Value, &'static str> {
        let Some(seat) = self.from_position_id.as_deref() else {
            return Err("This message has no reply address.");
        };
        let body = body.trim();
        if body.is_empty() {
            return Err("Enter a message before sending.");
        }
        Ok(json!({
            "to_position_id": seat, "thread_id": self.thread_id,
            "intent": if self.intent.as_deref() == Some("ask") { "answer" } else { "inform" },
            "body": body,
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_inbox_accepts_the_action_reply_shapes() {
        let approvals: ApprovalPage =
            serde_json::from_value(json!({"items": [], "next_cursor": "page2"})).unwrap();
        let positions: Vec<Position> = serde_json::from_value(json!([{
            "id":"operators", "title":"Operations", "holder_user_id":"user", "status":"active"
        }]))
        .unwrap();
        let notes: Notes = serde_json::from_value(json!({"threads": [], "messages": []})).unwrap();
        assert_eq!(approvals.next_cursor.as_deref(), Some("page2"));
        assert_eq!(positions[0].holder_user_id.as_deref(), Some("user"));
        assert!(positions[0].accepts_messages());
        assert_eq!(positions[0].station(), None);
        assert_eq!(
            positions[0].message("ask", "  Which release?  ").unwrap(),
            json!({"to_position_id":"operators", "intent":"ask", "body":"Which release?"})
        );
        assert!(notes.messages.is_empty());
    }

    #[test]
    fn a_seeded_agent_seat_answers_on_its_station_alone() {
        // The dev seed's shape (crates/store/src/seed.rs `seed_game_world`): an active tenant
        // seat, VACANT — no holder, no binding — whose meta names the room it staffs.
        let seat: Position = serde_json::from_value(json!({
            "id": "0195f4e1-0000-7000-8000-000000000001",
            "title": "Ada Chen", "status": "active",
            "meta": {"station": "ceo", "role": "CEO"}
        }))
        .unwrap();
        assert!(seat.holder_user_id.is_none() && seat.binding_id.is_none());
        assert_eq!(seat.station(), Some("ceo"));
        assert!(seat.accepts_messages());
        assert_eq!(
            seat.message("ask", "What ships first?").unwrap(),
            json!({
                "to_position_id": "0195f4e1-0000-7000-8000-000000000001",
                "intent": "ask", "body": "What ships first?"
            })
        );
        // A closed seat is refused even with a station, and a seat with neither holder,
        // binding nor station takes no messages.
        let mut closed = seat.clone();
        closed.status = "closed".into();
        assert!(!closed.accepts_messages());
        let unstaffed: Position = serde_json::from_value(json!({
            "id": "backoffice", "title": "Back office", "status": "active", "meta": {}
        }))
        .unwrap();
        assert!(!unstaffed.accepts_messages());
        // A non-string station is not a station.
        let odd: Position = serde_json::from_value(json!({
            "id": "odd", "title": "Odd", "status": "active", "meta": {"station": 7}
        }))
        .unwrap();
        assert_eq!(odd.station(), None);
        assert!(!odd.accepts_messages());
    }

    #[test]
    fn questions_require_a_note_and_keep_the_allowed_decisions() {
        let approval: Approval = serde_json::from_value(json!({
            "id": "question", "gate": "Choose a target", "requires_answer": true,
            "allowed_decisions": ["approve"]
        }))
        .unwrap();
        assert!(approval.answer("approve", " ").is_err());
        assert!(approval.answer("reject", "Keep both").is_err());
        assert_eq!(
            approval.answer("approve", "  Use the second  ").unwrap(),
            json!({"approval_id":"question", "decision":"approve", "note":"Use the second"})
        );
    }

    #[test]
    fn the_stage_allowed_set_drives_the_offered_decisions_and_binds_rework() {
        // #2147 G1970.P3.1: a request whose stage-2 job allows rework and delegate offers the
        // stage's whole set, and choosing rework submits a rework decision bound to the
        // request's id.
        let approval: Approval = serde_json::from_value(json!({
            "id": "gate-2147", "gate": "Stage-2 sign-off",
            "allowed_decisions": ["approve", "reject", "rework", "delegate"]
        }))
        .unwrap();
        let approval_offered = approval.offered_decisions();
        let offered: Vec<&str> = approval_offered.iter().map(String::as_str).collect();
        assert_eq!(offered, ["approve", "reject", "rework", "delegate"]);
        assert!(approval.allows("rework") && approval.allows("delegate"));
        assert!(!approval.allows("escalate"));
        assert_eq!(
            approval
                .answer("rework", "  Re-run the floor build  ")
                .unwrap(),
            json!({
                "approval_id": "gate-2147", "decision": "rework",
                "note": "Re-run the floor build"
            })
        );
        // A request with no allowed_decisions row keeps the default approve/reject pair.
        let default: Approval =
            serde_json::from_value(json!({"id": "plain", "gate": "Plain approval"})).unwrap();
        let default_offered = default.offered_decisions();
        let offered: Vec<&str> = default_offered.iter().map(String::as_str).collect();
        assert_eq!(offered, ["approve", "reject"]);
        assert!(!default.allows("rework"));
        assert!(default.answer("rework", "no").is_err());
    }

    #[test]
    fn notifications_round_trip_the_live_payloads() {
        // Captured 2026-12-08 from POST /api/actions/notifications.list/invocations on the
        // live dev server: the pending row a `messages.send` fan-out leaves, and the delivered
        // row the delivery worker settles it into.
        let page: NotificationPage = serde_json::from_value(json!({
            "items": [{
                "attempts": 0,
                "channel_kind": "web",
                "created_at": "2026-12-08T22:18:18.694315Z",
                "delivered_at": null,
                "expires_at": null,
                "id": "01a257bc-76cd-7ec3-8e2d-416ee009a5b4",
                "last_error": null,
                "message_id": "01a257bc-76cb-788f-8c26-18ef23746ab4",
                "recipient_ref": "01a2575a-11d0-738c-9617-8deb42338927",
                "sent_at": null,
                "state": "pending"
            }],
            "next_cursor": null
        }))
        .unwrap();
        assert_eq!(page.items.len(), 1);
        assert!(page.items[0].is_unread());
        assert_eq!(page.items[0].channel_kind, "web");
        assert_eq!(page.items[0].attempts, 0);
        let settled: Notification = serde_json::from_value(json!({
            "attempts": 1,
            "channel_kind": "web",
            "created_at": "2026-12-08T20:31:00.736765Z",
            "delivered_at": "2026-12-08T20:31:01.699507Z",
            "expires_at": null,
            "id": "01a2575a-3a92-7738-9fec-fc945dd2e936",
            "last_error": null,
            "message_id": "01a2575a-3a8f-74c7-97a9-ae9288f24db3",
            "recipient_ref": "01a2575a-11d0-738c-9617-8deb42338927",
            "sent_at": "2026-12-08T20:31:01.693772Z",
            "state": "delivered"
        }))
        .unwrap();
        assert!(!settled.is_unread());
        // The server omits `next_cursor` on the last page; the fixture answers `{items: []}`.
        let empty: NotificationPage = serde_json::from_value(json!({"items": []})).unwrap();
        assert!(empty.items.is_empty() && empty.next_cursor.is_none());
        // Captured from POST /api/actions/notifications.update/invocations on the same server.
        let preference: NotificationPreference = serde_json::from_value(json!({
            "channel_kind": "web", "enabled": true, "quiet_hours": {}
        }))
        .unwrap();
        assert!(preference.enabled && preference.quiet_hours == json!({}));
    }

    #[test]
    fn replies_follow_the_original_thread_and_never_supply_a_sender() {
        let note: Note = serde_json::from_value(json!({
            "id":"message", "from_position_id":"agent-seat", "thread_id":"thread",
            "intent":"ask", "body":"Which build?", "created_at":"2026-12-08T19:00:00Z"
        }))
        .unwrap();
        assert!(note.reply("   ").is_err());
        assert_eq!(
            note.reply("The signed release.").unwrap(),
            json!({
                "to_position_id":"agent-seat", "thread_id":"thread", "intent":"answer",
                "body":"The signed release."
            })
        );
    }
}

#[test]
fn generated_position_desks_are_exact_and_ambiguous_aliases_fail_closed() {
    let map = station_map(&json!([
        {"id":"a","title":"Lead","status":"active","meta":{"station":"op0"}},
        {"id":"b","title":"Lead","status":"active","meta":{"station":"op0"}},
        {"id":"c","title":"Lead","status":"active","meta":{"station":"position:a"}},
        {"id":"d","title":"Manager","status":"open"},
        {"id":"e","title":"Former","status":"closed"},
        {"id":"f","title":"Lead","status":"active","meta":{"station":"position:f"}}
    ]))
    .unwrap();
    assert_eq!(map.len(), 4);
    assert_eq!(map["position:a"].id, "a");
    assert_eq!(map["position:f"].id, "f");
    assert!(!map.contains_key("op0"));
    assert!(!map["position:c"].matches_station("position:a"));
}
