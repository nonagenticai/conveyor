//! T14 — the estate catalogue and draft dispositions (issue #3187 P1; reconciles #2092 P4.2;
//! TOOL.19).
//!
//! Two records must agree with the seed manifests:
//! * `docs/evidence/t14/estate-toolkit-drafts.json` classifies every currently `draft`
//!   `seed/toolkits` manifest exactly once — no published toolkit as `draft_by_design`, no
//!   removed manifest as current, no unclassified draft;
//! * `docs/evidence/t14/toolkit-catalogue.json` gives every service and planned draft named by
//!   SPEC_V2 §12 T14 / §11.2 exactly one recorded status or disposition, consistent with the
//!   manifests and the governing decisions (D56/D60, plan 04 §6, plan 05 §2, plan 06 gaps).

use std::collections::{BTreeMap, BTreeSet};

use conveyor_actions::toolkits::{ToolkitManifest, manifests};
use serde_json::{Value, json};

const DRAFTS: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../docs/evidence/t14/estate-toolkit-drafts.json"
));
const CATALOGUE: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../docs/evidence/t14/toolkit-catalogue.json"
));

const REQUIRED_CATALOGUE_SUBJECTS: &[&str] = &[
    "coding_fleet",
    "strata_rag",
    "strata_ingest",
    "billing_and_licence_reads",
    "webscraper",
    "media_discovery",
    "scientific_processor",
    "lean4_prover",
    "video_compiler",
    "w2v_orchestrator",
    "ops_read_tools",
    "evidence_review",
    "discovery",
    "ahtapol_research_output",
    "ahtapol_decision_modelling",
    "ahtapol_guideline_registry",
    "ahtapol_terminology_broker",
    "ahtapol_r_stats_sidecar",
];

const ALLOWED_STATUSES: &[&str] = &["published", "draft", "disposition"];
const ALLOWED_DISPOSITIONS: &[&str] = &[
    "absorbed",
    "out_of_scope",
    "internal_action",
    "pending_action_registration",
    "pending_draft_entry",
    "pending_slice",
];
const ALLOWED_DECISIONS: &[&str] = &["promoted", "draft_by_design"];

fn non_empty(value: &Value) -> bool {
    value.as_str().is_some_and(|text| !text.trim().is_empty())
}

fn manifest_map(manifests: &[ToolkitManifest]) -> BTreeMap<&str, &ToolkitManifest> {
    manifests
        .iter()
        .map(|manifest| (manifest.key.as_str(), manifest))
        .collect()
}

fn draft_record_problems(manifests: &[ToolkitManifest], doc: &Value) -> Vec<String> {
    let mut problems = Vec::new();
    let rows = match doc.get("drafts").and_then(Value::as_array) {
        Some(rows) => rows,
        None => return vec![format!("draft record carries no drafts array: {doc}")],
    };
    let map = manifest_map(manifests);
    let actual: BTreeSet<&str> = manifests
        .iter()
        .filter(|manifest| manifest.status == "draft")
        .map(|manifest| manifest.key.as_str())
        .collect();
    let mut classified: BTreeSet<String> = BTreeSet::new();
    for (index, row) in rows.iter().enumerate() {
        let toolkit = row
            .get("toolkit")
            .and_then(Value::as_str)
            .filter(|text| !text.trim().is_empty());
        let Some(toolkit) = toolkit else {
            problems.push(format!("draft row {index} names no toolkit: {row}"));
            continue;
        };
        if !classified.insert(toolkit.to_owned()) {
            problems.push(format!(
                "draft record names toolkit {toolkit:?} more than once"
            ));
        }
        let Some(manifest) = map.get(toolkit) else {
            problems.push(format!(
                "draft record classifies {toolkit:?}, which has no current seed/toolkits manifest (removed or unknown)"
            ));
            continue;
        };
        let decision = row.get("decision").and_then(Value::as_str);
        let Some(decision) = decision else {
            problems.push(format!(
                "draft toolkit {toolkit:?} carries no classification decision"
            ));
            continue;
        };
        if !ALLOWED_DECISIONS.contains(&decision) {
            problems.push(format!(
                "draft toolkit {toolkit:?} carries unclassified decision {decision:?}"
            ));
            continue;
        }
        if decision == "draft_by_design" && manifest.status == "published" {
            problems.push(format!(
                "published toolkit {toolkit:?} is classified draft_by_design in the draft record"
            ));
        }
        if manifest.status != "draft" {
            problems.push(format!(
                "draft record names {toolkit:?}, which is {:?} in seed/toolkits, not a current draft",
                manifest.status
            ));
        }
        if decision == "draft_by_design"
            && !row.get("reason").is_some_and(|reason| non_empty(reason))
        {
            problems.push(format!(
                "draft toolkit {toolkit:?} is kept a draft without a stated reason"
            ));
        }
        if decision == "promoted"
            && !row
                .get("promoted_version")
                .is_some_and(|version| !version.is_null())
        {
            problems.push(format!(
                "draft toolkit {toolkit:?} is promoted without promoted_version"
            ));
        }
    }
    for toolkit in actual {
        if !classified.contains(toolkit) {
            problems.push(format!(
                "seed/toolkits draft toolkit {toolkit:?} is unclassified in the draft record"
            ));
        }
    }
    problems
}

