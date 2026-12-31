//! The project wall panel (#3677 BGG.24).
//!
//! Draws the project wall over the `/projects/:project_id` screen's settled reads — the project
//! read, the WBS tree, baselines, registers, the project-scoped organisation chart and RACI
//! matrix — and one `cards.spec_get` answer per WBS row carrying a card, fetched here so the
//! rollup and the done-without-proof section read the card's own DoD rows. Every read is shown
//! in its honest state — loading, denied, empty, or the server's refusal verbatim — and a
//! denied or failed read never hides the granted sections.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};

use bevy::prelude::*;
use serde_json::{Value, json};
use wasm_bindgen_futures::spawn_local;

use super::programme::delivery;
use crate::destinations::state::{self, ReadStatus};
use crate::model::project_wall::{self, SpecState, WallRow};
use crate::platform::runtime;
use crate::ui::render::focus::UiKey;
use crate::ui::render::style::{self, TextRole};
use crate::ui::tokens::Tokens;

/// Read indices of `/projects/:project_id` in `data/screens.json`: project (GET), programmes,
/// WBS, baselines, registers, project seats, project RACI.
const PROJECT: usize = 0;
pub(super) const WBS: usize = 2;
const BASELINES: usize = 3;
const REGISTERS: usize = 4;
const SEATS: usize = 5;
const RACI: usize = 6;

/// The per-card read whose DoD rows the rollup and done-without-proof state need.
const SPEC_ACTION: &str = "cards.spec_get";

/// The most rows a wall section draws; the reads stay whole in the model and on the server.
const MAX_ROWS: usize = 20;

/// What a fetched card spec belongs to: the open path, the session and the manifest size.
#[derive(Clone, PartialEq, Eq)]
struct Access {
    path: String,
    session: Option<(String, String)>,
    manifest: usize,
    /// The open screen's read-request counter: bumped by open, Refresh and a manifest change,
    /// so the per-card spec cache refreshes with the screen's own reads.
    request: u64,
}

impl Access {
    fn current() -> Self {
        Self {
            path: state::open_path().unwrap_or_default(),
            session: runtime::session_key(),
            manifest: runtime::manifest_len(),
            request: state::read_request(),
        }
    }
}

#[derive(Default)]
struct Network {
    access: Option<Access>,
    generation: u64,
    requested: BTreeSet<String>,
    specs: BTreeMap<String, SpecState>,
}

thread_local! {
    static NETWORK: RefCell<Network> = RefCell::new(Network::default());
}

fn with<R>(f: impl FnOnce(&mut Network) -> R) -> R {
    NETWORK.with(|network| f(&mut network.borrow_mut()))
}

/// Whether the per-card spec read is available: the signed-out demo store decides when nobody
/// is signed in, exactly as `screen::action_available` does, and the manifest grant otherwise.
fn spec_available() -> bool {
    if state::is_demo() {
        super::demo::read_output(SPEC_ACTION).is_some()
    } else {
        runtime::granted(SPEC_ACTION)
    }
}

/// The honest text when the per-card spec read is not available for this session.
fn spec_unavailable_text() -> &'static str {
    if state::is_demo() {
        "The signed-out demo has no work-package specs; sign in to read cards.spec_get."
    } else {
        "Not granted for this role."
    }
}

/// Resets the spec cache when the screen, the session or the manifest changed and schedules
/// one `cards.spec_get` per card not yet requested.
fn prepare(card_ids: &[String]) -> (u64, Access, Vec<String>, BTreeMap<String, SpecState>) {
    let access = Access::current();
    with(|network| {
        if network.access.as_ref() != Some(&access) {
            *network = Network {
                access: Some(access.clone()),
                generation: network.generation + 1,
                requested: BTreeSet::new(),
                specs: BTreeMap::new(),
            };
        }
        let generation = network.generation;
        let mut to_fetch = Vec::new();
        if state::is_demo() {
            // Keep the sample evidence scoped to its own card. Never fall
            // through to a platform request for missing demo records.
            let page = super::demo::read_output(SPEC_ACTION);
            let samples = page
                .as_ref()
                .and_then(|v| v.pointer("/output/items"))
                .and_then(Value::as_array);
            for card in card_ids {
                let spec = samples
                    .and_then(|rows| rows.iter().find(|row| row["card_id"] == card.as_str()))
                    .map_or_else(
                        || SpecState::Failed("No demo spec for this card.".to_owned()),
                        |row| SpecState::Loaded(row.clone()),
                    );
                network.specs.insert(card.clone(), spec);
            }
        } else if spec_available() {
            for card in card_ids {
                if network.requested.contains(card) {
                    continue;
                }
                network.requested.insert(card.clone());
                to_fetch.push(card.clone());
            }
        }
        (generation, access, to_fetch, network.specs.clone())
    })
}

