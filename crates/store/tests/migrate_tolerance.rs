// @verify=redo-669 — the tolerance table and boundary are re-proven at the package head (#1656 P6).
#![forbid(unsafe_code)]
//! The runtime migrator's applied-version tolerance (issue #669).
//!
//! `conveyor_domain::development::APPLIED_VERSION_RULES` is the one table the tolerance is
//! decided from: `runtime_migrator()` reads it, and this suite reads it to pin the two halves
//! an application-only rollback needs:
//!
//! * **tolerance** — a successful applied version the binary does not embed is tolerated, so
//!   the prior release starts against the newer schema (`RollbackBoundary::Application`);
//! * **refusal** — the fail-closed control (`MIGRATOR`) still returns `VersionMissing`, an
//!   edited embedded migration is still `VersionMismatch`, and a *failed* newer applied
//!   version is still `Dirty`: the tolerance covers completed migrations only.

#[path = "support/mod.rs"]
mod support;

use conveyor_domain::development::{
    APPLIED_VERSION_RULES, AppliedVersionCase, RollbackBoundary, applied_version_tolerated,
};
use sqlx::Connection;
use sqlx::migrate::MigrateError;

/// A version after the embedded set — one a hypothetical newer release applied and this binary
/// does not carry.
fn synthetic_version(offset: i64) -> i64 {
    conveyor_store::MIGRATOR
        .iter()
        .map(|migration| migration.version)
        .max()
        .expect("the embedded migration set is not empty")
        + 1_000
        + offset
}

async fn insert_applied(db: &support::TestDb, version: i64, success: bool, description: &str) {
    sqlx::query(
        "INSERT INTO _sqlx_migrations (version, description, success, checksum, execution_time)
         VALUES ($1, $2, $3, $4, 0)",
    )
    .bind(version)
    .bind(description)
    .bind(success)
    .bind(vec![7_u8; 48])
    .execute(&db.super_pool)
    .await
    .expect("insert the synthetic applied version");
}

#[tokio::test]
async fn the_runtime_migrator_tolerates_successful_applied_versions_it_does_not_embed() {
    let db = support::TestDb::fresh().await;
    let first = synthetic_version(0);
    let second = synthetic_version(1);
    insert_applied(&db, first, true, "a newer release's first migration").await;
    insert_applied(&db, second, true, "a newer release's second migration").await;

    // Control: the embedded static keeps sqlx's fail-closed default and names the earliest
    // applied version it does not embed. A dedicated connection avoids leaving the migration
    // advisory lock on a pooled session when this fails.
    let mut control = sqlx::PgConnection::connect(&db.owner_url)
        .await
        .expect("connect the control session");
    let error = conveyor_store::MIGRATOR
        .run(&mut control)
        .await
        .expect_err("the default migrator must refuse an applied version it does not embed");
    control.close().await.expect("close the control session");
    match error {
        MigrateError::VersionMissing(version) => assert_eq!(
            version, first,
            "the refusal names the earliest newer applied version"
        ),
        other => panic!("expected VersionMissing({first}), got {other:?}"),
    }

    // The rule table is the decision `runtime_migrator()` reads.
    assert!(
        applied_version_tolerated(AppliedVersionCase::NewerThanEmbedded),
        "the tolerance row is what lets the prior release start"
    );
    assert_eq!(
        APPLIED_VERSION_RULES.len(),
        2,
        "a new applied-version case needs its row, and its reader, in this table"
    );
    for rule in APPLIED_VERSION_RULES {
        assert!(
            !rule.reason.trim().is_empty(),
            "every rule row records why it tolerates or refuses: {:?}",
            rule.case
        );
    }

    // The runtime migrator — what `migrate` runs — tolerates both, so the prior release starts.
    conveyor_store::migrate(&db.owner)
        .await
        .expect("migrate() must tolerate successful applied versions newer than the embedded set");

    let still_applied: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM _sqlx_migrations WHERE version = ANY($1) AND success",
    )
    .bind(vec![first, second])
    .fetch_one(&db.super_pool)
    .await
    .expect("read the migration ledger");
    assert_eq!(
        still_applied, 2,
        "the tolerance ignores the newer versions; it must not rewrite the ledger"
    );
    assert_eq!(
        RollbackBoundary::decide(true, None).expect("an additive deploy is application-only"),
        RollbackBoundary::Application,
        "the tolerant path is exactly the application-only rollback boundary"
    );
}

