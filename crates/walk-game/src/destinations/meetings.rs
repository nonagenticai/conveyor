//! The pieces of the meeting and seat-messaging contracts the game displays.

use serde::Deserialize;
use serde_json::{Value, json};

#[cfg(target_arch = "wasm32")]
pub(in crate::destinations) mod panel;
#[cfg(target_arch = "wasm32")]
mod session;

#[derive(Clone, Debug, Deserialize)]
pub struct Meeting {
    pub id: String,
    pub card_id: String,
    pub card_name: String,
    pub meeting_type_name: String,
    pub status: String,
}

impl Meeting {
    pub fn accepts_attendance(&self) -> bool {
        matches!(self.status.as_str(), "scheduled" | "live")
    }

    pub fn invite(&self, binding: &Binding, seat: &str) -> Option<Value> {
        if !self.accepts_attendance() || !binding.is_agent() || !INVITATION_SEATS.contains(&seat) {
            return None;
        }
        Some(json!({
            "meeting_id": self.id,
            "participant_kind": "job_binding",
            "participant_id": binding.id,
            "seat": seat,
        }))
    }
}

pub const INVITATION_SEATS: &[&str] = &["member", "presenter", "observer"];

/// The store's `RESOLVED_KINDS`: what an agenda item resolves to.
pub const RESOLVED_KINDS: &[&str] = &["approval", "register_item", "asset", "cadence"];

/// The store's `STANCES`: the positions a seat may take on an open item.
pub const STANCES: &[&str] = &[
    "approve",
    "approve_with_conditions",
    "reject",
    "abstain",
    "request_evidence",
];

/// The non-decision outcomes of `meetings.close_item`; a deciding item leaves the outcome
/// absent and the store derives it from the recorded positions.
pub const ITEM_OUTCOMES: &[&str] = &["commitment", "action", "information"];

#[derive(Clone, Debug, Deserialize)]
pub struct Detail {
    pub meeting: Meeting,
    pub agenda: Vec<Agenda>,
    pub attendance: Vec<Attendance>,
}

impl Detail {
    pub fn own_seat(&self, principal: Option<&str>) -> Option<&Attendance> {
        let principal = principal?;
        self.attendance
            .iter()
            .find(|row| row.participant_kind == "app_user" && row.participant_id == principal)
    }

    pub fn respond(&self, principal: Option<&str>, response: &str) -> Option<Value> {
        if !self.meeting.accepts_attendance()
            || !matches!(response, "accepted" | "declined")
            || self.own_seat(principal)?.response_state == response
        {
            return None;
        }
        Some(json!({"meeting_id": self.meeting.id, "response": response}))
    }

    pub fn has_binding(&self, binding_id: &str) -> bool {
        self.attendance
            .iter()
            .any(|row| row.participant_kind == "job_binding" && row.participant_id == binding_id)
    }

    /// The store takes positions, deferrals and closures only of a live meeting.
    pub fn is_live(&self) -> bool {
        self.meeting.status == "live"
    }

    /// Minutes outlive the forum: the store publishes them while the meeting is live or closed.
    pub fn takes_minutes(&self) -> bool {
        matches!(self.meeting.status.as_str(), "live" | "closed")
    }

    /// The items a seat may still drive: no outcome yet (a deferral closes with `deferred`).
    pub fn open_items(&self) -> impl Iterator<Item = &Agenda> {
        self.agenda.iter().filter(|item| item.is_open())
    }

    fn item(&self, agenda_item_id: &str) -> Option<&Agenda> {
        self.agenda.iter().find(|item| item.id == agenda_item_id)
    }

    /// `meetings.agenda_add`: a seated player adds a source to a scheduled or live agenda.
    pub fn agenda_add(
        &self,
        principal: Option<&str>,
        resolved_kind: &str,
        resolved_id: &str,
    ) -> Option<Value> {
        let resolved_id = resolved_id.trim();
        if self.own_seat(principal).is_none()
            || !self.meeting.accepts_attendance()
            || !RESOLVED_KINDS.contains(&resolved_kind)
            || resolved_id.is_empty()
        {
            return None;
        }
        Some(json!({
            "meeting_id": self.meeting.id,
            "resolved_kind": resolved_kind,
            "resolved_id": resolved_id,
        }))
    }

    /// `meetings.position`: the caller's own seat takes a stance on an open item of a live
    /// meeting; the store defaults the participant to the caller when it is absent.
    pub fn position(
        &self,
        principal: Option<&str>,
        agenda_item_id: &str,
        stance: &str,
        rationale: &str,
    ) -> Option<Value> {
        if self.own_seat(principal).is_none() || !self.is_live() || !STANCES.contains(&stance) {
            return None;
        }
        let item = self.item(agenda_item_id)?;
        if !item.is_open() {
            return None;
        }
        Some(json!({
            "meeting_id": self.meeting.id,
            "agenda_item_id": item.id,
            "stance": stance,
            "rationale": rationale.trim(),
        }))
    }

