//! The work-package handoff: approval gates, reviewer decisions and seat delegations
//! (#3639 BGG.14–15).
//!
//! Existing contracts only: `approvals.list {card_id}` returns the package's gates with every
//! recorded `ApprovalDecisionOut`; `positions.list {scope_kind:"project", scope_id}` returns the
//! project's seats; `positions.get {id}` returns one seat with its `delegations`;
//! `positions.delegate` and `positions.revoke_delegation` write one delegation for the seat's
//! holder. Plain data so the native tests drive every branch without a browser.

use serde_json::{Value, json};

use crate::model::messages::{short_id, validate_id};

/// One recorded decision on an approval gate (`ApprovalDecisionOut`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Decision {
    pub approver: String,
    pub decision: String,
    pub note: String,
    pub decided_by_kind: String,
    pub decided_at: String,
}

/// One approval gate (`ApprovalOut`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Approval {
    pub id: String,
    pub gate: String,
    pub status: String,
    pub requested_by: String,
    pub target: Option<String>,
    pub required_decisions: u16,
    pub approvals: u16,
    pub decisions: Vec<Decision>,
}

/// One project-scoped seat (`PositionOut`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Seat {
    pub id: String,
    pub title: String,
    pub status: String,
    pub holder: Option<String>,
}

/// One seat delegation (`DelegationOut`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Delegation {
    pub id: String,
    pub position_id: String,
    pub from_user_id: String,
    pub to_user_id: String,
    pub authority_class: String,
    pub starts_at: String,
    pub ends_at: String,
    pub revoked_at: Option<String>,
}

/// A seat with the delegations `positions.get` returned for it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SeatDetail {
    pub seat: Seat,
    pub delegations: Vec<Delegation>,
}

/// The validated input of `positions.delegate`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DelegateInput {
    pub to_user_id: String,
    pub authority_class: String,
    pub starts_at: String,
    pub ends_at: String,
}

fn text(value: &Value, key: &str) -> Option<String> {
    value
        .get(key)
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|text| !text.is_empty())
        .map(str::to_owned)
}

fn number(value: &Value, key: &str) -> u16 {
    value
        .get(key)
        .and_then(Value::as_u64)
        .map(|n| u16::try_from(n).unwrap_or(u16::MAX))
        .unwrap_or(0)
}

fn person(row: &Value, label_key: &str, id_key: &str, fallback: &str) -> String {
    text(row, label_key)
        .or_else(|| text(row, id_key).map(|id| short_id(&id).to_string()))
        .unwrap_or_else(|| fallback.to_string())
}

/// Reads the gates from one `approvals.list` page.
pub fn approvals(output: &Value) -> Result<Vec<Approval>, String> {
    let rows = output
        .get("items")
        .and_then(Value::as_array)
        .ok_or_else(|| "Unreadable approvals.list response: items is missing.".to_string())?;
    rows.iter()
        .map(|row| {
            let id = text(row, "id").ok_or("An approvals.list row has no id.")?;
            let gate = text(row, "gate").ok_or("An approvals.list row has no gate.")?;
            let status = text(row, "status").ok_or("An approvals.list row has no status.")?;
            let decisions = row
                .get("decisions")
                .and_then(Value::as_array)
                .map(|rows| {
                    rows.iter()
                        .map(|decision| {
                            let approver =
                                person(decision, "approver", "approver_id", "Unknown approver");
                            Ok(Decision {
                                approver,
                                decision: text(decision, "decision")
                                    .ok_or("An approval decision has no decision.")?,
                                note: decision
                                    .get("note")
                                    .and_then(Value::as_str)
                                    .map(str::trim)
                                    .unwrap_or_default()
                                    .to_string(),
                                decided_by_kind: text(decision, "decided_by_kind")
                                    .unwrap_or_else(|| "unknown".to_string()),
                                decided_at: text(decision, "decided_at").unwrap_or_default(),
                            })
                        })
                        .collect::<Result<Vec<_>, String>>()
                })
                .transpose()?
                .unwrap_or_default();
            Ok(Approval {
                id,
                gate,
                status,
                requested_by: person(
                    row,
                    "requested_by_label",
                    "requested_by",
                    "unknown requester",
                ),
                target: text(row, "target"),
                required_decisions: number(row, "required_decisions"),
                approvals: number(row, "approvals"),
                decisions,
            })
        })
        .collect()
}

/// One gate's readable line: `cards.update · pending · 1/1 approvals · requested by Bob`.
pub fn approval_label(row: &Approval) -> String {
    format!(
        "{} · {} · {}/{} approvals · requested by {}",
        row.gate, row.status, row.approvals, row.required_decisions, row.requested_by
    )
}

