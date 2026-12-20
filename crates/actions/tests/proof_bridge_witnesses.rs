//! Executable, contract-derived witnesses for the CONTRADICTED audit scenarios
//! (proof/audit/verdicts.json, #2675; the eleven #2581 rows fixed by #2718 plus #2460's
//! svc-31.2).
//!
//! Each test drives the real action handler against a fresh Postgres test database and
//! asserts the clause the AS document requires. At the current code each test fails with
//! `CONTRADICTED <verify>: observed ...; required ...`; when the behaviour is fixed the
//! test passes. The runner is `python3 proof/audit/witnesses/proof_bridge.py <verify>`.

#[path = "support/mod.rs"]
mod support;

#[path = "../../api/tests/architecture_support/mod.rs"]
mod arch;

use conveyor_actions::{
    ActionError, Authority, InvokeOutcome, InvokeRequest, Precondition, invoke, registry,
};
use conveyor_auth::Role;
use conveyor_domain::TenantId;
use conveyor_store::begin_scoped;
use serde_json::{Value, json};
use uuid::Uuid;

const APP_KEY: &str = "conveyor-test";
const TOKEN: &str = "dev:alice";

fn contradict(verify: &str, observed: impl std::fmt::Display, required: &str) -> ! {
    panic!("CONTRADICTED {verify}: observed {observed}; required {required}");
}

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

fn text(value: &Value, field: &str) -> String {
    value[field]
        .as_str()
        .unwrap_or_else(|| panic!("{field} is not a string in {value}"))
        .to_owned()
}

fn request_with(
    actor: Uuid,
    action: &str,
    input: Value,
    precondition: Option<Precondition>,
) -> InvokeRequest {
    InvokeRequest {
        credential_alias: None,
        action: action.to_owned(),
        input,
        precondition,
        idempotency_key: None,
        approval_id: None,
        actor_id: actor,
        actor_kind: "user".to_owned(),
        role: Role::Admin,
        policy: Default::default(),
        authority: Authority::Role,
        request_id: Some(format!("rid-proof-{}", Uuid::now_v7())),
        trace_id: Some("trace-proof-bridge".to_owned()),
        depth: 0,
        app_key: APP_KEY.to_owned(),
        usage: None::<conveyor_actions::UsageContext>,
    }
}

fn request(actor: Uuid, action: &str, input: Value) -> InvokeRequest {
    request_with(actor, action, input, None)
}

async fn call(
    pg: &support::Pg,
    tenant: TenantId,
    request: InvokeRequest,
) -> Result<InvokeOutcome, ActionError> {
    invoke(&pg.runtime, registry(), tenant, request).await
}

fn describe_error(error: &ActionError) -> String {
    format!("HTTP {} {} ({})", error.status, error.code, error.detail)
}

fn describe_outcome(outcome: &InvokeOutcome) -> String {
    format!("HTTP {} {}", outcome.status, outcome.body)
}

// ── shared dev.* fixture helpers (the same shape as crates/actions/tests/dev_family.rs) ──

async fn ok(pg: &support::Pg, tenant: TenantId, actor: Uuid, action: &str, input: Value) -> Value {
    let outcome = call(pg, tenant, request(actor, action, input))
        .await
        .unwrap_or_else(|error| panic!("{action} refused: {}", describe_error(&error)));
    output(&outcome.body).clone()
}

async fn record_result(
    pg: &support::Pg,
    tenant: TenantId,
    actor: Uuid,
    development_project_id: &str,
    step: &str,
    evidence: Value,
) -> Result<Value, ActionError> {
    call(
        pg,
        tenant,
        request(
            actor,
            "dev.implement",
            json!({
                "development_project_id": development_project_id,
                "step": step,
                "evidence": evidence,
            }),
        ),
    )
    .await
    .map(|outcome| output(&outcome.body).clone())
}

async fn record(
    pg: &support::Pg,
    tenant: TenantId,
    actor: Uuid,
    development_project_id: &str,
    step: &str,
    evidence: Value,
) -> Value {
    record_result(pg, tenant, actor, development_project_id, step, evidence)
        .await
        .unwrap_or_else(|error| panic!("record {step} refused: {}", describe_error(&error)))
}

