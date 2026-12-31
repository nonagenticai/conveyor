//! #3326 — arm the development gate set: the deploy-gate approval policy and the tenant's
//! per-repository development gate set (`dev.gate_set_get/set`).
//!
//! Run with `--test all dev_gate_set::`.
//!
//! * `@verify=DGATE.1` `the_deploy_gate_policy_defaults_strict_and_round_trips`
//! * `@verify=DGATE.2` `the_deploy_gate_refuses_auto_merge_and_keeps_human_approval`
//! * `@verify=DGATE.3` `the_repository_gate_set_round_trips_and_absent_is_explicit`
//! * `@verify=DGATE.4` `the_implementing_project_cannot_set_or_decide_its_gate_set`

use crate::support;

use conveyor_actions::{InvokeRequest, invoke, registry};
use conveyor_auth::Role;
use conveyor_domain::TenantId;
use conveyor_store as store;
use serde_json::{Value, json};
use uuid::Uuid;

const DEPLOY_GATE: &str = "development_projects.deploy_gate";
const MERGE_GATE: &str = "development_projects.merge_gate";
const REVIEW_GATE: &str = "development_projects.review";
const REPO_URL: &str = "https://github.com/nonagenticai/conveyor";
const REPO_SLUG: &str = "nonagenticai/conveyor";

