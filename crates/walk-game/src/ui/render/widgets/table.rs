//! Tables (F-UI4): a header row over selectable `ListItem` rows.
//!
//! Bevy UI has no table container; a table is a column of flex rows, each cell a text node with
//! a percentage width — which is also how the JS client lays its tables out. The rows are list
//! items, so the list box's keyboard contract (Up/Down/Home/End, Enter/Space) and the selected
//! state come for free and the destinations' tables behave like every other collection.

use std::sync::Arc;

use bevy::input_focus::tab_navigation::TabIndex;
use bevy::picking::events::PointerClick;
use bevy::prelude::*;
use bevy::ui_widgets::{Activate, ListBox, ListItem, ScrollArea};

use crate::ui::render::Theme;
use crate::ui::render::focus::UiKey;
use crate::ui::render::style::{self, TextRole};
use crate::ui::tokens::Tokens;

use super::TableMarker;
use super::button::{self, ButtonKind, ButtonSpec};
use super::list::RowKey;

/// One column.
pub struct TableColumn {
    /// The header label.
    pub label: String,
    /// The column's width as a percentage of the table.
    pub width: f32,
}

/// One row's cells.
pub struct TableRowSpec {
    /// The cell texts, one per column.
    pub cells: Vec<String>,
}

/// One row's action control.
#[derive(Clone)]
pub struct RowActionCell {
    /// The control's label.
    pub label: String,
    /// The key prefix per cell: the final key is `<key>.<row_index>.<slug>`.
    pub key: String,
    /// The index the row-action callback receives for this control.
    pub action_index: usize,
    /// The per-row key suffix: the final key is `<key>.<row_index>.<slug>`.
    pub slug: String,
}

/// What a table shows.
pub struct TableSpec {
    /// The table's stable key.
    pub key: &'static str,
    /// The columns.
    pub columns: Vec<TableColumn>,
    /// The rows.
    pub rows: Vec<TableRowSpec>,
    /// The row that starts selected.
    pub active: Option<usize>,
    /// The visible height in logical pixels.
    pub height: f32,
    /// The rows' action cells, one control per entry per row; the last column is reserved for them.
    pub row_actions: Vec<RowActionCell>,
    /// Called with (row_index, action_index) when a row's action control is activated.
    pub on_row_action: Option<Arc<dyn Fn(usize, usize) + Send + Sync>>,
}

impl Default for TableSpec {
    fn default() -> Self {
        Self {
            key: "",
            columns: Vec::new(),
            rows: Vec::new(),
            active: None,
            height: 0.0,
            row_actions: Vec::new(),
            on_row_action: None,
        }
    }
}

fn cell(
    commands: &mut Commands,
    parent: Entity,
    tokens: &Tokens,
    width: f32,
    role: TextRole,
    text: &str,
) -> Entity {
    let (size, ink) = style::role_style(tokens, role);
    let entity = commands
        .spawn((
            Text::new(style::ascii(text)),
            TextFont::from_font_size(size),
            TextColor(style::color(ink)),
            TextLayout {
                justify: Justify::Left,
                linebreak: LineBreak::WordOrCharacter,
            },
            Node {
                width: Val::Percent(width),
                ..default()
            },
        ))
        .id();
    commands.entity(parent).add_child(entity);
    entity
}

