//! The portfolio and programme dashboard model (#3672 BGG.20–21): the settled `portfolio`,
//! `programme`, `metrics`, `organisation`, `raci` and `stakeholders` reads grouped into the
//! investment queue, budget and capacity, delivery timeline, benefits, programme metrics,
//! streams, stakeholders and scoped organisation rows.
//!
//! The model is pure: it turns each read's output into labelled rows for the panel. It never
//! re-derives a figure and never invents a missing record; an output holding no rows yields no
//! rows, so the panel can show its empty state honestly.

use serde_json::Value;

/// One row in a dashboard section: a label and the detail the panel shows beside it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DashRow {
    /// The row's label (the record's title, name, reference or seat title).
    pub label: String,
    /// The row's detail (status, progress, dates and the short parent id).
    pub detail: String,
}

impl DashRow {
    fn new(label: impl Into<String>, detail: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            detail: detail.into(),
        }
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

fn integer(value: &Value, key: &str) -> Option<i64> {
    value.get(key).and_then(Value::as_i64)
}

fn number(value: &Value, key: &str) -> Option<f64> {
    value.get(key).and_then(Value::as_f64)
}

fn join_detail(parts: &[String]) -> String {
    parts
        .iter()
        .filter(|part| !part.is_empty())
        .cloned()
        .collect::<Vec<_>>()
        .join(" - ")
}

/// The rows an action output renders: `items` when present, an array as-is. A single object or
/// a scalar has no rows here — the parsers that read an object name its fields directly.
fn rows(value: &Value) -> Vec<&Value> {
    if let Some(items) = value.get("items").and_then(Value::as_array) {
        return items.iter().collect();
    }
    if let Some(items) = value.as_array() {
        return items.iter().collect();
    }
    Vec::new()
}

/// Whole cents as dollars: `$1250.00` (`-$4.05` for a negative guardrail).
fn money(cents: i64) -> String {
    let sign = if cents < 0 { "-" } else { "" };
    let abs = cents.unsigned_abs();
    format!("{sign}${}.{:02}", abs / 100, abs % 100)
}

/// The date part of an ISO timestamp or date string (`YYYY-MM-DD`).
fn date10(value: &str) -> String {
    value.chars().take(10).collect()
}

/// One derived `work.progress` level for `id`: `{done}/{total} {state}` when the level carries
/// its counts, empty when it is absent or malformed.
fn progress_detail(progress: &Value, kind: &str, id: &str) -> String {
    if id.is_empty() {
        return String::new();
    }
    let Some(level) = progress.get(kind).and_then(|map| map.get(id)) else {
        return String::new();
    };
    let (Some(done), Some(total)) = (integer(level, "done"), integer(level, "total")) else {
        return String::new();
    };
    let state = text(level, "state");
    if state.is_empty() {
        format!("{done}/{total}")
    } else {
        format!("{done}/{total} {state}")
    }
}

/// The tenant portfolio's derived progress from `portfolio.in_flight`:
/// `Portfolio progress - {done} of {total} done - {state}` with the unproven and inconsistent
/// counts when either is non-zero.
pub fn portfolio_progress(in_flight: &Value) -> Option<DashRow> {
    let level = in_flight.get("progress")?.get("portfolio")?;
    let done = integer(level, "done")?;
    let total = integer(level, "total")?;
    let mut detail = format!("{done} of {total} done");
    let state = text(level, "state");
    if !state.is_empty() {
        detail.push_str(&format!(" - {state}"));
    }
    let unproven = integer(level, "unproven").unwrap_or(0);
    if unproven > 0 {
        detail.push_str(&format!(" - {unproven} unproven"));
    }
    let inconsistent = integer(level, "inconsistent").unwrap_or(0);
    if inconsistent > 0 {
        detail.push_str(&format!(" - {inconsistent} inconsistent"));
    }
    Some(DashRow::new("Portfolio progress", detail))
}

/// The investment queue rows from `portfolio.in_flight`'s `items`: `{key} {name} - {status} -
/// programme {short(id)|no programme}` with the project's derived progress when the document
/// carries one.
pub fn queue_rows(in_flight: &Value) -> Vec<DashRow> {
    let progress = in_flight.get("progress").cloned().unwrap_or(Value::Null);
    let Some(items) = in_flight.get("items").and_then(Value::as_array) else {
        return Vec::new();
    };
    items
        .iter()
        .filter_map(|item| {
            let key = text(item, "key");
            let name = text(item, "name");
            let label = match (key.is_empty(), name.is_empty()) {
                (false, false) => format!("{key} {name}"),
                (false, true) => key,
                (true, false) => name,
                (true, true) => {
                    let id = text(item, "id");
                    if id.is_empty() {
                        return None;
                    }
                    short(&id)
                }
            };
            let status = text(item, "status");
            let programme = text(item, "programme_id");
            let link = if programme.is_empty() {
                "no programme".to_string()
            } else {
                format!("programme {}", short(&programme))
            };
            let mut detail = join_detail(&[status, link]);
            let progress = progress_detail(&progress, "project", &text(item, "id"));
            if !progress.is_empty() {
                detail = join_detail(&[detail, progress]);
            }
            Some(DashRow::new(label, detail))
        })
        .collect()
}

/// The in-flight programme rows from `portfolio.in_flight`'s `programmes`: `{name} - programme -
/// {status}` with the programme's derived progress when the document carries one.
pub fn in_flight_programme_rows(in_flight: &Value) -> Vec<DashRow> {
    let progress = in_flight.get("progress").cloned().unwrap_or(Value::Null);
    let Some(items) = in_flight.get("programmes").and_then(Value::as_array) else {
        return Vec::new();
    };
    items
        .iter()
        .filter_map(|item| {
            let name = text(item, "name");
            let label = if name.is_empty() {
                let id = text(item, "id");
                if id.is_empty() {
                    return None;
                }
                short(&id)
            } else {
                name
            };
            let status = text(item, "status");
            let mut detail = join_detail(&["programme".to_string(), status]);
            let progress = progress_detail(&progress, "programme", &text(item, "id"));
            if !progress.is_empty() {
                detail = join_detail(&[detail, progress]);
            }
            Some(DashRow::new(label, detail))
        })
        .collect()
}

/// Budget and capacity rows from `value_stream_budgets.list`:
/// `{label} - {money(amount_cents)} - value stream {short(value_stream_id)}`.
pub fn budget_rows(output: &Value) -> Vec<DashRow> {
    rows(output)
        .into_iter()
        .filter_map(|item| {
            let cents = integer(item, "amount_cents")?;
            let label = first_text(item, &["label"]);
            let label = if label.is_empty() {
                let id = text(item, "id");
                if id.is_empty() {
                    "Budget".to_string()
                } else {
                    format!("Budget {}", short(&id))
                }
            } else {
                label
            };
            let stream = text(item, "value_stream_id");
            let stream = if stream.is_empty() {
                "value stream unstated".to_string()
            } else {
                format!("value stream {}", short(&stream))
            };
            Some(DashRow::new(label, join_detail(&[money(cents), stream])))
        })
        .collect()
}

/// Stakeholder rows from `stakeholders.list`: `{name} - {role} - project {short(project_id)}`.
pub fn stakeholder_rows(output: &Value) -> Vec<DashRow> {
    rows(output)
        .into_iter()
        .filter_map(|item| {
            let name = text(item, "name");
            if name.is_empty() {
                return None;
            }
            let role = first_text(item, &["role"]);
            let role = if role.is_empty() {
                "role unstated".to_string()
            } else {
                role
            };
            let project = text(item, "project_id");
            let project = if project.is_empty() {
                "no project".to_string()
            } else {
                format!("project {}", short(&project))
            };
            Some(DashRow::new(name, join_detail(&[role, project])))
        })
        .collect()
}

/// The flow summary row from `metrics.flow`:
/// `Flow - WIP {wip} - throughput {throughput} - rework {rework}/{total}` with the lead time
/// when computed. Absent `wip`/`throughput` yields no row.
pub fn flow_rows(output: &Value) -> Vec<DashRow> {
    let (Some(wip), Some(throughput)) = (integer(output, "wip"), integer(output, "throughput"))
    else {
        return Vec::new();
    };
    let rework = integer(output, "rework_count").unwrap_or(0);
    let total = integer(output, "total_count").unwrap_or(0);
    let mut detail = format!("WIP {wip} - throughput {throughput} - rework {rework}/{total}");
    if let Some(lead) = number(output, "lead_time_seconds") {
        detail.push_str(&format!(" - lead {lead:.1}s"));
    }
    vec![DashRow::new("Flow", detail)]
}

/// One row per `metrics.flow` figure the server reports as unavailable: `{metric} - unavailable
/// - {reason}`.
pub fn flow_unavailable_rows(output: &Value) -> Vec<DashRow> {
    let Some(items) = output.get("unavailable").and_then(Value::as_array) else {
        return Vec::new();
    };
    items
        .iter()
        .filter_map(|item| {
            let metric = text(item, "metric");
            if metric.is_empty() {
                return None;
            }
            let reason = text(item, "reason");
            let detail = if reason.is_empty() {
                "unavailable".to_string()
            } else {
                format!("unavailable - {reason}")
            };
            Some(DashRow::new(metric, detail))
        })
        .collect()
}

/// Seat rows from `positions.chart`'s `nodes`: `{title} - {scope_kind} - {status} - holder
/// {short(holder_user_id)}|vacant`.
pub fn seat_rows(output: &Value) -> Vec<DashRow> {
    let Some(nodes) = output.get("nodes").and_then(Value::as_array) else {
        return Vec::new();
    };
    nodes
        .iter()
        .filter_map(|node| {
            let title = text(node, "title");
            if title.is_empty() {
                return None;
            }
            let scope = text(node, "scope_kind");
            let status = text(node, "status");
            let holder = text(node, "holder_user_id");
            let holder = if holder.is_empty() {
                "vacant".to_string()
            } else {
                format!("holder {}", short(&holder))
            };
            Some(DashRow::new(title, join_detail(&[scope, status, holder])))
        })
        .collect()
}

/// The RACI rows from `raci.matrix`: one seat-summary row `RACI - {titles joined}|no seats
/// defined` (with ` - sole holder` when the tenant is in sole-holder mode), then one row per
/// subject `{subject_kind} {short(subject_id)} - {seat}:{letter}, …|no letters - complete|
/// incomplete`.
pub fn raci_rows(output: &Value) -> Vec<DashRow> {
    let Some(positions) = output.get("positions").and_then(Value::as_array) else {
        return Vec::new();
    };
    let mut titles: Vec<(String, String)> = Vec::new();
    let mut names: Vec<String> = Vec::new();
    for position in positions {
        let id = text(position, "position_id");
        let title = text(position, "title");
        if id.is_empty() && title.is_empty() {
            continue;
        }
        let shown = if title.is_empty() {
            short(&id)
        } else {
            title.clone()
        };
        if !shown.is_empty() {
            names.push(shown.clone());
        }
        if !id.is_empty() {
            titles.push((id, shown));
        }
    }
    let mut summary = if names.is_empty() {
        "no seats defined".to_string()
    } else {
        names.join(", ")
    };
    if output.get("sole_holder").and_then(Value::as_bool) == Some(true) {
        summary = join_detail(&[summary, "sole holder".to_string()]);
    }
    let mut rows = vec![DashRow::new("RACI", summary)];
    let Some(subjects) = output.get("rows").and_then(Value::as_array) else {
        return rows;
    };
    for subject in subjects {
        let kind = text(subject, "subject_kind");
        let id = text(subject, "subject_id");
        if kind.is_empty() || id.is_empty() {
            continue;
        }
        let cells = subject
            .get("cells")
            .and_then(Value::as_array)
            .map(|cells| {
                cells
                    .iter()
                    .filter_map(|cell| {
                        let position_id = text(cell, "position_id");
                        let letter = text(cell, "letter");
                        if letter.is_empty() {
                            return None;
                        }
                        let title = titles
                            .iter()
                            .find(|(seat, _)| *seat == position_id)
                            .map(|(_, title)| title.clone())
                            .filter(|title| !title.is_empty())
                            .unwrap_or_else(|| short(&position_id));
                        Some(format!("{title}:{letter}"))
                    })
                    .collect::<Vec<_>>()
                    .join(", ")
            })
            .unwrap_or_default();
        let cells = if cells.is_empty() {
            "no letters".to_string()
        } else {
            cells
        };
        let complete = if subject.get("complete").and_then(Value::as_bool) == Some(true) {
            "complete"
        } else {
            "incomplete"
        };
        rows.push(DashRow::new(
            format!("{kind} {}", short(&id)),
            join_detail(&[cells, complete.to_string()]),
        ));
    }
    rows
}

/// Benefit profile rows from `benefits.list`: `{reference} · {description} - {status} -
/// {category}`.
pub fn benefit_rows(output: &Value) -> Vec<DashRow> {
    rows(output)
        .into_iter()
        .filter_map(|item| {
            let reference = text(item, "reference");
            if reference.is_empty() {
                return None;
            }
            let description = text(item, "description");
            let label = if description.is_empty() {
                reference
            } else {
                format!("{reference} · {description}")
            };
            let status = text(item, "status");
            let status = if status.is_empty() {
                "status unstated".to_string()
            } else {
                status
            };
            let category = text(item, "category");
            let category = if category.is_empty() {
                "uncategorised".to_string()
            } else {
                category
            };
            Some(DashRow::new(label, join_detail(&[status, category])))
        })
        .collect()
}

/// Tranche rows from `tranches.list`: `Tranche {number} · {name} - {state} - review {date}`.
pub fn tranche_rows(output: &Value) -> Vec<DashRow> {
    rows(output)
        .into_iter()
        .filter_map(|item| {
            let number = integer(item, "number")?;
            let name = text(item, "name");
            let label = if name.is_empty() {
                format!("Tranche {number}")
            } else {
                format!("Tranche {number} · {name}")
            };
            let state = text(item, "state");
            let review = text(item, "review_at");
            let detail = if review.is_empty() {
                state
            } else {
                join_detail(&[state, format!("review {}", date10(&review))])
            };
            Some(DashRow::new(label, detail))
        })
        .collect()
}

/// The programme metrics rows from `metrics.programme`, each drawn only when its source fields
/// are present: `Benefits`, `Risks`, `Execution` and `Rework`.
pub fn metric_rows(output: &Value) -> Vec<DashRow> {
    let mut rows = Vec::new();
    if let (Some(realised), Some(planned)) =
        (integer(output, "realised"), integer(output, "planned"))
    {
        let mut detail = format!("realised {realised} of {planned}");
        if let Some(ratio) = number(output, "benefit_ratio") {
            detail.push_str(&format!(" - {:.0}%", ratio * 100.0));
        }
        let at_risk = output
            .get("benefit_at_risk")
            .and_then(Value::as_array)
            .map(Vec::len)
            .unwrap_or(0);
        if at_risk > 0 {
            detail.push_str(&format!(" - {at_risk} at risk"));
        }
        rows.push(DashRow::new("Benefits", detail));
    }
    if let (Some(risks), Some(overdue)) = (
        output.get("risks").and_then(Value::as_array),
        integer(output, "risks_overdue"),
    ) {
        rows.push(DashRow::new(
            "Risks",
            format!("{} registered - {overdue} overdue", risks.len()),
        ));
    }
    if let (Some(runs), Some(tokens)) = (integer(output, "runs"), integer(output, "tokens")) {
        rows.push(DashRow::new(
            "Execution",
            format!("{runs} runs - {tokens} tokens"),
        ));
    }
    if let Some(rework) = output.get("rework").filter(|value| value.is_object()) {
        if let (Some(returned), Some(completed), Some(retried)) = (
            integer(rework, "returned_units"),
            integer(rework, "completed_units"),
            integer(rework, "retried_units"),
        ) {
            let mut detail =
                format!("{returned} of {completed} units returned - {retried} retried");
            if let Some(rate) = number(rework, "rework_per_100_completed_units") {
                detail.push_str(&format!(" - {rate:.1} per 100"));
            }
            rows.push(DashRow::new("Rework", detail));
        }
    }
    rows
}

/// Programme stream rows from `programmes.stream_list`: `{code} · {title} - stream`.
pub fn stream_rows(output: &Value) -> Vec<DashRow> {
    rows(output)
        .into_iter()
        .filter_map(|item| {
            let code = text(item, "code");
            let title = text(item, "title");
            let label = match (code.is_empty(), title.is_empty()) {
                (false, false) => format!("{code} · {title}"),
                (false, true) => code,
                (true, false) => title,
                (true, true) => return None,
            };
            Some(DashRow::new(label, "stream"))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn the_portfolio_progress_and_in_flight_rows_come_from_the_document() {
        let in_flight = json!({
            "items": [
                {"id": "11111111111141118111111111111111", "key": "PROJ-1",
                 "name": "Delivery pilot", "status": "active",
                 "programme_id": "22222222222242228222222222222222", "version": 3},
                {"id": "33333333333343338333333333333333", "key": "PROJ-2",
                 "name": "Loose work", "status": "paused", "version": 1}
            ],
            "programmes": [
                {"id": "22222222222242228222222222222222", "name": "Platform programme",
                 "status": "active", "version": 2}
            ],
            "progress": {
                "portfolio": {"done": 5, "total": 12, "state": "in_progress",
                              "unproven": 1, "inconsistent": 2},
                "project": {
                    "11111111111141118111111111111111": {"done": 2, "total": 4,
                                                          "state": "in_progress"}
                },
                "programme": {
                    "22222222222242228222222222222222": {"done": 3, "total": 5,
                                                          "state": "in_progress"}
                }
            },
            "project_activity": {}
        });
        assert_eq!(
            portfolio_progress(&in_flight).unwrap().line(),
            "Portfolio progress - 5 of 12 done - in_progress - 1 unproven - 2 inconsistent"
        );
        let queue = queue_rows(&in_flight);
        assert_eq!(queue.len(), 2);
        assert_eq!(
            queue[0].line(),
            "PROJ-1 Delivery pilot - active - programme 22222222 - 2/4 in_progress"
        );
        assert_eq!(queue[1].line(), "PROJ-2 Loose work - paused - no programme");
        let programmes = in_flight_programme_rows(&in_flight);
        assert_eq!(programmes.len(), 1);
        assert_eq!(
            programmes[0].line(),
            "Platform programme - programme - active - 3/5 in_progress"
        );
        assert_eq!(portfolio_progress(&json!({"progress": {}})), None);
        assert_eq!(queue_rows(&json!({"items": []})), vec![]);
        assert_eq!(in_flight_programme_rows(&json!({"programmes": []})), vec![]);
    }

    #[test]
    fn the_budget_stakeholder_and_flow_rows_show_their_contract_fields() {
        let budgets = json!({"items": [
            {"id": "aaaaaaaa1111", "value_stream_id": "2222222233334444",
             "label": "Platform budget", "amount_cents": 125000},
            {"id": "bbbbbbbb2222", "value_stream_id": "2222222233334444",
             "label": "Overspend", "amount_cents": -405}
        ]});
        let rows = budget_rows(&budgets);
        assert_eq!(rows.len(), 2);
        assert_eq!(
            rows[0].line(),
            "Platform budget - $1250.00 - value stream 22222222"
        );
        assert_eq!(rows[1].line(), "Overspend - -$4.05 - value stream 22222222");
        assert_eq!(
            budget_rows(&json!({"items": [{"label": "No amount"}]})),
            vec![]
        );

        let stakeholders = json!({"items": [
            {"id": "s1", "project_id": "11111111111141118111111111111111",
             "name": "Dana Stakeholder", "role": "sponsor"}
        ]});
        assert_eq!(
            stakeholder_rows(&stakeholders)[0].line(),
            "Dana Stakeholder - sponsor - project 11111111"
        );
        assert_eq!(
            stakeholder_rows(&json!({"items": [{"role": "sponsor"}]})),
            vec![]
        );

        let flow = json!({
            "wip": 3, "throughput": 5, "lead_time_seconds": 3600.0,
            "rework_count": 1, "total_count": 10,
            "unavailable": [{"metric": "flow_efficiency",
                             "reason": "no stage ledger yet"}]
        });
        assert_eq!(
            flow_rows(&flow)[0].line(),
            "Flow - WIP 3 - throughput 5 - rework 1/10 - lead 3600.0s"
        );
        assert_eq!(
            flow_unavailable_rows(&flow)[0].line(),
            "flow_efficiency - unavailable - no stage ledger yet"
        );
        assert_eq!(flow_rows(&json!({"unavailable": []})), vec![]);
    }

    #[test]
    fn the_seat_and_raci_rows_name_seats_letters_and_completeness() {
        let chart = json!({
            "scope_kind": "programme",
            "nodes": [
                {"id": "p1", "title": "Chief architect", "scope_kind": "programme",
                 "status": "active", "holder_user_id": "holder0001"},
                {"id": "p2", "title": "Delivery lead", "scope_kind": "programme",
                 "status": "open"}
            ]
        });
        let seats = seat_rows(&chart);
        assert_eq!(
            seats[0].line(),
            "Chief architect - programme - active - holder holder00"
        );
        assert_eq!(seats[1].line(), "Delivery lead - programme - open - vacant");

        let matrix = json!({
            "sole_holder": false,
            "positions": [
                {"position_id": "p9", "title": "Sponsor"},
                {"position_id": "p8", "title": "Delivery lead"}
            ],
            "rows": [
                {"subject_kind": "programme",
                 "subject_id": "22222222222242228222222222222222",
                 "cells": [
                     {"position_id": "p9", "letter": "A"},
                     {"position_id": "p8", "letter": "R"}
                 ],
                 "complete": true},
                {"subject_kind": "project", "subject_id": "4444444444444444",
                 "cells": [], "complete": false}
            ]
        });
        let rows = raci_rows(&matrix);
        assert_eq!(rows.len(), 3);
        assert_eq!(rows[0].line(), "RACI - Sponsor, Delivery lead");
        assert_eq!(
            rows[1].line(),
            "programme 22222222 - Sponsor:A, Delivery lead:R - complete"
        );
        assert_eq!(rows[2].line(), "project 44444444 - no letters - incomplete");
        let sole = json!({"sole_holder": true, "positions": [], "rows": []});
        assert_eq!(
            raci_rows(&sole)[0].line(),
            "RACI - no seats defined - sole holder"
        );
        assert_eq!(raci_rows(&json!("oops")), vec![]);
    }

    #[test]
    fn the_programme_benefit_tranche_metric_and_stream_rows_show_their_fields() {
        let benefits = json!({"items": [
            {"id": "b1", "reference": "B1", "description": "Faster flow",
             "category": "efficiency", "status": "active"},
            {"id": "b2", "reference": "B2", "description": "", "category": "",
             "status": ""}
        ]});
        let rows = benefit_rows(&benefits);
        assert_eq!(rows[0].line(), "B1 · Faster flow - active - efficiency");
        assert_eq!(rows[1].line(), "B2 - status unstated - uncategorised");
        assert_eq!(
            benefit_rows(&json!({"items": [{"status": "active"}]})),
            vec![]
        );

        let tranches = json!({"items": [
            {"id": "t1", "number": 1, "name": "Inception", "state": "active",
             "review_at": "2026-11-30T00:00:00Z"},
            {"id": "t2", "number": 2, "name": "", "state": "planned"}
        ]});
        let rows = tranche_rows(&tranches);
        assert_eq!(
            rows[0].line(),
            "Tranche 1 · Inception - active - review 2026-11-30"
        );
        assert_eq!(rows[1].line(), "Tranche 2 - planned");
        assert_eq!(
            tranche_rows(&json!({"items": [{"name": "No number"}]})),
            vec![]
        );

        let metrics = json!({
            "realised": 1, "planned": 2, "benefit_ratio": 0.5,
            "benefit_at_risk": [{"reference": "B2", "via_project": "p"}],
            "risks": [{"id": "r1"}, {"id": "r2"}], "risks_overdue": 1,
            "runs": 4, "tokens": 1200,
            "rework": {"returned_units": 1, "completed_units": 4, "retried_units": 1,
                       "rework_per_100_completed_units": 25.0}
        });
        let rows = metric_rows(&metrics);
        assert_eq!(rows.len(), 4);
        assert_eq!(
            rows[0].line(),
            "Benefits - realised 1 of 2 - 50% - 1 at risk"
        );
        assert_eq!(rows[1].line(), "Risks - 2 registered - 1 overdue");
        assert_eq!(rows[2].line(), "Execution - 4 runs - 1200 tokens");
        assert_eq!(
            rows[3].line(),
            "Rework - 1 of 4 units returned - 1 retried - 25.0 per 100"
        );
        assert_eq!(metric_rows(&json!({})), vec![]);

        let streams = json!({"items": [
            {"id": "s1", "code": "S1", "title": "Delivery"},
            {"id": "s2", "code": "", "title": ""}
        ]});
        let rows = stream_rows(&streams);
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].line(), "S1 · Delivery - stream");
    }

    #[test]
    fn malformed_outputs_yield_no_rows_instead_of_panicking() {
        assert_eq!(portfolio_progress(&json!("oops")), None);
        assert_eq!(queue_rows(&json!({"items": [{}]})), vec![]);
        assert_eq!(
            in_flight_programme_rows(&json!({"programmes": [{}]})),
            vec![]
        );
        assert_eq!(budget_rows(&json!({"items": [{}]})), vec![]);
        assert_eq!(stakeholder_rows(&json!({"items": [{}]})), vec![]);
        assert_eq!(flow_rows(&json!([])), vec![]);
        assert_eq!(flow_unavailable_rows(&json!({"unavailable": [{}]})), vec![]);
        assert_eq!(seat_rows(&json!({"nodes": [{}]})), vec![]);
        assert_eq!(raci_rows(&json!({"positions": [{}], "rows": []})).len(), 1);
        assert_eq!(benefit_rows(&json!([{"id": "b1"}])), vec![]);
        assert_eq!(tranche_rows(&json!({"items": [{"number": "one"}]})), vec![]);
        assert_eq!(metric_rows(&Value::Null), vec![]);
        assert_eq!(stream_rows(&json!({"items": [{}]})), vec![]);
    }
}
