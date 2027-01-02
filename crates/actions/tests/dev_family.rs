//! #1420 — the `dev.*` composition family (§10.4's development row, SPEC_V2 §6.4, §9.1).
//!
//! Six offline scenarios:
//!
//! * P1.1 `dev_open_composes_the_charter`
//! * P1.2 `dev_implement_records_a_step`
//! * P2.1 `dev_verify_requests_the_review_gate`
//! * P2.2 `dev_merge_requests_the_merge_gate`
//! * P2.3 `dev_release_requests_the_deploy_gate`
//! * P3.1 `dev_rollback_records_the_rollback`
//!
//! Each `dev.*` action composes its `development_projects.*` counterpart: one store, one gate
//! path, never a second lifecycle. The proof here is the outcome through the spec's names.

use crate::support;

use conveyor_actions::{InvokeRequest, invoke, registry};
use conveyor_auth::Role;
use conveyor_domain::TenantId;
use conveyor_store as store;
use serde_json::{Value, json};
use uuid::Uuid;

/// A request as an admin principal. The scopes are the target's; the scenarios test the
/// composition, so every principal holds admin and a refusal is the rule's, never a scope's.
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

/// A deterministic, distinct issue number for each test fixture tag: one tenant may charter
/// each issue once, so two projects in one fixture cannot share `#1420`.
fn issue_number(tag: &str) -> u64 {
    1420 + tag.bytes().fold(0_u64, |acc, byte| {
        acc.wrapping_mul(31).wrapping_add(u64::from(byte))
    }) % 900_000
}

/// Open a project through `dev.open` — the composition of the charter path.
async fn open(
    pg: &support::Pg,
    tenant: TenantId,
    admin: Uuid,
    implementer: Uuid,
    tag: &str,
) -> Value {
    // A chartered project builds its board from the tenant's `standard` board template.
    support::seed_board_template(pg, tenant).await;
    let number = issue_number(tag);
    ok(
        pg,
        tenant,
        admin,
        "dev.open",
        json!({
            "title": format!("#1420 dev family {tag} {}", Uuid::now_v7().simple()),
            "repo": "nonagenticai/conveyor",
            "lane": format!("issue/{number}-{tag}-{}", Uuid::now_v7().simple()),
            "issue_ref": format!("nonagenticai/conveyor#{number}"),
            "implementer_id": implementer,
            "acceptance_command": "cargo test -p conveyor-actions --test dev_family",
        }),
    )
    .await
}

