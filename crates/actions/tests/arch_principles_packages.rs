//! What the accepted ARCH-PRINCIPLES packages delivered, driven through the product: the
//! re-authored catalogue AP-01 to AP-33 replaces the old one, and the Preliminary gate refuses a
//! catalogue that differs from it (conveyor#3146, #3161).
//!
//! `arch_package_content` covers the derivations, the realizations and the views.

use std::collections::{BTreeMap, BTreeSet};

use crate::arch;

use serde_json::{Value, json};
use uuid::Uuid;

const CATALOGUE: &str = include_str!("../../../docs/architecture/principles/catalogue.v5.json");
const SPEC: &str = include_str!("../../../docs/SPEC_V2.md");

fn text<'a>(value: &'a Value, field: &str) -> &'a str {
    value[field]
        .as_str()
        .unwrap_or_else(|| panic!("{field} is not a string in {value}"))
}

/// The metadata and the entries of the delivered catalogue, as an artefact carries them.
async fn delivered_catalogue(f: &arch::Fixture, project: &str) -> Value {
    let type_id = arch::type_id(&f.running, "principles_catalog").await;
    let key = "principles_catalog";
    arch::artifact_extra(f, project, key, key, type_id).await
}

/// Record and approve one principles catalogue; returns its id and its version.
async fn approved_catalogue(f: &arch::Fixture, extra: Value) -> (String, i64) {
    let created = arch::artifact(
        &f.running,
        "preliminary",
        "psa",
        "principles_catalog",
        "Architecture principles",
        extra,
    )
    .await;
    let id = arch::id_of(&created);
    let approved = arch::approve_artifact(f, &id).await;
    let version = approved["version"].as_i64().expect("the artefact version");
    (id, version)
}

/// Record and approve the two diagrams that the Preliminary gate asks for besides the catalogue.
async fn approved_diagrams(f: &arch::Fixture, project: &str) {
    for key in ["principle_derivation", "principle_realization"] {
        let type_id = arch::type_id(&f.running, key).await;
        let extra = arch::artifact_extra(f, project, key, "diagram", type_id).await;
        let created = arch::artifact(&f.running, "preliminary", "psa", "diagram", key, extra).await;
        arch::approve_artifact(f, &arch::id_of(&created)).await;
    }
}

/// The stored entries of a catalogue: principle id to `(short name, value)`.
async fn stored_entries(f: &arch::Fixture, id: &str) -> BTreeMap<String, (String, Value)> {
    let read = arch::ok(
        &f.running,
        "architecture.artifacts_entries",
        json!({ "id": id }),
        None,
    )
    .await;
    let items = read["items"].as_array().expect("the entries");
    let entries: BTreeMap<_, _> = items
        .iter()
        .map(|entry| {
            let name = text(entry, "axis_b").to_owned();
            (
                text(entry, "axis_a").to_owned(),
                (name, entry["value"].clone()),
            )
        })
        .collect();
    assert_eq!(entries.len(), items.len(), "an id is stored twice");
    entries
}

async fn preliminary_status(f: &arch::Fixture, project: &str) -> String {
    sqlx::query_scalar(
        "SELECT status FROM wbs_node
          WHERE tenant_id = $1 AND project_id = $2 AND kind = 'phase'
            AND meta->>'phase_code' = 'preliminary'",
    )
    .bind(f.seeded.tenant_id)
    .bind(Uuid::parse_str(project).expect("a project id"))
    .fetch_one(&f.pg.super_pool)
    .await
    .expect("read the Preliminary phase")
}

/// The catalogue table in the specification: id to `(short name, statement, enforcement)`.
fn spec_table() -> BTreeMap<String, [String; 3]> {
    SPEC.lines()
        .filter(|line| line.starts_with("| AP-"))
        .map(|line| {
            let cells: Vec<&str> = line.trim_matches('|').split('|').map(str::trim).collect();
            let [id, name, statement, enforcement] = cells[..] else {
                panic!("a principle row without four cells: {line}");
            };
            let row = [name, statement, enforcement].map(str::to_owned);
            (id.to_owned(), row)
        })
        .collect()
}

