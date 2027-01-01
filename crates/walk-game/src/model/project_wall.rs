//! The project wall's decisions (#3677 BGG.24).
//!
//! Pure parsers over the settled `/projects/:project_id` reads — `GET /api/projects/$project_id`
//! (ProjectView), the WBS tree, baselines, registers, the project-scoped organisation chart and
//! RACI matrix, and one `cards.spec_get` answer per WBS row carrying a card. Every function
//! returns rows only from fields the contract carries; a malformed or absent field yields no
//! row rather than a fabricated value, and proof exists only when a DoD row is verified with
//! recorded evidence. Plain data so the native tests drive every branch without a browser.

use std::collections::BTreeMap;

use serde_json::Value;

use crate::model::work_package;

/// One labelled row of a project-wall section; the panel draws `label - detail`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WallRow {
    /// The row's leading field.
    pub label: String,
    /// The row's trailing fields.
    pub detail: String,
}

impl WallRow {
    /// One row from its label and detail.
    pub fn new(label: impl Into<String>, detail: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            detail: detail.into(),
        }
    }

    /// The row as one line: `label - detail`.
    pub fn line(&self) -> String {
        format!("{} - {}", self.label, self.detail)
    }
}

/// One card's `cards.spec_get` answer, or the server's refusal verbatim.
#[derive(Clone, Debug, PartialEq)]
pub enum SpecState {
    /// The read answered with the spec page.
    Loaded(Value),
    /// The read failed or was refused; the problem text.
    Failed(String),
}

/// The first eight characters of an id, for compact row labels.
pub fn short(id: &str) -> &str {
    let trimmed = id.trim();
    trimmed.get(..8).unwrap_or(trimmed)
}

fn text<'a>(value: &'a Value, key: &str) -> Option<&'a str> {
    value
        .get(key)
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|text| !text.is_empty())
}

fn date10(value: &str) -> &str {
    let trimmed = value.trim();
    trimmed.get(..10).unwrap_or(trimmed)
}

fn page_rows(value: &Value) -> Vec<&Value> {
    if let Some(items) = value.get("items").and_then(Value::as_array) {
        return items.iter().collect();
    }
    if let Some(items) = value.as_array() {
        return items.iter().collect();
    }
    Vec::new()
}

/// The project a `GET /api/projects/$project_id` answer carries: the record nested under
/// `project`, or the value itself when a caller already holds the bare project.
pub fn project_of(view: &Value) -> Option<&Value> {
    if let Some(project) = view.get("project").filter(|project| project.is_object()) {
        return Some(project);
    }
    view.is_object().then_some(view)
}

/// The project heading from the `GET /api/projects/$project_id` answer:
/// `Project: KEY Name - status` (or `Project: Name - status` without a key).
pub fn project_line(view: &Value) -> Option<String> {
    let project = project_of(view)?;
    let name = text(project, "name")?;
    let status = text(project, "status").unwrap_or("status unknown");
    Some(match text(project, "key") {
        Some(key) => format!("Project: {key} {name} - {status}"),
        None => format!("Project: {name} - {status}"),
    })
}

/// The closure state from the project read: its status, plus the recorded close or reopen
/// reason when one is stored on `meta`.
pub fn closure_rows(view: &Value) -> Vec<WallRow> {
    let Some(project) = project_of(view) else {
        return Vec::new();
    };
    let Some(status) = text(project, "status") else {
        return Vec::new();
    };
    let mut detail = format!("status {status}");
    let meta = project.get("meta");
    if let Some(reason) = meta.and_then(|meta| text(meta, "close_reason")) {
        detail.push_str(&format!(" - close reason: {reason}"));
    } else if let Some(reason) = meta.and_then(|meta| text(meta, "reopen_reason")) {
        detail.push_str(&format!(" - reopen reason: {reason}"));
    }
    vec![WallRow::new("Closure", detail)]
}

