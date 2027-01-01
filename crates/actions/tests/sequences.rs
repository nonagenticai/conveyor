//! WP-M4 — demand-generation sequences (newsletter/nurture), migration 0254 and the
//! `sequence.*` action family.
//!
//! @verify=SEQ.1 the four demand-sequence tables (`demand_sequence`, `demand_sequence_step`,
//!                 `demand_sequence_enrollment`, `demand_sequence_step_execution`) are
//!                 tenant-isolated under FORCE RLS and composite tenant FKs; the schema owner
//!                 sees zero rows without a tenant scope.
//! @verify=SEQ.2 create/add_step/enroll/run_step/status/get/list work over the existing
//!                 capture, email.send/email_suppression and action-invocation seams: an
//!                 unconsented lead is refused, a suppressed address is refused with no send,
//!                 caps and delays are refused with named codes, unknown/cross-tenant ids are
//!                 refused 404, and a refusal is recorded in the step-execution record.
//! @verify=SEQ.3 `docs/plans/merqi/M4/acceptance/campaign-run.md` records the local demand
//!                 sequence build with its BDD story, Gherkin `@verify=SEQ.1..SEQ.4` scenarios,
//!                 INVEST rows and per-scenario Definition of Done while keeping every live
//!                 clause live-pending.
//! @verify=SEQ.4 negative fixtures tamper with the migration, actions, store, tests and
//!                 acceptance doc in memory and require the harness to refuse each tamper.
//!
//! Source-complete integration tests; compile/runtime verdict belongs to preflight/CI
//! (`cargo test -p conveyor-actions --test integration sequences::seq_` after `tests/all.rs`
//! declares this module).

use crate::support;

use std::sync::{Arc, Mutex};

use axum::extract::{Request, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::{Router, body::to_bytes};
use conveyor_actions::{ActionError, InvokeOutcome, InvokeRequest, invoke, registry};
use conveyor_auth::Role;
use serde_json::{Value, json};
use uuid::Uuid;

async fn call(
    pg: &support::Pg,
    seeded: &support::Seeded,
    action: &str,
    input: Value,
) -> Result<InvokeOutcome, ActionError> {
    invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        InvokeRequest {
            credential_alias: None,
            action: action.to_owned(),
            input,
            precondition: None,
            idempotency_key: None,
            approval_id: None,
            actor_id: seeded.user_id,
            actor_kind: "user".to_owned(),
            role: Role::Admin,
            policy: Default::default(),
            authority: conveyor_actions::Authority::Role,
            request_id: Some(format!("rid-{}", Uuid::now_v7())),
            trace_id: None,
            depth: 0,
            app_key: "conveyor-test".to_owned(),
            usage: None,
        },
    )
    .await
}

fn output(outcome: &InvokeOutcome) -> &Value {
    &outcome.body["output"]
}

fn uuid_of(value: &Value, field: &str) -> Uuid {
    Uuid::parse_str(
        value[field]
            .as_str()
            .unwrap_or_else(|| panic!("{field} is not a string in {value}")),
    )
    .unwrap_or_else(|_| panic!("{field} is not a uuid in {value}"))
}

async fn tenant_count(pg: &support::Pg, tenant_id: Uuid, table: &str) -> i64 {
    let sql = format!("SELECT count(*)::bigint FROM {table} WHERE tenant_id = $1");
    sqlx::query_scalar::<_, i64>(sqlx::AssertSqlSafe(sql))
        .bind(tenant_id)
        .fetch_one(&pg.super_pool)
        .await
        .expect("count tenant rows")
}

async fn capture_lead(
    pg: &support::Pg,
    seeded: &support::Seeded,
    address: &str,
    consent: bool,
) -> Uuid {
    let outcome = call(
        pg,
        seeded,
        "lead.capture",
        json!({
            "address": address,
            "source": "sequence-test",
            "consent_to_contact": consent,
        }),
    )
    .await
    .unwrap_or_else(|error| panic!("lead.capture refused: {} — {}", error.code, error.detail));
    assert_eq!(outcome.status, 201, "{}", outcome.body);
    crate::lead_capture::lead_card(pg, &outcome.body).await
}

async fn create_sequence(
    pg: &support::Pg,
    seeded: &support::Seeded,
    name: &str,
    extra: Value,
) -> Uuid {
    let mut input = json!({"name": name});
    if let (Some(target), Some(source)) = (input.as_object_mut(), extra.as_object()) {
        for (key, value) in source {
            target.insert(key.clone(), value.clone());
        }
    }
    let outcome = call(pg, seeded, "sequence.create", input)
        .await
        .unwrap_or_else(|error| {
            panic!("sequence.create refused: {} — {}", error.code, error.detail)
        });
    assert_eq!(outcome.status, 201, "{}", outcome.body);
    uuid_of(output(&outcome), "id")
}

async fn add_step(
    pg: &support::Pg,
    seeded: &support::Seeded,
    input: Value,
) -> Result<InvokeOutcome, ActionError> {
    call(pg, seeded, "sequence.add_step", input).await
}

async fn activate(pg: &support::Pg, seeded: &support::Seeded, sequence_id: Uuid) {
    let outcome = call(
        pg,
        seeded,
        "sequence.status",
        json!({"sequence_id": sequence_id, "status": "active"}),
    )
    .await
    .unwrap_or_else(|error| panic!("sequence.status refused: {} — {}", error.code, error.detail));
    assert_eq!(outcome.status, 200, "{}", outcome.body);
    assert_eq!(output(&outcome)["status"], json!("active"));
}

async fn insert_email_template(
    pg: &support::Pg,
    seeded: &support::Seeded,
    key: &str,
    subject: &str,
    body: &str,
) {
    sqlx::query(
        "INSERT INTO document (tenant_id, title, kind, status, meta)
         VALUES ($1, $2, 'document', 'active', $3)",
    )
    .bind(seeded.tenant_id)
    .bind(format!("Template {key}"))
    .bind(json!({
        "kind": "email_template",
        "key": key,
        "subject": subject,
        "body": body,
    }))
    .execute(&pg.super_pool)
    .await
    .expect("insert the email template document");
}

async fn suppress(pg: &support::Pg, tenant_id: Uuid, address: &str) {
    sqlx::query(
        "INSERT INTO email_suppression (tenant_id, address, reason)
         VALUES ($1, $2, 'unsubscribed')",
    )
    .bind(tenant_id)
    .bind(address)
    .execute(&pg.super_pool)
    .await
    .expect("insert suppression");
}