/// The exact thing a gate authorises, when it names one.
pub fn approval_target(row: &Approval) -> Option<String> {
    row.target.clone()
}

/// One decision's readable line: `Bob · approve · human · 2026-12-24T06:00:00Z`.
pub fn decision_label(row: &Decision) -> String {
    if row.decided_at.is_empty() {
        format!(
            "{} · {} · {}",
            row.approver, row.decision, row.decided_by_kind
        )
    } else {
        format!(
            "{} · {} · {} · {}",
            row.approver, row.decision, row.decided_by_kind, row.decided_at
        )
    }
}

/// The decision's rationale note, when the decider left one.
pub fn decision_note(row: &Decision) -> Option<String> {
    let note = row.note.trim();
    (!note.is_empty()).then(|| note.to_string())
}

fn seat(row: &Value) -> Result<Seat, String> {
    let id = text(row, "id").ok_or("A positions row has no id.")?;
    Ok(Seat {
        id,
        title: text(row, "title").unwrap_or_else(|| "Untitled seat".to_string()),
        status: text(row, "status").unwrap_or_else(|| "unknown".to_string()),
        holder: text(row, "holder_user_id"),
    })
}

/// Reads the seats from one `positions.list` response (a bare array of `PositionOut`).
pub fn seats(output: &Value) -> Result<Vec<Seat>, String> {
    let rows = output
        .as_array()
        .ok_or_else(|| "Unreadable positions.list response: expected a list.".to_string())?;
    rows.iter().map(seat).collect()
}

/// One seat's readable line: `Project manager · active · held by 11111111`.
pub fn seat_label(row: &Seat) -> String {
    let holder = match &row.holder {
        Some(holder) => format!("held by {}", short_id(holder)),
        None => "vacant".to_string(),
    };
    format!("{} · {} · {}", row.title, row.status, holder)
}

fn delegation(row: &Value) -> Result<Delegation, String> {
    let id = text(row, "id").ok_or("A delegation row has no id.")?;
    let position_id = text(row, "position_id").ok_or("A delegation row has no seat.")?;
    let from_user_id = text(row, "from_user_id").ok_or("A delegation row has no delegator.")?;
    let to_user_id = text(row, "to_user_id").ok_or("A delegation row has no delegate.")?;
    let authority_class =
        text(row, "authority_class").ok_or("A delegation row has no authority class.")?;
    let starts_at = text(row, "starts_at").ok_or("A delegation row has no start.")?;
    let ends_at = text(row, "ends_at").ok_or("A delegation row has no end.")?;
    let revoked_at = row
        .get("revoked_at")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_owned);
    Ok(Delegation {
        id,
        position_id,
        from_user_id,
        to_user_id,
        authority_class,
        starts_at,
        ends_at,
        revoked_at,
    })
}

/// Reads one `positions.get` response: the seat and its delegations.
pub fn position_detail(output: &Value) -> Result<SeatDetail, String> {
    let seat = seat(output)?;
    let delegations = output
        .get("delegations")
        .and_then(Value::as_array)
        .map(|rows| {
            rows.iter()
                .map(delegation)
                .collect::<Result<Vec<_>, String>>()
        })
        .transpose()?
        .unwrap_or_default();
    Ok(SeatDetail { seat, delegations })
}

/// One delegation's readable line: `approve · 11111111 → 99999999 · start to end`, with a
/// revocation suffix when one was recorded.
pub fn delegation_label(row: &Delegation) -> String {
    let mut label = format!(
        "{} · {} → {} · {} to {}",
        row.authority_class,
        short_id(&row.from_user_id),
        short_id(&row.to_user_id),
        row.starts_at,
        row.ends_at
    );
    if let Some(revoked) = &row.revoked_at {
        label.push_str(&format!(" · revoked {revoked}"));
    }
    label
}

/// Whether the signed-in principal is the seat's holder, so the seat's authority may be
/// delegated or its delegations revoked.
pub fn is_holder(seat: &Seat, principal: Option<&str>) -> bool {
    matches!((seat.holder.as_deref(), principal), (Some(holder), Some(user)) if holder == user)
}

/// Whether the signed-in principal may revoke this delegation: the delegating holder, on an
/// unrevoked delegation.
pub fn can_revoke(row: &Delegation, principal: Option<&str>) -> bool {
    row.revoked_at.is_none() && principal.is_some_and(|user| user == row.from_user_id)
}

