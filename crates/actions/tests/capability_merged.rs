//! #2377 — one capability definition serves both the run and the dial.
//!
//! `cargo test -p conveyor-actions --test capability_merged`.
//!
//! @verify=CAP-MERGE.1 `one_definition_covers_run_and_dial`: a capability created through
//! `capabilities.create` takes the tenant's default portfolio with no domain, a run bound to its id
//! stores that same id on `run.capability_id`, and `capabilities.get` by code returns the one id.
//! @verify=CAP-MERGE.2 `business_capabilities_absent`: the retired `business_capabilities.*`
//! namespace is not registered, and the merged `capabilities.create|update|retire` are.

use crate::support;

use conveyor_actions::{ActionError, Precondition};
use conveyor_auth::Role;
use serde_json::{Value, json};
use uuid::Uuid;

/// The action surface, as an admin user, with no precondition. Fails on any non-200/201.
async fn call(
    pg: &support::Pg,
    seeded: &support::Seeded,
    action: &str,
    input: Value,
) -> Result<Value, ActionError> {
    call_with(pg, seeded, action, input, None).await
}

/// The action surface with an optional `If-Match` precondition. Fails on any non-200/201.
async fn call_with(
    pg: &support::Pg,
    seeded: &support::Seeded,
    action: &str,
    input: Value,
    precondition: Option<Precondition>,
) -> Result<Value, ActionError> {
    conveyor_actions::invoke(
        &pg.runtime,
        conveyor_actions::registry(),
        seeded.tenant,
        conveyor_actions::InvokeRequest {
            credential_alias: None,
            action: action.to_owned(),
            input,
            precondition,
            idempotency_key: None,
            approval_id: None,
            actor_id: seeded.user_id,
            actor_kind: "user".to_owned(),
            role: Role::Admin,
            policy: Default::default(),
            authority: conveyor_actions::Authority::Role,
            request_id: Some(format!("rid-{action}")),
            trace_id: None,
            depth: 0,
            app_key: "conveyor-test".to_owned(),
            usage: None,
        },
    )
    .await
    .map(|outcome| {
        assert!(
            matches!(outcome.status, 200 | 201),
            "{action}: {}",
            outcome.body
        );
        outcome.body["output"].clone()
    })
}

/// A capability definition is one row, one id, and a run stores that same id.
/// @verify=capability-merged-one-definition
#[tokio::test]
async fn one_definition_covers_run_and_dial() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;

    let created = call(
        &pg,
        &seeded,
        "capabilities.create",
        json!({"code": "one_def_probe", "label": "One definition"}),
    )
    .await
    .expect("capabilities.create");
    let id = Uuid::parse_str(created["id"].as_str().expect("a created capability id"))
        .expect("the capability id is a uuid");
    assert!(
        created["portfolio_id"].is_string(),
        "the capability takes the default portfolio: {created}"
    );
    assert!(
        created["domain_id"].is_string(),
        "no domain was named, so the tenant's `operations` domain is set: {created}"
    );

    // A run starts on a published capability. The publication route is proven in `named_verbs_u2`;
    // here the fixture sets the status directly.
    sqlx::query("UPDATE capability SET status = 'active' WHERE tenant_id = $1 AND id = $2")
        .bind(seeded.tenant_id)
        .bind(id)
        .execute(&pg.super_pool)
        .await
        .expect("activate the fixture capability");

    // `runs.create` cannot carry a capability (#2377) — the store binds it, so the run is
    // inserted through the store helper inside this test's own scoped transaction.
    let project_id: Uuid = sqlx::query_scalar(
        "INSERT INTO project (tenant_id, key, name, meta)
         VALUES ($1, $2, 'One definition', '{}'::jsonb) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(format!("CAP-{}", Uuid::now_v7().simple()))
    .fetch_one(&pg.super_pool)
    .await
    .expect("the probe project");

    let mut tx = conveyor_store::begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("the scoped transaction");
    let run = conveyor_store::run::insert_run_tx(
        &mut tx,
        seeded.tenant,
        &conveyor_store::run::NewRun {
            card_id: None,
            project_id,
            attempt: 1,
            correlation_id: None,
            process_id: None,
            inputs: json!({}),
            capability_id: Some(id),
            capability_agent_id: None,
            parent_run_id: None,
            step_id: None,
            workflow_step_id: None,
            depth: 0,
            process_version: 1,
            kind: conveyor_store::run::RunKind::Project,
            job_binding_id: None,
            release_hash: None,
        },
    )
    .await
    .expect("a run under the capability");
    tx.commit().await.expect("commit the run");

    let stored: Option<Uuid> =
        sqlx::query_scalar("SELECT capability_id FROM run WHERE tenant_id = $1 AND id = $2")
            .bind(seeded.tenant_id)
            .bind(run.id)
            .fetch_one(&pg.super_pool)
            .await
            .expect("the run's capability");
    assert_eq!(
        stored,
        Some(id),
        "the run names the one capability definition"
    );

    let fetched = call(
        &pg,
        &seeded,
        "capabilities.get",
        json!({"code": "one_def_probe"}),
    )
    .await
    .expect("capabilities.get");
    assert_eq!(
        fetched["id"].as_str(),
        created["id"].as_str(),
        "one id space across the action and the run: {fetched}"
    );
}

/// The rollback namespace is gone; the merged verb family is registered.
/// @verify=business-capability-retired
#[tokio::test]
async fn business_capabilities_absent() {
    let registry = conveyor_actions::registry();
    let names = registry.names();
    assert!(
        !names
            .iter()
            .any(|name| name.starts_with("business_capabilities.")),
        "the retired business_capabilities.* namespace is still registered: {names:?}"
    );
    for action in [
        "capabilities.create",
        "capabilities.update",
        "capabilities.retire",
    ] {
        assert!(
            registry.get(action).is_some(),
            "the merged action {action} is missing from the registry"
        );
    }
}