/// Record one step through `dev.implement` — the composition of the step store.
async fn record(
    pg: &support::Pg,
    tenant: TenantId,
    actor: Uuid,
    development_project_id: &str,
    step: &str,
    evidence: Value,
) -> Value {
    ok(
        pg,
        tenant,
        actor,
        "dev.implement",
        json!({
            "development_project_id": development_project_id,
            "step": step,
            "evidence": evidence,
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

/// The gate the approval row persists. A `dev.*` response names the specification's stage while
/// the row keeps the store's internal `development_projects.*` key — the unit's second Then.
async fn persisted_gate(pg: &support::Pg, tenant: TenantId, approval_id: &str) -> String {
    let mut tx = store::begin_scoped(&pg.owner, tenant)
        .await
        .expect("scope the approval row");
    let gate: String = sqlx::query_scalar("SELECT gate FROM approval WHERE id = $1")
        .bind(Uuid::parse_str(approval_id).expect("an approval uuid"))
        .fetch_one(&mut *tx)
        .await
        .expect("read the approval row");
    tx.commit().await.expect("commit");
    gate
}

fn head_sha() -> String {
    format!("{:040x}", Uuid::now_v7().as_u128())
}

/// branch → PR → green CI, recorded through `dev.implement`.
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

/// The review gate through `dev.verify`, approved by the fixture reviewer.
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
    let approval_id = review["approval_id"]
        .as_str()
        .expect("a review approval id")
        .to_owned();
    decide(pg, tenant, reviewer, &approval_id).await;
    approval_id
}

const DIGEST: &str = "sha256:1111111111111111111111111111111111111111111111111111111111111111";
const RESTORED: &str = "sha256:2222222222222222222222222222222222222222222222222222222222222222";

/// branch → PR → CI → review → merge → tested rollback plan → deploy → live check, through the
/// dev.* names. Returns the project id.
async fn deployed(
    pg: &support::Pg,
    tenant: TenantId,
    admin: Uuid,
    implementer: Uuid,
    reviewer: Uuid,
    tag: &str,
    check_url: &str,
) -> String {
    let project = open(pg, tenant, admin, implementer, tag).await;
    let id = project["id"].as_str().expect("a project id").to_owned();
    let ci_head = pipeline(pg, tenant, implementer, &id, tag).await;
    review_approved(pg, tenant, implementer, reviewer, &id).await;

    let merge = gate(pg, tenant, implementer, "dev.merge", &id).await;
    let merge_id = merge["approval_id"]
        .as_str()
        .expect("a merge approval id")
        .to_owned();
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
            "prior_digest": RESTORED,
            "method": "flux: pin the image digest back to the previous release",
            "tested": true,
            "backward_compatible": true,
            "evidence": ["staging rollback exercised 2026-12-03; /health 200 at the prior digest"],
        }),
    )
    .await;

    let deploy = gate(pg, tenant, implementer, "dev.release", &id).await;
    let deploy_id = deploy["approval_id"]
        .as_str()
        .expect("a deploy approval id")
        .to_owned();
    decide(pg, tenant, admin, &deploy_id).await;
    record(
        pg,
        tenant,
        implementer,
        &id,
        "deploy",
        json!({
            "digest": DIGEST,
            "revision": "t6-1420",
            "migration_generation": 70,
            "namespace": "conveyor",
            "deployment": "conveyor",
        }),
    )
    .await;
    // The Given: a release whose live probe fails (a failing probe is recordable evidence).
    record(
        pg,
        tenant,
        implementer,
        &id,
        "live_verify",
        json!({
            "health_status": 503,
            "serving_digest": DIGEST,
            "check_url": check_url,
            "acceptance_command": "cargo test -p conveyor-actions --test dev_family",
            "acceptance_exit": 1,
        }),
    )
    .await;
    id
}

// @verify=dev-family.1 — P1.1 ────────────────────────────────────────────────────────────

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn dev_open_composes_the_charter() {
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let implementer = coder(&pg, alice.tenant).await;

    let project = open(&pg, alice.tenant, alice.user_id, implementer, "p11").await;
    assert_eq!(project["repo"], json!("nonagenticai/conveyor"));
    let p11_prefix = format!("issue/{}-p11-", issue_number("p11"));
    assert!(
        project["lane"]
            .as_str()
            .is_some_and(|lane| lane.starts_with(p11_prefix.as_str())),
        "{project}"
    );

    let refused_open = refused(
        &pg,
        alice.tenant,
        alice.user_id,
        "dev.open",
        json!({
            "title": "no lane",
            "repo": "nonagenticai/conveyor",
            "lane": " ",
            "implementer_id": implementer,
            "acceptance_command": "cargo test -p conveyor-actions --test dev_family",
        }),
    )
    .await;
    assert_eq!(refused_open.status, 422, "{}", refused_open.detail);
}

// @verify=dev-family.2 — P1.2 ────────────────────────────────────────────────────────────

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn dev_implement_records_a_step() {
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let implementer = coder(&pg, alice.tenant).await;
    let project = open(&pg, alice.tenant, alice.user_id, implementer, "p12").await;
    let id = project["id"].as_str().expect("a project id").to_owned();

    let step = record(
        &pg,
        alice.tenant,
        implementer,
        &id,
        "branch",
        json!({"name": "issue/1420-p12", "base": "main"}),
    )
    .await;
    assert_eq!(step["step"], json!("branch"));

    let unknown = refused(
        &pg,
        alice.tenant,
        implementer,
        "dev.implement",
        json!({
            "development_project_id": Uuid::now_v7(),
            "step": "branch",
            "evidence": {"name": "issue/1420-unknown", "base": "main"},
        }),
    )
    .await;
    assert_eq!(unknown.status, 404, "{}", unknown.detail);
}