async fn coder(pg: &support::Pg, tenant: TenantId) -> Uuid {
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO app_user (oidc_subject, email, display_name)
         VALUES ('dev:coder', 'coder@dev.invalid', 'Coder')
         ON CONFLICT (oidc_subject) WHERE oidc_subject IS NOT NULL
         DO UPDATE SET display_name = excluded.display_name
         RETURNING id",
    )
    .fetch_one(&pg.owner)
    .await
    .expect("insert the implementer");
    let mut tx = begin_scoped(&pg.owner, tenant)
        .await
        .expect("scope the membership");
    sqlx::query(
        "INSERT INTO membership (tenant_id, user_id, role) VALUES ($1, $2, 'admin')
         ON CONFLICT (tenant_id, user_id) DO NOTHING",
    )
    .bind(tenant.as_uuid())
    .bind(id)
    .execute(&mut *tx)
    .await
    .expect("the implementer's membership");
    tx.commit().await.expect("commit");
    id
}

async fn open(
    pg: &support::Pg,
    tenant: TenantId,
    admin: Uuid,
    implementer: Uuid,
    tag: &str,
) -> Value {
    ok(
        pg,
        tenant,
        admin,
        "dev.open",
        json!({
            "title": format!("#2675 witness {tag} {}", Uuid::now_v7().simple()),
            "repo": "nonagenticai/conveyor",
            "lane": format!("issue/1420-{tag}-{}", Uuid::now_v7().simple()),
            "implementer_id": implementer,
            "acceptance_command": "cargo test -p conveyor-actions --test proof_bridge_witnesses",
        }),
    )
    .await
}

async fn gate(
    pg: &support::Pg,
    tenant: TenantId,
    actor: Uuid,
    action: &str,
    development_project_id: &str,
) -> Value {
    ok(
        pg,
        tenant,
        actor,
        action,
        json!({"development_project_id": development_project_id}),
    )
    .await
}

async fn decide(pg: &support::Pg, tenant: TenantId, actor: Uuid, approval_id: &str) -> Value {
    ok(
        pg,
        tenant,
        actor,
        "approvals.decide",
        json!({"approval_id": approval_id, "decision": "approve"}),
    )
    .await
}

fn head_sha() -> String {
    format!("{:040x}", Uuid::now_v7().as_u128())
}

async fn pipeline(
    pg: &support::Pg,
    tenant: TenantId,
    actor: Uuid,
    development_project_id: &str,
    tag: &str,
) -> String {
    let head = head_sha();
    record(
        pg,
        tenant,
        actor,
        development_project_id,
        "branch",
        json!({"name": format!("issue/1420-{tag}"), "base": "main"}),
    )
    .await;
    record(
        pg,
        tenant,
        actor,
        development_project_id,
        "pull_request",
        json!({
            "number": 1420,
            "url": "https://github.com/nonagenticai/conveyor/pull/1420",
            "head_sha": head,
            "paths": ["crates/actions/src/development.rs"],
        }),
    )
    .await;
    record(
        pg,
        tenant,
        actor,
        development_project_id,
        "ci",
        json!({"run_id": format!("run-{tag}"), "sha": head, "verdict": "green"}),
    )
    .await;
    head
}

async fn review_approved(
    pg: &support::Pg,
    tenant: TenantId,
    implementer: Uuid,
    reviewer: Uuid,
    development_project_id: &str,
) -> String {
    let review = gate(
        pg,
        tenant,
        implementer,
        "dev.verify",
        development_project_id,
    )
    .await;
    let approval_id = text(&review, "approval_id");
    decide(pg, tenant, reviewer, &approval_id).await;
    approval_id
}

const DIGEST: &str = "sha256:1111111111111111111111111111111111111111111111111111111111111111";
const RESTORED: &str = "sha256:2222222222222222222222222222222222222222222222222222222222222222";

