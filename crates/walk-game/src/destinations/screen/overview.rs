//! Compact summaries of the responses already on the current screen.
//! Counts are per response. Adding rows across unrelated reads double-counts
//! entities and confuses list results with their individual detail records.
use super::{ButtonKind, ButtonSpec, MAX_ROWS, button, list};
use super::{ReadStatus, TextRole, Tokens, UiKey, screens, state, style};
use crate::ui::tokens::Rgba;
use bevy::{prelude::*, ui::InteractionDisabled, ui_widgets::Activate};
use serde_json::Value;
use std::collections::BTreeMap;

pub(in crate::destinations) fn card(
    commands: &mut Commands,
    parent: Entity,
    t: &Tokens,
    tint: Rgba,
) -> Entity {
    let card = commands
        .spawn((
            Node {
                flex_shrink: 0.,
                border: UiRect {
                    left: px(3.),
                    ..UiRect::all(px(1.))
                },
                ..style::panel_node(t, t.space[1])
            },
            BackgroundColor(style::color(t.wood)),
            BorderColor {
                left: style::color(tint),
                ..BorderColor::all(style::color(t.panel_border))
            },
        ))
        .id();
    commands.entity(parent).add_child(card);
    card
}

pub(super) fn wrapping_row(t: &Tokens) -> Node {
    Node {
        flex_shrink: 0.,
        flex_wrap: FlexWrap::Wrap,
        row_gap: px(t.space[0]),
        ..style::row_node(t)
    }
}

fn caption(commands: &mut Commands, parent: Entity, t: &Tokens, text: &str, tint: Rgba) -> Entity {
    let label = style::spawn_line(commands, parent, t, TextRole::Subtitle, text);
    commands.entity(label).insert((
        TextColor(style::color(tint)),
        TextLayout {
            linebreak: LineBreak::WordOrCharacter,
            ..default()
        },
        Node {
            // Give wrapped captions a usable basis before the first font measurement.
            flex_basis: px((text.chars().count() as f32 * 9.0 + 8.0).min(360.)),
            min_width: px(0.),
            max_width: percent(100.),
            ..default()
        },
    ));
    label
}

pub(super) fn read_card(
    commands: &mut Commands,
    parent: Entity,
    t: &Tokens,
    index: usize,
    title: &str,
    status: &ReadStatus,
) -> Entity {
    let (label, tint) = match status {
        ReadStatus::Idle => ("Waiting".to_owned(), t.muted),
        ReadStatus::Loading => ("Loading".to_owned(), t.sunset),
        ReadStatus::Denied => ("Restricted".to_owned(), t.sunset),
        ReadStatus::Failed(_) => ("Unavailable".to_owned(), t.danger),
        ReadStatus::Ready(value) => {
            let count = screens::rows(value).len();
            let noun = if count == 1 { "row" } else { "rows" };
            (
                format!("{count} {noun}"),
                if count == 0 {
                    t.muted
                } else {
                    t.accent_secondary
                },
            )
        }
    };
    let block = card(commands, parent, t, tint);
    commands
        .entity(block)
        .insert(UiKey::new(format!("dest.read.{index}")));
    let heading = commands
        .spawn(Node {
            justify_content: JustifyContent::SpaceBetween,
            ..wrapping_row(t)
        })
        .id();
    commands.entity(block).add_child(heading);
    caption(commands, heading, t, title, t.ink);
    let status = caption(commands, heading, t, &label, tint);
    commands
        .entity(status)
        .insert(UiKey::new(format!("dest.read.{index}.status")));
    block
}

