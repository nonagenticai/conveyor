//! The Andon, coach and Kata case chain (#3586 BGG.10).
//!
//! One Andon case is followed from the cord's transitions through the coach queue's inspection
//! and remedy to the linked Kata's Gets, held-out measurement, adoption and release. The
//! service supplies every fact; these helpers only join the records and stop at the first
//! missing or foreign link instead of guessing one. Plain data so native tests drive the whole
//! chain without a browser.

use serde_json::Value;

const CORD_ENGAGED: &str = "andon.engaged";
const CORD_RELEASED: &str = "andon.released";

fn text(value: &Value, key: &str) -> Option<String> {
    value
        .get(key)
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|text| !text.is_empty())
        .map(str::to_owned)
}

fn short_id(id: &str) -> String {
    id.trim().chars().take(8).collect()
}

/// One cord transition from `andon.history`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CordEvent {
    pub kind: String,
    pub at: String,
    pub actor: Option<String>,
    pub reason: Option<String>,
}

/// The cord's transitions in server order (oldest first).
pub fn cord_events(history: &Value) -> Vec<CordEvent> {
    history
        .get("transitions")
        .and_then(Value::as_array)
        .map(|rows| {
            rows.iter()
                .map(|row| CordEvent {
                    kind: text(row, "kind").unwrap_or_default(),
                    at: text(row, "at").unwrap_or_default(),
                    actor: text(row, "actor"),
                    reason: text(row, "reason"),
                })
                .collect()
        })
        .unwrap_or_default()
}

/// One cord transition's readable line.
pub fn cord_label(event: &CordEvent) -> String {
    let mut label = if event.kind == CORD_ENGAGED || event.kind == "engaged" {
        "Engaged".to_string()
    } else if event.kind == CORD_RELEASED || event.kind == "released" {
        "Released".to_string()
    } else {
        event.kind.clone()
    };
    if !event.at.is_empty() {
        label.push_str(&format!(" · {}", event.at));
    }
    if let Some(actor) = &event.actor {
        label.push_str(&format!(" · {actor}"));
    }
    if let Some(reason) = &event.reason {
        label.push_str(&format!(" · {reason}"));
    }
    label
}

/// One row of the coach queue (`coach.list`): the interruption, its triage and its remedy.
#[derive(Clone, Debug, PartialEq)]
pub struct CaseRow {
    pub id: String,
    pub signature: String,
    pub state: String,
    pub interrupted_card_id: Option<String>,
    pub triage_class: Option<String>,
    pub confidence: Option<f64>,
    pub narrative: Option<String>,
    pub remedy_class: Option<String>,
    pub remedy_detail: Option<Value>,
    pub kata_id: Option<String>,
    pub created_at: String,
}

/// The coach queue rows in server order (newest first).
pub fn cases(queue: &Value) -> Vec<CaseRow> {
    queue
        .get("items")
        .and_then(Value::as_array)
        .map(|rows| rows.iter().map(case_row).collect())
        .unwrap_or_default()
}

fn case_row(row: &Value) -> CaseRow {
    let triage_class = text(row, "triage_class");
    let confidence = row.get("confidence").and_then(Value::as_f64);
    let narrative = text(row, "narrative");
    let remedy = row.get("remedy").filter(|remedy| remedy.is_object());
    let remedy_class = remedy.and_then(|remedy| text(remedy, "remedy_class"));
    let remedy_detail = remedy.and_then(|remedy| remedy.get("detail")).cloned();
    let kata_id = text(row, "kata_candidate_id").or_else(|| {
        remedy_detail
            .as_ref()
            .and_then(|detail| text(detail, "kata_id"))
    });
    CaseRow {
        id: text(row, "id").unwrap_or_default(),
        signature: text(row, "signature").unwrap_or_default(),
        state: text(row, "state").unwrap_or_default(),
        interrupted_card_id: text(row, "interrupted_card_id"),
        triage_class,
        confidence,
        narrative,
        remedy_class,
        remedy_detail,
        kata_id,
        created_at: text(row, "created_at").unwrap_or_default(),
    }
}

/// One queue row's text: signature, state, triage and remedy at a glance.
pub fn case_label(case: &CaseRow) -> String {
    let mut label = format!("{} · {}", case.signature, case.state);
    if let Some(triage) = &case.triage_class {
        label.push_str(&format!(" · triage {triage}"));
    }
    if let Some(remedy) = &case.remedy_class {
        label.push_str(&format!(" · remedy {remedy}"));
    }
    if let Some(kata) = &case.kata_id {
        label.push_str(&format!(" · kata {}", short_id(kata)));
    }
    label
}

