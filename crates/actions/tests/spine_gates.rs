//! The three v1 conformance P0s in one place — the gates that were caller-opt-in or
//! self-declared, each proved through the action surface against real Postgres:
//!
//! * `v1-p5-1` — a gate with no evidence is refused; the only override is a recorded waiver
//!   reason, never a caller's boolean (`pm.route_gate`);
//! * `v1-w2c-3` — a baseline advances only through a change whose `change` GATE is approved,
//!   not through a register row that says `status = 'approved'` (`baselines.take`,
//!   `registers.create`);
//! * `v1-w2b-2` — a programme-bound project whose programme HAS a tranche plan but no row for
//!   the project's tranche cannot start; a programme with no tranche plan keeps its legacy
//!   allowance (`projects.execute`).
//! * `v1-tr2-1` — a `pause` review froze every project in the tranche with no way back; a
//!   human-approved `tranche.resume` gate naming the tranche moves it to `in_review`
//!   (`tranches.resume`), a compliant project can then close, and the resumed tranche records
//!   the second, dated review that authorises its successor.
//! * `v1-tr2-2` — a tranche review is refused unless its evidence names the snapshot it judged
//!   (`snapshot_sha` or `snapshot.git_sha`, 40-hex), and the accepted hash is recorded under
//!   the flat `snapshot_sha` every stored review carries (`tranches.review`).
//! * `v1-p5-3` — a change's `meta.impact` is a real §5.5 scope/schedule/cost/risk block: `{}`
//!   is refused on create AND on an update that replaces `meta` (`registers.create`,
//!   `registers.update`).
//! * `v1-w1a-3` — a change is approved by its `change` gate's decision, never a `registers.update`
//!   status write; the guard reads the approval row, not the register's self-declared status.
//!
//! The harness is `support::Pg::fresh()` plus a direct `InvokeRequest` as a real seeded actor
//! (`seeded.user_id`), the same shape `ops_write.rs` uses.
//!
//! `rbuild -- test -p conveyor-actions --test spine_gates`.

use crate::support;

use conveyor_actions::spine::TRANCHE_RESUME_GATE;
use conveyor_actions::{Authority, InvokeRequest, Precondition, invoke, registry};
use conveyor_auth::Role;
use serde_json::{Value, json};
use uuid::Uuid;

fn request(actor: Uuid, action: &str, input: Value) -> InvokeRequest {
    InvokeRequest {
        credential_alias: None,
        action: action.to_owned(),
        input,
        precondition: None,
        idempotency_key: None,
        approval_id: None,
        actor_id: actor,
        actor_kind: "user".to_owned(),
        role: Role::Admin,
        policy: Default::default(),
        authority: Authority::Role,
        request_id: Some("rid-spine-gates".to_owned()),
        trace_id: Some("trace-spine-gates".to_owned()),
        depth: 0,
        app_key: "conveyor-test".to_owned(),
        usage: None::<conveyor_actions::UsageContext>,
    }
}

async fn fixture() -> (support::Pg, support::Seeded) {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    (pg, seeded)
}

/// The PM job rows `pm.route_gate`'s binding check reads: an active `pm` position, its published
/// release, and one active `procedure` binding pinning that release (the api suite's fixture).
async fn seed_pm_binding(pg: &support::Pg, tenant_id: Uuid) -> Uuid {
    let industry: Uuid = sqlx::query_scalar(
        "INSERT INTO industry (tenant_id, key, name) VALUES ($1, 'software', 'Software')
         RETURNING id",
    )
    .bind(tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("seed the industry");
    let process: Uuid = sqlx::query_scalar(
        "INSERT INTO process (tenant_id, key, title)
         VALUES ($1, 'pm_delivery', 'PM delivery') RETURNING id",
    )
    .bind(tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("seed the process");
    let job: Uuid = sqlx::query_scalar(
        "INSERT INTO job_catalogue
             (tenant_id, job_key, industry_id, family, title, status, definition)
         VALUES ($1, 'pm', $2, 'delivery', 'Project manager', 'active', '{}'::jsonb)
         RETURNING id",
    )
    .bind(tenant_id)
    .bind(industry)
    .fetch_one(&pg.super_pool)
    .await
    .expect("seed the PM job");
    let release_hash = "a".repeat(64);
    let release: Uuid = sqlx::query_scalar(
        "INSERT INTO job_release (tenant_id, job_id, release_hash, release_snapshot)
         VALUES ($1, $2, $3, '{}'::jsonb) RETURNING id",
    )
    .bind(tenant_id)
    .bind(job)
    .bind(&release_hash)
    .fetch_one(&pg.super_pool)
    .await
    .expect("seed the PM release");
    sqlx::query_scalar(
        "INSERT INTO job_binding
             (tenant_id, job_id, release_id, release_hash, release_snapshot,
              process_id, executor_kind, status)
         VALUES ($1, $2, $3, $4, '{}'::jsonb, $5, 'procedure', 'active')
         RETURNING id",
    )
    .bind(tenant_id)
    .bind(job)
    .bind(release)
    .bind(&release_hash)
    .bind(process)
    .fetch_one(&pg.super_pool)
    .await
    .expect("seed the PM binding")
}

/// One project row, active, optionally bound to a programme. Raw SQL: these tests are about the
/// gates, not about `projects.create`'s own validation.
async fn project(pg: &support::Pg, tenant_id: Uuid, programme: Option<Uuid>, meta: Value) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO project (tenant_id, key, name, status, programme_id, meta)
         VALUES ($1, $2, 'Gate project', 'active', $3, $4) RETURNING id",
    )
    .bind(tenant_id)
    .bind(format!("GATE-{}", Uuid::now_v7().simple()))
    .bind(programme)
    .bind(meta)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the project")
}

/// An already-approved scope baseline — what `resolve_evidence` accepts and what
/// `latest_approved_baseline_tx` finds.
async fn approved_baseline(
    pg: &support::Pg,
    tenant_id: Uuid,
    project_id: Uuid,
    user: Uuid,
) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO project_baseline
             (tenant_id, project_id, kind, snapshot, taken_by, approved_by)
         VALUES ($1, $2, 'scope', '{}'::jsonb, $3, $3) RETURNING id",
    )
    .bind(tenant_id)
    .bind(project_id)
    .bind(user)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the approved baseline")
}

async fn approval_count(pg: &support::Pg, tenant_id: Uuid) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM approval WHERE tenant_id = $1")
        .bind(tenant_id)
        .fetch_one(&pg.super_pool)
        .await
        .expect("count approvals")
}

/// v1-p5-1 — no evidence, no gate. The caller's old `require_evidence: false` opt-out is not an
/// override any more: it is ignored by the input contract, and the refusal writes no row.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_evidence_less_gate_is_refused() {
    let (pg, seeded) = fixture().await;
    let binding = seed_pm_binding(&pg, seeded.tenant_id).await;
    let project = project(&pg, seeded.tenant_id, None, json!({})).await;

    let error = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request(
            seeded.user_id,
            "pm.route_gate",
            json!({
                "job_binding_id": binding,
                "project_id": project,
                "gate": "deploy",
                "kind": "gate",
                "evidence": [],
                // The v1 bypass: a per-call flag said to turn the rule off. It no longer can.
                "require_evidence": false,
            }),
        ),
    )
    .await
    .expect_err("a gate with no evidence must be refused");

    assert_eq!(error.status, 422, "{}", error.detail);
    assert_eq!(error.code, "gate_evidence_missing", "{}", error.detail);
    assert_eq!(
        approval_count(&pg, seeded.tenant_id).await,
        0,
        "the refused gate opened an approval row"
    );
}

/// v1-p5-1 — the gate that names its evidence opens, and the evidence is stored on it.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_gate_with_evidence_opens() {
    let (pg, seeded) = fixture().await;
    let binding = seed_pm_binding(&pg, seeded.tenant_id).await;
    let project = project(&pg, seeded.tenant_id, None, json!({})).await;
    let baseline = approved_baseline(&pg, seeded.tenant_id, project, seeded.user_id).await;

    let outcome = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request(
            seeded.user_id,
            "pm.route_gate",
            json!({
                "job_binding_id": binding,
                "project_id": project,
                "gate": "deploy",
                "kind": "gate",
                "evidence": [{"kind": "baseline", "id": baseline}],
            }),
        ),
    )
    .await
    .expect("an evidenced gate opens");

    assert_eq!(outcome.status, 201, "{}", outcome.body);
    let approval_id: Uuid = outcome.body["output"]["approval_id"]
        .as_str()
        .and_then(|raw| Uuid::parse_str(raw).ok())
        .unwrap_or_else(|| panic!("no approval id: {}", outcome.body));
    let meta: Value =
        sqlx::query_scalar("SELECT meta FROM approval WHERE tenant_id = $1 AND id = $2")
            .bind(seeded.tenant_id)
            .bind(approval_id)
            .fetch_one(&pg.super_pool)
            .await
            .expect("read the routed gate");
    assert_eq!(
        meta["evidence"],
        json!([{"kind": "baseline", "id": baseline.to_string()}]),
        "the resolved evidence is stored on the gate: {meta}"
    );
}

/// v1-p5-1 — the only override is an explicit reason, and it is recorded on the approval.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_explicit_evidence_waiver_is_recorded() {
    let (pg, seeded) = fixture().await;
    let binding = seed_pm_binding(&pg, seeded.tenant_id).await;
    let project = project(&pg, seeded.tenant_id, None, json!({})).await;

    let reason = "the first deploy has no release artefact to cite yet";
    let outcome = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request(
            seeded.user_id,
            "pm.route_gate",
            json!({
                "job_binding_id": binding,
                "project_id": project,
                "gate": "deploy",
                "kind": "gate",
                "evidence": [],
                "evidence_waiver": reason,
            }),
        ),
    )
    .await
    .expect("a recorded waiver opens the gate");

    assert_eq!(outcome.status, 201, "{}", outcome.body);
    let approval_id: Uuid = outcome.body["output"]["approval_id"]
        .as_str()
        .and_then(|raw| Uuid::parse_str(raw).ok())
        .unwrap_or_else(|| panic!("no approval id: {}", outcome.body));
    let meta: Value =
        sqlx::query_scalar("SELECT meta FROM approval WHERE tenant_id = $1 AND id = $2")
            .bind(seeded.tenant_id)
            .bind(approval_id)
            .fetch_one(&pg.super_pool)
            .await
            .expect("read the routed gate");
    assert_eq!(
        meta["evidence_waiver"],
        json!(reason),
        "the override is a row the governance audit reads: {meta}"
    );
}