/// The delivery timeline: each WBS node (`kind - status`, with its card when linked).
pub fn wbs_rows(wbs: &Value) -> Vec<WallRow> {
    page_rows(wbs)
        .into_iter()
        .filter_map(|row| {
            let title = text(row, "title")?;
            let kind = text(row, "kind").unwrap_or("item");
            let status = text(row, "status").unwrap_or("status unknown");
            let mut detail = format!("{kind} - {status}");
            if let Some(card) = text(row, "card_id") {
                detail.push_str(&format!(" - card {}", short(card)));
            }
            Some(WallRow::new(title, detail))
        })
        .collect()
}

/// Each taken baseline: kind and date, with its approval and taker state.
pub fn baseline_rows(baselines: &Value) -> Vec<WallRow> {
    page_rows(baselines)
        .into_iter()
        .filter_map(|row| {
            let kind = text(row, "kind")?;
            let taken = text(row, "taken_at").map(date10).unwrap_or("date unknown");
            let approval = match text(row, "approved_by") {
                Some(approver) => format!("approved by {}", short(approver)),
                None => "not approved".to_string(),
            };
            let taker = match text(row, "taken_by") {
                Some(taker) => format!(" - taken by {}", short(taker)),
                None => String::new(),
            };
            Some(WallRow::new(
                format!("{kind} baseline: {taken}"),
                format!("{approval}{taker}"),
            ))
        })
        .collect()
}

/// Each register row: `kind CODE: title`, with its status, severity and review date.
pub fn register_rows(registers: &Value) -> Vec<WallRow> {
    page_rows(registers)
        .into_iter()
        .filter_map(|row| {
            let title = text(row, "title")?;
            let kind = text(row, "kind").unwrap_or("register");
            let label = match text(row, "code") {
                Some(code) => format!("{kind} {code}: {title}"),
                None => format!("{kind}: {title}"),
            };
            let mut detail = text(row, "status").unwrap_or("status unknown").to_string();
            if let Some(severity) = text(row, "severity") {
                detail.push_str(&format!(" - severity {severity}"));
            }
            if let Some(review) = text(row, "review_at") {
                detail.push_str(&format!(" - review {}", date10(review)));
            }
            Some(WallRow::new(label, detail))
        })
        .collect()
}

/// The distinct card ids the WBS rows carry, in WBS order — one `cards.spec_get` each.
pub fn spec_card_ids(wbs: &Value) -> Vec<String> {
    let mut cards: Vec<String> = Vec::new();
    for row in page_rows(wbs) {
        let Some(card) = text(row, "card_id") else {
            continue;
        };
        if !cards.iter().any(|known| known == card) {
            cards.push(card.to_string());
        }
    }
    cards
}

/// One card's evidence rollup rows: one row per acceptance scenario with its DoD verdict and
/// evidence, a "spec loaded - no acceptance scenarios recorded" row for a spec with no
/// scenarios, or the refusal verbatim when the read failed.
pub fn card_evidence_rows(card_id: &str, spec: &SpecState) -> Vec<WallRow> {
    match spec {
        SpecState::Failed(problem) => vec![WallRow::new(
            format!("card {}", short(card_id)),
            format!("spec unavailable - {problem}"),
        )],
        SpecState::Loaded(page) => {
            let scenarios = work_package::scenario_rows(page);
            if scenarios.is_empty() {
                return vec![WallRow::new(
                    format!("card {}", short(card_id)),
                    "spec loaded - no acceptance scenarios recorded",
                )];
            }
            scenarios
                .iter()
                .map(|scenario| {
                    let verdict = if scenario.verified {
                        format!("verified - {}", scenario.evidence)
                    } else {
                        format!("not verified - {}", scenario.evidence)
                    };
                    WallRow::new(
                        format!(
                            "card {}: {} {}",
                            short(card_id),
                            scenario.key,
                            scenario.name
                        ),
                        verdict,
                    )
                })
                .collect()
        }
    }
}

