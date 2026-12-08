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
}

#[derive(Clone, Debug, Deserialize)]
pub struct Agenda {
    pub sequence: u32,
    pub resolved_kind: String,
    pub resolved_id: String,
    pub outcome: Option<String>,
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
