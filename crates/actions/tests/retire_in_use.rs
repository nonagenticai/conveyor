//! #3356 P2 — retire/archive with in-use checks and transactional secret teardown.
//!
//! MECH.2.1: retiring a row another live row references is refused `409 in_use` naming the
//! referrer, and the target row is left unchanged.
//!
//! MECH.2.2: retiring an unreferenced authoring asset archives it, tears down its stored source
//! secrets in the same transaction, keeps its audit event, hides it from get (404) and leaves
//! it terminal against a later update.
//!
//! `cargo test -p conveyor-actions --test retire_in_use -- --test-threads=1`.

use crate::support;

use conveyor_domain::executor::{ExecutorKind, Registry};
use conveyor_domain::organisation::BindingStatus;
use conveyor_store::begin_scoped;
use conveyor_store::organisation::{
    NewBinding, NewIndustry, NewJob, PlacementIn, industry_create_tx, job_binding_create_tx,
    job_create_tx, job_release_publish_tx,
};
use serde_json::{Value, json};
use uuid::Uuid;

const TOKEN: &str = "dev:alice";

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

async fn owner_decision(pg: &support::Pg, tenant: conveyor_domain::TenantId) -> Uuid {
    let id = Uuid::now_v7();
    let mut tx = begin_scoped(&pg.owner, tenant)
        .await
        .expect("scope decision");
    sqlx::query(
        "INSERT INTO document (id, tenant_id, kind, title, status, category, body, publishable,
                               published_at)
         VALUES ($1, $2, 'document', 'Owner decision — retire toolkit', 'active',
                 'decision', 'owner decision', true, now())",
    )
    .bind(id)
    .bind(tenant.as_uuid())
    .execute(&mut *tx)
    .await
    .expect("insert decision");
    tx.commit().await.expect("commit decision");
    id
}

/// One toolkit referenced by a durable job binding (via a job-scoped tool_binding) and a
/// published job release with an active job binding.
struct InUse {
    pg: support::Pg,
    running: support::Running,
    seeded: support::Seeded,
    toolkit_id: Uuid,
    tool_binding_id: Uuid,
    job_binding_id: Uuid,
    release_id: Uuid,
}

