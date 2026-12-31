//! A position inbox. Only the authenticated account supplies authorship.
//! Keep the seat and the user distinct even when both occur on one note.

use super::messages;
use serde::Deserialize;
use serde_json::{Value, json};

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct Note {
    pub id: String,
    pub sender_id: Option<String>,
    pub from_position_id: Option<String>,
    pub to_position_id: Option<String>,
    pub thread_id: Option<String>,
    pub intent: Option<String>,
    pub body: String,
    pub created_at: String,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Author {
    #[default]
    Everyone,
    Mine,
    Others,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Filter {
    pub author: Author,
    pub intent: Option<&'static str>,
}

impl Filter {
    pub fn matches(self, note: &Note, user: &str) -> bool {
        let author = match self.author {
            Author::Everyone => true,
            Author::Mine => note.mine(user),
            Author::Others => !note.mine(user),
        };
        author
            && self
                .intent
                .is_none_or(|intent| note.intent.as_deref() == Some(intent))
    }
}

impl Note {
    pub fn mine(&self, user: &str) -> bool {
        self.sender_id.as_deref() == Some(user)
    }

    pub fn sender(&self, user: &str, principal: Option<&str>, position: Option<String>) -> String {
        let mut parts = Vec::new();
        if let Some(sender) = &self.sender_id {
            parts.push(if self.mine(user) {
                principal
                    .filter(|name| !name.trim().is_empty())
                    .map_or_else(|| "You".into(), |name| format!("You · {name}"))
            } else {
                format!("User {}", messages::short_id(sender))
            });
        }
        if let Some(id) = &self.from_position_id {
            parts.push(
                position
                    .filter(|title| !title.trim().is_empty())
                    .unwrap_or_else(|| format!("Position {}", messages::short_id(id))),
            );
        }
        if parts.is_empty() {
            return "Sender unavailable".into();
        }
        parts.join(" · ")
    }
}

#[derive(Deserialize)]
pub struct Page {
    pub messages: Vec<Note>,
    pub next_cursor: Option<String>,
}

impl Page {
    pub fn parse(output: Value, position: &str, thread: Option<&str>) -> Result<Self, String> {
        let mut page: Self = serde_json::from_value(output)
            .map_err(|_| "The position inbox could not be read.".to_owned())?;
        page.messages.retain(|note| {
            note.to_position_id.as_deref() == Some(position)
                && thread.is_none_or(|id| note.thread_id.as_deref() == Some(id))
        });
        Ok(page)
    }
}

pub fn read(position: &str, thread: Option<&str>, cursor: Option<&str>) -> Value {
    let mut input = json!({"to_position_id": position, "limit": 100});
    if let Some(id) = thread {
        input["thread_id"] = json!(id);
    }
    if let Some(cursor) = cursor {
        input["cursor"] = json!(cursor);
    }
    input
}

pub fn post(
    position: &str,
    thread: Option<&str>,
    intent: &str,
    raw: &str,
) -> Result<Value, String> {
    let body = messages::validate_body(raw)?;
    if !messages::INTENTS.contains(&intent) {
        return Err("Choose a message intent.".into());
    }
    // Never set from_position_id or from_user_id. messages.post derives
    // the sender from the authenticated caller when both are omitted.
    Ok(match thread {
        Some(id) => messages::post_input(id, position, intent, &body),
        None => json!({"to_position_id": position, "intent": intent, "body": body}),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn notes_must_match_both_position_and_selected_thread() {
        let note = json!({"id":"one","thread_id":"selected","to_position_id":"here","body":"A","created_at":"today"});
        let mut elsewhere = note.clone();
        elsewhere["to_position_id"] = json!("there");
        let mut other = note.clone();
        other["thread_id"] = json!("other");
        let output = json!({"messages":[note,elsewhere,other]});
        assert_eq!(
            Page::parse(output.clone(), "here", None)
                .unwrap()
                .messages
                .len(),
            2
        );
        assert_eq!(
            Page::parse(output, "here", Some("selected"))
                .unwrap()
                .messages
                .len(),
            1
        );
    }
    #[test]
    fn joining_a_seat_never_sets_the_sender() {
        for thread in [Some("thread"), None] {
            let payload = post("seat", thread, "ask", "Please check.").unwrap();
            assert!(payload.get("from_position_id").is_none());
            assert!(payload.get("from_user_id").is_none());
            assert_eq!(payload.get("thread_id").and_then(Value::as_str), thread);
        }
        assert!(post("seat", None, "approve", "Yes").is_err());
    }
}
