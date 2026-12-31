//! Compact view controls. Filtering changes only the rendered columns and
//! cards; the board's records and the full set of move targets stay intact.
use super::{
    Activate, ButtonKind, ButtonSpec, Capacity, Checklist, LANE_WIDTH, TextRole, Tokens, UiKey,
    button, screens, style,
};
use bevy::prelude::*;

#[derive(Component, Clone, Copy, PartialEq, Eq)]
enum View {
    All,
    Blocked,
    Mine,
    Unfinished,
    Over,
    Lane(usize),
}

#[derive(Component)]
pub(super) struct Lane {
    pub index: usize,
    pub over: bool,
    pub blocked: bool,
    pub mine: bool,
    pub unfinished: bool,
}

#[derive(Component)]
pub(super) struct Card {
    pub blocked: bool,
    pub mine: bool,
    pub unfinished: bool,
}

fn filter(
    commands: &mut Commands,
    row: Entity,
    tokens: &Tokens,
    key: &str,
    label: String,
    view: View,
) {
    let control = button::spawn_button(
        commands,
        row,
        tokens,
        &ButtonSpec {
            key: format!("dest.board.filter.{key}"),
            label,
            kind: if view == View::All {
                ButtonKind::Primary
            } else {
                ButtonKind::Default
            },
        },
    );
    commands
        .entity(control)
        .insert(view)
        .entry::<Node>()
        .and_modify(|mut node| {
            node.min_height = px(44.);
            node.flex_shrink = 0.;
            node.max_width = percent(100);
        });
    commands.entity(control).observe(
        move |_: On<Activate>,
              mut toggles: Query<(&View, &mut ButtonKind)>,
              mut lanes: Query<(&Lane, &mut Node)>,
              mut cards: Query<(&Card, &mut Node), Without<Lane>>| {
            for (target, mut kind) in &mut toggles {
                *kind = if *target == view {
                    ButtonKind::Primary
                } else {
                    ButtonKind::Default
                };
            }
            for (lane, mut node) in &mut lanes {
                let visible = match view {
                    View::All => true,
                    View::Blocked => lane.blocked,
                    View::Mine => lane.mine,
                    View::Unfinished => lane.unfinished,
                    View::Over => lane.over,
                    View::Lane(index) => lane.index == index,
                };
                node.display = if visible {
                    Display::Flex
                } else {
                    Display::None
                };
                node.width = if matches!(view, View::Lane(_)) {
                    percent(100)
                } else {
                    percent(LANE_WIDTH)
                };
            }
            for (card, mut node) in &mut cards {
                node.display = if (view == View::Blocked && !card.blocked)
                    || (view == View::Mine && !card.mine)
                    || (view == View::Unfinished && !card.unfinished)
                {
                    Display::None
                } else {
                    Display::Flex
                };
            }
        },
    );
}

pub(super) fn row(commands: &mut Commands, parent: Entity, tokens: &Tokens) -> Entity {
    let row = commands
        .spawn(Node {
            flex_wrap: FlexWrap::Wrap,
            row_gap: px(tokens.space[0]),
            ..style::row_node(tokens)
        })
        .id();
    commands.entity(parent).add_child(row);
    row
}

pub(super) fn unfinished(tasks: &Checklist) -> bool {
    tasks.progress.is_some_and(|(done, total)| done < total)
}

/// Aggregate only fully reported checklists on cards in visible board lanes.
/// Card filters use this loaded page. The capacity filter uses server lane totals.
pub(super) fn filters(
    commands: &mut Commands,
    parent: Entity,
    tokens: &Tokens,
    lanes: &[serde_json::Value],
    grouped: &[Vec<(&serde_json::Value, Checklist)>],
    capacities: &[Capacity],
    ready: bool,
) {
    let mut blocked = 0usize;
    let mut assigned = 0usize;
    let mut remaining = 0usize;
    let mut done = 0usize;
    let mut total = 0usize;
    let mut reported = 0usize;
    for (card, tasks) in grouped.iter().flatten() {
        blocked += usize::from(tasks.blocker.is_some());
        assigned += usize::from(mine(card));
        remaining += usize::from(unfinished(tasks));
        if let Some((completed, count)) = tasks.progress {
            done += completed;
            total += count;
            reported += 1;
        }
    }
    if ready && total > 0 {
        let n = grouped.iter().map(Vec::len).sum::<usize>();
        let summary = style::spawn_line(
            commands,
            parent,
            tokens,
            TextRole::Label,
            format!(
                "{done}/{total} tasks complete   ·   Checklists on {reported} of {n} loaded cards"
            ),
        );
        commands.entity(summary).insert((
            UiKey::new("dest.board.checklists"),
            TextColor(style::color(tokens.accent_secondary)),
        ));
        bar(
            commands,
            parent,
            tokens,
            done as f32 / total as f32,
            style::color(tokens.accent_secondary),
        );
    }
    let over_count = capacities
        .iter()
        .copied()
        .filter(|load| over(*load))
        .count();
    let controls = row(commands, parent, tokens);
    filter(
        commands,
        controls,
        tokens,
        "all",
        "All lanes".into(),
        View::All,
    );
    for (key, label, count, view) in [
        ("blocked", "Blocked", blocked, View::Blocked),
        ("mine", "My cards", assigned, View::Mine),
        ("over", "Over WIP", over_count, View::Over),
        (
            "unfinished",
            "Cards with open tasks",
            remaining,
            View::Unfinished,
        ),
    ] {
        if count > 0 {
            filter(
                commands,
                controls,
                tokens,
                key,
                format!("{label} · {count}"),
                view,
            );
        }
    }
    for (index, lane) in lanes.iter().enumerate() {
        let id = screens::row_id(lane);
        let name = screens::row_name(lane);
        let label = match capacities[index].cards {
            Some(n) => format!("{name} · {n}"),
            None => name,
        };
        filter(
            commands,
            controls,
            tokens,
            &format!("lane.{id}"),
            label,
            View::Lane(index),
        );
    }
}