async fn in_use_fixture() -> InUse {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    let (toolkit_id, tool_binding_id, job_binding_id, release_id) = {
        let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
            .await
            .expect("scope fixture");
        let industry = industry_create_tx(
            &mut tx,
            seeded.tenant,
            &NewIndustry {
                key: "software".to_owned(),
                name: "Software".to_owned(),
                meta: json!({}),
            },
        )
        .await
        .expect("industry");
        let department = conveyor_store::actions::department_create(
            &mut tx,
            seeded.tenant,
            &conveyor_store::actions::NewDepartment {
                name: "delivery",
                parent_id: None,
                industry_id: Some(industry.id),
                ordinal: Some(1),
                is_primary: true,
            },
        )
        .await
        .expect("department");
        let job = job_create_tx(
            &mut tx,
            seeded.tenant,
            &NewJob {
                job_key: "in_use_job".to_owned(),
                industry_id: industry.id,
                family: "engineering".to_owned(),
                title: "In-use job".to_owned(),
                status: "active".to_owned(),
                definition: json!({"charter": "prove in-use retirement"}),
                meta: json!({}),
                departments: vec![PlacementIn {
                    department_id: department.id,
                    ordinal: 1,
                    is_primary: true,
                }],
            },
        )
        .await
        .expect("job");
        let release = job_release_publish_tx(&mut tx, seeded.tenant, job.id)
            .await
            .expect("release");
        let (capability,): (Uuid,) = sqlx::query_as(
            "INSERT INTO capability (tenant_id, code, label, status)
             VALUES ($1, 'cap.in_use', 'In use', 'active') RETURNING id",
        )
        .bind(seeded.tenant.as_uuid())
        .fetch_one(&mut *tx)
        .await
        .expect("capability");
        let allowed: Vec<String> = Vec::new();
        let (agent,): (Uuid,) = sqlx::query_as(
            "INSERT INTO capability_agent
                 (tenant_id, capability_id, key, role, status, model_ref, prompt_ref,
                  allowed_actions, max_iterations, timeout_secs)
             VALUES ($1, $2, 'in_use', 'tool_agent', 'active', 'router/medium',
                     'agent@1', $3, 3, 60)
             RETURNING id",
        )
        .bind(seeded.tenant.as_uuid())
        .bind(capability)
        .bind(&allowed)
        .fetch_one(&mut *tx)
        .await
        .expect("agent");
        let binding = job_binding_create_tx(
            &mut tx,
            seeded.tenant,
            &NewBinding {
                job_id: job.id,
                release_id: release.id,
                executor_kind: ExecutorKind::internal_agent(),
                process_id: None,
                capability_agent_id: Some(agent),
                capability_id: Some(capability),
                meta: json!({"limits": {"cost_budget_usd": 1.0}}),
                status: BindingStatus::Active,
            },
            &Registry::builtin(),
        )
        .await
        .expect("active job binding");
        let toolkit_id: Uuid = sqlx::query_scalar(
            "INSERT INTO toolkit (tenant_id, key, toolkit_version, title, service, auth_adapter,
                                  owner, status)
             VALUES ($1, 'in_use_toolkit', 1, 'In-use toolkit', 'in_use_service', 'none',
                     'platform', 'published')
             RETURNING id",
        )
        .bind(seeded.tenant.as_uuid())
        .fetch_one(&mut *tx)
        .await
        .expect("toolkit");
        sqlx::query(
            "INSERT INTO tool (tenant_id, toolkit_id, key, input_schema, effect, timeout_secs,
                               handler_action, status)
             VALUES ($1, $2, 'probe', '{\"type\":\"object\"}'::jsonb, 'read', 30,
                     'fixtures.read', 'published')",
        )
        .bind(seeded.tenant.as_uuid())
        .bind(toolkit_id)
        .execute(&mut *tx)
        .await
        .expect("tool");
        let tool_binding_id: Uuid = sqlx::query_scalar(
            "INSERT INTO tool_binding (tenant_id, job_binding_id, toolkit_id, effect_ceiling, enabled)
             VALUES ($1, $2, $3, 'read', true)
             RETURNING id",
        )
        .bind(seeded.tenant.as_uuid())
        .bind(binding.id)
        .bind(toolkit_id)
        .fetch_one(&mut *tx)
        .await
        .expect("job-scoped tool binding");
        tx.commit().await.expect("commit fixture");
        (toolkit_id, tool_binding_id, binding.id, release.id)
    };

    InUse {
        pg,
        running,
        seeded,
        toolkit_id,
        tool_binding_id,
        job_binding_id,
        release_id,
    }
}