/// A scenario is proven only when its DoD row is verified and recorded evidence exists.
fn proven(scenario: &work_package::ScenarioRow) -> bool {
    scenario.verified && scenario.evidence != "no evidence recorded"
}

/// Every WBS row carrying a card joins the scenario rows of that card's spec.
pub fn evidence_rows(wbs: &Value, specs: &BTreeMap<String, SpecState>) -> Vec<WallRow> {
    let mut rows = Vec::new();
    for card in spec_card_ids(wbs) {
        if let Some(spec) = specs.get(&card) {
            rows.extend(card_evidence_rows(&card, spec));
        }
    }
    rows
}

/// The done-without-proof rows: every `accepted` work-package WBS node whose card's DoD has a
/// scenario without evidenced sign-off, has no scenarios, has no card, or whose spec could not
/// be read. A node that is not `accepted`, or whose every scenario is proven, yields no row.
pub fn unproven_rows(wbs: &Value, specs: &BTreeMap<String, SpecState>) -> Vec<WallRow> {
    let mut rows = Vec::new();
    for node in page_rows(wbs) {
        if text(node, "kind") != Some("work_package") {
            continue;
        }
        if text(node, "status") != Some("accepted") {
            continue;
        }
        let title = text(node, "title").unwrap_or("work package");
        let Some(card) = text(node, "card_id") else {
            rows.push(WallRow::new(
                title,
                "accepted without proof - no card is linked",
            ));
            continue;
        };
        match specs.get(card) {
            Some(SpecState::Loaded(page)) => {
                let scenarios = work_package::scenario_rows(page);
                if scenarios.is_empty() {
                    rows.push(WallRow::new(
                        title,
                        format!(
                            "accepted without proof - card {} has no acceptance scenarios",
                            short(card)
                        ),
                    ));
                } else {
                    let lacking = scenarios
                        .iter()
                        .filter(|scenario| !proven(scenario))
                        .count();
                    if lacking > 0 {
                        rows.push(WallRow::new(
                            title,
                            format!(
                                "accepted without proof - {lacking} of {} scenarios lack evidenced sign-off on card {}",
                                scenarios.len(),
                                short(card)
                            ),
                        ));
                    }
                }
            }
            Some(SpecState::Failed(problem)) => rows.push(WallRow::new(
                title,
                format!("accepted - proof unavailable: {problem}"),
            )),
            None => rows.push(WallRow::new(
                title,
                format!("accepted - proof not read for card {}", short(card)),
            )),
        }
    }
    rows
}

/// Each seat in the project-scoped organisation chart: `scope - status - holder|vacant`.
pub fn seat_rows(chart: &Value) -> Vec<WallRow> {
    chart
        .get("nodes")
        .and_then(Value::as_array)
        .map(|nodes| {
            nodes
                .iter()
                .filter_map(|node| {
                    let title = text(node, "title")?;
                    let scope = text(node, "scope_kind").unwrap_or("scope");
                    let status = text(node, "status").unwrap_or("status unknown");
                    let holder = match text(node, "holder_user_id") {
                        Some(holder) => format!("holder {}", short(holder)),
                        None => "vacant".to_string(),
                    };
                    Some(WallRow::new(
                        title,
                        format!("{scope} - {status} - {holder}"),
                    ))
                })
                .collect()
        })
        .unwrap_or_default()
}

