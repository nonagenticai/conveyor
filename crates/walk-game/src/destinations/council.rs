//! The Council view (#3675 BGG.25).
//!
//! Draws the Council panel on the Meetings screen and the meeting room: the current meeting's
//! agenda, attendance seats, recorded positions, governance decision records, ladder decisions
//! and published minutes, with links to the meeting's card and the decision records. The
//! signed-in principal's seat is read from the server's attendance row, never guessed, and the
//! chair-only controls (minutes publication and close) are shown only when that seat is
//! `chair` and the manifest grants the action. Every section renders loading, denied, empty or
//! the server's refusal verbatim.

use std::cell::RefCell;
use std::collections::BTreeMap;

use bevy::prelude::*;
use bevy::ui_widgets::Activate;
use serde_json::{Value, json};
use wasm_bindgen_futures::spawn_local;

use crate::destinations::meetings::panel::briefing;
use crate::destinations::state::{self, ReadStatus};
use crate::model::council::{self, CouncilRow};
use crate::platform::runtime;
use crate::ui::render::focus::UiKey;
use crate::ui::render::style::{self, TextRole};
use crate::ui::render::widgets::button::{self, ButtonKind, ButtonSpec};
use crate::ui::render::widgets::form::{self, FormSpec, Forms};
use crate::ui::schema::FieldSpec;
use crate::ui::tokens::Tokens;

/// The minutes publication form key (`dest.council.minutes`).
pub(super) const MINUTES_FORM: &str = "dest.council.minutes";

/// Read indices of `/meetings` in `data/screens.json`: forum policies, meetings, decision
/// records, ladder decisions, minutes.
const LIST: usize = 1;
const DECISIONS: usize = 2;
const LADDER: usize = 3;
const MINUTES: usize = 4;

/// Read index of `/meetings/:id`: `meetings.get`.
const MEETING: usize = 0;

/// Limit the inline charts separately from the paged lists.
const MAX_ROWS: usize = 20;

/// One council read's load state out of the screen reads (denied, failed, ready).
#[derive(Clone, Debug, Default, PartialEq)]
enum Load {
    #[default]
    Idle,
    Loading,
    Denied,
    Ready(Value),
    Failed(String),
}

/// One auxiliary read the meeting room fetches under a granted action.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Aux {
    Decisions,
    Ladder,
    Minutes,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Context {
    path: String,
    session: Option<(String, String)>,
    manifest: usize,
    open_generation: Option<u64>,
}

#[derive(Clone, Debug, Default)]
struct CouncilState {
    context: Option<Context>,
    decisions: Load,
    decisions_gen: u64,
    ladder: Load,
    ladder_gen: u64,
    minutes: Load,
    minutes_gen: u64,
    pending: bool,
    outcome: Option<String>,
    minutes_open: bool,
}

impl CouncilState {
    fn load(&self, aux: Aux) -> &Load {
        match aux {
            Aux::Decisions => &self.decisions,
            Aux::Ladder => &self.ladder,
            Aux::Minutes => &self.minutes,
        }
    }

    fn set_load(&mut self, aux: Aux, load: Load) {
        match aux {
            Aux::Decisions => self.decisions = load,
            Aux::Ladder => self.ladder = load,
            Aux::Minutes => self.minutes = load,
        }
    }

    /// Starts a new request for one auxiliary read and returns its generation.
    fn bump(&mut self, aux: Aux) -> u64 {
        let slot = match aux {
            Aux::Decisions => &mut self.decisions_gen,
            Aux::Ladder => &mut self.ladder_gen,
            Aux::Minutes => &mut self.minutes_gen,
        };
        *slot += 1;
        *slot
    }

    /// The generation of the latest request started for one auxiliary read.
    fn request(&self, aux: Aux) -> u64 {
        match aux {
            Aux::Decisions => self.decisions_gen,
            Aux::Ladder => self.ladder_gen,
            Aux::Minutes => self.minutes_gen,
        }
    }

    fn reset_aux(&mut self) {
        self.decisions = Load::Idle;
        self.ladder = Load::Idle;
        self.minutes = Load::Idle;
    }
}

thread_local! {
    static STATE: RefCell<CouncilState> = RefCell::new(CouncilState::default());
}

fn with_state<R>(f: impl FnOnce(&mut CouncilState) -> R) -> R {
    STATE.with(|state| f(&mut state.borrow_mut()))
}