// @verify=MECH.2.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn in_use_retirement_refused_naming_referrer() {
    let f = in_use_fixture().await;
    let decision = owner_decision(&f.pg, f.seeded.tenant).await;

    let (toolkit_status, toolkit_version): (String, i64) =
        sqlx::query_as("SELECT status, version FROM toolkit WHERE tenant_id = $1 AND id = $2")
            .bind(f.seeded.tenant_id)
            .bind(f.toolkit_id)
            .fetch_one(&f.pg.super_pool)
            .await
            .expect("toolkit row before retire");
    let (tool_binding_enabled, tool_binding_version): (bool, i64) = sqlx::query_as(
        "SELECT enabled, version FROM tool_binding WHERE tenant_id = $1 AND id = $2",
    )
    .bind(f.seeded.tenant_id)
    .bind(f.tool_binding_id)
    .fetch_one(&f.pg.super_pool)
    .await
    .expect("tool binding row before retire");
    let (release_status, release_version): (String, i64) =
        sqlx::query_as("SELECT status, version FROM job_release WHERE tenant_id = $1 AND id = $2")
            .bind(f.seeded.tenant_id)
            .bind(f.release_id)
            .fetch_one(&f.pg.super_pool)
            .await
            .expect("release row before retire");

    // Retiring the toolkit: referenced by the durable job-scoped binding.
    let (status, body) = f
        .running
        .invoke(
            "tools.retire",
            TOKEN,
            json!({"toolkit_key": "in_use_toolkit", "decision_ref": decision}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "a referenced toolkit is refused: {body}");
    assert_eq!(body["type"], "in_use", "{body}");
    assert!(
        body.to_string()
            .contains(&format!("binding {}", f.tool_binding_id)),
        "the toolkit refusal names the binding that references it: {body}"
    );

    // Retiring the release: referenced by the active job binding.
    let (status, body) = f
        .running
        .invoke(
            "job_releases.retire",
            TOKEN,
            json!({"id": f.release_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "a referenced release is refused: {body}");
    assert_eq!(body["type"], "in_use", "{body}");
    assert!(
        body.to_string()
            .contains(&format!("binding {}", f.job_binding_id)),
        "the release refusal names the binding that references it: {body}"
    );

    // Both rows are unchanged.
    let (after_toolkit_status, after_toolkit_version): (String, i64) =
        sqlx::query_as("SELECT status, version FROM toolkit WHERE tenant_id = $1 AND id = $2")
            .bind(f.seeded.tenant_id)
            .bind(f.toolkit_id)
            .fetch_one(&f.pg.super_pool)
            .await
            .expect("toolkit row after retire");
    assert_eq!(after_toolkit_status, toolkit_status);
    assert_eq!(after_toolkit_version, toolkit_version);
    let (after_enabled, after_tool_binding_version): (bool, i64) = sqlx::query_as(
        "SELECT enabled, version FROM tool_binding WHERE tenant_id = $1 AND id = $2",
    )
    .bind(f.seeded.tenant_id)
    .bind(f.tool_binding_id)
    .fetch_one(&f.pg.super_pool)
    .await
    .expect("tool binding row after retire");
    assert_eq!(after_enabled, tool_binding_enabled);
    assert_eq!(after_tool_binding_version, tool_binding_version);
    let (after_release_status, after_release_version): (String, i64) =
        sqlx::query_as("SELECT status, version FROM job_release WHERE tenant_id = $1 AND id = $2")
            .bind(f.seeded.tenant_id)
            .bind(f.release_id)
            .fetch_one(&f.pg.super_pool)
            .await
            .expect("release row after retire");
    assert_eq!(after_release_status, release_status);
    assert_eq!(after_release_version, release_version);

    f.running.shutdown().await;
}

// @verify=MECH.2.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn retire_is_terminal_tears_down_and_hides() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    // An unreferenced authoring asset drafted through the real action surface.
    let (status, body) = running
        .invoke(
            "authoring.intake",
            TOKEN,
            json!({"brief": "Retire an unreferenced asset", "sources": []}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let intake_id = output(&body)["id"]
        .as_str()
        .and_then(|raw| Uuid::parse_str(raw).ok())
        .expect("intake id");
    let (status, body) = running
        .invoke(
            "authoring.draft",
            TOKEN,
            json!({
                "intake_id": intake_id,
                "kind": "knowledge_pack",
                "key": "retire_me",
                "payload": {"title": "Retire me"},
                "depends_on": [],
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let asset_id = output(&body)["id"]
        .as_str()
        .and_then(|raw| Uuid::parse_str(raw).ok())
        .expect("asset id");
    let version_before = output(&body)["version"].as_i64().expect("asset version");

    // Stored source secrets owned by the asset.
    let (secret_one, secret_two) = {
        let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
            .await
            .expect("scope secrets");
        let one = conveyor_store::authoring_retire::store_asset_secret_tx(
            &mut tx,
            seeded.tenant,
            asset_id,
            "authoring-source-token-1",
            b"source-secret-material-1",
        )
        .await
        .expect("first source secret");
        let two = conveyor_store::authoring_retire::store_asset_secret_tx(
            &mut tx,
            seeded.tenant,
            asset_id,
            "authoring-source-token-2",
            b"source-secret-material-2",
        )
        .await
        .expect("second source secret");
        tx.commit().await.expect("commit secrets");
        (one, two)
    };
    let secret_count_before: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM secret
          WHERE tenant_id = $1 AND (scope = $2 OR id = ANY($3))",
    )
    .bind(seeded.tenant_id)
    .bind(format!("authoring_asset:{asset_id}"))
    .bind(vec![secret_one, secret_two])
    .fetch_one(&pg.super_pool)
    .await
    .expect("count source secrets");
    assert_eq!(secret_count_before, 2, "two stored source secrets exist");

    // Retire: archived, secrets gone, audit event recorded.
    let (status, body) = running
        .invoke(
            "authoring.retire",
            TOKEN,
            json!({"id": asset_id, "reason": "unreferenced draft"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "the unreferenced asset retires: {body}");
    assert_eq!(output(&body)["status"], "archived", "{body}");
    assert_eq!(output(&body)["secrets_deleted"], 2, "{body}");
    assert_eq!(
        output(&body)["meta"]["retirement"]["reason"],
        "unreferenced draft",
        "{body}"
    );

    let (row_status, row_version, archived_at_set, meta): (String, i64, bool, Value) =
        sqlx::query_as(
            "SELECT status, version, archived_at IS NOT NULL, meta
               FROM authoring_asset WHERE tenant_id = $1 AND id = $2",
        )
        .bind(seeded.tenant_id)
        .bind(asset_id)
        .fetch_one(&pg.super_pool)
        .await
        .expect("archived asset row");
    assert_eq!(row_status, "archived");
    assert_eq!(row_version, version_before + 1);
    assert!(archived_at_set, "archived_at is stamped");
    assert_eq!(meta["retirement"]["reason"], "unreferenced draft");

    let secrets_left: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM secret
          WHERE tenant_id = $1
            AND (scope = $2
                 OR id IN (SELECT secret_id FROM authoring_asset_secret
                            WHERE tenant_id = $1 AND asset_id = $3))",
    )
    .bind(seeded.tenant_id)
    .bind(format!("authoring_asset:{asset_id}"))
    .bind(asset_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("count remaining secrets");
    assert_eq!(secrets_left, 0, "no secret material is left behind");
    let links_left: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM authoring_asset_secret
          WHERE tenant_id = $1 AND asset_id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(asset_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("count remaining links");
    assert_eq!(
        links_left, 0,
        "the secret links are torn down with the secrets"
    );

    let audit_rows: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM audit_event
          WHERE tenant_id = $1 AND action = 'authoring.retire' AND status = 'ok'
            AND resource_id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(asset_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("count audit events");
    assert!(audit_rows >= 1, "the retirement audit event remains");

    // A later get returns 404.
    let (status, body) = running
        .invoke(
            "authoring.asset_get",
            TOKEN,
            json!({"id": asset_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 404, "an archived asset reads as 404: {body}");

    // A later update is refused (the asset is terminal): review refuses, and a second retire
    // is the typed invalid_state/terminal refusal.
    let (status, body) = running
        .invoke(
            "authoring.review",
            TOKEN,
            json!({"asset_id": asset_id, "approval_id": Uuid::now_v7()}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(
        status, 409,
        "a later update of an archived asset is refused: {body}"
    );
    assert!(
        body.to_string().contains("archived"),
        "the refusal names the archived status: {body}"
    );
    let (status, body) = running
        .invoke(
            "authoring.retire",
            TOKEN,
            json!({"id": asset_id, "reason": "again"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "a second retirement is refused: {body}");
    assert_eq!(body["type"], "invalid_state", "{body}");
    assert!(
        body.to_string().contains("terminal"),
        "the refusal says retirement is terminal: {body}"
    );

    running.shutdown().await;
}