/// The destination can render many related sources, each with its own grants.
/// A ready, empty response still counts as a successful read.
pub(super) fn sources(commands: &mut Commands, parent: Entity, t: &Tokens) {
    let [ready, pending, denied, failed] = state::with(|state| {
        let mut counts = [0_usize; 4];
        for read in &state.reads {
            let i = match read {
                ReadStatus::Ready(_) => 0,
                ReadStatus::Loading | ReadStatus::Idle => 1,
                ReadStatus::Denied => 2,
                ReadStatus::Failed(_) => 3,
            };
            counts[i] += 1;
        }
        counts
    });
    let total = ready + pending + denied + failed;
    if total < 2 {
        return;
    }
    // One segment per response state, with matching text for players
    // who cannot distinguish colour. No aggregate count of unrelated rows.
    let strip = commands
        .spawn(Node {
            width: percent(100.),
            height: px(5.),
            flex_shrink: 0.,
            overflow: Overflow::clip(),
            border_radius: BorderRadius::all(px(3.)),
            ..default()
        })
        .id();
    commands.entity(parent).add_child(strip);
    for (count, tint) in [
        (ready, t.accent_secondary),
        (pending, t.muted),
        (denied, t.sunset),
        (failed, t.danger),
    ] {
        if count == 0 {
            continue;
        }
        let segment = commands
            .spawn((
                Node {
                    flex_grow: count as f32,
                    flex_basis: px(0.),
                    ..default()
                },
                BackgroundColor(style::color(tint)),
            ))
            .id();
        commands.entity(strip).add_child(segment);
    }
    let row = commands.spawn(wrapping_row(t)).id();
    commands.entity(parent).add_child(row);
    let count = caption(
        commands,
        row,
        t,
        &format!("{ready} of {total} workstation sources loaded"),
        t.accent_secondary,
    );
    commands.entity(count).insert(UiKey::new("dest.sources"));
    for (n, name, tint) in [
        (pending, "pending", t.muted),
        (denied, "restricted", t.sunset),
        (failed, "unavailable", t.danger),
    ] {
        if n > 0 {
            caption(commands, row, t, &format!("{n} {name}"), tint);
        }
    }
}

/// Pick only a dimension already visible in this table. Never inspect a
/// hidden payload field or infer missing state from the other cells.
fn dimension<'a>(
    read: &'a screens::ReadSpec,
    rows: &[&Value],
) -> Option<(&'a screens::Column, BTreeMap<String, Vec<usize>>)> {
    for name in [
        "status",
        "state",
        "stage",
        "kind",
        "phase_code",
        "category",
        "tier",
    ] {
        let Some(column) = read
            .columns
            .iter()
            .find(|c| c.key.rsplit('.').next() == Some(name))
        else {
            continue;
        };
        let mut groups = BTreeMap::<String, Vec<usize>>::new();
        for (i, row) in rows.iter().take(MAX_ROWS).enumerate() {
            let label = match screens::row_value(row, &column.key) {
                Some(Value::String(text)) => text.trim().to_owned(),
                Some(Value::Number(_) | Value::Bool(_)) => screens::cell(row, &column.key),
                _ => String::new(),
            };
            groups.entry(label).or_default().push(i);
        }
        if groups.len() > 1 {
            return Some((column, groups));
        }
    }
    None
}

/// Keep the table's existing cells and indices. A filter may remove the
/// first ten rows, but an action on the eleventh must still address row 10.
pub(super) struct Filter {
    button: Entity,
    matching: Vec<usize>,
}

pub(super) fn bind_filters(
    commands: &mut Commands,
    filters: Vec<Filter>,
    table: Entity,
    rows: &[Entity],
) {
    if filters.is_empty() {
        return;
    }
    let buttons: Vec<_> = filters.iter().map(|f| f.button).collect();
    for filter in filters {
        let controls = buttons.clone();
        let rows = rows.to_vec();
        commands.entity(filter.button).observe(
            move |_: On<Activate>,
                  mut commands: Commands,
                  mut kinds: Query<&mut ButtonKind>,
                  mut nodes: Query<&mut Node>,
                  mut scrolls: Query<&mut ScrollPosition>| {
                for &control in &controls {
                    if let Ok(mut kind) = kinds.get_mut(control) {
                        *kind = if control == filter.button {
                            ButtonKind::Primary
                        } else {
                            ButtonKind::Default
                        };
                    }
                }
                for (i, &row) in rows.iter().enumerate() {
                    let Ok(mut node) = nodes.get_mut(row) else {
                        continue;
                    };
                    if filter.matching.contains(&i) {
                        node.display = Display::Flex;
                        commands.entity(row).remove::<InteractionDisabled>();
                    } else {
                        node.display = Display::None;
                        commands.entity(row).insert(InteractionDisabled);
                    }
                }
                list::select_row(&mut commands, table, &rows, None);
                if let Ok(mut scroll) = scrolls.get_mut(table) {
                    scroll.0.y = 0.;
                }
            },
        );
    }
}