/// One row of the Kita ledger (`kata.list`): browsable without its id.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KataLedgerRow {
    pub id: String,
    pub title: String,
    pub signature: String,
    pub status: String,
    pub verdict: Option<String>,
    pub adopted: bool,
}

/// The Kata records from a `kata.list` answer (a bare array or an items envelope).
pub fn kata_records(list: &Value) -> Vec<Value> {
    list.as_array()
        .or_else(|| list.get("items").and_then(Value::as_array))
        .cloned()
        .unwrap_or_default()
}

/// The tenant's katas from `kata.list` (a bare array or an items envelope), server order.
pub fn kata_ledger(list: &Value) -> Vec<KataLedgerRow> {
    let rows = kata_records(list);
    rows.iter()
        .map(|row| KataLedgerRow {
            id: text(row, "id").unwrap_or_default(),
            title: text(row, "title").unwrap_or_else(|| "Untitled kata".to_string()),
            signature: text(row, "signature").unwrap_or_default(),
            status: text(row, "status").unwrap_or_else(|| "open".to_string()),
            verdict: row
                .get("measurement")
                .and_then(|measurement| text(measurement, "verdict")),
            adopted: row
                .get("adoption")
                .is_some_and(|adoption| !adoption.is_null()),
        })
        .collect()
}

/// One ledger row's text: title, status, signature, measurement verdict and adoption state.
pub fn ledger_label(row: &KataLedgerRow) -> String {
    let mut label = format!("{} · {} · {}", row.title, row.status, row.signature);
    if let Some(verdict) = &row.verdict {
        label.push_str(&format!(" · measured {verdict}"));
    }
    label.push_str(if row.adopted {
        " · adopted"
    } else {
        " · not adopted"
    });
    label
}

/// One live record link carried by the chain.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChainLink {
    pub key: String,
    pub label: String,
    pub route: String,
}

/// The joined chain for one case.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Chain {
    pub case_id: String,
    pub signature: String,
    pub cord: Vec<String>,
    pub inspection: String,
    pub remedy: String,
    pub kata_id: Option<String>,
    pub kata_title: Option<String>,
    pub kata_status: Option<String>,
    pub phases: String,
    pub measurement: String,
    pub adoption: String,
    pub release: String,
    pub stop: Option<String>,
    pub links: Vec<ChainLink>,
}

fn compact(value: &Value, limit: usize) -> String {
    if let Some(text) = value.as_str() {
        return truncate(text.trim(), limit);
    }
    match value {
        Value::Object(object) => {
            let mut parts: Vec<String> = object
                .iter()
                .filter_map(|(key, value)| match value {
                    Value::String(text) if !text.trim().is_empty() => {
                        Some(format!("{key} {}", truncate(text.trim(), limit / 2)))
                    }
                    Value::Number(number) => Some(format!("{key} {number}")),
                    Value::Bool(flag) => Some(format!("{key} {flag}")),
                    _ => None,
                })
                .collect();
            parts.sort();
            if parts.is_empty() {
                truncate(&value.to_string(), limit)
            } else {
                truncate(&parts.join(", "), limit)
            }
        }
        Value::Null => String::new(),
        other => truncate(&other.to_string(), limit),
    }
}

fn truncate(text: &str, limit: usize) -> String {
    if text.chars().count() <= limit {
        return text.to_string();
    }
    let mut short: String = text.chars().take(limit.saturating_sub(1)).collect();
    short.push('…');
    short
}

fn inspection_text(case: &CaseRow) -> String {
    match (&case.triage_class, &case.narrative) {
        (Some(class), Some(narrative)) => {
            let confidence = case
                .confidence
                .map(|value| format!(" ({value:.2})"))
                .unwrap_or_default();
            format!("Inspection · {class}{confidence} · {narrative}")
        }
        (Some(class), None) => format!("Inspection · {class}"),
        (None, _) => "No coach inspection recorded yet".to_string(),
    }
}

fn remedy_text(case: &CaseRow) -> String {
    let Some(class) = &case.remedy_class else {
        return "No remedy recorded yet".to_string();
    };
    let detail = case
        .remedy_detail
        .as_ref()
        .map(|detail| compact(detail, 120))
        .filter(|detail| !detail.is_empty());
    match detail {
        Some(detail) => format!("Remedy · {class} · {detail}"),
        None => format!("Remedy · {class}"),
    }
}