    /// `meetings.defer`: a seated player defers an open item of a live meeting, naming the
    /// reason the store requires.
    pub fn defer(
        &self,
        principal: Option<&str>,
        agenda_item_id: &str,
        reason: &str,
    ) -> Option<Value> {
        let reason = reason.trim();
        if self.own_seat(principal).is_none() || !self.is_live() || reason.is_empty() {
            return None;
        }
        let item = self.item(agenda_item_id)?;
        if !item.is_open() {
            return None;
        }
        Some(json!({
            "meeting_id": self.meeting.id,
            "agenda_item_id": item.id,
            "reason": reason,
        }))
    }

    /// `meetings.close_item`: a seated player closes an open item of a live meeting. A
    /// non-decision close names one of the three outcomes; a deciding item leaves it absent
    /// and the store derives the outcome from the recorded positions.
    pub fn close_item(
        &self,
        principal: Option<&str>,
        agenda_item_id: &str,
        outcome: Option<&str>,
    ) -> Option<Value> {
        if self.own_seat(principal).is_none() || !self.is_live() {
            return None;
        }
        let item = self.item(agenda_item_id)?;
        if !item.is_open() {
            return None;
        }
        if let Some(outcome) = outcome
            && !ITEM_OUTCOMES.contains(&outcome)
        {
            return None;
        }
        let mut input = json!({"meeting_id": self.meeting.id, "agenda_item_id": item.id});
        if let Some(outcome) = outcome {
            input["outcome"] = json!(outcome);
        }
        Some(input)
    }

    /// `meetings.close`: the convener ends the meeting. Only a live meeting closes and only for
    /// a participant who holds a seat — the same guard the item drive uses. The store decides
    /// who was actually authorised to convene it; a refusal there is shown verbatim rather than
    /// guessed at here.
    pub fn close_meeting(&self, principal: Option<&str>) -> Option<Value> {
        if self.own_seat(principal).is_none() || !self.is_live() {
            return None;
        }
        Some(json!({"meeting_id": self.meeting.id}))
    }

    /// `meetings.minutes_publish`: the chair's approval id and a title; the store checks the
    /// approval is approved and names this meeting. The lines default to empty.
    pub fn minutes_publish(
        &self,
        principal: Option<&str>,
        approval_id: &str,
        title: &str,
    ) -> Option<Value> {
        let approval_id = approval_id.trim();
        let title = title.trim();
        if self.own_seat(principal).is_none()
            || !self.takes_minutes()
            || approval_id.is_empty()
            || title.is_empty()
        {
            return None;
        }
        Some(json!({
            "meeting_id": self.meeting.id,
            "approval_id": approval_id,
            "title": title,
        }))
    }

    /// `approvals.request`: the player asks a reviewer — never themselves — for a decision on
    /// the minutes. The meeting's card is the approval's parent, and the question the player
    /// typed is the description the reviewer decides on. The server derives `requested_by`
    /// from the authenticated principal, so the client sends no identity; a meeting without a
    /// card cannot raise a gate.
    pub fn request_approval(&self, question: &str) -> Option<Value> {
        let question = question.trim();
        if question.is_empty() || self.meeting.card_id.is_empty() {
            return None;
        }
        Some(json!({
            "gate": "minutes",
            "kind": "meeting_minutes",
            "card_id": self.meeting.card_id,
            "description": question,
        }))
    }
}

#[derive(Clone, Debug, Deserialize)]
pub struct Agenda {
    pub id: String,
    pub sequence: u32,
    pub resolved_kind: String,
    pub resolved_id: String,
    pub outcome: Option<String>,
}

impl Agenda {
    /// An item the store still accepts positions, deferrals and closures for: no outcome yet.
    pub fn is_open(&self) -> bool {
        self.outcome.is_none()
    }
}