// @verify=dev-family.3 — P2.1 ────────────────────────────────────────────────────────────
// @verify=dev-gate-vocab.1 — the `dev.*` response names the spec's stage (review / merge /
// deploy) while the persisted approval row keeps the store's internal
// `development_projects.*` key (conveyor#1553). The three gate tests below carry it.

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn dev_verify_requests_the_review_gate() {
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let implementer = coder(&pg, alice.tenant).await;
    let project = open(&pg, alice.tenant, alice.user_id, implementer, "p21").await;
    let id = project["id"].as_str().expect("a project id").to_owned();
    pipeline(&pg, alice.tenant, implementer, &id, "p21").await;

    let review = gate(&pg, alice.tenant, implementer, "dev.verify", &id).await;
    assert_eq!(review["gate"], json!("review"));
    assert_eq!(
        persisted_gate(
            &pg,
            alice.tenant,
            review["approval_id"].as_str().expect("an approval id")
        )
        .await,
        "development_projects.review",
        "the approval row keeps the store's internal key"
    );
    assert_eq!(review["status"], json!("pending"));
    assert!(
        review["target"]
            .as_str()
            .is_some_and(|target| target.starts_with("review:")),
        "{review}"
    );

    let unknown = refused(
        &pg,
        alice.tenant,
        implementer,
        "dev.verify",
        json!({"development_project_id": Uuid::now_v7()}),
    )
    .await;
    assert_eq!(unknown.status, 404, "{}", unknown.detail);
}

// @verify=dev-family.4 — P2.2 ────────────────────────────────────────────────────────────

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn dev_merge_requests_the_merge_gate() {
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let reviewer = support::reviewer_id(&pg).await;
    let implementer = coder(&pg, alice.tenant).await;
    let project = open(&pg, alice.tenant, alice.user_id, implementer, "p22").await;
    let id = project["id"].as_str().expect("a project id").to_owned();
    pipeline(&pg, alice.tenant, implementer, &id, "p22").await;
    review_approved(&pg, alice.tenant, implementer, reviewer, &id).await;

    let pending = gate(&pg, alice.tenant, implementer, "dev.merge", &id).await;
    assert_eq!(pending["gate"], json!("merge"));
    assert_eq!(
        persisted_gate(
            &pg,
            alice.tenant,
            pending["approval_id"]
                .as_str()
                .expect("a merge approval id")
        )
        .await,
        "development_projects.merge_gate",
        "the approval row keeps the store's internal key"
    );
    assert_eq!(pending["status"], json!("pending"));
    let approval_id = pending["approval_id"]
        .as_str()
        .expect("a merge approval id")
        .to_owned();
    decide(&pg, alice.tenant, alice.user_id, &approval_id).await;

    let approved = gate(&pg, alice.tenant, implementer, "dev.merge", &id).await;
    assert_eq!(approved["status"], json!("approved"), "{approved}");
}

