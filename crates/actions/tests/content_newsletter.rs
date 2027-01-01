//! CONTENT WP4 (conveyor#2944) — newsletter issue spec, preview/QA and the approval-gated send.
//!
//! `@verify=contentwp4.8` `issue_preview_and_qa`: a newsletter brief and `site.page_spec/2` with
//! `channel: newsletter` naming subject, recipients/audience rule, plain-text and optional HTML
//! body, consent policy and caveats render through the preview path and record a
//! `content.qa_report/1` for the issue version; the issue spec refuses a missing subject,
//! recipient rule, consent policy or plain-text body.
//! `@verify=contentwp4.9` `approval_gated_send_no_transport`: a send without a current distinct
//! approval or with self-approval is refused with zero sends; a suppressed recipient is refused
//! server-side by `email_suppression` with zero network calls; an approved send calls the existing
//! single-recipient `email.send` once per recipient, writing one `email_send` and one
//! `usage_event` per send with no new transport and no bulk or automatic send path.
//!
//! Run with `conveyor-actions --test content_newsletter`.

use crate::support;

use std::sync::{Arc, Mutex};

use axum::Router;
use axum::body::to_bytes;
use axum::extract::Request;
use axum::response::{IntoResponse, Response};
use conveyor_store as store;
use serde_json::{Value, json};
use uuid::Uuid;

const TOKEN: &str = "dev:alice";
const REVIEWER: &str = "dev:reviewer";

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

// ── the Microsoft 365 Graph stub ──────────────────────────────────────────────────────────

#[derive(Clone, Debug)]
struct Sent {
    path: String,
    auth: String,
    body: Value,
}

type Seen = Arc<Mutex<Vec<Sent>>>;

