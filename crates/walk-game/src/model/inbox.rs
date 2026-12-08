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
    pub fn allows(&self, decision: &str) -> bool {
        matches!(decision, "approve" | "reject")
            && self.allowed_decisions.as_ref().is_none_or(|allowed| {
                allowed.is_empty() || allowed.iter().any(|value| value == decision)
            })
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
pub(crate) struct Position {
    pub id: String,
    pub title: String,
    pub status: String,
    pub holder_user_id: Option<String>,
    pub binding_id: Option<String>,
}

impl Position {
    pub fn accepts_messages(&self) -> bool {
        self.status != "closed" && (self.holder_user_id.is_some() || self.binding_id.is_some())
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
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub(crate) struct Note {
    pub id: String,
    pub from_position_id: Option<String>,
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
        assert_eq!(
            positions[0].message("ask", "  Which release?  ").unwrap(),
            json!({"to_position_id":"operators", "intent":"ask", "body":"Which release?"})
        );
        assert!(notes.messages.is_empty());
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
