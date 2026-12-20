//! `conveyor admin install` — a fresh tenant from one command (S14 P5).
//!
//! The command must create the tenant's local rows (tenant, first admin, membership), import
//! the catalogue and the default process catalogue, arm the manifest's schedules through the
//! real action engine, and converge on a second run: same tenant id, nothing re-created, no
//! duplicate schedule.

#[path = "common/mod.rs"]
mod common;

use std::collections::BTreeSet;

use conveyor_server::admin::action::ActionCaller;
use conveyor_server::admin::install::{
    InstallArgs, InstallError, run, verify_default_schedules, verify_tenant_catalogue,
};
use conveyor_store as store;
use conveyor_store::schedule::DEFAULT_SCHEDULES;

fn manifest() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../seed/tenant-install.json")
        .canonicalize()
        .expect("the checked-in install manifest")
}

fn args<'a>(slug: &'a str) -> InstallArgs<'a> {
    InstallArgs {
        slug,
        name: "Install test tenant",
        admin_email: "install-admin@example.test",
        admin_name: "Install Admin",
        tenant_id: None,
        manifest: Some(manifest()),
    }
}

async fn schedule_rows(pool: &sqlx::PgPool, tenant: store::TenantId) -> Vec<(String, String)> {
    sqlx::query_as::<_, (String, String)>(
        "SELECT kind, name FROM schedule WHERE tenant_id = $1 ORDER BY kind, name",
    )
    .bind(tenant.as_uuid())
    .fetch_all(pool)
    .await
    .expect("read the tenant's schedules")
}

#[tokio::test]
async fn a_fresh_tenant_is_installed_and_a_second_run_converges() {
    let db = common::TestDb::fresh().await;
    let pool = &db.super_pool;

    let first = run(pool, &args("install-a"), "conveyor")
        .await
        .expect("the first install");

    // The tenant, its admin and the membership exist under the slug.
    let tenant = store::tenants::id_by_slug(pool, "install-a")
        .await
        .expect("look up the tenant")
        .expect("the tenant exists");
    assert_eq!(tenant.as_uuid(), first.tenant_id);
    let admin_email: Option<String> =
        sqlx::query_scalar("SELECT email FROM app_user WHERE id = $1")
            .bind(first.admin_user_id)
            .fetch_one(pool)
            .await
            .expect("the admin row");
    assert_eq!(admin_email.as_deref(), Some("install-admin@example.test"));
    let admin_role: Option<String> =
        sqlx::query_scalar("SELECT role FROM membership WHERE tenant_id = $1 AND user_id = $2")
            .bind(tenant.as_uuid())
            .bind(first.admin_user_id)
            .fetch_optional(pool)
            .await
            .expect("the membership");
    assert_eq!(admin_role.as_deref(), Some("admin"));

    // The catalogue and the process catalogue are content, so a fresh tenant owns some.
    assert!(
        first.processes > 0,
        "the default process catalogue installs processes: {first:?}"
    );
    assert!(first.sops > 0, "the processes carry their SOPs: {first:?}");
    assert!(!first.schedules.is_empty(), "the manifest arms schedules");

    // The tenant owns every default schedule as well as the manifest's entries; the manifest's
    // three kinds are default kinds, so they converge onto the same rows.
    let mut expected: BTreeSet<String> = DEFAULT_SCHEDULES
        .iter()
        .map(|(kind, _)| (*kind).to_owned())
        .collect();
    for kind in &first.schedules {
        expected.insert(kind.clone());
    }
    let reported_defaults: BTreeSet<String> = first.default_schedules.iter().cloned().collect();
    let all_defaults: BTreeSet<String> = DEFAULT_SCHEDULES
        .iter()
        .map(|(kind, _)| (*kind).to_owned())
        .collect();
    assert_eq!(
        reported_defaults, all_defaults,
        "install reports every default schedule: {first:?}"
    );

    // The schedules are tenant-scoped rows, not a manifest claim.
    let caller = ActionCaller::new(pool, tenant, "conveyor")
        .await
        .expect("the tenant's service actor");
    let listed = caller
        .call("schedules.list", serde_json::json!({}), None)
        .await
        .expect("schedules.list");
    let rows = listed.as_array().cloned().unwrap_or_default();
    assert_eq!(
        rows.len(),
        expected.len(),
        "one row per default and manifest schedule: {listed}"
    );
    for kind in &expected {
        assert!(
            rows.iter()
                .any(|row| row.get("kind").and_then(serde_json::Value::as_str) == Some(kind)),
            "the schedule {kind} is installed: {listed}"
        );
    }

    // The second run converges: same tenant, nothing re-created, same schedule count.
    let second = run(pool, &args("install-a"), "conveyor")
        .await
        .expect("the second install");
    assert_eq!(
        second.tenant_id, first.tenant_id,
        "the slug resolves to the same id"
    );
    assert_eq!(second.processes, 0, "a second run creates no process");
    assert_eq!(second.sops, 0, "a second run creates no SOP");
    assert_eq!(second.agents, 0, "a second run creates no agent");
    assert_eq!(second.maps, 0, "a second run creates no map");
    assert_eq!(second.default_schedules, first.default_schedules);
    assert_eq!(second.schedules, first.schedules);

    let listed = caller
        .call("schedules.list", serde_json::json!({}), None)
        .await
        .expect("schedules.list after the second run");
    assert_eq!(
        listed.as_array().map(Vec::len),
        Some(expected.len()),
        "no duplicate schedule on a second run: {listed}"
    );
}

