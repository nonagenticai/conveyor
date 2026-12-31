//! D79 — the SAFe 6.0 conformance pin is machine-checked, not asserted.
//!
//! @verify=SAFE-P1.1 `pinned_standards_and_claims_resolve`: the output standard's editions and
//! concept map resolve against migrations and the live registry.
//! @verify=SAFE-P1.2 the SPEC_V2 §8.2/§8.6 statement and the ADR register (D79) are current; the
//! offline checks are the P1.2 greps plus `scripts/seed-adr-register.py --check`.
//!
//! `seed/output-standard.json` declares the edition of every framework the templates name and a
//! concept→implementation map. This test is the L3 half of §8.2's claim: an `implemented` concept
//! must resolve to a `CREATE TABLE` in `migrations/` or to an action in the live registry, and an
//! `excluded` concept must name why. `scripts/check-output-standard.py` checks the shape; this
//! test checks the claim against the code that actually exists at the head.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use serde_json::Value;

const STANDARD: &str = include_str!("../../../seed/output-standard.json");

/// The SAFe 6.0 concept set this unit's conformance claim rests on: every one must appear in
/// the map (implemented, or excluded with a reason). A concept that quietly vanishes from the
/// map fails here even though every remaining claim still resolves — that is the completeness
/// half of the pin.
const REQUIRED_CONCEPTS: [&str; 24] = [
    "portfolio",
    "programme",
    "project",
    "story",
    "cadence",
    "tranche",
    "business_capability",
    "epic",
    "feature",
    "system_demo_credit",
    "approval_gate",
    "traceability",
    "solution_train",
    "solution_intent",
    "supplier_coordination",
    "value_stream",
    "team",
    "strategic_theme",
    "value_stream_budget",
    "pi_objective",
    "pi_risk",
    "pi_confidence_vote",
    "nonfunctional_requirement",
    "architectural_runway",
];

fn standard() -> Value {
    serde_json::from_str(STANDARD).expect("seed/output-standard.json is a JSON document")
}

/// Every migration's SQL, lowercased and concatenated with `--` comments removed. The table check
/// reads statements the database would actually run, never a comment.
fn migrations_sql() -> String {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let directory = root.join("migrations");
    let mut paths: Vec<PathBuf> = std::fs::read_dir(&directory)
        .unwrap_or_else(|error| panic!("read {}: {error}", directory.display()))
        .map(|entry| entry.expect("read a migrations entry").path())
        .filter(|path| path.extension().and_then(|value| value.to_str()) == Some("sql"))
        .collect();
    paths.sort();
    let mut sql = String::new();
    for path in paths {
        let text = std::fs::read_to_string(&path)
            .unwrap_or_else(|error| panic!("read {}: {error}", path.display()));
        for line in text.lines() {
            let code = line.split("--").next().unwrap_or("");
            sql.push_str(&code.to_lowercase());
            sql.push('\n');
        }
    }
    sql
}

/// Whether the SQL creates exactly this table. `programme` must not pass on `programme_cadence`,
/// so the name has to end at a word boundary (`create table` takes no opening quote here).
fn creates_table(sql: &str, table: &str) -> bool {
    for statement in [
        format!("create table {table}"),
        format!("create table if not exists {table}"),
    ] {
        let mut from = 0;
        while let Some(position) = sql[from..].find(&statement) {
            let end = from + position + statement.len();
            let ends_the_name = match sql[end..].chars().next() {
                None => true,
                Some(character) => !(character.is_ascii_alphanumeric() || character == '_'),
            };
            if ends_the_name {
                return true;
            }
            from = end;
        }
    }
    false
}

/// Whether the SQL drops exactly this table (`DROP TABLE [IF EXISTS] <table>`).
fn drops_table(sql: &str, table: &str) -> bool {
    for statement in [
        format!("drop table {table}"),
        format!("drop table if exists {table}"),
    ] {
        let mut from = 0;
        while let Some(position) = sql[from..].find(&statement) {
            let end = from + position + statement.len();
            let ends_the_name = match sql[end..].chars().next() {
                None => true,
                Some(character) => !(character.is_ascii_alphanumeric() || character == '_'),
            };
            if ends_the_name {
                return true;
            }
            from = end;
        }
    }
    false
}