/// Seed an active sequence with one `tenants.get` action step and execute it for one
/// consented lead, so all four demand-sequence tables hold a row in the seeded tenant.
async fn seed_executed_sequence(
    pg: &support::Pg,
    seeded: &support::Seeded,
    name: &str,
    address: &str,
) -> (Uuid, Uuid) {
    let sequence_id = create_sequence(pg, seeded, name, json!({})).await;
    let step = add_step(
        pg,
        seeded,
        json!({
            "sequence_id": sequence_id,
            "step_kind": "action",
            "action_name": "tenants.get",
            "step_input": {},
        }),
    )
    .await
    .expect("add action step");
    assert_eq!(step.status, 201, "{}", step.body);
    activate(pg, seeded, sequence_id).await;
    let card_id = capture_lead(pg, seeded, address, true).await;
    let enrolled = call(
        pg,
        seeded,
        "sequence.enroll",
        json!({"sequence_id": sequence_id, "card_id": card_id}),
    )
    .await
    .expect("sequence.enroll");
    assert_eq!(enrolled.status, 201, "{}", enrolled.body);
    let enrollment_id = uuid_of(output(&enrolled), "id");
    let ran = call(
        pg,
        seeded,
        "sequence.run_step",
        json!({"enrollment_id": enrollment_id}),
    )
    .await
    .expect("sequence.run_step");
    assert_eq!(ran.status, 201, "{}", ran.body);
    assert_eq!(output(&ran)["outcome"], json!("succeeded"));
    (sequence_id, enrollment_id)
}

// ── the Microsoft Graph stub for the email step ──────────────────────────────────────────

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

