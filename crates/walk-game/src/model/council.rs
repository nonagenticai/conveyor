//! The Council view (#3675 BGG.25): the meeting detail, the governance decision records, the
//! ladder decisions and the published minutes parsed into council rows, plus the chair-seat
//! rule.
//!
//! Pure: it never invents a seat, a decision or a minute. The signed-in principal's seat is
//! read from the server's attendance row (`seat`), the chair-only controls follow only from
//! that seat and the manifest's grants, and a malformed output yields no rows.

use serde_json::Value;

/// The store's `SEATS` (`crates/store/src/meetings.rs`): the seats an attendance row may carry.
pub const SEATS: [&str; 5] = ["chair", "member", "presenter", "observer", "delegate"];

/// One row in a council section: a label and the detail the panel shows beside it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CouncilRow {
    /// The row's label (the meeting item, seat, decision title or minute title).
    pub label: String,
    /// The row's detail (outcome, state, answer or meeting reference).
    pub detail: String,
}

impl CouncilRow {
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

/// The chair-only controls the Council view may offer. Each needs the server's recorded
/// `chair` seat, the manifest's grant for its action and the meeting state the store accepts.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ChairControls {
    /// `meetings.minutes_publish`: the chair's approval publishes minutes of a live or closed
    /// meeting.
    pub minutes: bool,
    /// `meetings.close`: the convener ends a live meeting.
    pub close: bool,
}

fn text(row: &Value, key: &str) -> String {
    match row.get(key) {
        Some(Value::String(value)) => value.trim().to_string(),
        Some(Value::Number(value)) => value.to_string(),
        Some(Value::Bool(value)) => value.to_string(),
        _ => String::new(),
    }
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

fn join(parts: &[String]) -> String {
    parts
        .iter()
        .filter(|part| !part.is_empty())
        .cloned()
        .collect::<Vec<_>>()
        .join(" - ")
}

fn who(participant_kind: &str) -> &'static str {
    match participant_kind {
        "job_binding" => "Agent",
        "app_user" => "Player",
        _ => "Participant",
    }
}

/// A short form of an id: the first eight characters (the whole id when shorter).
pub fn short(value: &str) -> String {
    value.chars().take(8).collect()
}

/// The meeting id a `/meetings/:id` route names.
pub fn meeting_id(path: Option<&str>) -> Option<String> {
    let rest = path?.strip_prefix("/meetings/")?;
    if rest.is_empty() || rest.contains('/') {
        None
    } else {
        Some(rest.to_string())
    }
}

/// The attendance row that belongs to the signed-in principal: an `app_user` row whose
/// `participant_id` is the principal. An agent row or another player's row is never the
/// player's seat, and no seat is inferred when the principal is unknown.
pub fn own_seat<'a>(attendance: &'a [Value], principal: Option<&str>) -> Option<&'a Value> {
    let principal = principal?;
    attendance.iter().find(|row| {
        text(row, "participant_kind") == "app_user" && text(row, "participant_id") == principal
    })
}

/// Whether a seat value is the store's `chair` seat.
pub fn is_chair(seat: Option<&str>) -> bool {
    seat == Some("chair")
}

/// Whether the server's attendance names the principal as the recorded chair seat: an
/// `app_user` attendance row for the principal whose `seat` is the store's `chair`. A missing
/// principal, a missing row or another seat is never the chair.
pub fn recorded_chair(attendance: &[Value], principal: Option<&str>) -> bool {
    own_seat(attendance, principal).is_some_and(|row| text(row, "seat") == "chair")
}

/// The chair controls the view may show: the recorded seat must be `chair`, the manifest must
/// grant the action, and the meeting state must be one the store accepts for it - minutes for
/// a live or closed meeting, close for a live meeting only.
pub fn chair_controls(
    seat: Option<&str>,
    status: &str,
    granted_minutes: bool,
    granted_close: bool,
) -> ChairControls {
    let chair = is_chair(seat);
    ChairControls {
        minutes: chair && granted_minutes && matches!(status, "live" | "closed"),
        close: chair && granted_close && status == "live",
    }
}

/// The role line: the chair distinction comes from the server's attendance seat only.
pub fn role_line(seat: Option<&str>) -> String {
    match seat {
        Some("chair") => "You chair this council.".to_string(),
        Some(seat) => format!("You sit as {seat}."),
        None => "You have no seat in this council.".to_string(),
    }
}