/// v1-w2c-3 — a register row that declares itself `approved` is not an approval: the baseline
/// guard reads the `change` gate, so the re-baseline is refused and no baseline is written.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_self_declared_approved_change_cannot_advance_a_baseline() {
    let (pg, seeded) = fixture().await;
    let project = project(&pg, seeded.tenant_id, None, json!({})).await;
    let baseline = approved_baseline(&pg, seeded.tenant_id, project, seeded.user_id).await;
    // The bypass the finding names: any `portfolio:write` caller can write the status directly
    // (through a raw route, a migration, or before `registers.create` refused it).
    let change: Uuid = sqlx::query_scalar(
        "INSERT INTO project_register_item
             (tenant_id, project_id, kind, title, status, baseline_ref, meta)
         VALUES ($1, $2, 'change', 'Move the gate', 'approved', $3,
                 '{\"impact\": {\"scope\": \"the gate moves\"}}'::jsonb)
         RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(project)
    .bind(baseline)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the self-declared approved change");

    let error = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request(
            seeded.user_id,
            "baselines.take",
            json!({"project_id": project, "kind": "scope", "change_id": change}),
        ),
    )
    .await
    .expect_err("a row's status is not an approval");

    assert_eq!(error.status, 409, "{}", error.detail);
    assert_eq!(error.code, "change_request_invalid", "{}", error.detail);
    let baselines: i64 =
        sqlx::query_scalar("SELECT count(*) FROM project_baseline WHERE project_id = $1")
            .bind(project)
            .fetch_one(&pg.super_pool)
            .await
            .expect("count baselines");
    assert_eq!(baselines, 1, "the refused re-baseline wrote a row");
}

/// v1-w2c-3, the other half — an approved `change` GATE is what authorises the new baseline.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_approved_change_gate_advances_the_baseline() {
    let (pg, seeded) = fixture().await;
    let project = project(&pg, seeded.tenant_id, None, json!({})).await;
    let baseline = approved_baseline(&pg, seeded.tenant_id, project, seeded.user_id).await;
    let change: Uuid = sqlx::query_scalar(
        "INSERT INTO project_register_item
             (tenant_id, project_id, kind, title, status, baseline_ref, meta)
         VALUES ($1, $2, 'change', 'Move the gate', 'open', $3,
                 '{\"impact\": {\"scope\": \"the gate moves\"}}'::jsonb)
         RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(project)
    .bind(baseline)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the change");
    // The decision the real decide path writes: an approved `change` gate naming the change.
    sqlx::query(
        "INSERT INTO approval (tenant_id, project_id, gate, kind, status, requested_by, meta)
         VALUES ($1, $2, 'change', 'pm', 'approved', $3, $4)",
    )
    .bind(seeded.tenant_id)
    .bind(project)
    .bind(seeded.user_id)
    .bind(json!({"change_id": change.to_string()}))
    .execute(&pg.super_pool)
    .await
    .expect("insert the approved change gate");

    let outcome = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request(
            seeded.user_id,
            "baselines.take",
            json!({"project_id": project, "kind": "scope", "change_id": change}),
        ),
    )
    .await
    .expect("an approved change gate authorises the re-baseline");
    assert_eq!(outcome.status, 201, "{}", outcome.body);
}

/// v1-change-1: the `change` gate requested through the product names the change it decides.
///
/// Before the fix `approvals.request` had no `change_id` and wrote no `meta.change_id`, so
/// `approved_change_for_baseline_tx` could never join an approved gate to its change. This test
/// drives the request path the earlier tests bypassed with a direct SQL insert.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_change_gate_request_carries_the_change_it_authorises() {
    let (pg, seeded) = fixture().await;
    let project = project(&pg, seeded.tenant_id, None, json!({})).await;
    let baseline = approved_baseline(&pg, seeded.tenant_id, project, seeded.user_id).await;
    let change: Uuid = sqlx::query_scalar(
        "INSERT INTO project_register_item
             (tenant_id, project_id, kind, title, status, baseline_ref, meta)
         VALUES ($1, $2, 'change', 'Move the gate', 'open', $3,
                 '{\"impact\": {\"scope\": \"the gate moves\"}}'::jsonb)
         RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(project)
    .bind(baseline)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the change");
    let outcome = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request(
            seeded.user_id,
            "approvals.request",
            json!({
                "project_id": project,
                "gate": "change",
                "kind": "pm",
                "change_id": change,
                "description": "Approve the change",
            }),
        ),
    )
    .await
    .expect("a change gate is requested");
    assert_eq!(outcome.status, 200, "{}", outcome.body);
    let approval: Uuid = serde_json::from_value(outcome.body["output"]["id"].clone())
        .expect("the request returns the approval id");
    let meta: Value =
        sqlx::query_scalar("SELECT meta FROM approval WHERE tenant_id = $1 AND id = $2")
            .bind(seeded.tenant_id)
            .bind(approval)
            .fetch_one(&pg.super_pool)
            .await
            .expect("read the gate");
    assert_eq!(
        meta.get("change_id").and_then(Value::as_str),
        Some(change.to_string().as_str()),
        "the gate must carry the change it authorises: {meta}",
    );
}

/// v1-w2c-3, the source — `registers.create` refuses to manufacture `approved` on a change.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_register_cannot_be_born_approved() {
    let (pg, seeded) = fixture().await;
    let project = project(&pg, seeded.tenant_id, None, json!({})).await;

    let error = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request(
            seeded.user_id,
            "registers.create",
            json!({
                "project_id": project,
                "kind": "change",
                "title": "Move the gate",
                "status": "approved",
            }),
        ),
    )
    .await
    .expect_err("a change cannot be born approved");

    assert_eq!(error.status, 422, "{}", error.detail);
    assert_eq!(error.errors[0].field, "status", "{:?}", error.errors);
    assert_eq!(
        error.errors[0].code, "approval_gate_only",
        "{:?}",
        error.errors
    );
}

// ── v1-p5-3 — a change carries a real impact analysis, not a placeholder ────────────────

/// The code the store and the domain answer when the §5.5 block is absent or empty.
fn assert_impact_missing(error: &conveyor_actions::ActionError) {
    assert_eq!(error.status, 422, "{}", error.detail);
    assert_eq!(error.errors.len(), 1, "{:?}", error.errors);
    assert_eq!(error.errors[0].field, "impact", "{:?}", error.errors);
    assert_eq!(
        error.errors[0].code, "change_impact_missing",
        "{:?}",
        error.errors
    );
}

/// v1-p5-3 — an impact block carrying no non-null scope/schedule/cost/risk analysis is refused:
/// `{}`, a JSON null block, a scalar, an array, a null-valued key and a missing block all fail,
/// and the same change with a scope delta is created.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_change_with_no_impact_analysis_is_refused() {
    let (pg, seeded) = fixture().await;
    let project = project(&pg, seeded.tenant_id, None, json!({})).await;
    let baseline = approved_baseline(&pg, seeded.tenant_id, project, seeded.user_id).await;

    for (label, meta) in [
        ("empty object", json!({"impact": {}})),
        ("JSON null block", json!({"impact": null})),
        ("scalar block", json!({"impact": 3})),
        ("array block", json!({"impact": [1]})),
        ("null-valued key", json!({"impact": {"scope": null}})),
        ("no block at all", json!({})),
    ] {
        let error = invoke(
            &pg.runtime,
            registry(),
            seeded.tenant,
            request(
                seeded.user_id,
                "registers.create",
                json!({
                    "project_id": project,
                    "kind": "change",
                    "title": "Move the gate",
                    "baseline_ref": baseline,
                    "meta": meta,
                }),
            ),
        )
        .await
        .expect_err(label);
        assert_impact_missing(&error);
    }
    let rows: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM project_register_item WHERE tenant_id = $1 AND kind = 'change'",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("count the refused change");
    assert_eq!(rows, 0, "the refused create wrote a change row");

    // The second lock is the DB CHECK: a raw insert that bypasses the store is refused too, so
    // the schema itself cannot hold a change whose block is empty or whose only key is null.
    for block in ["{}", "{\"scope\": null}"] {
        let direct = sqlx::query(
            "INSERT INTO project_register_item
                 (tenant_id, project_id, kind, title, baseline_ref, meta)
             VALUES ($1, $2, 'change', 'Bypass the store', $3,
                     jsonb_build_object('impact', $4::jsonb))",
        )
        .bind(seeded.tenant_id)
        .bind(project)
        .bind(baseline)
        .bind(block)
        .execute(&pg.super_pool)
        .await;
        assert!(
            direct.is_err(),
            "the DB CHECK accepted impact {block}: {direct:?}"
        );
    }

    let outcome = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request(
            seeded.user_id,
            "registers.create",
            json!({
                "project_id": project,
                "kind": "change",
                "title": "Move the gate",
                "baseline_ref": baseline,
                "meta": {"impact": {"scope": "a deliverable moves"}},
            }),
        ),
    )
    .await
    .expect("a change with a scope delta is a change");

    assert_eq!(outcome.status, 201, "{}", outcome.body);
    assert_eq!(
        outcome.body["output"]["meta"]["impact"],
        json!({"scope": "a deliverable moves"}),
        "{}",
        outcome.body
    );
}