fn release_text(cord: &[CordEvent], detail: Option<&Value>) -> String {
    if let Some(event) = cord
        .iter()
        .rev()
        .find(|event| event.kind == CORD_RELEASED || event.kind == "released")
    {
        let mut text = format!("Released · {}", event.at);
        if let Some(reason) = &event.reason {
            text.push_str(&format!(" · {reason}"));
        }
        return text;
    }
    if let Some(status) = detail.and_then(|detail| text(detail, "status"))
        && matches!(status.as_str(), "closed" | "reverted")
    {
        return format!("Kata {status}");
    }
    if let Some(event) = cord
        .iter()
        .rev()
        .find(|event| event.kind == CORD_ENGAGED || event.kind == "engaged")
    {
        let mut text = format!("Cord engaged · {}", event.at);
        if let Some(reason) = &event.reason {
            text.push_str(&format!(" · {reason}"));
        }
        return text;
    }
    "No release recorded yet".to_string()
}

/// The Kata's recorded Gets in procedure order, or the honest empty phrase.
pub fn kata_phases_text(view: &Value) -> String {
    let phases: Vec<String> = view
        .get("gets")
        .and_then(Value::as_array)
        .map(|gets| gets.iter().filter_map(|entry| text(entry, "get")).collect())
        .unwrap_or_default();
    if phases.is_empty() {
        "No Kata Gets recorded yet".to_string()
    } else {
        format!("Gets · {}", phases.join(", "))
    }
}

/// The Kata's held-out measurement: verdict, delta and both held-out scores.
pub fn kata_measurement_text(view: &Value) -> String {
    let Some(measurement) = view.get("measurement").filter(|value| value.is_object()) else {
        return "No held-out measurement recorded yet".to_string();
    };
    let verdict = text(measurement, "verdict").unwrap_or_else(|| "recorded".to_string());
    let delta = measurement
        .get("delta")
        .and_then(Value::as_f64)
        .map(|delta| format!(" · delta {delta:+.3}"))
        .unwrap_or_default();
    let candidate = measurement
        .get("candidate_score")
        .and_then(Value::as_f64)
        .map(|score| format!("{score:.3}"))
        .unwrap_or_else(|| "—".to_string());
    let baseline = measurement
        .get("baseline_score")
        .and_then(Value::as_f64)
        .map(|score| format!("{score:.3}"))
        .unwrap_or_else(|| "—".to_string());
    format!("Measurement · {verdict}{delta} · candidate {candidate} · baseline {baseline}")
}

/// The Kata's adoption decision, or the honest awaiting phrase.
pub fn kata_adoption_text(view: &Value) -> String {
    let Some(adoption) = view.get("adoption").filter(|value| value.is_object()) else {
        return "Awaiting adoption".to_string();
    };
    let by = text(adoption, "adopted_by").unwrap_or_else(|| "a person".to_string());
    let mut line = format!("Adopted by {by}");
    if let Some(note) = text(adoption, "note") {
        line.push_str(&format!(" · {note}"));
    }
    if let Some(when) = text(adoption, "recorded_at") {
        line.push_str(&format!(" · {when}"));
    }
    line
}