/// P1.1 — every template standard names a declared edition, and every concept claim resolves.
#[test]
fn pinned_standards_and_claims_resolve() {
    let standard = standard();
    assert_eq!(
        standard["version"].as_u64(),
        Some(7),
        "the standard version carries the D79 pin"
    );

    let editions = standard["standards"]["editions"]
        .as_object()
        .expect("standards.editions is an object");
    let templates = standard["templates"]
        .as_object()
        .expect("templates is an object");

    let mut used: BTreeSet<&str> = BTreeSet::new();
    for (category, template) in templates {
        let name = template["standard"]
            .as_str()
            .unwrap_or_else(|| panic!("template {category} names no standard"));
        used.insert(name);
    }
    for name in &used {
        let edition = editions
            .get(*name)
            .and_then(Value::as_str)
            .unwrap_or_else(|| panic!("template standard {name} has no declared edition"));
        assert!(
            !edition.trim().is_empty(),
            "template standard {name} declares an empty edition"
        );
    }

    let sql = migrations_sql();
    let concepts = standard["standards"]["concepts"]
        .as_array()
        .expect("standards.concepts is an array");
    assert!(!concepts.is_empty(), "the concept map is not empty");

    let mut keys: BTreeSet<&str> = BTreeSet::new();
    for concept in concepts {
        let key = concept["key"]
            .as_str()
            .unwrap_or_else(|| panic!("a concept has no key: {concept}"));
        assert!(keys.insert(key), "concept {key} is duplicated");
        let framework = concept["standard"]
            .as_str()
            .unwrap_or_else(|| panic!("concept {key} names no standard"));
        assert!(
            editions.contains_key(framework),
            "concept {key} names standard {framework}, which has no declared edition"
        );

        match concept["status"].as_str() {
            Some("implemented") => {
                let implementation = concept["implementation"].as_object().unwrap_or_else(|| {
                    panic!("concept {key} is implemented with no implementation")
                });
                let mut claimed = false;
                if let Some(table) = implementation.get("table") {
                    let table = table
                        .as_str()
                        .unwrap_or_else(|| panic!("concept {key} names a non-string table"))
                        .to_lowercase();
                    let plain = format!("create table {table}");
                    let guarded = format!("create table if not exists {table}");
                    assert!(
                        creates_table(&sql, &table),
                        "concept {key} claims table {table}, which no migration creates \
                         (searched {plain:?} and {guarded:?})"
                    );
                    claimed = true;
                }
                if let Some(actions) = implementation.get("actions") {
                    for action in actions
                        .as_array()
                        .unwrap_or_else(|| panic!("concept {key} has a non-list actions field"))
                    {
                        let action = action
                            .as_str()
                            .unwrap_or_else(|| panic!("concept {key} has a non-string action"));
                        assert!(
                            conveyor_actions::registry().get(action).is_some(),
                            "concept {key} claims action {action}, which is not registered"
                        );
                        claimed = true;
                    }
                }
                assert!(
                    claimed,
                    "concept {key} is implemented but names no table or action"
                );
            }
            Some("excluded") => {
                let reason = concept["reason"]
                    .as_str()
                    .unwrap_or_else(|| panic!("concept {key} is excluded with no reason"));
                assert!(
                    !reason.trim().is_empty(),
                    "concept {key} is excluded with an empty reason"
                );
            }
            other => panic!("concept {key} has status {other:?}, expected implemented or excluded"),
        }
    }
    for required in REQUIRED_CONCEPTS {
        assert!(
            keys.contains(required),
            "the concept map omits required concept {required}"
        );
    }

    // C-U0 (0187 merge): the SAFe business-capability concept resolves to the one `capability`
    // aggregate, not the dropped `business_capability` table (DU4, conveyor#3165).
    let business_capability = concepts
        .iter()
        .find(|concept| concept["key"].as_str() == Some("business_capability"))
        .expect("the concept map carries business_capability");
    assert_eq!(
        business_capability["implementation"]["table"].as_str(),
        Some("capability"),
        "the business capability concept must resolve to the merged `capability` aggregate"
    );

    // DU4 (conveyor#3165): the retired `business_capability` table is dropped by a contract
    // migration after one release with no reader, and no concept requires it.
    assert!(
        drops_table(&sql, "business_capability"),
        "the retired business_capability table must be dropped by migration 0284"
    );
    for concept in concepts {
        if concept["status"].as_str() == Some("implemented") {
            assert_ne!(
                concept["implementation"]["table"].as_str(),
                Some("business_capability"),
                "concept {} must not require the dropped business_capability table",
                concept["key"]
            );
        }
    }
}

/// The Large Solution level is out of scope (SPEC_V2 §8.2, D79): each of its concepts is excluded
/// with a reason and claims no implementation, and the level holds no other concept.
// @verify=T11-CON06.1
#[test]
fn the_large_solution_level_stays_excluded() {
    let standard = standard();
    let large_solution: Vec<&Value> = standard["standards"]["concepts"]
        .as_array()
        .expect("standards.concepts is an array")
        .iter()
        .filter(|concept| concept["level"] == "large_solution")
        .collect();
    let keys: BTreeSet<&str> = large_solution
        .iter()
        .filter_map(|concept| concept["key"].as_str())
        .collect();
    assert_eq!(
        keys,
        BTreeSet::from(["solution_intent", "solution_train", "supplier_coordination"])
    );
    for concept in large_solution {
        assert_eq!(concept["status"], "excluded", "{concept}");
        assert!(concept.get("implementation").is_none(), "{concept}");
        assert!(
            concept["reason"]
                .as_str()
                .is_some_and(|reason| !reason.trim().is_empty()),
            "{concept}"
        );
    }
}
