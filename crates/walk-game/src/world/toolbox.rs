//! Station workspaces and the live toolkits assigned to this position's job.
use std::sync::{Arc, Mutex};

use bevy::prelude::*;
use bevy::ui_widgets::Activate;
use serde_json::json;
use wasm_bindgen_futures::spawn_local;

use super::{activity::visual, input::station_seat};
use crate::building::workstations;
use crate::destinations::{plugin::PendingStationDestination, screens};
use crate::platform::runtime;
use crate::ui::render::Theme;
use crate::ui::render::focus::UiKey;
use crate::ui::render::style::{self, TextRole};
use crate::ui::render::widgets::button::{self, ButtonKind, ButtonSpec};
use crate::ui::render::widgets::modal::{self, ModalSpec, ModalStack};
use crate::ui::tokens::Tokens;
use std::collections::BTreeMap;

pub(super) const KEY: &str = "world.toolbox";
const PEERS: &str = "world.peers.list";

/// Each modal owns its result slot. Late replies can't repaint another station.
#[derive(Default)]
struct GrantReport {
    line: String,
    effects: BTreeMap<String, usize>,
    partial: bool,
}

impl GrantReport {
    fn parse(binding: &str, page: serde_json::Value) -> Result<Self, serde_json::Error> {
        let line = workstations::toolkit_summary(binding, page.clone())?;
        let (grants, partial) = crate::model::activity::job_grants(page, binding)?;
        let mut effects = BTreeMap::new();
        for grant in grants {
            *effects.entry(grant.effect_ceiling).or_default() += 1;
        }
        Ok(Self {
            line,
            effects,
            partial,
        })
    }

    fn draw(&self, commands: &mut Commands, parent: Entity, t: &Tokens) {
        let total: usize = self.effects.values().sum();
        if total == 0 {
            return;
        }
        let track = commands
            .spawn(Node {
                width: percent(100.),
                height: px(7.),
                flex_shrink: 0.,
                border_radius: BorderRadius::all(px(4.)),
                overflow: Overflow::clip(),
                ..default()
            })
            .id();
        commands.entity(parent).add_child(track);
        let mut labels = Vec::new();
        for (effect, count) in &self.effects {
            let tone = visual::effect(t, effect);
            let section = commands
                .spawn((
                    Node {
                        width: percent(100. * *count as f32 / total as f32),
                        height: percent(100.),
                        ..default()
                    },
                    BackgroundColor(style::color(tone)),
                    Pickable::IGNORE,
                ))
                .id();
            commands.entity(track).add_child(section);
            labels.push(format!("{count} {effect}"));
        }
        let scope = if self.partial {
            "First page"
        } else {
            "Enabled grants"
        };
        let text = style::spawn_line(
            commands,
            parent,
            t,
            TextRole::Hint,
            format!("{scope} · {}", labels.join(" / ")),
        );
        commands
            .entity(text)
            .insert(UiKey::new("world.toolkits.effects"));
    }
}

#[derive(Component)]
pub(super) struct ToolkitRead {
    session: Option<(String, String)>,
    room: String,
    job: Option<String>,
    chart: Entity,
    result: Arc<Mutex<Option<GrantReport>>>,
}

impl ToolkitRead {
    fn start(&mut self, room: &str) -> Result<&'static str, &'static str> {
        let seat = station_seat(room)?;
        let binding = seat
            .binding_id
            .filter(|id| !id.is_empty())
            .ok_or("No job binding on this seat.")?;
        if !runtime::granted("tool_bindings.list") {
            return Err("Your role cannot view toolkit grants.");
        }
        self.job = Some(binding.clone());
        let result = self.result.clone();
        let session = self.session.clone();
        spawn_local(async move {
            if runtime::session_key() != session || !runtime::granted("tool_bindings.list") {
                return;
            }
            let response = runtime::invoke_action(
                "tool_bindings.list",
                json!({"job_binding_id":binding, "enabled":true, "page":{"limit":200}}),
                None,
                None,
            )
            .await;
            let report = response
                .map_err(|problem| problem.line())
                .and_then(|page| {
                    GrantReport::parse(&binding, page)
                        .map_err(|_| "Unreadable toolkit list.".into())
                })
                .unwrap_or_else(|line| GrantReport { line, ..default() });
            *result.lock().unwrap() = Some(report);
        });
        Ok("Checking toolkit grants...")
    }
}

/// The open panel, with the session it was opened in (`None` for a guest).
#[derive(Component)]
pub(super) struct ToolboxPanel(Option<(String, String)>);

