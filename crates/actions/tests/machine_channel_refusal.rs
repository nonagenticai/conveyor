//! #3329 (ARMP4.2) — a machine-channel refusal names the missing action grant or the
//! person-only floor, before any handler runs and with no side effect.
//!
//! @verify=CHGRANT.1 `a_missing_mcp_grant_refusal_names_the_channel_and_action`: an MCP channel
//! whose grant lacks `job_releases.list` is refused `403 action-forbidden`, the detail names the
//! channel kind `mcp` and the missing grant for `job_releases.list`, and no job or release row
//! is created or changed.
//! @verify=CHGRANT.2 `a_machine_forbidden_action_names_the_person_only_floor`: an MCP channel
//! invoking an action closed by the machine-forbidden floor is refused `403 action-forbidden`,
//! and the detail names it as a person-only action closed to machine channels, not as a missing
//! grant.
//! @verify=CHGRANT.3 `a_granted_mcp_action_is_not_refused_by_the_grant_check`: an MCP channel
//! whose compiled default admits `cards.create` is not refused by the grant check.

use crate::support;

use conveyor_actions::{Authority, InvokeRequest};
use conveyor_auth::{ChannelAuthority, Role};
use serde_json::{Value, json};
use uuid::Uuid;

fn channel_request(action: &str, input: Value) -> InvokeRequest {
    InvokeRequest {
        credential_alias: None,
        action: action.to_owned(),
        input,
        precondition: None,
        idempotency_key: None,
        approval_id: None,
        actor_id: Uuid::nil(),
        actor_kind: "agent".to_owned(),
        role: Role::KataExecutor,
        policy: Default::default(),
        authority: Authority::Channel(ChannelAuthority::new("mcp", None, Default::default())),
        request_id: None,
        trace_id: None,
        depth: 0,
        app_key: "conveyor".to_owned(),
        usage: None,
    }
}

