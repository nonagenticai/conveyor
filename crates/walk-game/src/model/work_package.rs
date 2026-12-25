//! The work-package gallery's decisions (#3586 BGG.9).
//!
//! The work-package screen already reads `cards.spec_get`, `runs.list` and the project record;
//! these helpers turn those answers into the story, the six INVEST rows, one row per acceptance
//! scenario with the Definition-of-Done evidence that proved it, the live record links and the
//! station entry target. Plain data so the native tests drive every branch without a browser.

use serde_json::{Value, json};

/// The six INVEST criteria in the specification's order: `(key, display label)`.
pub const INVEST: [(&str, &str); 6] = [
    ("independent", "Independent"),
    ("negotiable", "Negotiable"),
    ("valuable", "Valuable"),
    ("estimable", "Estimable"),
    ("small", "Small"),
    ("testable", "Testable"),
];

/// The seeded O1 work-package stations and the package each one opens.
pub const STATION_PACKAGES: [(&str, &str); 3] = [
    ("cellWP-101", "WP-101"),
    ("cellWP-102", "WP-102"),
    ("cellWP-103", "WP-103"),
];

/// The project catalogue a station without a resolvable package degrades to.
pub const CATALOGUE_ROUTE: &str = "/projects";

/// The package a station room serves, when the room is an O1 work-package station.
pub fn station_package(room: &str) -> Option<&'static str> {
    STATION_PACKAGES
        .iter()
        .find_map(|&(code, package)| (code == room).then_some(package))
}

/// The stable L4 work-package route for one card of one project.
pub fn work_package_route(project_id: &str, card_id: &str) -> String {
    format!("/projects/{project_id}/wp/{card_id}")
}

/// The read a station entry makes to find the package's project: one run row carries the
/// project id, and a package with no run row degrades to the catalogue.
pub fn entry_lookup(card_id: &str) -> (&'static str, Value) {
    ("runs.list", json!({ "card_id": card_id, "limit": 1 }))
}

/// The project id of the first run row, when the answer carries one.
pub fn project_of_runs(output: &Value) -> Option<String> {
    let rows = output
        .get("items")
        .and_then(Value::as_array)
        .or_else(|| output.get("rows").and_then(Value::as_array))
        .or_else(|| output.as_array())?;
    rows.iter().find_map(|row| {
        row.get("project_id")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|id| !id.is_empty())
            .map(str::to_owned)
    })
}

/// Where a station entry goes: the package's own screen when its project is known, otherwise
/// the catalogue (a station without a package never invents a project id).
pub fn entry_target(card_id: &str, project_id: Option<&str>) -> String {
    match project_id.map(str::trim).filter(|id| !id.is_empty()) {
        Some(project) => work_package_route(project, card_id),
        None => CATALOGUE_ROUTE.to_string(),
    }
}

/// One INVEST criterion's state from the stored `dor` object.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InvestRow {
    pub key: &'static str,
    pub label: &'static str,
    pub met: bool,
    pub evidence: String,
}

/// The six INVEST rows in specification order; an absent or malformed criterion is unmet.
pub fn invest_rows(dor: &Value) -> Vec<InvestRow> {
    INVEST
        .iter()
        .map(|&(key, label)| {
            let entry = dor.get(key);
            let met = entry
                .and_then(|entry| entry.get("met"))
                .and_then(Value::as_bool)
                .unwrap_or(false);
            let evidence = entry
                .and_then(|entry| entry.get("evidence"))
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|text| !text.is_empty())
                .unwrap_or("no evidence recorded")
                .to_owned();
            InvestRow {
                key,
                label,
                met,
                evidence,
            }
        })
        .collect()
}

/// One INVEST row's text: `Independent · met · evidence`.
pub fn invest_label(row: &InvestRow) -> String {
    format!(
        "{} · {} · {}",
        row.label,
        if row.met { "met" } else { "unmet" },
        row.evidence
    )
}

/// The user story sentence from the stored spec, or `None` when its clauses are blank.
pub fn story_sentence(spec: &Value) -> Option<String> {
    let clause = |key: &str| {
        spec.get(key)
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|text| !text.is_empty())
    };
    Some(format!(
        "As a {}, I want {}, so that {}.",
        clause("story_persona")?,
        clause("story_action")?,
        clause("story_benefit")?
    ))
}

/// One acceptance scenario joined to the Definition-of-Done row that proves it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScenarioRow {
    pub key: String,
    pub name: String,
    pub verify: String,
    pub steps: String,
    pub verified: bool,
    pub evidence: String,
}

fn short_id(id: &str) -> String {
    let trimmed = id.trim();
    trimmed.chars().take(8).collect()
}

