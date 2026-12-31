//! On-demand work for the position mapped to the occupied chair. Each open
//! dialog and refresh owns a fresh reply slot, including across tenant changes.
pub(super) mod discussion;
pub(super) mod steer;
use crate::model::seat_queue::Filter;
use std::sync::{Arc, Mutex};

use bevy::prelude::*;
use bevy::ui_widgets::Activate;
use serde_json::json;
use wasm_bindgen_futures::spawn_local;

use super::input::station_seat;
use crate::building::scene::SeatOffer;
use crate::destinations::plugin::PendingStationDestination;
use crate::model::{
    inbox::Position,
    seat_queue::{self, Card},
    seating::PlayerSeat,
};
use crate::platform::runtime;
use crate::ui::{
    render::{
        Theme,
        focus::UiKey,
        style::{self, TextRole},
        widgets::{
            button::{self, ButtonKind, ButtonSpec},
            modal::{self, ModalSpec, ModalStack},
        },
    },
    tokens::Tokens,
};

const KEY: &str = "world.seat-queue";
const READ: &str = "queues.position";
const PAGE: usize = 3;
type ResultPage = Result<Vec<Card>, String>;

#[derive(Clone)]
struct Scope {
    session: (String, String),
    room: String,
    position: Position,
}

impl Scope {
    fn current(&self) -> bool {
        runtime::session_key().as_ref() == Some(&self.session)
            && runtime::granted(READ)
            && station_seat(&self.room).as_ref() == Ok(&self.position)
    }
}

#[derive(Component)]
pub(super) struct Queue {
    scope: Scope,
    body: Entity,
    pending: Arc<Mutex<Option<ResultPage>>>,
    page: usize,
    filter: Filter,
    result: Option<ResultPage>,
    redraw: bool,
}

impl Queue {
    fn refresh(&mut self) {
        self.page = 0;
        self.result = None;
        self.redraw = true;
        self.pending = default();
        let reply = self.pending.clone();
        let scope = self.scope.clone();
        spawn_local(async move {
            if !scope.current() {
                return;
            }
            let id = &scope.position.id;
            let response = runtime::invoke_action(READ, json!({"position_id":id}), None, None)
                .await
                .map_err(|p| p.line())
                .and_then(|value| seat_queue::read(id, value));
            *reply.lock().unwrap() = Some(response);
        });
    }

    fn occupied(&self, seat: &PlayerSeat, offer: &SeatOffer) -> bool {
        seat.seated() && offer.room == self.scope.room && self.scope.current()
    }
}

#[derive(Clone, Copy)]
enum Action {
    Refresh,
    Page(usize),
    Card(usize),
    Board(usize),
    Run(usize),
    Handoff(usize),
    Steer(usize),
    Discuss(usize),
    Filter(Filter),
}

fn button(
    commands: &mut Commands,
    row: Entity,
    t: &Tokens,
    key: &str,
    label: &str,
    action: Action,
) {
    let control = button::spawn_button(
        commands,
        row,
        t,
        &ButtonSpec {
            key: format!("{KEY}.{key}"),
            label: label.into(),
            kind: if matches!(action, Action::Card(_)) {
                ButtonKind::Primary
            } else {
                ButtonKind::Default
            },
        },
    );
    commands
        .entity(control)
        .entry::<Node>()
        .and_modify(|mut n| n.min_height = px(44.));
    commands.entity(control).observe(
        move |_: On<Activate>,
              mut commands: Commands,
              mut panels: Query<&mut Queue>,
              theme: Res<Theme>,
              mut stack: ResMut<ModalStack>,
              seat: Res<PlayerSeat>,
              offer: Res<SeatOffer>,
              mut pending: ResMut<PendingStationDestination>| {
            let Ok(mut panel) = panels.single_mut() else {
                return;
            };
            if stack.top() != Some(KEY) || !panel.occupied(&seat, &offer) {
                return;
            }
            let index = match action {
                Action::Refresh => return panel.refresh(),
                Action::Page(page) => {
                    panel.page = page;
                    panel.redraw = true;
                    return;
                }
                Action::Filter(filter) => {
                    panel.filter = filter;
                    panel.page = 0;
                    panel.redraw = true;
                    return;
                }
                Action::Discuss(i)
                | Action::Steer(i)
                | Action::Card(i)
                | Action::Board(i)
                | Action::Run(i)
                | Action::Handoff(i) => i,
            };
            let Some(card) = panel
                .result
                .as_ref()
                .and_then(|r| r.as_ref().ok())
                .and_then(|cards| cards.get(index))
            else {
                return;
            };
            let room = &panel.scope.room;
            let path = match action {
                // The card screen reads GET /api/cards/:id with the session's headers.
                Action::Card(_) => format!("/card/{}", card.card_id),
                Action::Board(_) if runtime::granted("boards.get") => {
                    format!("/board/{}", card.board_id)
                }
                Action::Run(_) if runtime::granted("runs.get") => {
                    let Some(run) = &card.run_id else { return };
                    format!("/runs/{run}")
                }
                Action::Discuss(_) => {
                    discussion::open(&mut commands, &theme, &mut stack, &panel.scope, card);
                    return;
                }
                Action::Steer(_) => {
                    steer::open(&mut commands, &theme, &mut stack, &panel.scope, card);
                    return;
                }
                Action::Handoff(_) if super::handoff::can_request(room) => {
                    super::handoff::open(
                        &mut commands,
                        &theme,
                        &mut stack,
                        room,
                        &card.card_id,
                        &card.card_name,
                    );
                    return;
                }
                _ => return,
            };
            modal::close_modal(&mut commands, &mut stack, KEY);
            pending.0 = Some(path);
        },
    );
}

