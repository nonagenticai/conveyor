//! #2377 U3 — `email.send` is a governed Microsoft 365 send: the config ref drives the Graph
//! transport seam, the alignment expectation is enforced and recorded, a suppressed address is
//! refused server-side with no send, and every send writes exactly one usage row.
//!
//! @verify=U3-EMAIL.1 a send uses the M365 sender config, posts Graph sendMail and records
//! SPF/DKIM/DMARC alignment on the sender's domain.
//! @verify=U3-EMAIL.2 a suppressed address is refused server-side before any transport call.
//! @verify=U3-EMAIL.3 one usage_event row (`kind = email_send`) is written per send.
//! @verify=U3-EMAIL.4 a sender whose From domain is not the aligned sending domain is refused.

#[path = "support/mod.rs"]
mod support;

use std::sync::{Arc, Mutex};

use axum::extract::{Request, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::{Router, body::to_bytes};
use conveyor_actions::{ActionError, InvokeOutcome, InvokeRequest, invoke, registry};
use conveyor_auth::Role;
use serde_json::{Value, json};
use uuid::Uuid;

#[derive(Clone, Debug)]
struct Sent {
    path: String,
    auth: String,
    body: Value,
}

type Seen = Arc<Mutex<Vec<Sent>>>;

async fn graph_send(State(seen): State<Seen>, request: Request) -> Response {
    let path = request.uri().path().to_owned();
    let auth = request
        .headers()
        .get("authorization")
        .and_then(|value| value.to_str().ok())
        .unwrap_or_default()
        .to_owned();
    let body = to_bytes(request.into_body(), usize::MAX)
        .await
        .unwrap_or_default();
    let parsed = serde_json::from_slice::<Value>(&body).unwrap_or(Value::Null);
    seen.lock().expect("stub lock").push(Sent {
        path,
        auth,
        body: parsed,
    });
    StatusCode::ACCEPTED.into_response()
}

async fn start_graph_stub() -> (Seen, String) {
    let seen: Seen = Arc::new(Mutex::new(Vec::new()));
    let app = Router::new().fallback(graph_send).with_state(seen.clone());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind the Graph stub");
    let addr = listener.local_addr().expect("stub address");
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    (seen, format!("http://{addr}"))
}

async fn seed_sender(
    pg: &support::Pg,
    seeded: &support::Seeded,
    api_base: &str,
    from_address: &str,
    sending_domain: &str,
) -> Uuid {
    let mut tx = conveyor_store::begin_scoped(&pg.owner, seeded.tenant)
        .await
        .expect("scoped tx");
    let secret = conveyor_store::secret::create_secret_tx(
        &mut tx,
        seeded.tenant,
        "microsoft365.send",
        b"test-m365-token",
        "tenant",
    )
    .await
    .expect("the sender credential secret");
    let sender_id: Uuid = sqlx::query_scalar(
        "INSERT INTO email_sender
             (tenant_id, provider, from_address, from_name, reply_to, sending_domain,
              api_base, credential_secret_id)
         VALUES ($1, 'microsoft365', $2, 'George Dekker', 'reply@nonagentic.ai', $3, $4, $5)
         RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(from_address)
    .bind(sending_domain)
    .bind(api_base)
    .bind(secret.id)
    .fetch_one(&mut *tx)
    .await
    .expect("insert the sender config");
    tx.commit().await.expect("commit the sender config");
    sender_id
}

async fn call(
    pg: &support::Pg,
    seeded: &support::Seeded,
    input: Value,
) -> Result<InvokeOutcome, ActionError> {
    invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        InvokeRequest {
            credential_alias: None,
            action: "email.send".to_owned(),
            input,
            precondition: None,
            idempotency_key: None,
            approval_id: None,
            actor_id: seeded.user_id,
            actor_kind: "user".to_owned(),
            role: Role::Admin,
            policy: Default::default(),
            authority: conveyor_actions::Authority::Role,
            request_id: Some("rid-email-send".to_owned()),
            trace_id: None,
            depth: 0,
            app_key: "conveyor-test".to_owned(),
            usage: None,
        },
    )
    .await
}

/// @verify=U3-EMAIL.1
/// @verify=U3-EMAIL.3
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_send_uses_m365_posts_graph_records_alignment_and_writes_one_usage_row() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let (seen, base) = start_graph_stub().await;
    seed_sender(&pg, &seeded, &base, "george@nonagentic.ai", "nonagentic.ai").await;

    let first = call(
        &pg,
        &seeded,
        json!({
            "to": "Ada@Example.com ",
            "subject": "Your book is ready",
            "body": "Welcome to the book.",
        }),
    )
    .await
    .unwrap_or_else(|error| panic!("email.send refused: {} — {}", error.code, error.detail));
    assert_eq!(first.status, 201, "{}", first.body);
    let output = &first.body["output"];
    assert_eq!(output["from"], json!("george@nonagentic.ai"));
    assert_eq!(output["to"], json!("ada@example.com"));
    assert_eq!(output["provider"], json!("microsoft365"));
    assert_eq!(output["alignment"]["spf_domain"], json!("nonagentic.ai"));
    assert_eq!(output["alignment"]["dkim_domain"], json!("nonagentic.ai"));
    assert_eq!(output["alignment"]["dmarc_domain"], json!("nonagentic.ai"));
    let expectation = output["alignment"]["expectation"]
        .as_str()
        .expect("alignment expectation");
    assert!(expectation.contains("SPF"), "{expectation}");
    assert!(expectation.contains("DKIM"), "{expectation}");
    assert!(expectation.contains("DMARC"), "{expectation}");
    let first_id = output["id"].as_str().expect("email_send id").to_owned();

    // The transport seam's recorded Graph call.
    {
        let calls = seen.lock().expect("stub lock").clone();
        assert_eq!(calls.len(), 1, "one sendMail call");
        let sent = &calls[0];
        assert_eq!(sent.path, "/users/george@nonagentic.ai/sendMail");
        assert_eq!(sent.auth, "Bearer test-m365-token");
        assert_eq!(sent.body["message"]["subject"], json!("Your book is ready"));
        assert_eq!(sent.body["message"]["body"]["contentType"], json!("Text"));
        assert_eq!(
            sent.body["message"]["body"]["content"],
            json!("Welcome to the book.")
        );
        assert_eq!(
            sent.body["message"]["toRecipients"][0]["emailAddress"]["address"],
            json!("ada@example.com")
        );
        assert_eq!(
            sent.body["message"]["from"]["emailAddress"]["address"],
            json!("george@nonagentic.ai")
        );
    }

    // One email_send row, its alignment recorded, and exactly one usage row for it.
    let rows: Vec<(Uuid, String, Value)> =
        sqlx::query_as("SELECT id, to_address, alignment FROM email_send WHERE tenant_id = $1")
            .bind(seeded.tenant_id)
            .fetch_all(&pg.super_pool)
            .await
            .expect("read email_send rows");
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].0.to_string(), first_id);
    assert_eq!(rows[0].1, "ada@example.com");
    assert_eq!(rows[0].2["dmarc_domain"], json!("nonagentic.ai"));
    let usage: Vec<(String, String, i32)> = sqlx::query_as(
        "SELECT kind, subject, quantity FROM usage_event WHERE tenant_id = $1 ORDER BY subject",
    )
    .bind(seeded.tenant_id)
    .fetch_all(&pg.super_pool)
    .await
    .expect("read usage rows");
    assert_eq!(
        usage,
        vec![("email_send".to_owned(), first_id.clone(), 1)],
        "one usage row per send"
    );

    // A second send adds its own send row and its own usage row, never updating the first.
    let second = call(
        &pg,
        &seeded,
        json!({
            "to": "bob@example.com",
            "subject": "Second",
            "body": "Another message",
        }),
    )
    .await
    .expect("second email.send");
    assert_eq!(second.status, 201, "{}", second.body);
    let second_id = second.body["output"]["id"]
        .as_str()
        .expect("second id")
        .to_owned();
    let usage: Vec<(String, String, i32)> = sqlx::query_as(
        "SELECT kind, subject, quantity FROM usage_event WHERE tenant_id = $1 ORDER BY subject",
    )
    .bind(seeded.tenant_id)
    .fetch_all(&pg.super_pool)
    .await
    .expect("read usage rows after second send");
    assert_eq!(usage.len(), 2, "one usage row per send: {usage:?}");
    assert!(
        usage
            .iter()
            .all(|(kind, _, quantity)| kind == "email_send" && *quantity == 1)
    );
    let subjects: Vec<&str> = usage
        .iter()
        .map(|(_, subject, _)| subject.as_str())
        .collect();
    assert!(subjects.contains(&first_id.as_str()));
    assert!(subjects.contains(&second_id.as_str()));
    assert_eq!(seen.lock().expect("stub lock").len(), 2);
}