/// Clears the Council state when the destination opens or closes.
pub(super) fn reset() {
    with_state(|state| *state = CouncilState::default());
}

/// The meeting id of the open room (`/meetings/:id`), when one is open.
fn current_meeting_id() -> Option<String> {
    council::meeting_id(state::open_path().as_deref())
}

/// Whether the server's meeting detail names the signed-in principal as the recorded chair.
fn chair_seat_recorded() -> bool {
    let ReadStatus::Ready(detail) = state::read_status(MEETING) else {
        return false;
    };
    let attendance: &[Value] = detail
        .get("attendance")
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or_default();
    let principal = runtime::with(|rt| rt.principal_id().map(str::to_owned));
    council::recorded_chair(attendance, principal.as_deref())
}

/// Loads the meeting room's decision, ladder and minutes reads, and resets the state when the
/// open route, session, manifest or screen instance changes.
pub(super) fn sync() {
    let path = state::open_path();
    let session = runtime::session_key();
    let manifest = runtime::manifest_len();
    let open_generation = state::with(|state| state.open.as_ref().map(|open| open.generation));
    let demo = state::is_demo();
    let mut starts: Vec<(&'static str, Aux, Value, u64)> = Vec::new();
    let mut changed = false;
    let active = with_state(|state| {
        let same = state.context.as_ref().is_some_and(|context| {
            Some(context.path.as_str()) == path.as_deref()
                && context.session == session
                && context.manifest == manifest
                && context.open_generation == open_generation
        });
        if !same {
            *state = CouncilState::default();
            if let Some(path) = path.clone() {
                state.context = Some(Context {
                    path,
                    session: session.clone(),
                    manifest,
                    open_generation,
                });
            }
        }
        let Some(context) = state.context.as_ref() else {
            return false;
        };
        if council::meeting_id(Some(context.path.as_str())).is_none() {
            return false;
        }
        // The auxiliary reads never depend on the meeting detail: each is fetched under its
        // own grant (or the demo model), so a denied or refused detail still leaves the
        // granted sections to render honestly.
        for (aux, action, input) in [
            (Aux::Decisions, "decisions.list", json!({"limit": 50})),
            (Aux::Ladder, "ladder.list", json!({"limit": 50})),
            (
                Aux::Minutes,
                "governed_assets.list",
                json!({"kind": "minutes", "limit": 50}),
            ),
        ] {
            if *state.load(aux) != Load::Idle {
                continue;
            }
            changed = true;
            if demo {
                // The demo store answers the reads it models and names its own missing data,
                // exactly as the screen's reads do - never a false "not granted".
                match super::demo::read_output(action) {
                    Some(value) => {
                        let output = value.get("output").cloned().unwrap_or(value);
                        state.set_load(aux, Load::Ready(output));
                    }
                    None => state.set_load(
                        aux,
                        Load::Failed(format!("the demo has no rows for {action}")),
                    ),
                }
            } else if runtime::granted(action) {
                let generation = state.bump(aux);
                state.set_load(aux, Load::Loading);
                starts.push((action, aux, input, generation));
            } else {
                state.set_load(aux, Load::Denied);
            }
        }
        true
    });
    if changed {
        state::touch();
    }
    if !active {
        return;
    }
    let Some(context) = with_state(|state| state.context.clone()) else {
        return;
    };
    for (action, aux, input, generation) in starts {
        let context = context.clone();
        spawn_local(async move {
            let result = runtime::invoke_action(action, input, None, None).await;
            let current = with_state(|state| {
                if state.context.as_ref() != Some(&context) || state.request(aux) != generation {
                    return false;
                }
                state.set_load(
                    aux,
                    match result {
                        Ok(value) => Load::Ready(value),
                        Err(problem) => Load::Failed(problem.text()),
                    },
                );
                true
            });
            if current {
                state::touch();
            }
        });
    }
}

/// Consumes the minutes publication form (`meetings.minutes_publish`).
pub(super) fn submit(forms: &mut Forms) {
    let Some(object) = forms.take_submitted(MINUTES_FORM) else {
        return;
    };
    let Some(meeting) = current_meeting_id() else {
        return;
    };
    let approval = object
        .get("approval_id")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .trim()
        .to_string();
    let title = object
        .get("title")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .trim()
        .to_string();
    if approval.is_empty() || title.is_empty() {
        with_state(|state| {
            state.minutes_open = true;
            state.outcome =
                Some("The minutes need the chair's approval id and a title.".to_string());
        });
        state::touch();
        return;
    }
    if !runtime::granted("meetings.minutes_publish") || !chair_seat_recorded() {
        return;
    }
    let pending = with_state(|state| {
        if state.pending {
            return true;
        }
        state.pending = true;
        state.outcome = None;
        state.minutes_open = false;
        false
    });
    if pending {
        return;
    }
    state::touch();
    let path = format!("/meetings/{meeting}");
    spawn_local(async move {
        let input = json!({"meeting_id": meeting, "approval_id": approval, "title": title});
        let result = runtime::invoke_action("meetings.minutes_publish", input, None, None).await;
        if state::open_path().as_deref() != Some(path.as_str()) {
            return;
        }
        match result {
            Ok(_) => {
                with_state(|state| {
                    state.pending = false;
                    state.outcome = Some("Minutes published.".to_string());
                    state.reset_aux();
                });
                state::refetch();
            }
            Err(problem) => with_state(|state| {
                state.pending = false;
                state.outcome = Some(problem.text());
            }),
        }
        state::touch();
    });
}

fn open_minutes() {
    with_state(|state| {
        if state.pending {
            return;
        }
        state.minutes_open = true;
        state.outcome = None;
    });
    state::touch();
}

/// `meetings.close`: the chair's close control on a live meeting.
fn close_meeting() {
    let Some(meeting) = current_meeting_id() else {
        return;
    };
    if !runtime::granted("meetings.close") || !chair_seat_recorded() {
        return;
    }
    let pending = with_state(|state| {
        if state.pending {
            return true;
        }
        state.pending = true;
        state.outcome = None;
        state.minutes_open = false;
        false
    });
    if pending {
        return;
    }
    state::touch();
    let path = format!("/meetings/{meeting}");
    spawn_local(async move {
        let input = json!({"meeting_id": meeting});
        let result = runtime::invoke_action("meetings.close", input, None, None).await;
        if state::open_path().as_deref() != Some(path.as_str()) {
            return;
        }
        match result {
            Ok(_) => {
                with_state(|state| {
                    state.pending = false;
                    state.outcome = Some("Meeting closed.".to_string());
                    state.reset_aux();
                });
                state::refetch();
            }
            Err(problem) => with_state(|state| {
                state.pending = false;
                state.outcome = Some(problem.text());
            }),
        }
        state::touch();
    });
}

fn navigate(path: &str) {
    let mut route = runtime::route_now();
    route.dest = Some(path.to_string());
    runtime::write_route(route);
}

fn heading(commands: &mut Commands, parent: Entity, tokens: &Tokens, text: &str) {
    let title = style::spawn_line(commands, parent, tokens, TextRole::Subtitle, text);
    commands
        .entity(title)
        .insert((
            UiKey::new(format!(
                "council.section.{}",
                text.to_ascii_lowercase().replace(' ', "-")
            )),
            TextColor(style::color(tokens.accent_secondary)),
        ))
        .entry::<Node>()
        .and_modify(|mut n| n.margin.top = px(10.));
}

fn line(
    commands: &mut Commands,
    parent: Entity,
    tokens: &Tokens,
    key: &str,
    text: impl Into<String>,
) -> Entity {
    let entity = style::spawn_line(commands, parent, tokens, TextRole::Body, text);
    commands.entity(entity).insert((
        UiKey::new(key),
        TextLayout {
            linebreak: LineBreak::WordOrCharacter,
            ..default()
        },
    ));
    entity
}

fn column(commands: &mut Commands, parent: Entity, tokens: &Tokens) -> Entity {
    let title = style::spawn_line(commands, parent, tokens, TextRole::Title, "Council");
    commands
        .entity(title)
        .insert((UiKey::new("council.heading"), crate::look::DisplayFont));
    let wall = briefing::panel(commands, parent, tokens, tokens.accent_secondary);
    let links = briefing::row(commands, wall, tokens);
    for (key, title) in [
        ("decision-records", "Decisions"),
        ("ladder-decisions", "Ladder"),
        ("minutes", "Minutes"),
    ] {
        briefing::jump(
            commands,
            links,
            tokens,
            format!("council.jump.{key}"),
            title,
            format!("council.section.{key}"),
        );
    }
    wall
}

fn row_node(commands: &mut Commands, parent: Entity, tokens: &Tokens) -> Entity {
    let id = commands
        .spawn(Node {
            column_gap: Val::Px(tokens.space[1]),
            flex_wrap: FlexWrap::Wrap,
            ..default()
        })
        .id();
    commands.entity(parent).add_child(id);
    id
}

fn draw_rows(
    commands: &mut Commands,
    parent: Entity,
    tokens: &Tokens,
    key: &str,
    rows: &[CouncilRow],
    empty: &str,
) {
    if rows.is_empty() {
        line(commands, parent, tokens, &format!("{key}.empty"), empty);
        return;
    }
    briefing::records(
        commands,
        parent,
        tokens,
        key,
        rows.iter().map(CouncilRow::line).collect(),
    );
}

fn all_ladder(page: &Value) -> Vec<CouncilRow> {
    council::ladder_rows(page, None)
}

fn all_minutes(page: &Value) -> Vec<CouncilRow> {
    council::minute_rows(page, None)
}

/// Draws one read owned by the screen catalog (loading, denied, verbatim refusal, empty, rows).
fn read_rows(
    commands: &mut Commands,
    parent: Entity,
    tokens: &Tokens,
    key: &str,
    index: usize,
    empty: &str,
    parse: fn(&Value) -> Vec<CouncilRow>,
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
            draw_rows(commands, parent, tokens, key, &rows, empty);
        }
    }
}

