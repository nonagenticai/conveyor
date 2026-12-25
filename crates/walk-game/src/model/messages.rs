//! Shared player conversations over the existing collaboration contract (#3629 BGG.12–13).
//!
//! The server's `messages.*` actions are the tenant-scoped conversation path: `messages.list`
//! returns the tenant's threads, or one thread's note log when a note filter (`thread_id`) is
//! named; `messages.post` adds a seat-addressed note; `messages.open_thread` anchors a new
//! thread to a card or an approval; `messages.resolve` settles one. These helpers validate the
//! inputs, parse the responses and label the rows — plain data so the native tests drive every
//! branch without a browser. No server contract is invented here.

use serde_json::{Value, json};

/// The note intents the server contract accepts, in the cycle order the modal offers.
pub const INTENTS: [&str; 4] = ["inform", "ask", "answer", "notify"];

/// One thread row of `messages.list`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ThreadRow {
    pub id: String,
    pub subject_kind: String,
    pub subject_id: String,
    pub position_id: String,
    pub status: String,
    pub resolution_kind: Option<String>,
    pub resolution_id: Option<String>,
}

/// One note row of `messages.list {thread_id}`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NoteRow {
    pub id: String,
    pub sender: String,
    pub intent: String,
    pub body: String,
    pub created_at: String,
}

/// The first eight characters of an id, for a compact label.
pub fn short_id(id: &str) -> &str {
    let end = id
        .char_indices()
        .nth(8)
        .map_or(id.len(), |(index, _)| index);
    &id[..end]
}

/// The next intent in the cycle `inform → ask → answer → notify → inform`.
pub fn next_intent(current: &str) -> &'static str {
    let index = INTENTS
        .iter()
        .position(|intent| *intent == current)
        .unwrap_or(0);
    INTENTS[(index + 1) % INTENTS.len()]
}

/// The title-cased intent shown on the intent control.
pub fn intent_label(intent: &str) -> String {
    let mut chars = intent.chars();
    match chars.next() {
        Some(first) => format!("{}{}", first.to_ascii_uppercase(), chars.as_str()),
        None => "Inform".to_string(),
    }
}

fn text(value: &Value, key: &str) -> Option<String> {
    value
        .get(key)
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|text| !text.is_empty())
        .map(str::to_owned)
}

fn optional_text(value: &Value, key: &str) -> Option<String> {
    text(value, key)
}

/// Reads the threads from one `messages.list` thread-list response.
pub fn threads(output: &Value) -> Result<Vec<ThreadRow>, String> {
    let rows = output
        .get("threads")
        .and_then(Value::as_array)
        .ok_or_else(|| "Unreadable messages.list response: threads is missing.".to_string())?;
    rows.iter()
        .map(|row| {
            let id = text(row, "id").ok_or("A messages.list thread has no id.")?;
            let subject_kind =
                text(row, "subject_kind").ok_or("A messages.list thread has no subject kind.")?;
            let subject_id =
                text(row, "subject_id").ok_or("A messages.list thread has no subject.")?;
            let position_id =
                text(row, "position_id").ok_or("A messages.list thread has no position.")?;
            let status = text(row, "status").ok_or("A messages.list thread has no status.")?;
            Ok(ThreadRow {
                id,
                subject_kind,
                subject_id,
                position_id,
                status,
                resolution_kind: optional_text(row, "resolution_kind"),
                resolution_id: optional_text(row, "resolution_id"),
            })
        })
        .collect()
}

/// The subject's noun: `card` → `Card`, `approval` → `Approval`, else the capitalised kind.
pub fn subject_label(kind: &str) -> String {
    intent_label(kind)
}

/// One thread's readable line: `Card c1c2c3c4 · open · thread 11111111`, with the resolution
/// appended when one is recorded.
pub fn thread_label(row: &ThreadRow) -> String {
    let mut label = format!(
        "{} {} · {} · thread {}",
        subject_label(&row.subject_kind),
        short_id(&row.subject_id),
        row.status,
        short_id(&row.id)
    );
    if let (Some(kind), Some(id)) = (&row.resolution_kind, &row.resolution_id) {
        label.push_str(&format!(" → {} {}", subject_label(kind), short_id(id)));
    }
    label
}

/// The route where a thread's subject is governed: a card opens `/card/<id>`, an approval
/// opens `/approvals`; other kinds have no route.
pub fn subject_route(kind: &str, id: &str) -> Option<String> {
    match kind {
        "card" if !id.is_empty() => Some(format!("/card/{id}")),
        "approval" => Some("/approvals".to_string()),
        _ => None,
    }
}

