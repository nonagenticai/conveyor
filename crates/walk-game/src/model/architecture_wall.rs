//! The Architecture wall (#3665 BGG.18–19): the settled `architecture.*`, organisation and
//! department reads grouped into phases, artefacts, contracts and waivers, reviews,
//! organisation context and related board records.
//!
//! The model is pure: it turns each read's output into labelled rows for the panel. It never
//! re-derives a verdict and never invents a missing record; an output holding no rows yields no
//! rows, so the panel can show its empty state honestly.

use serde_json::Value;

/// One row in a wall section: a label and the detail the panel shows beside it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WallRow {
    /// The row's label (the record's title, name, reason or seat title).
    pub label: String,
    /// The row's detail (kind, phase, status, dates and the short parent id).
    pub detail: String,
}

impl WallRow {
    fn new(label: String, detail: String) -> Self {
        Self { label, detail }
    }

    /// The single line the panel draws for this row.
    pub fn line(&self) -> String {
        if self.detail.is_empty() {
            self.label.clone()
        } else {
            format!("{} - {}", self.label, self.detail)
        }
    }
}

fn text(row: &Value, key: &str) -> String {
    match row.get(key) {
        Some(Value::String(value)) => value.trim().to_string(),
        Some(Value::Number(value)) => value.to_string(),
        Some(Value::Bool(value)) => value.to_string(),
        _ => String::new(),
    }
}

fn first_text(row: &Value, keys: &[&str]) -> String {
    keys.iter()
        .map(|key| text(row, key))
        .find(|value| !value.is_empty())
        .unwrap_or_default()
}

fn short(value: &str) -> String {
    value.chars().take(8).collect()
}

fn join_detail(parts: &[String]) -> String {
    parts
        .iter()
        .filter(|part| !part.is_empty())
        .cloned()
        .collect::<Vec<_>>()
        .join(" - ")
}

fn rows(value: &Value) -> Vec<&Value> {
    if let Some(items) = value.get("items").and_then(Value::as_array) {
        return items.iter().collect();
    }
    if let Some(items) = value.as_array() {
        return items.iter().collect();
    }
    Vec::new()
}

fn count_field(value: &Value, key: &str) -> usize {
    match value.get(key) {
        Some(Value::Array(items)) => items.len(),
        Some(Value::Object(map)) => map.len(),
        _ => 0,
    }
}

/// The adopted profile's phase overview row from `architecture.profile_get`:
/// `name - status - N phases - M artefact types - K contract kinds`.
pub fn profile_rows(output: &Value) -> Vec<WallRow> {
    let Some(profile) = output.get("profile").filter(|value| value.is_object()) else {
        return Vec::new();
    };
    let name = first_text(profile, &["name", "key"]);
    if name.is_empty() {
        return Vec::new();
    }
    let status = text(profile, "status");
    let phases = count_field(profile, "phase_set");
    let standard = output
        .get("standard")
        .and_then(Value::as_array)
        .map(Vec::len)
        .unwrap_or(0);
    let contract_kinds = count_field(profile, "contract_kinds");
    let detail = join_detail(&[
        status,
        format!("{phases} phases"),
        format!("{standard} artefact types"),
        format!("{contract_kinds} contract kinds"),
    ]);
    vec![WallRow::new(name, detail)]
}

/// Artefact repository rows from `architecture.artifacts_list` or
/// `architecture.repository_search`: `title - kind - phase - plateau - status`.
pub fn artifact_rows(output: &Value) -> Vec<WallRow> {
    rows(output)
        .into_iter()
        .filter_map(|row| {
            let title = first_text(row, &["title", "artifact_kind"]);
            if title.is_empty() {
                return None;
            }
            let phase = text(row, "phase_code");
            let plateau = text(row, "plateau");
            let detail = join_detail(&[
                text(row, "artifact_kind"),
                if phase.is_empty() {
                    String::new()
                } else {
                    format!("phase {phase}")
                },
                if plateau.is_empty() {
                    String::new()
                } else {
                    format!("plateau {plateau}")
                },
                text(row, "status"),
            ]);
            Some(WallRow::new(title, detail))
        })
        .collect()
}