/// @verify=TS10.2 — a second install is idempotent: no schedule duplicated, count unchanged.
#[tokio::test]
async fn install_schedules_idempotent() {
    let db = common::TestDb::fresh().await;
    let pool = &db.super_pool;

    let first = run(pool, &args("install-idempotent"), "conveyor")
        .await
        .expect("the first install");
    let tenant = store::tenants::id_by_slug(pool, "install-idempotent")
        .await
        .expect("look up the tenant")
        .expect("the tenant exists");

    let before = schedule_rows(pool, tenant).await;
    assert_eq!(
        before.len(),
        DEFAULT_SCHEDULES.len(),
        "the tenant owns every default schedule (the manifest kinds overlap them): {before:?}"
    );

    let second = run(pool, &args("install-idempotent"), "conveyor")
        .await
        .expect("the second install");
    assert_eq!(second.tenant_id, first.tenant_id);
    let after = schedule_rows(pool, tenant).await;
    assert_eq!(
        after, before,
        "the second install duplicates no schedule row and changes no count"
    );
    assert_eq!(second.default_schedules, first.default_schedules);
    assert_eq!(second.schedules, first.schedules);
}

/// @verify=TS10.3 — install verification fails naming a missing default schedule.
#[tokio::test]
async fn install_verifies_missing_schedule() {
    let db = common::TestDb::fresh().await;
    let pool = &db.super_pool;

    run(pool, &args("install-verify"), "conveyor")
        .await
        .expect("the install");
    let tenant = store::tenants::id_by_slug(pool, "install-verify")
        .await
        .expect("look up the tenant")
        .expect("the tenant exists");
    verify_default_schedules(pool, tenant)
        .await
        .expect("a complete install verifies");

    // Remove one default schedule, as an operator edit or a failed step might leave it.
    let missing_kind = "licence.sync";
    let removed =
        sqlx::query("DELETE FROM schedule WHERE tenant_id = $1 AND kind = $2 AND name = $2")
            .bind(tenant.as_uuid())
            .bind(missing_kind)
            .execute(pool)
            .await
            .expect("delete one default schedule")
            .rows_affected();
    assert_eq!(removed, 1, "the default schedule row was removed");

    let error = verify_default_schedules(pool, tenant)
        .await
        .expect_err("verification must fail on a missing default schedule");
    let message = error.to_string();
    assert!(
        message.contains(missing_kind),
        "the error names the missing kind {missing_kind}: {message}"
    );
    match error {
        InstallError::MissingSchedules { kinds } => {
            assert_eq!(
                kinds,
                vec![missing_kind],
                "only the removed kind is missing"
            )
        }
        other => panic!("expected MissingSchedules, got {other:?}"),
    }
}

/// @verify=TR.2
#[tokio::test]
async fn install_verifies_missing_catalogue() {
    let db = common::TestDb::fresh().await;
    let pool = &db.super_pool;

    run(pool, &args("install-catalogue"), "conveyor")
        .await
        .expect("the install");
    let tenant = store::tenants::id_by_slug(pool, "install-catalogue")
        .await
        .expect("look up the tenant")
        .expect("the tenant exists");
    verify_tenant_catalogue(pool, tenant)
        .await
        .expect("a complete install verifies its catalogue");

    // Remove the published process catalogue, as an operator edit or a failed step might leave
    // it: retire every published process (a delete would trip the process_step foreign key).
    let removed = sqlx::query(
        "UPDATE process SET status = 'retired' WHERE tenant_id = $1 AND status = 'published'",
    )
    .bind(tenant.as_uuid())
    .execute(pool)
    .await
    .expect("remove the published processes")
    .rows_affected();
    assert!(
        removed > 0,
        "the installed tenant had published processes to remove"
    );

    let error = verify_tenant_catalogue(pool, tenant)
        .await
        .expect_err("verification must fail on a missing process catalogue");
    let message = error.to_string();
    assert!(
        message.contains("process_catalogue"),
        "the error names the process-catalogue gap: {message}"
    );
    match error {
        InstallError::MissingCatalogue { gaps } => {
            assert!(
                gaps.iter().any(|gap| gap == "process_catalogue"),
                "the process-catalogue gap is named: {gaps:?}"
            );
        }
        other => panic!("expected MissingCatalogue, got {other:?}"),
    }
}