/// Draws one auxiliary read the room fetched itself.
fn load_rows(
    commands: &mut Commands,
    parent: Entity,
    tokens: &Tokens,
    key: &str,
    load: &Load,
    empty: &str,
    parse: impl FnOnce(&Value) -> Vec<CouncilRow>,
) {
    load_rows_idle(
        commands,
        parent,
        tokens,
        key,
        load,
        empty,
        "Reading...",
        parse,
    );
}

/// The same, with the line an idle read shows when the meeting detail it waits on is not
/// available to scope it.
#[allow(clippy::too_many_arguments)]
fn load_rows_idle(
    commands: &mut Commands,
    parent: Entity,
    tokens: &Tokens,
    key: &str,
    load: &Load,
    empty: &str,
    when_idle: &str,
    parse: impl FnOnce(&Value) -> Vec<CouncilRow>,
) {
    match load {
        Load::Idle => {
            line(
                commands,
                parent,
                tokens,
                &format!("{key}.loading"),
                when_idle,
            );
        }
        Load::Loading => {
            line(
                commands,
                parent,
                tokens,
                &format!("{key}.loading"),
                "Reading...",
            );
        }
        Load::Denied => {
            line(
                commands,
                parent,
                tokens,
                &format!("{key}.denied"),
                "Not granted for this role.",
            );
        }
        Load::Failed(problem) => {
            line(
                commands,
                parent,
                tokens,
                &format!("{key}.problem"),
                problem.clone(),
            );
        }
        Load::Ready(value) => {
            let rows = parse(value);
            draw_rows(commands, parent, tokens, key, &rows, empty);
        }
    }
}

