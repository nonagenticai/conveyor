//! The delivered content of ADM phases D, E and H is accepted, stored and approved by the product
//! (conveyor#3157).

use std::collections::{BTreeMap, BTreeSet};

use crate::arch;
use crate::support;

use serde_json::{Value, json};

const DELIVERED: &str = include_str!(
    "../../../docs/conveyor-strategy-architecture-2026-12-19/05-model/ADM-PHASE-ARTEFACTS.json"
);

fn text<'a>(value: &'a Value, field: &str) -> &'a str {
    value[field]
        .as_str()
        .unwrap_or_else(|| panic!("{field} is not a string in {value}"))
}

/// The artefact of one phase with the given type.
fn delivered<'a>(package: &'a Value, phase: &str, key: &str) -> &'a Value {
    let phase_content = &package[phase];
    phase_content["artefacts"]
        .as_array()
        .into_iter()
        .flatten()
        .chain(std::iter::once(&phase_content["artefact"]))
        .find(|artefact| artefact["artifact_type_key"] == key)
        .unwrap_or_else(|| panic!("{phase} delivers no {key}"))
}

/// `(axis_a, axis_b) -> (position, value)`, refusing a repeated cell.
fn cells(entries: &Value) -> BTreeMap<(String, String), (i64, Value)> {
    let rows = entries.as_array().expect("a list of entries");
    let cells: BTreeMap<_, _> = rows
        .iter()
        .map(|row| {
            (
                (
                    text(row, "axis_a").to_owned(),
                    text(row, "axis_b").to_owned(),
                ),
                (
                    row["position"].as_i64().expect("an entry position"),
                    row["value"].clone(),
                ),
            )
        })
        .collect();
    assert_eq!(cells.len(), rows.len(), "two entries share one cell");
    cells
}

/// Record a delivered artefact with the given entries; its stored id.
async fn record(f: &arch::Fixture, project: &str, artefact: &Value, entries: &Value) -> String {
    let key = text(artefact, "artifact_type_key");
    let kind = text(artefact, "artifact_kind");
    let type_id = arch::type_id(&f.running, key).await;
    let mut extra = arch::artifact_extra(f, project, key, kind, type_id).await;
    for field in ["purpose", "scope", "stakeholders"] {
        extra[field] = artefact[field].clone();
    }
    extra["entries"] = entries.clone();
    let created = arch::artifact(
        &f.running,
        text(artefact, "phase_code"),
        text(artefact, "plateau"),
        kind,
        text(artefact, "title"),
        extra,
    )
    .await;
    arch::id_of(&created)
}

/// @verify=ARCHPK.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_delivered_adm_phase_content_is_recorded_and_approved() {
    let package: Value = serde_json::from_str(DELIVERED).expect("the delivered phase content");
    let f = arch::fixture().await;
    arch::tailor(&f, json!({}), json!({})).await;
    let project = arch::project(&f.running, "architecture").await;

    let mut stored = BTreeMap::new();
    for (phase, key) in [
        ("phase_d", "technology_standards"),
        ("phase_e", "gap_analysis"),
        ("phase_e", "candidate_solutions"),
        ("phase_h", "architecture_change_request"),
        ("phase_h", "architecture_requirement"),
    ] {
        let artefact = delivered(&package, phase, key);
        let expected = cells(&artefact["entries"]);
        assert!(!expected.is_empty(), "{key} was delivered without content");

        let id = record(&f, &project, artefact, &artefact["entries"]).await;
        let read = arch::ok(
            &f.running,
            "architecture.artifacts_entries",
            json!({ "id": id }),
            None,
        )
        .await;
        let read = cells(&read["items"]);
        assert_eq!(read, expected, "{key} reads back changed");
        let approved = arch::approve_artifact(&f, &id).await;
        assert_eq!(approved["status"], "approved", "{key}: {approved}");
        stored.insert(key, read);

        // The same artefact without its content is refused.
        let empty = record(&f, &project, artefact, &json!([])).await;
        let (status, refused) = arch::call_as(
            &f.running,
            support::REVIEWER,
            "architecture.artifacts_approve",
            json!({ "id": empty }),
            Some("\"1\""),
        )
        .await;
        assert_eq!(status, 409, "{key} was approved without content: {refused}");
        assert_eq!(
            refused["type"], "architecture_artifact_incomplete",
            "{key}: {refused}"
        );
    }

    // Phase E reconciles two course-of-action schemes: the stored catalogue holds the canonical
    // one, and every earlier proposal maps into it or is closed with a reason.
    let canonical: BTreeSet<&str> = stored["candidate_solutions"]
        .keys()
        .map(|(axis_a, _)| axis_a.as_str())
        .collect();
    assert_eq!(
        canonical,
        BTreeSet::from([
            "COA-01", "COA-02", "COA-03", "COA-04", "COA-05", "COA-06", "COA-07"
        ])
    );
    let reconciled = package["phase_e"]["coa_reconciliation"]
        .as_array()
        .expect("the reconciliation");
    let prior: BTreeSet<&str> = reconciled.iter().map(|row| text(row, "prior_id")).collect();
    assert_eq!(
        prior,
        BTreeSet::from(["COA-N1", "COA-N2", "COA-N3", "COA-N4", "COA-N5", "COA-N6"])
    );
    for row in reconciled {
        match row["canonical_id"].as_str() {
            Some(id) => assert!(
                canonical.contains(id),
                "{id} is not a stored solution: {row}"
            ),
            None => assert!(!text(row, "rationale").trim().is_empty(), "{row}"),
        }
    }
}
