//! T6 — the development project (SPEC_V2 §5.2, §5.4, §6.4, §9.1, §9.3, §12 T6; issue #80).
//!
//! Six offline scenarios:
//!
//! * P1.1 `a_development_project_records_every_step_from_lane_to_live_verify`
//! * P1.2 `a_red_ci_run_refuses_the_merge_gate`
//! * P2.1 `a_development_project_cannot_change_the_gates_that_judge_it`
//! * P2.2 `the_implementer_cannot_decide_its_own_merge_gate`
//! * P2.3 `auto_merge_defaults_off_and_reads_the_tenant_policy_row`
//! * P3.1 `a_deploy_without_a_tested_rollback_is_refused`
//! * P3.2 `an_exercised_rollback_records_both_digests_and_the_schema_generation`
//! * P3.2 `an_application_rollback_across_a_non_additive_migration_is_refused`
//!
//! P1.3 and P3.2's live half are proven against the deployed revision after the merge and
//! recorded on the issue with the deployed digest; the offline half records the exercised
//! rollback's evidence, including the schema generation (issue #669).

use crate::support;

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use axum::routing::get;
use conveyor_actions::{InvokeRequest, invoke, registry};
use conveyor_auth::Role;
use conveyor_domain::TenantId;
use conveyor_domain::development::ApproverKind;
use conveyor_store as store;
use serde_json::{Value, json};
use uuid::Uuid;

/// The ops client reads `OPS_API_URL`/`OPS_TOKEN` from the process environment, so tests that
/// point it at their own stub serialise on this lock.
static OPS_ENV: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

/// A whole-second instant `offset_hours` from now. Postgres stores `timestamptz` at microsecond
/// precision, so a value with nanoseconds would not read back byte-identical.
fn at(offset_hours: i64) -> chrono::DateTime<chrono::Utc> {
    let now = chrono::Utc::now() + chrono::Duration::hours(offset_hours);
    chrono::DateTime::from_timestamp(now.timestamp(), 0).expect("a whole-second instant")
}

/// A request as an admin principal. The scopes are the target's; the T6 rules under test are
/// identity rules (the implementer versus everyone else), so every principal holds admin — a
/// refusal is then the rule's, never a missing scope.
fn request(actor: Uuid, action: &str, input: Value) -> InvokeRequest {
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
        authority: conveyor_actions::Authority::Role,
        credential_alias: None,
        request_id: Some(format!("rid-{action}")),
        trace_id: Some(format!("trace-{action}")),
        depth: 0,
        app_key: "conveyor-test".to_owned(),
        usage: None::<conveyor_actions::UsageContext>,
    }
}

async fn ok(pg: &support::Pg, tenant: TenantId, actor: Uuid, action: &str, input: Value) -> Value {
    let outcome = invoke(
        &pg.runtime,
        registry(),
        tenant,
        request(actor, action, input),
    )
    .await
    .unwrap_or_else(|error| panic!("{action} refused: {} — {}", error.code, error.detail));
    outcome.body["output"].clone()
}

async fn refused(
    pg: &support::Pg,
    tenant: TenantId,
    actor: Uuid,
    action: &str,
    input: Value,
) -> conveyor_actions::ActionError {
    invoke(
        &pg.runtime,
        registry(),
        tenant,
        request(actor, action, input),
    )
    .await
    .expect_err(&format!("{action} must be refused"))
}

/// Close with the GitHub sources a test stub supplies (#1480). The stub registers the project's
/// own recorded CI run, so the resolution and the evidence cannot disagree.
async fn close_with_github(
    pg: &support::Pg,
    tenant: TenantId,
    actor: Uuid,
    development_project_id: &str,
    github: &support::GitHubStub,
) -> Value {
    if let Some((run_id, head)) = support::ci_evidence(pg, tenant, development_project_id).await {
        github.add_run(&run_id, "success", &head);
    }
    // #2310 Design A: the close re-observes the public digest route. The fixture's probe serves
    // the recorded digest, so this test's subject (the other closure rules) is unchanged.
    let _probe = support::seed_live_check_probe(pg, tenant, development_project_id).await;
    let outcome = conveyor_actions::invoke_with_build(
        &pg.runtime,
        registry(),
        tenant,
        request(
            actor,
            "development_projects.close",
            json!({"development_project_id": development_project_id}),
        ),
        Default::default(),
        github.sources(),
    )
    .await
    .unwrap_or_else(|error| {
        panic!(
            "development_projects.close refused: {} — {}",
            error.code, error.detail
        )
    });
    outcome.body["output"].clone()
}

/// A third principal, so the implementer, the reviewer and the deciding admin are three people.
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
    let mut tx = store::begin_scoped(&pg.owner, tenant)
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

async fn charter(
    pg: &support::Pg,
    tenant: TenantId,
    admin: Uuid,
    implementer: Uuid,
    tag: &str,
) -> Value {
    // A chartered project builds its board from the tenant's `standard` board template.
    support::seed_board_template(pg, tenant).await;
    ok(
        pg,
        tenant,
        admin,
        "development_projects.charter",
        json!({
            "title": format!("T6 development {tag} {}", Uuid::now_v7().simple()),
            "repo": "nonagenticai/conveyor",
            "lane": format!("issue/80-{tag}-{}", Uuid::now_v7().simple()),
            "implementer_id": implementer,
            "acceptance_command": "cargo test -p conveyor-actions --test development_project",
            "instrument_ref": "eval:development-project-v1",
        }),
    )
    .await
}

async fn record(
    pg: &support::Pg,
    tenant: TenantId,
    actor: Uuid,
    development_project_id: &str,
    step: &str,
    evidence: Value,
) {
    ok(
        pg,
        tenant,
        actor,
        "development_projects.record_step",
        json!({
            "development_project_id": development_project_id,
            "step": step,
            "evidence": evidence,
        }),
    )
    .await;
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

/// branch → PR → green CI. The PR records its changed paths so the auto-merge path scope has
/// real evidence to evaluate.
async fn pipeline(
    pg: &support::Pg,
    tenant: TenantId,
    actor: Uuid,
    development_project_id: &str,
    pipeline_tag: &str,
) -> String {
    let head = head_sha();
    let lane: String = format!("issue/80-{pipeline_tag}");
    record(
        pg,
        tenant,
        actor,
        development_project_id,
        "branch",
        json!({"name": lane, "base": "main"}),
    )
    .await;
    record(
        pg,
        tenant,
        actor,
        development_project_id,
        "pull_request",
        json!({
            "number": 80,
            "url": "https://github.com/nonagenticai/conveyor/pull/80",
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
        json!({"run_id": format!("run-{pipeline_tag}"), "sha": head, "verdict": "green"}),
    )
    .await;
    head
}

/// The review gate opened and approved by a principal other than the implementer.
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
        "development_projects.review_gate",
        development_project_id,
    )
    .await;
    let approval_id = review["approval_id"]
        .as_str()
        .expect("a review approval id")
        .to_owned();
    decide(pg, tenant, reviewer, &approval_id).await;
    approval_id
}

/// branch → PR → CI → independent review → merge gate → merge. The merge gate is left for the
/// caller to decide unless `merger` decides it here.
async fn merged(
    pg: &support::Pg,
    tenant: TenantId,
    admin: Uuid,
    implementer: Uuid,
    reviewer: Uuid,
    tag: &str,
) -> String {
    let project = charter(pg, tenant, admin, implementer, tag).await;
    let development_project_id = project["id"].as_str().expect("a project id").to_owned();
    let ci_head = pipeline(pg, tenant, implementer, &development_project_id, tag).await;
    review_approved(pg, tenant, implementer, reviewer, &development_project_id).await;
    let merge_gate = gate(
        pg,
        tenant,
        implementer,
        "development_projects.merge_gate",
        &development_project_id,
    )
    .await;
    let approval_id = merge_gate["approval_id"]
        .as_str()
        .expect("a merge approval id")
        .to_owned();
    decide(pg, tenant, admin, &approval_id).await;
    record(
        pg,
        tenant,
        implementer,
        &development_project_id,
        "merge",
        json!({"merge_sha": ci_head}),
    )
    .await;
    development_project_id
}

/// branch → PR → CI → review → merge → tested rollback plan → deploy gate → deploy → live
/// check. The deploy records the schema generation (`migration_generation`); the caller
/// decides the plan's expand/contract declaration.
#[allow(clippy::too_many_arguments)]
async fn deployed(
    pg: &support::Pg,
    tenant: TenantId,
    admin: Uuid,
    implementer: Uuid,
    reviewer: Uuid,
    tag: &str,
    digest: &str,
    migration_generation: i64,
    rollback_plan: Value,
    check_url: &str,
) -> String {
    let development_project_id = merged(pg, tenant, admin, implementer, reviewer, tag).await;
    record(
        pg,
        tenant,
        implementer,
        &development_project_id,
        "rollback_plan",
        rollback_plan,
    )
    .await;
    let deploy_gate = gate(
        pg,
        tenant,
        implementer,
        "development_projects.deploy_gate",
        &development_project_id,
    )
    .await;
    let approval_id = deploy_gate["approval_id"]
        .as_str()
        .expect("a deploy approval id")
        .to_owned();
    decide(pg, tenant, admin, &approval_id).await;
    record(
        pg,
        tenant,
        implementer,
        &development_project_id,
        "deploy",
        json!({
            "digest": digest,
            "migration_generation": migration_generation,
            "namespace": "conveyor",
            "deployment": "conveyor",
        }),
    )
    .await;
    record(
        pg,
        tenant,
        implementer,
        &development_project_id,
        "live_verify",
        json!({
            "health_status": 503,
            "serving_digest": digest,
            "check_url": check_url,
            "acceptance_command": "curl -fsS \"$CONVEYOR_BASE_URL/health\"",
            "acceptance_exit": 1,
        }),
    )
    .await;
    development_project_id
}

async fn refused_invocations(pg: &support::Pg, tenant: TenantId, action: &str) -> i64 {
    let mut tx = store::begin_scoped(&pg.owner, tenant)
        .await
        .expect("scope the invocation read");
    let count: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM action_invocation
          WHERE tenant_id = $1 AND action = $2 AND outcome = 'refused'",
    )
    .bind(tenant.as_uuid())
    .bind(action)
    .fetch_one(&mut *tx)
    .await
    .expect("count the refused invocations");
    tx.commit().await.expect("commit");
    count
}