/// Reads the note log from one `messages.list {thread_id}` response.
pub fn notes(output: &Value) -> Result<Vec<NoteRow>, String> {
    let rows = output
        .get("messages")
        .and_then(Value::as_array)
        .ok_or_else(|| "Unreadable messages.list response: messages is missing.".to_string())?;
    rows.iter()
        .map(|row| {
            let id = text(row, "id").ok_or("A messages.list note has no id.")?;
            let body = text(row, "body").ok_or("A messages.list note has no body.")?;
            let sender = match (text(row, "from_position_id"), text(row, "sender_id")) {
                (Some(position), _) => format!("Seat {}", short_id(&position)),
                (None, Some(user)) => format!("User {}", short_id(&user)),
                (None, None) => "Unknown sender".to_string(),
            };
            let intent = text(row, "intent").unwrap_or_else(|| "inform".to_string());
            let created_at = text(row, "created_at").unwrap_or_default();
            Ok(NoteRow {
                id,
                sender,
                intent,
                body,
                created_at,
            })
        })
        .collect()
}

/// One note's readable line: `Seat 33333333 · ask · Can we split the review?`.
pub fn note_label(row: &NoteRow) -> String {
    format!("{} · {} · {}", row.sender, row.intent, row.body)
}

/// One note's metadata line: its creation instant, or an empty line when the server omitted it.
pub fn note_meta(row: &NoteRow) -> String {
    if row.created_at.is_empty() {
        String::new()
    } else {
        row.created_at.clone()
    }
}

/// Trims a note body and refuses an empty one before any request is sent.
pub fn validate_body(raw: &str) -> Result<String, String> {
    let body = raw.trim();
    if body.is_empty() {
        return Err("Write a message before posting.".to_string());
    }
    Ok(body.to_owned())
}

fn is_uuid(value: &str) -> bool {
    let bytes = value.as_bytes();
    if bytes.len() != 36 {
        return false;
    }
    for (index, byte) in bytes.iter().enumerate() {
        let hyphen = matches!(index, 8 | 13 | 18 | 23);
        if hyphen {
            if *byte != b'-' {
                return false;
            }
        } else if !byte.is_ascii_hexdigit() {
            return false;
        }
    }
    true
}

/// Trims an id input and checks its UUID shape, naming the field in the refusal.
pub fn validate_id(field: &str, raw: &str) -> Result<String, String> {
    let value = raw.trim();
    if value.is_empty() {
        return Err(format!("Enter the {field}."));
    }
    if !is_uuid(value) {
        return Err(format!("The {field} is not a UUID."));
    }
    Ok(value.to_owned())
}

/// The `messages.list` request for the tenant's threads (closed threads included).
pub fn threads_input() -> Value {
    json!({"limit": 50, "include_closed": true})
}

/// The `messages.list` request for one thread's note log.
pub fn notes_input(thread_id: &str) -> Value {
    json!({"thread_id": thread_id, "limit": 100})
}

/// The `messages.post` request for one note in a thread.
pub fn post_input(thread_id: &str, to_position_id: &str, intent: &str, body: &str) -> Value {
    json!({
        "thread_id": thread_id,
        "to_position_id": to_position_id,
        "intent": intent,
        "body": body,
    })
}

/// The `messages.open_thread` request for a new thread on a card.
pub fn open_thread_input(subject_id: &str, position_id: &str) -> Value {
    json!({
        "subject_kind": "card",
        "subject_id": subject_id,
        "position_id": position_id,
    })
}

/// The `messages.resolve` request for one thread, settling in place.
pub fn resolve_input(thread_id: &str) -> Value {
    json!({"id": thread_id})
}