async fn seed_sender(pg: &support::Pg, seeded: &support::Seeded, api_base: &str) {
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

/// @verify=SEQ.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn seq_2_sequence_creates_adds_steps_enrolls_and_runs_email_and_action_steps() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let (seen, base) = start_graph_stub().await;
    seed_sender(&pg, &seeded, &base).await;
    insert_email_template(
        &pg,
        &seeded,
        "welcome",
        "Welcome to the sequence",
        "Hello from the local demand sequence.",
    )
    .await;

    let sequence_id = create_sequence(
        &pg,
        &seeded,
        "Welcome nurture",
        json!({
            "max_steps": 5,
            "max_sends_per_enrollment": 5,
            "max_sends_per_day": 50,
            "min_hours_between_steps": 0,
        }),
    )
    .await;

    let email_step = add_step(
        &pg,
        &seeded,
        json!({
            "sequence_id": sequence_id,
            "step_kind": "email",
            "email_template_ref": "welcome",
        }),
    )
    .await
    .expect("add email step");
    assert_eq!(email_step.status, 201, "{}", email_step.body);
    assert_eq!(output(&email_step)["position"], json!(1));
    assert_eq!(output(&email_step)["step_kind"], json!("email"));
    assert_eq!(output(&email_step)["email_template_ref"], json!("welcome"));

    let action_step = add_step(
        &pg,
        &seeded,
        json!({
            "sequence_id": sequence_id,
            "step_kind": "action",
            "action_name": "tenants.get",
            "step_input": {},
        }),
    )
    .await
    .expect("add action step");
    assert_eq!(action_step.status, 201, "{}", action_step.body);
    assert_eq!(output(&action_step)["position"], json!(2));
    assert_eq!(output(&action_step)["action_name"], json!("tenants.get"));

    activate(&pg, &seeded, sequence_id).await;

    let fetched = call(
        &pg,
        &seeded,
        "sequence.get",
        json!({"sequence_id": sequence_id}),
    )
    .await
    .expect("sequence.get");
    assert_eq!(fetched.status, 200, "{}", fetched.body);
    let detail = output(&fetched);
    assert_eq!(detail["sequence"]["id"], json!(sequence_id));
    assert_eq!(detail["sequence"]["status"], json!("active"));
    assert_eq!(detail["sequence"]["max_steps"], json!(5));
    let steps = detail["steps"].as_array().expect("steps");
    assert_eq!(steps.len(), 2);
    assert_eq!(steps[0]["position"], json!(1));
    assert_eq!(steps[1]["position"], json!(2));

    let listed = call(&pg, &seeded, "sequence.list", json!({}))
        .await
        .expect("sequence.list");
    assert_eq!(listed.status, 200, "{}", listed.body);
    assert_eq!(output(&listed)["items"].as_array().expect("items").len(), 1);

    let card_id = capture_lead(&pg, &seeded, "ada@example.com", true).await;
    let enrolled = call(
        &pg,
        &seeded,
        "sequence.enroll",
        json!({"sequence_id": sequence_id, "card_id": card_id}),
    )
    .await
    .expect("sequence.enroll");
    assert_eq!(enrolled.status, 201, "{}", enrolled.body);
    let enrollment_id = uuid_of(output(&enrolled), "id");
    assert_eq!(output(&enrolled)["email"], json!("ada@example.com"));
    assert_eq!(output(&enrolled)["state"], json!("active"));
    assert_eq!(output(&enrolled)["next_step_position"], json!(1));
    assert_eq!(output(&enrolled)["step_count"], json!(0));

    // Step 1: the email step dispatches the existing email.send action.
    let first = call(
        &pg,
        &seeded,
        "sequence.run_step",
        json!({"enrollment_id": enrollment_id}),
    )
    .await
    .expect("run email step");
    assert_eq!(first.status, 201, "{}", first.body);
    let first_out = output(&first);
    assert_eq!(first_out["outcome"], json!("succeeded"));
    assert_eq!(first_out["step_position"], json!(1));
    assert_eq!(first_out["action_name"], json!("email.send"));
    assert!(
        first_out["email_send_id"].as_str().is_some(),
        "email step records the email_send row: {first_out}"
    );
    assert!(
        first_out["action_invocation_id"].as_str().is_some(),
        "step records the nested action_invocation: {first_out}"
    );
    {
        let calls = seen.lock().expect("stub lock").clone();
        assert_eq!(calls.len(), 1, "one Graph sendMail call");
        let sent = &calls[0];
        assert_eq!(sent.path, "/users/george@nonagentic.ai/sendMail");
        assert_eq!(sent.auth, "Bearer test-m365-token");
        assert_eq!(
            sent.body["message"]["subject"],
            json!("Welcome to the sequence")
        );
        assert_eq!(
            sent.body["message"]["body"]["content"],
            json!("Hello from the local demand sequence.")
        );
        assert_eq!(
            sent.body["message"]["toRecipients"][0]["emailAddress"]["address"],
            json!("ada@example.com")
        );
    }
    assert_eq!(tenant_count(&pg, seeded.tenant_id, "email_send").await, 1);
    let usage: i64 = sqlx::query_scalar(
        "SELECT count(*)::bigint FROM usage_event
          WHERE tenant_id = $1 AND kind = 'email_send'",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("count usage rows");
    assert_eq!(usage, 1);

    // Step 2: the action step dispatches the named registered action through the same seam.
    let second = call(
        &pg,
        &seeded,
        "sequence.run_step",
        json!({"enrollment_id": enrollment_id}),
    )
    .await
    .expect("run action step");
    assert_eq!(second.status, 201, "{}", second.body);
    let second_out = output(&second);
    assert_eq!(second_out["outcome"], json!("succeeded"));
    assert_eq!(second_out["step_position"], json!(2));
    assert_eq!(second_out["action_name"], json!("tenants.get"));
    assert_eq!(second_out["email_send_id"], json!(null));
    assert!(
        second_out["action_invocation_id"].as_str().is_some(),
        "action step records its nested action_invocation: {second_out}"
    );
    assert_eq!(seen.lock().expect("stub lock").len(), 1);

    let enrollment_state: (String, i32, i32) = sqlx::query_as(
        "SELECT state, step_count, next_step_position
           FROM demand_sequence_enrollment
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(enrollment_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("read enrollment state");
    assert_eq!(enrollment_state, ("completed".to_owned(), 2, 3));

    let executions: Vec<(String, Option<String>, String)> = sqlx::query_as(
        "SELECT outcome, outcome_code, action_name
           FROM demand_sequence_step_execution
          WHERE tenant_id = $1 AND enrollment_id = $2
          ORDER BY created_at, id",
    )
    .bind(seeded.tenant_id)
    .bind(enrollment_id)
    .fetch_all(&pg.super_pool)
    .await
    .expect("read executions");
    assert_eq!(
        executions,
        vec![
            ("succeeded".to_owned(), None, "email.send".to_owned()),
            ("succeeded".to_owned(), None, "tenants.get".to_owned()),
        ]
    );

    // A completed enrollment refuses another step.
    let third = call(
        &pg,
        &seeded,
        "sequence.run_step",
        json!({"enrollment_id": enrollment_id}),
    )
    .await
    .expect_err("completed enrollment");
    assert_eq!(third.status, 409);
    assert_eq!(third.code, "sequence_enrollment_not_active");
}

/// @verify=SEQ.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn seq_2_unconsented_enrollment_and_withdrawn_consent_are_refused() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    insert_email_template(&pg, &seeded, "welcome", "Welcome", "Body").await;
    let sequence_id = create_sequence(&pg, &seeded, "Consent nurture", json!({})).await;
    let step = add_step(
        &pg,
        &seeded,
        json!({
            "sequence_id": sequence_id,
            "step_kind": "email",
            "email_template_ref": "welcome",
        }),
    )
    .await
    .expect("add email step");
    assert_eq!(step.status, 201, "{}", step.body);
    activate(&pg, &seeded, sequence_id).await;

    // An unconsented lead is refused at enrollment and writes no row.
    let unconsented = capture_lead(&pg, &seeded, "unconsented@example.com", false).await;
    let refused_enroll = call(
        &pg,
        &seeded,
        "sequence.enroll",
        json!({"sequence_id": sequence_id, "card_id": unconsented}),
    )
    .await
    .expect_err("unconsented lead");
    assert_eq!(
        (refused_enroll.status, refused_enroll.code),
        (422, "lead_consent_required")
    );
    assert_eq!(
        tenant_count(&pg, seeded.tenant_id, "demand_sequence_enrollment").await,
        0
    );

    // A consented lead enrolls; withdrawing consent later refuses the step.
    let consented = capture_lead(&pg, &seeded, "consented@example.com", true).await;
    let enrolled = call(
        &pg,
        &seeded,
        "sequence.enroll",
        json!({"sequence_id": sequence_id, "card_id": consented}),
    )
    .await
    .expect("enroll consented lead");
    assert_eq!(enrolled.status, 201, "{}", enrolled.body);
    let enrollment_id = uuid_of(output(&enrolled), "id");

    sqlx::query(
        "UPDATE card
            SET meta = jsonb_set(meta, '{consent_to_contact}', 'false'::jsonb)
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(consented)
    .execute(&pg.super_pool)
    .await
    .expect("withdraw consent");

    let refused_step = call(
        &pg,
        &seeded,
        "sequence.run_step",
        json!({"enrollment_id": enrollment_id}),
    )
    .await
    .expect_err("withdrawn consent");
    assert_eq!(
        (refused_step.status, refused_step.code),
        (422, "lead_consent_required")
    );
    assert_eq!(tenant_count(&pg, seeded.tenant_id, "email_send").await, 0);

    let executions: Vec<(String, Option<String>)> = sqlx::query_as(
        "SELECT outcome, outcome_code
           FROM demand_sequence_step_execution
          WHERE tenant_id = $1 AND enrollment_id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(enrollment_id)
    .fetch_all(&pg.super_pool)
    .await
    .expect("read refusal execution");
    assert_eq!(
        executions,
        vec![(
            "refused".to_owned(),
            Some("lead_consent_required".to_owned())
        )]
    );
    let state: (String, i32, i32) = sqlx::query_as(
        "SELECT state, step_count, next_step_position
           FROM demand_sequence_enrollment
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(enrollment_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("read enrollment state");
    assert_eq!(state, ("active".to_owned(), 0, 1));
}

/// @verify=SEQ.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn seq_2_suppressed_email_is_refused_recorded_and_never_sent() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let (seen, base) = start_graph_stub().await;
    seed_sender(&pg, &seeded, &base).await;
    insert_email_template(&pg, &seeded, "welcome", "Welcome", "Body").await;
    let sequence_id = create_sequence(&pg, &seeded, "Suppression nurture", json!({})).await;
    let step = add_step(
        &pg,
        &seeded,
        json!({
            "sequence_id": sequence_id,
            "step_kind": "email",
            "email_template_ref": "welcome",
        }),
    )
    .await
    .expect("add email step");
    assert_eq!(step.status, 201, "{}", step.body);
    activate(&pg, &seeded, sequence_id).await;

    let card_id = capture_lead(&pg, &seeded, "suppressed@example.com", true).await;
    let enrolled = call(
        &pg,
        &seeded,
        "sequence.enroll",
        json!({"sequence_id": sequence_id, "card_id": card_id}),
    )
    .await
    .expect("enroll");
    assert_eq!(enrolled.status, 201, "{}", enrolled.body);
    let enrollment_id = uuid_of(output(&enrolled), "id");
    suppress(&pg, seeded.tenant_id, "suppressed@example.com").await;

    let refused = call(
        &pg,
        &seeded,
        "sequence.run_step",
        json!({"enrollment_id": enrollment_id}),
    )
    .await
    .expect_err("suppressed recipient");
    assert_eq!(
        (refused.status, refused.code),
        (422, "recipient_suppressed")
    );
    assert!(
        seen.lock().expect("stub lock").is_empty(),
        "no Graph transport call for a suppressed address"
    );
    assert_eq!(tenant_count(&pg, seeded.tenant_id, "email_send").await, 0);
    let usage: i64 = sqlx::query_scalar(
        "SELECT count(*)::bigint FROM usage_event
          WHERE tenant_id = $1 AND kind = 'email_send'",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("count usage rows");
    assert_eq!(usage, 0);

    let executions: Vec<(String, Option<String>)> = sqlx::query_as(
        "SELECT outcome, outcome_code
           FROM demand_sequence_step_execution
          WHERE tenant_id = $1 AND enrollment_id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(enrollment_id)
    .fetch_all(&pg.super_pool)
    .await
    .expect("read refusal execution");
    assert_eq!(
        executions,
        vec![(
            "refused".to_owned(),
            Some("recipient_suppressed".to_owned())
        )]
    );
    let state: (String, i32) = sqlx::query_as(
        "SELECT state, step_count FROM demand_sequence_enrollment
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(enrollment_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("read enrollment state");
    assert_eq!(state, ("active".to_owned(), 0));

    // A person who was erased on request (#4773) is refused the same way.
    sqlx::query("DELETE FROM email_suppression")
        .execute(&pg.super_pool)
        .await
        .expect("lift the suppression");
    support::remember_erased(&pg, seeded.tenant, "suppressed@example.com").await;
    let refused = call(
        &pg,
        &seeded,
        "sequence.run_step",
        json!({"enrollment_id": enrollment_id}),
    )
    .await
    .expect_err("erased recipient");
    assert_eq!(
        (refused.status, refused.code),
        (422, "recipient_suppressed")
    );
    assert!(
        seen.lock().expect("stub lock").is_empty(),
        "nothing is sent"
    );
}

/// @verify=SEQ.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn seq_2_caps_delay_and_unknown_ids_are_refused_with_named_codes() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;

    // The step cap refuses a second step.
    let capped = create_sequence(&pg, &seeded, "Step cap", json!({"max_steps": 1})).await;
    let first = add_step(
        &pg,
        &seeded,
        json!({
            "sequence_id": capped,
            "step_kind": "action",
            "action_name": "tenants.get",
            "step_input": {},
        }),
    )
    .await
    .expect("first step");
    assert_eq!(first.status, 201, "{}", first.body);
    let over_steps = add_step(
        &pg,
        &seeded,
        json!({
            "sequence_id": capped,
            "step_kind": "action",
            "action_name": "tenants.get",
            "step_input": {},
        }),
    )
    .await
    .expect_err("step cap");
    assert_eq!(
        (over_steps.status, over_steps.code),
        (429, "sequence_max_steps_exceeded")
    );

    // The step delay refuses a step before the delay elapses.
    let delayed = create_sequence(&pg, &seeded, "Delay cap", json!({"max_steps": 5})).await;
    let delayed_step = add_step(
        &pg,
        &seeded,
        json!({
            "sequence_id": delayed,
            "step_kind": "action",
            "action_name": "tenants.get",
            "step_input": {},
            "delay_hours": 1,
        }),
    )
    .await
    .expect("delayed step");
    assert_eq!(delayed_step.status, 201, "{}", delayed_step.body);
    activate(&pg, &seeded, delayed).await;
    let delayed_card = capture_lead(&pg, &seeded, "delay@example.com", true).await;
    let del_enrolled = call(
        &pg,
        &seeded,
        "sequence.enroll",
        json!({"sequence_id": delayed, "card_id": delayed_card}),
    )
    .await
    .expect("enroll delayed");
    assert_eq!(del_enrolled.status, 201, "{}", del_enrolled.body);
    let del_enrollment = uuid_of(output(&del_enrolled), "id");
    let delay_err = call(
        &pg,
        &seeded,
        "sequence.run_step",
        json!({"enrollment_id": del_enrollment}),
    )
    .await
    .expect_err("delay pending");
    assert_eq!(
        (delay_err.status, delay_err.code),
        (429, "sequence_step_delay_pending")
    );

    // The frequency cap refuses a second step inside the minimum interval.
    let frequent = create_sequence(
        &pg,
        &seeded,
        "Frequency cap",
        json!({
            "max_steps": 5,
            "max_sends_per_enrollment": 5,
            "max_sends_per_day": 100,
            "min_hours_between_steps": 24,
        }),
    )
    .await;
    for _ in 0..2 {
        let step = add_step(
            &pg,
            &seeded,
            json!({
                "sequence_id": frequent,
                "step_kind": "action",
                "action_name": "tenants.get",
                "step_input": {},
            }),
        )
        .await
        .expect("frequency step");
        assert_eq!(step.status, 201, "{}", step.body);
    }
    activate(&pg, &seeded, frequent).await;
    let freq_card = capture_lead(&pg, &seeded, "freq@example.com", true).await;
    let freq_enrolled = call(
        &pg,
        &seeded,
        "sequence.enroll",
        json!({"sequence_id": frequent, "card_id": freq_card}),
    )
    .await
    .expect("enroll frequency");
    assert_eq!(freq_enrolled.status, 201, "{}", freq_enrolled.body);
    let freq_enrollment = uuid_of(output(&freq_enrolled), "id");
    let first_run = call(
        &pg,
        &seeded,
        "sequence.run_step",
        json!({"enrollment_id": freq_enrollment}),
    )
    .await
    .expect("first frequency step");
    assert_eq!(first_run.status, 201, "{}", first_run.body);
    let freq_err = call(
        &pg,
        &seeded,
        "sequence.run_step",
        json!({"enrollment_id": freq_enrollment}),
    )
    .await
    .expect_err("frequency cap");
    assert_eq!(
        (freq_err.status, freq_err.code),
        (429, "sequence_step_frequency_cap")
    );

    // The per-enrollment cap refuses the second executed step.
    let per_enrollment = create_sequence(
        &pg,
        &seeded,
        "Enrollment cap",
        json!({
            "max_steps": 5,
            "max_sends_per_enrollment": 1,
            "max_sends_per_day": 100,
            "min_hours_between_steps": 0,
        }),
    )
    .await;
    for _ in 0..2 {
        let step = add_step(
            &pg,
            &seeded,
            json!({
                "sequence_id": per_enrollment,
                "step_kind": "action",
                "action_name": "tenants.get",
                "step_input": {},
            }),
        )
        .await
        .expect("enrollment cap step");
        assert_eq!(step.status, 201, "{}", step.body);
    }
    activate(&pg, &seeded, per_enrollment).await;
    let cap_card = capture_lead(&pg, &seeded, "cap@example.com", true).await;
    let cap_enrolled = call(
        &pg,
        &seeded,
        "sequence.enroll",
        json!({"sequence_id": per_enrollment, "card_id": cap_card}),
    )
    .await
    .expect("enroll enrollment cap");
    assert_eq!(cap_enrolled.status, 201, "{}", cap_enrolled.body);
    let cap_enrollment = uuid_of(output(&cap_enrolled), "id");
    let cap_first = call(
        &pg,
        &seeded,
        "sequence.run_step",
        json!({"enrollment_id": cap_enrollment}),
    )
    .await
    .expect("first enrollment-capped step");
    assert_eq!(cap_first.status, 201, "{}", cap_first.body);
    let enrollment_err = call(
        &pg,
        &seeded,
        "sequence.run_step",
        json!({"enrollment_id": cap_enrollment}),
    )
    .await
    .expect_err("enrollment cap");
    assert_eq!(
        (enrollment_err.status, enrollment_err.code),
        (429, "sequence_enrollment_send_cap")
    );

    // The daily cap refuses the second executed step in a rolling 24 hours.
    let daily = create_sequence(
        &pg,
        &seeded,
        "Daily cap",
        json!({
            "max_steps": 5,
            "max_sends_per_enrollment": 5,
            "max_sends_per_day": 1,
            "min_hours_between_steps": 0,
        }),
    )
    .await;
    for _ in 0..2 {
        let step = add_step(
            &pg,
            &seeded,
            json!({
                "sequence_id": daily,
                "step_kind": "action",
                "action_name": "tenants.get",
                "step_input": {},
            }),
        )
        .await
        .expect("daily cap step");
        assert_eq!(step.status, 201, "{}", step.body);
    }
    activate(&pg, &seeded, daily).await;
    let daily_card = capture_lead(&pg, &seeded, "daily@example.com", true).await;
    let daily_enrolled = call(
        &pg,
        &seeded,
        "sequence.enroll",
        json!({"sequence_id": daily, "card_id": daily_card}),
    )
    .await
    .expect("enroll daily cap");
    assert_eq!(daily_enrolled.status, 201, "{}", daily_enrolled.body);
    let daily_enrollment = uuid_of(output(&daily_enrolled), "id");
    let daily_first = call(
        &pg,
        &seeded,
        "sequence.run_step",
        json!({"enrollment_id": daily_enrollment}),
    )
    .await
    .expect("first daily-capped step");
    assert_eq!(daily_first.status, 201, "{}", daily_first.body);
    let daily_err = call(
        &pg,
        &seeded,
        "sequence.run_step",
        json!({"enrollment_id": daily_enrollment}),
    )
    .await
    .expect_err("daily cap");
    assert_eq!(
        (daily_err.status, daily_err.code),
        (429, "sequence_daily_send_cap")
    );

    // Unknown sequences and enrollments are refused 404 in the caller's tenant.
    let unknown = Uuid::now_v7();
    let get_err = call(
        &pg,
        &seeded,
        "sequence.get",
        json!({"sequence_id": unknown}),
    )
    .await
    .expect_err("unknown sequence get");
    assert_eq!(get_err.status, 404);
    let add_err = add_step(
        &pg,
        &seeded,
        json!({
            "sequence_id": unknown,
            "step_kind": "action",
            "action_name": "tenants.get",
            "step_input": {},
        }),
    )
    .await
    .expect_err("unknown sequence add_step");
    assert_eq!(add_err.status, 404);
    let status_err = call(
        &pg,
        &seeded,
        "sequence.status",
        json!({"sequence_id": unknown, "status": "active"}),
    )
    .await
    .expect_err("unknown sequence status");
    assert_eq!(status_err.status, 404);
    let run_err = call(
        &pg,
        &seeded,
        "sequence.run_step",
        json!({"enrollment_id": Uuid::now_v7()}),
    )
    .await
    .expect_err("unknown enrollment");
    assert_eq!(run_err.status, 404);
    let unknown_action = add_step(
        &pg,
        &seeded,
        json!({
            "sequence_id": delayed,
            "step_kind": "action",
            "action_name": "does.not_exist",
            "step_input": {},
        }),
    )
    .await
    .expect_err("unknown action");
    assert_eq!(
        (unknown_action.status, unknown_action.code),
        (422, "action_unknown")
    );
}

/// @verify=SEQ.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn seq_2_enroll_accepts_a_lead_row_and_refuses_a_duplicate_card() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let sequence_id = create_sequence(&pg, &seeded, "Lead row nurture", json!({})).await;
    let step = add_step(
        &pg,
        &seeded,
        json!({
            "sequence_id": sequence_id,
            "step_kind": "action",
            "action_name": "tenants.get",
            "step_input": {},
        }),
    )
    .await
    .expect("add step");
    assert_eq!(step.status, 201, "{}", step.body);
    activate(&pg, &seeded, sequence_id).await;

    let card_id = capture_lead(&pg, &seeded, "row-lead@example.com", true).await;
    let lead_id: Uuid = sqlx::query_scalar(
        "INSERT INTO lead
             (tenant_id, card_id, name, email, source, accountable_seat,
              consent_to_contact, consent_recorded_at)
         VALUES ($1, $2, 'Row Lead', 'row-lead@example.com', 'sequence-test', $3, true, now())
         RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(card_id)
    .bind(seeded.user_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert lead row");

    let enrolled = call(
        &pg,
        &seeded,
        "sequence.enroll",
        json!({"sequence_id": sequence_id, "lead_id": lead_id}),
    )
    .await
    .expect("enroll by lead_id");
    assert_eq!(enrolled.status, 201, "{}", enrolled.body);
    assert_eq!(output(&enrolled)["lead_id"], json!(lead_id));
    assert_eq!(output(&enrolled)["card_id"], json!(card_id));
    assert_eq!(output(&enrolled)["email"], json!("row-lead@example.com"));

    let duplicate = call(
        &pg,
        &seeded,
        "sequence.enroll",
        json!({"sequence_id": sequence_id, "card_id": card_id}),
    )
    .await
    .expect_err("duplicate enrollment");
    assert_eq!(
        (duplicate.status, duplicate.code),
        (409, "sequence_already_enrolled")
    );
    assert_eq!(
        tenant_count(&pg, seeded.tenant_id, "demand_sequence_enrollment").await,
        1
    );
}

/// @verify=SEQ.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn seq_1_demand_sequence_tables_are_tenant_isolated_under_force_rls() {
    let pg = support::Pg::fresh().await;
    let a = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let b = support::seed(&pg, "dev-b", "bob", "Bob").await;
    let (sequence_id, enrollment_id) =
        seed_executed_sequence(&pg, &a, "Isolated sequence", "isolated@example.com").await;

    // FORCE RLS hides every demand-sequence table from the schema owner without a tenant scope.
    for table in [
        "demand_sequence",
        "demand_sequence_step",
        "demand_sequence_enrollment",
        "demand_sequence_step_execution",
    ] {
        let sql = format!("SELECT count(*)::bigint FROM {table}");
        let visible: i64 = sqlx::query_scalar(sqlx::AssertSqlSafe(sql))
            .fetch_one(&pg.owner)
            .await
            .expect("owner read");
        assert_eq!(visible, 0, "FORCE RLS hides {table} from the schema owner");
    }

    // Tenant B sees none of A's sequence ids and cannot act on them.
    let get_err = call(&pg, &b, "sequence.get", json!({"sequence_id": sequence_id}))
        .await
        .expect_err("B get A sequence");
    assert_eq!(get_err.status, 404);
    let add_err = add_step(
        &pg,
        &b,
        json!({
            "sequence_id": sequence_id,
            "step_kind": "action",
            "action_name": "tenants.get",
            "step_input": {},
        }),
    )
    .await
    .expect_err("B add step A sequence");
    assert_eq!(add_err.status, 404);
    let status_err = call(
        &pg,
        &b,
        "sequence.status",
        json!({"sequence_id": sequence_id, "status": "archived"}),
    )
    .await
    .expect_err("B status A sequence");
    assert_eq!(status_err.status, 404);
    let run_err = call(
        &pg,
        &b,
        "sequence.run_step",
        json!({"enrollment_id": enrollment_id}),
    )
    .await
    .expect_err("B run A enrollment");
    assert_eq!(run_err.status, 404);
    let b_card = capture_lead(&pg, &b, "b-lead@example.com", true).await;
    let enroll_err = call(
        &pg,
        &b,
        "sequence.enroll",
        json!({"sequence_id": sequence_id, "card_id": b_card}),
    )
    .await
    .expect_err("B enroll into A sequence");
    assert_eq!(enroll_err.status, 404);

    // A holds one row in each table; B holds none.
    for table in [
        "demand_sequence",
        "demand_sequence_step",
        "demand_sequence_enrollment",
        "demand_sequence_step_execution",
    ] {
        assert_eq!(tenant_count(&pg, a.tenant_id, table).await, 1, "{table} A");
        assert_eq!(tenant_count(&pg, b.tenant_id, table).await, 0, "{table} B");
    }
}

/// Install a BEFORE UPDATE trigger on `table` that raises, simulating the outer transaction
/// failing after the nested step action has already committed its own transaction.
async fn install_outer_failure_trigger(pg: &support::Pg, table: &str) {
    sqlx::query(
        "CREATE OR REPLACE FUNCTION conveyor_test_seq_outer_failure() RETURNS trigger AS $$
         BEGIN
             RAISE EXCEPTION 'injected outer-transaction failure';
         END;
         $$ LANGUAGE plpgsql",
    )
    .execute(&pg.super_pool)
    .await
    .expect("create the sequence outer-failure trigger function");
    let sql = format!(
        "CREATE TRIGGER conveyor_test_seq_outer_failure_{table}
         BEFORE UPDATE ON {table}
         FOR EACH ROW EXECUTE FUNCTION conveyor_test_seq_outer_failure()"
    );
    sqlx::query(sqlx::AssertSqlSafe(sql))
        .execute(&pg.super_pool)
        .await
        .expect("create the sequence outer-failure trigger");
}

async fn remove_outer_failure_trigger(pg: &support::Pg, table: &str) {
    let sql = format!("DROP TRIGGER IF EXISTS conveyor_test_seq_outer_failure_{table} ON {table}");
    sqlx::query(sqlx::AssertSqlSafe(sql))
        .execute(&pg.super_pool)
        .await
        .expect("drop the sequence outer-failure trigger");
    sqlx::query("DROP FUNCTION IF EXISTS conveyor_test_seq_outer_failure()")
        .execute(&pg.super_pool)
        .await
        .expect("drop the sequence outer-failure trigger function");
}

/// @verify=SEQ.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn seq_2_run_step_retry_replays_nested_send_and_records_execution() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let (seen, base) = start_graph_stub().await;
    seed_sender(&pg, &seeded, &base).await;
    insert_email_template(
        &pg,
        &seeded,
        "welcome",
        "Welcome to the sequence",
        "Hello from the local demand sequence.",
    )
    .await;

    let sequence_id = create_sequence(
        &pg,
        &seeded,
        "Replay nurture",
        json!({
            "max_steps": 5,
            "max_sends_per_enrollment": 5,
            "max_sends_per_day": 50,
            "min_hours_between_steps": 0,
        }),
    )
    .await;
    let step = add_step(
        &pg,
        &seeded,
        json!({
            "sequence_id": sequence_id,
            "step_kind": "email",
            "email_template_ref": "welcome",
        }),
    )
    .await
    .expect("add email step");
    assert_eq!(step.status, 201, "{}", step.body);
    activate(&pg, &seeded, sequence_id).await;
    let card_id = capture_lead(&pg, &seeded, "retry@example.com", true).await;
    let enrolled = call(
        &pg,
        &seeded,
        "sequence.enroll",
        json!({"sequence_id": sequence_id, "card_id": card_id}),
    )
    .await
    .expect("sequence.enroll");
    assert_eq!(enrolled.status, 201, "{}", enrolled.body);
    let enrollment_id = uuid_of(output(&enrolled), "id");

    // Make the outer advance fail AFTER email.send has committed its own transaction.
    install_outer_failure_trigger(&pg, "demand_sequence_enrollment").await;
    let failed = call(
        &pg,
        &seeded,
        "sequence.run_step",
        json!({"enrollment_id": enrollment_id}),
    )
    .await
    .expect_err("the injected outer failure surfaces");
    assert_eq!(failed.status, 500, "{:?}", (failed.code, failed.detail));
    remove_outer_failure_trigger(&pg, "demand_sequence_enrollment").await;

    assert_eq!(
        seen.lock().expect("stub lock").len(),
        1,
        "the first attempt reached the transport once"
    );
    assert_eq!(tenant_count(&pg, seeded.tenant_id, "email_send").await, 1);
    assert_eq!(
        tenant_count(&pg, seeded.tenant_id, "demand_sequence_step_execution").await,
        0,
        "the outer transaction rolled the execution row back"
    );
    let state: (String, i32, i32) = sqlx::query_as(
        "SELECT state, step_count, next_step_position
           FROM demand_sequence_enrollment
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(enrollment_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("read enrollment after the failed outer tx");
    assert_eq!(state, ("active".to_owned(), 0, 1));

    // The retry replays the committed email.send outcome instead of sending a second mail.
    let retried = call(
        &pg,
        &seeded,
        "sequence.run_step",
        json!({"enrollment_id": enrollment_id}),
    )
    .await
    .expect("retry sequence.run_step");
    assert_eq!(retried.status, 201, "{}", retried.body);
    let retried_out = output(&retried);
    assert_eq!(retried_out["outcome"], json!("succeeded"));
    assert_eq!(
        seen.lock().expect("stub lock").len(),
        1,
        "the retry replayed; no second Graph sendMail"
    );
    assert_eq!(tenant_count(&pg, seeded.tenant_id, "email_send").await, 1);
    let usage: i64 = sqlx::query_scalar(
        "SELECT count(*)::bigint FROM usage_event
          WHERE tenant_id = $1 AND kind = 'email_send'",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("count usage rows");
    assert_eq!(usage, 1, "the retry metered no second send");
    let (invocation_id, idempotency_key): (Uuid, Option<String>) = sqlx::query_as(
        "SELECT id, idempotency_key
           FROM action_invocation
          WHERE tenant_id = $1 AND action = 'email.send'",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("read the nested email.send invocation");
    assert!(
        idempotency_key
            .as_deref()
            .is_some_and(|key| key.starts_with("sequence.run_step:")),
        "the nested action carries its deterministic key: {idempotency_key:?}"
    );
    assert_eq!(
        retried_out["action_invocation_id"],
        json!(invocation_id.to_string()),
        "the replay records the original nested invocation id"
    );
    let email_send_id: Uuid = sqlx::query_scalar("SELECT id FROM email_send WHERE tenant_id = $1")
        .bind(seeded.tenant_id)
        .fetch_one(&pg.super_pool)
        .await
        .expect("read the single email_send row");
    assert_eq!(
        retried_out["email_send_id"],
        json!(email_send_id.to_string()),
        "the replay records the original email_send id"
    );
    let executions: Vec<(String, Option<String>, Option<String>)> = sqlx::query_as(
        "SELECT outcome, email_send_id::text, action_invocation_id::text
           FROM demand_sequence_step_execution
          WHERE tenant_id = $1 AND enrollment_id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(enrollment_id)
    .fetch_all(&pg.super_pool)
    .await
    .expect("read executions after retry");
    assert_eq!(
        executions,
        vec![(
            "succeeded".to_owned(),
            Some(email_send_id.to_string()),
            Some(invocation_id.to_string()),
        )],
        "exactly one execution row records the replayed send"
    );
    let state: (String, i32, i32) = sqlx::query_as(
        "SELECT state, step_count, next_step_position
           FROM demand_sequence_enrollment
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(enrollment_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("read enrollment after retry");
    assert_eq!(state, ("completed".to_owned(), 1, 2));
}

/// Call an action that must succeed, and return its output.
async fn done(pg: &support::Pg, seeded: &support::Seeded, action: &str, input: Value) -> Value {
    let outcome = call(pg, seeded, action, input)
        .await
        .unwrap_or_else(|error| panic!("{action} refused: {} — {}", error.code, error.detail));
    assert!(outcome.status < 300, "{action}: {}", outcome.body);
    output(&outcome).clone()
}

/// Set a named field of a card, as a person does on the board.
async fn set_field(
    pg: &support::Pg,
    seeded: &support::Seeded,
    card: Uuid,
    name: &str,
    content: Value,
) {
    let field: Uuid = sqlx::query_scalar(
        "SELECT f.id
           FROM custom_field f
           JOIN card c ON c.tenant_id = f.tenant_id AND c.board_id = f.board_id
          WHERE c.id = $1 AND f.name = $2",
    )
    .bind(card)
    .bind(name)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the board has the field");
    let input = json!({"card_id": card, "custom_field_id": field, "content": content});
    done(pg, seeded, "custom_fields.set_value", input).await;
}

/// Qualify a lead card and hand it over.
async fn hand_over(pg: &support::Pg, seeded: &support::Seeded, card: Uuid) {
    let rule = json!({
        "card_id": card,
        "criteria": [{"key": "budget", "weight": 100, "passed": true, "evidence": "asked"}],
        "threshold": 60,
    });
    done(pg, seeded, "lead.qualify", rule).await;
    let input = json!({"card_id": card, "owner_id": seeded.user_id});
    done(pg, seeded, "lead.handover", input).await;
}

/// The card decides, whatever the typed `lead` row still says: a withdrawal stops every step and
/// a new address replaces the old one, for a website, a campaign and a hand-made lead.
///
/// @verify=LEADOPP.8
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_withdrawal_or_new_address_on_the_card_wins_over_the_typed_lead() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let (seen, base) = start_graph_stub().await;
    seed_sender(&pg, &seeded, &base).await;
    insert_email_template(&pg, &seeded, "hello", "Hello", "Hello there.").await;
    let mut sequences = Vec::new();
    for name in ["First", "Second"] {
        let id = create_sequence(&pg, &seeded, name, json!({})).await;
        let step = json!({
            "sequence_id": id, "step_kind": "email", "email_template_ref": "hello",
        });
        add_step(&pg, &seeded, step).await.expect("add step");
        activate(&pg, &seeded, id).await;
        sequences.push(id);
    }

    let website = capture_lead(&pg, &seeded, "website@example.com", true).await;
    hand_over(&pg, &seeded, website).await;
    let (board, list): (Uuid, Uuid) =
        sqlx::query_as("SELECT board_id, list_id FROM card WHERE id = $1")
            .bind(website)
            .fetch_one(&pg.super_pool)
            .await
            .expect("the board of the lead");
    let intake = json!({
        "name": "Campaign lead", "email": "campaign@example.com", "board_id": board,
        "list_id": list, "accountable_seat": seeded.user_id, "consent_to_contact": true,
        "qualification": {"qualified": true},
    });
    let campaign = uuid_of(&done(&pg, &seeded, "lead.intake", intake).await, "card_id");
    let card = json!({
        "board_id": board, "list_id": list, "name": "Hand-made lead",
        "card_type_code": "crm_lead",
    });
    let hand_made = uuid_of(&done(&pg, &seeded, "cards.create", card).await, "id");
    set_field(&pg, &seeded, hand_made, "email", json!("hand@example.com")).await;
    set_field(&pg, &seeded, hand_made, "consent_to_contact", json!(true)).await;
    hand_over(&pg, &seeded, hand_made).await;

    for (origin, card) in [
        ("website", website),
        ("campaign", campaign),
        ("hand", hand_made),
    ] {
        let before = seen.lock().expect("seen").len();
        let input = json!({"sequence_id": sequences[0], "card_id": card});
        let enrolled = done(&pg, &seeded, "sequence.enroll", input).await;
        let enrollment = json!({"enrollment_id": uuid_of(&enrolled, "id")});

        set_field(&pg, &seeded, card, "consent_to_contact", json!(false)).await;
        let message = json!({
            "recipients": [seeded.user_id], "channel_kind": "web", "body": "Call this lead",
            "lead_card_id": card,
        });
        let lead: Uuid = sqlx::query_scalar("SELECT id FROM lead WHERE card_id = $1")
            .bind(card)
            .fetch_one(&pg.super_pool)
            .await
            .expect("the typed lead");
        for (action, input, code) in [
            (
                "sequence.run_step",
                enrollment.clone(),
                "lead_consent_required",
            ),
            (
                "sequence.enroll",
                json!({"sequence_id": sequences[1], "card_id": card}),
                "lead_consent_required",
            ),
            (
                "sequence.enroll",
                json!({"sequence_id": sequences[1], "lead_id": lead}),
                "lead_consent_required",
            ),
            ("messages.send", message.clone(), "lead_not_consented"),
        ] {
            let refused = call(&pg, &seeded, action, input).await;
            let refused = refused.expect_err(&format!("{origin}: {action} after a withdrawal"));
            assert_eq!(refused.code, code, "{origin}: {action}");
        }
        assert_eq!(seen.lock().expect("seen").len(), before, "{origin}: sent");

        // Consent given again, and a new address: the next step goes there and nowhere else.
        set_field(&pg, &seeded, card, "consent_to_contact", json!(true)).await;
        done(&pg, &seeded, "messages.send", message).await;
        let address = format!("new-{origin}@example.com");
        set_field(&pg, &seeded, card, "email", json!(address)).await;
        done(&pg, &seeded, "sequence.run_step", enrollment).await;
        let input = json!({"sequence_id": sequences[1], "lead_id": lead});
        let second = done(&pg, &seeded, "sequence.enroll", input).await;
        assert_eq!(second["email"], json!(address), "{origin}");
        let sent = seen.lock().expect("seen")[before..].to_vec();
        assert_eq!(sent.len(), 1, "{origin}");
        let to = &sent[0].body["message"]["toRecipients"];
        assert_eq!(to[0]["emailAddress"]["address"], json!(address), "{origin}");
    }
}

/// Create an active sequence with two `tenants.get` steps.
async fn plain_sequence(pg: &support::Pg, seeded: &support::Seeded, name: &str) -> Uuid {
    let id = create_sequence(pg, seeded, name, json!({})).await;
    for _ in 0..2 {
        let step = json!({
            "sequence_id": id, "step_kind": "action", "action_name": "tenants.get",
            "step_input": {},
        });
        add_step(pg, seeded, step).await.expect("add step");
    }
    activate(pg, seeded, id).await;
    id
}

/// A board's own `address` field is often a postal address. It never replaces the address a
/// website lead was captured with; only its `email` field does. A hand-made card that has no other
/// address still uses it.
///
/// @verify=LEADOPP.12
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_address_field_never_replaces_a_captured_address() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let website = capture_lead(&pg, &seeded, "website@example.com", true).await;
    let (board, list): (Uuid, Uuid) =
        sqlx::query_as("SELECT board_id, list_id FROM card WHERE id = $1")
            .bind(website)
            .fetch_one(&pg.super_pool)
            .await
            .expect("the board of the lead");
    let field = json!({"board_id": board, "name": "address", "kind": "text"});
    done(&pg, &seeded, "custom_fields.create", field).await;

    for (place, address) in [
        ("postal", "1 Main Street, Springfield"),
        ("other", "office@example.com"),
    ] {
        set_field(&pg, &seeded, website, "address", json!(address)).await;
        hand_over(&pg, &seeded, website).await;
        let sequence = plain_sequence(&pg, &seeded, place).await;
        let input = json!({"sequence_id": sequence, "card_id": website});
        let enrolled = done(&pg, &seeded, "sequence.enroll", input).await;
        assert_eq!(enrolled["email"], json!("website@example.com"), "{place}");
    }

    // A blank `email` field says that there is no address; the other field does not fill it.
    let blank = plain_sequence(&pg, &seeded, "blank").await;
    set_field(&pg, &seeded, website, "email", json!("")).await;
    let input = json!({"sequence_id": blank, "card_id": website});
    let refused = call(&pg, &seeded, "sequence.enroll", input).await;
    assert_eq!(refused.expect_err("no address").code, "lead_email_required");

    let card = json!({
        "board_id": board, "list_id": list, "name": "Hand-made lead",
        "card_type_code": "crm_lead",
    });
    let hand_made = uuid_of(&done(&pg, &seeded, "cards.create", card).await, "id");
    set_field(
        &pg,
        &seeded,
        hand_made,
        "address",
        json!("hand@example.com"),
    )
    .await;
    set_field(&pg, &seeded, hand_made, "consent_to_contact", json!(true)).await;
    let input = json!({"sequence_id": blank, "card_id": hand_made});
    let enrolled = done(&pg, &seeded, "sequence.enroll", input).await;
    assert_eq!(enrolled["email"], json!("hand@example.com"));
}

/// The card says yes in both cases. A "no" that stands only in the typed `lead` row, or only in
/// the latest qualification, still stops every way to contact the lead.
///
/// @verify=LEADOPP.13
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_no_in_the_lead_row_or_the_latest_qualification_alone_is_enough() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let first = plain_sequence(&pg, &seeded, "First").await;
    let second = plain_sequence(&pg, &seeded, "Second").await;
    for place in ["lead row", "latest qualification"] {
        let address = format!("{}@example.com", place.replace(' ', "-"));
        let card = capture_lead(&pg, &seeded, &address, true).await;
        hand_over(&pg, &seeded, card).await;
        let input = json!({"sequence_id": first, "card_id": card});
        let enrolled = done(&pg, &seeded, "sequence.enroll", input).await;
        let step = json!({"enrollment_id": uuid_of(&enrolled, "id")});
        done(&pg, &seeded, "sequence.run_step", step.clone()).await;

        if place == "lead row" {
            sqlx::query(
                "UPDATE lead SET consent_to_contact = false, consent_recorded_at = NULL
                  WHERE card_id = $1",
            )
            .bind(card)
            .execute(&pg.super_pool)
            .await
            .expect("a lead row without consent");
        } else {
            // Qualified while consent was withdrawn; the card says yes again afterwards.
            set_field(&pg, &seeded, card, "consent_to_contact", json!(false)).await;
            let rule = json!({
                "card_id": card, "threshold": 60,
                "criteria": [{"key": "budget", "weight": 100, "passed": true, "evidence": "asked"}],
            });
            done(&pg, &seeded, "lead.qualify", rule).await;
            set_field(&pg, &seeded, card, "consent_to_contact", json!(true)).await;
        }
        let places: (bool, bool) = sqlx::query_as(
            "SELECT (SELECT consent_to_contact FROM lead WHERE card_id = $1),
                    (SELECT consent_to_contact FROM lead_qualification WHERE card_id = $1
                      ORDER BY created_at DESC, id DESC LIMIT 1)",
        )
        .bind(card)
        .fetch_one(&pg.super_pool)
        .await
        .expect("what each place says");
        assert_eq!(
            places,
            (place != "lead row", place == "lead row"),
            "only one place says no"
        );

        let message = json!({
            "recipients": [seeded.user_id], "channel_kind": "web", "body": "Call this lead",
            "lead_card_id": card,
        });
        for (action, input, code) in [
            ("sequence.run_step", step, "lead_consent_required"),
            (
                "sequence.enroll",
                json!({"sequence_id": second, "card_id": card}),
                "lead_consent_required",
            ),
            ("messages.send", message, "lead_not_consented"),
        ] {
            let refused = call(&pg, &seeded, action, input).await;
            let refused = refused.expect_err(&format!("{place}: {action}"));
            assert_eq!(refused.code, code, "{place}: {action}");
        }
    }
}