/// One evidence item's readable label: a run, a step, or the item's own fields.
pub fn evidence_label(item: &Value) -> String {
    if let Some(run) = item
        .get("run_id")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|id| !id.is_empty())
    {
        return format!("run {}", short_id(run));
    }
    if let Some(step) = item
        .get("step_id")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|id| !id.is_empty())
    {
        return format!("step {}", short_id(step));
    }
    if let Some(text) = item.as_str().map(str::trim).filter(|text| !text.is_empty()) {
        return text.to_owned();
    }
    if let Some(object) = item.as_object() {
        let mut parts: Vec<String> = object
            .iter()
            .filter_map(|(key, value)| match value {
                Value::String(text) if !text.trim().is_empty() => {
                    Some(format!("{key} {}", text.trim()))
                }
                Value::Number(number) => Some(format!("{key} {number}")),
                Value::Bool(flag) => Some(format!("{key} {flag}")),
                _ => None,
            })
            .collect();
        parts.sort();
        if !parts.is_empty() {
            return parts.join(", ");
        }
    }
    if item.is_null() {
        return "no evidence recorded".to_string();
    }
    let rendered = item.to_string();
    if rendered.chars().count() > 60 {
        let mut short: String = rendered.chars().take(57).collect();
        short.push('…');
        short
    } else {
        rendered
    }
}

/// The evidence text of one DoD row: its labels joined, or the honest empty phrase.
pub fn evidence_text(items: &[Value]) -> String {
    let labels: Vec<String> = items
        .iter()
        .filter(|item| !item.is_null())
        .map(evidence_label)
        .collect();
    if labels.is_empty() {
        "no evidence recorded".to_string()
    } else {
        labels.join(", ")
    }
}

fn step_list(value: &Value, lead: &str) -> Vec<String> {
    value
        .as_array()
        .map(|steps| {
            steps
                .iter()
                .filter_map(Value::as_str)
                .map(str::trim)
                .filter(|text| !text.is_empty())
                .map(|text| format!("{lead} {text}"))
                .collect()
        })
        .unwrap_or_default()
}

/// One row per Gherkin scenario from a `cards.spec_get` answer, joined to its DoD row by key.
pub fn scenario_rows(page: &Value) -> Vec<ScenarioRow> {
    let scenarios = page
        .get("scenarios")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let dod = page
        .get("dod")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    scenarios
        .iter()
        .map(|scenario| {
            let key = scenario
                .get("key")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .trim()
                .to_owned();
            let name = scenario
                .get("name")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .trim()
                .to_owned();
            let verify = scenario
                .get("verify")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .trim()
                .to_owned();
            let mut steps = Vec::new();
            steps.extend(step_list(
                scenario.get("given").unwrap_or(&Value::Null),
                "Given",
            ));
            steps.extend(step_list(
                scenario.get("when").unwrap_or(&Value::Null),
                "When",
            ));
            steps.extend(step_list(
                scenario.get("then").unwrap_or(&Value::Null),
                "Then",
            ));
            let row = dod.iter().find(|row| {
                row.get("scenario")
                    .and_then(Value::as_str)
                    .is_some_and(|name| name == key)
            });
            let verified = row
                .and_then(|row| row.get("verified"))
                .and_then(Value::as_bool)
                .unwrap_or(false);
            let evidence = row
                .and_then(|row| row.get("evidence"))
                .and_then(Value::as_array)
                .map(|items| evidence_text(items))
                .unwrap_or_else(|| "no evidence recorded".to_string());
            ScenarioRow {
                key,
                name,
                verify,
                steps: steps.join(". "),
                verified,
                evidence,
            }
        })
        .collect()
}

/// One live record link the gallery offers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecordLink {
    pub key: String,
    pub label: String,
    pub route: String,
}