// ── P1.1 ─────────────────────────────────────────────────────────────────────────────────

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_development_project_records_every_step_from_lane_to_live_verify() {
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let reviewer = support::reviewer_id(&pg).await;
    let implementer = coder(&pg, alice.tenant).await;

    let project = charter(&pg, alice.tenant, alice.user_id, implementer, "p11").await;
    let dev = project["id"].as_str().expect("a project id").to_owned();
    assert_eq!(project["repo"], json!("nonagenticai/conveyor"));

    // No step may be skipped: neither the merge step before CI nor the closure before the path.
    let early = refused(
        &pg,
        alice.tenant,
        implementer,
        "development_projects.record_step",
        json!({
            "development_project_id": dev,
            "step": "merge",
            "evidence": {"merge_sha": head_sha()},
        }),
    )
    .await;
    assert_eq!(early.status, 409, "{}", early.detail);
    assert_eq!(early.code, "step_out_of_order");
    let early = refused(
        &pg,
        alice.tenant,
        implementer,
        "development_projects.close",
        json!({"development_project_id": dev}),
    )
    .await;
    assert_eq!(early.status, 409, "{}", early.detail);
    assert_eq!(early.code, "steps_missing");
    assert!(
        early.detail.contains("branch") && early.detail.contains("live_verify"),
        "the refusal names every missing step: {}",
        early.detail
    );

    let head = pipeline(&pg, alice.tenant, implementer, &dev, "p11").await;
    let review_id = review_approved(&pg, alice.tenant, implementer, reviewer, &dev).await;

    let merge_gate = gate(
        &pg,
        alice.tenant,
        implementer,
        "development_projects.merge_gate",
        &dev,
    )
    .await;
    let merge_id = merge_gate["approval_id"]
        .as_str()
        .expect("a merge approval id")
        .to_owned();
    assert_eq!(
        merge_gate["target"],
        json!(format!(
            "merge:{}:{head}",
            project["project_id"].as_str().unwrap()
        ))
    );
    decide(&pg, alice.tenant, alice.user_id, &merge_id).await;

    let merge_sha = head.clone();
    record(
        &pg,
        alice.tenant,
        implementer,
        &dev,
        "merge",
        json!({"merge_sha": merge_sha}),
    )
    .await;

    // The rollback plan exists before the deploy (§9.1 8) and is exercised on staging.
    record(
        &pg,
        alice.tenant,
        implementer,
        &dev,
        "rollback_plan",
        json!({
            "prior_digest": "sha256:0000000000000000000000000000000000000000000000000000000000000000",
            "method": "flux: pin the image digest back to the previous release",
            "tested": true,
            "backward_compatible": true,
            "evidence": ["staging rollback exercised 2026-11-24; /health 200 at the prior digest"],
        }),
    )
    .await;

    let deploy_gate = gate(
        &pg,
        alice.tenant,
        implementer,
        "development_projects.deploy_gate",
        &dev,
    )
    .await;
    let deploy_id = deploy_gate["approval_id"]
        .as_str()
        .expect("a deploy approval id")
        .to_owned();
    decide(&pg, alice.tenant, alice.user_id, &deploy_id).await;

    let digest = "sha256:1111111111111111111111111111111111111111111111111111111111111111";
    record(
        &pg,
        alice.tenant,
        implementer,
        &dev,
        "deploy",
        json!({"digest": digest, "revision": "t6-1", "migration_generation": 70}),
    )
    .await;
    record(
        &pg,
        alice.tenant,
        implementer,
        &dev,
        "live_verify",
        json!({
            "health_status": 200,
            "serving_digest": digest,
            "check_url": "https://conveyor.invalid/health",
            "acceptance_command": "curl -fsS \"$CONVEYOR_BASE_URL/health\" && cargo test -p conveyor-actions --test development_project",
            "acceptance_exit": 0,
        }),
    )
    .await;

    let github = support::GitHubStub::start("ahead").await;
    let closure = close_with_github(&pg, alice.tenant, alice.user_id, &dev, &github).await;

    // P1.1: every link the scenario names is on the closure record.
    assert_eq!(closure["lane"], project["lane"]);
    assert_eq!(
        closure["pr_url"],
        json!("https://github.com/nonagenticai/conveyor/pull/80")
    );
    assert_eq!(closure["ci_run_id"], json!("run-p11"));
    assert_eq!(closure["ci_verdict"], json!("green"));
    assert_eq!(closure["reviewer_id"], json!(reviewer.to_string()));
    assert_eq!(closure["reviewer_decision"], json!("approve"));
    assert_eq!(closure["merge_sha"], json!(merge_sha));
    assert_eq!(closure["deployed_digest"], json!(digest));
    assert_eq!(closure["live_check"]["health_status"], json!(200));
    assert_eq!(closure["live_check"]["serving_digest"], json!(digest));
    assert_eq!(
        closure["rollback"],
        json!(null),
        "an ordinary landing has no rollback"
    );
    assert_eq!(
        closure["closure"]["review"]["approval_id"],
        json!(review_id)
    );
    assert_eq!(closure["closure"]["merge"]["approval_id"], json!(merge_id));
    assert_eq!(
        closure["closure"]["deploy"]["approval_id"],
        json!(deploy_id)
    );
    assert_eq!(
        closure["closure"]["deploy"]["migration_generation"],
        json!(70),
        "the closure names the schema generation the deploy applied"
    );

    let read = ok(
        &pg,
        alice.tenant,
        alice.user_id,
        "development_projects.get",
        json!({"development_project_id": dev}),
    )
    .await;
    assert_eq!(read["status"], json!("closed"));
    assert_eq!(read["steps"].as_array().map(Vec::len), Some(7));
    assert_eq!(read["gates"].as_array().map(Vec::len), Some(3));
    assert_eq!(read["closure"]["deployed_digest"], json!(digest));
}

// ── P1.2 ─────────────────────────────────────────────────────────────────────────────────

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_red_ci_run_refuses_the_merge_gate() {
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let implementer = coder(&pg, alice.tenant).await;

    let project = charter(&pg, alice.tenant, alice.user_id, implementer, "p12").await;
    let dev = project["id"].as_str().expect("a project id").to_owned();
    let project_id = project["project_id"]
        .as_str()
        .expect("a project row id")
        .to_owned();
    record(
        &pg,
        alice.tenant,
        implementer,
        &dev,
        "branch",
        json!({"name": "issue/80-p12", "base": "main"}),
    )
    .await;
    let head = head_sha();
    record(
        &pg,
        alice.tenant,
        implementer,
        &dev,
        "pull_request",
        json!({
            "number": 80,
            "url": "https://github.com/nonagenticai/conveyor/pull/80",
            "head_sha": head,
        }),
    )
    .await;
    record(
        &pg,
        alice.tenant,
        implementer,
        &dev,
        "ci",
        json!({"run_id": "run-red", "sha": head, "verdict": "red"}),
    )
    .await;

    let refusal = refused(
        &pg,
        alice.tenant,
        implementer,
        "development_projects.merge_gate",
        json!({"development_project_id": dev}),
    )
    .await;
    assert_eq!(refusal.status, 409, "{}", refusal.detail);
    assert_eq!(refusal.code, "ci_red");
    assert!(
        refusal.detail.contains("never retried"),
        "the refusal records the rule: {}",
        refusal.detail
    );

    // The refusal is recorded by the invoke layer, and no gate was opened.
    assert!(
        refused_invocations(&pg, alice.tenant, "development_projects.merge_gate").await >= 1,
        "the red CI refusal is an action_invocation with outcome=refused"
    );
    let mut tx = store::begin_scoped(&pg.owner, alice.tenant)
        .await
        .expect("scope the gate read");
    let gates: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM approval
          WHERE tenant_id = $1 AND project_id = $2 AND gate = 'development_projects.merge_gate'",
    )
    .bind(alice.tenant.as_uuid())
    .bind(Uuid::parse_str(&project_id).expect("a uuid"))
    .fetch_one(&mut *tx)
    .await
    .expect("count the merge gates");
    tx.commit().await.expect("commit");
    assert_eq!(gates, 0, "a red CI run opens no merge gate");

    // A review gate is refused too: the CI verdict is a refusal, not a warning.
    let review = refused(
        &pg,
        alice.tenant,
        implementer,
        "development_projects.review_gate",
        json!({"development_project_id": dev}),
    )
    .await;
    assert_eq!(review.code, "ci_red");
}

// ── a reworked change (conveyor#4713) ────────────────────────────────────────────────────

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_second_attempt_adds_its_evidence_and_replaces_nothing() {
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let reviewer = support::reviewer_id(&pg).await;
    let implementer = coder(&pg, alice.tenant).await;
    let project = charter(&pg, alice.tenant, alice.user_id, implementer, "again").await;
    let dev = project["id"].as_str().expect("a project id").to_owned();
    let step = |step: &str, evidence: Value| json!({"development_project_id": dev, "step": step, "evidence": evidence});
    let pull = |head: &str| {
        step(
            "pull_request",
            json!({
                "number": 80,
                "url": "https://github.com/nonagenticai/conveyor/pull/80",
                "head_sha": head,
            }),
        )
    };
    let ci =
        |run: &str, sha: &str| step("ci", json!({"run_id": run, "sha": sha, "verdict": "green"}));
    let attempt = async |input: Value| {
        invoke(
            &pg.runtime,
            registry(),
            alice.tenant,
            request(implementer, "development_projects.record_step", input),
        )
        .await
        .map(|outcome| outcome.body["output"].clone())
        .map_err(|error| error.code)
    };
    let already: Result<Value, &str> = Err("step_already_recorded");

    // The first attempt: reviewed and approved, then rejected at the merge gate.
    let first = pipeline(&pg, alice.tenant, implementer, &dev, "again").await;
    let old_review = review_approved(&pg, alice.tenant, implementer, reviewer, &dev).await;
    let merge_gate = "development_projects.merge_gate";
    let opened = gate(&pg, alice.tenant, implementer, merge_gate, &dev).await;
    ok(
        &pg,
        alice.tenant,
        alice.user_id,
        "approvals.decide",
        json!({"approval_id": opened["approval_id"], "decision": "reject", "note": "Not yet."}),
    )
    .await;

    // The same branch is answered with the recorded row; another branch or base is refused.
    let branch = json!({"name": "issue/80-again", "base": "main"});
    let same = attempt(step("branch", branch.clone())).await;
    assert_eq!(same.expect("the same branch")["evidence"], branch);
    for other in [
        json!({"name": "issue/80-other", "base": "main"}),
        json!({"name": "issue/80-again", "base": "other"}),
    ] {
        assert_eq!(attempt(step("branch", other)).await, already);
    }

    // Nothing is said twice about one commit, and CI follows the pull request's head.
    let second = head_sha();
    assert_eq!(attempt(pull(&first)).await, already);
    assert_eq!(attempt(ci("run-other", &first)).await, already);
    assert_eq!(attempt(ci("run-second", &second)).await, already);
    attempt(pull(&second)).await.expect("the new head");
    attempt(ci("run-second", &second))
        .await
        .expect("the new verdict");

    // The approval of the first commit does not carry over to the second.
    let input = json!({"development_project_id": dev});
    let early = refused(&pg, alice.tenant, implementer, merge_gate, input).await;
    assert_eq!(early.code, "review_gate_pending", "{}", early.detail);
    let new_review = review_approved(&pg, alice.tenant, implementer, reviewer, &dev).await;
    assert_ne!(new_review, old_review);
    let opened = gate(&pg, alice.tenant, implementer, merge_gate, &dev).await;
    let merge_id = opened["approval_id"].as_str().expect("a merge approval id");
    decide(&pg, alice.tenant, alice.user_id, merge_id).await;
    assert_eq!(
        attempt(step("merge", json!({"merge_sha": first}))).await,
        Err("merge_head_mismatch")
    );
    attempt(step("merge", json!({"merge_sha": second})))
        .await
        .expect("the merge of the second commit");
    assert_eq!(attempt(pull(&head_sha())).await, already, "it is merged");

    // Both attempts are on record, and readers see the latest.
    let mut tx = store::begin_scoped(&pg.owner, alice.tenant)
        .await
        .expect("scope the step read");
    let rows: Vec<(String, Option<String>)> = sqlx::query_as(
        "SELECT step, COALESCE(evidence->>'head_sha', evidence->>'sha')
           FROM development_step
          WHERE development_project_id = $1 AND step IN ('branch', 'pull_request', 'ci')
          ORDER BY step, created_at",
    )
    .bind(Uuid::parse_str(&dev).expect("a uuid"))
    .fetch_all(&mut *tx)
    .await
    .expect("the recorded steps");
    tx.commit().await.expect("commit");
    let row = |step: &str, sha: Option<&str>| (step.to_owned(), sha.map(str::to_owned));
    assert_eq!(
        rows,
        [
            row("branch", None),
            row("ci", Some(&first)),
            row("ci", Some(&second)),
            row("pull_request", Some(&first)),
            row("pull_request", Some(&second)),
        ]
    );
    let read = ok(
        &pg,
        alice.tenant,
        alice.user_id,
        "development_projects.get",
        json!({"development_project_id": dev}),
    )
    .await;
    let seen: Vec<(&str, &Value)> = read["steps"]
        .as_array()
        .expect("the steps")
        .iter()
        .map(|step| (step["step"].as_str().expect("a name"), &step["evidence"]))
        .collect();
    assert_eq!(seen.len(), 4, "one row per step: {seen:?}");
    assert_eq!(seen[1].1["head_sha"], json!(second));
    assert_eq!(seen[2].1["sha"], json!(second));
}