fn request_kind(actor: Uuid, actor_kind: &str, action: &str, input: Value) -> InvokeRequest {
    InvokeRequest {
        action: action.to_owned(),
        input,
        precondition: None,
        idempotency_key: None,
        approval_id: None,
        actor_id: actor,
        actor_kind: actor_kind.to_owned(),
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

/// A machine channel request: an MCP channel with the compiled default grants (which include
/// `approvals.decide`), so precheck passes the grant lane and the handler and store enforce the
/// human-only and implementing-project refusals.
fn channel_request(actor: Uuid, actor_kind: &str, action: &str, input: Value) -> InvokeRequest {
    InvokeRequest {
        action: action.to_owned(),
        input,
        precondition: None,
        idempotency_key: None,
        approval_id: None,
        actor_id: actor,
        actor_kind: actor_kind.to_owned(),
        role: Role::KataExecutor,
        policy: Default::default(),
        authority: conveyor_actions::Authority::Channel(conveyor_auth::ChannelAuthority::new(
            "mcp",
            None,
            Default::default(),
        )),
        credential_alias: None,
        request_id: Some(format!("rid-{action}")),
        trace_id: Some(format!("trace-{action}")),
        depth: 0,
        app_key: "conveyor-test".to_owned(),
        usage: None::<conveyor_actions::UsageContext>,
    }
}

fn request(actor: Uuid, action: &str, input: Value) -> InvokeRequest {
    request_kind(actor, "user", action, input)
}

fn request_approved(actor: Uuid, action: &str, input: Value, approval_id: Uuid) -> InvokeRequest {
    let mut request = request(actor, action, input);
    request.approval_id = Some(approval_id);
    request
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

async fn ok_with(pg: &support::Pg, tenant: TenantId, request: InvokeRequest) -> Value {
    let action = request.action.clone();
    let outcome = invoke(&pg.runtime, registry(), tenant, request)
        .await
        .unwrap_or_else(|error| panic!("{action} refused: {} — {}", error.code, error.detail));
    outcome.body["output"].clone()
}

async fn refused(
    pg: &support::Pg,
    tenant: TenantId,
    request: InvokeRequest,
) -> conveyor_actions::ActionError {
    let action = request.action.clone();
    invoke(&pg.runtime, registry(), tenant, request)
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

/// A machine-binding principal (an `app_user` of kind `service`), distinct from the implementer.
async fn service_binding(pg: &support::Pg) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO app_user (oidc_subject, email, display_name, kind)
         VALUES ('svc:dev-gate-set-binding', 'svc@dev.invalid', 'Gate set binding', 'service')
         ON CONFLICT (oidc_subject) WHERE oidc_subject IS NOT NULL
         DO UPDATE SET display_name = excluded.display_name
         RETURNING id",
    )
    .fetch_one(&pg.owner)
    .await
    .expect("insert the service binding principal")
}

/// Register the conveyor repository row.
async fn repository(pg: &support::Pg, tenant: TenantId) -> Uuid {
    let mut tx = store::begin_scoped(&pg.owner, tenant)
        .await
        .expect("scoped tx");
    let repository = store::repository::create_repository_tx(
        &mut tx,
        tenant,
        &store::repository::NewRepository {
            provider: "github".to_owned(),
            url: REPO_URL.to_owned(),
            default_branch: "main".to_owned(),
            installation_ref: None,
            credential_secret_id: None,
        },
    )
    .await
    .expect("the repository row");
    tx.commit().await.expect("commit");
    repository.id
}

/// An approved gate for `gate` whose `meta.target` is `target`.
async fn approved_approval(pg: &support::Pg, tenant: TenantId, gate: &str, target: &str) -> Uuid {
    let mut tx = store::scope::begin_scoped(&pg.runtime, tenant)
        .await
        .expect("scope the approval insert");
    let new = store::approval::NewApproval {
        gate: gate.to_owned(),
        kind: "gate".to_owned(),
        required_decisions: 1,
        meta: json!({"target": target}),
        ..store::approval::NewApproval::new(gate, "gate")
    };
    let approval = store::approval::insert_approval_tx(&mut tx, tenant, &new)
        .await
        .expect("insert the gate");
    sqlx::query("UPDATE approval SET status = 'approved' WHERE id = $1")
        .bind(approval.id)
        .execute(&mut *tx)
        .await
        .expect("approve the gate");
    tx.commit().await.expect("commit the gate");
    approval.id
}

fn set_input(repository_id: Uuid, protected: &[&str], checks: &[&str], auto_merge: bool) -> Value {
    json!({
        "repository_id": repository_id,
        "protected_paths": protected,
        "required_checks": checks,
        "auto_merge": auto_merge,
    })
}

fn future_expiry() -> String {
    (chrono::Utc::now() + chrono::Duration::days(1)).to_rfc3339()
}

/// @verify=DGATE.1 — the deploy-gate policy defaults strict and round-trips through set and get,
/// and the D77 sole-holder self-approval waiver is admissible.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_deploy_gate_policy_defaults_strict_and_round_trips() {
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-a", "alice", "Alice").await;

    let default = ok(
        &pg,
        alice.tenant,
        alice.user_id,
        "approval_policies.get",
        json!({"action": DEPLOY_GATE}),
    )
    .await;
    assert_eq!(default["action"], json!(DEPLOY_GATE));
    assert_eq!(default["approval"], json!("required"), "{default}");
    assert_eq!(default["self_approval"], json!("forbidden"), "{default}");
    assert_eq!(default["approver_kind"], json!("human"), "{default}");
    assert_eq!(default["required_decisions"], json!(1), "{default}");
    assert_eq!(default["conditions"], json!({}), "{default}");
    assert_eq!(default["expires_at"], json!(null), "{default}");
    assert_ne!(
        default["approval"],
        json!("not_applicable"),
        "the deploy gate is a gate policy, never not_applicable"
    );

    let written = ok(
        &pg,
        alice.tenant,
        alice.user_id,
        "approval_policies.set",
        json!({
            "action": DEPLOY_GATE,
            "approval": "required",
            "self_approval": "forbidden",
            "approver_kind": "human",
            "required_decisions": 1,
        }),
    )
    .await;
    assert_eq!(written["approval"], json!("required"), "{written}");
    assert_eq!(written["self_approval"], json!("forbidden"), "{written}");
    assert_eq!(written["approver_kind"], json!("human"), "{written}");
    assert_eq!(written["required_decisions"], json!(1), "{written}");

    let read = ok(
        &pg,
        alice.tenant,
        alice.user_id,
        "approval_policies.get",
        json!({"action": DEPLOY_GATE}),
    )
    .await;
    assert_eq!(read, written, "get returns the stored deploy-gate row");

    // D77: a tenant with exactly one active human member records the sole-holder waiver on the
    // deploy gate; the row is admissible and reads back as stored.
    sqlx::query("DELETE FROM membership WHERE tenant_id = $1 AND user_id <> $2")
        .bind(alice.tenant.as_uuid())
        .bind(alice.user_id)
        .execute(&pg.super_pool)
        .await
        .expect("prune the tenant to one human member");
    let waived = ok(
        &pg,
        alice.tenant,
        alice.user_id,
        "approval_policies.set",
        json!({
            "action": DEPLOY_GATE,
            "approval": "required",
            "self_approval": "allowed",
        }),
    )
    .await;
    assert_eq!(waived["self_approval"], json!("allowed"), "{waived}");
    let read_waived = ok(
        &pg,
        alice.tenant,
        alice.user_id,
        "approval_policies.get",
        json!({"action": DEPLOY_GATE}),
    )
    .await;
    assert_eq!(
        read_waived["self_approval"],
        json!("allowed"),
        "the sole-holder waiver round-trips on the deploy gate"
    );
}

/// @verify=DGATE.2 — the deploy gate refuses an auto-merge/waived-auto policy by naming
/// `approver_kind`, and the merge gate remains the only development gate with auto-merge terms.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_deploy_gate_refuses_auto_merge_and_keeps_human_approval() {
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let expires_at = future_expiry();

    // The merge gate is the one development gate that may carry §6.4's earned auto-merge terms;
    // the policy write itself is gated by an approved `approval_policies.set` gate.
    let approval_id =
        approved_approval(&pg, alice.tenant, "approval_policies.set", MERGE_GATE).await;
    let merge_set = ok_with(
        &pg,
        alice.tenant,
        request_approved(
            alice.user_id,
            "approval_policies.set",
            json!({
                "action": MERGE_GATE,
                "approval": "required",
                "self_approval": "forbidden",
                "approver_kind": "auto",
                "conditions": {"max_reverts": 0},
                "expires_at": expires_at,
            }),
            approval_id,
        ),
    )
    .await;
    assert_eq!(merge_set["approver_kind"], json!("auto"), "{merge_set}");
    assert_eq!(
        merge_set["conditions"],
        json!({"max_reverts": 0}),
        "{merge_set}"
    );

    // A waived + auto policy on the deploy gate is refused with 422 invalid_value naming
    // approver_kind, because auto-merge belongs to the merge gate only.
    let refused_deploy = refused(
        &pg,
        alice.tenant,
        request(
            alice.user_id,
            "approval_policies.set",
            json!({
                "action": DEPLOY_GATE,
                "approval": "waived",
                "self_approval": "forbidden",
                "approver_kind": "auto",
                "conditions": {"max_reverts": 0},
                "expires_at": expires_at,
            }),
        ),
    )
    .await;
    assert_eq!(refused_deploy.status, 422, "{}", refused_deploy.detail);
    assert_eq!(
        refused_deploy.errors.len(),
        1,
        "{:?}",
        refused_deploy.errors
    );
    assert_eq!(refused_deploy.errors[0].field, "approver_kind");
    assert_eq!(refused_deploy.errors[0].code, "invalid_value");
    assert!(
        refused_deploy.errors[0].detail.contains("merge gate"),
        "the refusal names where auto-merge belongs: {}",
        refused_deploy.errors[0].detail
    );

    // The same auto kind without `waived` is refused on the same field as well.
    let refused_required_auto = refused(
        &pg,
        alice.tenant,
        request(
            alice.user_id,
            "approval_policies.set",
            json!({
                "action": DEPLOY_GATE,
                "approval": "required",
                "self_approval": "forbidden",
                "approver_kind": "auto",
                "conditions": {"max_reverts": 0},
                "expires_at": expires_at,
            }),
        ),
    )
    .await;
    assert_eq!(
        refused_required_auto.status, 422,
        "{}",
        refused_required_auto.detail
    );
    assert_eq!(refused_required_auto.errors[0].field, "approver_kind");
    assert_eq!(refused_required_auto.errors[0].code, "invalid_value");

    // The deploy gate still reads its strict human policy; nothing was stored for it.
    let deploy = ok(
        &pg,
        alice.tenant,
        alice.user_id,
        "approval_policies.get",
        json!({"action": DEPLOY_GATE}),
    )
    .await;
    assert_eq!(deploy["approval"], json!("required"), "{deploy}");
    assert_eq!(deploy["self_approval"], json!("forbidden"), "{deploy}");
    assert_eq!(deploy["approver_kind"], json!("human"), "{deploy}");
    assert_eq!(deploy["required_decisions"], json!(1), "{deploy}");

    // The merge gate remains the only development gate carrying auto-merge terms; review and
    // deploy read human.
    let merge = ok(
        &pg,
        alice.tenant,
        alice.user_id,
        "approval_policies.get",
        json!({"action": MERGE_GATE}),
    )
    .await;
    assert_eq!(merge["approver_kind"], json!("auto"), "{merge}");
    assert_eq!(merge["conditions"], json!({"max_reverts": 0}), "{merge}");
    let review = ok(
        &pg,
        alice.tenant,
        alice.user_id,
        "approval_policies.get",
        json!({"action": REVIEW_GATE}),
    )
    .await;
    assert_eq!(review["approver_kind"], json!("human"), "{review}");
    assert_eq!(review["approval"], json!("required"), "{review}");

    let stored: Vec<String> = {
        let mut tx = store::begin_scoped(&pg.owner, alice.tenant)
            .await
            .expect("scope the policy read");
        let rows: Vec<(String, String)> = sqlx::query_as(
            "SELECT action, approver_kind FROM approval_policy
              WHERE tenant_id = $1 AND action = ANY($2)",
        )
        .bind(alice.tenant.as_uuid())
        .bind(vec![DEPLOY_GATE.to_owned(), MERGE_GATE.to_owned()])
        .fetch_all(&mut *tx)
        .await
        .expect("read the development gate policies");
        tx.commit().await.expect("commit");
        rows.into_iter()
            .filter(|(_, kind)| kind == "auto")
            .map(|(action, _)| action)
            .collect()
    };
    assert_eq!(
        stored,
        vec![MERGE_GATE.to_owned()],
        "only the merge gate carries an auto-merge policy row"
    );
}