/// v1-p5-3 — the `meta` an update replaces is validated too: stripping the block is refused and
/// the stored row (meta and version) does not move.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_change_impact_cannot_be_stripped_by_an_update() {
    let (pg, seeded) = fixture().await;
    let project = project(&pg, seeded.tenant_id, None, json!({})).await;
    let baseline = approved_baseline(&pg, seeded.tenant_id, project, seeded.user_id).await;

    let created = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request(
            seeded.user_id,
            "registers.create",
            json!({
                "project_id": project,
                "kind": "change",
                "title": "Move the gate",
                "baseline_ref": baseline,
                "meta": {"impact": {"scope": "a deliverable moves"}},
            }),
        ),
    )
    .await
    .expect("create the valid change");
    assert_eq!(created.status, 201, "{}", created.body);
    let change: Uuid = created.body["output"]["id"]
        .as_str()
        .and_then(|raw| Uuid::parse_str(raw).ok())
        .unwrap_or_else(|| panic!("no change id: {}", created.body));
    let version = created.body["output"]["version"]
        .as_i64()
        .unwrap_or_else(|| panic!("no change version: {}", created.body));

    let mut update = request(
        seeded.user_id,
        "registers.update",
        json!({"id": change, "meta": {"impact": {}}}),
    );
    update.precondition = Some(Precondition::Version(version));
    let error = invoke(&pg.runtime, registry(), seeded.tenant, update)
        .await
        .expect_err("an update cannot strip a change's impact analysis");
    assert_impact_missing(&error);

    let stored: Value = sqlx::query_scalar(
        "SELECT meta FROM project_register_item WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(change)
    .fetch_one(&pg.super_pool)
    .await
    .expect("read the change's meta");
    assert_eq!(
        stored,
        json!({"impact": {"scope": "a deliverable moves"}}),
        "the refused update replaced the stored meta"
    );
    let current: i64 = sqlx::query_scalar(
        "SELECT version FROM project_register_item WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(change)
    .fetch_one(&pg.super_pool)
    .await
    .expect("read the change's version");
    assert_eq!(current, version, "the refused update bumped the version");
}

/// v1-w1a-3 — a change's `approved` status is the `change` gate's decision, never a register
/// write: `registers.update` refuses it and the row does not move. (`registers.create`'s refusal
/// is `a_register_cannot_be_born_approved`; the approved-gate path is
/// `an_approved_change_gate_advances_the_baseline`.)
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_change_status_cannot_be_written_approved() {
    let (pg, seeded) = fixture().await;
    let project = project(&pg, seeded.tenant_id, None, json!({})).await;
    let baseline = approved_baseline(&pg, seeded.tenant_id, project, seeded.user_id).await;
    let created = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request(
            seeded.user_id,
            "registers.create",
            json!({
                "project_id": project,
                "kind": "change",
                "title": "Move the gate",
                "baseline_ref": baseline,
                "meta": {"impact": {"scope": "a deliverable moves"}},
            }),
        ),
    )
    .await
    .expect("create the change");
    assert_eq!(created.status, 201, "{}", created.body);
    let change: Uuid = created.body["output"]["id"]
        .as_str()
        .and_then(|raw| Uuid::parse_str(raw).ok())
        .unwrap_or_else(|| panic!("no change id: {}", created.body));
    let version = created.body["output"]["version"]
        .as_i64()
        .unwrap_or_else(|| panic!("no change version: {}", created.body));

    let mut update = request(
        seeded.user_id,
        "registers.update",
        json!({"id": change, "status": "approved"}),
    );
    update.precondition = Some(Precondition::Version(version));
    let error = invoke(&pg.runtime, registry(), seeded.tenant, update)
        .await
        .expect_err("a status write cannot approve a change");
    assert_eq!(error.status, 422, "{}", error.detail);
    assert_eq!(error.errors.len(), 1, "{:?}", error.errors);
    assert_eq!(error.errors[0].field, "status", "{:?}", error.errors);
    assert_eq!(
        error.errors[0].code, "approval_gate_only",
        "{:?}",
        error.errors
    );

    let (status, current): (String, i64) = sqlx::query_as(
        "SELECT status, version FROM project_register_item WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(change)
    .fetch_one(&pg.super_pool)
    .await
    .expect("read the refused change");
    assert_eq!(status, "open", "the refused update approved the change");
    assert_eq!(current, version, "the refused update bumped the version");
}

/// v1-w2b-2 — the programme HAS a tranche plan, but no row for the project's tranche (1).
/// The project cannot start; before the fix the empty lookup read as "authorised".
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_project_outside_its_programme_tranche_plan_cannot_start() {
    let (pg, seeded) = fixture().await;
    let programme: Uuid =
        sqlx::query_scalar("INSERT INTO programme (tenant_id, name) VALUES ($1, 'P') RETURNING id")
            .bind(seeded.tenant_id)
            .fetch_one(&pg.super_pool)
            .await
            .expect("insert the programme");
    // A plan exists — tranche 0 — but the project has no tranche assignment (`tranche_id` is
    // null and it names no `meta.tranche`), so the gate finds no row for it. That is an
    // undeclared tranche, not an ungoverned programme.
    sqlx::query(
        "INSERT INTO programme_tranche (tenant_id, programme_id, number)
         VALUES ($1, $2, 0)",
    )
    .bind(seeded.tenant_id)
    .bind(programme)
    .execute(&pg.super_pool)
    .await
    .expect("insert tranche 0");
    let project = project(&pg, seeded.tenant_id, Some(programme), json!({})).await;

    let error = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request(
            seeded.user_id,
            "projects.execute",
            json!({"project_id": project}),
        ),
    )
    .await
    .expect_err("a project in an undeclared tranche cannot start");

    assert_eq!(error.status, 409, "{}", error.detail);
    assert_eq!(error.code, "tranche_not_authorised", "{}", error.detail);
    let runs: i64 = sqlx::query_scalar("SELECT count(*) FROM run WHERE project_id = $1")
        .bind(project)
        .fetch_one(&pg.super_pool)
        .await
        .expect("count runs");
    assert_eq!(runs, 0, "the refused start created a run");
}

// ── v1-tr2-1 — a paused tranche has a resume path ─────────────────────────────────────────

const TOKEN: &str = "dev:alice";
const REVIEWER: &str = "dev:reviewer";
/// The fixed commit id every review fixture names as the snapshot it judged (v1-tr2-2).
const SNAPSHOT_SHA: &str = "0123456789abcdef0123456789abcdef01234567";

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

fn text(value: &Value, field: &str) -> String {
    value[field]
        .as_str()
        .unwrap_or_else(|| panic!("{field} is not a string in {value}"))
        .to_owned()
}

/// The review/delegation fixture: a seeded tenant and the real HTTP app, because the pause is
/// produced by the real `tranches.review` action (its gate and its P0 delegation are real rows).
async fn running_fixture() -> (support::Pg, support::Running, support::Seeded) {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    conveyor_store::seed::catalogue(&pg.owner)
        .await
        .expect("the catalogue seed");
    let running = support::Running::start(&pg).await;
    (pg, running, seeded)
}

/// A programme and one tranche, created by raw SQL: these tests are about the state transition,
/// not `tranches.create`'s validation. The name is unique per call because a tenant's programme
/// names are unique, and one test may need two programmes.
async fn programme_and_tranche(pg: &support::Pg, tenant_id: Uuid, state: &str) -> (Uuid, Uuid) {
    let programme: Uuid =
        sqlx::query_scalar("INSERT INTO programme (tenant_id, name) VALUES ($1, $2) RETURNING id")
            .bind(tenant_id)
            .bind(format!("P {}", Uuid::now_v7()))
            .fetch_one(&pg.super_pool)
            .await
            .expect("insert the programme");
    let tranche: Uuid = sqlx::query_scalar(
        "INSERT INTO programme_tranche (tenant_id, programme_id, number, state)
         VALUES ($1, $2, 0, $3) RETURNING id",
    )
    .bind(tenant_id)
    .bind(programme)
    .bind(state)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the tranche");
    (programme, tranche)
}

/// Submit a tranche review through the real `tranches.review` action: a review gate decided by
/// the distinct reviewer, the published delegation, and the evidence §8.3 requires — pinned to
/// [`SNAPSHOT_SHA`] (v1-tr2-2). Raw SQL for this transition would hide the defect's own setup.
async fn try_review_tranche(
    pg: &support::Pg,
    running: &support::Running,
    seeded: &support::Seeded,
    tranche: Uuid,
    decision: &str,
    delegation: &str,
) -> Result<conveyor_actions::InvokeOutcome, conveyor_actions::ActionError> {
    let mut evidence = support::tranche_review_evidence(pg, seeded, tranche).await;
    evidence["snapshot_sha"] = json!(SNAPSHOT_SHA);
    try_review_tranche_with_evidence(pg, running, seeded, tranche, decision, delegation, evidence)
        .await
}

/// Submit a tranche review with caller-supplied evidence (the snapshot-identity cases).
/// Link the continue review a tranche's authorisation requires (T10's MSP order).
async fn authorise_tranche(pg: &support::Pg, seeded: &support::Seeded, tranche: Uuid) -> Uuid {
    let review: Uuid = sqlx::query_scalar(
        "INSERT INTO programme_tranche_review (tenant_id, tranche_id, decision, evidence,
                                               reviewed_by)
         VALUES ($1, $2, 'continue', '{\"acceptance\": \"fixture\"}'::jsonb, $3)
         RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(tranche)
    .bind(seeded.user_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the tranche review");
    sqlx::query(
        "UPDATE programme_tranche SET authorisation_review_id = $2 WHERE tenant_id = $1 AND id = $3",
    )
    .bind(seeded.tenant_id)
    .bind(review)
    .bind(tranche)
    .execute(&pg.super_pool)
    .await
    .expect("link the tranche review");
    review
}

async fn try_review_tranche_with_evidence(
    pg: &support::Pg,
    running: &support::Running,
    seeded: &support::Seeded,
    tranche: Uuid,
    decision: &str,
    delegation: &str,
    evidence: Value,
) -> Result<conveyor_actions::InvokeOutcome, conveyor_actions::ActionError> {
    let programme: Uuid = sqlx::query_scalar(
        "SELECT programme_id FROM programme_tranche WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(tranche)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the tranche's programme");
    let document = support::tranche_review_document(running, TOKEN, &programme.to_string()).await;
    let input = json!({
        "id": tranche,
        "decision": decision,
        "delegation_ref": delegation,
        "document_id": document,
        "evidence": evidence
    });
    let gate = support::review_gate(running, TOKEN, &input).await;
    let mut review = request(seeded.user_id, "tranches.review", input);
    review.approval_id = Some(gate);
    invoke(&pg.runtime, registry(), seeded.tenant, review).await
}

/// Record a tranche review and assert it landed.
async fn review_tranche(
    pg: &support::Pg,
    running: &support::Running,
    seeded: &support::Seeded,
    tranche: Uuid,
    decision: &str,
    delegation: &str,
) {
    let outcome = try_review_tranche(pg, running, seeded, tranche, decision, delegation)
        .await
        .expect("the tranche review");
    assert_eq!(outcome.status, 200, "{}", outcome.body);
}

/// Record the tranche's `pause` through the real action and assert it landed.
async fn pause_tranche(
    pg: &support::Pg,
    running: &support::Running,
    seeded: &support::Seeded,
    tranche: Uuid,
    delegation: &str,
) {
    review_tranche(pg, running, seeded, tranche, "pause", delegation).await;
    assert_eq!(
        tranche_state(pg, seeded.tenant_id, tranche).await,
        "paused",
        "the pause review pauses the tranche"
    );
}

/// An approval row in the given state, with one decision row when asked. The gates under test
/// are fixtures, not the transition: the resume's gate identity is what the action reads.
async fn gate_approval(
    pg: &support::Pg,
    tenant_id: Uuid,
    gate: &str,
    status: &str,
    target: &str,
    decision: Option<(&str, &str)>,
) -> Uuid {
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO approval (tenant_id, gate, kind, status, meta)
         VALUES ($1, $2, 'gate', $3, jsonb_build_object('target', $4::text))
         RETURNING id",
    )
    .bind(tenant_id)
    .bind(gate)
    .bind(status)
    .bind(target.to_owned())
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the approval");
    if let Some((decision, kind)) = decision {
        sqlx::query(
            "INSERT INTO approval_decision
                 (tenant_id, approval_id, approver_id, decision, decided_by_kind)
             VALUES ($1, $2, $3, $4, $5)",
        )
        .bind(tenant_id)
        .bind(id)
        .bind(support::reviewer_id(pg).await)
        .bind(decision)
        .bind(kind)
        .execute(&pg.super_pool)
        .await
        .expect("insert the approval decision");
    }
    id
}

fn resume_request(actor: Uuid, tranche: Uuid, approval: Uuid, note: Option<&str>) -> InvokeRequest {
    request(
        actor,
        "tranches.resume",
        json!({"tranche_id": tranche, "approval_id": approval, "note": note}),
    )
}

async fn refused_resume(
    pg: &support::Pg,
    seeded: &support::Seeded,
    tranche: Uuid,
    approval: Uuid,
) -> conveyor_actions::ActionError {
    invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        resume_request(seeded.user_id, tranche, approval, None),
    )
    .await
    .expect_err("a resume without its approved gate must be refused")
}

fn assert_approval_missing(error: &conveyor_actions::ActionError) {
    assert_eq!(error.status, 422, "{}", error.detail);
    assert_eq!(error.errors.len(), 1, "{:?}", error.errors);
    assert_eq!(error.errors[0].field, "approval_id", "{:?}", error.errors);
    assert_eq!(
        error.errors[0].code, "approval_missing",
        "{:?}",
        error.errors
    );
}

async fn tranche_state(pg: &support::Pg, tenant_id: Uuid, tranche: Uuid) -> String {
    sqlx::query_scalar("SELECT state FROM programme_tranche WHERE tenant_id = $1 AND id = $2")
        .bind(tenant_id)
        .bind(tranche)
        .fetch_one(&pg.super_pool)
        .await
        .expect("read the tranche state")
}

