//! CON-06 — the SAFe Large Solution level stays out of the product (SPEC_V2 §8.2, §8.6, D79).
//!
//! @verify=SHACC.2 `the_large_solution_level_has_no_table_or_action`
//!
//! `framework_targets.rs` proves that a claim in the output standard resolves; it says nothing
//! about a solution-train table or action nobody claimed. This test reads the tables and views of
//! a migrated database and the live action registry, and refuses a name of an excluded concept.

use crate::support;

use sqlx::PgConnection;

const EXCLUDED: [[&str; 2]; 3] = [
    ["solution", "train"],
    ["solution", "intent"],
    ["supplier", "coordination"],
];

/// The lowercase words of a name, singular: `solution_trains.create` → solution, train, create.
fn words(name: &str) -> Vec<String> {
    name.to_lowercase()
        .split(|character: char| !character.is_ascii_alphanumeric())
        .filter(|word| !word.is_empty())
        .map(|word| word.trim_end_matches('s').to_owned())
        .collect()
}

/// The names that carry an excluded concept.
fn large_solution_names<'a>(names: impl IntoIterator<Item = &'a str>) -> Vec<&'a str> {
    names
        .into_iter()
        .filter(|name| {
            let words = words(name);
            words.windows(2).any(|pair| {
                EXCLUDED
                    .iter()
                    .any(|concept| pair[0] == concept[0] && pair[1] == concept[1])
            })
        })
        .collect()
}

/// Every table and view the database holds, in every schema but PostgreSQL's own.
async fn relations(conn: &mut PgConnection) -> Vec<String> {
    sqlx::query_scalar(
        "SELECT c.relname::text
           FROM pg_class c JOIN pg_namespace n ON n.oid = c.relnamespace
          WHERE c.relkind IN ('r', 'p', 'v', 'm', 'f')
            AND n.nspname <> 'information_schema' AND n.nspname NOT LIKE 'pg\\_%'
          ORDER BY n.nspname, c.relname",
    )
    .fetch_all(conn)
    .await
    .expect("read the tables and views")
}

// @verify=SHACC.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_large_solution_level_has_no_table_or_action() {
    let pg = support::Pg::fresh().await;
    let mut conn = pg
        .super_pool
        .acquire()
        .await
        .expect("connect to the migrated database");
    let migrated = relations(&mut conn).await;
    // The reader must see the schema: an empty reading would pass everything.
    for known in ["programme", "project", "trace_link", "programme_cadence"] {
        assert!(
            migrated.iter().any(|name| name == known),
            "the migrated database shows no table {known}"
        );
    }
    assert_eq!(
        large_solution_names(migrated.iter().map(String::as_str)),
        Vec::<&str>::new(),
        "a migration creates a Large Solution relation; D79 excludes the level"
    );
    drop(conn);

    let actions: Vec<String> = conveyor_actions::registry()
        .iter()
        .map(|spec| spec.name.to_string())
        .collect();
    assert!(
        actions.iter().any(|name| name == "campaign.create"),
        "the registry is not populated"
    );
    assert_eq!(
        large_solution_names(actions.iter().map(String::as_str)),
        Vec::<&str>::new(),
        "the registry carries a Large Solution action; D79 excludes the level"
    );

    // Negative controls: added to this database, each relation is named by the same reader.
    for (statement, name) in [
        ("CREATE TABLE solution_train (id uuid)", "solution_train"),
        (
            "CREATE UNLOGGED TABLE IF NOT EXISTS public.\"solution_intents\"(id uuid)",
            "solution_intents",
        ),
        (
            "CREATE OR REPLACE VIEW supplier_coordination AS SELECT 1 AS one",
            "supplier_coordination",
        ),
        (
            "CREATE MATERIALIZED VIEW solution_intent AS SELECT 1 AS one",
            "solution_intent",
        ),
        (
            "ALTER TABLE programme_cadence RENAME TO solution_trains",
            "solution_trains",
        ),
    ] {
        let mut tx = pg.super_pool.begin().await.expect("open a transaction");
        sqlx::query(statement)
            .execute(&mut *tx)
            .await
            .unwrap_or_else(|error| panic!("{statement}: {error}"));
        let changed = relations(&mut tx).await;
        assert_eq!(
            large_solution_names(changed.iter().map(String::as_str)),
            vec![name],
            "{statement} went unnoticed"
        );
        tx.rollback().await.expect("undo the statement");
    }
    // And each action, added to the registry's own names.
    for added in [
        "solution_trains.create",
        "solution_intent.get",
        "supplier.coordination_list",
    ] {
        let names = actions.iter().map(String::as_str).chain([added]);
        assert_eq!(
            large_solution_names(names),
            vec![added],
            "{added} went unnoticed"
        );
    }
    assert_eq!(
        large_solution_names(["training.start", "candidate_solutions.list"]),
        Vec::<&str>::new()
    );
}
