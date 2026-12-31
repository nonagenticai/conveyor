//! Present a catalog table as labelled, keyboard-selectable records on a
//! narrow viewport. The same row index drives every action and route.
use super::{
    ButtonKind, ButtonSpec, TextRole, Tokens, UiKey, button, list, overview, screens, style, table,
};
use crate::ui::render::widgets::TableMarker;
use bevy::{
    input_focus::tab_navigation::TabIndex,
    picking::events::PointerClick,
    prelude::*,
    ui_widgets::{Activate, ListBox, ListItem, ScrollArea},
};
use std::sync::Arc;

pub(super) fn columns(read: &screens::ReadSpec) -> Vec<table::TableColumn> {
    let weight = |column: &screens::Column| match column.key.rsplit('.').next() {
        Some("title" | "name" | "label" | "description" | "summary") => 1.65,
        Some("version" | "tier" | "count" | "rank") => 0.72,
        _ => 1.,
    };
    let total: f32 = read.columns.iter().map(weight).sum();
    read.columns
        .iter()
        .map(|column| table::TableColumn {
            label: column.label.clone(),
            width: weight(column) / total * 100.,
        })
        .collect()
}

pub(super) fn spawn(
    commands: &mut Commands,
    parent: Entity,
    t: &Tokens,
    spec: &table::TableSpec,
    compact: bool,
) -> (Entity, Vec<Entity>) {
    if !compact {
        let (table, rows) = table::spawn_table(commands, parent, t, spec);
        for &row in &rows {
            commands.entity(row).entry::<Node>().and_modify(|mut n| {
                n.min_height = px(38.);
                n.flex_shrink = 0.;
                n.align_items = AlignItems::Center;
            });
        }
        return (table, rows);
    }
    let table = commands
        .spawn((
            ListBox,
            TableMarker,
            TabIndex(0),
            UiKey::new(spec.key),
            ScrollArea,
            ScrollPosition::default(),
            Node {
                width: percent(100.),
                flex_direction: FlexDirection::Column,
                row_gap: px(t.space[1]),
                max_height: px(360.),
                overflow: Overflow::scroll_y(),
                flex_shrink: 0.,
                ..default()
            },
            BackgroundColor(style::color(t.field)),
        ))
        .id();
    commands.entity(parent).add_child(table);
    let mut rows = Vec::with_capacity(spec.rows.len());
    for (index, record) in spec.rows.iter().enumerate() {
        let row = commands
            .spawn((
                ListItem,
                list::RowKey(index),
                Node {
                    flex_shrink: 0.,
                    ..style::panel_node(t, t.space[1])
                },
                BorderColor::all(style::color(t.panel_border)),
                BackgroundColor(style::color(t.field)),
            ))
            .id();
        commands.entity(table).add_child(row);
        rows.push(row);
        for (i, (column, value)) in spec.columns.iter().zip(&record.cells).enumerate() {
            let pair = commands
                .spawn(Node {
                    width: percent(100.),
                    flex_wrap: FlexWrap::Wrap,
                    column_gap: px(t.space[1]),
                    ..default()
                })
                .id();
            commands.entity(row).add_child(pair);
            let name = style::spawn_line(commands, pair, t, TextRole::Hint, &column.label);
            commands.entity(name).insert(Node {
                width: px(84.),
                max_width: percent(100.),
                ..default()
            });
            let cell = style::spawn_line(commands, pair, t, TextRole::Value, value);
            commands.entity(cell).insert((
                UiKey::new(format!("{}.row.{index}.cell.{i}", spec.key)),
                TextLayout {
                    linebreak: LineBreak::WordOrCharacter,
                    ..default()
                },
                Node {
                    min_width: px(0.),
                    flex_basis: px(130.),
                    flex_grow: 1.,
                    ..default()
                },
            ));
        }
        if let Some(callback) = &spec.on_row_action
            && !spec.row_actions.is_empty()
        {
            let actions = commands.spawn(overview::wrapping_row(t)).id();
            commands.entity(row).add_child(actions);
            // A tap on an action must not also open the row's detail route.
            commands
                .entity(actions)
                .observe(|mut click: On<PointerClick>| click.propagate(false));
            for action in &spec.row_actions {
                let button = button::spawn_button(
                    commands,
                    actions,
                    t,
                    &ButtonSpec {
                        key: format!("{}.{index}.{}", action.key, action.slug),
                        label: action.label.clone(),
                        kind: ButtonKind::Default,
                    },
                );
                let invoke = Arc::clone(callback);
                let action_index = action.action_index;
                commands
                    .entity(button)
                    .entry::<Node>()
                    .and_modify(|mut n| n.min_height = px(44.));
                commands
                    .entity(button)
                    .observe(move |_: On<Activate>| invoke(index, action_index));
            }
        }
    }
    list::key_rows(commands, &rows, spec.key);
    list::select_row(commands, table, &rows, spec.active);
    (table, rows)
}