/// Fetches one card's spec; a reply for a session, screen or manifest the player has left is
/// discarded, and a stored reply repaints the panel once.
fn fetch_spec(card: String, generation: u64, access: Access) {
    spawn_local(async move {
        if access.session.is_none() || runtime::session_key() != access.session {
            return;
        }
        let request_card = card.clone();
        let result =
            runtime::invoke_action(SPEC_ACTION, json!({ "card_id": request_card }), None, None)
                .await;
        let spec_state = match result {
            Ok(value) => SpecState::Loaded(value),
            Err(problem) => SpecState::Failed(problem.text()),
        };
        let stored = with(|network| {
            if network.access.as_ref() != Some(&access) || network.generation != generation {
                return false;
            }
            network.specs.insert(card, spec_state);
            true
        });
        if stored {
            state::touch();
        }
    });
}

/// Draws the project wall from the screen's settled reads.
pub(super) fn spawn(commands: &mut Commands, parent: Entity, tokens: &Tokens) {
    style::spawn_line(commands, parent, tokens, TextRole::Label, "Project wall");
    let wall = commands
        .spawn(Node {
            width: Val::Percent(100.0),
            flex_direction: FlexDirection::Column,
            row_gap: Val::Px(tokens.space[0]),
            ..default()
        })
        .id();
    commands.entity(parent).add_child(wall);

    // The project heading line is honest about what the project read answered.
    match state::read_status(PROJECT) {
        ReadStatus::Ready(value) => match project_wall::project_line(&value) {
            Some(text) => {
                line(commands, wall, tokens, "pw.project", text);
            }
            None => {
                line(
                    commands,
                    wall,
                    tokens,
                    "pw.project",
                    "The project read answered without a name or status.",
                );
            }
        },
        ReadStatus::Denied => {
            line(
                commands,
                wall,
                tokens,
                "pw.project",
                "The project read is not in this role's manifest.",
            );
        }
        ReadStatus::Failed(problem) => {
            line(
                commands,
                wall,
                tokens,
                "pw.project",
                format!("Project unavailable - {problem}"),
            );
        }
        ReadStatus::Idle | ReadStatus::Loading => {
            line(
                commands,
                wall,
                tokens,
                "pw.project",
                "Reading the project...",
            );
        }
    }

    heading(commands, wall, tokens, "Delivery timeline");
    rows_status(
        commands,
        wall,
        tokens,
        "pw.wbs",
        WBS,
        project_wall::wbs_rows,
    );
    rows_status(
        commands,
        wall,
        tokens,
        "pw.baseline",
        BASELINES,
        project_wall::baseline_rows,
    );

    section(
        commands,
        wall,
        tokens,
        "Registers",
        "pw.register",
        REGISTERS,
        project_wall::register_rows,
    );

    let evidence = delivery::section(commands, wall, tokens, "Evidence rollup");
    commands.entity(evidence).insert(UiKey::new("pw.evidence"));
    let spec_granted = spec_available();
    let wbs_status = state::read_status(WBS);
    let card_ids: Vec<String> = match &wbs_status {
        ReadStatus::Ready(value) => project_wall::spec_card_ids(value),
        _ => Vec::new(),
    };
    let specs = if !spec_granted {
        line(
            commands,
            wall,
            tokens,
            "pw.spec.denied",
            spec_unavailable_text(),
        );
        BTreeMap::new()
    } else {
        match &wbs_status {
            ReadStatus::Idle | ReadStatus::Loading => {
                line(
                    commands,
                    wall,
                    tokens,
                    "pw.spec.loading",
                    "Reading the work packages...",
                );
                BTreeMap::new()
            }
            ReadStatus::Denied => {
                line(
                    commands,
                    wall,
                    tokens,
                    "pw.spec.denied",
                    "Not granted for this role.",
                );
                BTreeMap::new()
            }
            ReadStatus::Failed(problem) => {
                line(commands, wall, tokens, "pw.spec.problem", problem.clone());
                BTreeMap::new()
            }
            ReadStatus::Ready(_) => {
                if card_ids.is_empty() {
                    line(
                        commands,
                        wall,
                        tokens,
                        "pw.spec.empty",
                        "No WBS row carries a card, so there is no work-package spec to read.",
                    );
                    BTreeMap::new()
                } else {
                    let (generation, access, to_fetch, specs) = prepare(&card_ids);
                    for card in to_fetch {
                        fetch_spec(card, generation, access.clone());
                    }
                    evidence_meter(commands, wall, tokens, &card_ids, &specs);
                    for (index, card) in card_ids.iter().enumerate() {
                        match specs.get(card) {
                            Some(spec) => {
                                let rows = project_wall::card_evidence_rows(card, spec);
                                for (row_index, row) in rows.iter().take(MAX_ROWS).enumerate() {
                                    line(
                                        commands,
                                        wall,
                                        tokens,
                                        &format!("pw.spec.{index}.{row_index}"),
                                        row.line(),
                                    );
                                }
                            }
                            None => {
                                line(
                                    commands,
                                    wall,
                                    tokens,
                                    &format!("pw.spec.{index}.loading"),
                                    format!(
                                        "Reading spec for card {}...",
                                        project_wall::short(card)
                                    ),
                                );
                            }
                        }
                    }
                    specs
                }
            }
        }
    };

    heading(commands, wall, tokens, "Done without proof");
    if !spec_granted {
        line(
            commands,
            wall,
            tokens,
            "pw.unproven.denied",
            spec_unavailable_text(),
        );
    } else {
        match &wbs_status {
            ReadStatus::Idle | ReadStatus::Loading => {
                line(
                    commands,
                    wall,
                    tokens,
                    "pw.unproven.loading",
                    "Reading the work packages...",
                );
            }
            ReadStatus::Denied => {
                line(
                    commands,
                    wall,
                    tokens,
                    "pw.unproven.denied",
                    "Not granted for this role.",
                );
            }
            ReadStatus::Failed(problem) => {
                line(
                    commands,
                    wall,
                    tokens,
                    "pw.unproven.problem",
                    problem.clone(),
                );
            }
            ReadStatus::Ready(value) => {
                let pending = card_ids.iter().any(|card| !specs.contains_key(card));
                if pending {
                    line(
                        commands,
                        wall,
                        tokens,
                        "pw.unproven.loading",
                        "Reading work-package specs...",
                    );
                } else {
                    let rows = project_wall::unproven_rows(value, &specs);
                    if rows.is_empty() {
                        line(
                            commands,
                            wall,
                            tokens,
                            "pw.unproven.empty",
                            "No work package is accepted without proof.",
                        );
                    } else {
                        for (index, row) in rows.iter().take(MAX_ROWS).enumerate() {
                            line(
                                commands,
                                wall,
                                tokens,
                                &format!("pw.unproven.{index}"),
                                row.line(),
                            );
                        }
                    }
                }
            }
        }
    }

    heading(commands, wall, tokens, "Closure");
    match state::read_status(PROJECT) {
        ReadStatus::Ready(value) => {
            let rows = project_wall::closure_rows(&value);
            if rows.is_empty() {
                line(
                    commands,
                    wall,
                    tokens,
                    "pw.closure.empty",
                    "The project read carries no status.",
                );
            } else {
                for (index, row) in rows.iter().take(MAX_ROWS).enumerate() {
                    line(
                        commands,
                        wall,
                        tokens,
                        &format!("pw.closure.{index}"),
                        row.line(),
                    );
                }
            }
        }
        ReadStatus::Denied => {
            line(
                commands,
                wall,
                tokens,
                "pw.closure.denied",
                "Not granted for this role.",
            );
        }
        ReadStatus::Failed(problem) => {
            line(commands, wall, tokens, "pw.closure.problem", problem);
        }
        ReadStatus::Idle | ReadStatus::Loading => {
            line(
                commands,
                wall,
                tokens,
                "pw.closure.loading",
                "Reading the project...",
            );
        }
    }

    heading(commands, wall, tokens, "Organisation");
    rows_status(
        commands,
        wall,
        tokens,
        "pw.seat",
        SEATS,
        project_wall::seat_rows,
    );
    rows_status(
        commands,
        wall,
        tokens,
        "pw.raci",
        RACI,
        project_wall::raci_rows,
    );
}