/// The live record links: the project, the card and up to five distinct runs, in that order.
pub fn record_links(project_id: Option<&str>, card_id: &str, runs: &[Value]) -> Vec<RecordLink> {
    let mut links = Vec::new();
    if let Some(project) = project_id.map(str::trim).filter(|id| !id.is_empty()) {
        links.push(RecordLink {
            key: "wp.link.project".to_string(),
            label: format!("Open project {}", short_id(project)),
            route: format!("/projects/{project}"),
        });
    }
    let card = card_id.trim();
    if !card.is_empty() {
        links.push(RecordLink {
            key: "wp.link.card".to_string(),
            label: format!("Open card {}", short_id(card)),
            route: format!("/card/{card}"),
        });
    }
    let mut seen: Vec<String> = Vec::new();
    for run in runs {
        let Some(id) = run
            .get("id")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|id| !id.is_empty())
        else {
            continue;
        };
        if seen.iter().any(|known| known == id) {
            continue;
        }
        seen.push(id.to_string());
        links.push(RecordLink {
            key: format!("wp.link.run.{id}"),
            label: format!("Open run {}", short_id(id)),
            route: format!("/runs/{id}"),
        });
        if seen.len() >= 5 {
            break;
        }
    }
    links
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_package_station_names_its_package_and_other_rooms_degrade() {
        assert_eq!(station_package("cellWP-101"), Some("WP-101"));
        assert_eq!(station_package("cellWP-103"), Some("WP-103"));
        assert_eq!(station_package("op0"), None);
        assert_eq!(entry_target("WP-101", Some("p1")), "/projects/p1/wp/WP-101");
        assert_eq!(entry_target("WP-101", None), CATALOGUE_ROUTE);
        assert_eq!(entry_target("WP-101", Some("  ")), CATALOGUE_ROUTE);
    }

    #[test]
    fn the_entry_lookup_reads_the_first_run_project() {
        let (action, input) = entry_lookup("WP-101");
        assert_eq!(action, "runs.list");
        assert_eq!(input, json!({ "card_id": "WP-101", "limit": 1 }));
        let output = json!({ "items": [{ "id": "r1", "project_id": "p1" }] });
        assert_eq!(project_of_runs(&output).as_deref(), Some("p1"));
        let empty = json!({ "items": [{ "id": "r1" }] });
        assert_eq!(project_of_runs(&empty), None);
        let bare = json!([{ "project_id": "p2" }]);
        assert_eq!(project_of_runs(&bare).as_deref(), Some("p2"));
    }

    #[test]
    fn the_story_needs_all_three_clauses() {
        let spec = json!({
            "story_persona": "gemba walker",
            "story_action": "open a work package from its station",
            "story_benefit": "delivery evidence is visible in the building"
        });
        assert_eq!(
            story_sentence(&spec).as_deref(),
            Some(
                "As a gemba walker, I want open a work package from its station, so that delivery evidence is visible in the building."
            )
        );
        assert_eq!(story_sentence(&json!({ "story_persona": "x" })), None);
    }

    #[test]
    fn the_six_invest_rows_keep_order_and_report_absent_criteria_unmet() {
        let dor = json!({
            "independent": { "met": true, "evidence": "touches new files only" },
            "testable": { "met": true, "evidence": "BGG.9" },
            "small": { "met": false, "evidence": "one issue" }
        });
        let rows = invest_rows(&dor);
        assert_eq!(rows.len(), 6);
        assert_eq!(rows[0].key, "independent");
        assert!(rows[0].met);
        assert_eq!(rows[1].key, "negotiable");
        assert!(!rows[1].met);
        assert_eq!(rows[1].evidence, "no evidence recorded");
        assert_eq!(
            invest_label(&rows[0]),
            "Independent · met · touches new files only"
        );
        assert_eq!(rows[5].label, "Testable");
        assert!(rows[5].met);
    }

    #[test]
    fn scenarios_join_their_dod_row_and_summarise_evidence() {
        let page = json!({
            "scenarios": [
                {
                    "key": "P1.1",
                    "name": "the gallery lists the story",
                    "given": ["a signed-in player"],
                    "when": ["the player opens the package"],
                    "then": ["the story is listed", "the evidence is listed"],
                    "verify": "BGG.9"
                },
                {
                    "key": "P1.2",
                    "name": "unproven scenario",
                    "given": [],
                    "when": [],
                    "then": [],
                    "verify": "BGG.9b"
                }
            ],
            "dod": [
                {
                    "scenario": "P1.1",
                    "verified": true,
                    "evidence": [
                        { "run_id": "01a2a6fe-197b-7ec8" },
                        { "step_id": "0198c0de-0000-7000" }
                    ]
                }
            ]
        });
        let rows = scenario_rows(&page);
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].key, "P1.1");
        assert_eq!(rows[0].verify, "BGG.9");
        assert_eq!(
            rows[0].steps,
            "Given a signed-in player. When the player opens the package. Then the story is listed. Then the evidence is listed"
        );
        assert!(rows[0].verified);
        assert_eq!(rows[0].evidence, "run 01a2a6fe, step 0198c0de");
        assert!(!rows[1].verified);
        assert_eq!(rows[1].evidence, "no evidence recorded");
    }

    #[test]
    fn evidence_labels_read_named_fields_and_refuse_to_panic_on_other_values() {
        assert_eq!(
            evidence_label(&json!({ "run_id": "abcdef0123" })),
            "run abcdef01"
        );
        assert_eq!(
            evidence_label(&json!({ "command": "bash check.sh", "verdict": "ok" })),
            "command bash check.sh, verdict ok"
        );
        assert_eq!(evidence_label(&json!(null)), "no evidence recorded");
        assert_eq!(
            evidence_text(&[json!({ "run_id": "r1r1r1r1" }), Value::Null]),
            "run r1r1r1r1"
        );
    }

    #[test]
    fn record_links_cover_project_card_and_distinct_runs_only() {
        let runs = vec![
            json!({ "id": "r1" }),
            json!({ "id": "r1" }),
            json!({ "id": "" }),
            json!({ "id": "r2" }),
        ];
        let links = record_links(Some("p1"), "c1", &runs);
        let keys: Vec<&str> = links.iter().map(|link| link.key.as_str()).collect();
        assert_eq!(
            keys,
            [
                "wp.link.project",
                "wp.link.card",
                "wp.link.run.r1",
                "wp.link.run.r2"
            ]
        );
        assert_eq!(links[0].route, "/projects/p1");
        assert_eq!(links[1].route, "/card/c1");
        assert_eq!(links[2].route, "/runs/r1");
        assert_eq!(links[2].label, "Open run r1");
        let no_project = record_links(None, "", &[]);
        assert!(no_project.is_empty());
    }
}