/// Joins one case with the cord history and the Kata ledger. `detail` is the `kata.get`
/// answer for the linked Kata, when the council read it; a named link that is not in the
/// ledger, or a detail naming another Kata, stops the chain with the reason.
pub fn assemble(
    case: &CaseRow,
    cord: &[CordEvent],
    ledger: &[Value],
    detail: Option<&Value>,
) -> Chain {
    let mut chain = Chain {
        case_id: case.id.clone(),
        signature: case.signature.clone(),
        cord: cord.iter().map(cord_label).collect(),
        inspection: inspection_text(case),
        remedy: remedy_text(case),
        kata_id: None,
        kata_title: None,
        kata_status: None,
        phases: "No Kata linked".to_string(),
        measurement: "No held-out measurement recorded yet".to_string(),
        adoption: "Awaiting adoption".to_string(),
        release: release_text(cord, detail),
        stop: None,
        links: Vec::new(),
    };
    if let Some(card) = &case.interrupted_card_id {
        chain.links.push(ChainLink {
            key: "improve.chain.card".to_string(),
            label: format!("Open card {}", short_id(card)),
            route: format!("/card/{card}"),
        });
    }
    let Some(kata_id) = &case.kata_id else {
        return chain;
    };
    let Some(row) = ledger
        .iter()
        .find(|row| text(row, "id").as_deref() == Some(kata_id.as_str()))
    else {
        chain.stop = Some(format!(
            "Linked Kata {} is not in this tenant's ledger.",
            short_id(kata_id)
        ));
        return chain;
    };
    if let Some(detail) = detail
        && text(detail, "id").as_deref() != Some(kata_id.as_str())
    {
        chain.stop = Some(format!(
            "The linked Kata {} answered a different record.",
            short_id(kata_id)
        ));
        return chain;
    }
    let view = detail.filter(|detail| detail.is_object()).unwrap_or(row);
    chain.kata_id = Some(kata_id.clone());
    chain.kata_title = text(view, "title").or_else(|| text(row, "title"));
    chain.kata_status = text(view, "status").or_else(|| text(row, "status"));
    chain.phases = kata_phases_text(view);
    chain.measurement = kata_measurement_text(view);
    if let Some(measurement) = view.get("measurement").filter(|value| value.is_object()) {
        for (key, field, label) in [
            (
                "improve.chain.candidate",
                "candidate_run_id",
                "Open candidate run ",
            ),
            (
                "improve.chain.baseline",
                "baseline_run_id",
                "Open baseline run ",
            ),
        ] {
            if let Some(run) = text(measurement, field) {
                chain.links.push(ChainLink {
                    key: key.to_string(),
                    label: format!("{label}{}", short_id(&run)),
                    route: format!("/runs/{run}"),
                });
            }
        }
    }
    chain.adoption = kata_adoption_text(view);
    if let Some(status) = chain.kata_status.as_deref()
        && matches!(status, "closed" | "reverted")
        && chain.release == "No release recorded yet"
    {
        chain.release = format!("Kata {status}");
    }
    chain
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn queue() -> Value {
        json!({
            "items": [
                {
                    "id": "i1",
                    "signature": "run.timeout|agent",
                    "state": "remedied",
                    "interrupted_card_id": "c1",
                    "triage_class": "conveyor_defect",
                    "confidence": 0.82,
                    "narrative": "The worker pool starved.",
                    "kata_candidate_id": "k1",
                    "remedy": {
                        "id": "rm1",
                        "remedy_class": "systemic",
                        "detail": { "kata_id": "k1" },
                        "created_at": "2026-12-24T01:00:00Z"
                    },
                    "created_at": "2026-12-24T00:00:00Z"
                },
                {
                    "id": "i2",
                    "signature": "run.cancel|human",
                    "state": "open",
                    "interrupted_card_id": "c2",
                    "created_at": "2026-12-24T02:00:00Z"
                }
            ]
        })
    }

    fn ledger() -> Value {
        json!([
            {
                "id": "k1",
                "title": "Worker pool starvation",
                "signature": "run.timeout|agent",
                "status": "measured",
                "gets": [{ "get": "observe" }, { "get": "analyse" }],
                "measurement": {
                    "verdict": "improved",
                    "delta": 0.08,
                    "candidate_score": 0.9,
                    "baseline_score": 0.82,
                    "candidate_run_id": "r1",
                    "baseline_run_id": "r2"
                },
                "adoption": null
            }
        ])
    }

    fn ledger_rows() -> Vec<Value> {
        ledger().as_array().unwrap().clone()
    }

    #[test]
    fn the_queue_rows_expose_triage_remedy_and_the_linked_kata() {
        let rows = cases(&queue());
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].signature, "run.timeout|agent");
        assert_eq!(rows[0].triage_class.as_deref(), Some("conveyor_defect"));
        assert_eq!(rows[0].remedy_class.as_deref(), Some("systemic"));
        assert_eq!(rows[0].kata_id.as_deref(), Some("k1"));
        assert!(rows[1].triage_class.is_none());
        assert!(rows[1].kata_id.is_none());
        assert_eq!(
            case_label(&rows[0]),
            "run.timeout|agent · remedied · triage conveyor_defect · remedy systemic · kata k1"
        );
        assert_eq!(case_label(&rows[1]), "run.cancel|human · open");
    }

    #[test]
    fn the_ledger_lists_katas_by_title_status_verdict_and_adoption() {
        let mut list = ledger();
        list[0]["adoption"] = json!({ "adopted_by": "u1", "note": "do it", "recorded_at": "x" });
        let rows = kata_ledger(&list);
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].title, "Worker pool starvation");
        assert_eq!(rows[0].verdict.as_deref(), Some("improved"));
        assert!(rows[0].adopted);
        assert_eq!(
            ledger_label(&rows[0]),
            "Worker pool starvation · measured · run.timeout|agent · measured improved · adopted"
        );
    }

    #[test]
    fn the_chain_names_inspection_kata_phases_measurement_adoption_and_release() {
        let case = &cases(&queue())[0];
        let cord = cord_events(&json!({
            "transitions": [
                { "kind": "andon.engaged", "at": "2026-12-24T00:00:00Z", "actor": "a1", "reason": "Timeouts" },
                { "kind": "andon.released", "at": "2026-12-24T03:00:00Z", "actor": "a2", "reason": "Mitigated" }
            ]
        }));
        let detail = json!({
            "id": "k1",
            "title": "Worker pool starvation",
            "status": "measured",
            "gets": [{ "get": "observe" }, { "get": "analyse" }, { "get": "measure" }],
            "measurement": {
                "verdict": "improved",
                "delta": 0.08,
                "candidate_score": 0.9,
                "baseline_score": 0.82,
                "candidate_run_id": "r1",
                "baseline_run_id": "r2"
            },
            "adoption": { "adopted_by": "u1", "note": "Adopt the pool fix", "recorded_at": "2026-12-24T04:00:00Z" }
        });
        let chain = assemble(case, &cord, &ledger_rows(), Some(&detail));
        assert_eq!(chain.stop, None);
        assert_eq!(
            chain.inspection,
            "Inspection · conveyor_defect (0.82) · The worker pool starved."
        );
        assert_eq!(chain.remedy, "Remedy · systemic · kata_id k1");
        assert_eq!(chain.kata_title.as_deref(), Some("Worker pool starvation"));
        assert_eq!(chain.phases, "Gets · observe, analyse, measure");
        assert_eq!(
            chain.measurement,
            "Measurement · improved · delta +0.080 · candidate 0.900 · baseline 0.820"
        );
        assert_eq!(
            chain.adoption,
            "Adopted by u1 · Adopt the pool fix · 2026-12-24T04:00:00Z"
        );
        assert_eq!(chain.release, "Released · 2026-12-24T03:00:00Z · Mitigated");
        assert_eq!(chain.cord.len(), 2);
        let routes: Vec<&str> = chain.links.iter().map(|link| link.route.as_str()).collect();
        assert_eq!(routes, ["/card/c1", "/runs/r1", "/runs/r2"]);
    }

    #[test]
    fn a_case_without_a_kata_keeps_the_mitigation_path() {
        let case = &cases(&queue())[1];
        let chain = assemble(case, &[], &ledger_rows(), None);
        assert_eq!(chain.stop, None);
        assert_eq!(chain.inspection, "No coach inspection recorded yet");
        assert_eq!(chain.remedy, "No remedy recorded yet");
        assert_eq!(chain.kata_id, None);
        assert_eq!(chain.phases, "No Kata linked");
        assert_eq!(chain.adoption, "Awaiting adoption");
        assert_eq!(chain.release, "No release recorded yet");
    }

    #[test]
    fn a_missing_ledger_row_stops_the_chain_at_the_link() {
        let case = &cases(&queue())[0];
        let chain = assemble(case, &[], &[], None);
        assert_eq!(
            chain.stop.as_deref(),
            Some("Linked Kata k1 is not in this tenant's ledger.")
        );
        assert_eq!(chain.kata_id, None);
        assert_eq!(chain.phases, "No Kata linked");
    }

    #[test]
    fn a_detail_naming_another_kata_stops_the_chain() {
        let case = &cases(&queue())[0];
        let foreign = json!({ "id": "k-other", "title": "Other tenant's kata" });
        let chain = assemble(case, &[], &ledger_rows(), Some(&foreign));
        assert_eq!(
            chain.stop.as_deref(),
            Some("The linked Kata k1 answered a different record.")
        );
        assert_eq!(chain.kata_title, None);
        assert_eq!(chain.measurement, "No held-out measurement recorded yet");
    }

    #[test]
    fn the_ledger_summary_is_used_until_the_detail_loads() {
        let case = &cases(&queue())[0];
        let chain = assemble(case, &[], &ledger_rows(), None);
        assert_eq!(chain.stop, None);
        assert_eq!(chain.kata_title.as_deref(), Some("Worker pool starvation"));
        assert_eq!(chain.kata_status.as_deref(), Some("measured"));
        assert_eq!(chain.phases, "Gets · observe, analyse");
        assert!(chain.measurement.starts_with("Measurement · improved"));
        assert_eq!(chain.adoption, "Awaiting adoption");
    }

    #[test]
    fn engagement_without_release_is_named_as_engaged() {
        let cord = cord_events(&json!({
            "transitions": [{ "kind": "andon.engaged", "at": "t1", "reason": "Repeated failures" }]
        }));
        let chain = assemble(&cases(&queue())[1], &cord, &[], None);
        assert_eq!(chain.release, "Cord engaged · t1 · Repeated failures");
        assert_eq!(chain.cord, ["Engaged · t1 · Repeated failures"]);
    }
}
