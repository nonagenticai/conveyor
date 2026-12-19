//! W1: `store::identity::agent_actor` requires an active capability agent as well as an active
//! principal.
//!
//! Parity with `store::meetings::agent_owns_participant_tx` (session-6 fix `917c4a8d4f`): the
//! attribution lookup must not resolve the principal of a retired or draft agent. It returns
//! `None` for an inactive `capability_agent`, for an inactive `app_user` principal, and for an
//! agent that does not exist, so the caller falls back to the tenant actor.

#[path = "support/mod.rs"]
mod support;

use conveyor_domain::TenantId;
use conveyor_store::identity::{agent_actor, ensure_agent_principal_tx};
use uuid::Uuid;

#[tokio::test]
async fn an_active_agent_resolves_its_principal_and_a_non_active_or_missing_one_does_not() {
    let db = support::TestDb::fresh().await;
    let seed = support::seed_tenant(&db.super_pool, "agent-actor").await;
    let tenant = TenantId::from_uuid(seed.tenant).expect("tenant id");

    let capability: Uuid = sqlx::query_scalar(
        "INSERT INTO capability (tenant_id, code, label, status)
         VALUES ($1, 'delivery', 'Delivery', 'active') RETURNING id",
    )
    .bind(seed.tenant)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed capability");
    let agent: Uuid = sqlx::query_scalar(
        "INSERT INTO capability_agent
             (tenant_id, capability_id, key, role, status, model_ref)
         VALUES ($1, $2, 'implementation', 'tool_agent', 'active', 'router/medium')
         RETURNING id",
    )
    .bind(seed.tenant)
    .bind(capability)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed capability_agent");

    let principal = {
        let mut conn = db.super_pool.acquire().await.expect("connection");
        ensure_agent_principal_tx(&mut conn, tenant, "implementation")
            .await
            .expect("mint the agent principal")
    };

    assert_eq!(
        agent_actor(&db.runtime, tenant, agent)
            .await
            .expect("the lookup"),
        Some(principal),
        "an active agent with an active principal resolves to it"
    );

    sqlx::query("UPDATE capability_agent SET status = 'retired' WHERE id = $1")
        .bind(agent)
        .execute(&db.super_pool)
        .await
        .expect("retire the agent");
    assert_eq!(
        agent_actor(&db.runtime, tenant, agent)
            .await
            .expect("the lookup"),
        None,
        "a non-active capability agent has no actor"
    );

    sqlx::query("UPDATE capability_agent SET status = 'active' WHERE id = $1")
        .bind(agent)
        .execute(&db.super_pool)
        .await
        .expect("reactivate the agent");
    sqlx::query("UPDATE app_user SET status = 'suspended' WHERE id = $1")
        .bind(principal)
        .execute(&db.super_pool)
        .await
        .expect("suspend the principal");
    assert_eq!(
        agent_actor(&db.runtime, tenant, agent)
            .await
            .expect("the lookup"),
        None,
        "an inactive app_user principal has no actor"
    );

    assert_eq!(
        agent_actor(&db.runtime, tenant, Uuid::now_v7())
            .await
            .expect("the lookup"),
        None,
        "a missing capability agent has no actor"
    );
}