/// The signed-in player's attendance line.
pub fn seat_line(seat: &Value) -> String {
    format!(
        "Your seat - {} - {}",
        text(seat, "seat"),
        text(seat, "response_state")
    )
}

/// The current meeting's line: `{type} - {card} - {status}`.
pub fn meeting_line(detail: &Value) -> Option<String> {
    let meeting = detail.get("meeting")?;
    let parts = [
        text(meeting, "meeting_type_name"),
        text(meeting, "card_name"),
        text(meeting, "status"),
    ];
    let line = parts
        .iter()
        .filter(|part| !part.is_empty())
        .cloned()
        .collect::<Vec<_>>()
        .join(" - ");
    (!line.is_empty()).then_some(line)
}

/// The meeting's decision rule line.
pub fn rule_line(detail: &Value) -> Option<String> {
    let rule = text(detail.get("meeting")?, "decision_rule");
    (!rule.is_empty()).then(|| format!("Decision rule - {rule}"))
}

/// The agenda items: `{sequence} - {resolved_kind} {short id}` with the outcome or `open`.
pub fn agenda_rows(detail: &Value) -> Vec<CouncilRow> {
    let Some(agenda) = detail.get("agenda").and_then(Value::as_array) else {
        return Vec::new();
    };
    agenda
        .iter()
        .filter_map(|item| {
            let sequence = text(item, "sequence");
            let kind = text(item, "resolved_kind");
            let id = text(item, "resolved_id");
            if sequence.is_empty() && kind.is_empty() && id.is_empty() {
                return None;
            }
            let mut label = sequence;
            if !label.is_empty() {
                label.push_str(" - ");
            }
            let part = format!("{kind} {}", short(&id));
            label.push_str(part.trim());
            let outcome = text(item, "outcome");
            Some(CouncilRow::new(
                label,
                if outcome.is_empty() {
                    "open".to_string()
                } else {
                    outcome
                },
            ))
        })
        .collect()
}

/// The attendance seats: `{seat} - {who} {short id}` with the invitation and response state.
pub fn seat_rows(detail: &Value) -> Vec<CouncilRow> {
    let Some(attendance) = detail.get("attendance").and_then(Value::as_array) else {
        return Vec::new();
    };
    attendance
        .iter()
        .filter_map(|row| {
            let seat = text(row, "seat");
            let id = text(row, "participant_id");
            if seat.is_empty() && id.is_empty() {
                return None;
            }
            let label = format!(
                "{} - {} {}",
                seat,
                who(&text(row, "participant_kind")),
                short(&id)
            );
            let detail = join(&[text(row, "invitation_state"), text(row, "response_state")]);
            Some(CouncilRow::new(label, detail))
        })
        .collect()
}

/// The positions recorded on the meeting: `item {sequence} - {stance}` with the participant
/// and rationale.
pub fn position_rows(detail: &Value) -> Vec<CouncilRow> {
    let Some(positions) = detail.get("positions").and_then(Value::as_array) else {
        return Vec::new();
    };
    let agenda = detail
        .get("agenda")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    positions
        .iter()
        .filter_map(|row| {
            let stance = text(row, "stance");
            let item_id = text(row, "agenda_item_id");
            if stance.is_empty() && item_id.is_empty() {
                return None;
            }
            let item = agenda.iter().find(|item| text(item, "id") == item_id);
            let label = match item {
                Some(item) => format!("item {} - {stance}", text(item, "sequence")),
                None => format!("{item_id} - {stance}"),
            };
            let rationale = text(row, "rationale");
            let detail = format!(
                "{} {} - {}",
                who(&text(row, "participant_kind")),
                short(&text(row, "participant_id")),
                if rationale.is_empty() {
                    "no rationale".to_string()
                } else {
                    rationale
                }
            );
            Some(CouncilRow::new(label, detail))
        })
        .collect()
}

/// The governance decision records (`decisions.list`): `{key}: {title}` with kind and status.
pub fn decision_rows(page: &Value) -> Vec<CouncilRow> {
    rows(page)
        .into_iter()
        .filter_map(|row| {
            let key = text(row, "key");
            let title = text(row, "title");
            let label = match (key.is_empty(), title.is_empty()) {
                (false, false) => format!("{key}: {title}"),
                (false, true) => key,
                (true, false) => title,
                (true, true) => {
                    let id = text(row, "id");
                    if id.is_empty() {
                        return None;
                    }
                    short(&id)
                }
            };
            let kind = text(row, "kind");
            let status = text(row, "status");
            let detail = format!(
                "{} - {}",
                if kind.is_empty() {
                    "decision"
                } else {
                    kind.as_str()
                },
                if status.is_empty() {
                    "status unknown"
                } else {
                    status.as_str()
                }
            );
            Some(CouncilRow::new(label, detail))
        })
        .collect()
}