/// Spawns a table as a child of `parent`; returns the table and its row entities.
pub fn spawn_table(
    commands: &mut Commands,
    parent: Entity,
    tokens: &Tokens,
    spec: &TableSpec,
) -> (Entity, Vec<Entity>) {
    let table = commands
        .spawn((
            ListBox,
            TabIndex(0),
            ScrollArea,
            ScrollPosition::default(),
            UiKey::new(spec.key),
            TableMarker,
            Node {
                width: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(1.0),
                max_height: Val::Px(spec.height),
                overflow: Overflow::scroll_y(),
                border: UiRect::all(Val::Px(1.0)),
                border_radius: BorderRadius::all(Val::Px(8.0)),
                ..default()
            },
            BackgroundColor(style::color(tokens.field)),
            BorderColor::all(style::color(tokens.field_border)),
        ))
        .id();

    let header = commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                flex_direction: FlexDirection::Row,
                padding: UiRect::axes(Val::Px(tokens.space[1]), Val::Px(tokens.space[0])),
                column_gap: Val::Px(tokens.space[1]),
                ..default()
            },
            bevy::ui::IgnoreScroll(BVec2::new(false, true)),
            ZIndex(1),
            BackgroundColor(style::color(style::shade(tokens.field, 1.4))),
        ))
        .id();
    for column in &spec.columns {
        cell(
            commands,
            header,
            tokens,
            column.width,
            TextRole::Eyebrow,
            &column.label,
        );
    }
    if !spec.row_actions.is_empty() {
        // The rows add an action cell, so the header reserves the same column: without it the
        // data columns shrink under headers that still assume the full width.
        let actions_width = spec
            .columns
            .last()
            .map(|column| column.width)
            .unwrap_or(0.0);
        cell(
            commands,
            header,
            tokens,
            actions_width,
            TextRole::Eyebrow,
            "",
        );
    }
    commands.entity(table).add_child(header);

    let mut rows = Vec::with_capacity(spec.rows.len());
    for (index, row) in spec.rows.iter().enumerate() {
        let entity = commands
            .spawn((
                ListItem,
                RowKey(index),
                Node {
                    width: Val::Percent(100.0),
                    flex_direction: FlexDirection::Row,
                    padding: UiRect::axes(Val::Px(tokens.space[1]), Val::Px(tokens.space[0])),
                    column_gap: Val::Px(tokens.space[1]),
                    ..default()
                },
                BackgroundColor(style::color(tokens.field)),
            ))
            .id();
        for (cell_index, value) in row.cells.iter().enumerate() {
            let width = spec
                .columns
                .get(cell_index)
                .map(|column| column.width)
                .unwrap_or(0.0);
            let text = cell(commands, entity, tokens, width, TextRole::Value, value);
            commands.entity(text).insert(UiKey::new(format!(
                "{}.row.{index}.cell.{cell_index}",
                spec.key
            )));
        }
        if !spec.row_actions.is_empty() {
            // The last column is reserved for the action controls; with nowhere to report an
            // activation the cell still occupies the column but stays empty.
            let actions_width = spec
                .columns
                .last()
                .map(|column| column.width)
                .unwrap_or(0.0);
            let actions_cell = commands
                .spawn(Node {
                    width: Val::Percent(actions_width),
                    flex_direction: FlexDirection::Row,
                    column_gap: Val::Px(tokens.space[1]),
                    ..default()
                })
                .id();
            if let Some(on_row_action) = &spec.on_row_action {
                // A click on an action must not also open the row's detail route.
                commands
                    .entity(actions_cell)
                    .observe(|mut click: On<PointerClick>| click.propagate(false));
                for action in &spec.row_actions {
                    let button = button::spawn_button(
                        commands,
                        actions_cell,
                        tokens,
                        &ButtonSpec {
                            key: format!("{}.{index}.{}", action.key, action.slug),
                            label: action.label.clone(),
                            kind: ButtonKind::Ghost,
                        },
                    );
                    let on_row_action = Arc::clone(on_row_action);
                    let action_index = action.action_index;
                    commands
                        .entity(button)
                        .observe(move |_: On<Activate>| on_row_action(index, action_index));
                }
            }
            commands.entity(entity).add_child(actions_cell);
        }
        commands.entity(table).add_child(entity);
        rows.push(entity);
    }
    // The row is addressable, not just its cells: a row that opens a record is clicked as a whole.
    super::list::key_rows(commands, &rows, spec.key);
    super::list::select_row(commands, table, &rows, spec.active);
    commands.entity(parent).add_child(table);
    (table, rows)
}

/// Paints the table's own surface (the rows are painted by the list painter).
pub(crate) fn paint(theme: Res<Theme>, mut tables: Query<&mut BackgroundColor, With<TableMarker>>) {
    for mut background in &mut tables {
        background.0 = style::color(theme.tokens.field);
    }
}