/// The old catalogue holds the ten ids of its version 4; their texts are stand-ins.
///
/// @verify=ARCHPK.40
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_new_catalogue_replaces_the_old_one_and_every_retired_id_resolves() {
    let catalogue: Value = serde_json::from_str(CATALOGUE).expect("the delivered catalogue");
    let crosswalk = &catalogue["crosswalk"];
    let f = arch::fixture().await;
    arch::tailor(&f, json!({}), json!({})).await;
    let project = arch::project(&f.running, "architecture").await;
    approved_diagrams(&f, &project).await;

    let delivered = delivered_catalogue(&f, &project).await;
    let old_ids = crosswalk["pf1_v4"].as_object().expect("the old ids");
    let mut old = delivered.clone();
    old["entries"] = old_ids
        .keys()
        .enumerate()
        .map(|(position, id)| {
            json!({
                "axis_a": id,
                "axis_b": format!("Principle {id}"),
                "value": { "statement": format!("The old text of {id}") },
                "position": position,
            })
        })
        .collect();
    old["meta"] = json!({});
    let (old_id, old_version) = approved_catalogue(&f, old).await;
    let old_entries = stored_entries(&f, &old_id).await;
    assert_eq!(old_entries.len(), 10);
    let (status, refused) = arch::advance(&f, &project, "preliminary").await;
    assert_eq!(status, 422, "the old catalogue passed the gate: {refused}");

    // The live record replaced it the same way: approve the new one, then retire the old one.
    let (new_id, _) = approved_catalogue(&f, delivered).await;
    let retired = arch::ok(
        &f.running,
        "architecture.artifacts_retire",
        json!({ "id": old_id, "replaced_by_id": new_id, "reason": "re-authored" }),
        Some(&format!("\"{old_version}\"")),
    )
    .await;
    assert_eq!(retired["status"], "superseded", "{retired}");
    assert_eq!(retired["superseded_by_id"], json!(new_id), "{retired}");

    // The stored catalogue is the delivered one, and the specification shows the same texts.
    let entries = stored_entries(&f, &new_id).await;
    let ids: Vec<String> = (1..=33).map(|number| format!("AP-{number:02}")).collect();
    assert!(entries.keys().eq(ids.iter()), "{:?}", entries.keys());
    for entry in catalogue["entries"].as_array().expect("the entries") {
        let (name, value) = &entries[text(entry, "id")];
        assert_eq!(name, text(entry, "short_name"));
        for field in [
            "statement",
            "rationale",
            "implications",
            "category",
            "origin",
            "enforcement",
        ] {
            assert!(!text(value, field).trim().is_empty(), "{name}: {field}");
            assert_eq!(value[field], entry[field], "{name}: {field}");
        }
    }
    let stored_table: BTreeMap<String, [String; 3]> = entries
        .iter()
        .map(|(id, (name, value))| {
            let statement = text(value, "statement");
            let row = [name.as_str(), statement, text(value, "enforcement")];
            (id.clone(), row.map(str::to_owned))
        })
        .collect();
    assert_eq!(spec_table(), stored_table);

    // Every retired id leads to a stored principle, and no stored principle is left out.
    let mut reached = BTreeSet::new();
    for (series, count) in [
        ("proposed_v5_ap", 20),
        ("spec_v2_s3", 11),
        ("pf1_v4", 10),
        ("data_principles_dp", 13),
    ] {
        let aliases = crosswalk[series].as_object().expect("a retired series");
        assert_eq!(aliases.len(), count, "{series}");
        for (retired, target) in aliases {
            let target = target.as_str().expect("a principle id");
            assert!(
                entries.contains_key(target),
                "{series} {retired} leads to {target}, which is not stored"
            );
            reached.insert(target.to_owned());
        }
    }
    assert!(reached.iter().eq(entries.keys()), "{reached:?}");

    // The old catalogue was not edited, and the gate now reads the new one.
    assert_eq!(stored_entries(&f, &old_id).await, old_entries);
    let (status, closed) = arch::advance(&f, &project, "preliminary").await;
    assert_eq!(status, 200, "the new catalogue was refused: {closed}");
    assert_eq!(preliminary_status(&f, &project).await, "accepted");
}

/// @verify=ARCHPK.41
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_preliminary_gate_refuses_a_catalogue_with_other_keys_count_or_hash() {
    let f = arch::fixture().await;
    arch::tailor(&f, json!({}), json!({})).await;

    for (defect, named) in [
        ("keys", "keys mismatch"),
        ("count", "carries 32 entries"),
        ("hash", "snapshot_sha256"),
    ] {
        let project = arch::project(&f.running, "architecture").await;
        approved_diagrams(&f, &project).await;
        let mut extra = delivered_catalogue(&f, &project).await;
        match defect {
            "keys" => extra["entries"][32]["axis_a"] = json!("AP-99"),
            "count" => {
                let entries = extra["entries"].as_array_mut().expect("the entries");
                entries.truncate(32);
            }
            _ => extra["meta"]["snapshot_sha256"] = json!("0".repeat(64)),
        }
        approved_catalogue(&f, extra).await;
        let (status, refused) = arch::advance(&f, &project, "preliminary").await;
        assert_eq!(status, 422, "{defect}: {refused}");
        assert_eq!(
            refused["type"], "architecture_principles_catalog_mismatch",
            "{defect}: {refused}"
        );
        assert!(
            text(&refused, "detail").contains(named),
            "{defect}: {refused}"
        );
        assert_eq!(preliminary_status(&f, &project).await, "open", "{defect}");
    }

    // The delivered catalogue passes the same gate.
    let project = arch::project(&f.running, "architecture").await;
    approved_diagrams(&f, &project).await;
    let extra = delivered_catalogue(&f, &project).await;
    approved_catalogue(&f, extra).await;
    let (status, closed) = arch::advance(&f, &project, "preliminary").await;
    assert_eq!(status, 200, "{closed}");
    assert_eq!(preliminary_status(&f, &project).await, "accepted");
}