/// @verify=DGATE.3 — a repository gate set round-trips protected paths, required checks and the
/// explicit auto-merge value; an absent gate set reads as not configured, not as a default.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_repository_gate_set_round_trips_and_absent_is_explicit() {
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let reviewer = support::reviewer_id(&pg).await;
    let repository_id = repository(&pg, alice.tenant).await;

    let absent = ok(
        &pg,
        alice.tenant,
        alice.user_id,
        "dev.gate_set_get",
        json!({"repository_id": repository_id}),
    )
    .await;
    assert_eq!(absent["repository_id"], json!(repository_id.to_string()));
    assert_eq!(absent["configured"], json!(false), "{absent}");
    assert_eq!(absent["status"], json!("not_configured"), "{absent}");
    assert!(
        absent.get("protected_paths").is_none_or(Value::is_null),
        "an absent gate set must not answer default protected paths: {absent}"
    );
    assert!(
        absent.get("required_checks").is_none_or(Value::is_null),
        "an absent gate set must not answer default required checks: {absent}"
    );
    assert!(
        absent.get("auto_merge").is_none_or(Value::is_null),
        "an absent gate set must not answer a default auto_merge: {absent}"
    );

    // The same repository can be named by its GitHub slug.
    let by_slug = ok(
        &pg,
        alice.tenant,
        alice.user_id,
        "dev.gate_set_get",
        json!({"repo": REPO_SLUG}),
    )
    .await;
    assert_eq!(by_slug["configured"], json!(false), "{by_slug}");
    assert_eq!(by_slug["status"], json!("not_configured"), "{by_slug}");

    let new_set = set_input(
        repository_id,
        &[".github/workflows/**", ".github/CODEOWNERS"],
        &["ci-public", "checks-fast"],
        false,
    );
    // The gate-set change requires its own approved `dev.gate_set_set` gate; open it, have a
    // separate approver decide, then apply the stored change.
    let requested = ok(
        &pg,
        alice.tenant,
        alice.user_id,
        "approvals.request",
        json!({
            "gate": "dev.gate_set_set",
            "kind": "gate_set_change",
            "action": "dev.gate_set_set",
            "input": new_set.clone(),
            "description": "arm the repository development gate set",
        }),
    )
    .await;
    let approval_id = Uuid::parse_str(
        requested["id"]
            .as_str()
            .expect("the gate-set change approval id"),
    )
    .expect("an approval uuid");
    assert_eq!(
        requested["target"],
        json!(format!("gate_set/{repository_id}")),
        "{requested}"
    );
    let decided = ok(
        &pg,
        alice.tenant,
        reviewer,
        "approvals.decide",
        json!({"approval_id": approval_id, "decision": "approve"}),
    )
    .await;
    assert_eq!(decided["status"], json!("approved"), "{decided}");

    let stored = ok_with(
        &pg,
        alice.tenant,
        request_approved(
            alice.user_id,
            "dev.gate_set_set",
            new_set.clone(),
            approval_id,
        ),
    )
    .await;
    assert_eq!(stored["repository_id"], json!(repository_id.to_string()));
    assert_eq!(stored["configured"], json!(true), "{stored}");
    assert_eq!(stored["status"], json!("configured"), "{stored}");
    assert_eq!(
        stored["protected_paths"],
        json!([".github/workflows/**", ".github/CODEOWNERS"]),
        "{stored}"
    );
    assert_eq!(
        stored["required_checks"],
        json!(["ci-public", "checks-fast"]),
        "{stored}"
    );
    assert_eq!(stored["auto_merge"], json!(false), "{stored}");

    let read = ok(
        &pg,
        alice.tenant,
        alice.user_id,
        "dev.gate_set_get",
        json!({"repository_id": repository_id}),
    )
    .await;
    assert_eq!(read["configured"], json!(true), "{read}");
    assert_eq!(read["status"], json!("configured"), "{read}");
    assert_eq!(
        read["protected_paths"],
        json!([".github/workflows/**", ".github/CODEOWNERS"]),
        "the read returns the stored protected paths"
    );
    assert_eq!(
        read["required_checks"],
        json!(["ci-public", "checks-fast"]),
        "the read returns the stored required checks"
    );
    assert_eq!(read["auto_merge"], json!(false), "{read}");
}

