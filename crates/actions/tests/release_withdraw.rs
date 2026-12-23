//! #3356 P4 — withdrawable approved releases and the read-only conflict preview.
//!
//! MECH.4.1: a published release leaves the active list and the organisation snapshot when
//! withdrawn; applying it (binding create / run pin resolution) is the named `409
//! release_withdrawn` refusal and changes nothing.
//!
//! MECH.4.2: `job_releases.preview_conflicts` runs the shared deterministic pin-conflict
//! detector inside a `SET TRANSACTION READ ONLY` transaction, reports the identical conflicts
//! the apply/cut path refuses with, and writes nothing.
//!
//! Delivery mapping: conveyor has no separate "cut" release model. The immutable compiled
//! release with pins and bindings is `job_release`; cutting is publish (`job_releases.publish`),
//! applying is bind (`job_bindings.create`) and run pin resolution (`resolve_binding_pin_tx`),
//! and the active listing is `job_releases.list` plus the organisation snapshot's `releases`.
//!
//! `cargo test -p conveyor-actions --test release_withdraw -- --test-threads=1`.

use crate::support;

use conveyor_domain::TenantId;
use conveyor_domain::executor::{ExecutorKind, Registry};
use conveyor_domain::organisation::{BindingStatus, release_hash};
use conveyor_store::begin_scoped;
use conveyor_store::begin_scoped_read_only;
use conveyor_store::organisation::{
    NewBinding, NewIndustry, NewJob, OrganisationStoreError, PlacementIn, industry_create_tx,
    job_binding_create_tx, job_create_tx, job_release_publish_tx, resolve_binding_pin_tx,
};
use serde_json::{Value, json};
use uuid::Uuid;

const TOKEN: &str = "dev:alice";

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

struct JobFixture {
    pg: support::Pg,
    seeded: support::Seeded,
    job: Uuid,
    release: Uuid,
    release_version: i64,
}

async fn active_job_with_release() -> JobFixture {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let (job, release, release_version) = {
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
                job_key: "withdraw_job".to_owned(),
                industry_id: industry.id,
                family: "engineering".to_owned(),
                title: "Withdraw job".to_owned(),
                status: "active".to_owned(),
                definition: json!({"charter": "prove withdrawal and preview"}),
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
        let release_version = release.version;
        tx.commit().await.expect("commit fixture");
        (job.id, release.id, release_version)
    };
    JobFixture {
        pg,
        seeded,
        job,
        release,
        release_version,
    }
}

async fn snapshot_release_ids(pg: &support::Pg, tenant: TenantId) -> Vec<String> {
    let mut tx = begin_scoped_read_only(&pg.runtime, tenant)
        .await
        .expect("scope snapshot read");
    let snapshot = conveyor_store::organisation::organisation_json_tx(&mut tx, tenant)
        .await
        .expect("organisation snapshot");
    let _ = tx.rollback().await;
    snapshot["releases"]
        .as_array()
        .expect("the snapshot carries releases")
        .iter()
        .filter_map(|row| row["id"].as_str().map(str::to_owned))
        .collect()
}

