//! Station workspaces and the live toolkits assigned to this position's job.
use std::sync::{Arc, Mutex};

use bevy::prelude::*;
use bevy::ui_widgets::Activate;
use serde_json::json;
use wasm_bindgen_futures::spawn_local;

use super::input::station_seat;
use crate::building::workstations;
use crate::destinations::{plugin::PendingStationDestination, screens};
use crate::platform::runtime;
use crate::ui::render::Theme;
use crate::ui::render::focus::UiKey;
use crate::ui::render::style::{self, TextRole};
use crate::ui::render::widgets::button::{self, ButtonKind, ButtonSpec};
use crate::ui::render::widgets::modal::{self, ModalSpec, ModalStack};

pub(super) const KEY: &str = "world.toolbox";

/// Each modal owns its result slot. Late replies can't repaint another station.
#[derive(Component, Default)]
pub(super) struct ToolkitRead {
    session: Option<(String, String)>,
    result: Arc<Mutex<Option<String>>>,
}

impl ToolkitRead {
    fn start(&self, room: &str) -> Result<&'static str, &'static str> {
        let seat = station_seat(room)?;
        let binding = seat
            .binding_id
            .filter(|id| !id.is_empty())
            .ok_or("No job binding on this seat.")?;
        if !runtime::granted("tool_bindings.list") {
            return Err("Your role cannot view toolkit grants.");
        }
        let result = self.result.clone();
        let session = self.session.clone();
        spawn_local(async move {
            if runtime::session_key() != session {
                return;
            }
            let response = runtime::invoke_action(
                "tool_bindings.list",
                json!({"job_binding_id":binding, "enabled":true, "page":{"limit":200}}),
                None,
                None,
            )
            .await;
            let line = match response {
                Ok(page) => workstations::toolkit_summary(&binding, page)
                    .unwrap_or_else(|_| "Unreadable toolkit list.".into()),
                Err(problem) => problem.line(),
            };
            *result.lock().unwrap() = Some(line);
        });
        Ok("Checking toolkit grants...")
    }
}

#[derive(Component)]
pub(super) struct ToolboxPanel;