fn chip(
    commands: &mut Commands,
    parent: Entity,
    t: &Tokens,
    key: String,
    label: String,
    tint: Option<Rgba>,
) -> Entity {
    let control = button::spawn_button(
        commands,
        parent,
        t,
        &ButtonSpec {
            key,
            label,
            kind: if tint.is_none() {
                ButtonKind::Primary
            } else {
                ButtonKind::Default
            },
        },
    );
    commands
        .entity(control)
        .entry::<Node>()
        .and_modify(|mut n| {
            n.min_height = px(44.);
            n.max_width = percent(100.);
            n.padding = UiRect::all(px(8.));
            n.column_gap = px(6.);
        });
    if let Some(tint) = tint {
        let swatch = commands
            .spawn((
                Pickable::IGNORE,
                Node {
                    width: px(8.),
                    height: px(8.),
                    flex_shrink: 0.,
                    border_radius: BorderRadius::all(px(4.)),
                    ..default()
                },
                BackgroundColor(style::color(tint)),
            ))
            .id();
        commands.entity(control).add_child(swatch);
    }
    control
}

/// The legend filters the rendered page, never a hidden or unloaded row.
/// Cap the number of categories so a varied server vocabulary stays legible.
pub(super) fn distribution(
    commands: &mut Commands,
    parent: Entity,
    t: &Tokens,
    index: usize,
    read: &screens::ReadSpec,
    rows: &[&Value],
) -> Vec<Filter> {
    let Some((column, groups)) = dimension(read, rows) else {
        return Vec::new();
    };
    let mut groups: Vec<_> = groups.into_iter().collect();
    groups.sort_by_key(|(_, ids)| std::cmp::Reverse(ids.len()));
    if groups.len() > 5 {
        let remaining = groups.drain(4..).flat_map(|(_, ids)| ids).collect();
        groups.push(("Other values".to_owned(), remaining));
    }
    let legend = commands.spawn(wrapping_row(t)).id();
    let track = commands
        .spawn((
            Pickable::IGNORE,
            Node {
                width: percent(100.),
                height: px(6.),
                flex_shrink: 0.,
                overflow: Overflow::clip(),
                border_radius: BorderRadius::all(px(3.)),
                ..default()
            },
            UiKey::new(format!("dest.read.{index}.distribution")),
        ))
        .id();
    commands.entity(parent).add_children(&[track, legend]);
    let title = if rows.len() > MAX_ROWS {
        format!("{} · first {MAX_ROWS}", column.label)
    } else {
        column.label.clone()
    };
    caption(commands, legend, t, &title, t.muted);
    let total = rows.len().min(MAX_ROWS);
    let mut filters = vec![Filter {
        button: chip(
            commands,
            legend,
            t,
            format!("dest.read.{index}.group.all"),
            format!("All  {total}"),
            None,
        ),
        matching: (0..total).collect(),
    }];
    let colours = [
        t.accent_secondary,
        t.sunset,
        t.accent,
        t.success,
        t.parchment,
    ];
    for (i, (name, matching)) in groups.into_iter().enumerate() {
        let color = colours[i];
        let count = matching.len();
        let segment = commands
            .spawn((
                Pickable::IGNORE,
                Node {
                    flex_basis: px(0.),
                    flex_grow: count as f32,
                    height: percent(100.),
                    ..default()
                },
                BackgroundColor(style::color(color)),
            ))
            .id();
        commands.entity(track).add_child(segment);
        let name = if name.is_empty() {
            "Unspecified"
        } else {
            name.as_str()
        };
        let button = chip(
            commands,
            legend,
            t,
            format!("dest.read.{index}.group.{i}"),
            format!("{}  {count}", name.replace('_', " ")),
            Some(color),
        );
        filters.push(Filter { button, matching });
    }
    filters
}