// @verify=MECH.4.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn withdrawn_release_leaves_lists_and_refuses_apply() {
    let mut f = active_job_with_release().await;
    let running = support::Running::start(&f.pg).await;

    // An active binding pinned before the withdrawal, so the run-start path has a live pin to
    // apply after the release leaves the active surface.
    let (binding_id, binding_hash) = {
        let mut tx = begin_scoped(&f.pg.runtime, f.seeded.tenant)
            .await
            .expect("scope binding fixture");
        let (capability,): (Uuid,) = sqlx::query_as(
            "INSERT INTO capability (tenant_id, code, label, status)
             VALUES ($1, 'cap.withdraw', 'Withdraw', 'active') RETURNING id",
        )
        .bind(f.seeded.tenant.as_uuid())
        .fetch_one(&mut *tx)
        .await
        .expect("capability");
        let allowed: Vec<String> = Vec::new();
        let (agent,): (Uuid,) = sqlx::query_as(
            "INSERT INTO capability_agent
                 (tenant_id, capability_id, key, role, status, model_ref, prompt_ref,
                  allowed_actions, max_iterations, timeout_secs)
             VALUES ($1, $2, 'withdraw', 'tool_agent', 'active', 'router/medium',
                     'agent@1', $3, 3, 60)
             RETURNING id",
        )
        .bind(f.seeded.tenant.as_uuid())
        .bind(capability)
        .bind(&allowed)
        .fetch_one(&mut *tx)
        .await
        .expect("agent");
        let binding = job_binding_create_tx(
            &mut tx,
            f.seeded.tenant,
            &NewBinding {
                job_id: f.job,
                release_id: f.release,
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
        .expect("active binding");
        tx.commit().await.expect("commit binding fixture");
        (binding.id, binding.release_hash)
    };

    // The published release appears in the active list and the organisation snapshot.
    let (status, body) = running
        .invoke(
            "job_releases.list",
            TOKEN,
            json!({"job_id": f.job}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let listed = output(&body).as_array().expect("releases list");
    assert!(
        listed
            .iter()
            .any(|row| row["id"] == json!(f.release.to_string()) && row["status"] == "published"),
        "the release is active before withdrawal: {body}"
    );
    assert!(
        snapshot_release_ids(&f.pg, f.seeded.tenant)
            .await
            .contains(&f.release.to_string()),
        "the organisation snapshot carries the active release"
    );

    // Withdraw it.
    let (status, body) = running
        .invoke(
            "job_releases.withdraw",
            TOKEN,
            json!({
                "id": f.release,
                "version": f.release_version,
                "reason": "withdrawn after the incident review",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "the release withdraws: {body}");
    assert_eq!(output(&body)["status"], "withdrawn", "{body}");
    assert_eq!(
        output(&body)["withdrawn_reason"],
        "withdrawn after the incident review",
        "{body}"
    );
    assert!(
        output(&body)["withdrawn_at"].is_string(),
        "withdrawn_at is stamped: {body}"
    );
    f.release_version = output(&body)["version"]
        .as_i64()
        .expect("withdrawn version");

    let (db_status, db_reason, db_at): (String, Option<String>, bool) = sqlx::query_as(
        "SELECT status, withdrawn_reason, withdrawn_at IS NOT NULL
           FROM job_release WHERE tenant_id = $1 AND id = $2",
    )
    .bind(f.seeded.tenant_id)
    .bind(f.release)
    .fetch_one(&f.pg.super_pool)
    .await
    .expect("withdrawn release row");
    assert_eq!(db_status, "withdrawn");
    assert_eq!(
        db_reason.as_deref(),
        Some("withdrawn after the incident review")
    );
    assert!(db_at, "withdrawn_at is stored");

    // It leaves the active list and the snapshot.
    let (status, body) = running
        .invoke(
            "job_releases.list",
            TOKEN,
            json!({"job_id": f.job}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert!(
        !output(&body)
            .as_array()
            .expect("releases list")
            .iter()
            .any(|row| row["id"] == json!(f.release.to_string())),
        "the withdrawn release leaves the active list: {body}"
    );
    assert!(
        !snapshot_release_ids(&f.pg, f.seeded.tenant)
            .await
            .contains(&f.release.to_string()),
        "the withdrawn release leaves the organisation snapshot"
    );

    // Applying it: binding create is refused `409 release_withdrawn` and writes nothing.
    let bindings_before: i64 =
        sqlx::query_scalar("SELECT count(*) FROM job_binding WHERE tenant_id = $1 AND job_id = $2")
            .bind(f.seeded.tenant_id)
            .bind(f.job)
            .fetch_one(&f.pg.super_pool)
            .await
            .expect("count bindings before");
    let approvals_before: i64 =
        sqlx::query_scalar("SELECT count(*) FROM approval WHERE tenant_id = $1")
            .bind(f.seeded.tenant_id)
            .fetch_one(&f.pg.super_pool)
            .await
            .expect("count approvals before");

    let (status, body) = running
        .invoke(
            "job_bindings.create",
            TOKEN,
            json!({
                "job_id": f.job,
                "release_id": f.release,
                "executor_kind": "internal_agent",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(
        status, 409,
        "applying a withdrawn release is refused: {body}"
    );
    assert_eq!(body["type"], "release_withdrawn", "{body}");

    let bindings_after: i64 =
        sqlx::query_scalar("SELECT count(*) FROM job_binding WHERE tenant_id = $1 AND job_id = $2")
            .bind(f.seeded.tenant_id)
            .bind(f.job)
            .fetch_one(&f.pg.super_pool)
            .await
            .expect("count bindings after");
    assert_eq!(bindings_after, bindings_before, "no binding row was added");
    let approvals_after: i64 =
        sqlx::query_scalar("SELECT count(*) FROM approval WHERE tenant_id = $1")
            .bind(f.seeded.tenant_id)
            .fetch_one(&f.pg.super_pool)
            .await
            .expect("count approvals after");
    assert_eq!(approvals_after, approvals_before, "no gate was opened");

    // The run-start pin resolution refuses the same withdrawn release through the active
    // binding and writes nothing.
    {
        let mut tx = begin_scoped(&f.pg.runtime, f.seeded.tenant)
            .await
            .expect("scope run pin");
        let refused = resolve_binding_pin_tx(&mut tx, f.seeded.tenant, binding_id, None).await;
        match refused {
            Err(OrganisationStoreError::ReleaseWithdrawn { id }) => {
                assert_eq!(id, f.release, "the refusal names the withdrawn release");
            }
            other => panic!("run start must refuse the withdrawn release, got {other:?}"),
        }
        assert_eq!(
            binding_hash,
            sqlx::query_scalar::<_, String>(
                "SELECT release_hash FROM job_binding WHERE tenant_id = $1 AND id = $2"
            )
            .bind(f.seeded.tenant_id)
            .bind(binding_id)
            .fetch_one(&f.pg.super_pool)
            .await
            .expect("binding hash"),
            "the binding row is unchanged"
        );
        tx.rollback().await.expect("rollback run pin");
    }

    // The release row is unchanged by the refusals.
    let (status_after, version_after): (String, i64) =
        sqlx::query_as("SELECT status, version FROM job_release WHERE tenant_id = $1 AND id = $2")
            .bind(f.seeded.tenant_id)
            .bind(f.release)
            .fetch_one(&f.pg.super_pool)
            .await
            .expect("release row after refusals");
    assert_eq!(status_after, "withdrawn");
    assert_eq!(version_after, f.release_version);

    running.shutdown().await;
}

// @verify=MECH.4.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn preview_conflicts_read_only_matches_cut() {
    let f = active_job_with_release().await;
    let running = support::Running::start(&f.pg).await;

    // A release whose stored pin set conflicts: two values for one pin kind and a required
    // pin with no value, with valid anatomy so only the pin conflicts fire.
    let snapshot = json!({
        "job_key": "conflict_job",
        "title": "Conflict job",
        "family": "engineering",
        "industry": {"key": "software", "name": "Software"},
        "departments": [],
        "anatomy": {},
        "layer_values": [
            {
                "kind": "model_ref",
                "value": "router/fast",
                "required": false,
                "source": {"layer": "base"}
            },
            {
                "kind": "model_ref",
                "value": "router/deep",
                "required": false,
                "source": {"layer": "job", "job": "conflict_job"}
            },
            {
                "kind": "prompt_recipe",
                "value": null,
                "required": true,
                "source": {"layer": "base"}
            }
        ]
    });
    let hash = release_hash(&snapshot);
    let conflicting_release: Uuid = sqlx::query_scalar(
        "INSERT INTO job_release (tenant_id, job_id, release_hash, release_snapshot)
         VALUES ($1, $2, $3, $4)
         RETURNING id",
    )
    .bind(f.seeded.tenant_id)
    .bind(f.job)
    .bind(&hash)
    .bind(&snapshot)
    .fetch_one(&f.pg.super_pool)
    .await
    .expect("insert conflicting release");

    let (release_status_before, release_version_before, release_snapshot_before, updated_before): (
        String,
        i64,
        Value,
        chrono::DateTime<chrono::Utc>,
    ) = sqlx::query_as(
        "SELECT status, version, release_snapshot, updated_at
           FROM job_release WHERE tenant_id = $1 AND id = $2",
    )
    .bind(f.seeded.tenant_id)
    .bind(conflicting_release)
    .fetch_one(&f.pg.super_pool)
    .await
    .expect("release before preview");
    let release_count_before: i64 =
        sqlx::query_scalar("SELECT count(*) FROM job_release WHERE tenant_id = $1")
            .bind(f.seeded.tenant_id)
            .fetch_one(&f.pg.super_pool)
            .await
            .expect("count releases before");
    let binding_count_before: i64 =
        sqlx::query_scalar("SELECT count(*) FROM job_binding WHERE tenant_id = $1")
            .bind(f.seeded.tenant_id)
            .fetch_one(&f.pg.super_pool)
            .await
            .expect("count bindings before");

    // The read-only preview.
    let (status, body) = running
        .invoke(
            "job_releases.preview_conflicts",
            TOKEN,
            json!({"release_id": conflicting_release}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "the preview answers: {body}");
    assert_eq!(output(&body)["read_only"], true, "{body}");
    assert_eq!(
        output(&body)["release_id"],
        json!(conflicting_release.to_string()),
        "{body}"
    );
    assert_eq!(output(&body)["status"], "published", "{body}");
    let preview_conflicts = output(&body)["conflicts"]
        .as_array()
        .expect("the preview lists conflicts")
        .clone();
    assert_eq!(preview_conflicts.len(), 2, "{body}");
    assert_eq!(preview_conflicts[0]["kind"], "pin_mismatch", "{body}");
    assert_eq!(preview_conflicts[0]["pin"], "model_ref", "{body}");
    assert_eq!(
        preview_conflicts[1]["kind"], "required_pin_missing",
        "{body}"
    );
    assert_eq!(preview_conflicts[1]["pin"], "prompt_recipe", "{body}");

    // The apply/cut path refuses with the SAME conflicts.
    let (status, refused) = running
        .invoke(
            "job_bindings.create",
            TOKEN,
            json!({
                "job_id": f.job,
                "release_id": conflicting_release,
                "executor_kind": "internal_agent",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(
        status, 409,
        "the apply path refuses a conflicting release: {refused}"
    );
    assert_eq!(refused["type"], "release_pin_conflict", "{refused}");
    let refused_errors = refused["errors"].as_array().expect("refused errors");
    assert_eq!(
        refused_errors.len(),
        preview_conflicts.len(),
        "the apply path reports the same conflicts: {refused}"
    );
    for conflict in &preview_conflicts {
        assert!(
            refused_errors.iter().any(|error| {
                error["field"] == conflict["pin"]
                    && error["code"] == conflict["kind"]
                    && error["detail"] == conflict["detail"]
            }),
            "apply refusal is missing preview conflict {conflict}: {refused}"
        );
    }

    // Nothing changed: no release, binding or pin row was written or edited.
    let (release_status_after, release_version_after, release_snapshot_after, updated_after): (
        String,
        i64,
        Value,
        chrono::DateTime<chrono::Utc>,
    ) = sqlx::query_as(
        "SELECT status, version, release_snapshot, updated_at
           FROM job_release WHERE tenant_id = $1 AND id = $2",
    )
    .bind(f.seeded.tenant_id)
    .bind(conflicting_release)
    .fetch_one(&f.pg.super_pool)
    .await
    .expect("release after preview");
    assert_eq!(release_status_after, release_status_before);
    assert_eq!(release_version_after, release_version_before);
    assert_eq!(release_snapshot_after, release_snapshot_before);
    assert_eq!(
        updated_after, updated_before,
        "the release row was not touched"
    );
    let release_count_after: i64 =
        sqlx::query_scalar("SELECT count(*) FROM job_release WHERE tenant_id = $1")
            .bind(f.seeded.tenant_id)
            .fetch_one(&f.pg.super_pool)
            .await
            .expect("count releases after");
    assert_eq!(
        release_count_after, release_count_before,
        "no release row was added"
    );
    let binding_count_after: i64 =
        sqlx::query_scalar("SELECT count(*) FROM job_binding WHERE tenant_id = $1")
            .bind(f.seeded.tenant_id)
            .fetch_one(&f.pg.super_pool)
            .await
            .expect("count bindings after");
    assert_eq!(
        binding_count_after, binding_count_before,
        "the preview and refusal wrote no binding (pin) row"
    );

    running.shutdown().await;
}