/// Draws the Council overview on `/meetings`: the current council and the tenant's decision
/// records, ladder decisions and published minutes from the screen's settled reads.
pub(super) fn spawn_overview(commands: &mut Commands, parent: Entity, tokens: &Tokens) {
    let wall = column(commands, parent, tokens);
    heading(commands, wall, tokens, "Current council");
    match state::read_status(LIST) {
        ReadStatus::Idle | ReadStatus::Loading => {
            line(
                commands,
                wall,
                tokens,
                "council.current.loading",
                "Reading the council...",
            );
        }
        ReadStatus::Denied => {
            line(
                commands,
                wall,
                tokens,
                "council.current.denied",
                "Not granted for this role.",
            );
        }
        ReadStatus::Failed(problem) => {
            line(commands, wall, tokens, "council.current.problem", problem);
        }
        ReadStatus::Ready(value) => match council::current_meeting(&value) {
            Some((id, name, status)) => {
                line(
                    commands,
                    wall,
                    tokens,
                    "council.current",
                    format!("Current council - {name} - {status}"),
                );
                let open = button::spawn_button(
                    commands,
                    wall,
                    tokens,
                    &ButtonSpec {
                        key: "council.open".to_string(),
                        label: "Open the Council view".to_string(),
                        kind: ButtonKind::Primary,
                    },
                );
                let path = format!("/meetings/{id}");
                commands.entity(open).observe(move |_: On<Activate>| {
                    navigate(&path);
                });
            }
            None => {
                line(
                    commands,
                    wall,
                    tokens,
                    "council.current.empty",
                    "No meeting is on the council's calendar.",
                );
            }
        },
    }
    heading(commands, wall, tokens, "Decision records");
    read_rows(
        commands,
        wall,
        tokens,
        "council.decision",
        DECISIONS,
        "No decision records.",
        council::decision_rows,
    );
    heading(commands, wall, tokens, "Ladder decisions");
    read_rows(
        commands,
        wall,
        tokens,
        "council.ladder",
        LADDER,
        "No ladder decisions.",
        all_ladder,
    );
    heading(commands, wall, tokens, "Minutes");
    read_rows(
        commands,
        wall,
        tokens,
        "council.minute",
        MINUTES,
        "No minutes are published.",
        all_minutes,
    );
}