/// The ladder decisions (`ladder.list`): `{rung}: {question}` with outcome and answer. With a
/// card id only that card's decisions are returned (the scoped council); with `None` every
/// decision on the page is returned (the overview).
pub fn ladder_rows(page: &Value, card_id: Option<&str>) -> Vec<CouncilRow> {
    rows(page)
        .into_iter()
        .filter_map(|row| {
            let row_card = text(row, "card_id");
            if let Some(wanted) = card_id
                && row_card != wanted
            {
                return None;
            }
            let question = text(row, "question");
            if question.is_empty() {
                return None;
            }
            let rung = text(row, "rung");
            let label = format!(
                "{}: {question}",
                if rung.is_empty() {
                    "ladder"
                } else {
                    rung.as_str()
                }
            );
            let outcome = text(row, "outcome");
            let answer = text(row, "answer");
            let detail = format!(
                "{} - {}",
                if outcome.is_empty() {
                    "pending"
                } else {
                    outcome.as_str()
                },
                if answer.is_empty() {
                    "no answer"
                } else {
                    answer.as_str()
                }
            );
            Some(CouncilRow::new(label, detail))
        })
        .collect()
}

/// The published minutes (`governed_assets.list` with `kind = "minutes"`): `{title}` with the
/// status and the meeting the asset names in `meta.meeting_id`. With a meeting id only that
/// meeting's minutes are returned; with `None` every minutes record on the page.
pub fn minute_rows(page: &Value, meeting: Option<&str>) -> Vec<CouncilRow> {
    rows(page)
        .into_iter()
        .filter_map(|row| {
            let kind = text(row, "kind");
            if !kind.is_empty() && kind != "minutes" {
                return None;
            }
            let meta_meeting = text(
                &row.get("meta").cloned().unwrap_or(Value::Null),
                "meeting_id",
            );
            if let Some(wanted) = meeting
                && meta_meeting != wanted
            {
                return None;
            }
            let title = text(row, "title");
            let status = text(row, "status");
            if title.is_empty() && status.is_empty() {
                return None;
            }
            let label = if title.is_empty() {
                format!("Minutes {}", short(&text(row, "id")))
            } else {
                title
            };
            let place = if meta_meeting.is_empty() {
                "no meeting".to_string()
            } else {
                format!("meeting {}", short(&meta_meeting))
            };
            Some(CouncilRow::new(
                label,
                format!(
                    "{} - {place}",
                    if status.is_empty() {
                        "status unknown"
                    } else {
                        status.as_str()
                    }
                ),
            ))
        })
        .collect()
}

/// The current council meeting from `meetings.list`: the first live meeting, else the first
/// meeting on the page, as `(id, card_name, status)`. A row without an id is never picked.
pub fn current_meeting(page: &Value) -> Option<(String, String, String)> {
    let items = rows(page);
    let pick = items
        .iter()
        .find(|row| text(row, "status") == "live")
        .or_else(|| items.first())?;
    let id = text(pick, "id");
    if id.is_empty() {
        return None;
    }
    let name = text(pick, "card_name");
    let name = if name.is_empty() { short(&id) } else { name };
    Some((id, name, text(pick, "status")))
}