/// Delivery contract rows from `architecture.contracts_list`:
/// `title - kind - phase - status`.
pub fn contract_rows(output: &Value) -> Vec<WallRow> {
    rows(output)
        .into_iter()
        .filter_map(|row| {
            let title = text(row, "title");
            if title.is_empty() {
                return None;
            }
            let phase = text(row, "phase_code");
            let detail = join_detail(&[
                text(row, "kind"),
                if phase.is_empty() {
                    String::new()
                } else {
                    format!("phase {phase}")
                },
                text(row, "status"),
            ]);
            Some(WallRow::new(title, detail))
        })
        .collect()
}

/// Waiver rows from `architecture.waivers_list`: `reason - status - reassess - owner`.
pub fn waiver_rows(output: &Value) -> Vec<WallRow> {
    rows(output)
        .into_iter()
        .filter_map(|row| {
            let reason = text(row, "reason");
            let id = text(row, "id");
            let label = if !reason.is_empty() {
                reason
            } else if !id.is_empty() {
                format!("Waiver {}", short(&id))
            } else {
                "Waiver".to_string()
            };
            let reassess = text(row, "reassessment_at");
            let owner = text(row, "owner_user_id");
            let detail = join_detail(&[
                text(row, "status"),
                if reassess.is_empty() {
                    String::new()
                } else {
                    format!("reassess {reassess}")
                },
                if owner.is_empty() {
                    String::new()
                } else {
                    format!("owner {}", short(&owner))
                },
            ]);
            (!label.is_empty()).then_some(WallRow::new(label, detail))
        })
        .collect()
}

/// Review rows from `architecture.reviews_list`: `level review - reviewed - by - outcome`.
pub fn review_rows(output: &Value) -> Vec<WallRow> {
    rows(output)
        .into_iter()
        .filter_map(|row| {
            let level = text(row, "level");
            let reviewed = text(row, "reviewed_at");
            let by = text(row, "reviewed_by");
            if level.is_empty() && reviewed.is_empty() {
                return None;
            }
            let label = if level.is_empty() {
                "Review".to_string()
            } else {
                format!("{level} review")
            };
            let outcome = match row.get("outcome") {
                Some(Value::String(value)) => value.trim().to_string(),
                Some(Value::Null) | None => String::new(),
                Some(value) => value.to_string(),
            };
            let detail = join_detail(&[
                if reviewed.is_empty() {
                    String::new()
                } else {
                    format!("reviewed {reviewed}")
                },
                if by.is_empty() {
                    String::new()
                } else {
                    format!("by {}", short(&by))
                },
                outcome,
            ]);
            Some(WallRow::new(label, detail))
        })
        .collect()
}

/// Board body rows from `architecture.board_list`: `name - kind - status`.
pub fn board_rows(output: &Value) -> Vec<WallRow> {
    rows(output)
        .into_iter()
        .filter_map(|row| {
            let name = first_text(row, &["name", "key"]);
            if name.is_empty() {
                return None;
            }
            let detail = join_detail(&[text(row, "kind"), text(row, "status")]);
            Some(WallRow::new(name, detail))
        })
        .collect()
}

/// Organisation seats from `positions.chart`: `title - scope - status - holder|vacant`.
pub fn seat_rows(output: &Value) -> Vec<WallRow> {
    let nodes = output
        .get("nodes")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    nodes
        .iter()
        .filter_map(|row| {
            let title = first_text(row, &["title", "id"]);
            if title.is_empty() {
                return None;
            }
            let holder = text(row, "holder_user_id");
            let binding = text(row, "binding_id");
            let holder_line = match (holder.is_empty(), binding.is_empty()) {
                (true, true) => "vacant".to_string(),
                (true, false) => format!("binding {}", short(&binding)),
                (false, true) => format!("holder {}", short(&holder)),
                (false, false) => {
                    format!("holder {} + binding {}", short(&holder), short(&binding))
                }
            };
            let detail = join_detail(&[text(row, "scope_kind"), text(row, "status"), holder_line]);
            Some(WallRow::new(title, detail))
        })
        .collect()
}