async fn deployed(
    pg: &support::Pg,
    tenant: TenantId,
    admin: Uuid,
    implementer: Uuid,
    reviewer: Uuid,
    tag: &str,
) -> String {
    let project = open(pg, tenant, admin, implementer, tag).await;
    let id = text(&project, "id");
    let ci_head = pipeline(pg, tenant, implementer, &id, tag).await;
    review_approved(pg, tenant, implementer, reviewer, &id).await;

    let merge = gate(pg, tenant, implementer, "dev.merge", &id).await;
    let merge_id = text(&merge, "approval_id");
    decide(pg, tenant, admin, &merge_id).await;
    record(
        pg,
        tenant,
        implementer,
        &id,
        "merge",
        json!({"merge_sha": ci_head}),
    )
    .await;
    record(
        pg,
        tenant,
        implementer,
        &id,
        "rollback_plan",
        json!({
            "prior_digest": "sha256:0000000000000000000000000000000000000000000000000000000000000000",
            "method": "flux: pin the image digest back to the previous release",
            "tested": true,
            "backward_compatible": true,
            "evidence": ["staging rollback exercised 2026-12-03; /health 200 at the prior digest"],
        }),
    )
    .await;

    let deploy = gate(pg, tenant, implementer, "dev.release", &id).await;
    let deploy_id = text(&deploy, "approval_id");
    decide(pg, tenant, admin, &deploy_id).await;
    record(
        pg,
        tenant,
        implementer,
        &id,
        "deploy",
        json!({"digest": DIGEST, "revision": "t6-1420", "migration_generation": 70}),
    )
    .await;
    record(
        pg,
        tenant,
        implementer,
        &id,
        "live_verify",
        json!({
            "health_status": 200,
            "serving_digest": DIGEST,
            "acceptance_command": "cargo test -p conveyor-actions --test proof_bridge_witnesses",
            "acceptance_exit": 0,
        }),
    )
    .await;
    id
}

async fn metric_threshold_rows(pg: &support::Pg, tenant_id: Uuid, level: &str) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM metric_threshold WHERE tenant_id = $1 AND level = $2")
        .bind(tenant_id)
        .bind(level)
        .fetch_one(&pg.super_pool)
        .await
        .expect("count metric_threshold rows")
}

// ── svc-01.3: an update without its precondition is refused ──────────────────────────────

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore = "contradicted contract witness; run via proof/audit/witnesses/proof_bridge.py"]
async fn svc_01_3_update_without_precondition_is_refused_with_409() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let suffix = Uuid::now_v7().simple().to_string();

    let created = call(
        &pg,
        seeded.tenant,
        request(
            seeded.user_id,
            "portfolios.create",
            json!({"key": format!("p-{suffix}"), "name": format!("Portfolio {suffix}")}),
        ),
    )
    .await
    .unwrap_or_else(|error| panic!("portfolios.create failed: {}", describe_error(&error)));
    assert_eq!(created.status, 201, "{}", created.body);
    let id = text(output(&created.body), "id");

    // No If-Match: the contract requires a 409 refusal and the stored row keeps version 1.
    let updated = call(
        &pg,
        seeded.tenant,
        request(
            seeded.user_id,
            "portfolios.update",
            json!({"id": id, "name": "should not land"}),
        ),
    )
    .await;
    let version: i64 =
        sqlx::query_scalar("SELECT version FROM portfolio WHERE tenant_id = $1 AND id = $2")
            .bind(seeded.tenant_id)
            .bind(Uuid::parse_str(&id).expect("portfolio uuid"))
            .fetch_one(&pg.super_pool)
            .await
            .expect("read the portfolio version");

    match updated {
        Err(error) if error.status == 409 => {
            assert_eq!(
                version, 1,
                "a refusal must leave the stored row at version 1"
            );
        }
        Err(error) => contradict(
            "svc-01.3",
            format!("{} (stored row version {version})", describe_error(&error)),
            "a missing matching If-Match on portfolios.update is refused with 409 and the row keeps version 1",
        ),
        Ok(outcome) => contradict(
            "svc-01.3",
            format!(
                "{} (stored row version {version})",
                describe_outcome(&outcome)
            ),
            "a missing matching If-Match on portfolios.update is refused with 409 and the row keeps version 1",
        ),
    }
}

