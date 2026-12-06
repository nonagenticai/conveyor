//! The work sheet: plain `bevy_ui` nodes, rebuilt when the selection changes.
//!
//! The game bar, the palette and the directory are the UI part's (`crate::shell`); this is the
//! room record the world opens when a desk is picked or the directory chooses a room.

use bevy::input_focus::{AutoFocus, tab_navigation::TabGroup};
use bevy::prelude::*;
use bevy::ui::GlobalZIndex;
use bevy::ui_widgets::Activate;

use crate::destinations::{plugin::PendingDestination, screens};
use crate::model::building::{Building, Room, hex_to_srgb};
use crate::ui::render::{
    Theme,
    widgets::button::{self, ButtonKind, ButtonSpec},
};

use super::{BuildingData, Selection};

/// The work sheet's root (rebuilt on a selection change).
#[derive(Component)]
pub(super) struct SheetRoot;

fn ink() -> Color {
    Color::srgb(0.93, 0.90, 0.80)
}

fn muted() -> Color {
    Color::srgb(0.62, 0.67, 0.63)
}

fn accent() -> Color {
    Color::srgb(0.91, 0.78, 0.43)
}

fn panel() -> Color {
    Color::srgba(0.07, 0.11, 0.105, 0.94)
}

fn zone_colour(hex: &str) -> Color {
    let [r, g, b] = hex_to_srgb(hex).unwrap_or([0.65, 0.75, 0.70]);
    Color::srgb(r, g, b)
}

/// Bevy's default font is the FiraMono subset, which lacks several typographic glyphs the mock
/// uses (`·`, `−`, the curly quotes): render an ASCII equivalent rather than a tofu box.
fn ascii(text: &str) -> String {
    text.replace('·', "-")
        .replace(['−', '—'], "-")
        .replace(['’', '‘'], "'")
        .replace(['“', '”'], "\"")
        .replace('…', "...")
}

/// One wrapped line of UI text, full width of its panel.
fn line(parent: &mut ChildSpawnerCommands, size: f32, colour: Color, value: impl Into<String>) {
    let value = value.into();
    parent.spawn((
        Text::new(ascii(&value)),
        TextFont::from_font_size(size),
        TextColor(colour),
        TextLayout {
            justify: Justify::Left,
            linebreak: LineBreak::WordBoundary,
        },
        Node {
            width: Val::Percent(100.0),
            ..default()
        },
    ));
}

fn panel_node() -> Node {
    Node {
        position_type: PositionType::Absolute,
        padding: UiRect::all(Val::Px(14.0)),
        flex_direction: FlexDirection::Column,
        row_gap: Val::Px(4.0),
        border_radius: BorderRadius::all(Val::Px(10.0)),
        ..default()
    }
}

fn spawn_sheet(commands: &mut Commands, building: &Building, room: &Room, theme: &Theme) {
    let panel = commands
        .spawn((
            Node {
                right: Val::Px(16.0),
                // Below the game bar (the UI part's HUD): the sheet's title was covered by it.
                top: Val::Px(195.0),
                width: Val::Px(320.0),
                ..panel_node()
            },
            BackgroundColor(panel()),
            GlobalZIndex(16),
            TabGroup::new(1),
            SheetRoot,
        ))
        .with_children(|parent| {
            line(parent, 11.0, accent(), "WORK SHEET");
            line(parent, 21.0, ink(), room.label.clone());
            if let Some(zone) = building.zone(&room.zone) {
                line(parent, 12.0, zone_colour(&zone.colour), zone.label.clone());
            }
            line(parent, 14.0, ink(), room.role.clone());
            line(parent, 13.0, muted(), room.task.clone());
            line(parent, 12.0, muted(), format!("Agent · {}", room.agent));
            if !room.dept.is_empty() {
                line(parent, 12.0, muted(), format!("Department · {}", room.dept));
            }
            line(
                parent,
                11.0,
                muted(),
                "Click another desk to inspect · Esc closes",
            );
        })
        .id();
    if room.kind == "desk"
        && let Some(screen) = screens::load()
            .into_iter()
            .find(|screen| screen.level == Some(room.level) && !screen.path.contains(':'))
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
        let path = screen.path;
        commands.entity(open).insert(AutoFocus).observe(
            move |_: On<Activate>, mut pending: ResMut<PendingDestination>| {
                pending.0 = Some(path.clone());
            },
        );
    }
}

/// Rebuilds the work sheet when the selection changes.
pub(super) fn sync_sheet(
    mut commands: Commands,
    building: Res<BuildingData>,
    selection: Res<Selection>,
    theme: Res<Theme>,
    sheet: Query<Entity, With<SheetRoot>>,
) {
    if !selection.is_changed() && !theme.is_changed() {
        return;
    }
    for entity in &sheet {
        commands.entity(entity).despawn();
    }
    let Some(id) = selection.room.as_deref() else {
        return;
    };
    let Some(room) = building.0.rooms.iter().find(|room| room.id == id) else {
        return;
    };
    spawn_sheet(&mut commands, &building.0, room, &theme);
}
