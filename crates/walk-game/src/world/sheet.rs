//! The work sheet: plain `bevy_ui` nodes, rebuilt when the selection changes.
//!
//! The game bar, the palette and the directory are the UI part's (`crate::shell`); this is the
//! room record the world opens when a desk is picked or the directory chooses a room.

use bevy::input_focus::{AutoFocus, tab_navigation::TabGroup};
use bevy::prelude::*;
use bevy::ui::GlobalZIndex;
use bevy::ui_widgets::{Activate, ScrollArea};

use crate::building::workstations;
use crate::destinations::{plugin::PendingStationDestination, screens};
use crate::model::building::{Building, Room};
use crate::ui::render::focus::UiKey;
use crate::ui::render::style::{self, TextRole};
use crate::ui::render::{
    Theme,
    widgets::button::{self, ButtonKind, ButtonSpec},
};

use super::{BuildingData, Selection};

/// The work sheet's root (rebuilt on a selection change).
#[derive(Component)]
pub(super) struct SheetRoot;

fn spawn_sheet(
    commands: &mut Commands,
    building: &Building,
    room: &Room,
    theme: &Theme,
    narrow: bool,
) {
    let tokens = &theme.tokens;
    let (background, border) = style::panel_colours(tokens);
    let panel = commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                right: Val::Px(16.0),
                top: if narrow { Val::Auto } else { Val::Px(186.0) },
                bottom: if narrow { Val::Px(16.0) } else { Val::Auto },
                width: Val::Px(320.0),
                max_width: Val::Percent(88.0),
                max_height: Val::Vh(48.0),
                overflow: Overflow::scroll_y(),
                ..style::panel_node(tokens, 14.0)
            },
            background,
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
    style::spawn_line(
        commands,
        panel,
        tokens,
        TextRole::Hint,
        format!("Agent · {}", room.agent),
    );
    if !room.dept.is_empty() {
        style::spawn_line(
            commands,
            panel,
            tokens,
            TextRole::Hint,
            format!("Department · {}", room.dept),
        );
    }
    if let Some(path) = workstations::destination(&room.id)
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
    mut last_compact: Local<Option<bool>>,
) {
    let narrow = style::compact_viewport(&windows, &scale);
    if !selection.is_changed() && !theme.is_changed() && *last_compact == Some(narrow) {
        return;
    }
    *last_compact = Some(narrow);
    for entity in &sheet {
        commands.entity(entity).despawn();
    }
    let Some(id) = selection.room.as_deref() else {
        return;
    };
    let Some(room) = building.0.rooms.iter().find(|room| room.id == id) else {
        return;
    };
    spawn_sheet(&mut commands, &building.0, room, &theme, narrow);
}