/// Refuses a missing or malformed delegation input before any request is sent. The server
/// remains the authority for the window's time zone shape and whether the user exists.
pub fn validate_delegate(
    to_user_id: &str,
    authority_class: &str,
    starts_at: &str,
    ends_at: &str,
) -> Result<DelegateInput, String> {
    let to_user_id = validate_id("delegate user id", to_user_id)?;
    let authority_class = authority_class.trim();
    if authority_class.is_empty() {
        return Err("Enter the authority class.".to_string());
    }
    let starts_at = starts_at.trim();
    if starts_at.is_empty() {
        return Err("Enter the delegation start.".to_string());
    }
    let ends_at = ends_at.trim();
    if ends_at.is_empty() {
        return Err("Enter the delegation end.".to_string());
    }
    if starts_at.ends_with('Z') && ends_at.ends_with('Z') && ends_at < starts_at {
        return Err("The delegation window must end after it starts.".to_string());
    }
    Ok(DelegateInput {
        to_user_id,
        authority_class: authority_class.to_string(),
        starts_at: starts_at.to_string(),
        ends_at: ends_at.to_string(),
    })
}

/// The `positions.delegate` request for one seat.
pub fn delegate_input(position_id: &str, input: &DelegateInput) -> Value {
    json!({
        "position_id": position_id,
        "to_user_id": input.to_user_id,
        "authority_class": input.authority_class,
        "starts_at": input.starts_at,
        "ends_at": input.ends_at,
    })
}

/// The `positions.revoke_delegation` request for one delegation.
pub fn revoke_input(delegation_id: &str) -> Value {
    json!({"id": delegation_id})
}

#[cfg(test)]
mod tests {
    use super::*;

    fn uuid(digit: char) -> String {
        format!(
            "{digit}{digit}{digit}{digit}{digit}{digit}{digit}{digit}-1111-4111-8111-111111111111"
        )
    }

    fn sample_approvals() -> Value {
        json!({
            "items": [{
                "id": "a1",
                "gate": "cards.update",
                "kind": "action",
                "status": "approved",
                "target": "card:c1",
                "requested_by": uuid('2'),
                "requested_by_label": "Bob",
                "required_decisions": 1,
                "approvals": 1,
                "decisions": [{
                    "approver_id": uuid('3'),
                    "approver": "Carol",
                    "decision": "approve",
                    "note": "  Evidence reviewed.  ",
                    "decided_by_kind": "human",
                    "decided_at": "2026-12-24T06:00:00Z"
                }]
            }],
            "next_cursor": null
        })
    }

    #[test]
    fn parses_gates_and_decisions_with_rationale() {
        let rows = approvals(&sample_approvals()).expect("approvals parse");
        assert_eq!(rows.len(), 1);
        let gate = &rows[0];
        assert_eq!(gate.id, "a1");
        assert_eq!(gate.requested_by, "Bob");
        assert_eq!(gate.required_decisions, 1);
        assert_eq!(gate.target.as_deref(), Some("card:c1"));
        assert_eq!(
            approval_label(gate),
            "cards.update · approved · 1/1 approvals · requested by Bob"
        );
        assert_eq!(approval_target(gate).as_deref(), Some("card:c1"));
        assert_eq!(gate.decisions.len(), 1);
        let decision = &gate.decisions[0];
        assert_eq!(
            decision_label(decision),
            "Carol · approve · human · 2026-12-24T06:00:00Z"
        );
        assert_eq!(
            decision_note(decision).as_deref(),
            Some("Evidence reviewed.")
        );
    }

    #[test]
    fn a_gate_without_an_items_page_or_decision_without_a_value_is_refused() {
        assert!(approvals(&json!({"threads": []})).is_err());
        assert!(
            approvals(&json!({"items": [{
                "id": "a1", "gate": "g", "status": "pending",
                "decisions": [{"approver": "Carol"}]
            }]}))
            .is_err()
        );
    }

    #[test]
    fn a_gate_without_decisions_has_no_history_rows_and_no_note() {
        let output = json!({"items": [{
            "id": "a1", "gate": "cards.update", "status": "pending",
            "requested_by": uuid('2'), "required_decisions": 2, "approvals": 0
        }]});
        let rows = approvals(&output).expect("approvals parse");
        assert!(rows[0].decisions.is_empty());
        assert_eq!(rows[0].requested_by, "22222222");
        assert_eq!(
            approval_label(&rows[0]),
            "cards.update · pending · 0/2 approvals · requested by 22222222"
        );
        assert!(approval_target(&rows[0]).is_none());
    }

    #[test]
    fn parses_seats_from_the_bare_list_and_labels_vacant_or_held() {
        let output = json!([
            {"id": uuid('1'), "title": "Project manager", "status": "active", "holder_user_id": uuid('9')},
            {"id": uuid('2'), "title": "Reviewer", "status": "open"}
        ]);
        let rows = seats(&output).expect("seats parse");
        assert_eq!(rows.len(), 2);
        assert_eq!(
            seat_label(&rows[0]),
            "Project manager · active · held by 99999999"
        );
        assert_eq!(seat_label(&rows[1]), "Reviewer · open · vacant");
        assert!(seats(&json!({"items": []})).is_err());
    }