/// @verify=U3-EMAIL.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_suppressed_address_is_refused_server_side_before_any_send() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let (seen, base) = start_graph_stub().await;
    seed_sender(&pg, &seeded, &base, "george@nonagentic.ai", "nonagentic.ai").await;
    sqlx::query(
        "INSERT INTO email_suppression (tenant_id, address, reason)
         VALUES ($1, 'ada@example.com', 'unsubscribed')",
    )
    .bind(seeded.tenant_id)
    .execute(&pg.super_pool)
    .await
    .expect("insert the suppression");

    let error = call(
        &pg,
        &seeded,
        json!({
            "to": "ADA@Example.com",
            "subject": "Should not send",
            "body": "This message must not leave.",
        }),
    )
    .await
    .expect_err("a suppressed address is refused");
    assert_eq!(error.status, 422);
    assert_eq!(error.code, "recipient_suppressed");
    assert!(
        seen.lock().expect("stub lock").is_empty(),
        "no transport call for a suppressed address"
    );
    let sends: i64 =
        sqlx::query_scalar("SELECT count(*)::bigint FROM email_send WHERE tenant_id = $1")
            .bind(seeded.tenant_id)
            .fetch_one(&pg.super_pool)
            .await
            .expect("count sends");
    assert_eq!(sends, 0, "no send row for a suppressed address");
    let usage: i64 =
        sqlx::query_scalar("SELECT count(*)::bigint FROM usage_event WHERE tenant_id = $1")
            .bind(seeded.tenant_id)
            .fetch_one(&pg.super_pool)
            .await
            .expect("count usage");
    assert_eq!(usage, 0, "no usage row for a suppressed address");
}

/// @verify=U3-EMAIL.4
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_sender_off_its_aligned_domain_is_refused() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let (seen, base) = start_graph_stub().await;
    seed_sender(
        &pg,
        &seeded,
        &base,
        "someone@other.example",
        "nonagentic.ai",
    )
    .await;

    let error = call(
        &pg,
        &seeded,
        json!({
            "to": "ada@example.com",
            "subject": "Misaligned",
            "body": "The From domain is not the aligned sending domain.",
        }),
    )
    .await
    .expect_err("a misaligned sender is refused");
    assert_eq!(error.status, 422);
    assert_eq!(error.code, "sender_domain_misaligned");
    assert!(seen.lock().expect("stub lock").is_empty());
    let sends: i64 =
        sqlx::query_scalar("SELECT count(*)::bigint FROM email_send WHERE tenant_id = $1")
            .bind(seeded.tenant_id)
            .fetch_one(&pg.super_pool)
            .await
            .expect("count sends");
    assert_eq!(sends, 0);
}
