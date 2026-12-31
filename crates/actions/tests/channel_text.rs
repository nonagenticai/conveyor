//! #4725 — a question longer than a channel takes still reaches its approver.
//!
//! Telegram refuses a text over 4096 characters, and a refused message is one the approver never
//! sees. The adapter shortens the text it sends, says so where it cannot be missed, and keeps the
//! line that explains how to answer; the recorded message and the other channels keep the full
//! text.

use std::sync::{Arc, Mutex};

use axum::extract::State;
use axum::http::StatusCode;
use axum::{Json, Router, routing::post};
use conveyor_actions::channel::connectors::{self, SendOutcome, SendRequest};
use conveyor_store::interaction::{PendingApproval, interaction_text};
use serde_json::{Value, json};
use uuid::Uuid;

/// The Bot API's limit, counted here in UTF-16 code units: never fewer than the characters.
const TELEGRAM_LIMIT: usize = 4096;

type Seen = Arc<Mutex<Vec<String>>>;

fn units(text: &str) -> usize {
    text.encode_utf16().count()
}

async fn receive(
    State((seen, limit)): State<(Seen, usize)>,
    Json(body): Json<Value>,
) -> (StatusCode, Json<Value>) {
    let text = body["text"].as_str().unwrap_or_default().to_owned();
    if units(&text) > limit {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({"ok": false, "description": "Bad Request: message is too long"})),
        );
    }
    seen.lock().expect("stub lock").push(text);
    (StatusCode::OK, Json(json!({"ok": true})))
}

/// Send `text` through the connector to a stub that refuses more than `limit`; the outcome and
/// the texts it accepted.
async fn send(kind: &str, limit: usize, text: &str) -> (SendOutcome, Vec<String>) {
    let seen: Seen = Arc::new(Mutex::new(Vec::new()));
    let app = Router::new()
        .route("/", post(receive))
        .route("/{bot}/sendMessage", post(receive))
        .with_state((seen.clone(), limit));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind the stub");
    let base = format!("http://{}", listener.local_addr().expect("stub address"));
    let task = tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    let config = match kind {
        "telegram" => json!({
            "chat_id": "42",
            "bot_token_secret": "token",
            "incoming_secret": "incoming",
            "api_base": base,
        }),
        _ => json!({"endpoint_url": format!("{base}/"), "incoming_secret": "incoming"}),
    };
    let connector = connectors::find(kind).expect("the connector");
    let outcome = (connector.send)(SendRequest {
        config,
        secrets: [("token".to_owned(), "bot-token".to_owned())].into(),
        text: text.to_owned(),
    })
    .await;
    task.abort();
    let texts = seen.lock().expect("stub lock").clone();
    (outcome, texts)
}

/// A change gate over `count` ids, as its approver is asked.
fn change_question(count: usize, requires_answer: bool) -> String {
    let mut description = "Approve change 1. The approval covers these ids:".to_owned();
    for index in 0..count {
        description.push_str(&format!(
            "\n- {}: deliverable \"第{index}段階 👩‍🚀 deliverable\"",
            Uuid::now_v7()
        ));
    }
    interaction_text(&PendingApproval {
        id: Uuid::now_v7(),
        gate: "change".to_owned(),
        kind: "pm".to_owned(),
        eval_id: None,
        card_id: None,
        requested_by: None,
        description: Some(description),
        proposed_answer: None,
        requires_answer,
    })
}

#[tokio::test]
async fn a_long_change_gate_reaches_telegram_and_says_how_many_ids_it_leaves_out() {
    const COUNT: usize = 120;
    for requires_answer in [false, true] {
        let full = change_question(COUNT, requires_answer);
        assert!(units(&full) > TELEGRAM_LIMIT);
        let (outcome, sent) = send("telegram", TELEGRAM_LIMIT, &full).await;
        assert!(outcome.ok, "the approver is asked: {outcome:?}");
        let sent = sent.first().expect("one message");

        let full_lines: Vec<&str> = full.lines().collect();
        let lines: Vec<&str> = sent.lines().collect();
        assert_eq!(lines.first(), full_lines.first(), "it names the approval");
        assert_eq!(
            lines.last(),
            full_lines.last(),
            "it says how to answer, unchanged"
        );
        let shown: Vec<&str> = lines
            .iter()
            .copied()
            .filter(|line| line.starts_with("- "))
            .collect();
        assert!(!shown.is_empty() && shown.len() < COUNT, "{sent}");
        assert_eq!(
            shown,
            full_lines[2..2 + shown.len()],
            "the ids shown are whole lines, in their order"
        );
        let notice = format!(
            "INCOMPLETE MESSAGE: {} of {COUNT} ids are not shown here. Read the full list in \
             the app before you decide.",
            COUNT - shown.len()
        );
        assert_eq!(lines[1], notice, "it says so before the ids: {sent}");
        assert_eq!(
            lines[lines.len() - 2],
            notice,
            "and again directly before the answer line: {sent}"
        );
    }
}

/// One emoji may be many UTF-16 units and several characters; none is cut in two.
#[tokio::test]
async fn telegram_text_is_counted_in_utf16_units_and_never_cut_inside_a_character() {
    let family = "👨‍👩‍👧";
    let text = vec![family; 600].join(" ");
    assert!(text.chars().count() < TELEGRAM_LIMIT && units(&text) > TELEGRAM_LIMIT);
    let (outcome, sent) = send("telegram", TELEGRAM_LIMIT, &text).await;
    assert!(outcome.ok, "{outcome:?}");
    let sent = sent.first().expect("one message");
    assert!(
        sent.starts_with(
            "INCOMPLETE MESSAGE: part of the text is not shown here. Read the full text in the \
             app."
        ),
        "{sent}"
    );
    let shown: Vec<&str> = sent
        .lines()
        .find(|line| line.starts_with(family))
        .expect("the start of the text")
        .split(' ')
        .collect();
    assert!(shown.len() > 300, "most of what fits is shown: {sent}");
    assert_eq!(shown.last(), Some(&"…"));
    assert!(
        shown[..shown.len() - 1].iter().all(|word| *word == family),
        "every emoji is whole: {sent}"
    );
}

#[tokio::test]
async fn a_text_that_fits_telegram_is_sent_as_it_is() {
    for text in ["🚀".repeat(TELEGRAM_LIMIT / 2), change_question(3, false)] {
        let (outcome, sent) = send("telegram", TELEGRAM_LIMIT, &text).await;
        assert!(outcome.ok, "{outcome:?}");
        assert_eq!(sent, [text]);
    }
}

#[tokio::test]
async fn a_webhook_receives_the_full_text() {
    let full = change_question(120, false);
    let (outcome, sent) = send("webhook", usize::MAX, &full).await;
    assert!(outcome.ok, "{outcome:?}");
    assert_eq!(sent, [full]);
}