#[derive(Clone, Debug, Deserialize)]
pub struct Attendance {
    pub participant_kind: String,
    pub participant_id: String,
    pub seat: String,
    pub invitation_state: String,
    pub response_state: String,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Job {
    pub id: String,
    pub title: String,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Binding {
    pub id: String,
    pub job_id: String,
    pub status: String,
    pub executor_kind: String,
}

impl Binding {
    pub fn is_agent(&self) -> bool {
        self.status == "active" && self.executor_kind == "internal_agent"
    }
}

#[derive(Clone, Debug, Deserialize)]
pub struct Position {
    pub id: String,
    pub title: String,
    pub binding_id: Option<String>,
    pub holder_user_id: Option<String>,
}

impl Position {
    pub fn occupied(&self) -> bool {
        self.binding_id.is_some() || self.holder_user_id.is_some()
    }

    pub fn open_card_thread(&self, card_id: &str) -> Option<Value> {
        self.occupied()
            .then(|| json!({"subject_kind": "card", "subject_id": card_id, "position_id": self.id}))
    }
}

#[derive(Clone, Debug, Deserialize)]
pub struct Thread {
    pub id: String,
    pub subject_kind: String,
    pub subject_id: String,
    pub position_id: String,
    pub status: String,
}

impl Thread {
    pub fn belongs_to(&self, card_id: &str) -> bool {
        self.subject_kind == "card" && self.subject_id == card_id
    }

    pub fn post(&self, intent: &str, body: &str) -> Option<Value> {
        let body = body.trim();
        if self.status != "open"
            || body.is_empty()
            || !matches!(intent, "inform" | "ask" | "answer" | "notify")
        {
            return None;
        }
        Some(json!({
            "to_position_id": self.position_id,
            "thread_id": self.id,
            "intent": intent,
            "body": body,
        }))
    }
}

#[derive(Clone, Debug, Deserialize)]
pub struct Note {
    pub id: String,
    pub sender_id: Option<String>,
    pub from_position_id: Option<String>,
    pub intent: Option<String>,
    pub body: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn detail(status: &str) -> Detail {
        serde_json::from_value(json!({
            "meeting": {
                "id": "meeting-1", "card_id": "card-1", "card_name": "Review",
                "meeting_type_name": "Forum", "status": status
            },
            "agenda": [],
            "attendance": [
                {"participant_kind":"app_user","participant_id":"person-1","seat":"observer",
                 "invitation_state":"invited","response_state":"pending"},
                {"participant_kind":"job_binding","participant_id":"binding-1","seat":"member",
                 "invitation_state":"invited","response_state":"pending"}
            ]
        }))
        .unwrap()
    }

    #[test]
    fn a_response_uses_the_caller_seat_and_does_not_send_an_identity_override() {
        let room = detail("live");
        assert_eq!(
            room.respond(Some("person-1"), "accepted"),
            Some(json!({"meeting_id": "meeting-1", "response": "accepted"}))
        );
        assert!(room.respond(Some("person-2"), "accepted").is_none());
        assert!(room.respond(Some("binding-1"), "accepted").is_none());
        assert!(room.respond(None, "accepted").is_none());
        assert!(
            detail("closed")
                .respond(Some("person-1"), "declined")
                .is_none()
        );
    }

    #[test]
    fn meeting_invitation_addresses_an_active_agent_binding() {
        let room = detail("scheduled");
        let mut binding = Binding {
            id: "binding-2".into(),
            job_id: "job-1".into(),
            status: "active".into(),
            executor_kind: "internal_agent".into(),
        };
        assert!(room.has_binding("binding-1"));
        assert!(!room.has_binding(&binding.id));
        assert_eq!(
            room.meeting.invite(&binding, "observer"),
            Some(json!({
                "meeting_id": "meeting-1", "participant_kind": "job_binding",
                "participant_id": "binding-2", "seat": "observer"
            }))
        );
        binding.status = "retired".into();
        assert!(room.meeting.invite(&binding, "observer").is_none());
    }

    /// A live room with one open and one closed agenda item; the caller holds the observer seat.
    fn seated_room(status: &str) -> Detail {
        serde_json::from_value(json!({
            "meeting": {
                "id": "meeting-1", "card_id": "card-1", "card_name": "Review",
                "meeting_type_name": "Forum", "status": status
            },
            "agenda": [
                {"id": "item-1", "sequence": 1, "resolved_kind": "cadence",
                 "resolved_id": "cadence-1"},
                {"id": "item-2", "sequence": 2, "resolved_kind": "asset",
                 "resolved_id": "asset-1", "outcome": "decision"}
            ],
            "attendance": [
                {"participant_kind":"app_user","participant_id":"person-1","seat":"observer",
                 "invitation_state":"invited","response_state":"accepted"}
            ]
        }))
        .unwrap()
    }

    #[test]
    fn an_agenda_item_names_a_known_source_of_a_scheduled_or_live_meeting() {
        let room = seated_room("live");
        assert_eq!(
            room.agenda_add(Some("person-1"), "cadence", " cadence-2 "),
            Some(json!({
                "meeting_id": "meeting-1",
                "resolved_kind": "cadence",
                "resolved_id": "cadence-2"
            }))
        );
        assert!(
            room.agenda_add(Some("person-2"), "cadence", "cadence-2")
                .is_none()
        );
        assert!(
            room.agenda_add(Some("person-1"), "card", "cadence-2")
                .is_none()
        );
        assert!(room.agenda_add(Some("person-1"), "cadence", "  ").is_none());
        assert!(
            seated_room("scheduled")
                .agenda_add(Some("person-1"), "asset", "asset-2")
                .is_some()
        );
        assert!(
            seated_room("closed")
                .agenda_add(Some("person-1"), "asset", "asset-2")
                .is_none()
        );
    }

    #[test]
    fn a_position_is_the_caller_seat_on_an_open_item_of_a_live_meeting() {
        let room = seated_room("live");
        assert_eq!(
            room.position(Some("person-1"), "item-1", "approve", " The plan holds. "),
            Some(json!({
                "meeting_id": "meeting-1",
                "agenda_item_id": "item-1",
                "stance": "approve",
                "rationale": "The plan holds."
            }))
        );
        assert!(
            room.position(Some("person-2"), "item-1", "approve", "")
                .is_none()
        );
        assert!(
            seated_room("scheduled")
                .position(Some("person-1"), "item-1", "approve", "")
                .is_none()
        );
        assert!(
            room.position(Some("person-1"), "item-2", "approve", "")
                .is_none()
        );
        assert!(
            room.position(Some("person-1"), "item-9", "approve", "")
                .is_none()
        );
        assert!(
            room.position(Some("person-1"), "item-1", "support", "")
                .is_none()
        );
    }

    #[test]
    fn a_deferral_names_its_reason_and_closes_an_open_item_only() {
        let room = seated_room("live");
        assert_eq!(
            room.defer(Some("person-1"), "item-1", " awaiting the evidence "),
            Some(json!({
                "meeting_id": "meeting-1",
                "agenda_item_id": "item-1",
                "reason": "awaiting the evidence"
            }))
        );
        assert!(room.defer(Some("person-1"), "item-1", " ").is_none());
        assert!(room.defer(Some("person-1"), "item-2", "later").is_none());
        assert!(
            seated_room("scheduled")
                .defer(Some("person-1"), "item-1", "later")
                .is_none()
        );
    }

    #[test]
    fn a_close_carries_the_outcome_only_when_the_item_is_not_a_decision() {
        let room = seated_room("live");
        assert_eq!(
            room.close_item(Some("person-1"), "item-1", None),
            Some(json!({"meeting_id": "meeting-1", "agenda_item_id": "item-1"}))
        );
        assert_eq!(
            room.close_item(Some("person-1"), "item-1", Some("action")),
            Some(json!({
                "meeting_id": "meeting-1",
                "agenda_item_id": "item-1",
                "outcome": "action"
            }))
        );
        assert!(
            room.close_item(Some("person-1"), "item-1", Some("decision"))
                .is_none()
        );
        assert!(room.close_item(Some("person-1"), "item-2", None).is_none());
        assert!(
            seated_room("scheduled")
                .close_item(Some("person-1"), "item-1", None)
                .is_none()
        );
    }

    #[test]
    fn minutes_need_their_title_and_an_approval_and_outlive_the_meeting() {
        let room = seated_room("live");
        assert_eq!(
            room.minutes_publish(Some("person-1"), " approval-1 ", " Review minutes "),
            Some(json!({
                "meeting_id": "meeting-1",
                "approval_id": "approval-1",
                "title": "Review minutes"
            }))
        );
        assert!(
            seated_room("closed")
                .minutes_publish(Some("person-1"), "approval-1", "Review minutes")
                .is_some()
        );
        assert!(
            seated_room("scheduled")
                .minutes_publish(Some("person-1"), "approval-1", "Review minutes")
                .is_none()
        );
        assert!(
            room.minutes_publish(Some("person-1"), " ", "Review minutes")
                .is_none()
        );
        assert!(
            room.minutes_publish(Some("person-1"), "approval-1", " ")
                .is_none()
        );
        assert!(
            room.minutes_publish(Some("person-2"), "approval-1", "Review minutes")
                .is_none()
        );
    }

    #[test]
    fn a_note_addresses_the_thread_seat_and_uses_the_authenticated_sender() {
        let mut thread = Thread {
            id: "thread-1".into(),
            subject_kind: "card".into(),
            subject_id: "card-1".into(),
            position_id: "position-1".into(),
            status: "open".into(),
        };
        assert!(thread.belongs_to("card-1"));
        assert!(!thread.belongs_to("card-2"));
        assert_eq!(
            thread.post("ask", "  Can you review?  "),
            Some(json!({
                "thread_id": "thread-1", "to_position_id": "position-1",
                "intent": "ask", "body": "Can you review?"
            }))
        );
        assert!(thread.post("ask", " ").is_none());
        thread.status = "resolved".into();
        assert!(thread.post("ask", "Follow up").is_none());
    }
}
