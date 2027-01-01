//! The Improve destination's case chain and Kata ledger (#3586 BGG.10).
//!
//! Reads `coach.list` (already fetched by the screen's first read), `kata.list` and the
//! tenant's `andon.history`, then joins one case through its inspection, remedy and linked
//! Kata into the Gets, held-out measurement, adoption and release. The Kata ledger is
//! browsable by title and status; `kata.get` loads the selected Kata's detail. A link that
//! is missing or names another record stops the chain with the reason.

use std::cell::RefCell;

use bevy::prelude::*;
use bevy::ui_widgets::Activate;
use serde_json::{Value, json};
use wasm_bindgen_futures::spawn_local;

use crate::destinations::state::{self, ReadStatus};
use crate::model::chain::{self, CaseRow, CordEvent};
use crate::platform::route::Route;
use crate::platform::runtime;
use crate::ui::render::focus::UiKey;
use crate::ui::render::style::{self, TextRole};
use crate::ui::render::widgets::button::{self, ButtonKind, ButtonSpec};
use crate::ui::tokens::Tokens;

const KATA_LIST: &str = "kata.list";
const KATA_GET: &str = "kata.get";
const ANDON_HISTORY: &str = "andon.history";
/// `coach.list` is the screen's first read in `data/screens.json`.
const COACH_READ: usize = 0;

#[derive(Clone, Debug, PartialEq, Eq)]
enum Selection {
    Case(String),
    Kata(String),
}

#[derive(Default)]
struct ImproveState {
    session: Option<(String, String)>,
    loaded: bool,
    load_generation: u64,
    detail_generation: u64,
    katas: Option<Result<Value, String>>,
    cord: Option<Result<Value, String>>,
    selection: Option<Selection>,
    detail: Option<Result<Value, String>>,
    detail_pending: bool,
    detail_for: Option<String>,
}

thread_local! {
    static IMPROVE: RefCell<ImproveState> = RefCell::new(ImproveState::default());
}

fn with<R>(f: impl FnOnce(&mut ImproveState) -> R) -> R {
    IMPROVE.with(|state| f(&mut state.borrow_mut()))
}

/// Clears the panel when a different destination opens or the screen closes.
pub(super) fn reset() {
    with(|state| {
        let generation = state.load_generation.wrapping_add(1);
        *state = ImproveState {
            load_generation: generation,
            detail_generation: state.detail_generation.wrapping_add(1),
            ..default()
        };
    });
}

async fn invoke(action: &str, input: Value) -> Result<Value, String> {
    runtime::invoke_action(action, input, None, None)
        .await
        .map_err(|problem| problem.text())
}

fn start_load(session: (String, String), generation: u64) {
    let list = runtime::granted(KATA_LIST);
    let cord = runtime::granted(ANDON_HISTORY);
    spawn_local(async move {
        let katas = if list {
            Some(invoke(KATA_LIST, json!({})).await)
        } else {
            None
        };
        // The first read may outlive the session, workspace or grant it was sent under: the
        // second request re-checks both instead of riding the old decision into a new session.
        let history = if cord
            && runtime::session_key().as_ref() == Some(&session)
            && runtime::granted(ANDON_HISTORY)
        {
            Some(invoke(ANDON_HISTORY, json!({ "scope_kind": "tenant" })).await)
        } else {
            None
        };
        let applied = with(|state| {
            if state.session.as_ref() == Some(&session) && state.load_generation == generation {
                state.katas = katas;
                state.cord = history;
                true
            } else {
                false
            }
        });
        if applied && runtime::session_key().as_ref() == Some(&session) {
            super::state::touch();
        }
    });
}

fn start_detail(session: (String, String), id: String) {
    let generation = with(|state| {
        state.detail_generation = state.detail_generation.wrapping_add(1);
        state.detail = None;
        state.detail_pending = true;
        state.detail_for = Some(id.clone());
        state.detail_generation
    });
    let granted = runtime::granted(KATA_GET);
    spawn_local(async move {
        let outcome = if granted {
            Some(invoke(KATA_GET, json!({ "id": id })).await)
        } else {
            None
        };
        let applied = with(|state| {
            if state.session.as_ref() == Some(&session) && state.detail_generation == generation {
                state.detail = outcome;
                state.detail_pending = false;
                true
            } else {
                false
            }
        });
        if applied && runtime::session_key().as_ref() == Some(&session) {
            super::state::touch();
        }
    });
}