/// One job catalogue row and one release row, so the refusal's "no row created or changed"
/// assertion has something real to preserve.
async fn seed_release_fixture(pg: &support::Pg, seeded: &support::Seeded) -> Uuid {
    let industry: Uuid = sqlx::query_scalar(
        "INSERT INTO industry (tenant_id, key, name)
         VALUES ($1, 'software', 'Software') RETURNING id",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("seed the industry");
    let job: Uuid = sqlx::query_scalar(
        "INSERT INTO job_catalogue
             (tenant_id, job_key, industry_id, family, title, status, definition)
         VALUES ($1, 'release_fixture', $2, 'delivery', 'Release fixture', 'active',
                 '{}'::jsonb)
         RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(industry)
    .fetch_one(&pg.super_pool)
    .await
    .expect("seed the job");
    sqlx::query(
        "INSERT INTO job_release (tenant_id, job_id, release_hash, release_snapshot)
         VALUES ($1, $2, $3, '{}'::jsonb)",
    )
    .bind(seeded.tenant_id)
    .bind(job)
    .bind("a".repeat(64))
    .execute(&pg.super_pool)
    .await
    .expect("seed the release");
    job
}

/// @verify=CHGRANT.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_missing_mcp_grant_refusal_names_the_channel_and_action() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let job = seed_release_fixture(&pg, &seeded).await;

    let spec = conveyor_actions::registry()
        .get("job_releases.list")
        .expect("job_releases.list is registered");
    assert!(
        !spec.machine_forbidden(),
        "job_releases.list is outside the machine-forbidden floor"
    );

    let jobs_before: i64 = sqlx::query_scalar("SELECT count(*) FROM job WHERE tenant_id = $1")
        .bind(seeded.tenant_id)
        .fetch_one(&pg.super_pool)
        .await
        .expect("count jobs before");
    let catalogue_before: i64 =
        sqlx::query_scalar("SELECT count(*) FROM job_catalogue WHERE tenant_id = $1")
            .bind(seeded.tenant_id)
            .fetch_one(&pg.super_pool)
            .await
            .expect("count job_catalogue before");
    let releases_before: i64 =
        sqlx::query_scalar("SELECT count(*) FROM job_release WHERE tenant_id = $1")
            .bind(seeded.tenant_id)
            .fetch_one(&pg.super_pool)
            .await
            .expect("count job_release before");
    let release_before: (String, i64) = sqlx::query_as(
        "SELECT status, version FROM job_release WHERE tenant_id = $1 AND job_id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(job)
    .fetch_one(&pg.super_pool)
    .await
    .expect("read the release before");

    let error = conveyor_actions::invoke(
        &pg.runtime,
        conveyor_actions::registry(),
        seeded.tenant,
        channel_request("job_releases.list", json!({"job_id": job})),
    )
    .await
    .expect_err("an MCP channel without the job_releases.list grant is refused");
    assert_eq!(error.status, 403, "{}", error.detail);
    assert_eq!(error.code, "action-forbidden", "{}", error.detail);
    assert!(
        error.detail.contains("mcp"),
        "the detail names the channel kind: {}",
        error.detail
    );
    assert!(
        error.detail.contains("job_releases.list"),
        "the detail names the action: {}",
        error.detail
    );
    assert!(
        error.detail.contains("grant"),
        "the detail names the missing action grant: {}",
        error.detail
    );
    assert!(
        !error.detail.contains("role does not hold"),
        "a channel refusal is not the generic role-scope refusal: {}",
        error.detail
    );

    let jobs_after: i64 = sqlx::query_scalar("SELECT count(*) FROM job WHERE tenant_id = $1")
        .bind(seeded.tenant_id)
        .fetch_one(&pg.super_pool)
        .await
        .expect("count jobs after");
    let catalogue_after: i64 =
        sqlx::query_scalar("SELECT count(*) FROM job_catalogue WHERE tenant_id = $1")
            .bind(seeded.tenant_id)
            .fetch_one(&pg.super_pool)
            .await
            .expect("count job_catalogue after");
    let releases_after: i64 =
        sqlx::query_scalar("SELECT count(*) FROM job_release WHERE tenant_id = $1")
            .bind(seeded.tenant_id)
            .fetch_one(&pg.super_pool)
            .await
            .expect("count job_release after");
    let release_after: (String, i64) = sqlx::query_as(
        "SELECT status, version FROM job_release WHERE tenant_id = $1 AND job_id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(job)
    .fetch_one(&pg.super_pool)
    .await
    .expect("read the release after");

    assert_eq!(jobs_after, jobs_before, "no job row was created");
    assert_eq!(
        catalogue_after, catalogue_before,
        "no job catalogue row was created"
    );
    assert_eq!(
        releases_after, releases_before,
        "no release row was created"
    );
    assert_eq!(
        release_after, release_before,
        "the existing release row is unchanged"
    );
}

/// @verify=CHGRANT.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_machine_forbidden_action_names_the_person_only_floor() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;

    let spec = conveyor_actions::registry()
        .get("eval_signoffs.request")
        .expect("eval_signoffs.request is registered");
    assert!(
        spec.machine_forbidden(),
        "eval_signoffs.request is closed to machines by the machine-forbidden floor"
    );

    let error = conveyor_actions::invoke(
        &pg.runtime,
        conveyor_actions::registry(),
        seeded.tenant,
        channel_request("eval_signoffs.request", json!({})),
    )
    .await
    .expect_err("an MCP channel cannot invoke a machine-forbidden action");
    assert_eq!(error.status, 403, "{}", error.detail);
    assert_eq!(error.code, "action-forbidden", "{}", error.detail);
    assert!(
        error.detail.contains("eval_signoffs.request"),
        "the detail names the action: {}",
        error.detail
    );
    assert!(
        error.detail.contains("person-only"),
        "the detail names the person-only floor: {}",
        error.detail
    );
    assert!(
        error.detail.contains("closed to machine channels"),
        "the detail says the action is closed to machine channels: {}",
        error.detail
    );
    assert!(
        !error.detail.contains("grant"),
        "the person-only floor is not a missing grant: {}",
        error.detail
    );
}

/// @verify=CHGRANT.3
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_granted_mcp_action_is_not_refused_by_the_grant_check() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;

    let authority = ChannelAuthority::new("mcp", None, Default::default());
    let spec = conveyor_actions::registry()
        .get("cards.create")
        .expect("cards.create is registered");
    assert!(
        spec.permits_channel(&authority),
        "the compiled MCP default grant admits cards.create"
    );

    let mut request = channel_request(
        "cards.create",
        json!({
            "board_id": Uuid::now_v7().to_string(),
            "list_id": Uuid::now_v7().to_string(),
            "name": "grant check card",
            "card_type_code": "feature",
        }),
    );
    let prechecked = conveyor_actions::invoke::precheck(
        &pg.runtime,
        conveyor_actions::registry(),
        seeded.tenant,
        &mut request,
    )
    .await
    .unwrap_or_else(|error| panic!("the grant check must not refuse cards.create: {error:?}"));
    assert_eq!(prechecked.spec.name, "cards.create");
}
