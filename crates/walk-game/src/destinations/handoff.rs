//! The work-package review handoff (#3639 BGG.14–15).
//!
//! Draws the approvals and seats sections under the work-package gallery from the screen's
//! settled `approvals.list {card_id}` and `positions.list {project scope}` reads, then lets a
//! seat holder open one seat's delegations (`positions.get`) and create or revoke a delegation
//! (`positions.delegate`, `positions.revoke_delegation`). Existing contracts only: deciding an
//! approval stays on the Approvals screen and the inbox, and the server remains the authority
//! for every delegation rule.

use std::cell::RefCell;

use bevy::prelude::*;
use bevy::text::EditableText;
use bevy::ui_widgets::Activate;
use serde_json::{Value, json};
use wasm_bindgen_futures::spawn_local;

use crate::destinations::state::{self, ReadStatus};
use crate::model::handoff::{self, DelegateInput, Delegation, Seat};
use crate::platform::runtime;
use crate::ui::render::focus::UiKey;
use crate::ui::render::style::{self, TextRole};
use crate::ui::render::widgets::button::{self, ButtonKind, ButtonSpec};
use crate::ui::render::widgets::input::{self, InputSpec};
use crate::ui::tokens::Tokens;

/// Read indices of `/projects/:project_id/wp/:card_id` in `data/screens.json`: project, runs,
/// work-package spec, derived progress, approvals, project seats.
const APPROVALS_READ: usize = 4;
const SEATS_READ: usize = 5;

const POSITIONS_GET: &str = "positions.get";
const POSITIONS_DELEGATE: &str = "positions.delegate";
const POSITIONS_REVOKE: &str = "positions.revoke_delegation";

type Session = (String, String);

#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct DelegateDraft {
    to: String,
    class: String,
    starts: String,
    ends: String,
}

#[derive(Default)]
struct HandoffState {
    session: Option<Session>,
    expanded: Option<String>,
    detail: Option<Result<Value, String>>,
    detail_for: Option<String>,
    detail_generation: u64,
    outcome: Option<String>,
    draft: Option<DelegateDraft>,
}

thread_local! {
    static HANDOFF: RefCell<HandoffState> = RefCell::new(HandoffState::default());
}

fn with<R>(f: impl FnOnce(&mut HandoffState) -> R) -> R {
    HANDOFF.with(|state| f(&mut state.borrow_mut()))
}

/// Clears the section when a different destination opens or the screen closes.
pub(super) fn reset() {
    with(|state| {
        let generation = state.detail_generation.wrapping_add(1);
        *state = HandoffState {
            detail_generation: generation,
            ..default()
        };
    });
}

async fn invoke(session: &Session, action: &str, input: Value) -> Result<Value, String> {
    if runtime::session_key().as_ref() != Some(session) {
        return Err("The active tenant or role changed.".to_string());
    }
    if !runtime::granted(action) {
        return Err("This tenant role does not grant access.".to_string());
    }
    runtime::invoke_action(action, input, None, None)
        .await
        .map_err(|problem| problem.text())
}

fn touch_if(session: &Session, changed: bool) {
    if changed && runtime::session_key().as_ref() == Some(session) {
        super::state::touch();
    }
}

fn apply_outcome(session: &Session, outcome: String) {
    let changed = with(|state| {
        if state.session.as_ref() == Some(session) {
            state.outcome = Some(outcome);
            true
        } else {
            false
        }
    });
    touch_if(session, changed);
}

fn start_detail(session: Session, seat_id: String) {
    let generation = with(|state| {
        state.detail_generation = state.detail_generation.wrapping_add(1);
        state.detail = None;
        state.detail_for = Some(seat_id.clone());
        state.detail_generation
    });
    spawn_local(async move {
        let outcome = invoke(&session, POSITIONS_GET, json!({"id": seat_id})).await;
        let changed = with(|state| {
            if state.session.as_ref() == Some(&session) && state.detail_generation == generation {
                state.detail = Some(outcome);
                true
            } else {
                false
            }
        });
        touch_if(&session, changed);
    });
    super::state::touch();
}

fn expand(session: Session, seat_id: String) {
    let changed = with(|state| {
        if state.session.as_ref() != Some(&session) {
            return false;
        }
        state.expanded = Some(seat_id.clone());
        state.detail = None;
        state.detail_for = None;
        state.outcome = None;
        state.draft = None;
        true
    });
    if changed {
        start_detail(session, seat_id);
    }
}

