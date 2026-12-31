//! #4725 — a question longer than a channel takes still reaches its approver in full.
//!
//! Telegram refuses a text over 4096 characters, and a refused message is one the approver never
//! sees. A longer text goes out as several messages, in order. The line that says how to decide is
//! the end of the text, so a delivery that stops halfway has not offered a decision yet.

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

/// What the stub does with the requests it gets, counted from zero.
struct Stub {
    limit: usize,
    /// The requests it refuses, each with its status.
    refusals: Vec<(usize, u16)>,
    requests: usize,
    /// The texts it accepted, in order.
    seen: Vec<String>,
}

fn units(text: &str) -> usize {
    text.encode_utf16().count()
}

async fn receive(
    State(stub): State<Arc<Mutex<Stub>>>,
    Json(body): Json<Value>,
) -> (StatusCode, Json<Value>) {
    let mut stub = stub.lock().expect("stub lock");
    let request = stub.requests;
    stub.requests += 1;
    if let Some((_, status)) = stub.refusals.iter().find(|(index, _)| *index == request) {
        return (
            StatusCode::from_u16(*status).expect("a status"),
            Json(json!({"ok": false, "description": "refused by the stub"})),
        );
    }
    let text = body["text"].as_str().unwrap_or_default().to_owned();
    if units(&text) > stub.limit {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({"ok": false, "description": "Bad Request: message is too long"})),
        );
    }
    stub.seen.push(text);
    (StatusCode::OK, Json(json!({"ok": true})))
}

/// Send `text` through the connector to a stub that refuses more than `limit`; the outcome and
/// the texts it accepted.
async fn send(kind: &str, limit: usize, text: &str) -> (SendOutcome, Vec<String>) {
    send_refusing(kind, limit, text, Vec::new()).await
}

/// [`send`] to a stub that also refuses the numbered requests.
async fn send_refusing(
    kind: &str,
    limit: usize,
    text: &str,
    refusals: Vec<(usize, u16)>,
) -> (SendOutcome, Vec<String>) {
    let stub = Arc::new(Mutex::new(Stub {
        limit,
        refusals,
        requests: 0,
        seen: Vec::new(),
    }));
    let app = Router::new()
        .route("/", post(receive))
        .route("/{bot}/sendMessage", post(receive))
        .with_state(stub.clone());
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
    let texts = stub.lock().expect("stub lock").seen.clone();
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

/// Every message fits, and together they are the text: nothing lost, added or out of order.
fn assert_complete(sent: &[String], full: &str) {
    assert!(
        sent.len() > 1,
        "a long text takes several messages: {sent:?}"
    );
    for message in sent {
        assert!(units(message) <= TELEGRAM_LIMIT, "{}", units(message));
        assert!(!message.contains("INCOMPLETE"), "{message}");
    }
    assert!(
        sent.concat() == full,
        "the messages are the whole text: {sent:?}"
    );
}

/// Whether the text shows a command that decides the question.
fn offers_a_decision(received: &str, question: &str) -> bool {
    let id = question.split(' ').nth(1).expect("the approval's id");
    ["approve", "reject", "answer"]
        .iter()
        .any(|word| received.contains(&format!("{word} {id}")))
}

#[tokio::test]
async fn a_long_change_gate_reaches_telegram_complete_over_several_messages() {
    for requires_answer in [false, true] {
        let full = change_question(120, requires_answer);
        assert!(units(&full) > 2 * TELEGRAM_LIMIT);
        let (outcome, sent) = send("telegram", TELEGRAM_LIMIT, &full).await;
        assert!(outcome.ok, "the approver is asked: {outcome:?}");
        assert_complete(&sent, &full);
    }
}

/// A send may stop after any message. What arrived is the start of the text, and it shows a way
/// to decide only under the complete question. The sizes put the last break inside the question
/// and inside the line that says how to decide.
#[tokio::test]
async fn a_send_that_stops_halfway_offers_no_decision_under_a_partial_question() {
    for requires_answer in [false, true] {
        for count in (48..=56).chain([120]) {
            let full = change_question(count, requires_answer);
            let (question, answer_line) = full.rsplit_once('\n').expect("the answer line");
            assert!(offers_a_decision(answer_line, question));
            assert!(!offers_a_decision(question, question));
            let mut stop = 0;
            loop {
                let (outcome, sent) =
                    send_refusing("telegram", TELEGRAM_LIMIT, &full, vec![(stop, 400)]).await;
                let received = sent.concat();
                assert!(
                    !offers_a_decision(&received, question) || received.starts_with(question),
                    "{count} ids: a way to decide stands under a partial question: {received}"
                );
                assert!(
                    full.starts_with(&received),
                    "{count} ids: what arrived is the start of the text: {received}"
                );
                if outcome.ok {
                    assert!(received == full, "a send that succeeds is complete");
                    break;
                }
                assert_eq!(sent.len(), stop, "nothing is sent after a refused message");
                stop += 1;
            }
        }
    }
}

/// A message that Telegram fails to take once is sent again before the next one.
#[tokio::test]
async fn a_message_refused_once_is_neither_lost_nor_overtaken() {
    let full = change_question(120, false);
    let (outcome, sent) = send_refusing("telegram", TELEGRAM_LIMIT, &full, vec![(1, 500)]).await;
    assert!(outcome.ok, "{outcome:?}");
    assert_complete(&sent, &full);
}

/// One emoji may be many UTF-16 units and several characters. A break falls at a blank where there
/// is one, and never inside a character where there is none.
#[tokio::test]
async fn telegram_text_is_counted_in_utf16_units_and_never_cut_inside_a_character() {
    let family = "👨‍👩‍👧";
    let text = vec![family; 600].join(" ");
    assert!(text.chars().count() < TELEGRAM_LIMIT && units(&text) > TELEGRAM_LIMIT);
    let (outcome, sent) = send("telegram", TELEGRAM_LIMIT, &text).await;
    assert!(outcome.ok, "{outcome:?}");
    assert_complete(&sent, &text);
    assert!(
        sent.iter()
            .flat_map(|message| message.split_whitespace())
            .all(|word| word == family),
        "every emoji is whole: {sent:?}"
    );

    // The odd first unit puts the limit inside a surrogate pair.
    let unbroken = format!("a{}", "🚀".repeat(TELEGRAM_LIMIT));
    let (outcome, sent) = send("telegram", TELEGRAM_LIMIT, &unbroken).await;
    assert!(outcome.ok, "{outcome:?}");
    assert_complete(&sent, &unbroken);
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