/// The route a meeting's card record opens (`/card/:card_id`) when the id is a safe path
/// segment; a malformed id yields `None` rather than a wrong link.
pub fn card_route(card_id: &str) -> Option<String> {
    let card_id = card_id.trim();
    if card_id.is_empty()
        || card_id.len() > 64
        || !card_id
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || ch == '-' || ch == '_')
    {
        return None;
    }
    Some(format!("/card/{card_id}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn attendance() -> Vec<Value> {
        vec![
            json!({
                "participant_kind": "app_user",
                "participant_id": "p1",
                "seat": "chair",
                "invitation_state": "accepted",
                "response_state": "accepted",
            }),
            json!({
                "participant_kind": "job_binding",
                "participant_id": "binding123456",
                "seat": "member",
                "invitation_state": "invited",
                "response_state": "pending",
            }),
        ]
    }

    #[test]
    fn the_own_seat_reads_the_servers_attendance_row() {
        let rows = attendance();
        let seat = own_seat(&rows, Some("p1")).expect("the principal's row");
        assert_eq!(text(seat, "seat"), "chair");
        assert_eq!(seat_line(seat), "Your seat - chair - accepted");
        // Another player's id never matches, and an agent row is never the player's seat.
        assert!(own_seat(&rows, Some("p2")).is_none());
        assert!(own_seat(&rows, Some("binding123456")).is_none());
        assert!(own_seat(&rows, None).is_none());
        // The chair rule uses the same row: another principal or another seat is never chair.
        assert!(recorded_chair(&rows, Some("p1")));
        assert!(!recorded_chair(&rows, Some("p2")));
        assert!(!recorded_chair(&rows, None));
        let members = vec![json!({
            "participant_kind": "app_user",
            "participant_id": "p1",
            "seat": "member",
        })];
        assert!(!recorded_chair(&members, Some("p1")));
        // The role distinction comes from the seat the server recorded, never a guess.
        assert_eq!(role_line(Some("chair")), "You chair this council.");
        assert_eq!(role_line(Some("member")), "You sit as member.");
        assert_eq!(role_line(None), "You have no seat in this council.");
        assert!(SEATS.contains(&"chair") && !SEATS.contains(&"convener"));
    }

    #[test]
    fn chair_controls_need_the_chair_seat_and_a_grant() {
        assert_eq!(
            chair_controls(Some("chair"), "live", true, true),
            ChairControls {
                minutes: true,
                close: true
            }
        );
        // A closed meeting takes minutes but cannot be closed again.
        assert_eq!(
            chair_controls(Some("chair"), "closed", true, true),
            ChairControls {
                minutes: true,
                close: false
            }
        );
        // A scheduled meeting takes neither.
        assert_eq!(
            chair_controls(Some("chair"), "scheduled", true, true),
            ChairControls::default()
        );
        // A participant seat is never offered a chair control, whatever the grants.
        assert_eq!(
            chair_controls(Some("member"), "live", true, true),
            ChairControls::default()
        );
        assert_eq!(
            chair_controls(None, "live", true, true),
            ChairControls::default()
        );
        // An ungranted action is never offered, even to the chair.
        assert_eq!(
            chair_controls(Some("chair"), "live", false, false),
            ChairControls::default()
        );
        assert!(is_chair(Some("chair")));
        assert!(!is_chair(Some("Chair")));
    }

    #[test]
    fn the_agenda_seat_and_position_rows_keep_the_servers_fields() {
        let detail = json!({
            "meeting": {
                "card_name": "Quarterly portfolio council",
                "meeting_type_name": "Executive council",
                "status": "live",
                "decision_rule": "majority",
                "card_id": "c1",
            },
            "agenda": [
                {"id": "item1", "sequence": 1, "resolved_kind": "card", "resolved_id": "c2", "outcome": null},
                {"id": "item2", "sequence": 2, "resolved_kind": "approval", "resolved_id": "a1", "outcome": "commitment"},
            ],
            "attendance": attendance(),
            "positions": [
                {"agenda_item_id": "item1", "participant_kind": "app_user", "participant_id": "p2", "stance": "approve", "rationale": "The evidence is complete."},
                {"agenda_item_id": "item9", "participant_kind": "job_binding", "participant_id": "binding123456", "stance": "abstain", "rationale": ""},
            ],
        });
        assert_eq!(
            meeting_line(&detail).as_deref(),
            Some("Executive council - Quarterly portfolio council - live")
        );
        assert_eq!(
            rule_line(&detail).as_deref(),
            Some("Decision rule - majority")
        );
        assert_eq!(
            agenda_rows(&detail)
                .iter()
                .map(CouncilRow::line)
                .collect::<Vec<_>>(),
            ["1 - card c2 - open", "2 - approval a1 - commitment",]
        );
        assert_eq!(
            seat_rows(&detail)
                .iter()
                .map(CouncilRow::line)
                .collect::<Vec<_>>(),
            [
                "chair - Player p1 - accepted - accepted",
                "member - Agent binding1 - invited - pending",
            ]
        );
        assert_eq!(
            position_rows(&detail)
                .iter()
                .map(CouncilRow::line)
                .collect::<Vec<_>>(),
            [
                "item 1 - approve - Player p2 - The evidence is complete.",
                "item9 - abstain - Agent binding1 - no rationale",
            ]
        );
    }

    #[test]
    fn decision_ladder_and_minute_rows_filter_and_carry_links() {
        let decisions = json!({"items": [
            {"id": "d1", "kind": "adr", "key": "ADR-001", "title": "Adopt the event spine", "status": "approved"},
            {"id": "d2", "title": "No key decision", "status": "draft"},
        ]});
        assert_eq!(
            decision_rows(&decisions)
                .iter()
                .map(CouncilRow::line)
                .collect::<Vec<_>>(),
            [
                "ADR-001: Adopt the event spine - adr - approved",
                "No key decision - decision - draft",
            ]
        );

        let ladder = json!({"items": [
            {"id": "ld1", "kind": "portfolio_review", "rung": "human", "card_id": "c1", "question": "Approve the Q4 portfolio?", "answer": "accepted", "outcome": "accepted"},
            {"id": "ld2", "kind": "delivery_review", "rung": "rule", "card_id": "c9", "question": "Another card's decision", "answer": "refused", "outcome": "refused"},
        ]});
        assert_eq!(
            ladder_rows(&ladder, Some("c1"))
                .iter()
                .map(CouncilRow::line)
                .collect::<Vec<_>>(),
            ["human: Approve the Q4 portfolio? - accepted - accepted"]
        );
        assert_eq!(ladder_rows(&ladder, None).len(), 2);
        assert!(ladder_rows(&ladder, Some("c404")).is_empty());

        let minutes = json!({"items": [
            {"id": "min1", "kind": "minutes", "title": "Q4 council minutes", "status": "approved", "meta": {"meeting_id": "m1"}},
            {"id": "min2", "kind": "minutes", "title": "Other meeting minutes", "status": "approved", "meta": {"meeting_id": "m9"}},
            {"id": "doc1", "kind": "adr", "title": "Not minutes", "status": "approved", "meta": {"meeting_id": "m1"}},
        ]});
        assert_eq!(
            minute_rows(&minutes, Some("m1"))
                .iter()
                .map(CouncilRow::line)
                .collect::<Vec<_>>(),
            ["Q4 council minutes - approved - meeting m1"]
        );
        assert_eq!(
            minute_rows(&minutes, None)
                .iter()
                .map(CouncilRow::line)
                .collect::<Vec<_>>(),
            [
                "Q4 council minutes - approved - meeting m1",
                "Other meeting minutes - approved - meeting m9",
            ]
        );

        let meetings = json!({"items": [
            {"id": "m9", "card_name": "Scheduled council", "status": "scheduled"},
            {"id": "m1", "card_name": "Quarterly portfolio council", "status": "live"},
        ]});
        assert_eq!(
            current_meeting(&meetings),
            Some((
                "m1".to_string(),
                "Quarterly portfolio council".to_string(),
                "live".to_string()
            ))
        );
        assert_eq!(
            current_meeting(
                &json!({"items": [{"id": "m9", "card_name": "Scheduled council", "status": "scheduled"}]})
            ),
            Some((
                "m9".to_string(),
                "Scheduled council".to_string(),
                "scheduled".to_string()
            ))
        );
        assert_eq!(meeting_id(Some("/meetings/m1")), Some("m1".to_string()));
        assert_eq!(meeting_id(Some("/meetings")), None);
        assert_eq!(meeting_id(Some("/meetings/m1/x")), None);
        assert_eq!(card_route("c1").as_deref(), Some("/card/c1"));
        assert_eq!(card_route("../escape"), None);
        assert_eq!(card_route(""), None);
    }

    #[test]
    fn malformed_inputs_yield_no_rows() {
        let empty = json!({});
        assert!(agenda_rows(&empty).is_empty());
        assert!(seat_rows(&empty).is_empty());
        assert!(position_rows(&empty).is_empty());
        assert!(decision_rows(&empty).is_empty());
        assert!(ladder_rows(&empty, None).is_empty());
        assert!(minute_rows(&empty, None).is_empty());
        assert!(current_meeting(&empty).is_none());
        assert!(meeting_line(&json!({"meeting": {}})).is_none());
        assert!(rule_line(&json!({"meeting": {"decision_rule": ""}})).is_none());
        // Rows missing the fields each section keys on are dropped, never fabricated.
        let junk = json!({"items": [{"unexpected": true}, {"question": ""}]});
        assert!(decision_rows(&junk).is_empty());
        assert!(ladder_rows(&junk, None).is_empty());
        assert!(minute_rows(&junk, None).is_empty());
        assert!(
            current_meeting(&json!({"items": [{"card_name": "No id", "status": "live"}]}))
                .is_none()
        );
    }
}