fn submit_delegate(session: Session, seat_id: String, draft: DelegateDraft) {
    let changed = with(|state| {
        if state.session.as_ref() == Some(&session) {
            state.draft = Some(draft.clone());
            true
        } else {
            false
        }
    });
    if !changed {
        return;
    }
    let input: DelegateInput =
        match handoff::validate_delegate(&draft.to, &draft.class, &draft.starts, &draft.ends) {
            Ok(input) => input,
            Err(problem) => {
                apply_outcome(&session, problem);
                return;
            }
        };
    spawn_local(async move {
        let result = invoke(
            &session,
            POSITIONS_DELEGATE,
            handoff::delegate_input(&seat_id, &input),
        )
        .await;
        match result {
            Ok(_) => {
                let changed = with(|state| {
                    if state.session.as_ref() == Some(&session) {
                        state.draft = None;
                        state.outcome = Some("Delegation recorded.".to_string());
                        true
                    } else {
                        false
                    }
                });
                if changed {
                    start_detail(session, seat_id);
                }
            }
            Err(problem) => apply_outcome(&session, problem),
        }
    });
}

fn submit_revoke(session: Session, seat_id: String, delegation_id: String) {
    spawn_local(async move {
        let result = invoke(
            &session,
            POSITIONS_REVOKE,
            handoff::revoke_input(&delegation_id),
        )
        .await;
        match result {
            Ok(_) => {
                let changed = with(|state| {
                    if state.session.as_ref() == Some(&session) {
                        state.outcome = Some("Delegation revoked.".to_string());
                        true
                    } else {
                        false
                    }
                });
                if changed {
                    start_detail(session, seat_id);
                }
            }
            Err(problem) => apply_outcome(&session, problem),
        }
    });
}

struct Snapshot {
    session: Session,
    principal: Option<String>,
    expanded: Option<String>,
    detail: Option<Result<Value, String>>,
    detail_for: Option<String>,
    draft: Option<DelegateDraft>,
}

/// Draws the review handoff under the work-package gallery.
pub(super) fn spawn(commands: &mut Commands, parent: Entity, tokens: &Tokens) {
    let session = runtime::session_key();
    if let Some(current) = &session {
        with(|state| {
            if state.session.as_ref() != Some(current) {
                let generation = state.detail_generation.wrapping_add(1);
                *state = HandoffState {
                    session: Some(current.clone()),
                    detail_generation: generation,
                    ..default()
                };
            }
        });
    }
    let section = commands
        .spawn(Node {
            width: Val::Percent(100.0),
            flex_direction: FlexDirection::Column,
            row_gap: Val::Px(tokens.space[1]),
            padding: UiRect::all(Val::Px(tokens.space[1])),
            ..default()
        })
        .id();
    commands
        .entity(section)
        .insert(UiKey::new("wp.handoff.heading"));
    commands.entity(parent).add_child(section);
    style::spawn_line(
        commands,
        section,
        tokens,
        TextRole::Label,
        "Review and handoff",
    );
    let (outcome, expanded, detail, detail_for, draft) = with(|state| {
        (
            state.outcome.clone(),
            state.expanded.clone(),
            state.detail.clone(),
            state.detail_for.clone(),
            state.draft.clone(),
        )
    });
    if let Some(outcome) = outcome {
        line(commands, section, tokens, "wp.handoff.outcome", outcome);
    }
    render_approvals(commands, section, tokens);
    let Some(session) = session else {
        line(
            commands,
            section,
            tokens,
            "wp.handoff.signed-out",
            "Sign in and select a tenant to see the review handoff.",
        );
        return;
    };
    let principal = runtime::with(|rt| rt.principal_id().map(str::to_owned));
    let snapshot = Snapshot {
        session,
        principal,
        expanded,
        detail,
        detail_for,
        draft,
    };
    render_seats(commands, section, tokens, &snapshot);
}