fn catalogue_problems(manifests: &[ToolkitManifest], doc: &Value) -> Vec<String> {
    let mut problems = Vec::new();
    if doc.get("schema").and_then(Value::as_str) != Some("t14-toolkit-catalogue/v1") {
        problems.push(format!(
            "catalogue schema is {:?}, not 't14-toolkit-catalogue/v1'",
            doc.get("schema")
        ));
    }
    if !doc.get("recorded_at").is_some_and(non_empty) {
        problems.push("catalogue carries no recorded_at date".to_owned());
    }
    let entries = match doc.get("entries").and_then(Value::as_array) {
        Some(entries) if !entries.is_empty() => entries,
        _ => {
            problems.push("catalogue carries no entries".to_owned());
            return problems;
        }
    };
    let map = manifest_map(manifests);
    let mut subjects: BTreeMap<String, &Value> = BTreeMap::new();
    let mut toolkits: BTreeMap<String, String> = BTreeMap::new();
    for (index, entry) in entries.iter().enumerate() {
        let subject = entry
            .get("subject")
            .and_then(Value::as_str)
            .filter(|text| !text.trim().is_empty());
        let Some(subject) = subject else {
            problems.push(format!("catalogue entry {index} names no subject"));
            continue;
        };
        if subjects.insert(subject.to_owned(), entry).is_some() {
            problems.push(format!(
                "catalogue subject {subject:?} is recorded more than once"
            ));
        }
        let status = entry.get("status").and_then(Value::as_str);
        let Some(status) = status.filter(|value| ALLOWED_STATUSES.contains(value)) else {
            problems.push(format!(
                "catalogue subject {subject:?} carries status {:?}, not published/draft/disposition",
                entry.get("status")
            ));
            continue;
        };
        if !entry.get("governing_decision").is_some_and(non_empty) {
            problems.push(format!(
                "catalogue subject {subject:?} names no governing_decision"
            ));
        }
        if !entry.get("carried_by").is_some_and(non_empty) {
            problems.push(format!("catalogue subject {subject:?} names no carried_by"));
        }
        let toolkit = entry.get("toolkit").and_then(Value::as_str);
        if status == "disposition" {
            if toolkit.is_some_and(|key| !key.trim().is_empty()) {
                problems.push(format!(
                    "catalogue subject {subject:?} is a disposition but names toolkit {toolkit:?}"
                ));
            }
            let disposition = entry.get("disposition").and_then(Value::as_str);
            if !disposition.is_some_and(|value| ALLOWED_DISPOSITIONS.contains(&value)) {
                problems.push(format!(
                    "catalogue disposition {subject:?} carries {:?}, not one of {ALLOWED_DISPOSITIONS:?}",
                    entry.get("disposition")
                ));
            }
        } else {
            let Some(toolkit) = toolkit.filter(|key| !key.trim().is_empty()) else {
                problems.push(format!(
                    "catalogue subject {subject:?} with status {status:?} names no toolkit"
                ));
                continue;
            };
            let Some(manifest) = map.get(toolkit) else {
                problems.push(format!(
                    "catalogue subject {subject:?} names toolkit {toolkit:?}, which has no seed/toolkits manifest"
                ));
                continue;
            };
            if let Some(previous) = toolkits.insert(toolkit.to_owned(), subject.to_owned()) {
                problems.push(format!(
                    "manifest toolkit {toolkit:?} is recorded by both {previous:?} and {subject:?}"
                ));
            }
            if manifest.status != status {
                problems.push(format!(
                    "catalogue subject {subject:?} records toolkit {toolkit:?} as {status:?} but seed/toolkits/{toolkit}.json declares {:?}",
                    manifest.status
                ));
            }
        }
    }
    for subject in REQUIRED_CATALOGUE_SUBJECTS {
        if !subjects.contains_key(*subject) {
            problems.push(format!(
                "catalogue is missing SPEC_V2 §12 T14 subject {subject:?}"
            ));
        }
    }
    for toolkit in map.keys() {
        if !toolkits.contains_key(*toolkit) {
            problems.push(format!(
                "seed/toolkits manifest {toolkit:?} has no catalogue entry"
            ));
        }
    }
    for subject in [
        "evidence_review",
        "ahtapol_research_output",
        "ahtapol_decision_modelling",
        "ahtapol_guideline_registry",
        "ahtapol_terminology_broker",
        "ahtapol_r_stats_sidecar",
    ] {
        if let Some(entry) = subjects.get(subject) {
            let status = entry.get("status").and_then(Value::as_str);
            let disposition = entry.get("disposition").and_then(Value::as_str);
            if status != Some("disposition")
                || !disposition.is_some_and(|value| value.starts_with("pending_"))
            {
                problems.push(format!(
                    "catalogue subject {subject:?} must record a pending draft/action-registration disposition"
                ));
            }
        }
    }
    for (subject, wanted) in [
        ("video_compiler", "absorbed"),
        ("w2v_orchestrator", "out_of_scope"),
    ] {
        if let Some(entry) = subjects.get(subject) {
            let status = entry.get("status").and_then(Value::as_str);
            let disposition = entry.get("disposition").and_then(Value::as_str);
            if status != Some("disposition") || disposition != Some(wanted) {
                problems.push(format!(
                    "catalogue subject {subject:?} must record the {wanted:?} disposition"
                ));
            }
        }
    }
    if let Some(discovery) = subjects.get("discovery") {
        if let Some(manifest) = map.get("discovery") {
            if discovery.get("status").and_then(Value::as_str) != Some(manifest.status.as_str()) {
                problems.push(format!(
                    "catalogue discovery status {:?} disagrees with seed/toolkits/discovery.json {:?}",
                    discovery.get("status"),
                    manifest.status
                ));
            }
        }
        if !discovery
            .get("governing_decision")
            .and_then(Value::as_str)
            .is_some_and(|decision| decision.contains("D56"))
        {
            problems.push(
                "catalogue discovery entry does not record the D56/D60 entering-state decision"
                    .to_owned(),
            );
        }
    }
    problems
}

