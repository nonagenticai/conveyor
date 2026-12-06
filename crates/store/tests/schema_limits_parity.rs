#![forbid(unsafe_code)]
//! #1606 P7 — the capability-agent limits are one fact, not two copies that happen to agree.
//!
//! `0020_capability.sql` carries the database's copy of the loop's ceiling, `0114` widened the
//! wall-clock half to 1200 s, and `conveyor_domain::capability` carries the Rust copy the domain
//! validates against. Today they agree; nothing pinned that. This test reads the live CHECK
//! definitions from `pg_constraint` and compares their bounds to the domain constants, so a
//! change to either side reds here before a 1201 s row can reach a CHECK as a 500.
//!
//! ⛔ The migration file is NOT edited to fix its stale prose: `sqlx::migrate!` embeds a
//! checksum per file, and a comment-only edit changes the bytes — every existing database would
//! then refuse to start with `VersionMismatch`. The editable record is fixed in the store/action
//! doc comments and `docs/plans/02-DATA-ARCHITECTURE.md` instead.

#[path = "support/mod.rs"]
mod support;

use conveyor_domain::capability::{MAX_ITERATIONS, MAX_TIMEOUT_SECS};
use sqlx::PgPool;

/// The CHECK constraint on `table.column`: its name and its `pg_get_constraintdef` text.
async fn check_on(pool: &PgPool, table: &str, column: &str) -> (String, String) {
    let row: Option<(String, String)> = sqlx::query_as(
        "SELECT c.conname, pg_get_constraintdef(c.oid)
           FROM pg_constraint c
           JOIN pg_class t ON t.oid = c.conrelid
           JOIN pg_namespace n ON n.oid = t.relnamespace
           JOIN pg_attribute a ON a.attrelid = t.oid AND a.attnum = ANY (c.conkey)
          WHERE n.nspname = 'public' AND t.relname = $1 AND c.contype = 'c' AND a.attname = $2
          ORDER BY c.conname
          LIMIT 1",
    )
    .bind(table)
    .bind(column)
    .fetch_optional(pool)
    .await
    .expect("read pg_constraint");
    row.unwrap_or_else(|| panic!("{table}.{column} must have a CHECK constraint"))
}

/// Every integer token in a constraint definition, in order.
///
/// PostgreSQL normalises `BETWEEN` into `((col >= lo) AND (col <= hi))`, so the bounds are the
/// digits the definition carries; parsing them is what makes this a parity check rather than a
/// grep for a spelling that may change.
fn bounds(definition: &str) -> Vec<i64> {
    definition
        .split(|character: char| !character.is_ascii_digit())
        .filter(|token| !token.is_empty())
        .map(|token| token.parse().expect("an integer token"))
        .collect()
}

/// The column's declared default, from the catalogue rather than a guess.
async fn column_default(pool: &PgPool, table: &str, column: &str) -> Option<String> {
    sqlx::query_scalar(
        "SELECT column_default FROM information_schema.columns
          WHERE table_schema = 'public' AND table_name = $1 AND column_name = $2",
    )
    .bind(table)
    .bind(column)
    .fetch_one(pool)
    .await
    .expect("read information_schema.columns")
}

/// @verify=AGLW.7.1
#[tokio::test(flavor = "multi_thread")]
async fn sql_bounds_equal_the_rust_constants() {
    let db = support::TestDb::fresh().await;

    for (column, maximum) in [
        ("max_iterations", i64::from(MAX_ITERATIONS)),
        ("timeout_secs", i64::from(MAX_TIMEOUT_SECS)),
    ] {
        let (name, definition) = check_on(&db.super_pool, "capability_agent", column).await;
        assert_eq!(
            name,
            format!("capability_agent_{column}_check"),
            "{column}: the constraint this test reads must be the one the schema declares"
        );
        assert_eq!(
            bounds(&definition),
            vec![1, maximum],
            "{column}: the SQL bound must equal the domain constant; got {definition}"
        );
    }

    // The 300 s default for an agent that names no timeout is a deliberate 2026-11-29 decision:
    // raising the ceiling must not silently lengthen every run. Pin it alongside the bounds.
    assert_eq!(
        column_default(&db.super_pool, "capability_agent", "timeout_secs").await,
        Some("300".to_owned()),
        "the default timeout stays 300 s even though the ceiling is 1200 s"
    );
    assert_eq!(
        column_default(&db.super_pool, "capability_agent", "max_iterations").await,
        Some("1".to_owned()),
        "the column default for max_iterations is 1 (the action supplies 8)"
    );
}