fn render_approvals(commands: &mut Commands, section: Entity, tokens: &Tokens) {
    style::spawn_line(commands, section, tokens, TextRole::Label, "Approvals");
    match state::read_status(APPROVALS_READ) {
        ReadStatus::Ready(value) => match handoff::approvals(&value) {
            Err(problem) => {
                line(commands, section, tokens, "wp.approvals.problem", problem);
            }
            Ok(rows) if rows.is_empty() => {
                line(
                    commands,
                    section,
                    tokens,
                    "wp.approvals.empty",
                    "No approvals requested for this work package.",
                );
            }
            Ok(rows) => {
                for (index, row) in rows.iter().enumerate() {
                    line(
                        commands,
                        section,
                        tokens,
                        &format!("wp.approval.{index}"),
                        handoff::approval_label(row),
                    );
                    if let Some(target) = handoff::approval_target(row) {
                        line(
                            commands,
                            section,
                            tokens,
                            &format!("wp.approval.target.{index}"),
                            format!("Target · {target}"),
                        );
                    }
                    if row.decisions.is_empty() {
                        line(
                            commands,
                            section,
                            tokens,
                            &format!("wp.approval.decisions.empty.{index}"),
                            "No decisions recorded yet.",
                        );
                        continue;
                    }
                    for (decision_index, decision) in row.decisions.iter().enumerate() {
                        line(
                            commands,
                            section,
                            tokens,
                            &format!("wp.decision.{index}.{decision_index}"),
                            handoff::decision_label(decision),
                        );
                        if let Some(note) = handoff::decision_note(decision) {
                            line(
                                commands,
                                section,
                                tokens,
                                &format!("wp.decision.note.{index}.{decision_index}"),
                                format!("Note · {note}"),
                            );
                        }
                    }
                }
            }
        },
        ReadStatus::Denied => {
            line(
                commands,
                section,
                tokens,
                "wp.approvals.denied",
                "Your role cannot read approvals.",
            );
        }
        ReadStatus::Failed(problem) => {
            line(
                commands,
                section,
                tokens,
                "wp.approvals.problem",
                format!("Approvals unavailable · {problem}"),
            );
        }
        ReadStatus::Idle | ReadStatus::Loading => {
            line(
                commands,
                section,
                tokens,
                "wp.approvals",
                "Reading approvals…",
            );
        }
    }
}

fn render_seats(commands: &mut Commands, section: Entity, tokens: &Tokens, snapshot: &Snapshot) {
    style::spawn_line(
        commands,
        section,
        tokens,
        TextRole::Label,
        "Seats and delegation",
    );
    match state::read_status(SEATS_READ) {
        ReadStatus::Ready(value) => match handoff::seats(&value) {
            Err(problem) => {
                line(commands, section, tokens, "wp.seats.problem", problem);
            }
            Ok(rows) if rows.is_empty() => {
                line(
                    commands,
                    section,
                    tokens,
                    "wp.seats.empty",
                    "No project seats.",
                );
            }
            Ok(rows) => {
                let can_read_delegations = runtime::granted(POSITIONS_GET);
                for (index, seat) in rows.iter().enumerate() {
                    line(
                        commands,
                        section,
                        tokens,
                        &format!("wp.seat.{index}"),
                        handoff::seat_label(seat),
                    );
                    if can_read_delegations {
                        let open = button::spawn_button(
                            commands,
                            section,
                            tokens,
                            &ButtonSpec {
                                key: format!("wp.seat.open.{index}"),
                                label: "Delegations".into(),
                                kind: ButtonKind::Default,
                            },
                        );
                        let session = snapshot.session.clone();
                        let seat_id = seat.id.clone();
                        commands.entity(open).observe(move |_: On<Activate>| {
                            expand(session.clone(), seat_id.clone())
                        });
                    }
                }
                if !can_read_delegations {
                    line(
                        commands,
                        section,
                        tokens,
                        "wp.delegation.denied",
                        "Your role cannot read seat delegations.",
                    );
                }
                if let Some(expanded) = &snapshot.expanded
                    && snapshot.detail_for.as_deref() == Some(expanded.as_str())
                {
                    render_seat_detail(commands, section, tokens, snapshot, expanded);
                }
            }
        },
        ReadStatus::Denied => {
            line(
                commands,
                section,
                tokens,
                "wp.seats.denied",
                "Your role cannot read project seats.",
            );
        }
        ReadStatus::Failed(problem) => {
            line(
                commands,
                section,
                tokens,
                "wp.seats.problem",
                format!("Seats unavailable · {problem}"),
            );
        }
        ReadStatus::Idle | ReadStatus::Loading => {
            line(
                commands,
                section,
                tokens,
                "wp.seats",
                "Reading project seats…",
            );
        }
    }
}

fn render_seat_detail(
    commands: &mut Commands,
    section: Entity,
    tokens: &Tokens,
    snapshot: &Snapshot,
    seat_id: &str,
) {
    let Some(detail) = &snapshot.detail else {
        line(
            commands,
            section,
            tokens,
            "wp.seat.detail",
            "Reading the seat delegations…",
        );
        return;
    };
    let detail = match detail {
        Ok(value) => match handoff::position_detail(value) {
            Ok(detail) => detail,
            Err(problem) => {
                line(commands, section, tokens, "wp.seat.detail", problem);
                return;
            }
        },
        Err(problem) => {
            line(
                commands,
                section,
                tokens,
                "wp.seat.detail",
                format!("Delegations unavailable · {problem}"),
            );
            return;
        }
    };
    line(
        commands,
        section,
        tokens,
        "wp.seat.detail",
        format!("Delegations for {}", detail.seat.title),
    );
    render_delegations(
        commands,
        section,
        tokens,
        snapshot,
        seat_id,
        &detail.delegations,
    );
    render_delegate_form(commands, section, tokens, snapshot, seat_id, &detail.seat);
}