/// Keep the stance totals scoped to one item. A recorded position is not
/// a decision, and no majority, quorum or meeting result is inferred here.
fn stance_breakdown(commands: &mut Commands, parent: Entity, tokens: &Tokens, detail: &Value) {
    let (Some(agenda), Some(positions)) = (
        detail.get("agenda").and_then(Value::as_array),
        detail.get("positions").and_then(Value::as_array),
    ) else {
        return;
    };
    let mut by_item = BTreeMap::<&str, BTreeMap<&str, usize>>::new();
    for position in positions {
        let (Some(id), Some(stance)) = (
            position.get("agenda_item_id").and_then(Value::as_str),
            position.get("stance").and_then(Value::as_str),
        ) else {
            continue;
        };
        if !id.is_empty() && !stance.trim().is_empty() {
            *by_item.entry(id).or_default().entry(stance).or_default() += 1;
        }
    }
    if by_item.is_empty() {
        return;
    }
    let chart = briefing::row(commands, parent, tokens);
    for item in agenda.iter().take(MAX_ROWS) {
        let Some(id) = item.get("id").and_then(Value::as_str) else {
            continue;
        };
        let Some(tally) = by_item.remove(id) else {
            continue;
        };
        let sequence = item
            .get("sequence")
            .and_then(Value::as_u64)
            .map(|n| n.to_string())
            .unwrap_or_else(|| council::short(id));
        let mut labels = vec![format!("Item {sequence}")];
        let mut parts = Vec::new();
        for (stance, n) in tally {
            let tint = match stance {
                "approve" => tokens.success,
                "approve_with_conditions" => tokens.sunset,
                "reject" => tokens.danger,
                "request_evidence" => tokens.accent_secondary,
                _ => tokens.muted,
            };
            labels.push(format!("{}  {n}", stance.replace('_', " ")));
            parts.push((n, tint));
        }
        briefing::meter(
            commands,
            chart,
            tokens,
            &format!("council.stances.{id}"),
            labels.join(" · "),
            &parts,
        );
    }
}