// ── svc-06.4: a superseded artefact keeps its identity ────────────────────────────────────

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore = "contradicted contract witness; run via proof/audit/witnesses/proof_bridge.py"]
async fn svc_06_4_supersede_leaves_predecessor_row_and_version_unchanged() {
    let f = arch::fixture().await;
    arch::seed_standard(&f).await;
    let project = arch::project(&f.running, "architecture").await;
    let artifact_type_id = arch::type_id(&f.running, "compliance_review").await;
    let created = arch::artifact(
        &f.running,
        "g",
        "hld",
        "catalog",
        "compliance_review",
        arch::artifact_extra(
            &f,
            &project,
            "compliance_review",
            "catalog",
            artifact_type_id,
        )
        .await,
    )
    .await;
    let source_id = arch::id_of(&created);
    let _approved = arch::approve_artifact(&f.running, &source_id).await;

    let source_uuid = Uuid::parse_str(&source_id).expect("artifact uuid");
    let before: (String, i64) = sqlx::query_as(
        "SELECT status, version FROM architecture_artifact WHERE tenant_id = $1 AND id = $2",
    )
    .bind(f.seeded.tenant_id)
    .bind(source_uuid)
    .fetch_one(&f.pg.super_pool)
    .await
    .expect("read the predecessor row before superseding");
    let if_match = format!("\"{}\"", before.1);
    let (status, _draft) = arch::call(
        &f.running,
        "architecture.artifacts_supersede",
        json!({"id": source_id}),
        Some(&if_match),
    )
    .await;

    let after: (String, i64, Option<Uuid>) = sqlx::query_as(
        "SELECT status, version, superseded_by_id FROM architecture_artifact
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(f.seeded.tenant_id)
    .bind(source_uuid)
    .fetch_one(&f.pg.super_pool)
    .await
    .expect("read the predecessor row after superseding");

    if after.0 != before.0 || after.1 != before.1 {
        contradict(
            "svc-06.4",
            format!(
                "supersede HTTP {status} mutated predecessor row from status='{}', version={} to \
                 status='{}', version={}, superseded_by_id={:?}",
                before.0, before.1, after.0, after.1, after.2
            ),
            "the successor links to the predecessor by pinned id and the predecessor row and version are unchanged",
        );
    }
}

// ── svc-10.4: completion without evidence is refused ─────────────────────────────────────

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore = "contradicted contract witness; run via proof/audit/witnesses/proof_bridge.py"]
async fn svc_10_4_done_without_evidence_is_refused_with_409() {
    let (pg, seeded) = support::work_package::fixture().await;
    sqlx::query("UPDATE card_type SET definition = $1 WHERE tenant_id = $2 AND code = 'feature'")
        .bind(json!({ "acceptance": ["DONE: the work is finished"] }))
        .bind(seeded.tenant_id)
        .execute(&pg.super_pool)
        .await
        .expect("set the feature Definition of Done");
    let (board, active, done) = support::work_package::board_and_lanes(&pg, &seeded).await;
    let (card, version) =
        support::work_package::create_card_of_type(&pg, &seeded, &board, &active, "feature").await;

    let moved = support::work_package::move_to_done(&pg, &seeded, &card, version, &done).await;
    match moved {
        Err(error) if error.status == 409 => {}
        Err(error) => contradict(
            "svc-10.4",
            describe_error(&error),
            "moving a card to done with no evidence linked is refused with 409 and the card is not marked done",
        ),
        Ok(outcome) => contradict(
            "svc-10.4",
            describe_outcome(&outcome),
            "moving a card to done with no evidence linked is refused with 409 and the card is not marked done",
        ),
    }
}

// ── svc-20.2: a threshold change without measured evidence is refused ────────────────────

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore = "contradicted contract witness; run via proof/audit/witnesses/proof_bridge.py"]
async fn svc_20_2_threshold_update_without_measured_evidence_is_refused() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let before = metric_threshold_rows(&pg, seeded.tenant_id, "C1").await;

    let raised = call(
        &pg,
        seeded.tenant,
        request(
            seeded.user_id,
            "metrics.threshold_update",
            json!({"level": "C1", "metrics": {"approvals.approval_rate": 0.8}}),
        ),
    )
    .await;
    let after = metric_threshold_rows(&pg, seeded.tenant_id, "C1").await;

    match raised {
        Err(error) if error.status >= 400 && after == before => {}
        Err(error) => contradict(
            "svc-20.2",
            format!(
                "{} (threshold rows {} -> {})",
                describe_error(&error),
                before,
                after
            ),
            "metrics.threshold_update with no crossing measurement is refused and the stored threshold is unchanged",
        ),
        Ok(outcome) => contradict(
            "svc-20.2",
            format!(
                "{} version={} (threshold rows {} -> {})",
                describe_outcome(&outcome),
                output(&outcome.body)["version"],
                before,
                after
            ),
            "metrics.threshold_update with no crossing measurement is refused and the stored threshold is unchanged",
        ),
    }
}