fn select_case(session: (String, String), index: usize) {
    let (id, kata) = {
        let cases = cases_now();
        let Some(case) = cases.get(index) else {
            return;
        };
        (case.id.clone(), case.kata_id.clone())
    };
    with(|state| {
        state.selection = Some(Selection::Case(id));
        state.detail = None;
        state.detail_pending = false;
        state.detail_for = None;
    });
    if let Some(kata) = kata {
        start_detail(session, kata);
    }
    super::state::touch();
}

fn select_kata(session: (String, String), id: String) {
    with(|state| {
        state.selection = Some(Selection::Kata(id.clone()));
        state.detail = None;
        state.detail_pending = false;
        state.detail_for = None;
    });
    start_detail(session, id);
    super::state::touch();
}

/// The coach queue rows from the screen's settled `coach.list` read.
fn cases_now() -> Vec<CaseRow> {
    match state::read_status(COACH_READ) {
        ReadStatus::Ready(value) => chain::cases(&value),
        _ => Vec::new(),
    }
}

fn ledger_now() -> Vec<Value> {
    with(|state| match &state.katas {
        Some(Ok(value)) => chain::kata_records(value),
        _ => Vec::new(),
    })
}

/// Draws the case chain and the Kata ledger on the Improve screen.
pub(super) fn spawn(commands: &mut Commands, parent: Entity, tokens: &Tokens) {
    let Some(session) = runtime::session_key() else {
        line(
            commands,
            parent,
            tokens,
            "improve.signin",
            "Sign in and select a tenant to follow an Andon case.",
        );
        return;
    };
    with(|state| {
        if state.session.as_ref() != Some(&session) {
            let generation = state.load_generation.wrapping_add(1);
            *state = ImproveState {
                session: Some(session.clone()),
                load_generation: generation,
                detail_generation: state.detail_generation.wrapping_add(1),
                ..default()
            };
        }
    });
    let load = with(|state| {
        if state.loaded {
            None
        } else {
            state.loaded = true;
            state.load_generation = state.load_generation.wrapping_add(1);
            Some(state.load_generation)
        }
    });
    if let Some(generation) = load {
        start_load(session.clone(), generation);
    }

    render_cases(commands, parent, tokens, &session);
    render_ledger(commands, parent, tokens, &session);
    render_selection(commands, parent, tokens);
}

fn render_cases(
    commands: &mut Commands,
    parent: Entity,
    tokens: &Tokens,
    session: &(String, String),
) {
    line(
        commands,
        parent,
        tokens,
        "improve.cases.heading",
        "Andon and coach cases",
    );
    match state::read_status(COACH_READ) {
        ReadStatus::Denied => {
            line(
                commands,
                parent,
                tokens,
                "improve.cases.denied",
                "coach.list is not in this role's manifest; the case queue is unavailable.",
            );
        }
        ReadStatus::Failed(problem) => {
            line(
                commands,
                parent,
                tokens,
                "improve.cases.problem",
                format!("coach.list refused · {problem}"),
            );
        }
        ReadStatus::Idle | ReadStatus::Loading => {
            line(
                commands,
                parent,
                tokens,
                "improve.cases.loading",
                "Reading the coach queue…",
            );
        }
        ReadStatus::Ready(value) => {
            let cases = chain::cases(&value);
            if cases.is_empty() {
                line(
                    commands,
                    parent,
                    tokens,
                    "improve.cases.empty",
                    "No coach cases in this tenant.",
                );
                return;
            }
            for (index, case) in cases.iter().enumerate() {
                let parent = super::screen::overview::card(
                    commands,
                    parent,
                    tokens,
                    tokens.accent_secondary,
                );
                line(
                    commands,
                    parent,
                    tokens,
                    &format!("improve.case.{index}"),
                    chain::case_label(case),
                );
                let open = button::spawn_button(
                    commands,
                    parent,
                    tokens,
                    &ButtonSpec {
                        key: format!("improve.case.open.{index}"),
                        label: "Open case".into(),
                        kind: ButtonKind::Default,
                    },
                );
                let session = session.clone();
                commands.entity(open).observe(move |_: On<Activate>| {
                    select_case(session.clone(), index);
                });
            }
        }
    }
}