fn render_delegations(
    commands: &mut Commands,
    section: Entity,
    tokens: &Tokens,
    snapshot: &Snapshot,
    seat_id: &str,
    delegations: &[Delegation],
) {
    if delegations.is_empty() {
        line(
            commands,
            section,
            tokens,
            "wp.delegations.empty",
            "No delegations recorded for this seat.",
        );
        return;
    }
    let principal = snapshot.principal.as_deref();
    let can_revoke_granted = runtime::granted(POSITIONS_REVOKE);
    for (index, delegation) in delegations.iter().enumerate() {
        line(
            commands,
            section,
            tokens,
            &format!("wp.delegation.{index}"),
            handoff::delegation_label(delegation),
        );
        if !handoff::can_revoke(delegation, principal) {
            continue;
        }
        if can_revoke_granted {
            let revoke = button::spawn_button(
                commands,
                section,
                tokens,
                &ButtonSpec {
                    key: format!("wp.delegation.revoke.{index}"),
                    label: "Revoke delegation".into(),
                    kind: ButtonKind::Default,
                },
            );
            let session = snapshot.session.clone();
            let seat_id = seat_id.to_string();
            let delegation_id = delegation.id.clone();
            commands.entity(revoke).observe(move |_: On<Activate>| {
                submit_revoke(session.clone(), seat_id.clone(), delegation_id.clone());
            });
        } else {
            line(
                commands,
                section,
                tokens,
                &format!("wp.revoke.denied.{index}"),
                "Your role cannot revoke delegations.",
            );
        }
    }
}

fn render_delegate_form(
    commands: &mut Commands,
    section: Entity,
    tokens: &Tokens,
    snapshot: &Snapshot,
    seat_id: &str,
    seat: &Seat,
) {
    if !handoff::is_holder(seat, snapshot.principal.as_deref()) {
        if runtime::granted(POSITIONS_DELEGATE) {
            line(
                commands,
                section,
                tokens,
                "wp.delegate.not_holder",
                "Only the seat's holder may delegate its authority.",
            );
        }
        return;
    }
    if !runtime::granted(POSITIONS_DELEGATE) {
        line(
            commands,
            section,
            tokens,
            "wp.delegate.denied",
            "Your role cannot delegate seat authority.",
        );
        return;
    }
    let draft = snapshot.draft.clone().unwrap_or_default();
    let (_, to) = input::spawn_input(
        commands,
        section,
        tokens,
        &InputSpec {
            key: "wp.delegate.to".into(),
            label: "Delegate user id".into(),
            hint: "The user who receives the seat's authority (UUID)".into(),
            initial: draft.to,
            multiline: false,
        },
    );
    let (_, class) = input::spawn_input(
        commands,
        section,
        tokens,
        &InputSpec {
            key: "wp.delegate.class".into(),
            label: "Authority class".into(),
            hint: String::new(),
            initial: draft.class,
            multiline: false,
        },
    );
    let (_, starts) = input::spawn_input(
        commands,
        section,
        tokens,
        &InputSpec {
            key: "wp.delegate.starts".into(),
            label: "Starts at".into(),
            hint: "RFC 3339, e.g. 2026-12-24T00:00:00Z".into(),
            initial: draft.starts,
            multiline: false,
        },
    );
    let (_, ends) = input::spawn_input(
        commands,
        section,
        tokens,
        &InputSpec {
            key: "wp.delegate.ends".into(),
            label: "Ends at".into(),
            hint: "RFC 3339, after the start".into(),
            initial: draft.ends,
            multiline: false,
        },
    );
    let send = button::spawn_button(
        commands,
        section,
        tokens,
        &ButtonSpec {
            key: "wp.delegate.send".into(),
            label: "Delegate".into(),
            kind: ButtonKind::Primary,
        },
    );
    let session = snapshot.session.clone();
    let seat_id = seat_id.to_string();
    commands
        .entity(send)
        .observe(move |_: On<Activate>, edits: Query<&EditableText>| {
            let read = |entity| {
                edits
                    .get(entity)
                    .map(|field| field.value().to_string())
                    .unwrap_or_default()
            };
            submit_delegate(
                session.clone(),
                seat_id.clone(),
                DelegateDraft {
                    to: read(to),
                    class: read(class),
                    starts: read(starts),
                    ends: read(ends),
                },
            );
        });
}

fn line(
    commands: &mut Commands,
    parent: Entity,
    tokens: &Tokens,
    key: &str,
    text: impl Into<String>,
) -> Entity {
    let entity = style::spawn_line(commands, parent, tokens, TextRole::Body, text);
    commands.entity(entity).insert(UiKey::new(key));
    entity
}