/// Department rows from `departments.list`: `name - Department`.
pub fn department_rows(output: &Value) -> Vec<WallRow> {
    rows(output)
        .into_iter()
        .filter_map(|row| {
            let name = text(row, "name");
            if name.is_empty() {
                return None;
            }
            Some(WallRow::new(name, "Department".to_string()))
        })
        .collect()
}

/// A phase has two independent sources. Missing reads do not mean zero.
/// The repository search is a second projection of artefacts and must
/// never inflate the phase totals.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Phase {
    pub code: String,
    pub requirement: Vec<String>,
    pub artifacts: Option<Vec<String>>,
    pub contracts: Option<Vec<Branch>>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Branch {
    pub title: String,
    pub artifacts: Vec<String>,
    pub reviews: Vec<(String, Vec<String>)>,
}

/// Only a server-issued key links records. Reject conflicting project keys
/// even if an upstream response unexpectedly contains an inconsistent edge.
fn linked(parent: &Value, child: &Value, key: &str) -> bool {
    let Some(id) = parent["id"].as_str().filter(|v| !v.is_empty()) else {
        return false;
    };
    if child[key].as_str() != Some(id) {
        return false;
    }
    match (parent["project_id"].as_str(), child["project_id"].as_str()) {
        (Some(a), Some(b)) => a == b,
        _ => true,
    }
}

fn phase_of(row: &Value) -> &str {
    row["phase_code"].as_str().unwrap_or("").trim()
}