// ── svc-25.2: schema-invalid input is refused before the backend ─────────────────────────

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore = "contradicted contract witness; run via proof/audit/witnesses/proof_bridge.py"]
async fn svc_25_2_schema_invalid_tools_call_writes_no_tool_call_row() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let schema = json!({
        "type": "object",
        "properties": {"message": {"type": "string"}},
        "required": ["message"],
        "additionalProperties": false
    });

    let run_id: Uuid = {
        let mut tx = begin_scoped(&pg.owner, seeded.tenant)
            .await
            .expect("scope the run fixture");
        let project_id: Uuid = sqlx::query_scalar(
            "INSERT INTO project (tenant_id, key, name) VALUES ($1, $2, $3) RETURNING id",
        )
        .bind(seeded.tenant_id)
        .bind(format!("WIT-{}", Uuid::now_v7().simple()))
        .bind("Proof bridge witness")
        .fetch_one(&mut *tx)
        .await
        .expect("insert project");
        let run_id: Uuid = sqlx::query_scalar(
            "INSERT INTO run (tenant_id, project_id, status)
             VALUES ($1, $2, 'running') RETURNING id",
        )
        .bind(seeded.tenant_id)
        .bind(project_id)
        .fetch_one(&mut *tx)
        .await
        .expect("insert run");
        let toolkit_id: Uuid = sqlx::query_scalar(
            "INSERT INTO toolkit (tenant_id, key, toolkit_version, title, service, owner, status,
                                  auth_adapter)
             VALUES ($1, 'fixtures', 1, 'fixtures toolkit', 'fixtures', 'platform', 'published',
                     'none') RETURNING id",
        )
        .bind(seeded.tenant_id)
        .fetch_one(&mut *tx)
        .await
        .expect("insert toolkit");
        sqlx::query(
            "INSERT INTO tool (tenant_id, toolkit_id, key, input_schema, effect, timeout_secs,
                               handler_action, status)
             VALUES ($1, $2, 'echo', $3, 'read', 30, 'fixtures.echo', 'published')",
        )
        .bind(seeded.tenant_id)
        .bind(toolkit_id)
        .bind(&schema)
        .execute(&mut *tx)
        .await
        .expect("insert tool");
        sqlx::query(
            "INSERT INTO tool_binding (tenant_id, run_id, toolkit_id, effect_ceiling, enabled)
             VALUES ($1, $2, $3, 'read', true)",
        )
        .bind(seeded.tenant_id)
        .bind(run_id)
        .bind(toolkit_id)
        .execute(&mut *tx)
        .await
        .expect("insert tool binding");
        tx.commit().await.expect("commit the tool fixture");
        run_id
    };

    let result = call(
        &pg,
        seeded.tenant,
        request(
            seeded.user_id,
            "tools.call",
            json!({"run_id": run_id, "tool": "fixtures.echo", "input": {"message": 42}}),
        ),
    )
    .await;
    let rows: i64 =
        sqlx::query_scalar("SELECT count(*) FROM tool_call WHERE tenant_id = $1 AND run_id = $2")
            .bind(seeded.tenant_id)
            .bind(run_id)
            .fetch_one(&pg.super_pool)
            .await
            .expect("count tool_call rows");
    let statuses: Vec<String> =
        sqlx::query_scalar("SELECT status FROM tool_call WHERE tenant_id = $1 AND run_id = $2")
            .bind(seeded.tenant_id)
            .bind(run_id)
            .fetch_all(&pg.super_pool)
            .await
            .expect("read tool_call statuses");

    match result {
        Err(error) if error.status == 422 && rows == 0 => {}
        Err(error) => contradict(
            "svc-25.2",
            format!(
                "{} and {rows} tool_call row(s) {:?}",
                describe_error(&error),
                statuses
            ),
            "a schema-invalid tools.call is refused with 422 and no backend call and no tool_call row occur",
        ),
        Ok(outcome) => contradict(
            "svc-25.2",
            format!(
                "{} and {rows} tool_call row(s) {:?}",
                describe_outcome(&outcome),
                statuses
            ),
            "a schema-invalid tools.call is refused with 422 and no backend call and no tool_call row occur",
        ),
    }
}