pub(super) fn sync(
    mut lines: Query<(&ToolkitRead, &mut Text)>,
    stack: Res<ModalStack>,
    mut panels: Query<&mut Visibility, With<ToolboxPanel>>,
    mut sheets: Query<&mut Visibility, (With<super::sheet::SheetRoot>, Without<ToolboxPanel>)>,
) {
    // Keep the underlying workstation and its scroll position, but let the
    // player read only the top panel while looking through tools or evidence.
    for mut visibility in &mut panels {
        visibility.set_if_neq(if stack.top() == Some(KEY) {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
    for mut visibility in &mut sheets {
        visibility.set_if_neq(if stack.top().is_none() {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }

    for (read, mut text) in &mut lines {
        if read.session != runtime::session_key() {
            text.0 = "Session changed. Reopen this station.".into();
        } else if let Some(line) = read.result.lock().unwrap().take() {
            text.0 = line;
        }
    }
}

pub(super) fn open(
    commands: &mut Commands,
    theme: &Theme,
    stack: &mut ModalStack,
    room: &str,
    name: &str,
) {
    if stack.top().is_some() {
        return;
    }
    let tokens = &theme.tokens;
    let dialog = modal::open_modal(
        commands,
        tokens,
        stack,
        ModalSpec {
            key: KEY,
            title: format!("{name} · Tools"),
            width: 440.,
        },
    );
    let panel = tokens.panel;
    commands
        .entity(dialog)
        .insert((
            ToolboxPanel,
            BackgroundColor(Color::srgb(panel.r, panel.g, panel.b)),
            bevy::ui_widgets::ScrollArea,
        ))
        .entry::<Node>()
        .and_modify(|mut node| node.overflow = Overflow::scroll_y());
    style::spawn_line(
        commands,
        dialog,
        tokens,
        TextRole::Eyebrow,
        "Job toolkits · permission ceiling",
    );
    let read = ToolkitRead {
        session: runtime::session_key(),
        ..default()
    };
    let message = read.start(room).unwrap_or_else(|reason| reason);
    let line = style::spawn_line(commands, dialog, tokens, TextRole::Body, message);
    commands
        .entity(line)
        .insert((read, UiKey::new("world.toolkits")));
    style::spawn_line(
        commands,
        dialog,
        tokens,
        TextRole::Eyebrow,
        "Related workspaces",
    );
    super::activity::launcher(commands, dialog, tokens, room, name);
    let peers = button::spawn_button(
        commands,
        dialog,
        tokens,
        &ButtonSpec {
            key: "world.peers".into(),
            label: "Meet related colleagues".into(),
            kind: ButtonKind::Default,
        },
    );
    let source = room.to_owned();
    commands.entity(peers).observe(
        move |_: On<Activate>,
              mut commands: Commands,
              theme: Res<Theme>,
              mut stack: ResMut<ModalStack>,
              building: Res<super::BuildingData>,
              seat: Res<crate::model::seating::PlayerSeat>| {
            if stack.top() == Some(KEY) {
                open_peers(
                    &mut commands,
                    &theme,
                    &mut stack,
                    &building.0,
                    &source,
                    seat.walks(),
                );
            }
        },
    );
    let catalog = screens::load();
    for &path in workstations::related(room).iter().chain(&["/tools"]) {
        if Some(path) == workstations::destination(room) {
            continue;
        }
        let Some(screen) = catalog.iter().find(|s| s.path == path) else {
            continue;
        };
        let tools = path == "/tools";
        let button = button::spawn_button(
            commands,
            dialog,
            tokens,
            &ButtonSpec {
                key: format!("world.workspace{path}"),
                label: if tools {
                    "Browse tenant tools".into()
                } else {
                    screen.title.clone()
                },
                kind: if tools {
                    ButtonKind::Primary
                } else {
                    ButtonKind::Default
                },
            },
        );
        commands.entity(button).observe(
            move |_: On<Activate>,
                  mut commands: Commands,
                  mut stack: ResMut<ModalStack>,
                  mut pending: ResMut<PendingStationDestination>| {
                modal::close_modal(&mut commands, &mut stack, KEY);
                pending.0 = Some(path.to_owned());
            },
        );
    }
    let back = button::spawn_button(
        commands,
        dialog,
        tokens,
        &ButtonSpec {
            key: "world.toolbox.close".into(),
            label: "Back".into(),
            kind: ButtonKind::Ghost,
        },
    );
    commands.entity(back).observe(
        |_: On<Activate>, mut commands: Commands, mut stack: ResMut<ModalStack>| {
            modal::close_modal(&mut commands, &mut stack, KEY);
        },
    );
}

fn open_peers(
    commands: &mut Commands,
    theme: &Theme,
    stack: &mut ModalStack,
    building: &crate::model::building::Building,
    room: &str,
    walking: bool,
) {
    const PEERS: &str = "world.peers.list";
    let t = &theme.tokens;
    let dialog = modal::open_modal(
        commands,
        t,
        stack,
        ModalSpec {
            key: PEERS,
            title: "Related colleagues".into(),
            width: 460.,
        },
    );
    let p = t.panel;
    commands
        .entity(dialog)
        .insert((
            BackgroundColor(Color::srgb(p.r, p.g, p.b)),
            bevy::ui_widgets::ScrollArea,
        ))
        .entry::<Node>()
        .and_modify(|mut n| n.overflow = Overflow::scroll_y());
    style::spawn_line(
        commands,
        dialog,
        t,
        TextRole::Body,
        if walking {
            "Visit a colleague who works with related tools."
        } else {
            "Stand up to visit a colleague."
        },
    );
    for peer in workstations::colleagues(building, room) {
        let Some(level) = building.level(peer.level) else {
            continue;
        };
        style::spawn_line(
            commands,
            dialog,
            t,
            TextRole::Subtitle,
            format!("{}   /   {}", level.code, peer.role),
        );
        style::spawn_line(commands, dialog, t, TextRole::Hint, &peer.task);
        if !walking {
            style::spawn_line(commands, dialog, t, TextRole::Body, &peer.agent);
            continue;
        }
        let visit = button::spawn_button(
            commands,
            dialog,
            t,
            &ButtonSpec {
                key: format!("world.peer.{}", peer.id),
                label: format!("Visit {}", peer.agent),
                kind: ButtonKind::Primary,
            },
        );
        let (floor, id, name, code) = (
            peer.level,
            peer.id.clone(),
            peer.agent.clone(),
            level.code.clone(),
        );
        commands.entity(visit).observe(
            move |_: On<Activate>,
                  mut commands: Commands,
                  mut stack: ResMut<ModalStack>,
                  seat: Res<crate::model::seating::PlayerSeat>,
                  travel: Res<super::travel::Travel>,
                  mut prompt: ResMut<super::WorldPrompt>,
                  mut selection: ResMut<super::Selection>,
                  mut walk: ResMut<crate::model::navigation::ClickWalk>| {
                if stack.top() != Some(PEERS)
                    || !seat.walks()
                    || travel.stairs.is_some()
                    || travel.lifts.locks_movement()
                {
                    return;
                }
                prompt.clear_dialogue();
                selection.room = None;
                walk.guide(floor, &id, &name, &code);
                modal::close_modal(&mut commands, &mut stack, PEERS);
                modal::close_modal(&mut commands, &mut stack, KEY);
            },
        );
    }
    let back = button::spawn_button(
        commands,
        dialog,
        t,
        &ButtonSpec {
            key: "world.peers.back".into(),
            label: "Back".into(),
            kind: ButtonKind::Ghost,
        },
    );
    commands.entity(back).observe(
        |_: On<Activate>, mut commands: Commands, mut stack: ResMut<ModalStack>| {
            modal::close_modal(&mut commands, &mut stack, PEERS)
        },
    );
}
