//! A list box (F-UI4): `bevy_ui_widgets` `ListBox`/`ListItem` behaviour with token styling.
//!
//! The widget owns the keyboard contract — Up/Down/Home/End move the active descendant,
//! Enter/Space commit the row as a `ValueChange<Entity>` — and this module owns the look, the
//! selected state and the clickable rows. Selection is app state: [`select_row`] is the one
//! place that inserts `Selected` and the active descendant.

use std::collections::HashSet;

use bevy::input_focus::tab_navigation::TabIndex;
use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui::Selected;
use bevy::ui_widgets::{ActiveDescendant, ListBox, ListItem, ScrollArea};

use crate::ui::render::Theme;
use crate::ui::render::focus::UiKey;
use crate::ui::render::style::{self, TextRole};
use crate::ui::tokens::Tokens;

use super::ListMarker;

/// A row's index within its list.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct RowKey(pub usize);

/// One row's content.
pub struct ListRowSpec {
    /// The primary line.
    pub title: String,
    /// The secondary line (empty for none).
    pub subtitle: String,
}

/// What a list shows.
pub struct ListSpec {
    /// The list's stable key (`palette.results`, `directory.floors`).
    pub key: &'static str,
    /// The rows, in order.
    pub rows: Vec<ListRowSpec>,
    /// The row that starts selected.
    pub active: Option<usize>,
    /// The visible height cap, in logical pixels.
    pub max_height: f32,
}

/// Spawns a list box as a child of `parent`; returns the list and its row entities.
pub fn spawn_list(
    commands: &mut Commands,
    parent: Entity,
    tokens: &Tokens,
    spec: &ListSpec,
) -> (Entity, Vec<Entity>) {
    let list = commands
        .spawn((
            ListBox,
            TabIndex(0),
            ScrollArea,
            ScrollPosition::default(),
            UiKey::new(spec.key),
            ListMarker,
            Node {
                width: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(tokens.space[0]),
                max_height: Val::Px(spec.max_height),
                overflow: Overflow::scroll_y(),
                padding: UiRect::all(Val::Px(tokens.space[0])),
                border: UiRect::all(Val::Px(1.0)),
                border_radius: BorderRadius::all(Val::Px(8.0)),
                ..default()
            },
            BackgroundColor(style::color(tokens.field)),
            BorderColor::all(style::color(tokens.field_border)),
        ))
        .id();
    let mut rows = Vec::with_capacity(spec.rows.len());
    for (index, row) in spec.rows.iter().enumerate() {
        let entity = commands
            .spawn((
                ListItem,
                RowKey(index),
                Node {
                    width: Val::Percent(100.0),
                    flex_direction: FlexDirection::Column,
                    padding: UiRect::axes(Val::Px(tokens.space[1]), Val::Px(tokens.space[0])),
                    border_radius: BorderRadius::all(Val::Px(6.0)),
                    ..default()
                },
                BackgroundColor(style::color(tokens.field)),
            ))
            .id();
        style::spawn_line(commands, entity, tokens, TextRole::Value, row.title.clone());
        if !row.subtitle.is_empty() {
            style::spawn_line(
                commands,
                entity,
                tokens,
                TextRole::Hint,
                row.subtitle.clone(),
            );
        }
        commands.entity(list).add_child(entity);
        rows.push(entity);
    }
    select_row(commands, list, &rows, spec.active);
    commands.entity(parent).add_child(list);
    (list, rows)
}

/// Makes `active` the selected row and the list's active descendant; `None` clears both.
pub fn select_row(commands: &mut Commands, list: Entity, rows: &[Entity], active: Option<usize>) {
    for (index, row) in rows.iter().enumerate() {
        if Some(index) == active {
            commands.entity(*row).insert(Selected);
        } else {
            commands.entity(*row).remove::<Selected>();
        }
    }
    let descendant = active.and_then(|index| rows.get(index).copied());
    commands.entity(list).insert(ActiveDescendant(descendant));
}

/// Gives each row a key (`<prefix>.row.<index>`) so the e2e spec can click the real row.
pub fn key_rows(commands: &mut Commands, rows: &[Entity], prefix: &str) {
    for (index, row) in rows.iter().enumerate() {
        commands
            .entity(*row)
            .insert(UiKey::new(format!("{prefix}.row.{index}")));
    }
}

/// The row index a `RowKey` names.
pub fn row_index(keys: &Query<&RowKey>, entity: Entity) -> Option<usize> {
    keys.get(entity).ok().map(|key| key.0)
}

/// Paints the rows from the active tokens: selected, the list's active (focus) row, hovered.
///
/// The widget tracks a roving active descendant rather than focusing rows; without this the
/// keyboard highlight would be invisible until a row is selected.
pub(crate) fn paint(
    theme: Res<Theme>,
    active: Query<&ActiveDescendant, With<ListBox>>,
    mut rows: Query<
        (Entity, Has<Selected>, Has<Hovered>, &mut BackgroundColor),
        (With<ListItem>, Without<ListBox>),
    >,
) {
    let tokens = &theme.tokens;
    let active_rows: HashSet<Entity> = active.iter().filter_map(|active| active.0).collect();
    for (entity, selected, hovered, mut background) in &mut rows {
        let fill = if selected {
            tokens.button_primary
        } else if active_rows.contains(&entity) {
            style::shade(tokens.field, 2.1)
        } else if hovered {
            style::shade(tokens.field, 1.5)
        } else {
            tokens.field
        };
        background.0 = style::color(fill);
    }
}