pub(in crate::destinations) fn bar(
    commands: &mut Commands,
    parent: Entity,
    tokens: &Tokens,
    ratio: f32,
    ink: Color,
) {
    let track = commands
        .spawn((
            Node {
                width: percent(100),
                height: px(6.),
                flex_shrink: 0.,
                border_radius: BorderRadius::all(px(3.)),
                ..default()
            },
            BackgroundColor(style::color(tokens.panel_border)),
            Pickable::IGNORE,
        ))
        .id();
    let fill = commands
        .spawn((
            Node {
                width: percent(100. * ratio.clamp(0., 1.)),
                height: percent(100),
                border_radius: BorderRadius::all(px(3.)),
                ..default()
            },
            BackgroundColor(ink),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(track).add_child(fill);
    commands.entity(parent).add_child(track);
}

pub(super) fn capacity(
    commands: &mut Commands,
    parent: Entity,
    tokens: &Tokens,
    id: &str,
    load: Capacity,
) {
    let label = style::spawn_line(commands, parent, tokens, TextRole::Body, load.label());
    commands
        .entity(label)
        .insert(UiKey::new(format!("dest.board.capacity.{id}")));
    if let (Some(n), Some(limit)) = (load.cards, load.limit) {
        let ink = style::color(match n.cmp(&limit) {
            std::cmp::Ordering::Greater => tokens.danger,
            std::cmp::Ordering::Equal => tokens.sunset,
            std::cmp::Ordering::Less => tokens.accent_secondary,
        });
        commands.entity(label).insert(TextColor(ink));
        if limit > 0 {
            bar(commands, parent, tokens, n as f32 / limit as f32, ink);
        }
    }
}

pub(super) fn checklist(
    commands: &mut Commands,
    parent: Entity,
    tokens: &Tokens,
    id: &str,
    tasks: &Checklist,
) {
    if let Some((done, total)) = tasks.progress {
        let line = style::spawn_line(
            commands,
            parent,
            tokens,
            TextRole::Hint,
            format!("{done}/{total} tasks complete"),
        );
        commands
            .entity(line)
            .insert(UiKey::new(format!("dest.board.progress.{id}")));
        bar(
            commands,
            parent,
            tokens,
            done as f32 / total as f32,
            style::color(tokens.accent_secondary),
        );
    }
    if let Some(reason) = &tasks.blocker {
        let label = if reason.is_empty() {
            "Blocked".into()
        } else {
            format!("Blocked · {reason}")
        };
        let line = style::spawn_line(commands, parent, tokens, TextRole::Body, label);
        commands.entity(line).insert((
            UiKey::new(format!("dest.board.blocker.{id}")),
            TextColor(style::color(tokens.danger)),
            TextLayout {
                linebreak: LineBreak::WordOrCharacter,
                ..default()
            },
        ));
    }
}

pub(super) fn over(load: Capacity) -> bool {
    matches!((load.cards,load.limit),(Some(n),Some(limit)) if n>limit)
}

pub(super) fn mine(card: &serde_json::Value) -> bool {
    !crate::destinations::state::is_demo()
        && card
            .get("assignee_id")
            .and_then(serde_json::Value::as_str)
            .is_some_and(|id| {
                crate::platform::runtime::session_key().is_some_and(|(_, user)| user == id)
            })
}

pub(super) fn assignment(
    commands: &mut Commands,
    parent: Entity,
    t: &Tokens,
    card: &serde_json::Value,
    id: &str,
) {
    let mut parts = Vec::new();
    if let Some(user) = card["assignee_id"].as_str().filter(|s| !s.is_empty()) {
        let label = if mine(card) {
            "You".to_string()
        } else if let Some(name) = crate::destinations::population::staffing_snapshot().member(user)
            && !crate::destinations::state::is_demo()
        {
            name.to_owned()
        } else {
            format!("User {}", crate::model::messages::short_id(user))
        };
        parts.push(label);
    }
    if let Some(job) = card["job_binding_id"].as_str().filter(|s| !s.is_empty()) {
        parts.push(format!("Binding {}", crate::model::messages::short_id(job)));
    }
    if let Some(date) = card["due_at"].as_str().and_then(|s| s.get(..10)) {
        parts.push(format!("Due {date}"));
    }
    if !parts.is_empty() {
        let label = style::spawn_line(commands, parent, t, TextRole::Label, parts.join("   /   "));
        commands.entity(label).insert((
            UiKey::new(format!("dest.board.assignment.{id}")),
            TextColor(style::color(t.accent_secondary)),
        ));
    }
}

pub(super) fn open_card(commands: &mut Commands, parent: Entity, t: &Tokens, id: &str) {
    if !crate::model::population::safe_record_id(id) || crate::destinations::state::is_demo() {
        return;
    }
    let button = button::spawn_button(
        commands,
        parent,
        t,
        &ButtonSpec {
            key: format!("dest.board.open.{id}"),
            label: "Inspect".into(),
            kind: ButtonKind::Default,
        },
    );
    let path = format!("/card/{id}");
    commands.entity(button).observe(move |_: On<Activate>| {
        use crate::platform::{route::Route, runtime};
        let now = runtime::route_now();
        runtime::write_route(Route {
            level: now.level,
            room: None,
            scope: now.scope,
            dest: Some(path.clone()),
        });
    });
}