pub(super) fn sync(
    mut commands: Commands,
    theme: Res<Theme>,
    mut lines: Query<(Entity, &ToolkitRead, &mut Text)>,
    mut stack: ResMut<ModalStack>,
    mut panels: Query<(&ToolboxPanel, &mut Visibility)>,
    mut sheets: Query<&mut Visibility, (With<super::sheet::SheetRoot>, Without<ToolboxPanel>)>,
) {
    let session = runtime::session_key();
    if panels.iter().any(|(panel, _)| panel.0 != session) {
        modal::close_modal(&mut commands, &mut stack, PEERS);
        modal::close_modal(&mut commands, &mut stack, KEY);
        return;
    }
    // Keep the underlying workstation and its scroll position, but let the
    // player read only the top panel while looking through tools or evidence.
    for (_, mut visibility) in &mut panels {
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

    for (entity, read, mut text) in &mut lines {
        if read.job.as_ref().is_some_and(|job| {
            !runtime::granted("tool_bindings.list")
                || !station_seat(&read.room).is_ok_and(|s| s.binding_id.as_ref() == Some(job))
        }) {
            commands.entity(read.chart).despawn_children();
            commands.entity(entity).remove::<ToolkitRead>();
            text.0 = "Seat or grants changed. Reopen this station.".into();
        } else if let Some(report) = read.result.lock().unwrap().take() {
            report.draw(&mut commands, read.chart, &theme.tokens);
            text.0 = report.line;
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
            width: 510.,
        },
    );
    let panel = tokens.panel;
    let padding = UiRect::all(px(tokens.space[3]));
    commands
        .entity(dialog)
        .insert((
            ToolboxPanel(runtime::session_key()),
            BackgroundColor(Color::srgb(panel.r, panel.g, panel.b)),
            bevy::ui_widgets::ScrollArea,
        ))
        .entry::<Node>()
        .and_modify(move |mut node| {
            node.overflow = Overflow::scroll_y();
            node.padding = padding;
        });
    let grants = visual::inset(commands, dialog, tokens, tokens.accent_secondary);
    style::spawn_line(
        commands,
        grants,
        tokens,
        TextRole::Eyebrow,
        "Job toolkits · Permission ceiling",
    );
    let chart = commands
        .spawn(Node {
            flex_direction: FlexDirection::Column,
            row_gap: px(4.),
            ..default()
        })
        .id();
    commands.entity(grants).add_child(chart);
    let mut read = ToolkitRead {
        session: runtime::session_key(),
        room: room.to_owned(),
        job: None,
        chart,
        result: default(),
    };
    let message = read.start(room).unwrap_or_else(|reason| reason);
    let line = style::spawn_line(commands, grants, tokens, TextRole::Body, message);
    commands.entity(line).insert((
        read,
        UiKey::new("world.toolkits"),
        TextLayout {
            linebreak: LineBreak::WordOrCharacter,
            ..default()
        },
    ));
    style::spawn_line(
        commands,
        dialog,
        tokens,
        TextRole::Eyebrow,
        "Related workspaces",
    );
    super::activity::launcher(commands, dialog, tokens, room, name);
    let links = commands
        .spawn(Node {
            flex_wrap: FlexWrap::Wrap,
            row_gap: px(tokens.space[1]),
            ..style::row_node(tokens)
        })
        .id();
    commands.entity(dialog).add_child(links);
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
    commands
        .entity(peers)
        .entry::<Node>()
        .and_modify(|mut n| n.min_height = px(44.));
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
            links,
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
        commands.entity(button).entry::<Node>().and_modify(|mut n| {
            n.min_height = px(44.);
            n.flex_grow = 1.;
        });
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
    commands
        .entity(back)
        .entry::<Node>()
        .and_modify(|mut n| n.min_height = px(44.));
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
        let person = visual::inset(commands, dialog, t, t.accent_secondary);
        style::spawn_line(
            commands,
            person,
            t,
            TextRole::Subtitle,
            format!("{}   /   {}", level.code, peer.role),
        );
        style::spawn_line(commands, person, t, TextRole::Hint, &peer.task);
        if !walking {
            style::spawn_line(commands, person, t, TextRole::Body, &peer.agent);
            continue;
        }
        let visit = button::spawn_button(
            commands,
            person,
            t,
            &ButtonSpec {
                key: format!("world.peer.{}", peer.id),
                label: format!("Visit {}", peer.agent),
                kind: ButtonKind::Primary,
            },
        );
        commands
            .entity(visit)
            .entry::<Node>()
            .and_modify(|mut n| n.min_height = px(44.));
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
    commands
        .entity(back)
        .entry::<Node>()
        .and_modify(|mut n| n.min_height = px(44.));
    commands.entity(back).observe(
        |_: On<Activate>, mut commands: Commands, mut stack: ResMut<ModalStack>| {
            modal::close_modal(&mut commands, &mut stack, PEERS)
        },
    );
}