/// The project-scoped RACI matrix: a positions summary row, then one row per subject with its
/// seat letters and complete/incomplete state.
pub fn raci_rows(matrix: &Value) -> Vec<WallRow> {
    let mut rows = Vec::new();
    let positions: Vec<(String, String)> = matrix
        .get("positions")
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter_map(|position| {
                    let id = text(position, "position_id")?.to_string();
                    let title = text(position, "title")
                        .map(str::to_string)
                        .unwrap_or_else(|| format!("seat {}", short(&id)));
                    Some((id, title))
                })
                .collect()
        })
        .unwrap_or_default();
    let mut summary = if positions.is_empty() {
        "no seats defined".to_string()
    } else {
        positions
            .iter()
            .map(|(_, title)| title.clone())
            .collect::<Vec<_>>()
            .join(", ")
    };
    if matrix.get("sole_holder").and_then(Value::as_bool) == Some(true) {
        summary.push_str(" - sole holder");
    }
    rows.push(WallRow::new("RACI positions", summary));
    let title_of = |id: &str| {
        positions
            .iter()
            .find(|(known, _)| known == id)
            .map(|(_, title)| title.clone())
            .unwrap_or_else(|| format!("seat {}", short(id)))
    };
    for row in matrix
        .get("rows")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
    {
        let Some(kind) = text(row, "subject_kind") else {
            continue;
        };
        let Some(subject) = text(row, "subject_id") else {
            continue;
        };
        let letters: Vec<String> = row
            .get("cells")
            .and_then(Value::as_array)
            .map(|cells| {
                cells
                    .iter()
                    .filter_map(|cell| {
                        let seat = text(cell, "position_id")?;
                        let letter = text(cell, "letter")?;
                        Some(format!("{} {letter}", title_of(seat)))
                    })
                    .collect()
            })
            .unwrap_or_default();
        let mut detail = if letters.is_empty() {
            "no letters".to_string()
        } else {
            letters.join(", ")
        };
        let complete = row
            .get("complete")
            .and_then(Value::as_bool)
            .unwrap_or(false);
        detail.push_str(if complete {
            " - complete"
        } else {
            " - incomplete"
        });
        rows.push(WallRow::new(format!("{kind} {}", short(subject)), detail));
    }
    rows
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn the_project_line_and_closure_state_come_from_the_project_view() {
        let view = json!({
            "project": {
                "id": "p1",
                "key": "PRJ",
                "name": "Conveyor X",
                "status": "closed",
                "meta": { "close_reason": "delivered" }
            },
            "boards": [],
            "repositories": []
        });
        assert_eq!(
            project_line(&view).as_deref(),
            Some("Project: PRJ Conveyor X - closed")
        );
        assert_eq!(
            closure_rows(&view)[0].line(),
            "Closure - status closed - close reason: delivered"
        );
        let flat = json!({ "name": "Solo", "status": "active" });
        assert_eq!(
            project_line(&flat).as_deref(),
            Some("Project: Solo - active")
        );
        assert_eq!(closure_rows(&flat)[0].line(), "Closure - status active");
        let reopened = json!({ "project": { "name": "Solo", "status": "active", "meta": { "reopen_reason": "defect" } } });
        assert_eq!(
            closure_rows(&reopened)[0].line(),
            "Closure - status active - reopen reason: defect"
        );
    }

    #[test]
    fn the_timeline_lists_wbs_nodes_and_baselines() {
        let wbs = json!({
            "items": [
                { "id": "w1", "kind": "deliverable", "title": "Flow dashboard", "status": "open" },
                { "id": "w2", "kind": "work_package", "title": "Wall panel", "status": "accepted", "card_id": "card123456789" }
            ],
            "next_cursor": null
        });
        let rows = wbs_rows(&wbs);
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].line(), "Flow dashboard - deliverable - open");
        assert_eq!(
            rows[1].line(),
            "Wall panel - work_package - accepted - card card1234"
        );
        let baselines = json!({
            "items": [
                {
                    "id": "b1",
                    "kind": "scope",
                    "taken_at": "2026-12-20T09:00:00Z",
                    "taken_by": "taker12345678",
                    "approved_by": "approver12345678"
                },
                { "id": "b2", "kind": "cost", "taken_at": "2026-12-21T09:00:00Z", "taken_by": "taker12345678" }
            ]
        });
        let rows = baseline_rows(&baselines);
        assert_eq!(rows.len(), 2);
        assert_eq!(
            rows[0].line(),
            "scope baseline: 2026-12-20 - approved by approver - taken by taker123"
        );
        assert_eq!(
            rows[1].line(),
            "cost baseline: 2026-12-21 - not approved - taken by taker123"
        );
    }

    #[test]
    fn the_register_rows_name_kind_code_status_severity_and_review() {
        let registers = json!({
            "items": [
                {
                    "id": "r1",
                    "kind": "risk",
                    "code": "R-01",
                    "title": "API latency",
                    "status": "open",
                    "severity": "high",
                    "review_at": "2027-01-15"
                },
                { "id": "r2", "kind": "issue", "title": "Flaky build", "status": "closed" }
            ]
        });
        let rows = register_rows(&registers);
        assert_eq!(
            rows[0].line(),
            "risk R-01: API latency - open - severity high - review 2027-01-15"
        );
        assert_eq!(rows[1].line(), "issue: Flaky build - closed");
    }

    #[test]
    fn the_evidence_rollup_joins_scenarios_to_dod_evidence() {
        let wbs = json!({
            "items": [
                {
                    "id": "w1",
                    "kind": "work_package",
                    "title": "Wall panel",
                    "status": "accepted",
                    "card_id": "card123456789"
                }
            ]
        });
        assert_eq!(spec_card_ids(&wbs), vec!["card123456789".to_string()]);
        let page = json!({
            "scenarios": [
                { "key": "P1.1", "name": "the panel renders", "verify": "BGG.24" },
                { "key": "P1.2", "name": "the panel denies", "verify": "BGG.24b" }
            ],
            "dod": [
                { "scenario": "P1.1", "verified": true, "evidence": [{ "run_id": "run-abcdef12" }] },
                { "scenario": "P1.2", "verified": false, "evidence": [] }
            ]
        });
        let mut specs = BTreeMap::new();
        specs.insert("card123456789".to_string(), SpecState::Loaded(page));
        let rows = evidence_rows(&wbs, &specs);
        assert_eq!(rows.len(), 2);
        assert_eq!(
            rows[0].line(),
            "card card1234: P1.1 the panel renders - verified - run run-abcd"
        );
        assert_eq!(
            rows[1].line(),
            "card card1234: P1.2 the panel denies - not verified - no evidence recorded"
        );
        let empty = card_evidence_rows(
            "card123456789",
            &SpecState::Loaded(json!({ "scenarios": [], "dod": [] })),
        );
        assert_eq!(
            empty[0].line(),
            "card card1234 - spec loaded - no acceptance scenarios recorded"
        );
        let failed = card_evidence_rows("card123456789", &SpecState::Failed("403 refused".into()));
        assert_eq!(
            failed[0].line(),
            "card card1234 - spec unavailable - 403 refused"
        );
    }

    #[test]
    fn the_unproven_rows_flag_accepted_work_packages_without_proof() {
        let wbs = json!({
            "items": [
                { "id": "w1", "kind": "work_package", "title": "Proven", "status": "accepted", "card_id": "card-proven-0001" },
                { "id": "w2", "kind": "work_package", "title": "Unproven", "status": "accepted", "card_id": "card-unproven-01" },
                { "id": "w3", "kind": "work_package", "title": "Open", "status": "open", "card_id": "card-unproven-01" },
                { "id": "w4", "kind": "work_package", "title": "Cardless", "status": "accepted" },
                { "id": "w5", "kind": "work_package", "title": "Refused", "status": "accepted", "card_id": "card-refused-001" },
                { "id": "w6", "kind": "work_package", "title": "Unread", "status": "accepted", "card_id": "card-unread-0001" },
                { "id": "w7", "kind": "deliverable", "title": "Deliverable", "status": "accepted" }
            ]
        });
        let mut specs = BTreeMap::new();
        let proven = json!({
            "scenarios": [{ "key": "P1.1", "name": "ok", "verify": "V1" }],
            "dod": [{ "scenario": "P1.1", "verified": true, "evidence": [{ "run_id": "run-1" }] }]
        });
        specs.insert("card-proven-0001".to_string(), SpecState::Loaded(proven));
        let half = json!({
            "scenarios": [
                { "key": "P1.1", "name": "ok", "verify": "V1" },
                { "key": "P1.2", "name": "gap", "verify": "V2" }
            ],
            "dod": [
                { "scenario": "P1.1", "verified": true, "evidence": [{ "run_id": "run-1" }] },
                { "scenario": "P1.2", "verified": true, "evidence": [] }
            ]
        });
        specs.insert("card-unproven-01".to_string(), SpecState::Loaded(half));
        specs.insert(
            "card-refused-001".to_string(),
            SpecState::Failed("403 refused".into()),
        );
        let rows = unproven_rows(&wbs, &specs);
        let lines: Vec<String> = rows.iter().map(WallRow::line).collect();
        assert_eq!(
            lines,
            vec![
                "Unproven - accepted without proof - 1 of 2 scenarios lack evidenced sign-off on card card-unp",
                "Cardless - accepted without proof - no card is linked",
                "Refused - accepted - proof unavailable: 403 refused",
                "Unread - accepted - proof not read for card card-unr",
            ]
        );
    }

    #[test]
    fn the_organisation_rows_name_seats_and_raci_letters() {
        let chart = json!({
            "scope_kind": "project",
            "scope_id": "p1",
            "nodes": [
                { "id": "s1", "title": "Delivery lead", "scope_kind": "project", "status": "active", "holder_user_id": "holder123456" },
                { "id": "s2", "title": "Reviewer", "scope_kind": "project", "status": "open" }
            ],
            "edges": []
        });
        let rows = seat_rows(&chart);
        assert_eq!(
            rows[0].line(),
            "Delivery lead - project - active - holder holder12"
        );
        assert_eq!(rows[1].line(), "Reviewer - project - open - vacant");
        let matrix = json!({
            "sole_holder": false,
            "positions": [
                { "position_id": "s1", "title": "Delivery lead" },
                { "position_id": "s2", "title": "Reviewer" }
            ],
            "rows": [
                {
                    "subject_kind": "project",
                    "subject_id": "11111111-1111-4111-8111-111111111111",
                    "cells": [
                        { "position_id": "s1", "letter": "A" },
                        { "position_id": "s2", "letter": "R" }
                    ],
                    "complete": true
                },
                {
                    "subject_kind": "project",
                    "subject_id": "22222222-2222-4222-8222-222222222222",
                    "cells": [],
                    "complete": false
                }
            ]
        });
        let rows = raci_rows(&matrix);
        assert_eq!(rows[0].line(), "RACI positions - Delivery lead, Reviewer");
        assert_eq!(
            rows[1].line(),
            "project 11111111 - Delivery lead A, Reviewer R - complete"
        );
        assert_eq!(rows[2].line(), "project 22222222 - no letters - incomplete");
    }

    #[test]
    fn malformed_outputs_yield_no_rows_instead_of_panicking() {
        assert_eq!(project_line(&json!(null)), None);
        assert_eq!(project_line(&json!({})), None);
        assert!(closure_rows(&json!({ "project": { "name": "x" } })).is_empty());
        assert!(wbs_rows(&json!({ "items": [null, 3, { "title": "" }] })).is_empty());
        assert!(baseline_rows(&json!("oops")).is_empty());
        assert!(register_rows(&json!({ "items": [{ "kind": "risk" }] })).is_empty());
        assert!(
            spec_card_ids(&json!({ "items": [{ "card_id": "" }, { "card_id": 7 }] })).is_empty()
        );
        assert!(seat_rows(&json!({ "nodes": "no" })).is_empty());
        assert_eq!(raci_rows(&json!({})).len(), 1);
        assert_eq!(
            raci_rows(&json!({}))[0].line(),
            "RACI positions - no seats defined"
        );
    }
}