// @verify=dev-family.5 — P2.3 ────────────────────────────────────────────────────────────

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn dev_release_requests_the_deploy_gate() {
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let reviewer = support::reviewer_id(&pg).await;
    let implementer = coder(&pg, alice.tenant).await;
    let project = open(&pg, alice.tenant, alice.user_id, implementer, "p23").await;
    let id = project["id"].as_str().expect("a project id").to_owned();
    let ci_head = pipeline(&pg, alice.tenant, implementer, &id, "p23").await;
    review_approved(&pg, alice.tenant, implementer, reviewer, &id).await;
    let merge = gate(&pg, alice.tenant, implementer, "dev.merge", &id).await;
    let merge_id = merge["approval_id"]
        .as_str()
        .expect("a merge approval id")
        .to_owned();
    decide(&pg, alice.tenant, alice.user_id, &merge_id).await;
    record(
        &pg,
        alice.tenant,
        implementer,
        &id,
        "merge",
        json!({"merge_sha": ci_head}),
    )
    .await;
    record(
        &pg,
        alice.tenant,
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

    let deploy = gate(&pg, alice.tenant, implementer, "dev.release", &id).await;
    assert_eq!(deploy["gate"], json!("deploy"));
    assert_eq!(
        persisted_gate(
            &pg,
            alice.tenant,
            deploy["approval_id"]
                .as_str()
                .expect("a deploy approval id")
        )
        .await,
        "development_projects.deploy_gate",
        "the approval row keeps the store's internal key"
    );
    assert!(
        deploy["target"]
            .as_str()
            .is_some_and(|target| target.starts_with("deploy:")),
        "{deploy}"
    );

    // A project with only a charter has no merge gate: the deploy gate refuses.
    let fresh = open(&pg, alice.tenant, alice.user_id, implementer, "p23b").await;
    let fresh_id = fresh["id"].as_str().expect("a project id").to_owned();
    let refused_release = refused(
        &pg,
        alice.tenant,
        implementer,
        "dev.release",
        json!({"development_project_id": fresh_id}),
    )
    .await;
    assert_eq!(refused_release.status, 409, "{}", refused_release.detail);
}

static OPS_ENV: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

// @verify=dev-family.6 — P3.1 ────────────────────────────────────────────────────────────

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn dev_rollback_records_the_rollback() {
    let _ops_env = OPS_ENV.lock().await;
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let reviewer = support::reviewer_id(&pg).await;
    let implementer = coder(&pg, alice.tenant).await;
    let probe = support::ProbeStub::start(200, RESTORED).await;
    let id = deployed(
        &pg,
        alice.tenant,
        alice.user_id,
        implementer,
        reviewer,
        "p31",
        &probe.check_url(),
    )
    .await;
    let (base, _patches) = support::ops_rollback_stub("conveyor", "conveyor", 3, 2).await;
    support::set_env("OPS_API_URL", &base);
    support::set_env("OPS_TOKEN", "test-token");

    let rollback = ok(
        &pg,
        alice.tenant,
        implementer,
        "dev.rollback",
        json!({
            "development_project_id": id,
            "deployed_digest": DIGEST,
            "restored_digest": RESTORED,
            "migration_generation": 70,
            "health_status": 200,
            "evidence": ["kubectl rollout undo; /health 200 at the restored digest"],
        }),
    )
    .await;
    assert_eq!(rollback["evidence"]["deployed_digest"], json!(DIGEST));
    assert_eq!(rollback["evidence"]["restored_digest"], json!(RESTORED));
    assert_eq!(rollback["evidence"]["health_status"], json!(200));
}

// @verify=dev-family.7 — P3.2 ────────────────────────────────────────────────────────────
/// The six spec-named actions are in the compiled registry. The counts and the record are
/// `check-registry-invariants.py` and `build-v2-coverage.py --check`; this is the family half.
#[test]
fn dev_family_is_in_the_registry() {
    let registry = registry();
    for name in [
        "dev.open",
        "dev.implement",
        "dev.verify",
        "dev.merge",
        "dev.release",
        "dev.rollback",
    ] {
        assert!(
            registry.get(name).is_some(),
            "{name} is not in the compiled registry"
        );
    }
}

// ── proof-bridge acceptance (issue #2718) ─────────────────────────────────────────────────

/// @verify=PBF-29.1 — AS-29 svc-29.1: dev.verify records the verdict as evidence and dev.merge
/// records the merge against the exact CI head, refusing any other 40-hex sha.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn dev_verify_records_a_verdict_and_merge_pins_the_exact_ci_head() {
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let reviewer = support::reviewer_id(&pg).await;
    let implementer = coder(&pg, alice.tenant).await;
    let project = open(&pg, alice.tenant, alice.user_id, implementer, "w291").await;
    let id = project["id"].as_str().expect("a project id").to_owned();
    let ci_head = pipeline(&pg, alice.tenant, implementer, &id, "w291").await;

    let review = gate(&pg, alice.tenant, implementer, "dev.verify", &id).await;
    let review_id = review["approval_id"]
        .as_str()
        .expect("a review approval id")
        .to_owned();
    let meta: Value = {
        let mut tx = store::begin_scoped(&pg.owner, alice.tenant)
            .await
            .expect("scope the approval read");
        let meta: Value = sqlx::query_scalar("SELECT meta FROM approval WHERE id = $1")
            .bind(Uuid::parse_str(&review_id).expect("approval uuid"))
            .fetch_one(&mut *tx)
            .await
            .expect("read the review gate meta");
        tx.commit().await.expect("commit");
        meta
    };
    assert_eq!(
        meta["verdict"], "green",
        "dev.verify records the verdict as evidence: {meta}"
    );
    assert_eq!(
        meta["head_sha"], ci_head,
        "the recorded verdict names the lane head: {meta}"
    );
    decide(&pg, alice.tenant, reviewer, &review_id).await;

    let merge = gate(&pg, alice.tenant, implementer, "dev.merge", &id).await;
    let merge_id = merge["approval_id"]
        .as_str()
        .expect("a merge approval id")
        .to_owned();
    decide(&pg, alice.tenant, alice.user_id, &merge_id).await;

    let mut other = head_sha();
    while other == ci_head {
        other = head_sha();
    }
    let wrong = refused(
        &pg,
        alice.tenant,
        implementer,
        "dev.implement",
        json!({
            "development_project_id": id,
            "step": "merge",
            "evidence": {"merge_sha": other},
        }),
    )
    .await;
    assert_eq!(wrong.status, 409, "{}", wrong.detail);
    assert_eq!(wrong.code, "merge_head_mismatch");

    let merge_step = record(
        &pg,
        alice.tenant,
        implementer,
        &id,
        "merge",
        json!({"merge_sha": ci_head}),
    )
    .await;
    assert_eq!(
        merge_step["evidence"]["merge_sha"], ci_head,
        "the merge is recorded against the exact CI head: {merge_step}"
    );
}

