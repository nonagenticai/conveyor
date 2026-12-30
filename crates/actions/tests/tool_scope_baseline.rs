//! T15 WP0 (#4080): the architecture contract's scope baseline is the running system.
//!
//! The design's "Scope baseline as built" section names tables, columns, actions and recorded
//! absences. Each is put to the system itself: a migrated database's catalog, and the running
//! server, which answers `action-not-found` for a name it does not serve.
//!
//! @verify=t15-wp0.1
//! Scenario: the scope baseline is what the running system has

use crate::support;

use serde_json::json;
use sqlx::PgConnection;

const DESIGN: &str = include_str!("../../../docs/plans/inception/T15/02-architecture-design.md");

/// The baseline's `kind:name` tokens.
fn tokens() -> Vec<(&'static str, &'static str)> {
    let (_, section) = DESIGN
        .split_once("\n## Scope baseline as built\n")
        .expect("the design has a scope baseline");
    let section = section.split("\n## ").next().unwrap_or(section);
    section
        .split('`')
        .skip(1)
        .step_by(2)
        .filter_map(|code| code.split_once(':'))
        .filter(|(kind, _)| ["table", "column", "absent", "action"].contains(kind))
        .collect()
}

/// Every table, column or recorded absence the database's own catalog contradicts.
async fn schema_disagreements(conn: &mut PgConnection, tokens: &[(&str, &str)]) -> Vec<String> {
    let mut found = Vec::new();
    for (kind, name) in tokens {
        let (table, column) = match (*kind, name.split_once('.')) {
            ("table", _) => (*name, None),
            ("column" | "absent", Some((table, column))) => (table, Some(column)),
            _ => continue,
        };
        let (has_table, has_column): (bool, bool) = sqlx::query_as(
            "SELECT count(*) > 0, count(*) FILTER (WHERE column_name = $2) > 0
               FROM information_schema.columns
              WHERE table_schema = 'public' AND table_name = $1",
        )
        .bind(table)
        .bind(column)
        .fetch_one(&mut *conn)
        .await
        .unwrap_or_else(|error| panic!("{kind}:{name}: read the catalog: {error}"));
        let agrees = has_table
            && match *kind {
                "table" => true,
                "column" => has_column,
                _ => !has_column,
            };
        if !agrees {
            found.push(format!("{kind}:{name}"));
        }
    }
    found
}

#[tokio::test]
async fn the_tool_authoring_scope_baseline_is_the_running_system() {
    let tokens = tokens();
    let actions: Vec<&str> = tokens
        .iter()
        .filter(|(kind, _)| *kind == "action")
        .map(|(_, name)| *name)
        .collect();
    assert!(
        actions.len() >= 12,
        "the baseline names its actions: {actions:?}"
    );
    assert!(
        tokens.len() >= actions.len() + 20,
        "the baseline names its tables and columns: {tokens:?}"
    );

    let pg = support::Pg::fresh().await;
    let _ = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    let mut tx = pg.super_pool.begin().await.expect("begin");
    assert_eq!(
        schema_disagreements(&mut tx, &tokens).await,
        Vec::<String>::new(),
        "the migrated database contradicts the baseline"
    );
    // The check can refuse: a contracted column is dropped and a recorded absence is built.
    for change in [
        "ALTER TABLE tool_source DROP COLUMN kind",
        "ALTER TABLE tool_call ADD COLUMN credential_alias text",
    ] {
        sqlx::query(change)
            .execute(&mut *tx)
            .await
            .unwrap_or_else(|error| panic!("{change}: {error}"));
    }
    assert_eq!(
        schema_disagreements(&mut tx, &tokens).await,
        [
            "column:tool_source.kind",
            "absent:tool_call.credential_alias"
        ]
    );
    tx.rollback().await.expect("undo the control");

    // An empty input is refused by every one of these actions, so nothing runs; a name the
    // server does not serve never gets that far. The last two are the inception design's names
    // for actions the baseline records as built under another name.
    let retired = ["toolkits.import_mcp", "toolkits.promote"];
    for action in actions.iter().chain(&retired) {
        let (status, body) = running
            .invoke(action, "dev:alice", json!({}), None, None, None)
            .await;
        assert!(status >= 400, "{action} refuses an empty input: {body}");
        assert_eq!(
            body["type"] == "action-not-found",
            retired.contains(action),
            "{action}: {status} {body}"
        );
    }
}
