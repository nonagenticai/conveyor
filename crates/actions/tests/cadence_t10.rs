//! T10 (#82) P3.5 — the T10 cadence properties hold, and the demo record is exactly one
//! mechanism: the designed approval row (SPEC_V2 §8.3; ADR 0030 §4; conveyor#2090 LIFE.15).
//!
//! The 2026-12-10 owner decision recorded in ADR 0030 §4 is that the **approval row** is the
//! demo record, raised at gate `cadences.demo` over the programme's project, not the
//! `programme_demo_credit` table. That table and the `cadences.credit_*` verbs it backs are
//! superseded by the decision; their move onto the approval row is the absorbed build
//! (GAP-2090-10), and the credit verbs are reconciled there. This test pins the record the
//! decision names and proves the old writer is not the path the record travels: after a demo is
//! recorded, exactly one `cadences.demo` approval holds it and `programme_demo_credit` stays
//! empty.
//!
//! `cargo test -p conveyor-actions --test cadence_t10`.

#[path = "support/mod.rs"]
mod support;

use conveyor_actions::{Authority, InvokeRequest, invoke, registry};
use conveyor_auth::Role;
use serde_json::{Value, json};
use uuid::Uuid;

const TOKEN: &str = "dev:alice";

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

fn text(value: &Value, field: &str) -> String {
    value[field]
        .as_str()
        .unwrap_or_else(|| panic!("{field} is not a string in {value}"))
        .to_owned()
}

async fn fixture() -> (support::Pg, support::Running, support::Seeded) {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    conveyor_store::seed::catalogue(&pg.owner)
        .await
        .expect("the catalogue seed");
    let running = support::Running::start(&pg).await;
    (pg, running, seeded)
}

async fn create_programme(running: &support::Running, name: &str) -> String {
    let (status, body) = running
        .invoke(
            "programmes.create",
            TOKEN,
            json!({"name": name}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    text(output(&body), "id")
}

async fn create_cadence(running: &support::Running, programme: &str, kind: &str) -> String {
    let (status, body) = running
        .invoke(
            "cadences.create",
            TOKEN,
            json!({"programme_id": programme, "kind": kind, "period": "PI-2027.1"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    text(output(&body), "id")
}

async fn create_project(running: &support::Running) -> String {
    let (status, body) = running
        .invoke(
            "projects.create",
            TOKEN,
            json!({"title": "T10 demo", "project_type_code": "delivery"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    text(output(&body), "id")
}

async fn create_deliverable(running: &support::Running, project: &str) -> (String, i64) {
    let (status, body) = running
        .invoke(
            "wbs.create",
            TOKEN,
            json!({
                "project_id": project,
                "kind": "deliverable",
                "title": "The increment",
                "business_value": 3,
                "time_criticality": 2,
                "risk_reduction": 1,
                "job_size": 2,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let out = output(&body);
    (text(out, "id"), out["version"].as_i64().expect("a version"))
}

async fn accept(running: &support::Running, deliverable: &str, version: i64, evidence: Value) {
    let etag = format!("\"{version}\"");
    let (status, body) = running
        .invoke(
            "wbs.update",
            TOKEN,
            json!({"id": deliverable, "status": "accepted", "evidence": evidence}),
            Some(&etag),
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
}

/// An engine-lane request: the deciding person's identity, not the requester's.
fn engine_request(actor: Uuid, action: &str, input: Value) -> InvokeRequest {
    InvokeRequest {
        action: action.to_owned(),
        input,
        precondition: None,
        idempotency_key: None,
        approval_id: None,
        actor_id: actor,
        actor_kind: "user".to_owned(),
        role: Role::Admin,
        policy: Default::default(),
        authority: Authority::Internal,
        credential_alias: None,
        request_id: Some(format!("rid-{action}")),
        trace_id: Some(format!("trace-{action}")),
        depth: 0,
        app_key: "conveyor-test".to_owned(),
        usage: None::<conveyor_actions::UsageContext>,
    }
}

/// @verify=LIFE.15
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_t10_cadence_properties_hold() {
    let (pg, running, seeded) = fixture().await;
    let programme = create_programme(&running, "T10 cadence").await;
    let cadence = create_cadence(&running, &programme, "demo").await;
    let project = create_project(&running).await;
    let (deliverable, version) = create_deliverable(&running, &project).await;
    accept(
        &running,
        &deliverable,
        version,
        json!(["review:demo-evidence"]),
    )
    .await;

    // The demo record: the designed approval row at gate `cadences.demo` (ADR 0030 §4).
    let (status, body) = running
        .invoke(
            "approvals.request",
            TOKEN,
            json!({
                "project_id": project,
                "gate": "cadences.demo",
                "kind": "demo",
                "description": format!(
                    "the demo {cadence} credits deliverable {deliverable} on its evidence"
                ),
                "proposed_answer": "credit",
            }),
            None,
            None,
            None,
        )
        .await;
    assert!(
        status == 200 || status == 201,
        "the demo record opens: {status} {body}"
    );
    let approval = Uuid::parse_str(&text(output(&body), "id")).expect("the approval id");

    // The demo is decided by a person other than the requester; the row is the record.
    let reviewer = support::reviewer_id(&pg).await;
    let outcome = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        engine_request(
            reviewer,
            "approvals.decide",
            json!({
                "approval_id": approval,
                "decision": "approve",
                "note": "the deliverable exhibited its evidence at the demo",
            }),
        ),
    )
    .await
    .unwrap_or_else(|error| panic!("the demo decision was refused: {}", error.detail));
    assert!(
        outcome.body["output"]["id"].is_string(),
        "the decision returns the record: {}",
        outcome.body
    );

    // Exactly one mechanism: one approved `cadences.demo` row, carrying the cadence and the
    // deliverable, and gate vocabulary registered by the insert trigger.
    let rows: Vec<(String, String, Value)> = sqlx::query_as(
        "SELECT gate, status, meta FROM approval
          WHERE tenant_id = $1 AND gate = 'cadences.demo'",
    )
    .bind(seeded.tenant_id)
    .fetch_all(&pg.super_pool)
    .await
    .expect("read the demo record");
    assert_eq!(rows.len(), 1, "one demo record per demo: {rows:?}");
    assert_eq!(rows[0].1, "approved", "the demo record is decided");
    let meta = rows[0].2.to_string();
    assert!(
        meta.contains(&deliverable) && meta.contains(&cadence),
        "the record names the credited deliverable and its demo: {meta}"
    );
    let gates: i64 =
        sqlx::query_scalar("SELECT count(*) FROM gate_kind WHERE key = 'cadences.demo'")
            .fetch_one(&pg.super_pool)
            .await
            .expect("read the gate vocabulary");
    assert_eq!(gates, 1, "the demo gate is one enumerated gate");

    // The superseded writer is not the record's path: no `programme_demo_credit` row exists.
    let legacy: i64 =
        sqlx::query_scalar("SELECT count(*) FROM programme_demo_credit WHERE tenant_id = $1")
            .bind(seeded.tenant_id)
            .fetch_one(&pg.super_pool)
            .await
            .expect("count the superseded credits");
    assert_eq!(
        legacy, 0,
        "the record travels the approval row; programme_demo_credit is superseded (ADR 0030 §4)"
    );

    running.shutdown().await;
}