fn render_ledger(
    commands: &mut Commands,
    parent: Entity,
    tokens: &Tokens,
    session: &(String, String),
) {
    line(
        commands,
        parent,
        tokens,
        "improve.katas.heading",
        "Kata ledger",
    );
    if !runtime::granted(KATA_LIST) {
        line(
            commands,
            parent,
            tokens,
            "improve.katas.denied",
            "kata.list is not in this role's manifest; the ledger is unavailable.",
        );
        return;
    }
    let state = with(|state| match &state.katas {
        None => None,
        Some(Err(problem)) => Some(Err(problem.clone())),
        Some(Ok(value)) => Some(Ok(value.clone())),
    });
    match state {
        None => {
            line(
                commands,
                parent,
                tokens,
                "improve.katas.loading",
                "Reading the Kata ledger…",
            );
        }
        Some(Err(problem)) => {
            line(
                commands,
                parent,
                tokens,
                "improve.katas.problem",
                format!("kata.list refused · {problem}"),
            );
        }
        Some(Ok(value)) => {
            let rows = chain::kata_ledger(&value);
            if rows.is_empty() {
                line(
                    commands,
                    parent,
                    tokens,
                    "improve.katas.empty",
                    "The Kata ledger is empty.",
                );
                return;
            }
            for (index, row) in rows.iter().enumerate() {
                let parent = super::screen::overview::card(commands, parent, tokens, tokens.sunset);
                line(
                    commands,
                    parent,
                    tokens,
                    &format!("improve.kata.{index}"),
                    chain::ledger_label(row),
                );
                let open = button::spawn_button(
                    commands,
                    parent,
                    tokens,
                    &ButtonSpec {
                        key: format!("improve.kata.open.{index}"),
                        label: "Open kata".into(),
                        kind: ButtonKind::Default,
                    },
                );
                let session = session.clone();
                let id = row.id.clone();
                commands.entity(open).observe(move |_: On<Activate>| {
                    select_kata(session.clone(), id.clone());
                });
            }
        }
    }
}

fn render_selection(commands: &mut Commands, parent: Entity, tokens: &Tokens) {
    let selection = with(|state| state.selection.clone());
    match selection {
        None => {}
        Some(Selection::Case(id)) => render_case_chain(commands, parent, tokens, &id),
        Some(Selection::Kata(id)) => render_kata_detail(commands, parent, tokens, &id),
    }
}

fn render_case_chain(commands: &mut Commands, parent: Entity, tokens: &Tokens, id: &str) {
    let cases = cases_now();
    let Some(case) = cases.iter().find(|case| case.id == id) else {
        line(
            commands,
            parent,
            tokens,
            "improve.chain.missing",
            "The selected case is no longer in the coach queue.",
        );
        return;
    };
    line(
        commands,
        parent,
        tokens,
        "improve.chain.heading",
        "Case chain",
    );
    line(
        commands,
        parent,
        tokens,
        "improve.chain.signature",
        chain::case_label(case),
    );

    let cord_events: Vec<CordEvent> = with(|state| match &state.cord {
        Some(Ok(value)) => chain::cord_events(value),
        _ => Vec::new(),
    });
    let ledger = ledger_now();
    let (detail, pending, detail_for) = with(|state| {
        (
            state.detail.clone(),
            state.detail_pending,
            state.detail_for.clone(),
        )
    });
    let expected = case.kata_id.clone();
    let detail_ok = match (&detail, &expected) {
        (Some(Ok(value)), Some(kata)) if detail_for.as_deref() == Some(kata.as_str()) => {
            Some(value.clone())
        }
        _ => None,
    };
    match (&expected, runtime::granted(KATA_GET)) {
        (Some(_), false) => {
            line(
                commands,
                parent,
                tokens,
                "improve.chain.detail.denied",
                "kata.get is not in this role's manifest; the ledger row answers only.",
            );
        }
        (Some(kata), true) => {
            if pending && detail_for.as_deref() == Some(kata.as_str()) {
                line(
                    commands,
                    parent,
                    tokens,
                    "improve.chain.detail",
                    "Reading the linked Kata…",
                );
            } else if detail_for.as_deref() == Some(kata.as_str())
                && let Some(Err(problem)) = &detail
            {
                line(
                    commands,
                    parent,
                    tokens,
                    "improve.chain.detail",
                    format!("kata.get refused · {problem}"),
                );
            }
        }
        _ => {}
    }
    let view = chain::assemble(case, &cord_events, &ledger, detail_ok.as_ref());
    line(
        commands,
        parent,
        tokens,
        "improve.chain.inspect",
        view.inspection.clone(),
    );
    line(
        commands,
        parent,
        tokens,
        "improve.chain.remedy",
        view.remedy.clone(),
    );
    if view.kata_id.is_some() {
        line(
            commands,
            parent,
            tokens,
            "improve.chain.kata",
            format!(
                "Kata · {} · {}",
                view.kata_title.as_deref().unwrap_or("Untitled kata"),
                view.kata_status.as_deref().unwrap_or("open")
            ),
        );
    } else if view.stop.is_none() {
        line(
            commands,
            parent,
            tokens,
            "improve.chain.kata.none",
            "No Kata linked; the remedy is the mitigation.",
        );
    }
    line(
        commands,
        parent,
        tokens,
        "improve.chain.phases",
        view.phases.clone(),
    );
    line(
        commands,
        parent,
        tokens,
        "improve.chain.measurement",
        view.measurement.clone(),
    );
    line(
        commands,
        parent,
        tokens,
        "improve.chain.adoption",
        view.adoption.clone(),
    );
    line(
        commands,
        parent,
        tokens,
        "improve.chain.release",
        view.release.clone(),
    );
    if let Some(stop) = &view.stop {
        line(
            commands,
            parent,
            tokens,
            "improve.chain.stop",
            format!("Chain stopped · {stop}"),
        );
    }
    for (index, transition) in view.cord.iter().enumerate() {
        line(
            commands,
            parent,
            tokens,
            &format!("improve.chain.cord.{index}"),
            transition.clone(),
        );
    }
    for link in &view.links {
        let open = button::spawn_button(
            commands,
            parent,
            tokens,
            &ButtonSpec {
                key: link.key.clone(),
                label: link.label.clone(),
                kind: ButtonKind::Default,
            },
        );
        let route = link.route.clone();
        commands.entity(open).observe(move |_: On<Activate>| {
            navigate(route.clone());
        });
    }
}

