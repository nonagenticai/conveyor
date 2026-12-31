//! Compact, token-based graphics. Every colour and length has a text equivalent.
use super::*;
use crate::ui::tokens::Rgba;

pub(super) fn status(tokens: &Tokens, state: &str) -> Rgba {
    match state {
        "ok" | "succeeded" => tokens.success,
        "running" => tokens.accent_secondary,
        "queued" | "pending" | "waiting_approval" => tokens.sunset,
        "cancelled" | "canceled" | "skipped" => tokens.muted,
        "refused" => tokens.danger,
        _ if state.contains("fail") || state.contains("error") || state == "denied" => {
            tokens.danger
        }
        _ => tokens.ink,
    }
}

pub(in crate::world) fn effect(t: &Tokens, name: &str) -> Rgba {
    match name {
        "read" => t.accent_secondary,
        "write" => t.sunset,
        "spend" => t.accent,
        "destructive" => t.danger,
        _ => t.muted,
    }
}

pub(in crate::world) fn inset(
    commands: &mut Commands,
    parent: Entity,
    t: &Tokens,
    tint: Rgba,
) -> Entity {
    let section = commands
        .spawn((
            Node {
                flex_shrink: 0.,
                border: UiRect::left(px(3.)),
                row_gap: px(4.),
                ..style::panel_node(t, 9.)
            },
            BackgroundColor(style::color(t.field)),
            BorderColor::all(style::color(tint)),
        ))
        .id();
    commands.entity(parent).add_child(section);
    section
}

/// Draw a measured span on a common axis. The origin may lie inside
/// the track for a page of both positive and negative values.
pub(in crate::world) fn bar(
    commands: &mut Commands,
    parent: Entity,
    t: &Tokens,
    color: Rgba,
    origin: f32,
    value: f32,
) {
    let track = commands
        .spawn((
            Node {
                width: percent(100.),
                height: px(5.),
                flex_shrink: 0.,
                border_radius: BorderRadius::all(px(3.)),
                ..default()
            },
            BackgroundColor(style::color(t.panel_border)),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(parent).add_child(track);
    if value != origin {
        let span = commands
            .spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: percent(origin.min(value) * 100.),
                    width: percent((value - origin).abs() * 100.),
                    height: percent(100.),
                    border_radius: BorderRadius::all(px(3.)),
                    ..default()
                },
                BackgroundColor(style::color(color)),
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(track).add_child(span);
    }
    if origin > 0. && origin < 1. {
        let zero = commands
            .spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: percent(origin * 100.),
                    width: px(1.),
                    height: percent(100.),
                    ..default()
                },
                BackgroundColor(style::color(t.ink)),
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(track).add_child(zero);
    }
}

/// Show the neighbouring runs in server order. Equal widths denote distinct
/// runs, not durations or causal edges. Keep at most four direct choices.
pub(super) fn runs(commands: &mut Commands, body: Entity, t: &Tokens, h: &History) {
    if h.runs.len() < 2 {
        return;
    }
    let start = h
        .index
        .saturating_sub(1)
        .min(h.runs.len().saturating_sub(4));
    let strip = row(commands, body, t);
    for (index, run) in h.runs.iter().enumerate().skip(start).take(4) {
        let active = index == h.index;
        let label = match run.status.as_str() {
            "succeeded" => "OK",
            "running" => "Live",
            "waiting_approval" => "Review",
            "queued" => "Queue",
            "failed" => "Failed",
            _ => "Run",
        };
        let tile = control(
            commands,
            strip,
            t,
            &format!("select.{index}"),
            &format!("{}  {label}", index + 1),
        );
        commands.entity(tile).entry::<Node>().and_modify(|mut n| {
            n.flex_grow = 1.;
            n.padding = UiRect::axes(px(4.), px(6.));
        });
        if active {
            commands.entity(tile).insert(ButtonKind::Primary);
        }
        select_run(commands, body, tile, index);
        let event = commands
            .spawn((
                Node {
                    position_type: PositionType::Absolute,
                    bottom: px(3.),
                    width: percent(64.),
                    height: px(3.),
                    border_radius: BorderRadius::all(px(2.)),
                    ..default()
                },
                BackgroundColor(style::color(status(t, &run.status))),
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(tile).add_child(event);
    }
}