/// The evidence a recorded review actually stores.
async fn recorded_review_evidence(pg: &support::Pg, tenant_id: Uuid, tranche: Uuid) -> Value {
    sqlx::query_scalar(
        "SELECT evidence FROM programme_tranche_review WHERE tenant_id = $1 AND tranche_id = $2",
    )
    .bind(tenant_id)
    .bind(tranche)
    .fetch_one(&pg.super_pool)
    .await
    .expect("read the recorded review evidence")
}

/// v1-tr2-1 — `tranches.review` maps `pause` to `paused`, and a paused tranche froze every
/// project in it: no action could move it back. Only an approved `tranche.resume` gate naming
/// this tranche, carrying a human `approve` decision, resumes it.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_paused_tranche_resumes_only_with_its_approved_gate() {
    let (pg, running, seeded) = running_fixture().await;
    let (_programme, tranche) = programme_and_tranche(&pg, seeded.tenant_id, "planned").await;
    let delegation = support::delegation_ref(&running, TOKEN).await;
    pause_tranche(&pg, &running, &seeded, tranche, &delegation).await;

    let target = tranche.to_string();
    // A cited approval that does not exist.
    let unknown = refused_resume(&pg, &seeded, tranche, Uuid::now_v7()).await;
    assert_approval_missing(&unknown);
    // An approved gate opened for another action.
    let wrong_gate = gate_approval(
        &pg,
        seeded.tenant_id,
        "tranches.review",
        "approved",
        &target,
        Some(("approve", "human")),
    )
    .await;
    assert_approval_missing(&refused_resume(&pg, &seeded, tranche, wrong_gate).await);
    // The right gate, still pending.
    let pending = gate_approval(
        &pg,
        seeded.tenant_id,
        TRANCHE_RESUME_GATE,
        "pending",
        &target,
        Some(("approve", "human")),
    )
    .await;
    assert_approval_missing(&refused_resume(&pg, &seeded, tranche, pending).await);
    // An approved `tranche.resume` gate that names a different object.
    let wrong_target = gate_approval(
        &pg,
        seeded.tenant_id,
        TRANCHE_RESUME_GATE,
        "approved",
        &Uuid::now_v7().to_string(),
        Some(("approve", "human")),
    )
    .await;
    assert_approval_missing(&refused_resume(&pg, &seeded, tranche, wrong_target).await);
    // An approved gate only a machine decided is not a human authorisation.
    let machine_only = gate_approval(
        &pg,
        seeded.tenant_id,
        TRANCHE_RESUME_GATE,
        "approved",
        &target,
        Some(("approve", "agent")),
    )
    .await;
    assert_approval_missing(&refused_resume(&pg, &seeded, tranche, machine_only).await);
    assert_eq!(
        tranche_state(&pg, seeded.tenant_id, tranche).await,
        "paused",
        "a refused resume moved the tranche"
    );

    // The approved `tranche.resume` gate naming this tranche resumes it.
    let gate = gate_approval(
        &pg,
        seeded.tenant_id,
        TRANCHE_RESUME_GATE,
        "approved",
        &target,
        Some(("approve", "human")),
    )
    .await;
    let outcome = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        resume_request(seeded.user_id, tranche, gate, Some("the audit fix landed")),
    )
    .await
    .expect("an approved tranche.resume gate resumes the tranche");
    assert_eq!(outcome.status, 200, "{}", outcome.body);
    assert_eq!(
        output(&outcome.body)["state"],
        "in_review",
        "the resume moves a paused tranche back to in_review: {}",
        outcome.body
    );

    // The resume is recorded on the gate that authorised it.
    let meta: Value =
        sqlx::query_scalar("SELECT meta FROM approval WHERE tenant_id = $1 AND id = $2")
            .bind(seeded.tenant_id)
            .bind(gate)
            .fetch_one(&pg.super_pool)
            .await
            .expect("read the resume gate");
    assert_eq!(
        meta["resume"]["resume_approval_id"],
        json!(gate.to_string()),
        "{meta}"
    );
    assert_eq!(meta["resume"]["tranche_id"], json!(target), "{meta}");
    assert_eq!(
        meta["resume"]["note"],
        json!("the audit fix landed"),
        "{meta}"
    );
    assert!(meta["resume"]["resumed_at"].is_string(), "{meta}");

    // A resumed tranche is no longer paused: a second resume is refused and changes nothing.
    let error = refused_resume(&pg, &seeded, tranche, gate).await;
    assert_eq!(error.status, 409, "{}", error.detail);
    assert_eq!(error.code, "tranche_not_paused", "{}", error.detail);
    assert_eq!(
        tranche_state(&pg, seeded.tenant_id, tranche).await,
        "in_review"
    );
}

/// v1-tr2-1's second half: a resume that only lets projects close is still a dead end — the
/// tranche's one review was the pause, and the programme could never authorise its successor.
/// After the approved resume, the resumed tranche records the second, dated review, and that
/// `continue` review authorises the next tranche.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_resumed_tranche_reviews_again_and_authorises_its_successor() {
    let (pg, running, seeded) = running_fixture().await;
    let delegation = support::delegation_ref(&running, TOKEN).await;
    // Tranche 1 is the open tranche; tranche 2 is the successor a `continue` authorises.
    let programme: Uuid = sqlx::query_scalar(
        "INSERT INTO programme (tenant_id, name) VALUES ($1, 'Resume programme') RETURNING id",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the programme");
    let tranche1: Uuid = sqlx::query_scalar(
        "INSERT INTO programme_tranche (tenant_id, programme_id, number, state)
         VALUES ($1, $2, 1, 'authorised') RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(programme)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert tranche 1");
    let tranche2: Uuid = sqlx::query_scalar(
        "INSERT INTO programme_tranche (tenant_id, programme_id, number, state)
         VALUES ($1, $2, 2, 'planned') RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(programme)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert tranche 2");

    pause_tranche(&pg, &running, &seeded, tranche1, &delegation).await;
    // The pause is still the row's one review: only the RESUME reopens it, so a second review
    // before the resume is refused and writes nothing.
    let refused =
        try_review_tranche(&pg, &running, &seeded, tranche1, "continue", &delegation).await;
    let refused = refused.expect_err("a paused tranche's pause is its one review");
    assert_eq!(refused.status, 409, "{}", refused.detail);
    assert_eq!(
        refused.code, "tranche_already_reviewed",
        "{}",
        refused.detail
    );

    let gate = gate_approval(
        &pg,
        seeded.tenant_id,
        TRANCHE_RESUME_GATE,
        "approved",
        &tranche1.to_string(),
        Some(("approve", "human")),
    )
    .await;
    let outcome = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        resume_request(
            seeded.user_id,
            tranche1,
            gate,
            Some("the exit criteria were met"),
        ),
    )
    .await
    .expect("resume the tranche");
    assert_eq!(outcome.status, 200, "{}", outcome.body);

    // The second, dated review — the programme's forward path — is recordable on the resumed
    // tranche, and its `continue` authorises tranche 2 in the same write.
    review_tranche(&pg, &running, &seeded, tranche1, "continue", &delegation).await;
    let (state1, reviews1): (String, i64) = sqlx::query_as(
        "SELECT state, (SELECT count(*) FROM programme_tranche_review
                         WHERE tenant_id = $1 AND tranche_id = $2)
           FROM programme_tranche WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(tranche1)
    .fetch_one(&pg.super_pool)
    .await
    .expect("read tranche 1");
    assert_eq!(state1, "closed", "the continue review closes the tranche");
    assert_eq!(
        reviews1, 2,
        "the pause and the resumed continue are both on record"
    );
    let (state2, authorisation): (String, Option<Uuid>) = sqlx::query_as(
        "SELECT state, authorisation_review_id FROM programme_tranche
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(tranche2)
    .fetch_one(&pg.super_pool)
    .await
    .expect("read tranche 2");
    assert_eq!(
        state2, "authorised",
        "the continue review authorises tranche 2"
    );
    let latest: Uuid = sqlx::query_scalar(
        "SELECT id FROM programme_tranche_review
          WHERE tenant_id = $1 AND tranche_id = $2 AND decision = 'continue'",
    )
    .bind(seeded.tenant_id)
    .bind(tranche1)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the resumed continue review");
    assert_eq!(
        authorisation,
        Some(latest),
        "tranche 2 is authorised by the resumed review, never by the pause"
    );
}

/// v1-tr2-2 — a tranche review must name the snapshot it judged. Evidence that carries the
/// §8.3 facts but no snapshot identity is refused before anything is written.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_tranche_review_without_a_snapshot_identity_is_refused() {
    let (pg, running, seeded) = running_fixture().await;
    let (_programme, tranche) = programme_and_tranche(&pg, seeded.tenant_id, "planned").await;
    let delegation = support::delegation_ref(&running, TOKEN).await;
    // Complete evidence (the §8.3 classes are arrays of ids, so the completeness predicate
    // passes and the pin check is reached) but with no snapshot identity.
    let evidence = json!({
        "baselines": [Uuid::now_v7().to_string()],
        "benefit_status": [Uuid::now_v7().to_string()],
        "risk_register": [Uuid::now_v7().to_string()],
        "blueprint_alignment": [Uuid::now_v7().to_string()],
    });
    let error = try_review_tranche_with_evidence(
        &pg,
        &running,
        &seeded,
        tranche,
        "pause",
        &delegation,
        evidence,
    )
    .await
    .expect_err("a review with no snapshot identity must be refused");
    assert_eq!(error.status, 422, "{error:?}");
    assert_eq!(error.code, "tranche_review_unpinned", "{error:?}");
    assert!(
        error.detail.contains("snapshot_sha"),
        "the refusal names the missing key: {}",
        error.detail
    );
    // The refusal wrote nothing: no review row, and the tranche did not move.
    let reviews: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM programme_tranche_review WHERE tenant_id = $1 AND tranche_id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(tranche)
    .fetch_one(&pg.super_pool)
    .await
    .expect("count the tranche's reviews");
    assert_eq!(reviews, 0, "the refused review left no row");
    assert_eq!(
        tranche_state(&pg, seeded.tenant_id, tranche).await,
        "planned",
        "the refused review moved the tranche"
    );
}

/// v1-tr2-2 — both forms of snapshot identity are accepted, and the nested `snapshot.git_sha`
/// is normalised into the flat `snapshot_sha` every stored review carries.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_tranche_review_records_the_snapshot_it_judged() {
    let (pg, running, seeded) = running_fixture().await;
    let delegation = support::delegation_ref(&running, TOKEN).await;

    let (_programme, flat_tranche) = programme_and_tranche(&pg, seeded.tenant_id, "planned").await;
    let mut flat = support::tranche_review_evidence(&pg, &seeded, flat_tranche).await;
    flat["snapshot_sha"] = json!(SNAPSHOT_SHA);
    let outcome = try_review_tranche_with_evidence(
        &pg,
        &running,
        &seeded,
        flat_tranche,
        "pause",
        &delegation,
        flat,
    )
    .await
    .expect("a review naming snapshot_sha");
    assert_eq!(outcome.status, 200, "{}", outcome.body);

    let (_programme, nested_tranche) =
        programme_and_tranche(&pg, seeded.tenant_id, "planned").await;
    let mut nested = support::tranche_review_evidence(&pg, &seeded, nested_tranche).await;
    nested["snapshot"] = json!({"git_sha": SNAPSHOT_SHA});
    let outcome = try_review_tranche_with_evidence(
        &pg,
        &running,
        &seeded,
        nested_tranche,
        "pause",
        &delegation,
        nested,
    )
    .await
    .expect("a review naming snapshot.git_sha");
    assert_eq!(outcome.status, 200, "{}", outcome.body);

    let stored = recorded_review_evidence(&pg, seeded.tenant_id, flat_tranche).await;
    assert_eq!(stored["snapshot_sha"], json!(SNAPSHOT_SHA), "{stored}");
    let stored = recorded_review_evidence(&pg, seeded.tenant_id, nested_tranche).await;
    assert_eq!(
        stored["snapshot_sha"],
        json!(SNAPSHOT_SHA),
        "the nested form is normalised into the flat key: {stored}"
    );
    assert_eq!(
        stored["snapshot"]["git_sha"],
        json!(SNAPSHOT_SHA),
        "{stored}"
    );
}