/// @verify=PBF-29.2 — AS-29 svc-29.2: a merge before a green verdict is refused with 409 and
/// no merge row is written.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn dev_merge_on_red_ci_is_refused_with_409() {
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let implementer = coder(&pg, alice.tenant).await;
    let project = open(&pg, alice.tenant, alice.user_id, implementer, "w292").await;
    let id = project["id"].as_str().expect("a project id").to_owned();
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

    let refusal = refused(
        &pg,
        alice.tenant,
        implementer,
        "dev.merge",
        json!({"development_project_id": id}),
    )
    .await;
    assert_eq!(refusal.status, 409, "{}", refusal.detail);
    assert_eq!(refusal.code, "ci_red");

    let merge_gates: i64 = {
        let mut tx = store::begin_scoped(&pg.owner, alice.tenant)
            .await
            .expect("scope");
        let count: i64 = sqlx::query_scalar(
            "SELECT count(*) FROM approval
              WHERE tenant_id = $1 AND gate = 'development_projects.merge_gate'",
        )
        .bind(alice.tenant_id)
        .fetch_one(&mut *tx)
        .await
        .expect("count merge gate rows");
        tx.commit().await.expect("commit");
        count
    };
    assert_eq!(merge_gates, 0, "no merge row is written");
}

/// @verify=PBF-29.3 — AS-29 svc-29.3: a failed live probe is rolled back through ops.k8s_rollback
/// restoring the previous revision, and the failed revision is recorded, not erased.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn dev_rollback_restores_the_previous_revision_after_a_failed_probe() {
    let _ops_env = OPS_ENV.lock().await;
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let reviewer = support::reviewer_id(&pg).await;
    let implementer = coder(&pg, alice.tenant).await;
    let probe = support::ProbeStub::start(200, RESTORED).await;
    let id = deployed(
        &pg,
        alice.tenant,
        alice.user_id,
        implementer,
        reviewer,
        "w293",
        &probe.check_url(),
    )
    .await;
    let (base, patches) = support::ops_rollback_stub("conveyor", "conveyor", 3, 2).await;
    support::set_env("OPS_API_URL", &base);
    support::set_env("OPS_TOKEN", "test-token");

    let rollback = ok(
        &pg,
        alice.tenant,
        implementer,
        "dev.rollback",
        json!({
            "development_project_id": id,
            "deployed_digest": DIGEST,
            "restored_digest": RESTORED,
            "migration_generation": 70,
            "health_status": 200,
            "evidence": ["kubectl rollout undo; /health 200 at the restored digest"],
        }),
    )
    .await;
    assert_eq!(
        rollback["evidence"]["deployed_digest"],
        json!(DIGEST),
        "the failed revision is recorded: {rollback}"
    );
    assert_eq!(rollback["evidence"]["restored_digest"], json!(RESTORED));
    assert_eq!(rollback["evidence"]["health_status"], json!(200));
    assert_eq!(
        patches.load(std::sync::atomic::Ordering::SeqCst),
        1,
        "the previous revision is restored through ops.k8s_rollback"
    );

    let mut tx = store::begin_scoped(&pg.owner, alice.tenant)
        .await
        .expect("scope the step read");
    let deploy: Value = sqlx::query_scalar(
        "SELECT evidence FROM development_step
          WHERE tenant_id = $1 AND development_project_id = $2 AND step = 'deploy'",
    )
    .bind(alice.tenant_id)
    .bind(Uuid::parse_str(&id).expect("development project uuid"))
    .fetch_one(&mut *tx)
    .await
    .expect("the failed revision's deploy step is not erased");
    let exercised: Value = sqlx::query_scalar(
        "SELECT evidence FROM development_step
          WHERE tenant_id = $1 AND development_project_id = $2 AND step = 'rollback_exercise'",
    )
    .bind(alice.tenant_id)
    .bind(Uuid::parse_str(&id).expect("development project uuid"))
    .fetch_one(&mut *tx)
    .await
    .expect("the exercised rollback row exists");
    tx.commit().await.expect("commit");
    assert_eq!(deploy["digest"], json!(DIGEST));
    assert_eq!(exercised["deployed_digest"], json!(DIGEST));
    assert_eq!(exercised["restored_digest"], json!(RESTORED));
    assert_eq!(
        exercised["ops_rollback"]["target"],
        json!("conveyor/deployment/conveyor/rollback/previous"),
        "the restore names the ops.k8s_rollback path it invoked: {exercised}"
    );
}