// ── svc-29.1: a unit is merged only after its gate is green ──────────────────────────────

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore = "contradicted contract witness; run via proof/audit/witnesses/proof_bridge.py"]
async fn svc_29_1_merge_is_recorded_against_the_ci_head() {
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let reviewer = support::reviewer_id(&pg).await;
    let implementer = coder(&pg, alice.tenant).await;
    let project = open(&pg, alice.tenant, alice.user_id, implementer, "w291").await;
    let id = text(&project, "id");
    let ci_head = pipeline(&pg, alice.tenant, implementer, &id, "w291").await;
    review_approved(&pg, alice.tenant, implementer, reviewer, &id).await;
    let merge = gate(&pg, alice.tenant, implementer, "dev.merge", &id).await;
    let merge_id = text(&merge, "approval_id");
    decide(&pg, alice.tenant, alice.user_id, &merge_id).await;

    let mut other = head_sha();
    while other == ci_head {
        other = head_sha();
    }
    match record_result(
        &pg,
        alice.tenant,
        implementer,
        &id,
        "merge",
        json!({"merge_sha": other}),
    )
    .await
    {
        Ok(step) => {
            let stored = step["evidence"]["merge_sha"].as_str().unwrap_or_default();
            if stored != ci_head {
                contradict(
                    "svc-29.1",
                    format!(
                        "merge accepted with merge_sha={stored} while the green CI step records head {ci_head}"
                    ),
                    "the merge is recorded against the exact CI head and the unit's evidence names the verdict",
                );
            }
        }
        Err(_) => {
            // A refusal of a merge_sha that does not match the CI head satisfies the binding.
        }
    }
}

// ── svc-29.2: a merge before a green verdict is refused ──────────────────────────────────

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore = "contradicted contract witness; run via proof/audit/witnesses/proof_bridge.py"]
async fn svc_29_2_merge_with_red_ci_is_refused_with_409() {
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let implementer = coder(&pg, alice.tenant).await;
    let project = open(&pg, alice.tenant, alice.user_id, implementer, "w292").await;
    let id = text(&project, "id");
    let head = head_sha();
    record(
        &pg,
        alice.tenant,
        implementer,
        &id,
        "branch",
        json!({"name": "issue/1420-w292", "base": "main"}),
    )
    .await;
    record(
        &pg,
        alice.tenant,
        implementer,
        &id,
        "pull_request",
        json!({
            "number": 1420,
            "url": "https://github.com/nonagenticai/conveyor/pull/1420",
            "head_sha": head,
            "paths": ["crates/actions/src/development.rs"],
        }),
    )
    .await;
    record(
        &pg,
        alice.tenant,
        implementer,
        &id,
        "ci",
        json!({"run_id": "run-red", "sha": head, "verdict": "red"}),
    )
    .await;

    let result = call(
        &pg,
        alice.tenant,
        request(
            implementer,
            "dev.merge",
            json!({"development_project_id": id}),
        ),
    )
    .await;
    let approval_rows: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM approval WHERE tenant_id = $1 AND gate = 'development_projects.merge_gate'",
    )
    .bind(alice.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("count merge gate rows");

    match result {
        Err(error) if error.status == 409 && approval_rows == 0 => {}
        Err(error) => contradict(
            "svc-29.2",
            format!(
                "{} (merge gate rows {approval_rows})",
                describe_error(&error)
            ),
            "dev.merge with no passing verdict at the head is refused with 409 and no merge row is written",
        ),
        Ok(outcome) => contradict(
            "svc-29.2",
            format!(
                "{} (merge gate rows {approval_rows})",
                describe_outcome(&outcome)
            ),
            "dev.merge with no passing verdict at the head is refused with 409 and no merge row is written",
        ),
    }
}