pub fn phase_map(
    profile: Option<&Value>,
    artifacts: Option<&Value>,
    contracts: Option<&Value>,
    reviews: Option<&Value>,
    waivers: Option<&Value>,
) -> Vec<Phase> {
    let profile = profile.map(|v| &v["profile"]).unwrap_or(&Value::Null);
    let mut codes = Vec::<String>::new();
    let mut add = |code: &str| {
        if !code.is_empty() && !codes.iter().any(|c| c.as_str() == code) {
            codes.push(code.to_owned());
        }
    };
    if let Some(phases) = profile["phase_set"].as_array() {
        for phase in phases.iter().filter_map(Value::as_str) {
            add(phase.trim())
        }
    }
    let docs = artifacts.map(rows);
    let agreements = contracts.map(rows);
    for row in docs.iter().chain(agreements.iter()).flatten() {
        add(phase_of(row));
    }
    let reviews = reviews.map(rows).unwrap_or_default();
    let waivers = waivers.map(rows).unwrap_or_default();
    codes
        .into_iter()
        .map(|code| {
            let mut requirement = Vec::new();
            if let Some(kind) = profile["contract_kinds"][&code].as_str() {
                requirement.push(format!("Contract · {}", kind.replace('_', " ")));
            }
            if let Some(groups) = profile["artifact_requirements"][&code].as_object() {
                for (plateau, items) in groups {
                    if let Some(keys) = items.as_array() {
                        let labels = keys
                            .iter()
                            .filter_map(Value::as_str)
                            .map(|key| key.replace('_', " "))
                            .collect::<Vec<_>>();
                        if !labels.is_empty() {
                            requirement.push(format!(
                                "{} · {}",
                                plateau.to_uppercase(),
                                labels.join(", ")
                            ))
                        }
                    }
                }
            }
            let artifacts = docs.as_ref().map(|values| {
                values
                    .iter()
                    .filter(|r| phase_of(r) == code)
                    .map(|r| first_text(r, &["title", "artifact_kind", "id"]))
                    .filter(|s| !s.is_empty())
                    .collect()
            });
            let contracts = agreements.as_ref().map(|values| {
                values
                    .iter()
                    .filter(|r| phase_of(r) == code)
                    .filter_map(|contract| {
                        let title = first_text(contract, &["title", "id"]);
                        if title.is_empty() {
                            return None;
                        }
                        let artifacts = docs
                            .iter()
                            .flatten()
                            .filter(|a| linked(contract, a, "contract_id"))
                            .map(|a| {
                                join_detail(&[
                                    first_text(a, &["title", "artifact_kind", "id"]),
                                    text(a, "status"),
                                ])
                            })
                            .filter(|s| !s.is_empty())
                            .collect();
                        let reviews = reviews
                            .iter()
                            .filter(|r| linked(contract, r, "contract_id"))
                            .map(|r| {
                                let label = join_detail(&[
                                    first_text(r, &["level", "id"]),
                                    text(r, "reviewed_at"),
                                    text(r, "outcome"),
                                ]);
                                let children = waivers
                                    .iter()
                                    .filter(|w| linked(r, w, "review_id"))
                                    .map(|w| {
                                        join_detail(&[
                                            first_text(w, &["reason", "id"]),
                                            text(w, "status"),
                                            text(w, "reassessment_at"),
                                        ])
                                    })
                                    .collect();
                                (label, children)
                            })
                            .collect();
                        Some(Branch {
                            title: join_detail(&[
                                title,
                                text(contract, "status"),
                                text(contract, "review_date"),
                            ]),
                            artifacts,
                            reviews,
                        })
                    })
                    .collect()
            });
            Phase {
                code,
                requirement,
                artifacts,
                contracts,
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn the_profile_row_counts_phases_types_and_contract_kinds() {
        let output = json!({
            "profile": {
                "key": "togaf",
                "name": "Conveyor ADM profile",
                "status": "adopted",
                "phase_set": ["Preliminary", "A", "B"],
                "contract_kinds": {"A": "architecture_contract", "B": "delivery_contract"},
                "artifact_requirements": {"A": {"HLD": ["architecture_vision"]}}
            },
            "standard": [{"key": "architecture_vision"}, {"key": "gap_analysis"}]
        });
        let rows = profile_rows(&output);
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].label, "Conveyor ADM profile");
        assert_eq!(
            rows[0].detail,
            "adopted - 3 phases - 2 artefact types - 2 contract kinds"
        );
        assert_eq!(
            profile_rows(&json!({"profile": null, "standard": []})),
            vec![]
        );
    }

    #[test]
    fn the_artefact_and_repository_rows_name_kind_phase_plateau_and_status() {
        let page = json!({
            "items": [
                {"id": "a1", "title": "Architecture vision", "artifact_kind": "diagram",
                 "phase_code": "A", "plateau": "hld", "status": "published"},
                {"id": "a2", "title": "Gap analysis", "artifact_kind": "register",
                 "phase_code": "B", "plateau": "psa", "status": "draft"}
            ],
            "next_cursor": null
        });
        let rows = artifact_rows(&page);
        assert_eq!(rows.len(), 2);
        assert_eq!(
            rows[0].line(),
            "Architecture vision - diagram - phase A - plateau hld - published"
        );
        assert_eq!(
            rows[1].line(),
            "Gap analysis - register - phase B - plateau psa - draft"
        );
        // The repository search returns the same artifact page shape.
        assert_eq!(artifact_rows(&page), rows);
        assert_eq!(artifact_rows(&json!({"items": []})), vec![]);
        assert_eq!(artifact_rows(&Value::Null), vec![]);
    }

    #[test]
    fn the_contract_waiver_review_and_board_rows_carry_their_status_fields() {
        let contracts = json!({"items": [
            {"title": "Architecture contract A", "kind": "architecture_contract",
             "phase_code": "A", "status": "live"}
        ]});
        assert_eq!(
            contract_rows(&contracts)[0].line(),
            "Architecture contract A - architecture_contract - phase A - live"
        );

        let waivers = json!({"items": [
            {"id": "1234567890", "reason": "Legacy interface exemption", "status": "active",
             "reassessment_at": "2027-01-31", "owner_user_id": "abcdefgh12345"}
        ]});
        assert_eq!(
            waiver_rows(&waivers)[0].line(),
            "Legacy interface exemption - active - reassess 2027-01-31 - owner abcdefgh"
        );

        let reviews = json!({"items": [
            {"level": "phase_b", "reviewed_at": "2026-12-20T10:00:00Z",
             "reviewed_by": "99887766aa", "outcome": "approved"}
        ]});
        assert_eq!(
            review_rows(&reviews)[0].line(),
            "phase_b review - reviewed 2026-12-20T10:00:00Z - by 99887766 - approved"
        );

        let boards = json!({"items": [
            {"name": "Architecture Board", "kind": "architecture_board", "status": "constituted"}
        ]});
        assert_eq!(
            board_rows(&boards)[0].line(),
            "Architecture Board - architecture_board - constituted"
        );
    }

    #[test]
    fn the_organisation_rows_name_seats_and_departments() {
        let chart = json!({
            "scope_kind": "tenant",
            "nodes": [
                {"id": "s1", "title": "Chief architect", "scope_kind": "tenant",
                 "status": "active", "holder_user_id": "holder0001"},
                {"id": "s2", "title": "Domain architect", "scope_kind": "tenant",
                 "status": "open"}
            ]
        });
        let seats = seat_rows(&chart);
        assert_eq!(seats.len(), 2);
        assert_eq!(
            seats[0].line(),
            "Chief architect - tenant - active - holder holder00"
        );
        assert_eq!(seats[1].line(), "Domain architect - tenant - open - vacant");

        let departments = json!([{"id": "d1", "name": "Architecture"}, {"name": "Operations"}]);
        let rows = department_rows(&departments);
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].line(), "Architecture - Department");
        assert_eq!(department_rows(&json!({"items": []})), vec![]);
    }

    #[test]
    fn malformed_outputs_yield_no_rows_instead_of_panicking() {
        assert_eq!(profile_rows(&json!({"profile": "nope"})), vec![]);
        assert_eq!(
            artifact_rows(&json!({"items": [{"status": "draft"}]})),
            vec![]
        );
        assert_eq!(contract_rows(&json!("oops")), vec![]);
        assert_eq!(
            waiver_rows(&json!({"items": [{}]}))[0],
            WallRow::new("Waiver".into(), "".into())
        );
        assert_eq!(review_rows(&json!({"items": [{}]})), vec![]);
        assert_eq!(board_rows(&json!({"items": [{}]})), vec![]);
        assert_eq!(seat_rows(&json!({"nodes": []})), vec![]);
        assert_eq!(department_rows(&json!([{"id": "d1"}])), vec![]);
    }
}

