//! #1877 — a decision by an agent-kind machine principal (`app_user.email` NULL) must not turn
//! `approvals.list` into a 500.
//!
//! The decision query joined `app_user.email` and decoded it as a non-null string, so the list
//! failed with `unexpected null` the moment a machine approver had decided a gate. The column is
//! nullable: the decision is a complete fact without an address, the view's label falls back
//! from the display name to the recorded email to the principal id, and no address is invented.
//!
//! `cargo test -p conveyor-actions --test approvals_null_approver_email`.

use crate::support;

use conveyor_actions::{ActionError, Authority, InvokeOutcome, InvokeRequest, invoke, registry};
use conveyor_auth::Role;
use conveyor_store::begin_scoped;
use serde_json::{Value, json};
use uuid::Uuid;

/// The gate the tenant declares agent-decidable, as `agent_decides_gate.rs` does for #1859.
const GATE: &str = "processes.publish";
const AGENT_KEY: &str = "agent";

fn request(
    actor: Uuid,
    actor_kind: &str,
    authority: Authority,
    action: &str,
    input: Value,
) -> InvokeRequest {
    InvokeRequest {
        credential_alias: None,
        action: action.to_owned(),
        input,
        precondition: None,
        idempotency_key: None,
        approval_id: None,
        actor_id: actor,
        actor_kind: actor_kind.to_owned(),
        role: Role::Admin,
        policy: Default::default(),
        authority,
        request_id: Some(format!("rid-{action}")),
        trace_id: Some("trace-null-approver".to_owned()),
        depth: 0,
        app_key: "conveyor-test".to_owned(),
        usage: None::<conveyor_actions::UsageContext>,
    }
}

async fn call(
    pg: &support::Pg,
    seeded: &support::Seeded,
    request: InvokeRequest,
) -> Result<InvokeOutcome, ActionError> {
    invoke(&pg.runtime, registry(), seeded.tenant, request).await
}

/// @verify=APPROVERMAIL.1 — a machine-decided approval is listed: the decision is attributed
/// to an agent-kind `app_user` with a NULL email, and `approvals.list` answers 200.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_agent_approver_without_an_email_is_listed_by_principal() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    support::set_env("OPS_API_URL", "http://127.0.0.1:1");
    support::set_env("OPS_TOKEN", "");

    // What the gate judges: a process, whose owner is on the record as its maker.
    let process: Uuid = sqlx::query_scalar(
        "INSERT INTO process (tenant_id, key, title, owner_user_id)
         VALUES ($1, 'judged-process', 'The judged process', $2) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(seeded.user_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the process");
    // The seeded human poses the gate, so the machine principal is never the requester (the
    // writer's §5.4 exclusion would refuse its decision).
    let requested = call(
        &pg,
        &seeded,
        request(
            seeded.user_id,
            "user",
            Authority::Role,
            "approvals.request",
            json!({
                "gate": GATE,
                "kind": "gate",
                "target": process,
                "description": "May the process be published?",
            }),
        ),
    )
    .await
    .expect("the gate opens");
    let approval_id = requested.body["output"]["id"]
        .as_str()
        .expect("the gate id")
        .to_owned();

    // The tenant declares the gate agent-decidable; the writer's §5.4 rule admits the agent
    // decision only under this policy row.
    let mut tx = begin_scoped(&pg.owner, seeded.tenant)
        .await
        .expect("scope the gate-policy write");
    sqlx::query(
        "INSERT INTO approval_policy
             (tenant_id, action, approval, self_approval, approver_kind, conditions, updated_by)
         VALUES ($1, $2, 'required', 'forbidden', 'agent',
                 '{\"agent_role\": \"quality\"}'::jsonb, $3)",
    )
    .bind(seeded.tenant_id)
    .bind(GATE)
    .bind(seeded.user_id)
    .execute(&mut *tx)
    .await
    .expect("declare the gate agent-decidable");
    tx.commit().await.expect("commit the gate policy");

    // The store's one mint for an agent principal: `app_user.kind = 'agent'`, and the insert
    // names no email, so the column stays NULL — exactly the row the live 500 met.
    let mut conn = pg.owner.acquire().await.expect("owner connection");
    let agent_id =
        conveyor_store::identity::ensure_agent_principal_tx(&mut conn, seeded.tenant, AGENT_KEY)
            .await
            .expect("mint the agent principal");
    drop(conn);
    let email: Option<String> = sqlx::query_scalar("SELECT email FROM app_user WHERE id = $1")
        .bind(agent_id)
        .fetch_one(&pg.super_pool)
        .await
        .expect("the principal row");
    assert!(
        email.is_none(),
        "the machine principal records no email: {email:?}"
    );

    // The real decide action, attributed to the agent as the loop attributes it: `agent` kind
    // under the engine's internal authority, so `decided_by_kind` derives to `agent`.
    let decided = call(
        &pg,
        &seeded,
        request(
            agent_id,
            "agent",
            Authority::Internal,
            "approvals.decide",
            json!({
                "approval_id": approval_id,
                "decision": "approve",
                "note": "the agent approves",
            }),
        ),
    )
    .await
    .expect("the agent's decision is recorded");
    assert_eq!(decided.status, 200, "{}", decided.body);

    // The read that answered 500 while `approver_email` decoded as a non-null string.
    let listed = call(
        &pg,
        &seeded,
        request(
            seeded.user_id,
            "user",
            Authority::Role,
            "approvals.list",
            json!({"limit": 100}),
        ),
    )
    .await
    .expect("the page lists with a machine approver");
    assert_eq!(listed.status, 200, "{}", listed.body);
    let items = listed.body["output"]["items"]
        .as_array()
        .expect("the page's items");
    let row = items
        .iter()
        .find(|row| row["id"] == json!(approval_id))
        .unwrap_or_else(|| panic!("gate {approval_id} is listed: {}", listed.body));
    let decision = &row["decisions"][0];
    assert_eq!(
        decision["decided_by_kind"],
        json!("agent"),
        "the decision records the agent kind: {row}"
    );
    assert_eq!(
        decision["approver_id"],
        json!(agent_id.to_string()),
        "the approver is identifiable by principal id: {row}"
    );
    // The mint sets the display name to the principal's key; the label is that name, never an
    // invented address.
    let approver = decision["approver"]
        .as_str()
        .expect("the approver label is a string");
    assert_eq!(approver, AGENT_KEY, "the approver label: {decision}");
    assert!(
        !approver.contains('@'),
        "no email is fabricated for a machine approver: {approver}"
    );
    assert!(
        decision.get("approver_email").is_none(),
        "the view carries no invented address: {decision}"
    );
}
