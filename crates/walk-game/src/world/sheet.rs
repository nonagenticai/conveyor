//! The work sheet: plain `bevy_ui` nodes, rebuilt when the selection changes.
//!
//! The game bar, the palette and the directory are the UI part's (`crate::shell`); this is the
//! room record the world opens when a desk is picked or the directory chooses a room.

use bevy::input_focus::{AutoFocus, tab_navigation::TabGroup};
use bevy::prelude::*;
use bevy::ui::GlobalZIndex;
use bevy::ui_widgets::{Activate, ScrollArea};

use crate::building::workstations;
use crate::destinations::{
    plugin::{PendingStationDestination, open_package_entry},
    screens,
};
use crate::model::building::{Building, Room};
use crate::model::work_package;
use crate::ui::render::focus::UiKey;
use crate::ui::render::style::{self, TextRole};
use crate::ui::render::{
    Theme,
    widgets::button::{self, ButtonKind, ButtonSpec},
};

use super::{BuildingData, Selection, WorldPrompt, input, toolbox};

use crate::model::navigation::ClickWalk;
use crate::ui::render::widgets::{form::Forms, modal::ModalStack};

/// The work sheet's root (rebuilt on a selection change).
#[derive(Component)]
pub(super) struct SheetRoot;

fn spawn_sheet(
    commands: &mut Commands,
    building: &Building,
    room: &Room,
    theme: &Theme,
    narrow: bool,
    next: Option<&Room>,
) {
    let tokens = &theme.tokens;
    let (_, border) = style::panel_colours(tokens);
    let panel = commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                right: Val::Px(16.0),
                top: if narrow { Val::Auto } else { Val::Px(186.0) },
                bottom: if narrow { Val::Px(16.0) } else { Val::Auto },
                width: Val::Px(352.0),
                max_width: Val::Percent(88.0),
                max_height: Val::Vh(58.0),
                overflow: Overflow::scroll_y(),
                ..style::panel_node(tokens, 14.0)
            },
            BackgroundColor(Color::srgb(tokens.panel.r, tokens.panel.g, tokens.panel.b)),
            border,
            GlobalZIndex(22),
            TabGroup::new(1),
            ScrollArea,
            UiKey::new("world.sheet"),
            SheetRoot,
        ))
        .id();
    style::spawn_accent_rule(commands, panel, tokens);
    let title = style::spawn_line(commands, panel, tokens, TextRole::Title, &room.label);
    commands
        .entity(title)
        .remove::<crate::look::CondensedFont>()
        .insert(crate::look::DisplayFont);
    if let Some(zone) = building.zone(&room.zone) {
        style::spawn_line(commands, panel, tokens, TextRole::Eyebrow, &zone.label);
    }
    style::spawn_line(commands, panel, tokens, TextRole::Subtitle, &room.role);
    style::spawn_line(commands, panel, tokens, TextRole::Body, &room.task);
    let agent = style::spawn_line(
        commands,
        panel,
        tokens,
        TextRole::Hint,
        format!("Agent · {}", room.agent),
    );
    commands.entity(agent).insert((
        super::pulse::JobLine(room.id.clone(), room.agent.clone()),
        UiKey::new("world.sheet.job"),
    ));
    if !room.dept.is_empty() {
        style::spawn_line(
            commands,
            panel,
            tokens,
            TextRole::Hint,
            format!("Department · {}", room.dept),
        );
    }
    if matches!(room.id.as_str(), "ea" | "board") {
        // The EA desk and the Architecture Board open the grouped Architecture wall (#3665
        // BGG.19); the destination button below opens `/architecture` or `/design/adm`.
        let wall = style::spawn_line(
            commands,
            panel,
            tokens,
            TextRole::Hint,
            "Architecture wall - phases, artefacts, contracts, waivers, reviews, organisation and board records",
        );
        commands
            .entity(wall)
            .insert(UiKey::new("world.architecture_wall"));
    }
    if matches!(room.id.as_str(), "ceo" | "board") {
        // The Executive council and Architecture Board stations open the scoped Council view
        // (#3675 BGG.25): the Meetings destination draws the Council panel over the granted
        // meeting, decision and ladder reads.
        let council = button::spawn_button(
            commands,
            panel,
            tokens,
            &ButtonSpec {
                key: "world.council".to_owned(),
                label: "Open Council".to_owned(),
                kind: ButtonKind::Default,
            },
        );
        commands.entity(council).observe(
            |_: On<Activate>, mut pending: ResMut<PendingStationDestination>| {
                pending.0 = Some("/meetings".to_owned());
            },
        );
        let note = style::spawn_line(
            commands,
            panel,
            tokens,
            TextRole::Hint,
            "Council - agenda, seats, decisions and minutes",
        );
        commands
            .entity(note)
            .insert(UiKey::new("world.council.note"));
    }
    if matches!(
        room.id.as_str(),
        "run" | "svc" | "queue" | "ns" | "pod" | "node" | "host" | "os"
    ) {
        // The B1–B3 runtime stations name the read-only rack chain (#3683 BGG.26): the
        // Operations and Platform screens render it from directly callable reads.
        let chain = style::spawn_line(
            commands,
            panel,
            tokens,
            TextRole::Hint,
            "Runtime rack chain - run, service queue, app, dependencies, pod section and host reads",
        );
        commands
            .entity(chain)
            .insert(UiKey::new("world.rack_chain"));
    }
    if let Some(link) = room.link.clone() {
        // A reconciled tenant station opens its record's canonical deep link (#3684 BGG.28);
        // the route resolves to the record screen the catalog already carries.
        let open = button::spawn_button(
            commands,
            panel,
            &theme.tokens,
            &ButtonSpec {
                key: "world.workstation".to_owned(),
                label: format!("Open {}", room.role),
                kind: ButtonKind::Primary,
            },
        );
        commands.entity(open).insert(AutoFocus).observe(
            move |_: On<Activate>, mut pending: ResMut<PendingStationDestination>| {
                pending.0 = Some(link.clone());
            },
        );
    } else if let Some(package) = work_package::station_package(&room.id) {
        // An O1 work-package station opens its own package's gallery (#3586 BGG.9); the
        // entry read resolves the project and degrades to the catalogue when it cannot.
        let open = button::spawn_button(
            commands,
            panel,
            &theme.tokens,
            &ButtonSpec {
                key: "world.workstation".to_owned(),
                label: format!("Open work package {package}"),
                kind: ButtonKind::Primary,
            },
        );
        let card = package.to_owned();
        commands
            .entity(open)
            .insert(AutoFocus)
            .observe(move |_: On<Activate>| {
                open_package_entry(&card);
            });
    } else if let Some(path) = workstations::destination(&room.id)
        && let Some(screen) = screens::load()
            .into_iter()
            .find(|screen| screen.path == path)
    {
        let open = button::spawn_button(
            commands,
            panel,
            &theme.tokens,
            &ButtonSpec {
                key: "world.workstation".to_owned(),
                label: format!("Open {}", screen.title),
                kind: ButtonKind::Primary,
            },
        );
        commands.entity(open).insert(AutoFocus).observe(
            move |_: On<Activate>, mut pending: ResMut<PendingStationDestination>| {
                pending.0 = Some(path.to_owned());
            },
        );
    }
    if matches!(room.id.as_str(), "run" | "queue") {
        // The run and queue stations' own screens (/execution, /runs) keep the frozen wave-8
        // reads; this button opens /operations, where the full rack chain reads live.
        let chain = button::spawn_button(
            commands,
            panel,
            &theme.tokens,
            &ButtonSpec {
                key: "world.rack_chain.open".to_owned(),
                label: "Open runtime rack chain".to_owned(),
                kind: ButtonKind::Default,
            },
        );
        commands.entity(chain).observe(
            move |_: On<Activate>, mut pending: ResMut<PendingStationDestination>| {
                pending.0 = Some("/operations".to_owned());
            },
        );
    }
    let row = commands
        .spawn(Node {
            column_gap: Val::Px(6.),
            ..default()
        })
        .id();
    commands.entity(panel).add_child(row);
    let mut action = |key: &str, label: &str| {
        let button = button::spawn_button(
            commands,
            row,
            tokens,
            &ButtonSpec {
                key: format!("world.sheet.{key}"),
                label: label.into(),
                kind: ButtonKind::Default,
            },
        );
        commands
            .entity(button)
            .entry::<Node>()
            .and_modify(|mut node| {
                node.flex_grow = 1.;
                node.min_height = Val::Px(44.);
            });
        button
    };
    let visit = action("visit", "Walk over");
    let ask = action("ask", "Ask");
    let tools = action("tools", "Tools");
    let (id, name, floor) = (room.id.clone(), room.agent.clone(), room.level);
    let code = building
        .level(floor)
        .map(|l| l.code.clone())
        .unwrap_or_default();
    let station_code = code.clone();
    commands.entity(visit).observe(
        move |_: On<Activate>,
              mut walk: ResMut<ClickWalk>,
              mut selection: ResMut<Selection>,
              mut prompt: ResMut<WorldPrompt>| {
            // Queue through the directory's guide so a final frame of UI capture
            // cannot cancel the request before the first movement tick.
            prompt.clear_dialogue();
            selection.room = None;
            walk.guide(floor, &id, &name, &code);
        },
    );
    let (id, name) = (room.id.clone(), room.agent.clone());
    commands.entity(ask).observe(
        move |_: On<Activate>,
              mut commands: Commands,
              theme: Res<Theme>,
              mut stack: ResMut<ModalStack>,
              mut forms: ResMut<Forms>| {
            input::open_thread(
                &mut commands,
                &theme,
                &mut stack,
                &mut forms,
                &id,
                &name,
                None,
            );
        },
    );
    let (id, name) = (room.id.clone(), room.agent.clone());
    commands.entity(tools).observe(
        move |_: On<Activate>,
              mut commands: Commands,
              theme: Res<Theme>,
              mut stack: ResMut<ModalStack>| {
            toolbox::open(&mut commands, &theme, &mut stack, &id, &name);
        },
    );
    if let Some(next) = next {
        let resume = button::spawn_button(
            commands,
            panel,
            tokens,
            &ButtonSpec {
                key: "world.sheet.next".into(),
                label: format!("Next stop   /   {}", next.agent),
                kind: ButtonKind::Default,
            },
        );
        commands.entity(resume).observe(
            |_: On<Activate>,
             mut round: ResMut<crate::model::round::Round>,
             mut selection: ResMut<Selection>,
             mut walk: ResMut<ClickWalk>,
             building: Res<BuildingData>,
             seat: Res<crate::model::seating::PlayerSeat>,
             travel: Res<super::travel::Travel>,
             stack: Res<ModalStack>,
             mut prompt: ResMut<WorldPrompt>| {
                if stack.top().is_none()
                    && seat.walks()
                    && travel.stairs.is_none()
                    && !travel.lifts.locks_movement()
                    && round.resume(&building.0, &mut walk)
                {
                    selection.room = None;
                    prompt.clear_dialogue();
                }
            },
        );
    }
    let notebook = button::spawn_button(
        commands,
        panel,
        tokens,
        &ButtonSpec {
            key: "world.sheet.notebook".into(),
            label: "Field notebook".into(),
            kind: ButtonKind::Default,
        },
    );
    super::notebook::attach(
        commands,
        notebook,
        room.id.clone(),
        format!("{} · {}", station_code, room.label),
    );
    let close = button::spawn_button(
        commands,
        panel,
        tokens,
        &ButtonSpec {
            key: "world.sheet.close".into(),
            label: "Close  Esc".into(),
            kind: ButtonKind::Ghost,
        },
    );
    commands
        .entity(close)
        .observe(|_: On<Activate>, mut selection: ResMut<Selection>| selection.room = None);
}