    #[test]
    fn parses_position_detail_with_delegations_and_revocation() {
        let output = json!({
            "id": uuid('1'),
            "title": "Project manager",
            "status": "active",
            "holder_user_id": uuid('9'),
            "delegations": [
                {
                    "id": "d1",
                    "position_id": uuid('1'),
                    "from_user_id": uuid('9'),
                    "to_user_id": uuid('8'),
                    "authority_class": "approve",
                    "starts_at": "2026-12-24T00:00:00Z",
                    "ends_at": "2026-12-31T00:00:00Z"
                },
                {
                    "id": "d2",
                    "position_id": uuid('1'),
                    "from_user_id": uuid('9'),
                    "to_user_id": uuid('7'),
                    "authority_class": "sign",
                    "starts_at": "2026-12-01T00:00:00Z",
                    "ends_at": "2026-12-05T00:00:00Z",
                    "revoked_at": "2026-12-02T00:00:00Z"
                }
            ]
        });
        let detail = position_detail(&output).expect("detail parses");
        let holder = uuid('9');
        assert_eq!(detail.seat.holder.as_deref(), Some(holder.as_str()));
        assert_eq!(detail.delegations.len(), 2);
        assert_eq!(
            delegation_label(&detail.delegations[0]),
            "approve · 99999999 → 88888888 · 2026-12-24T00:00:00Z to 2026-12-31T00:00:00Z"
        );
        assert_eq!(
            delegation_label(&detail.delegations[1]),
            "sign · 99999999 → 77777777 · 2026-12-01T00:00:00Z to 2026-12-05T00:00:00Z · revoked 2026-12-02T00:00:00Z"
        );
        assert!(can_revoke(&detail.delegations[0], Some(&uuid('9'))));
        assert!(!can_revoke(&detail.delegations[0], Some(&uuid('8'))));
        assert!(!can_revoke(&detail.delegations[1], Some(&uuid('9'))));
        assert!(is_holder(&detail.seat, Some(&uuid('9'))));
        assert!(!is_holder(&detail.seat, Some(&uuid('8'))));
        assert!(!is_holder(&detail.seat, None));
    }

    #[test]
    fn position_detail_without_delegations_reads_as_empty() {
        let output = json!({"id": uuid('1'), "title": "Reviewer", "status": "active"});
        let detail = position_detail(&output).expect("detail parses");
        assert!(detail.delegations.is_empty());
        assert!(detail.seat.holder.is_none());
    }

    #[test]
    fn delegate_validation_refuses_missing_or_inverted_inputs_before_any_request() {
        assert_eq!(
            validate_delegate(
                "  ",
                "approve",
                "2026-12-24T00:00:00Z",
                "2026-12-31T00:00:00Z"
            )
            .unwrap_err(),
            "Enter the delegate user id."
        );
        assert_eq!(
            validate_delegate("not-a-uuid", "approve", "a", "b").unwrap_err(),
            "The delegate user id is not a UUID."
        );
        assert_eq!(
            validate_delegate(&uuid('8'), "  ", "a", "b").unwrap_err(),
            "Enter the authority class."
        );
        assert_eq!(
            validate_delegate(&uuid('8'), "approve", " ", "b").unwrap_err(),
            "Enter the delegation start."
        );
        assert_eq!(
            validate_delegate(&uuid('8'), "approve", "a", " ").unwrap_err(),
            "Enter the delegation end."
        );
        assert_eq!(
            validate_delegate(
                &uuid('8'),
                "approve",
                "2026-12-31T00:00:00Z",
                "2026-12-24T00:00:00Z"
            )
            .unwrap_err(),
            "The delegation window must end after it starts."
        );
    }

    #[test]
    fn delegate_and_revoke_builders_carry_the_contract_fields() {
        let input = validate_delegate(
            &uuid('8'),
            " approve ",
            "2026-12-24T00:00:00Z",
            "2026-12-31T00:00:00Z",
        )
        .expect("valid input");
        assert_eq!(
            delegate_input(&uuid('1'), &input),
            json!({
                "position_id": uuid('1'),
                "to_user_id": uuid('8'),
                "authority_class": "approve",
                "starts_at": "2026-12-24T00:00:00Z",
                "ends_at": "2026-12-31T00:00:00Z",
            })
        );
        assert_eq!(revoke_input("d1"), json!({"id": "d1"}));
    }
}