#[cfg(test)]
mod phase_tests {
    use super::*;
    use serde_json::json;
    #[test]
    fn loaded_contract_tree_uses_identifiers_even_for_same_phase_and_title() {
        let phases = phase_map(
            Some(
                &json!({"profile":{"phase_set":["B","A"],"artifact_requirements":{"A":{"hld":["vision"]}}}}),
            ),
            Some(
                &json!([{"title":"Vision","phase_code":"A","contract_id":"a"},{"title":"Vision","phase_code":"A"}]),
            ),
            Some(&json!({"items":[{"id":"a","project_id":"p","title":"Plan","phase_code":"A"}]})),
            Some(
                &json!([{"id":"r","contract_id":"a","level":"H"},{"id":"s","contract_id":"a","project_id":"elsewhere"}]),
            ),
            Some(&json!([{"review_id":"r","reason":"Permit"},{"reason":"Other"}])),
        );
        assert_eq!(phases[0].code, "B");
        assert_eq!(phases[1].requirement, ["HLD · vision"]);
        assert_eq!(phases[1].artifacts.as_ref().unwrap().len(), 2);
        let branch = &phases[1].contracts.as_ref().unwrap()[0];
        assert_eq!(branch.artifacts, ["Vision"]);
        assert_eq!(
            branch.reviews,
            vec![("H".to_owned(), vec!["Permit".to_owned()])]
        );
    }

    #[test]
    fn restricted_sources_have_no_counts() {
        let phases = phase_map(
            Some(&json!({"profile":{"phase_set":["A","A"]}})),
            None,
            Some(&json!([])),
            None,
            None,
        );
        assert_eq!(phases.len(), 1);
        assert_eq!(phases[0].artifacts, None);
        assert_eq!(phases[0].contracts, Some(vec![]));
    }
}