/// Draws the scoped Council view on `/meetings/:id`: the current meeting's agenda, seats,
/// positions, decisions, minutes, record links and the chair controls.
pub(super) fn spawn_meeting(
    commands: &mut Commands,
    parent: Entity,
    tokens: &Tokens,
    forms: &mut Forms,
) {
    let wall = column(commands, parent, tokens);
    let detail = match state::read_status(MEETING) {
        ReadStatus::Idle | ReadStatus::Loading => {
            line(
                commands,
                wall,
                tokens,
                "council.meeting.loading",
                "Reading the council...",
            );
            None
        }
        ReadStatus::Denied => {
            line(
                commands,
                wall,
                tokens,
                "council.meeting.denied",
                "Not granted for this role.",
            );
            None
        }
        ReadStatus::Failed(problem) => {
            line(commands, wall, tokens, "council.meeting.problem", problem);
            None
        }
        ReadStatus::Ready(value) => {
            match council::meeting_line(&value) {
                Some(text) => {
                    line(commands, wall, tokens, "council.meeting", text);
                }
                None => {
                    line(
                        commands,
                        wall,
                        tokens,
                        "council.meeting.problem",
                        "The meeting response was incomplete.",
                    );
                }
            }
            if let Some(rule) = council::rule_line(&value) {
                line(commands, wall, tokens, "council.rule", rule);
            }
            Some(value)
        }
    };
    let meeting_id = current_meeting_id();
    let Some(detail) = detail else {
        let (decisions, ladder, minutes) = with_state(|state| {
            (
                state.decisions.clone(),
                state.ladder.clone(),
                state.minutes.clone(),
            )
        });
        let waiting = "Waiting for the meeting detail.";
        heading(commands, wall, tokens, "Decision records");
        load_rows_idle(
            commands,
            wall,
            tokens,
            "council.decision",
            &decisions,
            "No decision records.",
            waiting,
            council::decision_rows,
        );
        heading(commands, wall, tokens, "Ladder decisions");
        load_rows_idle(
            commands,
            wall,
            tokens,
            "council.ladder",
            &ladder,
            "No ladder decisions.",
            waiting,
            all_ladder,
        );
        heading(commands, wall, tokens, "Minutes");
        let scope = meeting_id.clone();
        load_rows_idle(
            commands,
            wall,
            tokens,
            "council.minute",
            &minutes,
            "No minutes are published for this meeting.",
            waiting,
            move |value| council::minute_rows(value, scope.as_deref()),
        );
        return;
    };

    let seating = detail
        .get("attendance")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let principal = runtime::with(|rt| rt.principal_id().map(str::to_owned));
    let own = council::own_seat(&seating, principal.as_deref()).cloned();
    let own_seat = own
        .as_ref()
        .and_then(|row| row.get("seat"))
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|seat| !seat.is_empty())
        .map(str::to_owned);
    match &own {
        Some(row) => {
            line(
                commands,
                wall,
                tokens,
                "council.your_seat",
                council::seat_line(row),
            );
        }
        None => {
            line(
                commands,
                wall,
                tokens,
                "council.your_seat",
                "You do not have a seat in this council.",
            );
        }
    }
    line(
        commands,
        wall,
        tokens,
        "council.your_role",
        council::role_line(own_seat.as_deref()),
    );

    let chair_visible = council::is_chair(own_seat.as_deref())
        && (runtime::granted("meetings.close") || runtime::granted("meetings.minutes_publish"));
    let sections = briefing::row(commands, wall, tokens);
    for (anchor, label) in [
        ("agenda", "Agenda"),
        ("seats", "Seats"),
        ("recorded-positions", "Positions"),
        ("records", "Card and decisions"),
        ("chair-controls", "Chair controls"),
    ] {
        if anchor == "chair-controls" && !chair_visible {
            continue;
        }
        briefing::jump(
            commands,
            sections,
            tokens,
            format!("council.jump.{anchor}"),
            label,
            format!("council.section.{anchor}"),
        );
    }

    heading(commands, wall, tokens, "Agenda");
    let agenda = council::agenda_rows(&detail);
    draw_rows(
        commands,
        wall,
        tokens,
        "council.agenda",
        &agenda,
        "No agenda items.",
    );
    heading(commands, wall, tokens, "Seats");
    let seats = council::seat_rows(&detail);
    draw_rows(
        commands,
        wall,
        tokens,
        "council.seats",
        &seats,
        "No attendance is recorded.",
    );
    heading(commands, wall, tokens, "Recorded positions");
    stance_breakdown(commands, wall, tokens, &detail);
    let positions = council::position_rows(&detail);
    draw_rows(
        commands,
        wall,
        tokens,
        "council.positions",
        &positions,
        "No positions are recorded.",
    );

    let card_id = detail
        .get("meeting")
        .and_then(|meeting| meeting.get("card_id"))
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|id| !id.is_empty())
        .map(str::to_owned);
    let (decisions, ladder, minutes, pending, outcome, minutes_open) = with_state(|state| {
        (
            state.decisions.clone(),
            state.ladder.clone(),
            state.minutes.clone(),
            state.pending,
            state.outcome.clone(),
            state.minutes_open,
        )
    });
    heading(commands, wall, tokens, "Decision records");
    load_rows(
        commands,
        wall,
        tokens,
        "council.decision",
        &decisions,
        "No decision records.",
        council::decision_rows,
    );
    heading(commands, wall, tokens, "Ladder decisions");
    let scope_card = card_id.clone();
    load_rows(
        commands,
        wall,
        tokens,
        "council.ladder",
        &ladder,
        "No ladder decisions on this meeting's card.",
        move |value| council::ladder_rows(value, scope_card.as_deref()),
    );
    heading(commands, wall, tokens, "Minutes");
    let scope_meeting = meeting_id.clone().unwrap_or_default();
    load_rows(
        commands,
        wall,
        tokens,
        "council.minute",
        &minutes,
        "No minutes are published for this meeting.",
        move |value| council::minute_rows(value, Some(scope_meeting.as_str())),
    );

    heading(commands, wall, tokens, "Records");
    let links = row_node(commands, wall, tokens);
    if let Some(card_id) = &card_id
        && let Some(path) = council::card_route(card_id)
    {
        let open = button::spawn_button(
            commands,
            links,
            tokens,
            &ButtonSpec {
                key: "council.card".to_string(),
                label: format!("Card record - {}", council::short(card_id)),
                kind: ButtonKind::Default,
            },
        );
        commands.entity(open).observe(move |_: On<Activate>| {
            navigate(&path);
        });
    }
    let decisions_link = button::spawn_button(
        commands,
        links,
        tokens,
        &ButtonSpec {
            key: "council.decisions".to_string(),
            label: "Decision records".to_string(),
            kind: ButtonKind::Default,
        },
    );
    commands.entity(decisions_link).observe(|_: On<Activate>| {
        navigate("/decisions");
    });

    chair(
        commands,
        wall,
        tokens,
        forms,
        &detail,
        own_seat.as_deref(),
        pending,
        outcome.as_deref(),
        minutes_open,
    );
}