/// Rebuilds the work sheet when the selection changes.
#[allow(clippy::too_many_arguments)]
pub(super) fn sync_sheet(
    mut commands: Commands,
    building: Res<BuildingData>,
    selection: Res<Selection>,
    theme: Res<Theme>,
    sheet: Query<Entity, With<SheetRoot>>,
    windows: Query<&Window>,
    scale: Res<UiScale>,
    mut last_layout: Local<Option<(bool, bool)>>,
    round: Res<crate::model::round::Round>,
    seat: Res<crate::model::seating::PlayerSeat>,
) {
    let narrow = style::compact_viewport(&windows, &scale);
    let layout = (narrow, seat.walks());
    if !selection.is_changed()
        && !theme.is_changed()
        && !round.is_changed()
        && *last_layout == Some(layout)
    {
        return;
    }
    *last_layout = Some(layout);
    for entity in &sheet {
        commands.entity(entity).despawn();
    }
    let Some(id) = selection.room.as_deref() else {
        return;
    };
    let Some(room) = building.0.rooms.iter().find(|room| room.id == id) else {
        return;
    };
    let next = if seat.walks() && round.last.as_deref() == Some(id) {
        round.next(&building.0)
    } else {
        None
    };
    spawn_sheet(&mut commands, &building.0, room, &theme, narrow, next);
}
