//! `migrate --reconcile-process-catalogue`: CLI contract and the server wrapper (conveyor#3077).

#[path = "common/mod.rs"]
mod common;

use std::process::Command;

use uuid::Uuid;

/// @verify=SEEDRECON.5 — the migrate help names `--reconcile-process-catalogue`, and the flag
/// requires an explicit `--tenant`.
#[test]
fn migrate_help_names_reconcile_and_it_requires_tenant() {
    let binary = env!("CARGO_BIN_EXE_conveyor");

    let help = Command::new(binary)
        .args(["migrate", "--help"])
        .output()
        .expect("run conveyor migrate --help");
    assert!(
        help.status.success(),
        "migrate --help failed: {}",
        String::from_utf8_lossy(&help.stderr)
    );
    let stdout = String::from_utf8_lossy(&help.stdout);
    assert!(
        stdout.contains("--reconcile-process-catalogue"),
        "help must name --reconcile-process-catalogue: {stdout}"
    );

    let refused = Command::new(binary)
        .args(["migrate", "--reconcile-process-catalogue"])
        .output()
        .expect("run conveyor migrate without --tenant");
    assert!(
        !refused.status.success(),
        "--reconcile-process-catalogue without --tenant must be refused"
    );
    let stderr = String::from_utf8_lossy(&refused.stderr);
    assert!(
        stderr.contains("--tenant"),
        "the refusal names the required --tenant: {stderr}"
    );
}

/// @verify=SEEDRECON.6 — the server wrapper reconciles only the named tenant, is idempotent, and
/// the default `seed_process_catalogue` install stays idempotent after reconciliation.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn reconcile_process_catalogue_wrapper_is_tenant_scoped_and_idempotent() {
    let db = common::TestDb::fresh().await;
    conveyor_store::seed::dev(&db.owner)
        .await
        .expect("dev tenants");
    for slug in ["dev-a", "dev-b"] {
        conveyor_server::seed::seed_process_catalogue(&db.owner, Some(slug))
            .await
            .expect("install the process catalogue");
    }
    let tenant_a: Uuid = sqlx::query_scalar("SELECT id FROM tenant WHERE slug = 'dev-a'")
        .fetch_one(&db.super_pool)
        .await
        .expect("dev-a id");
    let tenant_b: Uuid = sqlx::query_scalar("SELECT id FROM tenant WHERE slug = 'dev-b'")
        .fetch_one(&db.super_pool)
        .await
        .expect("dev-b id");

    let stale_definition = serde_json::json!({
        "schema": 1,
        "nodes": [{"id": "stale", "kind": "action", "action": "cards.get"}],
        "edges": [],
    });
    sqlx::query(
        "UPDATE workflow SET definition = $3
          WHERE tenant_id = $1 AND key = $2 AND status = 'published'",
    )
    .bind(tenant_a)
    .bind("flow.card-brief")
    .bind(&stale_definition)
    .execute(&db.super_pool)
    .await
    .expect("stale workflow on dev-a");
    sqlx::query(
        "UPDATE process_step SET input_template = $3
          WHERE tenant_id = $1
            AND process_id = (SELECT id FROM process
                               WHERE tenant_id = $1 AND key = $2
                                 AND status = 'published')
            AND position = 1",
    )
    .bind(tenant_a)
    .bind("development_bug_fix.READY")
    .bind(serde_json::json!({"stale": true}))
    .execute(&db.super_pool)
    .await
    .expect("stale process step on dev-a");

    let counts = conveyor_server::seed::reconcile_process_catalogue(&db.owner, "dev-a")
        .await
        .expect("reconcile dev-a");
    assert_eq!(counts.workflows, 1, "one workflow version published");
    assert_eq!(counts.processes, 1, "one process version published");

    let workflow_versions = |tenant: Uuid| {
        let pool = db.super_pool.clone();
        async move {
            sqlx::query_scalar::<_, i64>(
                "SELECT count(*) FROM workflow
                  WHERE tenant_id = $1 AND key = 'flow.card-brief'",
            )
            .bind(tenant)
            .fetch_one(&pool)
            .await
            .expect("count workflow versions")
        }
    };
    let process_versions = |tenant: Uuid| {
        let pool = db.super_pool.clone();
        async move {
            sqlx::query_scalar::<_, i64>(
                "SELECT count(*) FROM process
                  WHERE tenant_id = $1 AND key = 'development_bug_fix.READY'",
            )
            .bind(tenant)
            .fetch_one(&pool)
            .await
            .expect("count process versions")
        }
    };
    assert_eq!(workflow_versions(tenant_a).await, 2);
    assert_eq!(workflow_versions(tenant_b).await, 1, "dev-b untouched");
    assert_eq!(process_versions(tenant_a).await, 2);
    assert_eq!(process_versions(tenant_b).await, 1, "dev-b untouched");

    let published_a: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM workflow
          WHERE tenant_id = $1 AND key = 'flow.card-brief' AND status = 'published'",
    )
    .bind(tenant_a)
    .fetch_one(&db.super_pool)
    .await
    .expect("published workflow count");
    assert_eq!(published_a, 1, "exactly one published version remains");

    let again = conveyor_server::seed::reconcile_process_catalogue(&db.owner, "dev-a")
        .await
        .expect("second reconcile");
    assert_eq!(
        again,
        conveyor_store::process_seed::SeedCounts::default(),
        "a second reconcile is a no-op"
    );

    let installed = conveyor_server::seed::seed_process_catalogue(&db.owner, Some("dev-a"))
        .await
        .expect("default install still runs");
    let (_, counts) = installed
        .into_iter()
        .find(|(slug, _)| slug == "dev-a")
        .expect("dev-a install result");
    assert_eq!(counts.processes, 0, "default install skips published keys");
    assert_eq!(counts.workflows, 0, "default install skips published keys");
    assert_eq!(counts.maps, 0, "default install skips published maps");
}