fn render_kata_detail(commands: &mut Commands, parent: Entity, tokens: &Tokens, id: &str) {
    let ledger = ledger_now();
    let Some(record) = ledger
        .iter()
        .find(|row| row.get("id").and_then(Value::as_str) == Some(id))
    else {
        line(
            commands,
            parent,
            tokens,
            "improve.kata.missing",
            "The selected Kata is no longer in the ledger.",
        );
        return;
    };
    line(
        commands,
        parent,
        tokens,
        "improve.kata.detail.heading",
        "Kata detail",
    );
    let (detail, pending, detail_for) = with(|state| {
        (
            state.detail.clone(),
            state.detail_pending,
            state.detail_for.clone(),
        )
    });
    let matches = detail_for.as_deref() == Some(id);
    let mut view = record.clone();
    if !runtime::granted(KATA_GET) {
        line(
            commands,
            parent,
            tokens,
            "improve.kata.detail.denied",
            "kata.get is not in this role's manifest; the ledger row answers only.",
        );
    } else if pending && matches {
        line(
            commands,
            parent,
            tokens,
            "improve.kata.detail",
            "Reading the Kata…",
        );
    } else if matches {
        match &detail {
            Some(Ok(value)) => {
                if value.get("id").and_then(Value::as_str) == Some(id) {
                    view = value.clone();
                } else {
                    line(
                        commands,
                        parent,
                        tokens,
                        "improve.kata.problem",
                        "The Kata record answered a different record.",
                    );
                }
            }
            Some(Err(problem)) => {
                line(
                    commands,
                    parent,
                    tokens,
                    "improve.kata.problem",
                    format!("kata.get refused · {problem}"),
                );
            }
            None => {}
        }
    }
    let title = view
        .get("title")
        .and_then(Value::as_str)
        .unwrap_or("Untitled kata");
    let status = view.get("status").and_then(Value::as_str).unwrap_or("open");
    let signature = view
        .get("signature")
        .and_then(Value::as_str)
        .unwrap_or_default();
    line(
        commands,
        parent,
        tokens,
        "improve.kata.detail",
        format!("{title} · {status} · {signature}"),
    );
    line(
        commands,
        parent,
        tokens,
        "improve.kata.phases",
        chain::kata_phases_text(&view),
    );
    line(
        commands,
        parent,
        tokens,
        "improve.kata.measurement",
        chain::kata_measurement_text(&view),
    );
    line(
        commands,
        parent,
        tokens,
        "improve.kata.adoption",
        chain::kata_adoption_text(&view),
    );
}

fn navigate(dest: String) {
    let route = runtime::route_now();
    runtime::write_route(Route {
        level: route.level,
        room: None,
        scope: route.scope,
        dest: Some(dest),
    });
}

fn line(
    commands: &mut Commands,
    parent: Entity,
    tokens: &Tokens,
    key: &str,
    text: impl Into<String>,
) -> Entity {
    let role = if key.ends_with(".heading") {
        TextRole::Eyebrow
    } else {
        TextRole::Body
    };
    let entity = style::spawn_line(commands, parent, tokens, role, text);
    commands.entity(entity).insert(TextLayout {
        linebreak: LineBreak::WordOrCharacter,
        ..default()
    });
    commands.entity(entity).insert(UiKey::new(key));
    entity
}
