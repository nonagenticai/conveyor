//! CON-06 — the SAFe Large Solution level stays out of the product (SPEC_V2 §8.2, §8.6, D79).
//!
//! @verify=SHACC.2 `the_large_solution_level_has_no_table_or_action`
//!
//! `framework_targets.rs` proves that a claim in the output standard resolves; it says nothing
//! about a solution-train table or action nobody claimed. This test reads the tables and views
//! `migrations/` creates and the live action registry, and refuses a name of an excluded concept.

use std::path::Path;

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

/// Every table and view the SQL creates, and every name an object is renamed to. Comments are
/// dropped first, so prose about the exclusion is not a finding.
fn created_relations(sql: &str) -> Vec<String> {
    let code: String = sql
        .lines()
        .map(|line| line.split("--").next().unwrap_or(""))
        .collect::<Vec<_>>()
        .join("\n")
        .to_lowercase()
        .replace('(', " ( ");
    let tokens: Vec<&str> = code.split_whitespace().collect();
    let mut names = Vec::new();
    for (index, token) in tokens.iter().enumerate() {
        let rest = &tokens[index + 1..];
        let name = match *token {
            // `create [or replace] [temp|unlogged|materialized] table|view [if not exists] <name>`
            "create" => rest
                .iter()
                .take(4)
                .position(|word| matches!(*word, "table" | "view"))
                .and_then(|at| {
                    rest[at + 1..]
                        .iter()
                        .find(|word| !matches!(**word, "if" | "not" | "exists"))
                }),
            "rename" if rest.first() == Some(&"to") => rest.get(1),
            _ => None,
        };
        if let Some(name) = name {
            names.push(name.trim_end_matches(';').replace('"', ""));
        }
    }
    names
}

fn migrations_sql() -> String {
    let directory = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../migrations");
    let mut sql = String::new();
    for entry in std::fs::read_dir(&directory).expect("read migrations/") {
        let path = entry.expect("read a migrations entry").path();
        if path.extension().is_some_and(|extension| extension == "sql") {
            sql.push_str(&std::fs::read_to_string(&path).expect("read a migration"));
            sql.push('\n');
        }
    }
    sql
}

// @verify=SHACC.2
#[test]
fn the_large_solution_level_has_no_table_or_action() {
    let sql = migrations_sql();
    let relations = created_relations(&sql);
    // The parser must see the schema: an empty reading would pass everything.
    for known in ["programme", "project", "trace_link", "programme_cadence"] {
        assert!(
            relations.iter().any(|name| name == known),
            "the migration reader does not see table {known}"
        );
    }
    assert_eq!(
        large_solution_names(relations.iter().map(String::as_str)),
        Vec::<&str>::new(),
        "a migration creates a Large Solution relation; D79 excludes the level"
    );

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

    // Negative controls: the same readers name each way the level could enter the product.
    for (statement, name) in [
        ("CREATE TABLE solution_train (id uuid);", "solution_train"),
        (
            "CREATE UNLOGGED TABLE IF NOT EXISTS public.\"solution_intents\"(id uuid);",
            "public.solution_intents",
        ),
        (
            "CREATE OR REPLACE VIEW supplier_coordination AS SELECT 1;",
            "supplier_coordination",
        ),
        (
            "ALTER TABLE train RENAME TO solution_trains;",
            "solution_trains",
        ),
    ] {
        let relations = created_relations(&format!("{sql}\n{statement}"));
        assert_eq!(
            large_solution_names(relations.iter().map(String::as_str)),
            vec![name],
            "{statement} went unnoticed"
        );
    }
    assert!(created_relations("-- CREATE TABLE solution_train (id uuid);").is_empty());
    assert_eq!(
        large_solution_names([
            "solution_trains.create",
            "solution_intent.get",
            "supplier.coordination_list",
            "training.start",
            "candidate_solutions.list",
        ]),
        vec![
            "solution_trains.create",
            "solution_intent.get",
            "supplier.coordination_list"
        ]
    );
}