/// @verify=DGATE.4 — the implementing project's principal cannot set the gate set or decide a
/// gate-set change, its machine binding cannot decide it, and the change is recorded only after
/// a separate non-implementer approver approves it.
/// @verify=T6-WP4.4 — the implementer cannot set or decide its own gate set.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_implementing_project_cannot_set_or_decide_its_gate_set() {
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    support::seed_board_template(&pg, alice.tenant).await;
    let reviewer = support::reviewer_id(&pg).await;
    let implementer = coder(&pg, alice.tenant).await;
    let binding = service_binding(&pg).await;
    let repository_id = repository(&pg, alice.tenant).await;

    // Charter the development project that delivers through the repository.
    let project = ok(
        &pg,
        alice.tenant,
        alice.user_id,
        "development_projects.charter",
        json!({
            "title": format!("Gate set unit {}", Uuid::now_v7().simple()),
            "repo": REPO_SLUG,
            "lane": format!("issue/3326-{}", Uuid::now_v7().simple()),
            "implementer_id": implementer,
            "acceptance_command": "true",
        }),
    )
    .await;
    let dev_project_id = project["id"]
        .as_str()
        .expect("a development project id")
        .to_owned();

    // Seed a stored gate set for the project's repository through the gated action.
    let initial = set_input(
        repository_id,
        &[".github/workflows/**"],
        &["ci-public"],
        false,
    );
    let initial_approval = approved_approval(
        &pg,
        alice.tenant,
        "dev.gate_set_set",
        &format!("gate_set/{repository_id}"),
    )
    .await;
    ok_with(
        &pg,
        alice.tenant,
        request_approved(
            alice.user_id,
            "dev.gate_set_set",
            initial.clone(),
            initial_approval,
        ),
    )
    .await;

    // The implementing principal attempts to set a changed gate set — refused, unchanged.
    let changed = set_input(
        repository_id,
        &["crates/actions/src/invoke.rs"],
        &["checks-fast"],
        true,
    );
    let refused_set = refused(
        &pg,
        alice.tenant,
        request_approved(
            implementer,
            "dev.gate_set_set",
            changed.clone(),
            initial_approval,
        ),
    )
    .await;
    assert_eq!(refused_set.status, 403, "{}", refused_set.detail);
    assert_eq!(refused_set.code, "gate_set_immutable");
    assert!(
        refused_set.detail.contains("implementing principal"),
        "the refusal names the implementing principal: {}",
        refused_set.detail
    );
    let after_set = ok(
        &pg,
        alice.tenant,
        alice.user_id,
        "dev.gate_set_get",
        json!({"repository_id": repository_id}),
    )
    .await;
    assert_eq!(
        after_set["protected_paths"],
        json!([".github/workflows/**"]),
        "the refused set altered nothing: {after_set}"
    );
    assert_eq!(
        after_set["required_checks"],
        json!(["ci-public"]),
        "{after_set}"
    );
    assert_eq!(after_set["auto_merge"], json!(false), "{after_set}");

    // Open a pending gate-set change approval as a non-implementer requester. The approval is
    // standalone (target `gate_set/<repository-id>`), like the D8 change gate.
    let requested = ok(
        &pg,
        alice.tenant,
        alice.user_id,
        "approvals.request",
        json!({
            "gate": "dev.gate_set_set",
            "kind": "gate_set_change",
            "action": "dev.gate_set_set",
            "input": changed.clone(),
            "description": format!("change the gate set for development project {dev_project_id}"),
        }),
    )
    .await;
    let approval_id = requested["id"]
        .as_str()
        .expect("the gate-set change approval id");

    // The implementing principal cannot decide the gate-set change.
    let refused_decide = refused(
        &pg,
        alice.tenant,
        request(
            implementer,
            "approvals.decide",
            json!({"approval_id": approval_id, "decision": "approve"}),
        ),
    )
    .await;
    assert_eq!(refused_decide.status, 403, "{}", refused_decide.detail);
    assert_eq!(refused_decide.code, "implementer_cannot_decide");

    // The implementing project's machine binding cannot decide it either, and no decision row is
    // written by either refusal.
    let refused_binding = refused(
        &pg,
        alice.tenant,
        channel_request(
            binding,
            "service",
            "approvals.decide",
            json!({"approval_id": approval_id, "decision": "approve"}),
        ),
    )
    .await;
    assert_eq!(refused_binding.status, 403, "{}", refused_binding.detail);
    assert!(
        matches!(
            refused_binding.code,
            "human_only_gate" | "implementer_cannot_decide"
        ),
        "a machine binding cannot decide a gate-set change: {}",
        refused_binding.code
    );

    let (status, decisions) = {
        let mut tx = store::begin_scoped(&pg.owner, alice.tenant)
            .await
            .expect("scope the gate read");
        let status: String = sqlx::query_scalar("SELECT status FROM approval WHERE id = $1")
            .bind(Uuid::parse_str(approval_id).expect("approval uuid"))
            .fetch_one(&mut *tx)
            .await
            .expect("read the gate status");
        let decisions: i64 =
            sqlx::query_scalar("SELECT count(*) FROM approval_decision WHERE approval_id = $1")
                .bind(Uuid::parse_str(approval_id).expect("approval uuid"))
                .fetch_one(&mut *tx)
                .await
                .expect("count decisions");
        tx.commit().await.expect("commit");
        (status, decisions)
    };
    assert_eq!(status, "pending");
    assert_eq!(decisions, 0, "the refused decisions wrote no row");

    // The stored gate set is still unchanged before any approval exists.
    let before_approval = ok(
        &pg,
        alice.tenant,
        alice.user_id,
        "dev.gate_set_get",
        json!({"repository_id": repository_id}),
    )
    .await;
    assert_eq!(
        before_approval["protected_paths"],
        json!([".github/workflows/**"]),
        "{before_approval}"
    );
    assert_eq!(
        before_approval["auto_merge"],
        json!(false),
        "{before_approval}"
    );

    // Only after a separate non-implementer approver approves it is the change recorded.
    let approved = ok(
        &pg,
        alice.tenant,
        reviewer,
        "approvals.decide",
        json!({"approval_id": approval_id, "decision": "approve"}),
    )
    .await;
    assert_eq!(approved["status"], json!("approved"), "{approved}");

    let applied = ok_with(
        &pg,
        alice.tenant,
        request_approved(
            alice.user_id,
            "dev.gate_set_set",
            changed,
            Uuid::parse_str(approval_id).expect("approval uuid"),
        ),
    )
    .await;
    assert_eq!(applied["configured"], json!(true), "{applied}");
    assert_eq!(
        applied["protected_paths"],
        json!(["crates/actions/src/invoke.rs"]),
        "{applied}"
    );
    assert_eq!(
        applied["required_checks"],
        json!(["checks-fast"]),
        "{applied}"
    );
    assert_eq!(applied["auto_merge"], json!(true), "{applied}");

    let final_read = ok(
        &pg,
        alice.tenant,
        alice.user_id,
        "dev.gate_set_get",
        json!({"repository_id": repository_id}),
    )
    .await;
    assert_eq!(
        final_read["protected_paths"],
        json!(["crates/actions/src/invoke.rs"]),
        "{final_read}"
    );
    assert_eq!(final_read["auto_merge"], json!(true), "{final_read}");
}