/// @verify=PBF-29.4 — AS-29 svc-29.4: dev.open without a claimed issue and a pushed lane is
/// refused and no lane or claim row is written.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn dev_open_without_a_claimed_issue_or_pushed_lane_is_refused() {
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let implementer = coder(&pg, alice.tenant).await;
    let projects_before = row_count(&pg, alice.tenant, "project").await;
    let dev_before = row_count(&pg, alice.tenant, "development_project").await;

    let refusal = refused(
        &pg,
        alice.tenant,
        alice.user_id,
        "dev.open",
        json!({
            "title": format!("unclaimed lane {}", Uuid::now_v7().simple()),
            "repo": "nonagenticai/conveyor",
            "lane": format!("issue/1420-unclaimed-{}", Uuid::now_v7().simple()),
            "implementer_id": implementer,
            "acceptance_command": "cargo test -p conveyor-actions --test dev_family",
        }),
    )
    .await;
    assert_eq!(refusal.status, 409, "{}", refusal.detail);
    assert_eq!(refusal.code, "claim_required");

    let mismatched = refused(
        &pg,
        alice.tenant,
        alice.user_id,
        "dev.open",
        json!({
            "title": format!("wrong lane {}", Uuid::now_v7().simple()),
            "repo": "nonagenticai/conveyor",
            "lane": format!("issue/999-not-this-one-{}", Uuid::now_v7().simple()),
            "issue_ref": "nonagenticai/conveyor#1420",
            "implementer_id": implementer,
            "acceptance_command": "cargo test -p conveyor-actions --test dev_family",
        }),
    )
    .await;
    assert_eq!(mismatched.status, 409, "{}", mismatched.detail);
    assert_eq!(mismatched.code, "lane_not_pushed");

    assert_eq!(
        row_count(&pg, alice.tenant, "project").await,
        projects_before,
        "no project/lane row is written"
    );
    assert_eq!(
        row_count(&pg, alice.tenant, "development_project").await,
        dev_before,
        "no claim row is written"
    );
}

async fn row_count(pg: &support::Pg, tenant: TenantId, table: &str) -> i64 {
    let sql = match table {
        "development_project" => "SELECT count(*) FROM development_project WHERE tenant_id = $1",
        _ => "SELECT count(*) FROM project WHERE tenant_id = $1",
    };
    let mut tx = store::begin_scoped(&pg.owner, tenant).await.expect("scope");
    let count: i64 = sqlx::query_scalar(sql)
        .bind(tenant.as_uuid())
        .fetch_one(&mut *tx)
        .await
        .expect("count rows");
    tx.commit().await.expect("commit");
    count
}