// ── svc-29.3: a failed deploy is rolled back ─────────────────────────────────────────────

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore = "contradicted contract witness; run via proof/audit/witnesses/proof_bridge.py"]
async fn svc_29_3_rollback_restores_a_failed_release_not_just_records_evidence() {
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let reviewer = support::reviewer_id(&pg).await;
    let implementer = coder(&pg, alice.tenant).await;
    // Only a passing live_verify is representable through dev.implement; the contract's Given
    // is a release whose live probe failed. A conforming dev.rollback must be driven by that
    // failed probe and restore the previous revision, not accept a caller-supplied digest.
    let id = deployed(
        &pg,
        alice.tenant,
        alice.user_id,
        implementer,
        reviewer,
        "w293",
    )
    .await;

    let result = call(
        &pg,
        alice.tenant,
        request(
            implementer,
            "dev.rollback",
            json!({
                "development_project_id": id,
                "deployed_digest": DIGEST,
                "restored_digest": RESTORED,
                "migration_generation": 70,
                "health_status": 200,
                "evidence": ["caller-supplied rollback evidence"],
            }),
        ),
    )
    .await;

    match result {
        Err(_) => {
            // A refusal when no failed live probe is recorded satisfies the failed-probe gate.
        }
        Ok(outcome) => contradict(
            "svc-29.3",
            format!(
                "{} recorded a RollbackExercise from caller-supplied restored_digest={RESTORED} \
                 with only a passing live_verify and no restore path invoked",
                describe_outcome(&outcome)
            ),
            "given a release that fails its live probe, dev.rollback restores the previous revision and records the failed revision, not erased",
        ),
    }
}

// ── svc-29.4: opening a lane without a claimed unit is refused ───────────────────────────

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore = "contradicted contract witness; run via proof/audit/witnesses/proof_bridge.py"]
async fn svc_29_4_open_without_claimed_issue_or_pushed_lane_is_refused() {
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let implementer = coder(&pg, alice.tenant).await;
    let before: i64 =
        sqlx::query_scalar("SELECT count(*) FROM development_project WHERE tenant_id = $1")
            .bind(alice.tenant_id)
            .fetch_one(&pg.super_pool)
            .await
            .expect("count development projects");
    let lane = format!("issue/1420-unclaimed-{}", Uuid::now_v7().simple());

    let result = call(
        &pg,
        alice.tenant,
        request(
            alice.user_id,
            "dev.open",
            json!({
                "title": format!("unclaimed lane {}", Uuid::now_v7().simple()),
                "repo": "nonagenticai/conveyor",
                "lane": lane,
                "implementer_id": implementer,
                "acceptance_command": "cargo test -p conveyor-actions --test proof_bridge_witnesses",
            }),
        ),
    )
    .await;
    let after: i64 =
        sqlx::query_scalar("SELECT count(*) FROM development_project WHERE tenant_id = $1")
            .bind(alice.tenant_id)
            .fetch_one(&pg.super_pool)
            .await
            .expect("count development projects");

    match result {
        Err(_) if after == before => {}
        Err(error) => contradict(
            "svc-29.4",
            format!(
                "{} (development_project rows {} -> {})",
                describe_error(&error),
                before,
                after
            ),
            "dev.open with no claimed issue and no pushed lane is refused and no lane or claim row is written",
        ),
        Ok(outcome) => contradict(
            "svc-29.4",
            format!(
                "{} accepted lane {lane} with no issue_ref or pushed claim (development_project rows {} -> {})",
                describe_outcome(&outcome),
                before,
                after
            ),
            "dev.open with no claimed issue and no pushed lane is refused and no lane or claim row is written",
        ),
    }
}

// ── svc-41.2: an unbound capability is refused ──────────────────────────────────────────

