//! #2156 — a gate older than the list window is still decidable.
//!
//! `approvals.decide` re-reads the decided gate after `record_decision_tx` to carry its
//! `created_at` into the output. That re-read searched the NEWEST-200 tenant-wide page; a
//! parentless gate (no run, card or project) older than that window was decided correctly and
//! then rolled back with `internal`, five hundred at the route. Measured live 2026-12-11: 60 of
//! 258 re-authoring gates refused this way (`the decided gate is absent from its own read
//! projection`). The re-read is now BY ID — the primary key — and this test pins it: with more
//! gates than the window, the OLDEST still decides.
//!
//! `cargo test -p conveyor-actions --test approval_window_decide`.

use crate::support;

use conveyor_actions::{ActionError, Authority, InvokeOutcome, InvokeRequest, invoke, registry};
use conveyor_auth::Role;
use conveyor_store::begin_scoped;
use serde_json::{Value, json};
use uuid::Uuid;

/// The gate the tenant declares agent-decidable, as `approvals_null_approver_email.rs` does.
const GATE: &str = "processes.publish";
const AGENT_KEY: &str = "agent";
/// More gates than the read projection's page, so the FIRST one is outside any newest-N window.
const GATES: usize = 201;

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
        trace_id: Some("trace-window-decide".to_owned()),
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

/// The regression for the defect that blocked 60 of #2156's gates: a gate outside the
/// newest-200 list window is still decidable.
///
/// The live witness for the re-authoring scenarios is the `verify-claims --outputs --live`
/// probe at the PR head; this pins the engine defect measured on 2026-12-11.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_gate_older_than_the_list_window_is_still_decidable() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a-window", "alice", "Alice").await;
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
    // The tenant declares the gate agent-decidable, so the seeded human poses every gate and
    // the machine principal decides it (the requester can never decide its own gate).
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

    // More parentless gates than the projection's page. The FIRST is the oldest and is the one
    // the pre-fix re-read could not find.
    let mut first: Option<String> = None;
    for index in 0..GATES {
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
                    "target": format!("{process}/window-{index}"),
                    "description": "May the process be published?",
                }),
            ),
        )
        .await
        .expect("the gate opens");
        if index == 0 {
            first = Some(
                requested.body["output"]["id"]
                    .as_str()
                    .expect("the gate id")
                    .to_owned(),
            );
        }
    }
    let oldest = first.expect("the first gate id");

    let mut conn = pg.owner.acquire().await.expect("owner connection");
    let agent_id =
        conveyor_store::identity::ensure_agent_principal_tx(&mut conn, seeded.tenant, AGENT_KEY)
            .await
            .expect("mint the agent principal");
    drop(conn);

    // The oldest gate, decided: pre-fix this answered 500 `internal` because the re-read
    // searched the newest-200 page and this gate was not on it.
    let decided = call(
        &pg,
        &seeded,
        request(
            agent_id,
            "agent",
            Authority::Internal,
            "approvals.decide",
            json!({
                "approval_id": oldest,
                "decision": "approve",
                "note": "the oldest gate decides",
            }),
        ),
    )
    .await
    .expect("the oldest gate decides");
    assert_eq!(decided.status, 200, "{}", decided.body);
    assert_eq!(
        decided.body["output"]["status"],
        json!("approved"),
        "{}",
        decided.body
    );

    // And the row is what the decision wrote: the by-id read and the stored state agree. The
    // read is RLS-scoped like every engine read (an unscoped owner connection sees no rows).
    let mut tx = begin_scoped(&pg.owner, seeded.tenant)
        .await
        .expect("scope the gate read-back");
    let record = conveyor_store::approval::get_approval_tx(
        &mut tx,
        seeded.tenant,
        Uuid::parse_str(&oldest).expect("the gate id is a uuid"),
    )
    .await
    .expect("the gate reads back")
    .expect("the gate exists");
    assert_eq!(
        record.approval.status,
        conveyor_domain::ApprovalStatus::Approved,
        "the oldest gate's stored status"
    );
}