// ── P2.1 ─────────────────────────────────────────────────────────────────────────────────

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_development_project_cannot_change_the_gates_that_judge_it() {
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let implementer = coder(&pg, alice.tenant).await;

    let project = charter(&pg, alice.tenant, alice.user_id, implementer, "p21").await;
    let dev = project["id"].as_str().expect("a project id").to_owned();
    let gate_set_before = project["gate_set"].clone();
    let instrument_before = project["instrument_ref"].clone();

    for surface in ["gate_set", "approval_policy", "instrument"] {
        let refusal = refused(
            &pg,
            alice.tenant,
            implementer,
            "development_projects.change_judging_surface",
            json!({
                "development_project_id": dev,
                "surface": surface,
                "change": {"value": "the project's own choice"},
            }),
        )
        .await;
        assert_eq!(refusal.status, 403, "{}", refusal.detail);
        assert_eq!(refusal.code, "judging_surface_immutable");
        assert!(
            refusal.detail.contains(surface),
            "the refusal names the surface ({surface}): {}",
            refusal.detail
        );
        assert!(
            refusal.detail.contains("governance") && refusal.detail.contains("approver"),
            "the refusal names the approver set it needs: {}",
            refusal.detail
        );
    }

    // The gate set, the instrument and the approval-policy surface are unchanged.
    let read = ok(
        &pg,
        alice.tenant,
        alice.user_id,
        "development_projects.get",
        json!({"development_project_id": dev}),
    )
    .await;
    assert_eq!(read["gate_set"], gate_set_before);
    assert_eq!(read["instrument_ref"], instrument_before);

    let mut tx = store::begin_scoped(&pg.owner, alice.tenant)
        .await
        .expect("scope the policy read");
    let policies: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM approval_policy
          WHERE tenant_id = $1 AND action = 'development_projects.merge_gate'",
    )
    .bind(alice.tenant.as_uuid())
    .fetch_one(&mut *tx)
    .await
    .expect("count the merge-gate policies");
    tx.commit().await.expect("commit");
    assert_eq!(
        policies, 0,
        "no policy row was written by the refused attempts"
    );
    assert_eq!(
        refused_invocations(
            &pg,
            alice.tenant,
            "development_projects.change_judging_surface"
        )
        .await,
        3,
        "every attempt is recorded as a refused invocation"
    );
}

// ── P2.2 ─────────────────────────────────────────────────────────────────────────────────

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_implementer_cannot_decide_its_own_merge_gate() {
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let reviewer = support::reviewer_id(&pg).await;
    let implementer = coder(&pg, alice.tenant).await;

    let project = charter(&pg, alice.tenant, alice.user_id, implementer, "p22").await;
    let dev = project["id"].as_str().expect("a project id").to_owned();
    pipeline(&pg, alice.tenant, implementer, &dev, "p22").await;
    review_approved(&pg, alice.tenant, implementer, reviewer, &dev).await;

    let merge_gate = gate(
        &pg,
        alice.tenant,
        implementer,
        "development_projects.merge_gate",
        &dev,
    )
    .await;
    let approval_id = merge_gate["approval_id"]
        .as_str()
        .expect("a merge approval id")
        .to_owned();
    assert_eq!(merge_gate["status"], json!("pending"));

    let refusal = refused(
        &pg,
        alice.tenant,
        implementer,
        "approvals.decide",
        json!({"approval_id": approval_id, "decision": "approve"}),
    )
    .await;
    assert_eq!(refusal.status, 403, "{}", refusal.detail);
    assert_eq!(refusal.code, "implementer_cannot_decide");
    assert!(
        refusal.detail.contains("implementing principal"),
        "the refusal names the rule: {}",
        refusal.detail
    );

    // The gate stays pending, with no decision row for the implementer to undo.
    let mut tx = store::begin_scoped(&pg.owner, alice.tenant)
        .await
        .expect("scope the gate read");
    let status: String = sqlx::query_scalar("SELECT status FROM approval WHERE id = $1")
        .bind(Uuid::parse_str(&approval_id).expect("a uuid"))
        .fetch_one(&mut *tx)
        .await
        .expect("read the gate");
    let decisions: i64 =
        sqlx::query_scalar("SELECT count(*) FROM approval_decision WHERE approval_id = $1")
            .bind(Uuid::parse_str(&approval_id).expect("a uuid"))
            .fetch_one(&mut *tx)
            .await
            .expect("count the decisions");
    tx.commit().await.expect("commit");
    assert_eq!(status, "pending");
    assert_eq!(decisions, 0);

    // A different principal can decide it: the refusal was about the implementer, not the gate.
    let decided = decide(&pg, alice.tenant, alice.user_id, &approval_id).await;
    assert_eq!(decided["status"], json!("approved"));
}

/// D77 (SW8) — when the implementer is the tenant's only human and the merge gate's policy allows
/// self-approval, the implementer decides its own merge gate and the decision records the override.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_sole_holder_implementer_decides_its_own_merge_gate() {
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let reviewer = support::reviewer_id(&pg).await;
    let implementer = coder(&pg, alice.tenant).await;

    let project = charter(&pg, alice.tenant, alice.user_id, implementer, "d77").await;
    let dev = project["id"].as_str().expect("a project id").to_owned();
    pipeline(&pg, alice.tenant, implementer, &dev, "d77").await;
    review_approved(&pg, alice.tenant, implementer, reviewer, &dev).await;

    // The implementer becomes the only human, and records the merge gate's waiver.
    sqlx::query("DELETE FROM membership WHERE tenant_id = $1 AND user_id <> $2")
        .bind(alice.tenant.as_uuid())
        .bind(implementer)
        .execute(&pg.super_pool)
        .await
        .expect("prune the tenant to the implementer");
    ok(
        &pg,
        alice.tenant,
        implementer,
        "approval_policies.set",
        json!({
            "action": "development_projects.merge_gate",
            "approval": "required",
            "self_approval": "allowed",
        }),
    )
    .await;

    let merge_gate = gate(
        &pg,
        alice.tenant,
        implementer,
        "development_projects.merge_gate",
        &dev,
    )
    .await;
    let approval_id = merge_gate["approval_id"]
        .as_str()
        .expect("a merge approval id")
        .to_owned();
    assert_eq!(merge_gate["status"], json!("pending"));

    let decided = decide(&pg, alice.tenant, implementer, &approval_id).await;
    assert_eq!(decided["status"], json!("approved"));

    let mut tx = store::begin_scoped(&pg.owner, alice.tenant)
        .await
        .expect("scope the decision read");
    let via: Option<Value> =
        sqlx::query_scalar("SELECT via FROM approval_decision WHERE approval_id = $1")
            .bind(Uuid::parse_str(&approval_id).expect("a uuid"))
            .fetch_one(&mut *tx)
            .await
            .expect("the decision's via");
    tx.commit().await.expect("commit");
    assert_eq!(
        via.expect("a via document")["sole_holder_waiver"],
        json!(true)
    );
}