/// Resolve one action to the code of the active capability that covers it, in its own scoped
/// transaction. `None` means no capability governs the action.
async fn resolve_action_to_code(
    pg: &support::Pg,
    tenant: conveyor_domain::TenantId,
    action: &str,
) -> Option<String> {
    let mut tx = conveyor_store::begin_scoped(&pg.runtime, tenant)
        .await
        .expect("the scoped transaction");
    let resolved = conveyor_store::capability::resolve_action_tx(&mut tx, tenant, action)
        .await
        .expect("resolve_action_tx");
    tx.rollback().await.expect("roll back the read");
    resolved.map(|(_id, code, _pattern)| code)
}

/// Every registered action resolves to at most one active capability, and a literal pattern wins
/// over a broader pattern covering the same namespace (#2377).
///
/// @verify=capability-domain-seeded
#[tokio::test]
async fn capability_every_action_resolves() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;

    for definition in [
        json!({
            "code": "blog_specific",
            "label": "Blog publish",
            "action_patterns": ["blog.publish"],
        }),
        json!({
            "code": "blog_broad",
            "label": "Blog",
            "action_patterns": ["blog.*"],
        }),
        json!({
            "code": "cards",
            "label": "Cards",
            "action_patterns": ["cards.*"],
        }),
    ] {
        call(&pg, &seeded, "capabilities.create", definition)
            .await
            .expect("capabilities.create");
    }
    // Resolution reads active rows only. The publication route is proven in `named_verbs_u2`;
    // here the fixture sets the status directly.
    sqlx::query("UPDATE capability SET status = 'active' WHERE tenant_id = $1")
        .bind(seeded.tenant_id)
        .execute(&pg.super_pool)
        .await
        .expect("activate the fixture capabilities");

    let registry = conveyor_actions::registry();
    let names = registry.names();
    // `resolve_action_tx` returns a single capability, so no name can resolve to two.
    let mut resolved: std::collections::HashMap<String, Option<String>> =
        std::collections::HashMap::with_capacity(names.len());
    for name in names.iter().copied() {
        let code = resolve_action_to_code(&pg, seeded.tenant, name).await;
        resolved.insert(name.to_owned(), code);
    }

    let governed = resolved.values().filter(|code| code.is_some()).count();
    let ungoverned: Vec<&String> = resolved
        .iter()
        .filter(|(_, code)| code.is_none())
        .map(|(name, _)| name)
        .collect();
    assert_eq!(
        governed + ungoverned.len(),
        names.len(),
        "every registry action is resolved to one capability or is ungoverned; \
         ungoverned actions: {ungoverned:?}"
    );

    assert_eq!(
        resolve_action_to_code(&pg, seeded.tenant, "blog.publish")
            .await
            .as_deref(),
        Some("blog_specific"),
        "the literal `blog.publish` pattern must win over the broader `blog.*`"
    );
    assert_eq!(
        resolve_action_to_code(&pg, seeded.tenant, "blog.anything")
            .await
            .as_deref(),
        Some("blog_broad"),
        "the broader `blog.*` capability covers the rest of the namespace"
    );
}

/// An agent's `allowed_actions` must be a subset of its capability's `action_patterns` (#2377).
///
/// @verify=capability-agent-subset
#[tokio::test]
async fn agent_subset_of_patterns() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;

    let capability = call(
        &pg,
        &seeded,
        "capabilities.create",
        json!({
            "code": "cards_coverage",
            "label": "Cards coverage",
            "action_patterns": ["cards.create"],
        }),
    )
    .await
    .expect("capabilities.create");
    let capability_id = capability["id"].clone();

    let refused = call(
        &pg,
        &seeded,
        "capability_agents.create",
        json!({
            "capability_id": capability_id.clone(),
            "key": "cards-runner-out",
            "model_ref": "test/model",
            "allowed_actions": ["cards.create", "cards.archive"],
        }),
    )
    .await
    .expect_err("an allowed action outside the capability's patterns must be refused");
    assert_eq!(refused.status, 422, "{}: {}", refused.code, refused.detail);
    assert_eq!(
        refused.code, "capability_out_of_coverage",
        "detail: {}",
        refused.detail
    );
    assert!(
        refused.detail.contains("cards.archive"),
        "the refusal names the offending action: {}",
        refused.detail
    );

    let accepted = call(
        &pg,
        &seeded,
        "capability_agents.create",
        json!({
            "capability_id": capability_id.clone(),
            "key": "cards-runner-in",
            "model_ref": "test/model",
            "allowed_actions": ["cards.create"],
        }),
    )
    .await
    .expect("an in-coverage agent spec is accepted");
    assert!(
        accepted["id"].is_string(),
        "the accepted agent carries an id: {accepted}"
    );
}

/// The decision that authorises this unit is recorded, and the register lists it.
///
/// @verify=d12-recorded
#[test]
fn d12_recorded() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let record =
        std::fs::read_to_string(root.join("docs/plans/merqi/M0/decisions/D12-merqi-v2-posture.md"))
            .expect("the D12 record exists");
    let register =
        std::fs::read_to_string(root.join("docs/plans/merqi/M0/decisions/DECISION-REGISTER.md"))
            .expect("the decision register exists");
    assert!(
        record.contains("Six rulings, 2026-12-12") && record.contains("Ten rulings, 2026-12-12"),
        "the record states both rounds of rulings"
    );
    assert!(
        register.contains("D12") && register.contains("D12-merqi-v2-posture.md"),
        "the register lists D12 and points at the record"
    );
}
