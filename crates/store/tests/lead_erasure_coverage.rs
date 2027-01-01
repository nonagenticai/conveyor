//! #4773 — no text column of the schema is forgotten when a website prospect is erased.
//!
//! `fixtures/lead_erasure_columns.txt` names every column that can hold text, with what an erasure
//! does to it. A migration that adds one must decide that too.

use std::collections::{BTreeMap, BTreeSet};

use crate::support;

use conveyor_store::lead_erasure::PLACES;
use sqlx::PgPool;

const COLUMNS: &str = include_str!("fixtures/lead_erasure_columns.txt");

/// `table.column` of everything that can hold text, in the database.
async fn stored(pool: &PgPool) -> BTreeSet<String> {
    sqlx::query_scalar::<_, String>(
        "SELECT c.table_name || '.' || c.column_name
           FROM information_schema.columns c
           JOIN information_schema.tables t USING (table_schema, table_name)
          WHERE c.table_schema = 'public' AND t.table_type = 'BASE TABLE'
            AND c.data_type IN ('text', 'json', 'jsonb', 'ARRAY', 'character varying',
                                'character', 'bytea')",
    )
    .fetch_all(pool)
    .await
    .expect("read the schema")
    .into_iter()
    .collect()
}

/// `table.column` with its class, from the file.
fn classified() -> BTreeMap<String, &'static str> {
    let mut found = BTreeMap::new();
    for line in COLUMNS
        .lines()
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
    {
        let parts: Vec<&str> = line.split(" | ").collect();
        let [table, class, columns] = parts[..] else {
            panic!("not `table | class | columns`: {line}");
        };
        assert!(
            ["erased", "code", "kept", "separate", "outside"].contains(&class),
            "{line}"
        );
        for column in columns.split(", ") {
            let twice = found.insert(format!("{table}.{column}"), class);
            assert!(twice.is_none(), "{table}.{column} is named twice");
        }
    }
    found
}

/// The columns that only one side knows.
fn differences(stored: &BTreeSet<String>, classified: &BTreeMap<String, &str>) -> Vec<String> {
    let known: BTreeSet<String> = classified.keys().cloned().collect();
    stored.symmetric_difference(&known).cloned().collect()
}

/// @verify=LEADERASE.18
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn every_text_column_is_classified() {
    let db = support::TestDb::fresh().await;
    let classified = classified();
    let schema = stored(&db.super_pool).await;
    assert_eq!(
        differences(&schema, &classified),
        Vec::<String>::new(),
        "decide what an erasure does with these columns, in fixtures/lead_erasure_columns.txt"
    );

    // Every place the erasure knows is a table with erased or kept columns.
    let treated: BTreeSet<&str> = classified
        .iter()
        .filter(|(_, class)| matches!(**class, "erased" | "kept"))
        .filter_map(|(column, _)| column.split('.').next())
        .collect();
    for place in PLACES
        .iter()
        .filter(|place| !place.name.starts_with("shared_"))
    {
        assert!(treated.contains(place.name), "{} has no class", place.name);
    }

    // And a forgotten column is found.
    sqlx::query("ALTER TABLE lead ADD COLUMN nickname text")
        .execute(&db.super_pool)
        .await
        .expect("add a column");
    let schema = stored(&db.super_pool).await;
    assert_eq!(differences(&schema, &classified), ["lead.nickname"]);
}