#[allow(clippy::too_many_arguments)]
fn chair(
    commands: &mut Commands,
    parent: Entity,
    tokens: &Tokens,
    forms: &mut Forms,
    detail: &Value,
    seat: Option<&str>,
    pending: bool,
    outcome: Option<&str>,
    minutes_open: bool,
) {
    let status = detail
        .get("meeting")
        .and_then(|meeting| meeting.get("status"))
        .and_then(Value::as_str)
        .unwrap_or_default()
        .trim()
        .to_string();
    let granted_minutes = runtime::granted("meetings.minutes_publish");
    let granted_close = runtime::granted("meetings.close");
    let controls = council::chair_controls(seat, &status, granted_minutes, granted_close);
    if !granted_minutes && !granted_close {
        line(
            commands,
            parent,
            tokens,
            "council.chair.denied",
            "Not granted for this role.",
        );
        return;
    }
    if !council::is_chair(seat) {
        line(
            commands,
            parent,
            tokens,
            "council.chair.not_chair",
            format!(
                "Chair controls belong to the chair seat; your seat is {}.",
                seat.unwrap_or("none")
            ),
        );
        return;
    }
    heading(commands, parent, tokens, "Chair controls");
    if pending {
        line(
            commands,
            parent,
            tokens,
            "council.chair.pending",
            "Saving...",
        );
        return;
    }
    if let Some(outcome) = outcome {
        line(commands, parent, tokens, "council.chair.outcome", outcome);
    }
    if !granted_minutes {
        line(
            commands,
            parent,
            tokens,
            "council.chair.minutes.denied",
            "Not granted for this role.",
        );
    } else if minutes_open {
        form::spawn_form(
            commands,
            parent,
            tokens,
            forms,
            FormSpec {
                key: MINUTES_FORM,
                fields: vec![
                    FieldSpec::text("approval_id", "Chair's approval id", true),
                    FieldSpec::text("title", "Title", true),
                ],
                submit: "Publish minutes".into(),
                notify: false,
                initial: BTreeMap::new(),
            },
        );
    } else if controls.minutes {
        let button = button::spawn_button(
            commands,
            parent,
            tokens,
            &ButtonSpec {
                key: "council.chair.minutes".to_string(),
                label: "Publish minutes".to_string(),
                kind: ButtonKind::Default,
            },
        );
        commands
            .entity(button)
            .observe(|_: On<Activate>| open_minutes());
    } else {
        line(
            commands,
            parent,
            tokens,
            "council.chair.minutes.waiting",
            "Minutes are published for a live or closed meeting.",
        );
    }
    if !granted_close {
        line(
            commands,
            parent,
            tokens,
            "council.chair.close.denied",
            "Not granted for this role.",
        );
    } else if controls.close {
        let button = button::spawn_button(
            commands,
            parent,
            tokens,
            &ButtonSpec {
                key: "council.chair.close".to_string(),
                label: "Close meeting".to_string(),
                kind: ButtonKind::Default,
            },
        );
        commands
            .entity(button)
            .observe(|_: On<Activate>| close_meeting());
    } else {
        line(
            commands,
            parent,
            tokens,
            "council.chair.close.waiting",
            "Only a live meeting can be closed.",
        );
    }
}