fn names(problems: &[String], needle: &str) -> bool {
    problems.iter().any(|problem| problem.contains(needle))
}

/// @verify=TOOL.19
#[test]
fn the_draft_record_matches_the_seed_manifests() {
    let doc: Value = serde_json::from_str(DRAFTS).expect("the T14 draft decision evidence parses");
    assert_eq!(
        doc["@verify"], "TOOL.19",
        "the evidence names this scenario: {doc}"
    );
    let embedded = manifests().expect("the embedded toolkit manifests parse");
    let problems = draft_record_problems(&embedded, &doc);
    assert!(
        problems.is_empty(),
        "the T14 draft record disagrees with the seed manifests: {problems:?}"
    );

    // Negative fixtures: a stale record, a missing draft, a removed manifest and an
    // unclassified row are each refused naming the toolkit.
    let published = json!({"drafts": [{
        "toolkit": "retrieval",
        "decision": "draft_by_design",
        "reason": "stale"
    }]});
    let stale = draft_record_problems(&embedded, &published);
    assert!(
        names(&stale, "retrieval") && stale.iter().any(|problem| problem.contains("published")),
        "a published toolkit classified draft_by_design must be refused by name: {stale:?}"
    );
    let empty = json!({"drafts": []});
    let missing = draft_record_problems(&embedded, &empty);
    for draft in embedded
        .iter()
        .filter(|manifest| manifest.status == "draft")
    {
        assert!(
            names(&missing, &draft.key),
            "an unclassified draft {:?} must be named: {missing:?}",
            draft.key
        );
    }
    let removed = json!({"drafts": [{
        "toolkit": "artifacts",
        "decision": "draft_by_design",
        "reason": "removed by #450"
    }]});
    let removed_problems = draft_record_problems(&embedded, &removed);
    assert!(
        names(&removed_problems, "artifacts"),
        "a removed manifest must be refused by name: {removed_problems:?}"
    );
    let unclassified = json!({"drafts": [{
        "toolkit": "github",
        "decision": "pending",
        "reason": "not a decision"
    }]});
    let unclassified_problems = draft_record_problems(&embedded, &unclassified);
    assert!(
        names(&unclassified_problems, "github"),
        "an unknown decision must name the toolkit: {unclassified_problems:?}"
    );
}