fn heading(commands: &mut Commands, parent: Entity, tokens: &Tokens, text: &str) {
    delivery::section(commands, parent, tokens, text);
}

fn section(
    commands: &mut Commands,
    parent: Entity,
    tokens: &Tokens,
    title: &str,
    key: &str,
    index: usize,
    parse: fn(&Value) -> Vec<WallRow>,
) {
    heading(commands, parent, tokens, title);
    rows_status(commands, parent, tokens, key, index, parse);
}

fn rows_status(
    commands: &mut Commands,
    parent: Entity,
    tokens: &Tokens,
    key: &str,
    index: usize,
    parse: fn(&Value) -> Vec<WallRow>,
) {
    match state::read_status(index) {
        ReadStatus::Idle | ReadStatus::Loading => {
            line(
                commands,
                parent,
                tokens,
                &format!("{key}.loading"),
                "Reading...",
            );
        }
        ReadStatus::Denied => {
            line(
                commands,
                parent,
                tokens,
                &format!("{key}.denied"),
                "Not granted for this role.",
            );
        }
        ReadStatus::Failed(problem) => {
            line(commands, parent, tokens, &format!("{key}.problem"), problem);
        }
        ReadStatus::Ready(value) => {
            let rows = parse(&value);
            if rows.is_empty() {
                line(commands, parent, tokens, &format!("{key}.empty"), "None.");
            } else {
                for (row_index, row) in rows.iter().take(MAX_ROWS).enumerate() {
                    line(
                        commands,
                        parent,
                        tokens,
                        &format!("{key}.{row_index}"),
                        row.line(),
                    );
                }
            }
        }
    }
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

/// Count successful reads separately from proof. Missing scenarios and
/// failed reads never turn into verified work on this summary.
fn evidence_meter(
    commands: &mut Commands,
    parent: Entity,
    t: &Tokens,
    cards: &[String],
    specs: &BTreeMap<String, SpecState>,
) {
    let (mut verified, mut scenarios, mut failed, mut empty, mut pending) = (0, 0, 0, 0, 0);
    for id in cards {
        match specs.get(id) {
            Some(SpecState::Loaded(value)) => {
                let rows = crate::model::work_package::scenario_rows(value);
                empty += usize::from(rows.is_empty());
                scenarios += rows.len();
                verified += rows
                    .iter()
                    .filter(|row| row.verified && row.evidence != "no evidence recorded")
                    .count();
            }
            Some(SpecState::Failed(_)) => failed += 1,
            None => pending += 1,
        }
    }
    line(
        commands,
        parent,
        t,
        "pw.proof.summary",
        format!("Loaded scenarios   /   {verified} of {scenarios} verified with evidence"),
    );
    delivery::meter(
        commands,
        parent,
        t,
        &[
            (verified, t.accent_secondary),
            (scenarios - verified, t.sunset),
        ],
    );
    line(
        commands,
        parent,
        t,
        "pw.proof.sources",
        format!(
            "{} linked cards   /   {empty} without scenarios   /   {failed} unavailable   /   {pending} pending",
            cards.len()
        ),
    );
}