#[tokio::test]
async fn a_known_migration_with_a_changed_checksum_is_still_refused() {
    let db = support::TestDb::fresh().await;
    // Version 1 is embedded; its checksum must match what this binary embedded. Corrupting it
    // simulates an edited applied migration — the tolerance must not mask that.
    sqlx::query("UPDATE _sqlx_migrations SET checksum = $1 WHERE version = 1")
        .bind(vec![9_u8; 48])
        .execute(&db.super_pool)
        .await
        .expect("corrupt the applied checksum");

    assert!(
        !applied_version_tolerated(AppliedVersionCase::EmbeddedChecksumChanged),
        "an edited applied migration is never a tolerated case"
    );
    let error = conveyor_store::migrate(&db.owner)
        .await
        .expect_err("a changed checksum on a known migration must be refused");
    match error {
        conveyor_store::StoreMigrateError::Migrate(MigrateError::VersionMismatch(version)) => {
            assert_eq!(version, 1, "the refusal names the edited migration");
        }
        other => panic!("expected VersionMismatch(1), got {other:?}"),
    }
}

#[tokio::test]
async fn a_failed_applied_version_the_binary_does_not_embed_is_still_refused() {
    let db = support::TestDb::fresh().await;
    let synthetic = synthetic_version(2);
    insert_applied(
        &db,
        synthetic,
        false,
        "a newer release's migration that did not complete",
    )
    .await;

    // The tolerance covers *successful* newer versions only; a failed one leaves the schema in
    // an unknown state and must still stop the prior release (issue #669's boundary).
    let error = conveyor_store::migrate(&db.owner)
        .await
        .expect_err("the tolerance must not admit an incomplete applied migration");
    match error {
        conveyor_store::StoreMigrateError::Migrate(MigrateError::Dirty(version)) => {
            assert_eq!(
                version, synthetic,
                "the refusal names the incomplete version"
            );
        }
        other => panic!("expected Dirty({synthetic}), got {other:?}"),
    }
}

/// @verify=bug0157.1 — 0157 keeps the bytes the live ledger recorded.
///
/// The live `_sqlx_migrations` holds version 157 under `b0533e4e…` (applied 2026-12-09). #2047
/// widened that file's CHECK by editing it in place; sqlx compares the embedded checksum with the
/// recorded one, so every image built after the edit died in the `migrate` init container with
/// "migration 157 was previously applied but has been modified" and the deploy could not roll
/// (#2070). The embedded checksum is exactly the value the database compares, so pinning it here
/// reds the build before any deploy can see it. The widening ships as its own migration,
/// `0163_tenant_service_endpoint_http_carry.sql`.
#[test]
fn the_embedded_0157_keeps_the_checksum_the_live_ledger_recorded() {
    const RECORDED_HEX: &str = "b0533e4ea66c227d53ac07954110b7ee7b69e26b76ed0c90221a58a74219995d4868aa96f22a7a02f0d68818dfc13a30";

    let migration = conveyor_store::MIGRATOR
        .iter()
        .find(|migration| migration.version == 157)
        .expect("0157_tenant_service_endpoint.sql is embedded");
    let embedded_hex: String = migration
        .checksum
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect();

    assert_eq!(
        embedded_hex, RECORDED_HEX,
        "an applied migration is never edited: 0157's bytes are the checksum the live ledger \
         holds, and a changed checksum stops every image from starting (#2070). Put the change \
         in a new migration instead."
    );
}
