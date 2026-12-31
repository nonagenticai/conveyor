//! The Board flow model (#3676 BGG.22–23): the lane WIP policy, the flow summary, the blocked
//! cards, the coach queue items for the board's project and the board's collaboration threads,
//! parsed from the settled reads of `/board/:board_id`.
//!
//! The model is pure: it turns each read's output into labelled rows for the panel. It never
//! re-derives a verdict and never invents a missing record; a lane without a `wip_limit` has no
//! limit, `null` flow figures are reported as not computed, and an output holding no rows yields
//! no rows, so the panel can show its empty state honestly.

use std::collections::BTreeMap;

use serde_json::Value;

/// One row in a board flow section: a label and the detail the panel shows beside it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BoardRow {
    /// The row's label (a lane name, a metric, a card name or an interruption signature).
    pub label: String,
    /// The row's detail (counts, limits, durations, triage and remedy classes).
    pub detail: String,
}

impl BoardRow {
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

fn short(value: &str) -> String {
    value.chars().take(8).collect()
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

/// The board's cards by id to their display name, from the cards page's `items`.
fn card_names(cards: &Value) -> BTreeMap<String, String> {
    let mut names = BTreeMap::new();
    for card in rows(cards) {
        let id = text(card, "id");
        if id.is_empty() {
            continue;
        }
        names.insert(id, text(card, "name"));
    }
    names
}

fn card_count_text(count: i64) -> String {
    if count == 1 {
        "1 card".to_string()
    } else {
        format!("{count} cards")
    }
}

/// Each lane of the board (`boards.get`'s `lists`) against its server `wip_limit` and
/// `card_count`. A lane without a limit says so; the panel never invents one.
pub fn lane_rows(board: &Value) -> Vec<BoardRow> {
    let Some(lists) = board.get("lists").and_then(Value::as_array) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for entry in lists {
        let list = entry.get("list").unwrap_or(entry);
        let name = text(list, "name");
        let id = text(list, "id");
        let label = if !name.is_empty() {
            name
        } else if !id.is_empty() {
            short(&id)
        } else {
            continue;
        };
        let Some(card_count) = entry.get("card_count").and_then(Value::as_i64) else {
            continue;
        };
        let detail = match list.get("wip_limit").and_then(Value::as_i64) {
            Some(limit) => {
                let mut detail = format!("{} - WIP limit {limit}", card_count_text(card_count));
                if card_count > limit {
                    detail.push_str(" - over limit");
                }
                detail
            }
            None => format!("{} - no WIP limit", card_count_text(card_count)),
        };
        out.push(BoardRow::new(label, detail));
    }
    out
}

fn duration(value: Option<&Value>) -> String {
    match value.and_then(Value::as_f64) {
        Some(seconds) if seconds.fract() == 0.0 => format!("{seconds:.0}s"),
        Some(seconds) => format!("{seconds:.1}s"),
        None => "not computed".to_string(),
    }
}

fn percent(value: Option<&Value>) -> String {
    match value.and_then(Value::as_f64) {
        Some(ratio) => format!("{:.0}%", ratio * 100.0),
        None => "not computed".to_string(),
    }
}

/// The flow summary from `metrics.flow`: WIP, throughput, the blocked and lead times, flow
/// efficiency, rework and every figure the server reported unavailable with its reason. A
/// `null` figure is never rendered as zero.
pub fn flow_rows(flow: &Value) -> Vec<BoardRow> {
    if flow.get("wip").is_none() && flow.get("throughput").is_none() {
        return Vec::new();
    }
    let mut rows = Vec::new();
    if let Some(wip) = flow.get("wip").and_then(Value::as_i64) {
        rows.push(BoardRow::new("WIP", wip.to_string()));
    }
    if let Some(throughput) = flow.get("throughput").and_then(Value::as_i64) {
        rows.push(BoardRow::new("Throughput", throughput.to_string()));
    }
    rows.push(BoardRow::new(
        "Blocked time",
        duration(flow.get("block_time_seconds")),
    ));
    rows.push(BoardRow::new(
        "Lead time",
        duration(flow.get("lead_time_seconds")),
    ));
    rows.push(BoardRow::new(
        "Flow efficiency",
        percent(flow.get("flow_efficiency")),
    ));
    if let (Some(rework), Some(total)) = (
        flow.get("rework_count").and_then(Value::as_i64),
        flow.get("total_count").and_then(Value::as_i64),
    ) {
        let mut detail = format!("{rework} of {total} runs");
        if let Some(rate) = flow.get("rework_rate").and_then(Value::as_f64) {
            detail.push_str(&format!(" - {:.0}%", rate * 100.0));
        }
        rows.push(BoardRow::new("Rework", detail));
    }
    for item in flow
        .get("unavailable")
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or(&[])
    {
        let metric = text(item, "metric");
        let reason = text(item, "reason");
        let label = if metric.is_empty() {
            "Metric".to_string()
        } else {
            metric
        };
        let detail = if reason.is_empty() {
            "not computed".to_string()
        } else {
            format!("not computed - {reason}")
        };
        rows.push(BoardRow::new(label, detail));
    }
    rows
}

/// A checklist can report blockers even when a task lacks its completion
/// flag. In that case the completion ratio is unknown, never zero.
#[derive(Default)]
pub struct Checklist {
    pub progress: Option<(usize, usize)>,
    pub blocker: Option<String>,
}

pub fn checklist(card: &Value) -> Checklist {
    let Some(lists) = card.get("task_lists").and_then(Value::as_array) else {
        return Checklist::default();
    };
    let mut total = 0;
    let mut done = 0;
    let mut complete = true;
    let mut blocker = None;
    for list in lists {
        let Some(tasks) = list.get("tasks").and_then(Value::as_array) else {
            complete = false;
            continue;
        };
        for task in tasks {
            total += 1;
            match task.get("done").and_then(Value::as_bool) {
                Some(true) => done += 1,
                Some(false) => {}
                None => complete = false,
            }
            if blocker.is_none() && text(task, "status") == "blocked" {
                blocker = Some(text(task, "blocker"));
            }
        }
    }
    Checklist {
        progress: (complete && total > 0).then_some((done, total)),
        blocker,
    }
}

/// Server lane counts include cards outside the currently loaded page.
#[derive(Default, Clone, Copy)]
pub struct Capacity {
    pub cards: Option<u64>,
    pub limit: Option<u64>,
}

impl Capacity {
    pub fn from_entry(entry: &Value) -> Self {
        let lane = entry.get("list").unwrap_or(entry);
        Self {
            cards: entry.get("card_count").and_then(Value::as_u64),
            limit: lane.get("wip_limit").and_then(Value::as_u64),
        }
    }

    pub fn label(self) -> String {
        match (self.cards, self.limit) {
            (Some(n), Some(limit)) if n > limit => format!("WIP {n}/{limit} · {} over", n - limit),
            (Some(n), Some(limit)) if n == limit => format!("WIP {n}/{limit} · full"),
            (Some(n), Some(limit)) => format!("WIP {n}/{limit}"),
            (Some(1), None) => "1 card · No WIP limit".into(),
            (Some(n), None) => format!("{n} cards · No WIP limit"),
            (None, Some(limit)) => format!("WIP limit {limit}"),
            (None, None) => "No WIP limit".into(),
        }
    }
}

/// The blocked cards on the board: each card carrying a checklist task whose server `status`
/// is `blocked`, with that task's blocker text when one is recorded.
pub fn blocked_rows(cards: &Value) -> Vec<BoardRow> {
    let mut out = Vec::new();
    for card in rows(cards) {
        let Some(blocker) = checklist(card).blocker else {
            continue;
        };
        let name = text(card, "name");
        let id = text(card, "id");
        let label = if !name.is_empty() {
            name
        } else if !id.is_empty() {
            short(&id)
        } else {
            continue;
        };
        let detail = if blocker.is_empty() {
            "blocked".to_string()
        } else {
            format!("blocked - {blocker}")
        };
        out.push(BoardRow::new(label, detail));
    }
    out
}

/// The coach queue items whose interruption or coach card is a card on this board, with their
/// state, triage class and recorded remedy class (or the honest `untriaged` / `no remedy
/// recorded` when the server carries neither).
pub fn coach_rows(queue: &Value, cards: &Value) -> Vec<BoardRow> {
    let names = card_names(cards);
    let mut out = Vec::new();
    for item in rows(queue) {
        let interrupted = text(item, "interrupted_card_id");
        let coach_card = text(item, "coach_card_id");
        if !names.contains_key(&interrupted) && !names.contains_key(&coach_card) {
            continue;
        }
        let signature = text(item, "signature");
        let id = text(item, "id");
        let label = if !signature.is_empty() {
            signature
        } else if !id.is_empty() {
            format!("Interruption {}", short(&id))
        } else {
            continue;
        };
        let state = text(item, "state");
        let state = if state.is_empty() {
            "state unknown".to_string()
        } else {
            state
        };
        let triage = text(item, "triage_class");
        let triage = if triage.is_empty() {
            "untriaged".to_string()
        } else {
            triage
        };
        let remedy = item
            .get("remedy")
            .map(|remedy| text(remedy, "remedy_class"))
            .unwrap_or_default();
        let remedy = if remedy.is_empty() {
            "no remedy recorded".to_string()
        } else {
            remedy
        };
        out.push(BoardRow::new(
            label,
            format!("{state} - {triage} - {remedy}"),
        ));
    }
    out
}

/// The collaboration threads (`messages.list`) whose subject is a card on this board, labelled
/// by the card name with the thread's status and seat.
pub fn collab_rows(messages: &Value, cards: &Value) -> Vec<BoardRow> {
    let names = card_names(cards);
    let mut out = Vec::new();
    for thread in messages
        .get("threads")
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or(&[])
    {
        let subject_id = text(thread, "subject_id");
        let Some(card_name) = names.get(&subject_id) else {
            continue;
        };
        let thread_id = text(thread, "id");
        let label = if !card_name.is_empty() {
            card_name.clone()
        } else if !thread_id.is_empty() {
            format!("Thread {}", short(&thread_id))
        } else {
            continue;
        };
        let status = text(thread, "status");
        let status = if status.is_empty() {
            "status unknown".to_string()
        } else {
            status
        };
        let kind = text(thread, "subject_kind");
        let kind = if kind.is_empty() {
            "subject".to_string()
        } else {
            kind
        };
        let seat = text(thread, "position_id");
        let seat = if seat.is_empty() {
            "no seat".to_string()
        } else {
            format!("seat {}", short(&seat))
        };
        out.push(BoardRow::new(
            label,
            format!("{status} - {kind} thread - {seat}"),
        ));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn the_lane_rows_show_each_wip_limit_against_the_card_count_and_never_invent_one() {
        let board = json!({
            "board": {"id": "b1", "project_id": "p1", "name": "Delivery", "version": 1},
            "lists": [
                {"list": {"id": "l1", "name": "Active", "kind": "active", "wip_limit": 3}, "card_count": 4},
                {"list": {"id": "l2", "name": "Waiting", "kind": "waiting", "wip_limit": null}, "card_count": 2},
                {"list": {"id": "l3", "name": "Done", "kind": "done", "wip_limit": 2}, "card_count": 2},
                {"list": {"id": "l4", "name": "Review", "kind": "active"}, "card_count": 1},
            ]
        });
        let lines: Vec<String> = lane_rows(&board).iter().map(BoardRow::line).collect();
        assert_eq!(
            lines,
            [
                "Active - 4 cards - WIP limit 3 - over limit",
                "Waiting - 2 cards - no WIP limit",
                "Done - 2 cards - WIP limit 2",
                "Review - 1 card - no WIP limit",
            ]
        );
    }

    #[test]
    fn the_flow_rows_report_throughput_blocked_time_and_unavailable_metrics() {
        let flow = json!({
            "wip": 3,
            "throughput": 5,
            "lead_time_seconds": null,
            "cycle_time_seconds": null,
            "queue_time_seconds": null,
            "block_time_seconds": 250.0,
            "flow_efficiency": 0.25,
            "rework_count": 2,
            "total_count": 8,
            "rework_rate": 0.25,
            "unavailable": [{"metric": "queue_time", "reason": "no ledger yet"}],
        });
        let lines: Vec<String> = flow_rows(&flow).iter().map(BoardRow::line).collect();
        assert_eq!(
            lines,
            [
                "WIP - 3",
                "Throughput - 5",
                "Blocked time - 250s",
                "Lead time - not computed",
                "Flow efficiency - 25%",
                "Rework - 2 of 8 runs - 25%",
                "queue_time - not computed - no ledger yet",
            ]
        );
    }

    #[test]
    fn blocked_rows_name_each_card_with_a_blocked_task_and_its_blocker() {
        let cards = json!({
            "items": [
                {
                    "id": "c1",
                    "name": "Draft spec",
                    "task_lists": [
                        {"tasks": [{"status": "todo", "name": "Read"}, {"status": "blocked", "blocker": "waiting on platform"}]}
                    ]
                },
                {"id": "c2", "name": "Ship", "task_lists": [{"tasks": [{"status": "blocked"}]}]},
                {"id": "c3", "name": "Notes", "task_lists": [{"tasks": [{"status": "done"}]}]},
            ]
        });
        let lines: Vec<String> = blocked_rows(&cards).iter().map(BoardRow::line).collect();
        assert_eq!(
            lines,
            [
                "Draft spec - blocked - waiting on platform",
                "Ship - blocked",
            ]
        );
    }

    #[test]
    fn coach_rows_keep_only_the_board_cards_interruptions_and_name_triage_and_remedy() {
        let cards = json!({
            "items": [{"id": "c1", "name": "Draft spec"}, {"id": "c2", "name": "Ship"}]
        });
        let queue = json!({
            "items": [
                {"id": "i1", "interrupted_card_id": "c1", "coach_card_id": "cc1", "signature": "sig-one", "state": "open", "triage_class": null, "remedy": null},
                {"id": "i2", "interrupted_card_id": "c99", "coach_card_id": "cc2", "signature": "other-board", "state": "open", "triage_class": null, "remedy": null},
                {"id": "i3", "interrupted_card_id": "c2", "coach_card_id": "cc3", "signature": "sig-two", "state": "remedied", "triage_class": "conveyor_defect", "remedy": {"id": "r1", "remedy_class": "retry"}},
                {"id": "i4", "interrupted_card_id": "c88", "coach_card_id": "c2", "signature": "sig-three", "state": "escalated", "triage_class": null, "remedy": null},
                {"id": "i5", "interrupted_card_id": "c1", "coach_card_id": "cc5", "state": "open"},
            ]
        });
        let lines: Vec<String> = coach_rows(&queue, &cards)
            .iter()
            .map(BoardRow::line)
            .collect();
        assert_eq!(
            lines,
            [
                "sig-one - open - untriaged - no remedy recorded",
                "sig-two - remedied - conveyor_defect - retry",
                "sig-three - escalated - untriaged - no remedy recorded",
                "Interruption i5 - open - untriaged - no remedy recorded",
            ]
        );
    }

    #[test]
    fn collab_rows_keep_threads_on_board_cards() {
        let cards = json!({"items": [{"id": "c1", "name": "Draft spec"}]});
        let messages = json!({
            "threads": [
                {"id": "t1", "subject_kind": "card", "subject_id": "c1", "position_id": "pos123456789", "status": "open"},
                {"id": "t2", "subject_kind": "card", "subject_id": "c99", "position_id": "pos2", "status": "open"},
            ],
            "messages": [],
        });
        let lines: Vec<String> = collab_rows(&messages, &cards)
            .iter()
            .map(BoardRow::line)
            .collect();
        assert_eq!(lines, ["Draft spec - open - card thread - seat pos12345"]);
    }

    #[test]
    fn malformed_outputs_yield_no_rows_instead_of_panicking() {
        let empty = json!({});
        assert!(lane_rows(&empty).is_empty());
        assert!(lane_rows(&json!({"lists": "bad"})).is_empty());
        assert!(flow_rows(&empty).is_empty());
        assert!(blocked_rows(&empty).is_empty());
        assert!(coach_rows(&empty, &empty).is_empty());
        assert!(collab_rows(&empty, &empty).is_empty());
        assert!(coach_rows(&json!({"items": [{"id": "i1"}]}), &json!({"items": []})).is_empty());
    }
}