#[test]
fn the_catalogue_records_every_spec_t14_service_and_draft() {
    let doc: Value = serde_json::from_str(CATALOGUE).expect("the T14 catalogue record parses");
    let embedded = manifests().expect("the embedded toolkit manifests parse");
    let problems = catalogue_problems(&embedded, &doc);
    assert!(
        problems.is_empty(),
        "the T14 catalogue disagrees with the seed manifests or SPEC_V2 §12 T14: {problems:?}"
    );

    // Negative fixtures: a missing subject, a duplicate, a status mismatch and a missing
    // pending disposition are refused naming the subject/toolkit.
    let mut entries = doc["entries"].as_array().expect("entries").clone();
    let before = entries.len();
    entries.retain(|entry| entry["subject"] != "evidence_review");
    assert_eq!(entries.len(), before - 1);
    let missing = catalogue_problems(
        &embedded,
        &json!({"schema": "t14-toolkit-catalogue/v1", "recorded_at": "2026-12-21", "entries": entries}),
    );
    assert!(
        names(&missing, "evidence_review"),
        "a missing SPEC subject must be named: {missing:?}"
    );

    let mut duplicated = doc["entries"].as_array().expect("entries").clone();
    let copy = duplicated[0].clone();
    duplicated.push(copy);
    let dup_problems = catalogue_problems(
        &embedded,
        &json!({"schema": "t14-toolkit-catalogue/v1", "recorded_at": "2026-12-21", "entries": duplicated}),
    );
    assert!(
        dup_problems
            .iter()
            .any(|problem| problem.contains("more than once")),
        "a duplicate subject must be refused: {dup_problems:?}"
    );

    let mut mismatched = doc["entries"].as_array().expect("entries").clone();
    for entry in &mut mismatched {
        if entry["subject"] == "webscraper" {
            entry["status"] = json!("draft");
        }
    }
    let mismatch = catalogue_problems(
        &embedded,
        &json!({"schema": "t14-toolkit-catalogue/v1", "recorded_at": "2026-12-21", "entries": mismatched}),
    );
    assert!(
        names(&mismatch, "webscraper"),
        "a catalogue/manifest status mismatch must name the toolkit: {mismatch:?}"
    );

    let mut pending = doc["entries"].as_array().expect("entries").clone();
    for entry in &mut pending {
        if entry["subject"] == "evidence_review" {
            entry["disposition"] = json!("absorbed");
        }
    }
    let pending_problems = catalogue_problems(
        &embedded,
        &json!({"schema": "t14-toolkit-catalogue/v1", "recorded_at": "2026-12-21", "entries": pending}),
    );
    assert!(
        names(&pending_problems, "evidence_review"),
        "the pending draft/action-registration rule must name the subject: {pending_problems:?}"
    );
}