fn row(commands: &mut Commands, parent: Entity, t: &Tokens) -> Entity {
    let row = commands
        .spawn(Node {
            flex_wrap: FlexWrap::Wrap,
            row_gap: px(t.space[1]),
            ..style::row_node(t)
        })
        .id();
    commands.entity(parent).add_child(row);
    row
}

fn message(commands: &mut Commands, body: Entity, t: &Tokens, message: impl Into<String>) {
    let line = style::spawn_line(commands, body, t, TextRole::Body, message);
    commands
        .entity(line)
        .insert(UiKey::new(format!("{KEY}.status")));
}

fn draw(commands: &mut Commands, panel: &Queue, t: &Tokens) {
    let body = panel.body;
    commands.entity(body).despawn_children();
    let cards = match &panel.result {
        None => return message(commands, body, t, "Loading assigned work…"),
        Some(Err(error)) => return message(commands, body, t, error),
        Some(Ok(cards)) if cards.is_empty() => {
            return message(
                commands,
                body,
                t,
                "No live cards assigned to this position.",
            );
        }
        Some(Ok(cards)) => cards,
    };
    let position = &panel.scope.position;
    // Keep the original queue indices in the filtered view. A selected
    // action must refer to the displayed card even when earlier rows vanish.
    let principal = runtime::with(|rt| rt.principal_id().unwrap_or_default().to_owned());
    let controls = row(commands, body, t);
    for (filter, key, label) in [
        (Filter::All, "all", "All"),
        (Filter::Running, "running", "In progress"),
        (Filter::Waiting, "waiting", "Waiting"),
        (Filter::AssignedToMe, "mine", "Mine"),
    ] {
        let n = cards
            .iter()
            .filter(|c| filter.matches(c, &principal))
            .count();
        let tile = commands
            .spawn(Node {
                flex_direction: FlexDirection::Column,
                flex_grow: 1.,
                row_gap: px(4.),
                ..default()
            })
            .id();
        commands.entity(controls).add_child(tile);
        button(
            commands,
            tile,
            t,
            key,
            &format!("{label}  {n}"),
            Action::Filter(filter),
        );
        let track = commands
            .spawn((
                Node {
                    width: percent(100.),
                    height: px(4.),
                    ..default()
                },
                BackgroundColor(style::color(t.field)),
            ))
            .id();
        let ink = if filter == panel.filter {
            t.accent_secondary
        } else {
            t.sunset
        };
        let bar = commands
            .spawn((
                Node {
                    width: percent(100. * n as f32 / cards.len() as f32),
                    height: percent(100.),
                    ..default()
                },
                BackgroundColor(style::color(ink)),
            ))
            .id();
        commands.entity(tile).add_child(track);
        commands.entity(track).add_child(bar);
    }
    let visible: Vec<_> = cards
        .iter()
        .enumerate()
        .filter(|(_, card)| panel.filter.matches(card, &principal))
        .collect();
    if visible.is_empty() {
        return message(commands, body, t, "No cards match this filter.");
    }
    let start = panel.page * PAGE;
    let end = (start + PAGE).min(visible.len());
    message(
        commands,
        body,
        t,
        format!("Cards {}–{end} of {}", start + 1, visible.len()),
    );
    if visible.len() > PAGE {
        let nav = row(commands, body, t);
        if panel.page > 0 {
            button(
                commands,
                nav,
                t,
                "previous",
                "Previous",
                Action::Page(panel.page - 1),
            );
        }
        if end < visible.len() {
            button(
                commands,
                nav,
                t,
                "next",
                "Next",
                Action::Page(panel.page + 1),
            );
        }
    }
    for (i, card) in visible.into_iter().take(end).skip(start) {
        let (bg, border) = style::panel_colours(t);
        let item = commands
            .spawn((style::panel_node(t, t.space[2]), bg, border))
            .id();
        commands.entity(body).add_child(item);
        let status = style::spawn_line(commands, item, t, TextRole::Eyebrow, card.status());
        commands
            .entity(status)
            .insert(UiKey::new(format!("{KEY}.state.{i}")));
        let title = style::spawn_line(commands, item, t, TextRole::Value, &card.card_name);
        commands
            .entity(title)
            .insert(UiKey::new(format!("{KEY}.title.{i}")));
        let assignment = card.assignment(
            position.holder_user_id.as_deref(),
            position.binding_id.as_deref(),
        );
        let owner = style::spawn_line(commands, item, t, TextRole::Hint, assignment);
        commands
            .entity(owner)
            .insert(UiKey::new(format!("{KEY}.assignment.{i}")));
        let actions = row(commands, item, t);
        button(
            commands,
            actions,
            t,
            &format!("card.{i}"),
            "Open card",
            Action::Card(i),
        );
        if card.run_id.is_some() && runtime::granted("runs.get") {
            button(
                commands,
                actions,
                t,
                &format!("run.{i}"),
                "Open run",
                Action::Run(i),
            );
        }
        if runtime::granted("boards.get") {
            button(
                commands,
                actions,
                t,
                &format!("board.{i}"),
                "Board",
                Action::Board(i),
            );
        }
        if runtime::granted("messages.list") {
            button(
                commands,
                actions,
                t,
                &format!("discuss.{i}"),
                "Discuss",
                Action::Discuss(i),
            );
        }
        if card.steerable().is_some() && runtime::granted(steer::WRITE) {
            button(
                commands,
                actions,
                t,
                &format!("steer.{i}"),
                "Guide run",
                Action::Steer(i),
            );
        }
        if super::handoff::can_request(&panel.scope.room) {
            button(
                commands,
                actions,
                t,
                &format!("handoff.{i}"),
                "Handoff",
                Action::Handoff(i),
            );
        }
    }
}