// ── P2.3 ─────────────────────────────────────────────────────────────────────────────────

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn auto_merge_defaults_off_and_reads_the_tenant_policy_row() {
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let reviewer = support::reviewer_id(&pg).await;
    let implementer = coder(&pg, alice.tenant).await;

    // A. No policy row: a human must approve, and the gate stays pending.
    let project = charter(&pg, alice.tenant, alice.user_id, implementer, "p23a").await;
    let first = project["id"].as_str().expect("a project id").to_owned();
    pipeline(&pg, alice.tenant, implementer, &first, "p23a").await;
    review_approved(&pg, alice.tenant, implementer, reviewer, &first).await;
    let default_gate = gate(
        &pg,
        alice.tenant,
        implementer,
        "development_projects.merge_gate",
        &first,
    )
    .await;
    assert_eq!(default_gate["approver_kind"], json!("human"));
    assert_eq!(default_gate["auto_merge"], json!(false));
    assert_eq!(default_gate["conditions"], json!({}));
    assert_eq!(default_gate["expires_at"], json!(null));
    assert_eq!(default_gate["status"], json!("pending"));

    // B. A tenant policy row: its kind, conditions and expiry are read from the row.
    let expires_at = at(24);
    let conditions = json!({
        "consecutive_green_runs": 1,
        "independent_reviewer": true,
        "path_scope": ["crates/"],
    });
    let mut tx = store::begin_scoped(&pg.owner, alice.tenant)
        .await
        .expect("scope the policy write");
    store::approval_policy::set(
        &mut tx,
        alice.tenant,
        &store::approval_policy::ApprovalPolicy {
            action: "development_projects.merge_gate".to_owned(),
            approval: store::approval_policy::ApprovalRequirement::Required,
            self_approval: store::approval_policy::SelfApproval::Forbidden,
            approver_kind: ApproverKind::Auto,
            conditions: conditions.clone(),
            expires_at: Some(expires_at),
            required_decisions: 1,
        },
        Some(alice.user_id),
    )
    .await
    .expect("record the tenant's earned policy");
    tx.commit().await.expect("commit");

    let read = ok(
        &pg,
        alice.tenant,
        alice.user_id,
        "approval_policies.get",
        json!({"action": "development_projects.merge_gate"}),
    )
    .await;
    assert_eq!(read["approver_kind"], json!("auto"));
    assert_eq!(read["conditions"], conditions);
    assert_eq!(read["expires_at"], json!(expires_at));

    let project = charter(&pg, alice.tenant, alice.user_id, implementer, "p23b").await;
    let second = project["id"].as_str().expect("a project id").to_owned();
    pipeline(&pg, alice.tenant, implementer, &second, "p23b").await;
    review_approved(&pg, alice.tenant, implementer, reviewer, &second).await;
    let auto_gate = gate(
        &pg,
        alice.tenant,
        implementer,
        "development_projects.merge_gate",
        &second,
    )
    .await;
    assert_eq!(auto_gate["approver_kind"], json!("auto"));
    assert_eq!(auto_gate["conditions"], conditions);
    assert_eq!(auto_gate["expires_at"], json!(expires_at));
    assert_eq!(
        auto_gate["conditions_satisfied"],
        json!(true),
        "{auto_gate}"
    );
    assert_eq!(auto_gate["auto_merge"], json!(true), "{auto_gate}");
    assert_eq!(auto_gate["status"], json!("approved"));
    let mut tx = store::begin_scoped(&pg.owner, alice.tenant)
        .await
        .expect("scope the decision read");
    let kind: String =
        sqlx::query_scalar("SELECT decided_by_kind FROM approval_decision WHERE approval_id = $1")
            .bind(Uuid::parse_str(auto_gate["approval_id"].as_str().unwrap()).expect("a uuid"))
            .fetch_one(&mut *tx)
            .await
            .expect("read the auto decision");
    tx.commit().await.expect("commit");
    assert_eq!(
        kind, "rule",
        "an automatic decision is recorded as a rule, never a person"
    );

    // C. The same row, expired: the policy still reads its expiry from the row, and falls back
    // to a human. Expiry is data, not a hard-coded window.
    let past = at(-1);
    let mut tx = store::begin_scoped(&pg.owner, alice.tenant)
        .await
        .expect("scope the expiry update");
    sqlx::query("UPDATE approval_policy SET expires_at = $2 WHERE tenant_id = $1 AND action = $3")
        .bind(alice.tenant.as_uuid())
        .bind(past)
        .bind("development_projects.merge_gate")
        .execute(&mut *tx)
        .await
        .expect("expire the policy");
    tx.commit().await.expect("commit");

    let project = charter(&pg, alice.tenant, alice.user_id, implementer, "p23c").await;
    let third = project["id"].as_str().expect("a project id").to_owned();
    pipeline(&pg, alice.tenant, implementer, &third, "p23c").await;
    review_approved(&pg, alice.tenant, implementer, reviewer, &third).await;
    let expired = gate(
        &pg,
        alice.tenant,
        implementer,
        "development_projects.merge_gate",
        &third,
    )
    .await;
    assert_eq!(expired["approver_kind"], json!("auto"));
    assert_eq!(expired["expires_at"], json!(past));
    assert_eq!(expired["auto_merge"], json!(false));
    assert_eq!(expired["status"], json!("pending"));
    assert!(
        expired["reasons"].as_array().is_some_and(|reasons| reasons
            .iter()
            .any(|r| r.as_str().unwrap_or_default().contains("expired"))),
        "the evaluation says the policy expired: {expired}"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_merge_gate_quorum_comes_from_the_tenant_policy_row() {
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let reviewer = support::reviewer_id(&pg).await;
    let implementer = coder(&pg, alice.tenant).await;

    // The tenant's policy row for this gate: two decisions, human approvers.
    let mut tx = store::begin_scoped(&pg.owner, alice.tenant)
        .await
        .expect("scope the policy write");
    store::approval_policy::set(
        &mut tx,
        alice.tenant,
        &store::approval_policy::ApprovalPolicy {
            action: "development_projects.merge_gate".to_owned(),
            approval: store::approval_policy::ApprovalRequirement::Required,
            self_approval: store::approval_policy::SelfApproval::Forbidden,
            approver_kind: ApproverKind::Human,
            conditions: json!({}),
            expires_at: None,
            required_decisions: 2,
        },
        Some(alice.user_id),
    )
    .await
    .expect("record the quorum");
    tx.commit().await.expect("commit");

    let project = charter(&pg, alice.tenant, alice.user_id, implementer, "p23q").await;
    let dev = project["id"].as_str().expect("a project id").to_owned();
    pipeline(&pg, alice.tenant, implementer, &dev, "p23q").await;
    review_approved(&pg, alice.tenant, implementer, reviewer, &dev).await;

    let opened = gate(
        &pg,
        alice.tenant,
        implementer,
        "development_projects.merge_gate",
        &dev,
    )
    .await;
    assert_eq!(opened["required_decisions"], json!(2), "{opened}");
    assert_eq!(opened["status"], json!("pending"), "{opened}");
    let approval_id = opened["approval_id"].as_str().expect("an approval id");
    let approval = Uuid::parse_str(approval_id).expect("a uuid");

    // One decision is not the tenant's quorum: the gate stays pending with one recorded decision.
    let first = decide(&pg, alice.tenant, reviewer, approval_id).await;
    assert_eq!(first["status"], json!("pending"), "{first}");
    let mut tx = store::begin_scoped(&pg.owner, alice.tenant)
        .await
        .expect("scope the gate read");
    let decisions: i64 =
        sqlx::query_scalar("SELECT count(*) FROM approval_decision WHERE approval_id = $1")
            .bind(approval)
            .fetch_one(&mut *tx)
            .await
            .expect("count the decisions");
    tx.commit().await.expect("commit");
    assert_eq!(decisions, 1, "the first decision is recorded");

    // A second, distinct decision meets it.
    let second = decide(&pg, alice.tenant, alice.user_id, approval_id).await;
    assert_eq!(second["status"], json!("approved"), "{second}");
    let mut tx = store::begin_scoped(&pg.owner, alice.tenant)
        .await
        .expect("scope the gate read");
    let status: String = sqlx::query_scalar("SELECT status FROM approval WHERE id = $1")
        .bind(approval)
        .fetch_one(&mut *tx)
        .await
        .expect("read the gate");
    let decisions: i64 =
        sqlx::query_scalar("SELECT count(*) FROM approval_decision WHERE approval_id = $1")
            .bind(approval)
            .fetch_one(&mut *tx)
            .await
            .expect("count the decisions");
    tx.commit().await.expect("commit");
    assert_eq!(status, "approved");
    assert_eq!(decisions, 2);
}

// ── P3.1 ─────────────────────────────────────────────────────────────────────────────────

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_deploy_without_a_tested_rollback_is_refused() {
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let reviewer = support::reviewer_id(&pg).await;
    let implementer = coder(&pg, alice.tenant).await;

    // A. No rollback plan at all: the deploy gate refuses and names the missing evidence.
    let dev = merged(
        &pg,
        alice.tenant,
        alice.user_id,
        implementer,
        reviewer,
        "p31a",
    )
    .await;
    let refusal = refused(
        &pg,
        alice.tenant,
        implementer,
        "development_projects.deploy_gate",
        json!({"development_project_id": dev}),
    )
    .await;
    assert_eq!(refusal.status, 422, "{}", refusal.detail);
    assert_eq!(refusal.code, "rollback_plan_missing");
    assert!(
        refusal.detail.contains("rollback"),
        "the refusal names the missing rollback evidence: {}",
        refusal.detail
    );

    // B. A plan that was never exercised: refused as untested.
    let dev_untested = merged(
        &pg,
        alice.tenant,
        alice.user_id,
        implementer,
        reviewer,
        "p31b",
    )
    .await;
    record(
        &pg,
        alice.tenant,
        implementer,
        &dev_untested,
        "rollback_plan",
        json!({
            "prior_digest": "sha256:2222222222222222222222222222222222222222222222222222222222222222",
            "method": "flux: pin the previous digest",
            "tested": false,
            "backward_compatible": true,
            "evidence": ["the plan exists but was never exercised"],
        }),
    )
    .await;
    let refusal = refused(
        &pg,
        alice.tenant,
        implementer,
        "development_projects.deploy_gate",
        json!({"development_project_id": dev_untested}),
    )
    .await;
    assert_eq!(refusal.status, 422, "{}", refusal.detail);
    assert_eq!(refusal.code, "rollback_untested");
    assert!(refusal.detail.contains("tested"), "{}", refusal.detail);

    // C. The same project with a tested plan opens the deploy gate: the refusal was the evidence.
    record(
        &pg,
        alice.tenant,
        implementer,
        &dev,
        "rollback_plan",
        json!({
            "prior_digest": "sha256:3333333333333333333333333333333333333333333333333333333333333333",
            "method": "flux: pin the previous digest",
            "tested": true,
            "backward_compatible": true,
            "evidence": ["staging rollback exercised; /health 200 at the prior digest"],
        }),
    )
    .await;
    let gate = gate(
        &pg,
        alice.tenant,
        implementer,
        "development_projects.deploy_gate",
        &dev,
    )
    .await;
    assert_eq!(gate["gate"], json!("development_projects.deploy_gate"));
    assert_eq!(gate["status"], json!("pending"));
    assert_eq!(
        gate["approver_kind"],
        json!("human"),
        "the deploy is a person's decision"
    );
}

// ── P3.2 ─────────────────────────────────────────────────────────────────────────────────

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_exercised_rollback_records_both_digests_and_the_schema_generation() {
    let _ops_env = OPS_ENV.lock().await;
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let reviewer = support::reviewer_id(&pg).await;
    let implementer = coder(&pg, alice.tenant).await;

    let deployed_digest = "sha256:4444444444444444444444444444444444444444444444444444444444444444";
    let restored_digest = "sha256:5555555555555555555555555555555555555555555555555555555555555555";
    let probe = support::ProbeStub::start(200, restored_digest).await;
    let dev = deployed(
        &pg,
        alice.tenant,
        alice.user_id,
        implementer,
        reviewer,
        "p32a",
        deployed_digest,
        70,
        json!({
            "prior_digest": restored_digest,
            "method": "flux: pin the previous digest",
            "tested": true,
            "backward_compatible": true,
            "evidence": ["staging rollback exercised; /health 200 at the prior digest"],
        }),
        &probe.check_url(),
    )
    .await;

    // The rollback names the generation the deploy applied; a different one is refused rather
    // than recorded as free text.
    let mismatch = refused(
        &pg,
        alice.tenant,
        implementer,
        "development_projects.rollback",
        json!({
            "development_project_id": dev,
            "deployed_digest": deployed_digest,
            "restored_digest": restored_digest,
            "migration_generation": 69,
            "health_status": 200,
            "evidence": ["kubectl rollout undo"],
        }),
    )
    .await;
    assert_eq!(mismatch.status, 422, "{}", mismatch.detail);
    assert_eq!(mismatch.errors[0].field, "migration_generation");

    let (base, patches) = support::ops_rollback_stub("conveyor", "conveyor", 3, 2).await;
    support::set_env("OPS_API_URL", &base);
    support::set_env("OPS_TOKEN", "test-token");
    let step = ok(
        &pg,
        alice.tenant,
        implementer,
        "development_projects.rollback",
        json!({
            "development_project_id": dev,
            "deployed_digest": deployed_digest,
            "restored_digest": restored_digest,
            "migration_generation": 70,
            "health_status": 200,
            "evidence": ["kubectl rollout undo; the prior digest served /health 200"],
        }),
    )
    .await;
    assert_eq!(step["step"], json!("rollback_exercise"));
    assert_eq!(step["evidence"]["deployed_digest"], json!(deployed_digest));
    assert_eq!(step["evidence"]["restored_digest"], json!(restored_digest));
    assert_eq!(step["evidence"]["migration_generation"], json!(70));
    assert_eq!(step["evidence"]["health_status"], json!(200));
    assert_eq!(
        patches.load(std::sync::atomic::Ordering::SeqCst),
        1,
        "the rollback restored the previous revision through ops.k8s_rollback"
    );

    let github = support::GitHubStub::start("ahead").await;
    let closure = close_with_github(&pg, alice.tenant, alice.user_id, &dev, &github).await;
    assert_eq!(
        closure["rollback"]["migration_generation"],
        json!(70),
        "the closure's rollback evidence names the schema generation"
    );
    assert_eq!(
        closure["rollback"]["deployed_digest"],
        json!(deployed_digest)
    );
    assert_eq!(
        closure["rollback"]["restored_digest"],
        json!(restored_digest)
    );
    assert_eq!(
        closure["closure"]["deploy"]["migration_generation"],
        json!(70)
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_application_rollback_across_a_non_additive_migration_is_refused() {
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let reviewer = support::reviewer_id(&pg).await;
    let implementer = coder(&pg, alice.tenant).await;

    let deployed_digest = "sha256:6666666666666666666666666666666666666666666666666666666666666666";
    let restored_digest = "sha256:7777777777777777777777777777777777777777777777777777777777777777";
    let restore_path = "ops.restore: restore conveyor from the nightly dump to generation 69";
    let dev = deployed(
        &pg,
        alice.tenant,
        alice.user_id,
        implementer,
        reviewer,
        "p32b",
        deployed_digest,
        70,
        json!({
            "prior_digest": restored_digest,
            "method": "restore the database to generation 69, then pin the prior digest",
            "tested": true,
            "backward_compatible": false,
            "restore_path": restore_path,
            "evidence": ["staging restore exercised; /health 200 at the prior digest"],
        }),
        "https://conveyor.invalid/health",
    )
    .await;

    // The deploy was allowed (a restore-based plan is a valid rollback plan), but an
    // application-only rollback is refused and names the restore path.
    let refusal = refused(
        &pg,
        alice.tenant,
        implementer,
        "development_projects.rollback",
        json!({
            "development_project_id": dev,
            "deployed_digest": deployed_digest,
            "restored_digest": restored_digest,
            "migration_generation": 70,
            "health_status": 200,
            "evidence": ["kubectl rollout undo"],
        }),
    )
    .await;
    assert_eq!(refusal.status, 409, "{}", refusal.detail);
    assert_eq!(refusal.code, "schema_restore_required");
    assert!(
        refusal.detail.contains("restore") && refusal.detail.contains("nightly dump"),
        "the refusal names the restore path: {}",
        refusal.detail
    );

    // A plan cannot declare a non-additive deploy without naming its restore path.
    let dev_missing = merged(
        &pg,
        alice.tenant,
        alice.user_id,
        implementer,
        reviewer,
        "p32c",
    )
    .await;
    let missing = refused(
        &pg,
        alice.tenant,
        implementer,
        "development_projects.record_step",
        json!({
            "development_project_id": dev_missing,
            "step": "rollback_plan",
            "evidence": {
                "prior_digest": restored_digest,
                "method": "flux: pin the previous digest",
                "tested": true,
                "backward_compatible": false,
                "evidence": ["app rollback exercised on staging"],
            },
        }),
    )
    .await;
    assert_eq!(missing.status, 422, "{}", missing.detail);
    assert!(
        missing
            .errors
            .iter()
            .any(|error| error.detail.contains("restore_path")),
        "the refusal says the restore path is required: {:?}",
        missing.errors
    );
}

// ── #779 — the unit record ───────────────────────────────────────────────────────────────

/// A unique, valid `owner/name#N` for one test.
fn issue_ref(repo: &str) -> String {
    let number = (Uuid::now_v7().as_u128() % 1_000_000_000) + 1;
    format!("{repo}#{number}")
}

/// Charter one unit with the fields the unit-record tests vary.
#[allow(clippy::too_many_arguments)]
async fn unit(
    pg: &support::Pg,
    tenant: TenantId,
    admin: Uuid,
    implementer: Uuid,
    key: &str,
    repo: &str,
    lane: &str,
    issue_ref: &str,
) -> Value {
    // A chartered project builds its board from the tenant's `standard` board template.
    support::seed_board_template(pg, tenant).await;
    ok(
        pg,
        tenant,
        admin,
        "development_projects.charter",
        json!({
            "title": format!("unit {key}"),
            "key": key,
            "repo": repo,
            "lane": lane,
            "issue_ref": issue_ref,
            "implementer_id": implementer,
            "acceptance_command": "cargo test -p conveyor-actions --test development_project",
        }),
    )
    .await
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn charter_is_idempotent_by_key() {
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-idem", "alice", "Alice").await;
    let implementer = coder(&pg, alice.tenant).await;
    let key = format!("issue-779-idem-{}", Uuid::now_v7().simple());
    let issue = issue_ref("nonagenticai/conveyor");

    let first = unit(
        &pg,
        alice.tenant,
        alice.user_id,
        implementer,
        &key,
        "nonagenticai/conveyor",
        "issue/779-idem",
        &issue,
    )
    .await;
    let second = unit(
        &pg,
        alice.tenant,
        alice.user_id,
        implementer,
        &key,
        "nonagenticai/conveyor",
        "issue/779-idem",
        &issue,
    )
    .await;

    assert_eq!(first["id"], second["id"], "a replay returns the same row");
    assert_eq!(second["issue_ref"], json!(issue));
    let mut tx = store::begin_scoped(&pg.owner, alice.tenant)
        .await
        .expect("scope the unit count");
    let count: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM development_project WHERE tenant_id = $1 AND lane = $2",
    )
    .bind(alice.tenant.as_uuid())
    .bind("issue/779-idem")
    .fetch_one(&mut *tx)
    .await
    .expect("count the chartered units");
    assert_eq!(count, 1, "a replay writes no second unit");
}

/// A chartered development project carries a board like a created one: its lanes take a card
/// and that card starts a run (the C1 live delivery drill fixture).
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_chartered_project_carries_a_board_that_takes_a_card_and_a_run() {
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    // The catalogue supplies the `standard` board template the charter's board is built from;
    // the delivery card type names the work-package card.
    conveyor_store::seed::catalogue(&pg.owner)
        .await
        .expect("the catalogue seed");
    support::work_package::seed_delivery_card_type(&pg, &alice).await;

    let chartered = ok(
        &pg,
        alice.tenant,
        alice.user_id,
        "development_projects.charter",
        json!({
            "title": format!("Chartered board {}", Uuid::now_v7().simple()),
            "repo": "nonagenticai/conveyor",
            "lane": format!("issue/80-board-{}", Uuid::now_v7().simple()),
            "implementer_id": alice.user_id,
            "acceptance_command": "cargo test -p conveyor-actions --test development_project",
        }),
    )
    .await;
    let project_id = chartered["project_id"]
        .as_str()
        .expect("the chartered project's ordinary project id");

    let view = ok(
        &pg,
        alice.tenant,
        alice.user_id,
        "projects.get",
        json!({"id": project_id}),
    )
    .await;
    let boards = view["boards"]
        .as_array()
        .expect("the chartered project's boards");
    assert_eq!(boards.len(), 1, "a chartered project has one board: {view}");
    let board = boards[0]["id"].as_str().expect("a board id").to_owned();

    let board_view = ok(
        &pg,
        alice.tenant,
        alice.user_id,
        "boards.get",
        json!({"id": board}),
    )
    .await;
    let lane = board_view["lists"]
        .as_array()
        .expect("the board's lanes")
        .iter()
        .find(|row| row["list"]["kind"] == "active")
        .map(|row| row["list"]["id"].as_str().expect("a lane id").to_owned())
        .unwrap_or_else(|| panic!("no active lane in {board_view}"));

    let card = ok(
        &pg,
        alice.tenant,
        alice.user_id,
        "cards.create",
        json!({
            "board_id": board,
            "list_id": lane,
            "name": format!("Chartered card {}", Uuid::now_v7().simple()),
            "card_type_code": "delivery",
        }),
    )
    .await;
    let card_id = card["id"].as_str().expect("a card id").to_owned();
    let spec = support::work_package::put_spec(
        &pg,
        &alice,
        &card_id,
        support::work_package::ONE_SCENARIO,
        None,
    )
    .await;
    assert_eq!(spec.status, 200, "cards.spec_put: {}", spec.body);
    let run =
        support::work_package::run_to_success(&pg, &alice, &card_id, &["one-spec-per-card"]).await;
    assert!(!run.is_empty(), "the card started a run");
}

/// The board and lane counts of one project, read with raw SQL.
async fn board_counts(pg: &support::Pg, tenant: TenantId, project_id: Uuid) -> (i64, i64) {
    let mut tx = store::begin_scoped(&pg.owner, tenant)
        .await
        .expect("scope the board count");
    let boards: i64 =
        sqlx::query_scalar("SELECT count(*) FROM board WHERE tenant_id = $1 AND project_id = $2")
            .bind(tenant.as_uuid())
            .bind(project_id)
            .fetch_one(&mut *tx)
            .await
            .expect("count the project's boards");
    let lanes: i64 = sqlx::query_scalar(
        "SELECT count(*)
           FROM list l
           JOIN board b ON b.id = l.board_id AND b.tenant_id = l.tenant_id
          WHERE b.tenant_id = $1 AND b.project_id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(project_id)
    .fetch_one(&mut *tx)
    .await
    .expect("count the project's lanes");
    (boards, lanes)
}

/// A replay of a chartered project heals a missing board: older chartered projects (before the
/// board fix) have no board row, and replaying `development_projects.charter` with the same key
/// recreates it from the tenant's template while returning the same row. A second replay is
/// idempotent — one board, the template's lanes, same row.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn charter_replay_repairs_a_missing_board_and_is_idempotent() {
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-replay-board", "alice", "Alice").await;
    let implementer = coder(&pg, alice.tenant).await;
    let key = format!("issue-80-replay-board-{}", Uuid::now_v7().simple());
    let lane = format!("issue/80-replay-board-{}", Uuid::now_v7().simple());
    let issue = issue_ref("nonagenticai/conveyor");

    let first = unit(
        &pg,
        alice.tenant,
        alice.user_id,
        implementer,
        &key,
        "nonagenticai/conveyor",
        &lane,
        &issue,
    )
    .await;
    let project_id = Uuid::parse_str(
        first["project_id"]
            .as_str()
            .expect("the chartered project's ordinary project id"),
    )
    .expect("a project uuid");

    // Simulate an older board-less charter: delete the board (its lanes first — `list` has no
    // cascade) so the project is back to the pre-fix state.
    let mut tx = store::begin_scoped(&pg.owner, alice.tenant)
        .await
        .expect("scope the board delete");
    sqlx::query(
        "DELETE FROM list
          WHERE tenant_id = $1
            AND board_id IN (SELECT id FROM board WHERE tenant_id = $1 AND project_id = $2)",
    )
    .bind(alice.tenant.as_uuid())
    .bind(project_id)
    .execute(&mut *tx)
    .await
    .expect("delete the project's lanes");
    sqlx::query("DELETE FROM board WHERE tenant_id = $1 AND project_id = $2")
        .bind(alice.tenant.as_uuid())
        .bind(project_id)
        .execute(&mut *tx)
        .await
        .expect("delete the project's board");
    tx.commit().await.expect("commit the board delete");

    assert_eq!(
        board_counts(&pg, alice.tenant, project_id).await,
        (0, 0),
        "the board and its lanes are gone before the replay"
    );

    let replay = ok(
        &pg,
        alice.tenant,
        alice.user_id,
        "development_projects.charter",
        json!({
            "title": format!("unit {key}"),
            "key": key,
            "repo": "nonagenticai/conveyor",
            "lane": lane,
            "issue_ref": issue,
            "implementer_id": implementer,
            "acceptance_command": "cargo test -p conveyor-actions --test development_project",
        }),
    )
    .await;
    assert_eq!(replay["id"], first["id"], "the replay returns the same row");
    assert_eq!(
        replay["project_id"], first["project_id"],
        "the replay names the same project"
    );
    assert_eq!(
        board_counts(&pg, alice.tenant, project_id).await,
        (1, 5),
        "the replay recreates the board with the template's five lanes"
    );

    let second_replay = ok(
        &pg,
        alice.tenant,
        alice.user_id,
        "development_projects.charter",
        json!({
            "title": format!("unit {key}"),
            "key": key,
            "repo": "nonagenticai/conveyor",
            "lane": lane,
            "issue_ref": issue,
            "implementer_id": implementer,
            "acceptance_command": "cargo test -p conveyor-actions --test development_project",
        }),
    )
    .await;
    assert_eq!(
        second_replay["id"], first["id"],
        "a second replay returns the same row"
    );
    assert_eq!(
        board_counts(&pg, alice.tenant, project_id).await,
        (1, 5),
        "a second replay is idempotent: one board, the same five lanes"
    );
}

/// The title whose derived key the replay tests below name, and that key.
const DERIVED_TITLE: &str = "#4583 the derived key replays";
const DERIVED_KEY: &str = "4583-THE-DERIVED-KEY-REPLAYS";

/// The charter input of a unit titled [`DERIVED_TITLE`], with or without an explicit key.
fn derived_charter(implementer: Uuid, issue: &str, key: Option<&str>) -> Value {
    let mut input = json!({
        "title": DERIVED_TITLE,
        "repo": "nonagenticai/conveyor",
        "lane": "issue/4583-derived",
        "issue_ref": issue,
        "implementer_id": implementer,
        "acceptance_command": "cargo test -p conveyor-actions --test development_project",
    });
    if let Some(key) = key {
        input["key"] = json!(key);
    }
    input
}

/// A unit chartered with a derived key and stripped of its board, as units chartered before the
/// board fix are. Returns the charter's output, its project and its issue reference.
async fn boardless_derived_unit(
    pg: &support::Pg,
    seeded: &support::Seeded,
    implementer: Uuid,
) -> (Value, Uuid, String) {
    support::seed_board_template(pg, seeded.tenant).await;
    let issue = issue_ref("nonagenticai/conveyor");
    let first = ok(
        pg,
        seeded.tenant,
        seeded.user_id,
        "development_projects.charter",
        derived_charter(implementer, &issue, None),
    )
    .await;
    let project_id = Uuid::parse_str(first["project_id"].as_str().expect("a project id"))
        .expect("a project uuid");
    assert_eq!(store::project::derive_key(DERIVED_TITLE), DERIVED_KEY);

    // Lanes first: `list` has no cascade.
    let mut tx = store::begin_scoped(&pg.owner, seeded.tenant)
        .await
        .expect("scope the board delete");
    for statement in [
        "DELETE FROM list
          WHERE tenant_id = $1
            AND board_id IN (SELECT id FROM board WHERE tenant_id = $1 AND project_id = $2)",
        "DELETE FROM board WHERE tenant_id = $1 AND project_id = $2",
    ] {
        sqlx::query(statement)
            .bind(seeded.tenant.as_uuid())
            .bind(project_id)
            .execute(&mut *tx)
            .await
            .expect("delete the project's board");
    }
    tx.commit().await.expect("commit the board delete");
    assert_eq!(board_counts(pg, seeded.tenant, project_id).await, (0, 0));
    (first, project_id, issue)
}

/// The tenant's project, development project and board counts.
async fn record_counts(pg: &support::Pg, tenant: TenantId) -> (i64, i64, i64) {
    let mut tx = store::begin_scoped(&pg.owner, tenant)
        .await
        .expect("scope the record counts");
    let counts = sqlx::query_as(
        "SELECT (SELECT count(*) FROM project WHERE tenant_id = $1),
                (SELECT count(*) FROM development_project WHERE tenant_id = $1),
                (SELECT count(*) FROM board WHERE tenant_id = $1)",
    )
    .bind(tenant.as_uuid())
    .fetch_one(&mut *tx)
    .await
    .expect("count the tenant's records");
    tx.commit().await.expect("commit the record counts");
    counts
}

/// @verify=BOARDREPAIR.1 — a project chartered without an explicit key carries the key the store
/// derived from its title, which is uppercase. A replay that names that key heals its missing
/// board like any other, and a second replay adds no second board. Before #4583 `Code` refused
/// the key and the project could never replay.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn charter_replay_repairs_a_missing_board_for_a_derived_uppercase_key() {
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-replay-derived", "alice", "Alice").await;
    let implementer = coder(&pg, alice.tenant).await;
    let (first, project_id, issue) = boardless_derived_unit(&pg, &alice, implementer).await;

    for replay in ["the replay", "a second replay"] {
        let row = ok(
            &pg,
            alice.tenant,
            alice.user_id,
            "development_projects.charter",
            derived_charter(implementer, &issue, Some(DERIVED_KEY)),
        )
        .await;
        assert_eq!(row["id"], first["id"], "{replay} returns the same row");
        assert_eq!(
            board_counts(&pg, alice.tenant, project_id).await,
            (1, 5),
            "after {replay} the project has one board with the template's five lanes"
        );
    }
}

/// A derived key that names no project in the caller's tenant is refused and writes nothing,
/// including when another tenant holds that key. A key that is neither a `Code` nor a derived key
/// is refused before it reaches the database: Postgres cannot take a NUL, and answered 500.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn charter_refuses_a_key_that_names_no_project_and_writes_nothing() {
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-derived-a", "alice", "Alice").await;
    let bob = support::seed(&pg, "dev-derived-b", "bob", "Bob").await;
    let implementer = coder(&pg, alice.tenant).await;
    let bobs_implementer = coder(&pg, bob.tenant).await;
    let (_, project_id, issue) = boardless_derived_unit(&pg, &alice, implementer).await;
    support::seed_board_template(&pg, bob.tenant).await;

    for (seeded, implementer, key) in [
        (&alice, implementer, "NO-SUCH-PROJECT"),
        (&alice, implementer, "4583-THE-DERIVED-KEY-REPLAYS\0"),
        (&alice, implementer, "4583-The-Derived-Key-Replays"),
        (&bob, bobs_implementer, DERIVED_KEY),
    ] {
        let before = record_counts(&pg, seeded.tenant).await;
        let error = refused(
            &pg,
            seeded.tenant,
            seeded.user_id,
            "development_projects.charter",
            derived_charter(implementer, &issue, Some(key)),
        )
        .await;
        assert_eq!(error.status, 422, "{key:?}: {}", error.detail);
        assert!(
            error.errors.iter().any(|field| field.field == "key"),
            "{key:?}: the refusal names the key: {:?}",
            error.errors
        );
        assert_eq!(
            record_counts(&pg, seeded.tenant).await,
            before,
            "{key:?}: a refused key writes no project, charter or board"
        );
    }
    assert_eq!(
        board_counts(&pg, alice.tenant, project_id).await,
        (0, 0),
        "another tenant's attempt does not touch this tenant's project"
    );
}

/// A derived-key replay that restates the charter differently is refused, names the field, and
/// heals nothing.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn charter_refuses_a_mismatched_replay_on_a_derived_key() {
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-derived-mismatch", "alice", "Alice").await;
    let implementer = coder(&pg, alice.tenant).await;
    let (_, project_id, issue) = boardless_derived_unit(&pg, &alice, implementer).await;

    for (field, value) in [
        ("lane", json!("issue/4583-another-lane")),
        ("acceptance_command", json!("true")),
        ("gate_set", json!(["merge", "deploy"])),
    ] {
        let mut input = derived_charter(implementer, &issue, Some(DERIVED_KEY));
        input[field] = value;
        let mismatch = refused(
            &pg,
            alice.tenant,
            alice.user_id,
            "development_projects.charter",
            input,
        )
        .await;
        assert_eq!(mismatch.status, 409, "{field}: {}", mismatch.detail);
        assert_eq!(mismatch.code, "charter_mismatch", "{field}");
        assert!(
            mismatch.detail.contains(field),
            "the refusal names {field}: {}",
            mismatch.detail
        );
    }
    assert_eq!(
        board_counts(&pg, alice.tenant, project_id).await,
        (0, 0),
        "a refused replay heals nothing"
    );
}

/// A derived key that names a project with no development charter is refused by name: the replay
/// path never charters an existing project.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn charter_refuses_a_derived_key_of_a_project_without_a_charter() {
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-derived-uncharted", "alice", "Alice").await;
    let implementer = coder(&pg, alice.tenant).await;
    support::seed_board_template(&pg, alice.tenant).await;
    sqlx::query("INSERT INTO project (tenant_id, key, name, status) VALUES ($1, $2, $3, 'active')")
        .bind(alice.tenant.as_uuid())
        .bind(DERIVED_KEY)
        .bind(DERIVED_TITLE)
        .execute(&pg.super_pool)
        .await
        .expect("a project without a development charter");
    let before = record_counts(&pg, alice.tenant).await;

    let error = refused(
        &pg,
        alice.tenant,
        alice.user_id,
        "development_projects.charter",
        derived_charter(
            implementer,
            &issue_ref("nonagenticai/conveyor"),
            Some(DERIVED_KEY),
        ),
    )
    .await;
    assert_eq!(error.status, 409, "{}", error.detail);
    assert_eq!(error.code, "project_exists_without_charter");
    assert_eq!(record_counts(&pg, alice.tenant).await, before);
}

