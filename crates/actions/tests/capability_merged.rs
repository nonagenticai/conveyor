//! #2377 — one capability definition serves both the run and the dial.
//!
//! `cargo test -p conveyor-actions --test capability_merged`.
//!
//! @verify=CAP-MERGE.1 `one_definition_covers_run_and_dial`: a capability created through
//! `capabilities.create` takes the tenant's default portfolio with no domain, a run bound to its id
//! stores that same id on `run.capability_id`, and `capabilities.get` by code returns the one id.
//! @verify=CAP-MERGE.2 `business_capabilities_absent`: the retired `business_capabilities.*`
//! namespace is not registered, and the merged `capabilities.create|update|retire` are.

mod support;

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
        created["domain_id"].is_null(),
        "no domain was named, so none is set: {created}"
    );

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