pub(super) fn open(
    commands: &mut Commands,
    theme: &Theme,
    stack: &mut ModalStack,
    room: &str,
    role: &str,
) {
    if stack.top().is_some() {
        return;
    }
    let t = &theme.tokens;
    let dialog = modal::open_modal(
        commands,
        t,
        stack,
        ModalSpec {
            key: KEY,
            title: format!("{role} · Work queue"),
            width: 640.,
        },
    );
    let tools = row(commands, dialog, t);
    let close = button::spawn_button(
        commands,
        tools,
        t,
        &ButtonSpec {
            key: format!("{KEY}.close"),
            label: "Back to seat".into(),
            kind: ButtonKind::Default,
        },
    );
    commands
        .entity(close)
        .entry::<Node>()
        .and_modify(|mut n| n.min_height = px(44.));
    commands.entity(close).observe(
        |_: On<Activate>, mut commands: Commands, mut stack: ResMut<ModalStack>| {
            if stack.top() == Some(KEY) {
                modal::close_modal(&mut commands, &mut stack, KEY);
            }
        },
    );
    let Some(session) = runtime::session_key() else {
        return message(
            commands,
            dialog,
            t,
            "Sign in and select a tenant to view assigned work.",
        );
    };
    let position = match station_seat(room) {
        Ok(position) => position,
        Err(reason) => return message(commands, dialog, t, reason),
    };
    if !runtime::granted(READ) {
        return message(
            commands,
            dialog,
            t,
            "Your account cannot read this position’s queue.",
        );
    }
    button(commands, tools, t, "refresh", "Refresh", Action::Refresh);
    style::spawn_line(commands, dialog, t, TextRole::Eyebrow, &position.title);
    if let Some(name) = runtime::principal_label() {
        style::spawn_line(
            commands,
            dialog,
            t,
            TextRole::Hint,
            format!("Signed in as {name}"),
        );
    }
    let body = commands
        .spawn(Node {
            width: percent(100.),
            flex_direction: FlexDirection::Column,
            row_gap: px(t.space[2]),
            flex_shrink: 0.,
            ..default()
        })
        .id();
    commands.entity(dialog).add_child(body);
    let mut panel = Queue {
        scope: Scope {
            session,
            room: room.to_owned(),
            position,
        },
        body,
        pending: default(),
        page: 0,
        filter: Filter::All,
        result: None,
        redraw: false,
    };
    panel.refresh();
    commands.entity(dialog).insert(panel);
}

pub(super) fn sync(
    mut commands: Commands,
    theme: Res<Theme>,
    mut stack: ResMut<ModalStack>,
    seat: Res<PlayerSeat>,
    offer: Res<SeatOffer>,
    mut panels: Query<(&mut Queue, &mut Visibility)>,
) {
    for (mut panel, mut visibility) in &mut panels {
        if !panel.occupied(&seat, &offer) {
            modal::close_modal(&mut commands, &mut stack, KEY);
            return;
        }
        visibility.set_if_neq(if stack.top() == Some(KEY) {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
        let result = panel.pending.lock().unwrap().take();
        if result.is_some() {
            panel.result = result;
            panel.redraw = true;
        }
        if panel.redraw {
            draw(&mut commands, &panel, &theme.tokens);
            panel.redraw = false;
        }
    }
}