// ── the project-close fixture (copied from `programme_close.rs`, which proves it conformant) ──
async fn programme_project(
    pg: &support::Pg,
    running: &support::Running,
    seeded: &support::Seeded,
) -> String {
    let programme: Uuid = sqlx::query_scalar(
        "INSERT INTO programme (tenant_id, name) VALUES ($1, 'Close programme') RETURNING id",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the programme");
    let tranche: Uuid = sqlx::query_scalar(
        // Tranche 1 is closed so tranche 2 is the closure turn (#4677); the test moves the
        // project to tranche 2 through `projects.programme_meta`.
        "INSERT INTO programme_tranche (tenant_id, programme_id, number, state)
         VALUES ($1, $2, 1, 'closed') RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(programme)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the authorised tranche");
    let first_review = authorise_tranche(pg, seeded, tranche).await;
    let _second: Uuid = sqlx::query_scalar(
        "INSERT INTO programme_tranche (tenant_id, programme_id, number, state,
                                        authorisation_review_id)
         VALUES ($1, $2, 2, 'authorised', $3) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(programme)
    .bind(first_review)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert tranche 2 authorised by the predecessor's continue review");
    let (status, created) = running
        .invoke(
            "projects.create",
            TOKEN,
            json!({
                "title": "Programme close",
                "key": format!("PC-{}", Uuid::now_v7().simple()),
                "programme_id": programme,
                "project_type_code": "delivery",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{created}");
    let id = text(output(&created), "id");
    let version = output(&created)["version"].as_i64().expect("a version");
    let (status, body) = running
        .invoke(
            "projects.programme_meta",
            TOKEN,
            json!({
                "id": id,
                "meta": {
                    "track": "v2",
                    "tranche": 2,
                    "expected_outputs": [],
                    "closure_outputs": [],
                },
            }),
            Some(&format!("\"{version}\"")),
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let (status, body) = running
        .invoke(
            "projects.activate",
            TOKEN,
            json!({"id": id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    id
}

async fn approve(running: &support::Running, approval_id: &str) {
    let (status, body) = running
        .invoke(
            "approvals.decide",
            REVIEWER,
            json!({"approval_id": approval_id, "decision": "approve"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
}

async fn charter(running: &support::Running, project: &str) {
    let (status, body) = running
        .invoke(
            "projects.charter",
            TOKEN,
            json!({"project_id": project, "charter": "The project's mandate and scope."}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    approve(running, &text(output(&body), "approval_id")).await;
}

/// v1-close-1: the mandatory set a `v2` programme project owes — its `v2-built` class (the
/// standard v4 management set, BDD and the DoR/DoD, plus `evidence`/`closure-review`), PMP's
/// WBS/registers, TOGAF's artefact pages (a programme project is governed), plus the `change`
/// register row; the baseline is written by [`baseline`].
async fn satisfy_mandatory_set(
    pg: &support::Pg,
    running: &support::Running,
    seeded: &support::Seeded,
    project: &str,
) {
    const DOCUMENTS: [&str; 18] = [
        "project-brief",
        "evidence",
        "closure-review",
        "project-wbs",
        "project-registers",
        "architecture-artifact",
        "statement-of-architecture-work",
        "inception-analysis",
        "architecture-analysis",
        "architecture-design",
        "user-stories",
        "acceptance-criteria",
        "definition-of-ready",
        "definition-of-done",
        "benefits-diagram",
        "candidate-solutions",
        "gap-analysis",
        "project-context-diagram",
    ];
    for category in DOCUMENTS {
        let body = if category == "closure-review" {
            support::close::CLEAN_CLOSURE_REVIEW.to_owned()
        } else {
            conveyor_domain::output_standard::template(category)
                .map(|template| template.skeleton)
                .unwrap_or_else(|| format!("# {category}\n\nWritten by the close gate test.\n"))
        };
        // One required document is authored by a principal other than the close requester,
        // so the closure carries the independent acceptance the gate requires.
        let compose_login = if category == "project-brief" {
            support::REVIEWER
        } else {
            TOKEN
        };
        let (status, body) = running
            .invoke(
                "documents.compose",
                compose_login,
                json!({
                    "title": format!("{category} of {project}"),
                    "project_id": project,
                    "body": body,
                    "category": category,
                }),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(status, 201, "{body}");
        let document = text(output(&body), "id");
        let version = output(&body)["version"].as_i64().expect("a version");
        // #2083: every required output enters the public window on its own approving gate.
        support::publish_gate(pg, seeded.tenant, &document).await;
        let (status, body) = running
            .invoke(
                "documents.publish",
                TOKEN,
                json!({"id": document, "publish": true}),
                Some(&format!("\"{version}\"")),
                None,
                None,
            )
            .await;
        assert_eq!(status, 200, "{body}");
    }
    let project_id: Uuid = project.parse().expect("the project uuid");
    let baseline: Uuid = sqlx::query_scalar(
        "SELECT id FROM project_baseline
          WHERE tenant_id = $1 AND project_id = $2 AND kind = 'scope'
          ORDER BY taken_at DESC, id DESC LIMIT 1",
    )
    .bind(seeded.tenant_id)
    .bind(project_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the project's scope baseline");
    sqlx::query(
        "INSERT INTO project_register_item
            (tenant_id, project_id, kind, code, title, body, status, baseline_ref, meta)
         VALUES ($1, $2, 'change', 'CHG-1', 'A requested change', 'A change to the baseline.',
                 'open', $3, '{\"impact\": {\"scope\": \"the accepted scope widens\"}}'::jsonb)",
    )
    .bind(seeded.tenant_id)
    .bind(project_id)
    .bind(baseline)
    .execute(&pg.super_pool)
    .await
    .expect("insert the change register row");
}

/// PMP §8.4's closure-completeness rows: one accepted deliverable and the four running
/// registers (risk, issue, assumption, dependency) — what `projects.close` reads after the
/// baselines and the mandatory artefacts.
async fn satisfy_closure_completeness(pg: &support::Pg, seeded: &support::Seeded, project: &str) {
    let project_id: Uuid = project.parse().expect("the project uuid");
    sqlx::query(
        "UPDATE wbs_node
            SET status = 'accepted',
                evidence = '[{\"kind\": \"document\", \"id\": \"acceptance\"}]'::jsonb,
                version = version + 1, updated_at = now()
          WHERE tenant_id = $1 AND project_id = $2 AND kind IN ('work_package', 'deliverable')",
    )
    .bind(seeded.tenant_id)
    .bind(project_id)
    .execute(&pg.super_pool)
    .await
    .expect("accept the deliverable");
    for (index, (kind, status)) in [
        ("risk", "closed"),
        ("issue", "accepted"),
        ("assumption", "accepted"),
        ("dependency", "accepted"),
    ]
    .into_iter()
    .enumerate()
    {
        sqlx::query(
            "INSERT INTO project_register_item
                 (tenant_id, project_id, kind, code, title, body, status)
             VALUES ($1, $2, $3, $4, $5, $6, $7)",
        )
        .bind(seeded.tenant_id)
        .bind(project_id)
        .bind(kind)
        .bind(format!("REG-{index}"))
        .bind(format!("A {kind} entry"))
        .bind(format!(
            "The {kind} entry is recorded with its disposition."
        ))
        .bind(status)
        .execute(&pg.super_pool)
        .await
        .expect("insert a running register row");
    }
}

async fn board(pg: &support::Pg, tenant: Uuid) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO governance_body
             (tenant_id, kind, key, name, charter, commissioning_authority, decision_limits,
              members, status)
         VALUES ($1, 'architecture_board', 'board', 'Conveyor Architecture Board',
                 'Approve the delivery contracts', 'P0 programme board',
                 '{\"approval\": \"contracts\"}'::jsonb,
                 '[{\"role\": \"chief architect\"}]'::jsonb, 'active')
         RETURNING id",
    )
    .bind(tenant)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the board")
}

async fn contract(
    pg: &support::Pg,
    running: &support::Running,
    seeded: &support::Seeded,
    project: &str,
    delegation: &str,
) -> String {
    let (status, body) = running
        .invoke(
            "architecture.contracts_request",
            TOKEN,
            json!({
                "project_id": project,
                "kind": "delivery_contract",
                "phase_code": "f",
                "title": "Delivery contract",
                "purpose": "govern the delivery",
                "scope": "the phase's acceptance",
                "review_date": "2027-01-15",
                "body": {
                    "compliance": "the acceptance manifest at the published SHA",
                    "enacting_actions": ["architecture.contracts_approve"],
                },
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let contract_id = text(output(&body), "id");
    let version = output(&body)["version"]
        .as_i64()
        .expect("a contract version");

    let board = board(pg, seeded.tenant_id).await;
    let (status, body) = running
        .invoke(
            "architecture.board_decide",
            TOKEN,
            json!({
                "body_id": board,
                "decision": "approved",
                "delegation_ref": delegation,
                "evidence": {"delegation_ref": delegation},
                "subject_kind": "contract",
                "subject_id": contract_id,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let approval_id = text(output(&body), "approval_id");

    let (status, body) = running
        .invoke(
            "architecture.contracts_approve",
            REVIEWER,
            json!({
                "id": contract_id,
                "approval_id": approval_id,
                "delegation_ref": delegation,
            }),
            Some(&format!("\"{version}\"")),
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    contract_id
}

async fn review(
    running: &support::Running,
    project: &str,
    contract: &str,
    delegation: &str,
) -> String {
    let (status, body) = running
        .invoke(
            "architecture.reviews_record",
            REVIEWER,
            json!({
                "project_id": project,
                "contract_id": contract,
                "level": "compliant",
                "delegation_ref": delegation,
                "findings": [],
                "evidence": {
                    "checks": [{
                        "check": "the project's acceptance manifest",
                        "evidence": "acceptance/programme/T.toml",
                    }],
                    "delegation_ref": delegation,
                },
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    text(output(&body), "id")
}

async fn close_request(running: &support::Running, project: &str, delegation: &str) -> String {
    let (status, body) = running
        .invoke(
            "projects.close_request",
            TOKEN,
            json!({
                "id": project,
                "closure": "The project delivered its scope; the closure evidence is published.",
                "delegation_ref": delegation,
                "evidence": {"manifest": "acceptance/programme/T.toml"},
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    text(output(&body), "approval_id")
}

async fn close(
    pg: &support::Pg,
    running: &support::Running,
    seeded: &support::Seeded,
    project: &str,
) -> (u16, Value) {
    running
        .invoke_gated(
            pg,
            seeded.tenant,
            "projects.close",
            TOKEN,
            json!({"id": project}),
            None,
        )
        .await
}

async fn project_status(running: &support::Running, project: &str) -> String {
    let (status, body) = running
        .invoke(
            "projects.get",
            TOKEN,
            json!({"id": project}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    text(&output(&body)["project"], "status")
}

/// v1-tr2-1 — the defect: a paused tranche froze its projects and `projects.close` refused them
/// `closure_tranche_not_authorised` forever. After the gate-approved resume the same close
/// passes; `projects.close`'s accepted states are unchanged.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_compliant_project_closes_in_a_resumed_tranche() {
    let (pg, running, seeded) = running_fixture().await;
    let delegation = support::delegation_ref(&running, TOKEN).await;
    let project = programme_project(&pg, &running, &seeded).await;
    let tranche: Uuid =
        sqlx::query_scalar("SELECT id FROM programme_tranche WHERE tenant_id = $1 AND number = 2")
            .bind(seeded.tenant_id)
            .fetch_one(&pg.super_pool)
            .await
            .expect("the programme's tranche");
    // A pause, taken through the real review action.
    pause_tranche(&pg, &running, &seeded, tranche, &delegation).await;

    charter(&running, &project).await;
    support::close::baseline(&pg, &running, &seeded, &project).await;
    let contract_id = contract(&pg, &running, &seeded, &project, &delegation).await;
    let _review = review(&running, &project, &contract_id, &delegation).await;
    satisfy_mandatory_set(&pg, &running, &seeded, &project).await;
    satisfy_closure_completeness(&pg, &seeded, &project).await;
    let gate = close_request(&running, &project, &delegation).await;
    approve(&running, &gate).await;

    // The freeze the finding names: every close record is in place, and the paused tranche
    // still refuses the close.
    let (status, body) = close(&pg, &running, &seeded, &project).await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], "closure_tranche_not_authorised", "{body}");

    // Resume under its approved gate, then the same close passes.
    let resume_gate = gate_approval(
        &pg,
        seeded.tenant_id,
        TRANCHE_RESUME_GATE,
        "approved",
        &tranche.to_string(),
        Some(("approve", "human")),
    )
    .await;
    let outcome = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        resume_request(seeded.user_id, tranche, resume_gate, None),
    )
    .await
    .expect("resume the tranche");
    assert_eq!(outcome.status, 200, "{}", outcome.body);
    assert_eq!(
        output(&outcome.body)["state"],
        "in_review",
        "{}",
        outcome.body
    );

    let (status, body) = close(&pg, &running, &seeded, &project).await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(
        output(&body)["project"]["status"],
        "closed",
        "the compliant close closes after the resume: {body}"
    );
    assert_eq!(project_status(&running, &project).await, "closed");
}

/// The owner's delegation is a PUBLISHED decision document. A `rule` decision citing it resumes
/// a paused tranche; a rule decision citing an unpublished document does not. The decision is
/// never recorded as human — the audit says a rule acted under the named decision.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_delegated_rule_decision_resumes_under_a_published_decision() {
    let (pg, running, seeded) = running_fixture().await;
    let (_programme, tranche) = programme_and_tranche(&pg, seeded.tenant_id, "planned").await;
    let delegation = support::delegation_ref(&running, TOKEN).await;
    pause_tranche(&pg, &running, &seeded, tranche, &delegation).await;
    let target = tranche.to_string();

    let document: Uuid = sqlx::query_scalar(
        "INSERT INTO document (tenant_id, title, kind, status, category)
         VALUES ($1, 'owner build delegation', 'document', 'active', 'decision')
         RETURNING id",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("seed the delegation document");

    async fn delegated_gate(
        pg: &support::Pg,
        seeded: &support::Seeded,
        target: &str,
        reference: Uuid,
    ) -> Uuid {
        let id: Uuid = sqlx::query_scalar(
            "INSERT INTO approval (tenant_id, gate, kind, status, meta)
             VALUES ($1, 'tranche.resume', 'gate', 'approved',
                     jsonb_build_object('target', $2::text))
             RETURNING id",
        )
        .bind(seeded.tenant_id)
        .bind(target.to_owned())
        .fetch_one(&pg.super_pool)
        .await
        .expect("insert the approval");
        sqlx::query(
            "INSERT INTO approval_decision
                 (tenant_id, approval_id, approver_id, decision, decided_by_kind, via)
             VALUES ($1, $2, $3, 'approve', 'rule',
                     jsonb_build_object('delegation_ref', $4::text))",
        )
        .bind(seeded.tenant_id)
        .bind(id)
        .bind(support::reviewer_id(pg).await)
        .bind(reference.to_string())
        .execute(&pg.super_pool)
        .await
        .expect("insert the delegated decision");
        id
    }

    // An unpublished document is not a delegation.
    let unpublished = delegated_gate(&pg, &seeded, &target, document).await;
    assert_approval_missing(&refused_resume(&pg, &seeded, tranche, unpublished).await);

    sqlx::query("UPDATE document SET published_at = now(), published_by = $2 WHERE id = $1")
        .bind(document)
        .bind(seeded.user_id)
        .execute(&pg.super_pool)
        .await
        .expect("publish the delegation");

    let published = delegated_gate(&pg, &seeded, &target, document).await;

    let outcome = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        resume_request(seeded.user_id, tranche, published, Some("delegated resume")),
    )
    .await
    .expect("a delegated rule decision resumes the tranche");
    assert_eq!(outcome.status, 200, "{}", outcome.body);
    assert_eq!(
        output(&outcome.body)["state"],
        "in_review",
        "{}",
        outcome.body
    );

    let (kind, via): (String, Value) =
        sqlx::query_as("SELECT decided_by_kind, via FROM approval_decision WHERE approval_id = $1")
            .bind(published)
            .fetch_one(&pg.super_pool)
            .await
            .expect("read the delegated decision");
    assert_eq!(kind, "rule", "a delegated decision is a rule, never human");
    assert_eq!(via["delegation_ref"], json!(document.to_string()));
}

/// SPEC_V2 §5.4 read with the programme's operating model: a machine decision that NAMES a
/// published owner delegation is a `rule` decision and is accepted on a human-default gate —
/// "a gate that requires a person accepts it only by naming its delegation". The same decision
/// with no delegation is refused (covered by `approval_policies`). This is the path the
/// retrospective programme record uses through the operator CLI, which records `actor_kind =
/// "service"` for the named member; it was untested, and the one writer ignored the delegation.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_rule_decision_under_a_published_delegation_is_accepted_on_a_human_gate() {
    let (pg, running, seeded) = running_fixture().await;
    let delegation = support::delegation_ref(&running, "dev:alice").await;
    let reviewer = support::reviewer_id(&pg).await;

    // A pending governance gate requested by alice; the reviewer is a distinct member.
    let mut tx = conveyor_store::scope::begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope the gate");
    let approval = conveyor_store::approval::insert_approval_tx(
        &mut tx,
        seeded.tenant,
        &conveyor_store::approval::NewApproval {
            run_id: None,
            card_id: None,
            project_id: None,
            eval_id: None,
            gate: "charter".to_owned(),
            kind: "gate".to_owned(),
            required_decisions: 1,
            requested_by: Some(seeded.user_id),
            expires_at: None,
            callback_url: None,
            correlation_id: None,
            meta: json!({}),
        },
    )
    .await
    .expect("insert the gate");
    tx.commit().await.expect("commit the gate");

    let mut machine = request(
        reviewer,
        "approvals.decide",
        json!({
            "approval_id": approval.id,
            "decision": "approve",
            "note": "Rule approval under the published standing delegation",
            "delegation_ref": delegation,
        }),
    );
    machine.actor_kind = "service".to_owned();
    // The operator CLI's own authority: the named member acts as the internal machine role.
    machine.authority = Authority::Internal;
    machine.role = Role::KataExecutor;
    let decided = invoke(&pg.runtime, registry(), seeded.tenant, machine)
        .await
        .expect("a published delegation authorises the rule decision on a human-default gate");
    assert_eq!(output(&decided.body)["status"], json!("approved"));

    let (kind, via): (String, Value) =
        sqlx::query_as("SELECT decided_by_kind, via FROM approval_decision WHERE approval_id = $1")
            .bind(approval.id)
            .fetch_one(&pg.super_pool)
            .await
            .expect("read the delegated decision");
    assert_eq!(kind, "rule", "a delegated decision is a rule, never human");
    assert_eq!(via["delegation_ref"], json!(delegation));
}

// ── #2604: one project-start authority for every launch path ──────────────────────────────

/// Create an active standalone project with its board and one `feature` card in the active
/// lane. Returns `(project_id, project_key, board_id, card_id)`.
async fn gt6_project_with_card(
    running: &support::Running,
    title: &str,
) -> (String, String, String, String) {
    let (status, created) = running
        .invoke(
            "projects.create",
            "dev:alice",
            json!({
                "title": format!("{title} {}", Uuid::now_v7().simple()),
                "project_type_code": "delivery",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{created}");
    let project_id = text(output(&created), "id");
    let project_key = text(output(&created), "key");
    let (status, view) = running
        .invoke(
            "projects.get",
            "dev:alice",
            json!({"id": project_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{view}");
    let board_id = text(&output(&view)["boards"][0], "id");
    let (status, board) = running
        .invoke(
            "boards.get",
            "dev:alice",
            json!({"id": board_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{board}");
    let lane = output(&board)["lists"]
        .as_array()
        .expect("lists")
        .iter()
        .find(|row| row["list"]["kind"] == "active")
        .unwrap_or_else(|| panic!("no active lane in {board}"));
    let lane_id = text(&lane["list"], "id");
    let (status, card) = running
        .invoke(
            "cards.create",
            "dev:alice",
            json!({
                "board_id": board_id,
                "list_id": lane_id,
                "name": format!("{title} card"),
                "card_type_code": "feature",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{card}");
    (project_id, project_key, board_id, text(output(&card), "id"))
}

/// Create and publish a one-step (`cards.get`) process for the start-gate tests.
async fn gt6_publish_process(running: &support::Running, key: &str) -> String {
    let sop = support::publish_sop(running, &format!("{key}.sop")).await;
    let (status, body) = running
        .invoke(
            "processes.create",
            "dev:alice",
            json!({
                "key": key,
                "title": format!("Process {key}"),
                "steps": [{
                    "action": "cards.get",
                    "procedure_id": sop,
                    "input_template": {"id": "{{card.id}}"},
                }],
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let id = text(output(&body), "id");
    let (status, body) = running
        .invoke(
            "processes.publish",
            "dev:alice",
            json!({"process_id": id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    id
}

/// Create and publish a one-action (`cards.get`) workflow for the start-gate tests.
async fn gt6_publish_workflow(running: &support::Running, key: &str) -> String {
    let (status, body) = running
        .invoke(
            "workflows.create",
            "dev:alice",
            json!({
                "key": key,
                "title": format!("Workflow {key}"),
                "definition": {
                    "schema": 1,
                    "nodes": [{
                        "id": "read",
                        "kind": "action",
                        "action": "cards.get",
                        "input_template": {"id": "{{card.id}}"}
                    }],
                    "edges": []
                }
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let id = text(output(&body), "workflow_id");
    let (status, body) = running
        .invoke(
            "workflows.publish",
            "dev:alice",
            json!({"workflow_id": id}),
            Some("1"),
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    id
}

/// @verify=GT6.1 — a typed `blocks` edge from an open project A to project B refuses
/// `projects.execute`, `process_runs.start` and `workflow_runs.start` for B with `409 blocked_by`
/// naming A, and none of the three creates a run.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn typed_blocks_edge_blocks_every_start_path() {
    let (pg, running, seeded) = running_fixture().await;
    let (blocker_id, blocker_key, _blocker_board, _blocker_card) =
        gt6_project_with_card(&running, "GT6 blocker").await;
    let (blocked_id, _blocked_key, _blocked_board, blocked_card) =
        gt6_project_with_card(&running, "GT6 blocked").await;

    let (status, edge) = running
        .invoke(
            "project_dependencies.create",
            "dev:alice",
            json!({
                "from_project": &blocker_id,
                "to_project": &blocked_id,
                "kind": "blocks",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{edge}");

    let (status, body) = running
        .invoke(
            "projects.execute",
            "dev:alice",
            json!({"project_id": &blocked_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], "blocked_by", "{body}");
    assert!(
        body["detail"]
            .as_str()
            .unwrap_or_default()
            .contains(&blocker_key),
        "{body}"
    );

    let process_id = gt6_publish_process(&running, "gt61.process").await;
    let (status, body) = running
        .invoke(
            "process_runs.start",
            "dev:alice",
            json!({"card_id": &blocked_card, "process_id": &process_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], "blocked_by", "{body}");
    assert!(
        body["detail"]
            .as_str()
            .unwrap_or_default()
            .contains(&blocker_key),
        "{body}"
    );

    let workflow_id = gt6_publish_workflow(&running, "gt61.workflow").await;
    let (status, body) = running
        .invoke(
            "workflow_runs.start",
            "dev:alice",
            json!({
                "workflow_id": &workflow_id,
                "project_id": &blocked_id,
                "card_id": &blocked_card,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], "blocked_by", "{body}");
    assert!(
        body["detail"]
            .as_str()
            .unwrap_or_default()
            .contains(&blocker_key),
        "{body}"
    );

    // #2604 P3: the shared root-run seam (`runs.create`) reaches the same authority.
    let (status, body) = running
        .invoke(
            "runs.create",
            "dev:alice",
            json!({"card_id": &blocked_card}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], "blocked_by", "{body}");
    assert!(
        body["detail"]
            .as_str()
            .unwrap_or_default()
            .contains(&blocker_key),
        "{body}"
    );

    let runs: i64 =
        sqlx::query_scalar("SELECT count(*) FROM run WHERE tenant_id = $1 AND project_id = $2")
            .bind(seeded.tenant_id)
            .bind(Uuid::parse_str(&blocked_id).expect("blocked project uuid"))
            .fetch_one(&pg.super_pool)
            .await
            .expect("count the blocked project's runs");
    assert_eq!(runs, 0, "no run is created on any refused start path");
}

/// @verify=GT6.2 — a project whose legacy `meta.depends_on` names an open project is backfilled
/// to a typed `blocks` edge and the start gate blocks on that edge.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn meta_depends_on_backfills_typed_edge() {
    let (pg, running, seeded) = running_fixture().await;
    let (dependency_id, dependency_key, _dependency_board, _dependency_card) =
        gt6_project_with_card(&running, "GT6 legacy dependency").await;
    let (dependent_id, _dependent_key, _dependent_board, _dependent_card) =
        gt6_project_with_card(&running, "GT6 legacy dependent").await;
    let dependent_uuid = Uuid::parse_str(&dependent_id).expect("dependent project uuid");

    let mut tx = conveyor_store::begin_scoped(&pg.owner, seeded.tenant)
        .await
        .expect("scoped transaction");
    sqlx::query("UPDATE project SET meta = meta || $2::jsonb WHERE id = $1")
        .bind(dependent_uuid)
        .bind(json!({"depends_on": [&dependency_key]}).to_string())
        .execute(&mut *tx)
        .await
        .expect("write the legacy meta.depends_on");
    tx.commit().await.expect("commit legacy meta.depends_on");

    let mut tx = conveyor_store::begin_scoped(&pg.owner, seeded.tenant)
        .await
        .expect("scoped transaction");
    let inserted =
        conveyor_store::spine::backfill_project_dependency_blocks_tx(&mut tx, seeded.tenant)
            .await
            .expect("backfill typed blocks edges");
    tx.commit().await.expect("commit backfill");
    assert_eq!(inserted, 1, "the one legacy dependency becomes one edge");

    let rows: Vec<(Uuid, Uuid, String)> = sqlx::query_as(
        "SELECT from_project, to_project, kind FROM project_dependency
          WHERE tenant_id = $1 AND to_project = $2",
    )
    .bind(seeded.tenant_id)
    .bind(dependent_uuid)
    .fetch_all(&pg.super_pool)
    .await
    .expect("read the backfilled edge");
    assert_eq!(rows.len(), 1, "one typed edge exists: {rows:?}");
    assert_eq!(
        rows[0].0,
        Uuid::parse_str(&dependency_id).expect("dependency project uuid")
    );
    assert_eq!(rows[0].1, dependent_uuid);
    assert_eq!(rows[0].2, "blocks");

    let (status, body) = running
        .invoke(
            "projects.execute",
            "dev:alice",
            json!({"project_id": &dependent_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], "blocked_by", "{body}");
    assert!(
        body["detail"]
            .as_str()
            .unwrap_or_default()
            .contains(&dependency_key),
        "{body}"
    );
}

/// @verify=GT6.3 — a project created with `tranche_id` of tranche 2 is checked against tranche 2;
/// activation is refused naming tranche 2.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn activation_checks_project_tranche_two() {
    let (pg, running, seeded) = running_fixture().await;
    let programme: Uuid =
        sqlx::query_scalar("INSERT INTO programme (tenant_id, name) VALUES ($1, $2) RETURNING id")
            .bind(seeded.tenant_id)
            .bind(format!("Tranches {}", Uuid::now_v7().simple()))
            .fetch_one(&pg.super_pool)
            .await
            .expect("insert the programme");
    let _tranche_one: Uuid = sqlx::query_scalar(
        "INSERT INTO programme_tranche (tenant_id, programme_id, number, name, state)
         VALUES ($1, $2, 1, 'Tranche 1', 'authorised') RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(programme)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert authorised tranche 1");
    let tranche_two: Uuid = sqlx::query_scalar(
        "INSERT INTO programme_tranche (tenant_id, programme_id, number, name, state)
         VALUES ($1, $2, 2, 'Tranche 2', 'retired') RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(programme)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert planned tranche 2");

    let (status, created) = running
        .invoke(
            "projects.create",
            "dev:alice",
            json!({
                "title": format!("Tranche two project {}", Uuid::now_v7().simple()),
                "project_type_code": "delivery",
                "programme_id": programme,
                "tranche_id": tranche_two,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{created}");
    let project_id = text(output(&created), "id");

    let (status, refused) = running
        .invoke(
            "projects.activate",
            "dev:alice",
            json!({"id": &project_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(refused["type"], "tranche_not_authorised", "{refused}");
    assert!(
        refused["detail"]
            .as_str()
            .unwrap_or_default()
            .contains("tranche 2"),
        "the refusal names tranche 2: {refused}"
    );
}

/// @verify=UF3.2 — a project whose `projects.programme_meta` `meta.depends_on` names an open
/// project records a typed `blocks` edge, and the start gate refuses `409 blocked_by` naming
/// the open blocker (#2654 P3).
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn programme_meta_depends_on_blocks_start() {
    let (pg, running, seeded) = running_fixture().await;
    let (blocker_id, blocker_key, _blocker_board, _blocker_card) =
        gt6_project_with_card(&running, "UF3 blocker").await;
    let (dependent_id, _dependent_key, _dependent_board, _dependent_card) =
        gt6_project_with_card(&running, "UF3 dependent").await;
    let (status, view) = running
        .invoke(
            "projects.get",
            "dev:alice",
            json!({"id": &dependent_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{view}");
    let version = output(&view)["project"]["version"]
        .as_i64()
        .expect("a project version");
    let (status, updated) = running
        .invoke(
            "projects.programme_meta",
            "dev:alice",
            json!({"id": &dependent_id, "meta": {"depends_on": [&blocker_key]}}),
            Some(&format!("\"{version}\"")),
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{updated}");
    let edges: Vec<(Uuid, String)> = sqlx::query_as(
        "SELECT from_project, meta->>'source' FROM project_dependency
          WHERE tenant_id = $1 AND to_project = $2 AND kind = 'blocks'",
    )
    .bind(seeded.tenant_id)
    .bind(Uuid::parse_str(&dependent_id).expect("dependent project uuid"))
    .fetch_all(&pg.super_pool)
    .await
    .expect("read the typed blocks edges");
    assert_eq!(edges.len(), 1, "one typed edge exists: {edges:?}");
    assert_eq!(
        edges[0].0,
        Uuid::parse_str(&blocker_id).expect("blocker project uuid")
    );
    assert_eq!(edges[0].1, "meta.depends_on");

    let (status, refused) = running
        .invoke(
            "projects.execute",
            "dev:alice",
            json!({"project_id": &dependent_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(refused["type"], "blocked_by", "{refused}");
    assert!(
        refused["detail"]
            .as_str()
            .unwrap_or_default()
            .contains(&blocker_key),
        "the refusal names the open blocker: {refused}"
    );
    let runs: i64 =
        sqlx::query_scalar("SELECT count(*) FROM run WHERE tenant_id = $1 AND project_id = $2")
            .bind(seeded.tenant_id)
            .bind(Uuid::parse_str(&dependent_id).expect("dependent project uuid"))
            .fetch_one(&pg.super_pool)
            .await
            .expect("count the dependent project's runs");
    assert_eq!(runs, 0, "the refused start creates no run");
}

/// @verify=UF3.3 — `projects.programme_meta` writes `meta.tranche` to the project's `tranche_id`
/// column; activation then consults that tranche and refuses a project moved to unauthorised
/// tranche 2 (#2654 P3).
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn programme_meta_tranche_edit_is_consulted() {
    let (pg, running, seeded) = running_fixture().await;
    let programme: Uuid =
        sqlx::query_scalar("INSERT INTO programme (tenant_id, name) VALUES ($1, $2) RETURNING id")
            .bind(seeded.tenant_id)
            .bind(format!("Tranche edit {}", Uuid::now_v7().simple()))
            .fetch_one(&pg.super_pool)
            .await
            .expect("insert the programme");
    let tranche_one: Uuid = sqlx::query_scalar(
        "INSERT INTO programme_tranche (tenant_id, programme_id, number, name, state)
         VALUES ($1, $2, 1, 'Tranche 1', 'authorised') RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(programme)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert authorised tranche 1");
    let tranche_two: Uuid = sqlx::query_scalar(
        "INSERT INTO programme_tranche (tenant_id, programme_id, number, name, state)
         VALUES ($1, $2, 2, 'Tranche 2', 'retired') RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(programme)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert unauthorised tranche 2");
    let (status, created) = running
        .invoke(
            "projects.create",
            "dev:alice",
            json!({
                "title": format!("Tranche edit project {}", Uuid::now_v7().simple()),
                "project_type_code": "delivery",
                "programme_id": programme,
                "tranche_id": tranche_one,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{created}");
    let project_id = text(output(&created), "id");
    let version = output(&created)["version"]
        .as_i64()
        .expect("a project version");
    let (status, updated) = running
        .invoke(
            "projects.programme_meta",
            "dev:alice",
            json!({"id": &project_id, "meta": {"tranche": 2}}),
            Some(&format!("\"{version}\"")),
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{updated}");
    let bound: Option<Uuid> =
        sqlx::query_scalar("SELECT tranche_id FROM project WHERE tenant_id = $1 AND id = $2")
            .bind(seeded.tenant_id)
            .bind(Uuid::parse_str(&project_id).expect("project uuid"))
            .fetch_one(&pg.super_pool)
            .await
            .expect("read the project's tranche assignment");
    assert_eq!(
        bound,
        Some(tranche_two),
        "programme_meta writes the tranche column the start gate reads"
    );
    let (status, refused) = running
        .invoke(
            "projects.activate",
            "dev:alice",
            json!({"id": &project_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(refused["type"], "tranche_not_authorised", "{refused}");
    assert!(
        refused["detail"]
            .as_str()
            .unwrap_or_default()
            .contains("tranche 2"),
        "the refusal names tranche 2: {refused}"
    );
}

/// #2604 P3 — `wip.pull` is a launch path: a paused project's board pull is refused by the
/// project-start authority and its intake card does not move.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn wip_pull_refuses_a_paused_project() {
    let (pg, running, seeded) = running_fixture().await;
    let (project_id, _key, board_id, _card) = gt6_project_with_card(&running, "GT6 wip pull").await;
    let (status, board) = running
        .invoke(
            "boards.get",
            "dev:alice",
            json!({"id": &board_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{board}");
    let intake = output(&board)["lists"]
        .as_array()
        .expect("lists")
        .iter()
        .find(|row| row["list"]["kind"] == "intake")
        .unwrap_or_else(|| panic!("no intake lane in {board}"));
    let intake_id = text(&intake["list"], "id");
    let (status, card) = running
        .invoke(
            "cards.create",
            "dev:alice",
            json!({
                "board_id": &board_id,
                "list_id": &intake_id,
                "name": "GT6 intake card",
                "card_type_code": "feature",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{card}");
    let card_id = text(output(&card), "id");

    let (status, paused) = running
        .invoke(
            "projects.pause",
            "dev:alice",
            json!({"id": &project_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{paused}");

    let error = conveyor_actions::board::pull::wip_pull(
        &pg.runtime,
        "conveyor-test",
        seeded.tenant,
        Uuid::parse_str(&board_id).expect("board uuid"),
    )
    .await
    .expect_err("a paused project's pull is refused");
    assert_eq!(error.status, 409, "{}", error.detail);
    assert_eq!(error.code, "project_not_active", "{}", error.detail);
    assert!(error.detail.contains("not active"), "{}", error.detail);

    let list_id: Uuid =
        sqlx::query_scalar("SELECT list_id FROM card WHERE tenant_id = $1 AND id = $2")
            .bind(seeded.tenant_id)
            .bind(Uuid::parse_str(&card_id).expect("card uuid"))
            .fetch_one(&pg.super_pool)
            .await
            .expect("read the card's lane");
    assert_eq!(
        list_id,
        Uuid::parse_str(&intake_id).expect("intake lane uuid"),
        "the refused pull moved none of the intake cards"
    );
}

// ── #4745: an approval gate decides its own effect ───────────────────────────────────────

/// An open change on the project's baseline.
async fn open_change(pg: &support::Pg, tenant_id: Uuid, project: Uuid, baseline: Uuid) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO project_register_item
             (tenant_id, project_id, kind, title, status, baseline_ref, meta)
         VALUES ($1, $2, 'change', 'Move the scope', 'open', $3,
                 '{\"impact\": {\"scope\": \"the scope moves\"}}'::jsonb)
         RETURNING id",
    )
    .bind(tenant_id)
    .bind(project)
    .bind(baseline)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the open change")
}

/// A pending gate that carries `meta`, requested by the seeded person.
async fn pending_gate(
    pg: &support::Pg,
    seeded: &support::Seeded,
    project: Uuid,
    gate: &str,
    meta: Value,
) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO approval (tenant_id, project_id, gate, kind, status, requested_by, meta)
         VALUES ($1, $2, $3, 'pm', 'pending', $4, $5) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(project)
    .bind(gate)
    .bind(seeded.user_id)
    .bind(meta)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the pending gate")
}

async fn decide(running: &support::Running, gate: Uuid, decision: &str) -> (u16, Value) {
    running
        .invoke(
            "approvals.decide",
            REVIEWER,
            json!({"approval_id": gate, "decision": decision, "note": "read and decided"}),
            None,
            None,
            None,
        )
        .await
}

/// The status of an approval and the number of decisions stored on it.
async fn gate_state(pg: &support::Pg, gate: Uuid) -> (String, i64) {
    sqlx::query_as(
        "SELECT status, (SELECT count(*) FROM approval_decision d WHERE d.approval_id = a.id)
           FROM approval a WHERE id = $1",
    )
    .bind(gate)
    .fetch_one(&pg.super_pool)
    .await
    .expect("read the gate")
}

async fn change_status(pg: &support::Pg, change: Uuid) -> String {
    sqlx::query_scalar("SELECT status FROM project_register_item WHERE id = $1")
        .bind(change)
        .fetch_one(&pg.super_pool)
        .await
        .expect("read the change")
}

async fn baseline_approver(pg: &support::Pg, baseline: Uuid) -> Option<Uuid> {
    sqlx::query_scalar("SELECT approved_by FROM project_baseline WHERE id = $1")
        .bind(baseline)
        .fetch_one(&pg.super_pool)
        .await
        .expect("read the baseline")
}

/// The approval of a change is requested on the `change` gate of the project the change belongs
/// to. Another gate, another project and an unknown change are refused and open no gate.
///
/// @verify=OWNEFFECT.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_change_is_requested_on_its_own_gate() {
    let (pg, seeded) = fixture().await;
    let own = project(&pg, seeded.tenant_id, None, json!({})).await;
    let other = project(&pg, seeded.tenant_id, None, json!({})).await;
    let baseline = approved_baseline(&pg, seeded.tenant_id, own, seeded.user_id).await;
    let change = open_change(&pg, seeded.tenant_id, own, baseline).await;
    let ask = |input: Value| {
        invoke(
            &pg.runtime,
            registry(),
            seeded.tenant,
            request(seeded.user_id, "approvals.request", input),
        )
    };

    for (input, field, code) in [
        (
            json!({"project_id": own, "gate": "baseline", "kind": "pm", "change_id": change}),
            "gate",
            "invalid_value",
        ),
        (
            json!({"project_id": other, "gate": "change", "kind": "pm", "change_id": change}),
            "project_id",
            "change_project_mismatch",
        ),
        (
            json!({"project_id": own, "gate": "change", "kind": "pm",
                   "change_id": Uuid::now_v7()}),
            "change_id",
            "not_found",
        ),
    ] {
        let error = ask(input).await.expect_err("the request is refused");
        assert_eq!(error.status, 422, "{}", error.detail);
        assert_eq!(error.errors[0].field, field, "{:?}", error.errors);
        assert_eq!(error.errors[0].code, code, "{:?}", error.errors);
    }
    assert_eq!(
        approval_count(&pg, seeded.tenant_id).await,
        0,
        "a refused request opens no gate"
    );

    // The request names the change only: its project follows from the change.
    let outcome = ask(json!({"gate": "change", "kind": "pm", "change_id": change}))
        .await
        .expect("the change is requested");
    assert_eq!(outcome.status, 200, "{}", outcome.body);
    let (gate, project_id, named, status): (String, Option<Uuid>, Option<String>, String) =
        sqlx::query_as(
            "SELECT gate, project_id, meta->>'change_id', status FROM approval
              WHERE tenant_id = $1",
        )
        .bind(seeded.tenant_id)
        .fetch_one(&pg.super_pool)
        .await
        .expect("read the one gate");
    assert_eq!(gate, "change");
    assert_eq!(project_id, Some(own), "the gate of the change's project");
    assert_eq!(named, Some(change.to_string()));
    assert_eq!(status, "pending");
}

/// An approval applies the effect its gate is named for and nothing else. A decision that cannot
/// apply that effect is refused and stores nothing, so the gate can still be rejected.
///
/// @verify=OWNEFFECT.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_decision_applies_the_effect_of_its_gate() {
    let (pg, running, seeded) = running_fixture().await;
    let own = project(&pg, seeded.tenant_id, None, json!({})).await;
    let baseline = approved_baseline(&pg, seeded.tenant_id, own, seeded.user_id).await;
    let change = open_change(&pg, seeded.tenant_id, own, baseline).await;
    let next: Uuid = sqlx::query_scalar(
        "INSERT INTO project_baseline (tenant_id, project_id, kind, snapshot, taken_by)
         VALUES ($1, $2, 'scope', '{}'::jsonb, $3) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(own)
    .bind(seeded.user_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the baseline that waits for approval");

    // The `change` gate approves the change, although the gate also carries a baseline.
    let both = json!({"baseline_id": next, "change_id": change});
    let change_gate = pending_gate(&pg, &seeded, own, "change", both).await;
    let (status, body) = decide(&running, change_gate, "approve").await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(change_status(&pg, change).await, "approved");
    assert_eq!(
        baseline_approver(&pg, next).await,
        None,
        "the baseline still waits"
    );

    // The `baseline` gate approves the baseline, although it names the change that caused it.
    let second = open_change(&pg, seeded.tenant_id, own, baseline).await;
    let both = json!({"baseline_id": next, "change_id": second});
    let baseline_gate = pending_gate(&pg, &seeded, own, "baseline", both).await;
    let (status, body) = decide(&running, baseline_gate, "approve").await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(
        baseline_approver(&pg, next).await,
        Some(support::reviewer_id(&pg).await)
    );
    assert_eq!(
        change_status(&pg, second).await,
        "open",
        "only its own gate approves a change"
    );

    // A gate from before the rule may name a change of another project.
    let other = project(&pg, seeded.tenant_id, None, json!({})).await;
    let foreign = pending_gate(&pg, &seeded, other, "change", json!({"change_id": second})).await;
    let (status, body) = decide(&running, foreign, "approve").await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], "change_project_mismatch", "{body}");
    assert_eq!(gate_state(&pg, foreign).await, ("pending".to_owned(), 0));
    assert_eq!(change_status(&pg, second).await, "open");

    let (status, body) = decide(&running, foreign, "reject").await;
    assert_eq!(status, 200, "the gate is open to a rejection: {body}");
    assert_eq!(gate_state(&pg, foreign).await, ("rejected".to_owned(), 1));
    assert_eq!(change_status(&pg, second).await, "open");
}