async fn graph_send(
    axum::extract::State(seen): axum::extract::State<Seen>,
    request: Request,
) -> Response {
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
    axum::http::StatusCode::ACCEPTED.into_response()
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

async fn seed_sender(pg: &support::Pg, seeded: &support::Seeded, api_base: &str) {
    let mut tx = store::begin_scoped(&pg.owner, seeded.tenant)
        .await
        .expect("scoped tx");
    let secret = store::secret::create_secret_tx(
        &mut tx,
        seeded.tenant,
        "microsoft365.send",
        b"test-m365-token",
        "tenant",
    )
    .await
    .expect("the sender credential secret");
    sqlx::query(
        "INSERT INTO email_sender
             (tenant_id, provider, from_address, from_name, reply_to, sending_domain,
              api_base, credential_secret_id)
         VALUES ($1, 'microsoft365', 'george@nonagentic.ai', 'George Dekker',
                 'reply@nonagentic.ai', 'nonagentic.ai', $2, $3)",
    )
    .bind(seeded.tenant_id)
    .bind(api_base)
    .bind(secret.id)
    .execute(&mut *tx)
    .await
    .expect("insert the sender config");
    tx.commit().await.expect("commit the sender config");
}

/// Record a positive server-side consent record for `address` using the existing lead flow.
async fn seed_server_consent(pg: &support::Pg, running: &support::Running, address: &str) {
    let (status, captured) = running
        .invoke(
            "lead.capture",
            TOKEN,
            json!({
                "address": address,
                "source": "newsletter-test",
                "consent_to_contact": true
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "lead.capture {address}: {captured}");
    let card_id = crate::lead_capture::lead_card(pg, &captured).await;
    let (status, qualified) = running
        .invoke(
            "lead.qualify",
            TOKEN,
            json!({
                "card_id": card_id,
                "criteria": [{
                    "key": "consent",
                    "weight": 100,
                    "passed": true,
                    "evidence": "recorded opt-in"
                }],
                "threshold": 50
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "lead.qualify {address}: {qualified}");
}

async fn compose(running: &support::Running, title: &str, body: &str, meta: Value) -> String {
    let (status, response) = running
        .invoke(
            "documents.compose",
            TOKEN,
            json!({"title": title, "body": body, "meta": meta}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "documents.compose {title}: {response}");
    output(&response)["id"]
        .as_str()
        .expect("composed id")
        .to_owned()
}

fn issue_meta(brief_id: &str, issue: Value) -> Value {
    json!({
        "page_spec": {
            "schema": "site.page_spec/2",
            "domain": "merqi.nl",
            "channel": "newsletter",
            "locale": "en-GB",
            "i18n": "en_only",
            "brief": {"document_id": brief_id, "summary": "December newsletter issue"},
            "target": {
                "repository_id": "repo-1",
                "adapter": "newsletter_issue",
                "base": "main",
                "issue_id": "2026-12",
                "route": "/newsletter/2026-12"
            },
            "blocks": [{"id": "body", "kind": "prose", "body": "The December issue."}],
            "assets": [],
            "links": []
        },
        "newsletter_issue": issue
    })
}

fn issue_draft() -> Value {
    json!({
        "schema": "content.newsletter_issue/1",
        "subject": "December content update",
        "recipients": ["alice@example.com", "bob@example.com"],
        "plain_text": "Hello, this is the December content update.",
        "html_body": "<p>Hello, this is the December content update.</p>",
        "consent_policy": "explicit_opt_in",
        "caveats": ["Unsubscribe at any time."]
    })
}

async fn compose_brief(running: &support::Running) -> String {
    compose(
        running,
        "Newsletter brief",
        "# Newsletter brief\n",
        json!({"content_brief": {
            "schema": "content.content_brief/1",
            "channel": "newsletter",
            "audience": "Tenant content owners",
            "goals": ["Send the December newsletter issue"],
            "claims": ["Checked content is delivered behind approval"],
            "caveats": ["Unsubscribe at any time."],
            "i18n": "en_only",
            "target": {
                "repository_id": "repo-1",
                "adapter": "newsletter_issue",
                "base": "main",
                "issue_id": "2026-12",
                "route": "/newsletter/2026-12"
            }
        }}),
    )
    .await
}

async fn compose_issue(running: &support::Running) -> String {
    let brief_id = compose_brief(running).await;
    compose(
        running,
        "December newsletter issue",
        "# December newsletter\n",
        issue_meta(&brief_id, issue_draft()),
    )
    .await
}

async fn request_and_approve(running: &support::Running, gate: &str, target: &str) -> Uuid {
    let (status, gate_body) = running
        .invoke(
            "approvals.request",
            TOKEN,
            json!({
                "gate": gate,
                "kind": "gate",
                "description": "Review the newsletter issue",
                "target": target,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "approvals.request {gate}: {gate_body}");
    let id = Uuid::parse_str(output(&gate_body)["id"].as_str().expect("gate id")).expect("uuid");
    let (status, decided) = running
        .invoke(
            "approvals.decide",
            REVIEWER,
            json!({"approval_id": id, "decision": "approve"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "approvals.decide {gate}: {decided}");
    id
}

// @verify=contentwp4.8
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn issue_preview_and_qa() {
    let pg = support::Pg::fresh().await;
    let _seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;
    let issue_id = compose_issue(&running).await;

    let (status, previewed) = running
        .invoke(
            "content.newsletter_preview",
            TOKEN,
            json!({"document_id": issue_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "content.newsletter_preview: {previewed}");
    let out = output(&previewed);
    assert_eq!(out["status"], json!("pass"));
    assert_eq!(out["qa_report_schema"], json!("content.qa_report/1"));
    assert_eq!(out["issue_version"], json!(1));
    assert_eq!(out["issue_document_id"], json!(issue_id));
    let plan_sha = out["issue_plan_sha"].as_str().expect("issue plan sha");
    assert_eq!(plan_sha.len(), 64);
    assert_eq!(
        out["preview_text"],
        json!("Hello, this is the December content update.")
    );
    assert_eq!(
        out["preview_html"],
        json!("<p>Hello, this is the December content update.</p>")
    );
    let checks = out["checks"].as_array().expect("checks");
    assert_eq!(checks.len(), 5);
    assert!(checks.iter().all(|check| check["ok"] == json!(true)));

    let qa_id = out["qa_report_document_id"].as_str().expect("qa report id");
    let (status, qa_doc) = running
        .invoke(
            "documents.get",
            TOKEN,
            json!({"id": qa_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "documents.get QA: {qa_doc}");
    let qa = &output(&qa_doc)["meta"]["qa_report"];
    assert_eq!(qa["schema"], json!("content.qa_report/1"));
    assert_eq!(qa["status"], json!("pass"));
    assert_eq!(qa["page_plan_sha"], json!(plan_sha));
    assert_eq!(qa["issue_version"], json!(1));
    assert_eq!(qa["issue_document_id"], json!(issue_id));
    assert_eq!(qa["profile"]["runner"], json!("content.newsletter_preview"));
    assert_eq!(
        qa["profile"]["render_path"],
        json!("content.newsletter_preview")
    );
    assert_eq!(qa["caveats"], json!(["Unsubscribe at any time."]));

    // A repeat is idempotent: same QA report document, created false.
    let (status, repeat) = running
        .invoke(
            "content.newsletter_preview",
            TOKEN,
            json!({"document_id": issue_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "repeat preview: {repeat}");
    assert_eq!(output(&repeat)["created"], json!(false));
    assert_eq!(output(&repeat)["qa_report_document_id"], json!(qa_id));

    // The issue spec refuses a missing subject, recipient rule, consent policy or plain-text body.
    let brief_id = compose_brief(&running).await;
    for (missing, field) in [
        ("subject", "newsletter_issue.subject"),
        ("recipients", "newsletter_issue.recipients"),
        ("consent_policy", "newsletter_issue.consent_policy"),
        ("plain_text", "newsletter_issue.plain_text"),
    ] {
        let mut issue = issue_draft();
        let map = issue.as_object_mut().expect("issue object");
        map.remove(missing);
        if missing == "recipients" {
            map.remove("audience_rule");
        }
        // The issue document is validated server-side on compose; an invalid issue never lands.
        let (status, refused) = running
            .invoke(
                "documents.compose",
                TOKEN,
                json!({
                    "title": "Invalid newsletter issue",
                    "body": "# Invalid\n",
                    "meta": issue_meta(&brief_id, issue),
                }),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(status, 422, "missing {missing} must be refused: {refused}");
        let errors = refused["errors"].as_array().expect("error array");
        assert!(
            errors.iter().any(|error| error["field"] == json!(field)),
            "missing {missing} must name {field}: {refused}"
        );
    }
    // An unsafe HTML body (whitespace-packed event handler) fails the preview QA check.
    let mut unsafe_issue = issue_draft();
    unsafe_issue["html_body"] = json!("<img src=x onerror = \"alert(1)\">");
    let unsafe_id = compose(
        &running,
        "Unsafe HTML newsletter issue",
        "# Unsafe\n",
        issue_meta(&brief_id, unsafe_issue),
    )
    .await;
    let (status, refused) = running
        .invoke(
            "content.newsletter_preview",
            TOKEN,
            json!({"document_id": unsafe_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "unsafe HTML preview refused: {refused}");
    assert_eq!(refused["type"], json!("newsletter_preview_failed"));

    assert!(
        conveyor_actions::registry::registry()
            .get("content.newsletter_preview")
            .is_some()
    );
    running.shutdown().await;
}

// @verify=contentwp4.9
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn approval_gated_send_no_transport() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let (seen, graph_base) = start_graph_stub().await;
    seed_sender(&pg, &seeded, &graph_base).await;
    let running = support::Running::start(&pg).await;
    let issue_id = compose_issue(&running).await;
    let (status, previewed) = running
        .invoke(
            "content.newsletter_preview",
            TOKEN,
            json!({"document_id": issue_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "preview: {previewed}");
    let qa_id = output(&previewed)["qa_report_document_id"]
        .as_str()
        .expect("qa id")
        .to_owned();
    let plan_sha = output(&previewed)["issue_plan_sha"]
        .as_str()
        .expect("issue plan sha");
    let recipient_set = json!({
        "recipients": ["alice@example.com", "bob@example.com"],
        "approved": true
    });
    let send_input = json!({
        "issue_document_id": issue_id,
        "qa_report_document_id": qa_id,
        "recipient_set": recipient_set,
    });
    let target = conveyor_actions::content::newsletter::newsletter_send_target(
        Uuid::parse_str(&issue_id).expect("issue uuid"),
        plan_sha,
        &["alice@example.com".to_owned(), "bob@example.com".to_owned()],
        None,
    );

    // A caller-supplied consent_granted boolean is never consent: with no stored server-side
    // consent records the send fails closed before any network call or row.
    let mut claimed_consent = send_input.clone();
    claimed_consent["consent_granted"] = json!(true);
    let (status, refused) = running
        .invoke(
            "content.newsletter_send",
            TOKEN,
            claimed_consent,
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "caller consent alone refused: {refused}");
    assert_eq!(refused["type"], json!("consent_required"));
    assert!(seen.lock().expect("seen").is_empty());
    assert_eq!(
        sqlx::query_scalar::<_, i64>(
            "SELECT count(*)::bigint FROM email_send WHERE tenant_id = $1"
        )
        .bind(seeded.tenant_id)
        .fetch_one(&pg.super_pool)
        .await
        .expect("count sends"),
        0
    );

    // Consent is enforced per recipient: with only alice's stored consent, bob is refused.
    seed_server_consent(&pg, &running, "alice@example.com").await;
    let (status, refused) = running
        .invoke(
            "content.newsletter_send",
            TOKEN,
            send_input.clone(),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "unconsented bob refused: {refused}");
    assert_eq!(refused["type"], json!("consent_required"));
    assert!(seen.lock().expect("seen").is_empty());

    // With positive stored consent for both recipients, the unapproved refusal is the gate.
    seed_server_consent(&pg, &running, "bob@example.com").await;

    // No approval: refused with zero sends and zero network calls.
    let (status, refused) = running
        .invoke(
            "content.newsletter_send",
            TOKEN,
            send_input.clone(),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "unapproved send refused: {refused}");
    assert_eq!(refused["type"], json!("newsletter_not_approved"));
    assert!(seen.lock().expect("seen").is_empty());
    assert_eq!(
        sqlx::query_scalar::<_, i64>(
            "SELECT count(*)::bigint FROM email_send WHERE tenant_id = $1"
        )
        .bind(seeded.tenant_id)
        .fetch_one(&pg.super_pool)
        .await
        .expect("count sends"),
        0
    );

    // Self-approval is refused with zero sends.
    let (status, gate) = running
        .invoke(
            "approvals.request",
            TOKEN,
            json!({
                "gate": "content.newsletter_send",
                "kind": "gate",
                "description": "Self-approval fixture",
                "target": target,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "approvals.request: {gate}");
    let self_gate = Uuid::parse_str(output(&gate)["id"].as_str().expect("gate id")).expect("uuid");
    let (status, refused) = running
        .invoke(
            "approvals.decide",
            TOKEN,
            json!({"approval_id": self_gate, "decision": "approve"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(
        status, 409,
        "requester cannot decide its own gate: {refused}"
    );
    {
        let mut tx = store::begin_scoped(&pg.runtime, seeded.tenant)
            .await
            .expect("scoped tx");
        sqlx::query("UPDATE approval SET status = 'approved' WHERE id = $1")
            .bind(self_gate)
            .execute(&mut *tx)
            .await
            .expect("mark self-approved");
        sqlx::query(
            "INSERT INTO approval_decision (tenant_id, approval_id, approver_id, decision, decided_by_kind)
             VALUES ($1, $2, $3, 'approve', 'human')",
        )
        .bind(seeded.tenant_id)
        .bind(self_gate)
        .bind(seeded.user_id)
        .execute(&mut *tx)
        .await
        .expect("insert self decision");
        tx.commit().await.expect("commit self approval");
    }
    let mut input = send_input.clone();
    input["approval_id"] = json!(self_gate);
    let (status, refused) = running
        .invoke("content.newsletter_send", TOKEN, input, None, None, None)
        .await;
    assert_eq!(status, 409, "self-approved send refused: {refused}");
    assert_eq!(refused["type"], json!("self_approved"));
    assert!(seen.lock().expect("seen").is_empty());
    assert_eq!(
        sqlx::query_scalar::<_, i64>(
            "SELECT count(*)::bigint FROM email_send WHERE tenant_id = $1"
        )
        .bind(seeded.tenant_id)
        .fetch_one(&pg.super_pool)
        .await
        .expect("count sends"),
        0
    );

    // A distinct reviewer approves the issue version.
    let approval_id = request_and_approve(&running, "content.newsletter_send", &target).await;
    let mut input = send_input.clone();
    input["approval_id"] = json!(approval_id);

    // A suppressed recipient is refused server-side by email_suppression with zero network calls.
    sqlx::query(
        "INSERT INTO email_suppression (tenant_id, address, reason)
         VALUES ($1, 'bob@example.com', 'unsubscribed')",
    )
    .bind(seeded.tenant_id)
    .execute(&pg.super_pool)
    .await
    .expect("insert suppression");
    let (status, refused) = running
        .invoke(
            "content.newsletter_send",
            TOKEN,
            input.clone(),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "suppressed recipient refused: {refused}");
    assert_eq!(refused["type"], json!("recipient_suppressed"));
    assert!(
        seen.lock().expect("seen").is_empty(),
        "no network call for a suppressed recipient"
    );
    assert_eq!(
        sqlx::query_scalar::<_, i64>(
            "SELECT count(*)::bigint FROM email_send WHERE tenant_id = $1"
        )
        .bind(seeded.tenant_id)
        .fetch_one(&pg.super_pool)
        .await
        .expect("count sends"),
        0
    );
    assert_eq!(
        sqlx::query_scalar::<_, i64>(
            "SELECT count(*)::bigint FROM usage_event WHERE tenant_id = $1 AND kind = 'email_send'"
        )
        .bind(seeded.tenant_id)
        .fetch_one(&pg.super_pool)
        .await
        .expect("count usage"),
        0
    );

    sqlx::query(
        "DELETE FROM email_suppression WHERE tenant_id = $1 AND address = 'bob@example.com'",
    )
    .bind(seeded.tenant_id)
    .execute(&pg.super_pool)
    .await
    .expect("delete suppression");

    // So is a person who was erased on request (#4773), and the refusal does not name them.
    support::remember_erased(&pg, seeded.tenant, "Bob@Example.com").await;
    let (status, refused) = running
        .invoke(
            "content.newsletter_send",
            TOKEN,
            input.clone(),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "erased recipient refused: {refused}");
    assert_eq!(refused["type"], json!("recipient_suppressed"));
    assert!(!refused.to_string().contains("bob@"), "{refused}");
    assert!(
        seen.lock().expect("seen").is_empty(),
        "no network call for an erased recipient"
    );
    sqlx::query("DELETE FROM erased_address_fingerprint")
        .execute(&pg.super_pool)
        .await
        .expect("forget the erased address");

    // Without either, the approved send calls the existing email.send once per recipient.
    let repeat = input.clone();
    let (status, sent) = running
        .invoke("content.newsletter_send", TOKEN, input, None, None, None)
        .await;
    assert_eq!(status, 200, "approved newsletter send: {sent}");
    let out = output(&sent);
    assert_eq!(out["transport"], json!("email.send"));
    assert_eq!(out["sent_count"], json!(2));
    assert_eq!(out["approval_id"], json!(approval_id.to_string()));
    let sends = out["sends"].as_array().expect("sends");
    assert_eq!(sends.len(), 2);
    let mut recipients: Vec<&str> = sends
        .iter()
        .map(|send| send["recipient"].as_str().expect("recipient"))
        .collect();
    recipients.sort_unstable();
    assert_eq!(recipients, vec!["alice@example.com", "bob@example.com"]);

    let calls = seen.lock().expect("seen").clone();
    assert_eq!(calls.len(), 2, "one existing sendMail per recipient");
    for call in &calls {
        assert_eq!(call.path, "/users/george@nonagentic.ai/sendMail");
        assert_eq!(call.auth, "Bearer test-m365-token");
        assert_eq!(
            call.body["message"]["subject"],
            json!("December content update")
        );
        assert_eq!(call.body["message"]["body"]["contentType"], json!("HTML"));
    }
    let mut sent_to: Vec<String> = calls
        .iter()
        .map(|call| {
            call.body["message"]["toRecipients"][0]["emailAddress"]["address"]
                .as_str()
                .expect("to address")
                .to_owned()
        })
        .collect();
    sent_to.sort();
    let sent_to: Vec<&str> = sent_to.iter().map(String::as_str).collect();
    assert_eq!(sent_to, vec!["alice@example.com", "bob@example.com"]);

    // One email_send and one usage_event per send.
    let email_rows: Vec<(Uuid, String)> = sqlx::query_as(
        "SELECT id, to_address FROM email_send WHERE tenant_id = $1 ORDER BY to_address",
    )
    .bind(seeded.tenant_id)
    .fetch_all(&pg.super_pool)
    .await
    .expect("read email_send rows");
    assert_eq!(email_rows.len(), 2, "{email_rows:?}");
    assert_eq!(email_rows[0].1, "alice@example.com");
    assert_eq!(email_rows[1].1, "bob@example.com");
    let usage: Vec<(String, String, i32)> = sqlx::query_as(
        "SELECT kind, subject, quantity FROM usage_event WHERE tenant_id = $1 ORDER BY subject",
    )
    .bind(seeded.tenant_id)
    .fetch_all(&pg.super_pool)
    .await
    .expect("read usage rows");
    assert_eq!(usage.len(), 2, "{usage:?}");
    let mut ids: Vec<String> = email_rows.iter().map(|(id, _)| id.to_string()).collect();
    ids.sort();
    let mut usage_ids: Vec<String> = usage
        .iter()
        .map(|(_, subject, _)| subject.clone())
        .collect();
    usage_ids.sort();
    assert_eq!(usage_ids, ids);
    assert!(
        usage
            .iter()
            .all(|(kind, _, quantity)| kind == "email_send" && *quantity == 1)
    );

    // #4773: the audit trail and the events never name a recipient, and the id that stands for one
    // is the same when the send is repeated, so nobody gets the issue twice.
    let request_ids: Vec<String> = sqlx::query_scalar(
        "SELECT DISTINCT request_id FROM audit_event
          WHERE request_id LIKE 'content.newsletter_send:%' ORDER BY request_id",
    )
    .fetch_all(&pg.super_pool)
    .await
    .expect("read the request ids");
    assert_eq!(request_ids.len(), 2, "{request_ids:?}");
    assert!(
        request_ids.iter().all(|id| !id.contains('@')),
        "{request_ids:?}"
    );
    let events: String = sqlx::query_scalar(
        "SELECT coalesce(string_agg(payload::text, ' '), '') FROM event
          WHERE type LIKE '%newsletter%'",
    )
    .fetch_one(&pg.super_pool)
    .await
    .expect("read the newsletter events");
    assert!(!events.contains("@example.com"), "{events}");
    let (status, again) = running
        .invoke("content.newsletter_send", TOKEN, repeat, None, None, None)
        .await;
    assert_eq!(status, 200, "a repeated send: {again}");
    assert_eq!(seen.lock().expect("seen").len(), 2, "no second message");

    // No new transport and no bulk/automatic send action exists for the channel.
    let names: Vec<&str> = conveyor_actions::registry::registry()
        .names()
        .into_iter()
        .filter(|name| name.starts_with("content.newsletter"))
        .collect();
    assert_eq!(
        names,
        vec!["content.newsletter_preview", "content.newsletter_send"]
    );
    running.shutdown().await;
}

/// A newsletter goes to the address and the consent the card has now, not to the ones its typed
/// `lead` row or an older qualification recorded.
///
/// @verify=LEADOPP.9
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_withdrawal_or_new_address_on_the_card_stops_the_newsletter() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;
    let issue_id = compose_issue(&running).await;
    for address in ["alice@example.com", "bob@example.com"] {
        seed_server_consent(&pg, &running, address).await;
    }
    let input = json!({"document_id": issue_id});
    let (status, previewed) = running
        .invoke("content.newsletter_preview", TOKEN, input, None, None, None)
        .await;
    assert_eq!(status, 200, "{previewed}");
    let send = json!({
        "issue_document_id": issue_id,
        "qa_report_document_id": output(&previewed)["qa_report_document_id"],
        "recipient_set": {
            "recipients": ["alice@example.com", "bob@example.com"], "approved": true,
        },
    });
    let cards: Vec<Uuid> =
        sqlx::query_scalar("SELECT card_id FROM lead_qualification ORDER BY address")
            .fetch_all(&pg.super_pool)
            .await
            .expect("the two lead cards");
    for card in &cards {
        let input = json!({"card_id": card, "owner_id": seeded.user_id});
        let (status, handed) = running
            .invoke("lead.handover", TOKEN, input, None, None, None)
            .await;
        assert_eq!(status, 201, "{handed}");
    }
    let alice = cards[0];

    // Consent is there for both, so only the approval is missing. Each change on the card then
    // refuses the send, and undoing it leaves the approval as the only thing missing again.
    let (_, refused) = running
        .invoke(
            "content.newsletter_send",
            TOKEN,
            send.clone(),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(
        refused["type"],
        json!("newsletter_not_approved"),
        "{refused}"
    );
    for (name, changed, restored) in [
        ("consent_to_contact", json!(false), json!(true)),
        (
            "email",
            json!("alice.new@example.com"),
            json!("alice@example.com"),
        ),
    ] {
        let field: Uuid = sqlx::query_scalar(
            "SELECT f.id FROM custom_field f
               JOIN card c ON c.tenant_id = f.tenant_id AND c.board_id = f.board_id
              WHERE c.id = $1 AND f.name = $2",
        )
        .bind(alice)
        .bind(name)
        .fetch_one(&pg.super_pool)
        .await
        .expect("the field");
        for (content, expected) in [
            (changed, "consent_required"),
            (restored, "newsletter_not_approved"),
        ] {
            let input = json!({"card_id": alice, "custom_field_id": field, "content": content});
            let (status, set) = running
                .invoke("custom_fields.set_value", TOKEN, input, None, None, None)
                .await;
            assert_eq!(status, 200, "{set}");
            let (_, refused) = running
                .invoke(
                    "content.newsletter_send",
                    TOKEN,
                    send.clone(),
                    None,
                    None,
                    None,
                )
                .await;
            assert_eq!(refused["type"], json!(expected), "{name}: {refused}");
        }
    }

    // A later qualification that recorded no consent counts too, next to a lead row that did.
    sqlx::query(
        "INSERT INTO lead_qualification
             (tenant_id, card_id, score, threshold, band, criteria, evidence, address, source,
              consent_to_contact, created_at)
         SELECT tenant_id, card_id, score, threshold, band, criteria, evidence, address, source,
                false, now() + interval '1 second'
           FROM lead_qualification WHERE card_id = $1",
    )
    .bind(alice)
    .execute(&pg.super_pool)
    .await
    .expect("a later snapshot without consent");
    let (_, refused) = running
        .invoke("content.newsletter_send", TOKEN, send, None, None, None)
        .await;
    assert_eq!(refused["type"], json!("consent_required"), "{refused}");
}