async fn seed_capability(pg: &support::Pg, seeded: &support::Seeded, label: &str) -> Uuid {
    let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope");
    let code = format!("cap.proof.{}", Uuid::now_v7().simple());
    let capability_id: Uuid = sqlx::query_scalar(
        "INSERT INTO capability (tenant_id, code, label, status)
         VALUES ($1, $2, $3, 'active') RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(code)
    .bind(label)
    .fetch_one(&mut *tx)
    .await
    .expect("insert capability");
    tx.commit().await.expect("commit");
    capability_id
}

async fn seed_strata_token(pg: &support::Pg, seeded: &support::Seeded) {
    let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope");
    conveyor_store::secret::create_secret_tx(
        &mut tx,
        seeded.tenant,
        "strata_rag.token",
        b"stub-token",
        "tenant",
    )
    .await
    .expect("seed the tenant's strata token");
    tx.commit().await.expect("commit");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore = "contradicted contract witness; run via proof/audit/witnesses/proof_bridge.py"]
async fn svc_41_2_unbound_capability_query_is_refused() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;
    let capability_id = seed_capability(&pg, &seeded, "Unbound capability").await;

    let (status, body) = running
        .invoke(
            "knowledge.query",
            TOKEN,
            json!({"capability_id": capability_id, "query": "what is the answer"}),
            None,
            None,
            None,
        )
        .await;
    let retrieval_rows: i64 =
        sqlx::query_scalar("SELECT count(*) FROM knowledge_retrieval WHERE tenant_id = $1")
            .bind(seeded.tenant_id)
            .fetch_one(&pg.super_pool)
            .await
            .expect("count knowledge_retrieval rows");

    if status < 400 || retrieval_rows != 0 {
        contradict(
            "svc-41.2",
            format!(
                "knowledge.query returned HTTP {status} body {body} (knowledge_retrieval rows {retrieval_rows})"
            ),
            "a capability with no published pack binding is refused and no query reaches the knowledge service",
        );
    }
}

// ── svc-41.3: an unavailable knowledge service fails closed ──────────────────────────────

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore = "contradicted contract witness; run via proof/audit/witnesses/proof_bridge.py"]
async fn svc_41_3_unreachable_strata_fails_closed_by_default() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;
    let capability_id = seed_capability(&pg, &seeded, "Bound capability").await;
    seed_strata_token(&pg, &seeded).await;

    // A local unreachable/down strata stub: the pack leaf lookup answers 503.
    let app = axum::Router::new().route(
        "/api/platform/packs/{key}/{version}/stores",
        axum::routing::get(|| async {
            (
                axum::http::StatusCode::SERVICE_UNAVAILABLE,
                axum::Json(json!({"error": "strata unreachable"})),
            )
        }),
    );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind strata stub");
    let base = format!("http://{}", listener.local_addr().expect("addr"));
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    support::set_env("CONVEYOR_EXTERNAL_STRATA_RAG_URL", &base);

    // Bind with no `required` field: the contract requires fail-closed by default.
    let (bind_status, bind_body) = running
        .invoke(
            "capabilities.bind_knowledge",
            TOKEN,
            json!({
                "capability_id": capability_id,
                "pack_key": "proofpack",
                "pack_version": 1,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(bind_status, 200, "bind knowledge: {bind_body}");

    let (status, body) = running
        .invoke(
            "knowledge.query",
            TOKEN,
            json!({"capability_id": capability_id, "query": "what is the answer"}),
            None,
            None,
            None,
        )
        .await;
    if status < 400 {
        contradict(
            "svc-41.3",
            format!(
                "knowledge.query returned HTTP {status} body {body} for an unreachable strata pack on the default binding"
            ),
            "an unreachable knowledge service fails the call before returning a hit and the error names the missing endpoint or credential",
        );
    }
}

// ── svc-31.2: a lead without a recorded consent or owner is refused ──────────────────────

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore = "contradicted contract witness; run via proof/audit/witnesses/proof_bridge.py"]
async fn svc_31_2_lead_capture_accepts_an_unconsented_lead() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let captured = call(
        &pg,
        seeded.tenant,
        request(
            seeded.user_id,
            "lead.capture",
            json!({"address": "unconsented@example.com", "source": "witness-site"}),
        ),
    )
    .await;
    match captured {
        Err(error) if error.status == 422 => {}
        Err(error) => contradict(
            "svc-31.2",
            describe_error(&error),
            "a lead without a recorded consent or accountable owner is refused 422 and no campaign or lead row is written",
        ),
        Ok(outcome) => contradict(
            "svc-31.2",
            describe_outcome(&outcome),
            "a lead without a recorded consent or accountable owner is refused 422 and no campaign or lead row is written",
        ),
    }
}