/// A closed or archived project takes no new work, so a replay returns its row and gives it no
/// board.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn charter_replay_gives_a_closed_project_no_board() {
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-derived-closed", "alice", "Alice").await;
    let implementer = coder(&pg, alice.tenant).await;
    let (first, project_id, issue) = boardless_derived_unit(&pg, &alice, implementer).await;

    for status in ["closed", "archived"] {
        sqlx::query("UPDATE project SET status = $3 WHERE tenant_id = $1 AND id = $2")
            .bind(alice.tenant.as_uuid())
            .bind(project_id)
            .bind(status)
            .execute(&pg.super_pool)
            .await
            .expect("move the project out of work");
        let replay = ok(
            &pg,
            alice.tenant,
            alice.user_id,
            "development_projects.charter",
            derived_charter(implementer, &issue, Some(DERIVED_KEY)),
        )
        .await;
        assert_eq!(replay["id"], first["id"], "{status}: the row is returned");
        assert_eq!(
            board_counts(&pg, alice.tenant, project_id).await,
            (0, 0),
            "{status}: no board is added"
        );
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn charter_refuses_a_mismatched_replay() {
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-mismatch", "alice", "Alice").await;
    let implementer = coder(&pg, alice.tenant).await;
    let key = format!("issue-779-mismatch-{}", Uuid::now_v7().simple());
    let issue = issue_ref("nonagenticai/conveyor");

    unit(
        &pg,
        alice.tenant,
        alice.user_id,
        implementer,
        &key,
        "nonagenticai/conveyor",
        "issue/779-first",
        &issue,
    )
    .await;

    let mismatch = refused(
        &pg,
        alice.tenant,
        alice.user_id,
        "development_projects.charter",
        json!({
            "title": "a second lane under the same key",
            "key": key,
            "repo": "nonagenticai/conveyor",
            "lane": "issue/779-second",
            "issue_ref": issue,
            "implementer_id": implementer,
            "acceptance_command": "cargo test -p conveyor-actions --test development_project",
        }),
    )
    .await;

    assert_eq!(mismatch.status, 409, "{}", mismatch.detail);
    assert_eq!(mismatch.code, "charter_mismatch");
    assert!(
        mismatch.detail.contains("lane"),
        "the refusal names the field that differs: {}",
        mismatch.detail
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn charter_records_the_issue_ref() {
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-issue", "alice", "Alice").await;
    let implementer = coder(&pg, alice.tenant).await;
    let key = format!("issue-779-ref-{}", Uuid::now_v7().simple());
    let issue = issue_ref("nonagenticai/conveyor");

    let project = unit(
        &pg,
        alice.tenant,
        alice.user_id,
        implementer,
        &key,
        "nonagenticai/conveyor",
        "issue/779-ref",
        &issue,
    )
    .await;
    let dev = project["id"].as_str().expect("a project id").to_owned();
    let read = ok(
        &pg,
        alice.tenant,
        alice.user_id,
        "development_projects.get",
        json!({"development_project_id": dev}),
    )
    .await;
    assert_eq!(read["issue_ref"], json!(issue));

    let malformed = refused(
        &pg,
        alice.tenant,
        alice.user_id,
        "development_projects.charter",
        json!({
            "title": "a unit with a bare issue number",
            "key": format!("issue-779-bad-{}", Uuid::now_v7().simple()),
            "repo": "nonagenticai/conveyor",
            "lane": "issue/779-bad",
            "issue_ref": "779",
            "implementer_id": implementer,
            "acceptance_command": "cargo test -p conveyor-actions --test development_project",
        }),
    )
    .await;
    assert_eq!(malformed.status, 422, "{}", malformed.detail);
    assert!(
        malformed
            .errors
            .iter()
            .any(|error| error.field == "issue_ref" && error.code == "issue_ref_invalid"),
        "the refusal names the issue_ref field: {:?}",
        malformed.errors
    );

    let duplicate = refused(
        &pg,
        alice.tenant,
        alice.user_id,
        "development_projects.charter",
        json!({
            "title": "a second unit for the same issue",
            "key": format!("issue-779-dup-{}", Uuid::now_v7().simple()),
            "repo": "nonagenticai/conveyor",
            "lane": "issue/779-dup",
            "issue_ref": issue,
            "implementer_id": implementer,
            "acceptance_command": "cargo test -p conveyor-actions --test development_project",
        }),
    )
    .await;
    assert_eq!(duplicate.status, 409, "{}", duplicate.detail);
    assert_eq!(duplicate.code, "issue_already_chartered");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn list_filters_by_repo_status_and_issue() {
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-list", "alice", "Alice").await;
    let implementer = coder(&pg, alice.tenant).await;
    let suffix = Uuid::now_v7().simple();
    let first_issue = issue_ref("nonagenticai/one");
    let second_issue = issue_ref("nonagenticai/two");

    let one = unit(
        &pg,
        alice.tenant,
        alice.user_id,
        implementer,
        &format!("issue-779-list-a-{suffix}"),
        "nonagenticai/one",
        &format!("issue/779-list-a-{suffix}"),
        &first_issue,
    )
    .await;
    unit(
        &pg,
        alice.tenant,
        alice.user_id,
        implementer,
        &format!("issue-779-list-b-{suffix}"),
        "nonagenticai/two",
        &format!("issue/779-list-b-{suffix}"),
        &second_issue,
    )
    .await;
    unit(
        &pg,
        alice.tenant,
        alice.user_id,
        implementer,
        &format!("issue-779-list-c-{suffix}"),
        "nonagenticai/two",
        &format!("issue/779-list-c-{suffix}"),
        &issue_ref("nonagenticai/two"),
    )
    .await;

    let by_repo = ok(
        &pg,
        alice.tenant,
        alice.user_id,
        "development_projects.list",
        json!({"repo": "nonagenticai/two"}),
    )
    .await;
    assert_eq!(by_repo.as_array().expect("a list").len(), 2);
    assert!(
        by_repo
            .as_array()
            .expect("a list")
            .iter()
            .all(|row| row["repo"] == json!("nonagenticai/two"))
    );

    let by_status = ok(
        &pg,
        alice.tenant,
        alice.user_id,
        "development_projects.list",
        json!({"repo": "nonagenticai/one", "status": "chartered"}),
    )
    .await;
    assert_eq!(by_status.as_array().expect("a list").len(), 1);

    let by_issue = ok(
        &pg,
        alice.tenant,
        alice.user_id,
        "development_projects.list",
        json!({"issue_ref": first_issue}),
    )
    .await;
    let units = by_issue.as_array().expect("a list");
    assert_eq!(units.len(), 1);
    assert_eq!(units[0]["id"], one["id"]);
    assert_eq!(units[0]["latest_step"], Value::Null);

    let dev = one["id"].as_str().expect("a project id").to_owned();
    record(
        &pg,
        alice.tenant,
        implementer,
        &dev,
        "branch",
        json!({"name": "issue/779-list-a", "base": "main"}),
    )
    .await;
    let after = ok(
        &pg,
        alice.tenant,
        alice.user_id,
        "development_projects.list",
        json!({"issue_ref": first_issue}),
    )
    .await;
    assert_eq!(after[0]["latest_step"], json!("branch"));
}

// ── charter hierarchy (programme / tranche / parent) ─────────────────────────────────────

async fn programme_fixture(pg: &support::Pg, seeded: &support::Seeded, name: &str) -> Uuid {
    sqlx::query_scalar("INSERT INTO programme (tenant_id, name) VALUES ($1, $2) RETURNING id")
        .bind(seeded.tenant_id)
        .bind(format!("{name} {}", Uuid::now_v7().simple()))
        .fetch_one(&pg.super_pool)
        .await
        .expect("insert the programme fixture")
}

async fn tranche_fixture(
    pg: &support::Pg,
    seeded: &support::Seeded,
    programme: Uuid,
    number: i32,
) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO programme_tranche (tenant_id, programme_id, number)
         VALUES ($1, $2, $3) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(programme)
    .bind(number)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the tranche fixture")
}

async fn parent_project_fixture(
    pg: &support::Pg,
    seeded: &support::Seeded,
    programme: Uuid,
    tranche: Uuid,
) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO project (tenant_id, key, name, programme_id, tranche_id, project_type_code)
         VALUES ($1, $2, 'Parent project', $3, $4, 'delivery') RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(format!("PARENT-{}", Uuid::now_v7().simple()))
    .bind(programme)
    .bind(tranche)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the parent project fixture")
}

fn hierarchy_charter_input(
    key: &str,
    lane: &str,
    implementer: Uuid,
    programme_id: Option<Uuid>,
    tranche_id: Option<Uuid>,
    parent_project_id: Option<Uuid>,
) -> Value {
    let mut input = json!({
        "title": format!("Hierarchy unit {key}"),
        "key": key,
        "repo": "nonagenticai/conveyor",
        "lane": lane,
        "implementer_id": implementer,
        "acceptance_command": "cargo test -p conveyor-actions --test development_project",
    });
    let object = input
        .as_object_mut()
        .expect("the charter input is an object");
    if let Some(id) = programme_id {
        object.insert("programme_id".to_owned(), json!(id));
    }
    if let Some(id) = tranche_id {
        object.insert("tranche_id".to_owned(), json!(id));
    }
    if let Some(id) = parent_project_id {
        object.insert("parent_project_id".to_owned(), json!(id));
    }
    input
}

fn ordinary_project_id(created: &Value) -> Uuid {
    Uuid::parse_str(created["project_id"].as_str().expect("a project id")).expect("a project uuid")
}

async fn hierarchy_of_project(
    pg: &support::Pg,
    seeded: &support::Seeded,
    project_id: Uuid,
) -> (Option<Uuid>, Option<Uuid>, Option<Uuid>) {
    sqlx::query_as(
        "SELECT programme_id, tranche_id, parent_project_id
           FROM project WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(project_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("read the project hierarchy")
}

async fn active_project_tranche(
    pg: &support::Pg,
    seeded: &support::Seeded,
    project_id: Uuid,
) -> Option<Uuid> {
    sqlx::query_scalar(
        "SELECT tranche_id FROM project_tranche_membership
          WHERE tenant_id = $1 AND project_id = $2 AND effective_to IS NULL",
    )
    .bind(seeded.tenant_id)
    .bind(project_id)
    .fetch_optional(&pg.super_pool)
    .await
    .expect("read the active tranche membership")
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn charter_inherits_programme_and_tranche_from_its_parent() {
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-hier-parent", "alice", "Alice").await;
    support::seed_board_template(&pg, alice.tenant).await;
    let implementer = coder(&pg, alice.tenant).await;
    let programme = programme_fixture(&pg, &alice, "Parent programme").await;
    let tranche = tranche_fixture(&pg, &alice, programme, 1).await;
    let parent = parent_project_fixture(&pg, &alice, programme, tranche).await;
    let key = format!("issue-hier-parent-{}", Uuid::now_v7().simple());
    let lane = format!("issue/hier-parent-{}", Uuid::now_v7().simple());
    let input = hierarchy_charter_input(&key, &lane, implementer, None, None, Some(parent));

    let created = ok(
        &pg,
        alice.tenant,
        alice.user_id,
        "development_projects.charter",
        input.clone(),
    )
    .await;
    let project_id = ordinary_project_id(&created);
    assert_eq!(
        hierarchy_of_project(&pg, &alice, project_id).await,
        (Some(programme), Some(tranche), Some(parent)),
        "the delivery project inherits programme and tranche from its parent"
    );
    assert_eq!(
        active_project_tranche(&pg, &alice, project_id).await,
        Some(tranche),
        "the inherited tranche opens an active membership"
    );

    // Re-chartering the same key and parent is idempotent.
    let replay = ok(
        &pg,
        alice.tenant,
        alice.user_id,
        "development_projects.charter",
        input,
    )
    .await;
    assert_eq!(
        replay["id"], created["id"],
        "a replay with the same hierarchy returns the existing row"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn charter_with_an_explicit_tranche_persists_the_hierarchy() {
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-hier-explicit", "alice", "Alice").await;
    support::seed_board_template(&pg, alice.tenant).await;
    let implementer = coder(&pg, alice.tenant).await;
    let programme = programme_fixture(&pg, &alice, "Explicit programme").await;
    let tranche = tranche_fixture(&pg, &alice, programme, 4).await;
    let key = format!("issue-hier-explicit-{}", Uuid::now_v7().simple());
    let lane = format!("issue/hier-explicit-{}", Uuid::now_v7().simple());

    let created = ok(
        &pg,
        alice.tenant,
        alice.user_id,
        "development_projects.charter",
        hierarchy_charter_input(
            &key,
            &lane,
            implementer,
            Some(programme),
            Some(tranche),
            None,
        ),
    )
    .await;
    let project_id = ordinary_project_id(&created);
    assert_eq!(
        hierarchy_of_project(&pg, &alice, project_id).await,
        (Some(programme), Some(tranche), None),
        "explicit programme and tranche are persisted on the project"
    );
    assert_eq!(
        active_project_tranche(&pg, &alice, project_id).await,
        Some(tranche),
        "an explicit tranche opens an active membership"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn charter_refuses_a_mismatched_tranche_or_programme() {
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-hier-refused", "alice", "Alice").await;
    let implementer = coder(&pg, alice.tenant).await;
    let programme_a = programme_fixture(&pg, &alice, "Programme A").await;
    let tranche_a = tranche_fixture(&pg, &alice, programme_a, 1).await;
    let programme_b = programme_fixture(&pg, &alice, "Programme B").await;
    let tranche_b = tranche_fixture(&pg, &alice, programme_b, 1).await;
    let parent = parent_project_fixture(&pg, &alice, programme_a, tranche_a).await;

    // An explicit tranche of another programme is refused and writes no project row.
    let wrong_tranche_key = format!("issue-hier-wrong-{}", Uuid::now_v7().simple());
    let refused_tranche = refused(
        &pg,
        alice.tenant,
        alice.user_id,
        "development_projects.charter",
        hierarchy_charter_input(
            &wrong_tranche_key,
            &format!("issue/hier-wrong-{}", Uuid::now_v7().simple()),
            implementer,
            Some(programme_a),
            Some(tranche_b),
            None,
        ),
    )
    .await;
    assert_eq!(refused_tranche.status, 422, "{}", refused_tranche.detail);
    assert!(
        refused_tranche
            .errors
            .iter()
            .any(|error| error.field == "tranche_id" && error.code == "invalid_value"),
        "the refusal names tranche_id: {:?}",
        refused_tranche.errors
    );
    let rows: i64 =
        sqlx::query_scalar("SELECT count(*) FROM project WHERE tenant_id = $1 AND key = $2")
            .bind(alice.tenant_id)
            .bind(&wrong_tranche_key)
            .fetch_one(&pg.super_pool)
            .await
            .expect("count refused project rows");
    assert_eq!(rows, 0, "a refused charter writes no project row");

    // A tranche without a programme is refused.
    let no_programme = refused(
        &pg,
        alice.tenant,
        alice.user_id,
        "development_projects.charter",
        hierarchy_charter_input(
            &format!("issue-hier-no-prog-{}", Uuid::now_v7().simple()),
            &format!("issue/hier-no-prog-{}", Uuid::now_v7().simple()),
            implementer,
            None,
            Some(tranche_a),
            None,
        ),
    )
    .await;
    assert_eq!(no_programme.status, 422, "{}", no_programme.detail);
    assert!(
        no_programme
            .errors
            .iter()
            .any(|error| error.field == "tranche_id"),
        "the refusal names tranche_id: {:?}",
        no_programme.errors
    );

    // An explicit value that contradicts the parent is a 409 conflict.
    let conflict_tranche = refused(
        &pg,
        alice.tenant,
        alice.user_id,
        "development_projects.charter",
        hierarchy_charter_input(
            &format!("issue-hier-conflict-t-{}", Uuid::now_v7().simple()),
            &format!("issue/hier-conflict-t-{}", Uuid::now_v7().simple()),
            implementer,
            None,
            Some(tranche_b),
            Some(parent),
        ),
    )
    .await;
    assert_eq!(conflict_tranche.status, 409, "{}", conflict_tranche.detail);
    assert_eq!(conflict_tranche.code, "hierarchy_conflict");
    assert!(
        conflict_tranche.detail.contains("tranche_id"),
        "the refusal names tranche_id: {}",
        conflict_tranche.detail
    );

    let conflict_programme = refused(
        &pg,
        alice.tenant,
        alice.user_id,
        "development_projects.charter",
        hierarchy_charter_input(
            &format!("issue-hier-conflict-p-{}", Uuid::now_v7().simple()),
            &format!("issue/hier-conflict-p-{}", Uuid::now_v7().simple()),
            implementer,
            Some(programme_b),
            None,
            Some(parent),
        ),
    )
    .await;
    assert_eq!(
        conflict_programme.status, 409,
        "{}",
        conflict_programme.detail
    );
    assert_eq!(conflict_programme.code, "hierarchy_conflict");
    assert!(
        conflict_programme.detail.contains("programme_id"),
        "the refusal names programme_id: {}",
        conflict_programme.detail
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn charter_replay_checks_the_hierarchy() {
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-hier-replay", "alice", "Alice").await;
    support::seed_board_template(&pg, alice.tenant).await;
    let implementer = coder(&pg, alice.tenant).await;
    let programme = programme_fixture(&pg, &alice, "Replay programme").await;
    let tranche = tranche_fixture(&pg, &alice, programme, 7).await;
    let other_programme = programme_fixture(&pg, &alice, "Other programme").await;
    let other_tranche = tranche_fixture(&pg, &alice, other_programme, 1).await;
    let key = format!("issue-hier-replay-{}", Uuid::now_v7().simple());
    let lane = format!("issue/hier-replay-{}", Uuid::now_v7().simple());

    let first = ok(
        &pg,
        alice.tenant,
        alice.user_id,
        "development_projects.charter",
        hierarchy_charter_input(
            &key,
            &lane,
            implementer,
            Some(programme),
            Some(tranche),
            None,
        ),
    )
    .await;
    let replay = ok(
        &pg,
        alice.tenant,
        alice.user_id,
        "development_projects.charter",
        hierarchy_charter_input(
            &key,
            &lane,
            implementer,
            Some(programme),
            Some(tranche),
            None,
        ),
    )
    .await;
    assert_eq!(
        replay["id"], first["id"],
        "a replay with the same key and hierarchy returns the existing row"
    );

    let mismatched = refused(
        &pg,
        alice.tenant,
        alice.user_id,
        "development_projects.charter",
        hierarchy_charter_input(
            &key,
            &lane,
            implementer,
            Some(other_programme),
            Some(other_tranche),
            None,
        ),
    )
    .await;
    assert_eq!(mismatched.status, 409, "{}", mismatched.detail);
    assert_eq!(mismatched.code, "charter_mismatch");
    assert!(
        mismatched.detail.contains("programme_id") && mismatched.detail.contains("tranche_id"),
        "the refusal names the differing hierarchy fields: {}",
        mismatched.detail
    );

    let omitted = refused(
        &pg,
        alice.tenant,
        alice.user_id,
        "development_projects.charter",
        hierarchy_charter_input(&key, &lane, implementer, None, None, None),
    )
    .await;
    assert_eq!(omitted.status, 409, "{}", omitted.detail);
    assert_eq!(omitted.code, "charter_mismatch");
    assert!(
        omitted.detail.contains("programme_id") && omitted.detail.contains("tranche_id"),
        "omitting a chartered hierarchy is a mismatch: {}",
        omitted.detail
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn charter_without_hierarchy_remains_an_orphan() {
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-hier-orphan", "alice", "Alice").await;
    let implementer = coder(&pg, alice.tenant).await;

    let created = charter(&pg, alice.tenant, alice.user_id, implementer, "hier-orphan").await;
    let project_id = ordinary_project_id(&created);
    assert_eq!(
        hierarchy_of_project(&pg, &alice, project_id).await,
        (None, None, None),
        "a charter that names no hierarchy remains an orphan project"
    );
    assert_eq!(
        active_project_tranche(&pg, &alice, project_id).await,
        None,
        "an orphan charter opens no tranche membership"
    );
}
// ── #3136 P2 — the production deploy, live-verify and rollback path ─────────────────────

/// A JSON merge-patch, the subset the ops verbs send: objects merge, everything else replaces.
fn merge_patch(target: &mut Value, patch: &Value) {
    match (target, patch) {
        (Value::Object(target), Value::Object(patch)) => {
            for (key, value) in patch {
                match target.get_mut(key) {
                    Some(existing) => merge_patch(existing, value),
                    None => {
                        target.insert(key.clone(), value.clone());
                    }
                }
            }
        }
        (target, patch) => *target = patch.clone(),
    }
}

/// A protocol-level Kubernetes API for the production deploy and rollback path: one Deployment
/// at revision 3 and one ReplicaSet at revision 2 carrying the prior pod template. It answers
/// the Kubernetes API paths the ops client calls; it is not `support::ops_rollback_stub`.
struct ProductionKube {
    base: String,
    patches: Arc<AtomicUsize>,
}

impl ProductionKube {
    async fn start(initial_image: &str, prior_image: &str) -> ProductionKube {
        let patches = Arc::new(AtomicUsize::new(0));
        let deployment = Arc::new(Mutex::new(json!({
            "kind": "Deployment",
            "apiVersion": "apps/v1",
            "metadata": {
                "name": "conveyor",
                "namespace": "conveyor",
                "annotations": {"deployment.kubernetes.io/revision": "3"}
            },
            "spec": {
                "replicas": 2,
                "template": {
                    "metadata": {"labels": {"app": "conveyor"}},
                    "spec": {"containers": [{"name": "serve", "image": initial_image}]}
                }
            }
        })));
        let replicasets = json!({
            "kind": "ReplicaSetList",
            "items": [{
                "kind": "ReplicaSet",
                "metadata": {
                    "name": "conveyor-prior",
                    "annotations": {"deployment.kubernetes.io/revision": "2"},
                    "ownerReferences": [{"kind": "Deployment", "name": "conveyor"}]
                },
                "spec": {
                    "template": {
                        "metadata": {"labels": {"app": "conveyor"}},
                        "spec": {"containers": [{"name": "serve", "image": prior_image}]}
                    }
                }
            }]
        });
        let app = axum::Router::new()
            .route(
                "/apis/apps/v1/namespaces/conveyor/deployments/conveyor",
                get({
                    let deployment = deployment.clone();
                    move || {
                        let deployment = deployment.clone();
                        async move { axum::Json(deployment.lock().expect("stub lock").clone()) }
                    }
                })
                .patch({
                    let deployment = deployment.clone();
                    let patches = patches.clone();
                    move |body: axum::Json<Value>| {
                        let deployment = deployment.clone();
                        let patches = patches.clone();
                        async move {
                            patches.fetch_add(1, Ordering::SeqCst);
                            let mut current = deployment.lock().expect("stub lock");
                            let patch = body.0;
                            merge_patch(&mut current, &patch);
                            axum::Json(current.clone())
                        }
                    }
                }),
            )
            .route(
                "/apis/apps/v1/namespaces/conveyor/replicasets",
                get(move || {
                    let replicasets = replicasets.clone();
                    async move { axum::Json(replicasets) }
                }),
            );
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind the production kube stub");
        let base = format!("http://{}", listener.local_addr().expect("stub addr"));
        tokio::spawn(async move {
            let _ = axum::serve(listener, app).await;
        });
        ProductionKube { base, patches }
    }
}

const PRODUCTION_IMAGE: &str = "ghcr.io/nonagenticai/conveyor@sha256:4444444444444444444444444444444444444444444444444444444444444444";
const PRODUCTION_PRIOR_IMAGE: &str = "ghcr.io/nonagenticai/conveyor@sha256:5555555555555555555555555555555555555555555555555555555555555555";
const PRODUCTION_DIGEST: &str =
    "sha256:4444444444444444444444444444444444444444444444444444444444444444";
const PRODUCTION_PRIOR_DIGEST: &str =
    "sha256:5555555555555555555555555555555555555555555555555555555555555555";

/// Merge → tested rollback plan → approved deploy gate: the Given for a production rollout.
async fn deploy_ready(
    pg: &support::Pg,
    alice: &support::Seeded,
    reviewer: Uuid,
    implementer: Uuid,
    tag: &str,
) -> String {
    let dev = merged(pg, alice.tenant, alice.user_id, implementer, reviewer, tag).await;
    record(
        pg,
        alice.tenant,
        implementer,
        &dev,
        "rollback_plan",
        json!({
            "prior_digest": PRODUCTION_PRIOR_DIGEST,
            "method": "roll back to the previous revision through ops.k8s_rollback",
            "tested": true,
            "backward_compatible": true,
            "evidence": ["the prior digest served /health 200 in the rehearsal"],
        }),
    )
    .await;
    let deploy_gate = gate(
        pg,
        alice.tenant,
        implementer,
        "development_projects.deploy_gate",
        &dev,
    )
    .await;
    let approval_id = deploy_gate["approval_id"]
        .as_str()
        .expect("a deploy approval id")
        .to_owned();
    decide(pg, alice.tenant, alice.user_id, &approval_id).await;
    dev
}

/// @verify=OPSP2.1 — the production deploy path rolls the image digest out through the cluster
/// API and the production live verify probes `/health`; the deploy step records the deployed
/// digest and migration generation, live verify confirms 200 serving that digest, and the steps
/// are read back.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_production_deploy_and_live_verify_record_the_digest_and_migration_generation() {
    let _ops_env = OPS_ENV.lock().await;
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let reviewer = support::reviewer_id(&pg).await;
    let implementer = coder(&pg, alice.tenant).await;

    let dev = deploy_ready(&pg, &alice, reviewer, implementer, "p21prod").await;
    let kube = ProductionKube::start("conveyor:initial", PRODUCTION_PRIOR_IMAGE).await;
    support::set_env("OPS_API_URL", &kube.base);
    support::set_env("OPS_TOKEN", "test-token");
    let probe = support::ProbeStub::start(200, PRODUCTION_DIGEST).await;

    let step = ok(
        &pg,
        alice.tenant,
        implementer,
        "development_projects.deploy",
        json!({
            "development_project_id": dev,
            "namespace": "conveyor",
            "deployment": "conveyor",
            "digest": PRODUCTION_DIGEST,
            "image": PRODUCTION_IMAGE,
            "container": "serve",
            "migration_generation": 70,
        }),
    )
    .await;
    assert_eq!(step["step"], json!("deploy"));
    assert_eq!(step["evidence"]["digest"], json!(PRODUCTION_DIGEST));
    assert_eq!(step["evidence"]["migration_generation"], json!(70));
    assert_eq!(step["evidence"]["namespace"], json!("conveyor"));
    assert_eq!(step["evidence"]["deployment"], json!("conveyor"));
    assert_eq!(step["evidence"]["image"], json!(PRODUCTION_IMAGE));
    assert_eq!(
        step["evidence"]["read_back"]["image"],
        json!(PRODUCTION_IMAGE)
    );
    assert_eq!(
        kube.patches.load(Ordering::SeqCst),
        1,
        "the production deploy path patched the Deployment once"
    );

    let live = ok(
        &pg,
        alice.tenant,
        implementer,
        "development_projects.live_verify",
        json!({
            "development_project_id": dev,
            "check_url": probe.check_url(),
            "acceptance_command": "GET /health",
        }),
    )
    .await;
    assert_eq!(live["step"], json!("live_verify"));
    assert_eq!(live["evidence"]["health_status"], json!(200));
    assert_eq!(live["evidence"]["serving_digest"], json!(PRODUCTION_DIGEST));
    assert_eq!(live["evidence"]["check_url"], json!(probe.check_url()));
    assert_eq!(live["evidence"]["acceptance_exit"], json!(0));
    assert!(
        probe.hits.get() >= 1,
        "the production live verify probed the serving service"
    );

    let read = ok(
        &pg,
        alice.tenant,
        implementer,
        "development_projects.get",
        json!({"development_project_id": dev}),
    )
    .await;
    assert_eq!(read["status"], json!("verified"));
    let steps = read["steps"].as_array().expect("steps array");
    let read_deploy = steps
        .iter()
        .find(|row| row["step"] == json!("deploy"))
        .expect("the deploy step is read back");
    assert_eq!(read_deploy["evidence"]["digest"], json!(PRODUCTION_DIGEST));
    assert_eq!(read_deploy["evidence"]["migration_generation"], json!(70));
    let read_live = steps
        .iter()
        .find(|row| row["step"] == json!("live_verify"))
        .expect("the live_verify step is read back");
    assert_eq!(read_live["evidence"]["health_status"], json!(200));
    assert_eq!(
        read_live["evidence"]["serving_digest"],
        json!(PRODUCTION_DIGEST)
    );
}

/// @verify=OPSP2.2 — the production rollback restores the prior digest through ops.k8s_rollback,
/// observes `/health` 200 serving the restored digest, and records both digests, the schema
/// generation and the health observation; the rollback step is read back.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_production_rollback_restores_the_prior_digest_and_observes_200() {
    let _ops_env = OPS_ENV.lock().await;
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let reviewer = support::reviewer_id(&pg).await;
    let implementer = coder(&pg, alice.tenant).await;

    let dev = deploy_ready(&pg, &alice, reviewer, implementer, "p22prod").await;
    let kube = ProductionKube::start("conveyor:initial", PRODUCTION_PRIOR_IMAGE).await;
    support::set_env("OPS_API_URL", &kube.base);
    support::set_env("OPS_TOKEN", "test-token");

    // The release is rolled out through the production deploy path.
    let deploy = ok(
        &pg,
        alice.tenant,
        implementer,
        "development_projects.deploy",
        json!({
            "development_project_id": dev,
            "namespace": "conveyor",
            "deployment": "conveyor",
            "digest": PRODUCTION_DIGEST,
            "image": PRODUCTION_IMAGE,
            "container": "serve",
            "migration_generation": 70,
        }),
    )
    .await;
    assert_eq!(deploy["evidence"]["digest"], json!(PRODUCTION_DIGEST));

    // The Given: the live probe failed; after the rollback the same check URL serves the prior
    // digest with 200.
    let restored_probe = support::ProbeStub::start(200, PRODUCTION_PRIOR_DIGEST).await;
    record(
        &pg,
        alice.tenant,
        implementer,
        &dev,
        "live_verify",
        json!({
            "health_status": 503,
            "serving_digest": PRODUCTION_DIGEST,
            "check_url": restored_probe.check_url(),
            "acceptance_command": "GET /health",
            "acceptance_exit": 1,
        }),
    )
    .await;

    let step = ok(
        &pg,
        alice.tenant,
        implementer,
        "development_projects.rollback",
        json!({
            "development_project_id": dev,
            "deployed_digest": PRODUCTION_DIGEST,
            "restored_digest": PRODUCTION_PRIOR_DIGEST,
            "migration_generation": 70,
            "health_status": 200,
            "evidence": ["production rollback drill; /health 200 at the restored digest"],
        }),
    )
    .await;
    assert_eq!(step["step"], json!("rollback_exercise"));
    assert_eq!(
        step["evidence"]["deployed_digest"],
        json!(PRODUCTION_DIGEST)
    );
    assert_eq!(
        step["evidence"]["restored_digest"],
        json!(PRODUCTION_PRIOR_DIGEST)
    );
    assert_eq!(step["evidence"]["migration_generation"], json!(70));
    assert_eq!(step["evidence"]["health_status"], json!(200));
    assert_eq!(
        step["evidence"]["serving_digest"],
        json!(PRODUCTION_PRIOR_DIGEST)
    );
    assert_eq!(step["evidence"]["health_observed"]["status"], json!(200));
    assert_eq!(
        step["evidence"]["health_observed"]["digest"],
        json!(PRODUCTION_PRIOR_DIGEST)
    );
    assert_eq!(
        step["evidence"]["ops_rollback"]["target"],
        json!("conveyor/deployment/conveyor/rollback/previous")
    );
    assert!(
        step["evidence"]["ops_rollback"]["checks"]
            .as_array()
            .is_some_and(|checks| checks
                .iter()
                .any(|check| check["name"] == "pod_template_restored" && check["ok"] == true)),
        "the rollback read the restored pod template back: {step}"
    );
    assert_eq!(
        kube.patches.load(Ordering::SeqCst),
        2,
        "one patch for the deploy and one for the rollback"
    );
    assert!(
        restored_probe.hits.get() >= 1,
        "the rollback observed /health at the restored digest"
    );

    let read = ok(
        &pg,
        alice.tenant,
        implementer,
        "development_projects.get",
        json!({"development_project_id": dev}),
    )
    .await;
    let steps = read["steps"].as_array().expect("steps array");
    let read_rollback = steps
        .iter()
        .find(|row| row["step"] == json!("rollback_exercise"))
        .expect("the rollback step is read back");
    assert_eq!(
        read_rollback["evidence"]["deployed_digest"],
        json!(PRODUCTION_DIGEST)
    );
    assert_eq!(
        read_rollback["evidence"]["restored_digest"],
        json!(PRODUCTION_PRIOR_DIGEST)
    );
    assert_eq!(read_rollback["evidence"]["health_status"], json!(200));
    assert_eq!(read_rollback["evidence"]["migration_generation"], json!(70));
}