/// The new thread's id from one `messages.open_thread` response.
pub fn opened_thread_id(output: &Value) -> Result<String, String> {
    text(output, "id")
        .ok_or_else(|| "Unreadable messages.open_thread response: id is missing.".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn uuid(n: u8) -> String {
        let digit = char::from_digit(n as u32 % 10, 10).unwrap_or('0');
        format!(
            "{digit}{digit}{digit}{digit}{digit}{digit}{digit}{digit}-1111-4111-8111-111111111111"
        )
    }

    #[test]
    fn intents_cycle_through_the_four_contract_values() {
        assert_eq!(next_intent("inform"), "ask");
        assert_eq!(next_intent("ask"), "answer");
        assert_eq!(next_intent("answer"), "notify");
        assert_eq!(next_intent("notify"), "inform");
        assert_eq!(next_intent("unknown"), "ask");
        assert_eq!(intent_label("ask"), "Ask");
        assert_eq!(subject_label("card"), "Card");
        assert_eq!(subject_label("approval"), "Approval");
    }

    #[test]
    fn parses_threads_and_labels_their_subject_status_and_resolution() {
        let output = json!({
            "threads": [{
                "id": uuid(1),
                "subject_kind": "card",
                "subject_id": uuid(2),
                "position_id": uuid(3),
                "status": "resolved",
                "resolution_kind": "card",
                "resolution_id": uuid(4),
            }],
            "messages": []
        });
        let rows = threads(&output).expect("threads parse");
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].position_id, uuid(3));
        assert_eq!(
            thread_label(&rows[0]),
            "Card 22222222 · resolved · thread 11111111 → Card 44444444"
        );
        assert_eq!(
            subject_route(&rows[0].subject_kind, &rows[0].subject_id),
            Some(format!("/card/{}", uuid(2)))
        );
        assert_eq!(
            subject_route("approval", &uuid(9)),
            Some("/approvals".to_string())
        );
        assert_eq!(subject_route("other", &uuid(9)), None);
    }

    #[test]
    fn a_thread_list_without_threads_is_refused_not_read_as_empty() {
        assert!(threads(&json!({"messages": []})).is_err());
    }

    #[test]
    fn parses_notes_with_seat_or_user_sender_and_labels_them() {
        let output = json!({
            "threads": [],
            "messages": [
                {
                    "id": "n1",
                    "from_position_id": uuid(3),
                    "to_position_id": uuid(3),
                    "intent": "ask",
                    "body": "Can we split the review?",
                    "created_at": "2026-12-24T06:00:00Z"
                },
                {
                    "id": "n2",
                    "sender_id": uuid(5),
                    "body": "Yes, two sessions.",
                    "created_at": ""
                }
            ]
        });
        let rows = notes(&output).expect("notes parse");
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].sender, "Seat 33333333");
        assert_eq!(rows[0].intent, "ask");
        assert_eq!(
            note_label(&rows[0]),
            "Seat 33333333 · ask · Can we split the review?"
        );
        assert_eq!(note_meta(&rows[0]), "2026-12-24T06:00:00Z");
        assert_eq!(rows[1].sender, "User 55555555");
        assert_eq!(rows[1].intent, "inform");
        assert_eq!(note_meta(&rows[1]), "");
    }

    #[test]
    fn a_note_log_without_messages_is_refused_not_read_as_empty() {
        assert!(notes(&json!({"threads": []})).is_err());
    }

    #[test]
    fn body_and_id_validation_refuse_locally_before_any_request() {
        assert_eq!(validate_body("  hello  ").unwrap(), "hello");
        assert_eq!(
            validate_body("   ").unwrap_err(),
            "Write a message before posting."
        );
        assert_eq!(validate_id("card id", &uuid(2)).unwrap(), uuid(2));
        assert_eq!(
            validate_id("card id", "  ").unwrap_err(),
            "Enter the card id."
        );
        assert_eq!(
            validate_id("card id", "not-a-uuid").unwrap_err(),
            "The card id is not a UUID."
        );
    }

    #[test]
    fn request_builders_carry_the_contract_fields() {
        let thread = uuid(1);
        let seat = uuid(3);
        assert_eq!(
            threads_input(),
            json!({"limit": 50, "include_closed": true})
        );
        assert_eq!(
            notes_input(&thread),
            json!({"thread_id": thread, "limit": 100})
        );
        assert_eq!(
            post_input(&thread, &seat, "ask", "hello"),
            json!({
                "thread_id": thread,
                "to_position_id": seat,
                "intent": "ask",
                "body": "hello",
            })
        );
        assert_eq!(
            open_thread_input(&uuid(2), &seat),
            json!({
                "subject_kind": "card",
                "subject_id": uuid(2),
                "position_id": seat,
            })
        );
        assert_eq!(resolve_input(&thread), json!({"id": thread}));
        assert_eq!(opened_thread_id(&json!({"id": thread})).unwrap(), thread);
        assert!(opened_thread_id(&json!({})).is_err());
    }
}
