//! The Board flow panel (#3676 BGG.22–23).
//!
//! Draws the Board screen's flow beside its lanes and cards: each lane's server WIP limit
//! against its card count, the flow summary from `metrics.flow`, the blocked cards, the board's
//! coach queue items with an Improve link, and the board's collaboration threads. Every read is
//! shown in its honest state — loading, denied, empty, or the server's refusal verbatim — and a
//! denied or failed read never hides the granted sections.

use bevy::prelude::*;
use bevy::ui_widgets::Activate;
use serde_json::Value;

use crate::destinations::state::{self, ReadStatus};
use crate::model::board_flow::{self, BoardRow};
use crate::platform::route::Route;
use crate::platform::runtime;
use crate::ui::render::focus::UiKey;
use crate::ui::render::style::{self, TextRole};
use crate::ui::render::widgets::button::{self, ButtonKind, ButtonSpec};
use crate::ui::tokens::Tokens;

/// Read indices of `/board/:board_id` in `data/screens.json`: the board section's board view (0)
/// and cards page (1), then the legacy reads added by #3676.
const CARDS: usize = 1;
const LANES: usize = 2;
const FLOW: usize = 3;
const COACH: usize = 4;
const MESSAGES: usize = 5;

/// The most rows a panel section draws; the reads stay whole in the model and on the server.
const MAX_ROWS: usize = 20;

/// Draws the Board flow panel from the screen's settled reads.
pub(super) fn spawn(commands: &mut Commands, parent: Entity, tokens: &Tokens) {
    style::spawn_line(commands, parent, tokens, TextRole::Label, "Board flow");
    let panel = commands
        .spawn(Node {
            width: Val::Percent(100.0),
            flex_direction: FlexDirection::Column,
            row_gap: Val::Px(tokens.space[0]),
            ..default()
        })
        .id();
    commands.entity(parent).add_child(panel);

    section(
        commands,
        panel,
        tokens,
        "Lane WIP policy",
        "board.policy",
        LANES,
        board_flow::lane_rows,
    );
    section(
        commands,
        panel,
        tokens,
        "Flow summary",
        "board.flow",
        FLOW,
        board_flow::flow_rows,
    );
    section(
        commands,
        panel,
        tokens,
        "Blocked cards",
        "board.blocked",
        CARDS,
        board_flow::blocked_rows,
    );
    heading(commands, panel, tokens, "Coach queue");
    coach_status(commands, panel, tokens);
    heading(commands, panel, tokens, "Collaboration");
    collab_status(commands, panel, tokens);
}

fn heading(commands: &mut Commands, parent: Entity, tokens: &Tokens, text: &str) {
    style::spawn_line(commands, parent, tokens, TextRole::Subtitle, text);
}

fn section(
    commands: &mut Commands,
    parent: Entity,
    tokens: &Tokens,
    title: &str,
    key: &str,
    index: usize,
    parse: fn(&Value) -> Vec<BoardRow>,
) {
    heading(commands, parent, tokens, title);
    rows_status(commands, parent, tokens, key, index, parse);
}

fn rows_status(
    commands: &mut Commands,
    parent: Entity,
    tokens: &Tokens,
    key: &str,
    index: usize,
    parse: fn(&Value) -> Vec<BoardRow>,
) {
    match state::read_status(index) {
        ReadStatus::Idle | ReadStatus::Loading => {
            line(
                commands,
                parent,
                tokens,
                &format!("{key}.loading"),
                "Reading…",
            );
        }
        ReadStatus::Denied => {
            line(
                commands,
                parent,
                tokens,
                &format!("{key}.denied"),
                "Not granted for this role.",
            );
        }
        ReadStatus::Failed(problem) => {
            line(commands, parent, tokens, &format!("{key}.problem"), problem);
        }
        ReadStatus::Ready(value) => {
            let rows = parse(&value);
            if rows.is_empty() {
                line(commands, parent, tokens, &format!("{key}.empty"), "None.");
            } else {
                let grid = commands
                    .spawn(Node {
                        flex_wrap: FlexWrap::Wrap,
                        align_items: AlignItems::Stretch,
                        flex_shrink: 0.,
                        row_gap: px(tokens.space[1]),
                        ..style::row_node(tokens)
                    })
                    .id();
                commands.entity(parent).add_child(grid);
                for (row_index, row) in rows.iter().take(MAX_ROWS).enumerate() {
                    let tint = style::color(
                        if key == "board.blocked" || row.detail.ends_with(" - over limit") {
                            tokens.danger
                        } else if row.detail.starts_with("not computed") {
                            tokens.muted
                        } else if key == "board.policy" {
                            tokens.sunset
                        } else {
                            tokens.accent_secondary
                        },
                    );
                    let tile = commands
                        .spawn((
                            Node {
                                flex_grow: 1.,
                                flex_basis: px(215.),
                                min_width: px(0.),
                                max_width: percent(100.),
                                flex_direction: FlexDirection::Column,
                                padding: UiRect::all(px(tokens.space[1])),
                                border: UiRect::left(px(3.)),
                                row_gap: px(tokens.space[1]),
                                ..default()
                            },
                            BackgroundColor(style::color(tokens.field)),
                            BorderColor::all(tint),
                        ))
                        .id();
                    commands.entity(grid).add_child(tile);
                    let e = line(
                        commands,
                        tile,
                        tokens,
                        &format!("{key}.{row_index}"),
                        row.line(),
                    );
                    commands.entity(e).insert(TextLayout {
                        linebreak: LineBreak::WordOrCharacter,
                        ..default()
                    });
                    let metric = match row.label.as_str() {
                        "Flow efficiency" => Some("flow_efficiency"),
                        "Rework" => Some("rework_rate"),
                        _ => None,
                    };
                    if key == "board.flow"
                        && let Some(metric) = metric
                        && let Some(ratio) =
                            value[metric].as_f64().filter(|v| (0.0..=1.0).contains(v))
                    {
                        super::board::overview::bar(commands, tile, tokens, ratio as f32, tint);
                    }
                }
                if rows.len() > MAX_ROWS {
                    style::spawn_line(
                        commands,
                        parent,
                        tokens,
                        TextRole::Hint,
                        format!("Showing {MAX_ROWS} of {} loaded", rows.len()),
                    );
                }
            }
        }
    }
}

/// The coach queue items scoped to the board's cards, with an Improve link on each.
fn coach_status(commands: &mut Commands, parent: Entity, tokens: &Tokens) {
    let key = "board.coach";
    match state::read_status(COACH) {
        ReadStatus::Idle | ReadStatus::Loading => {
            line(
                commands,
                parent,
                tokens,
                &format!("{key}.loading"),
                "Reading…",
            );
        }
        ReadStatus::Denied => {
            line(
                commands,
                parent,
                tokens,
                &format!("{key}.denied"),
                "Not granted for this role.",
            );
        }
        ReadStatus::Failed(problem) => {
            line(commands, parent, tokens, &format!("{key}.problem"), problem);
        }
        ReadStatus::Ready(queue) => match state::read_status(CARDS) {
            ReadStatus::Ready(cards) => {
                let rows = board_flow::coach_rows(&queue, &cards);
                if rows.is_empty() {
                    line(commands, parent, tokens, &format!("{key}.empty"), "None.");
                    return;
                }
                for (row_index, row) in rows.iter().take(MAX_ROWS).enumerate() {
                    line(
                        commands,
                        parent,
                        tokens,
                        &format!("{key}.{row_index}"),
                        row.line(),
                    );
                    let open = button::spawn_button(
                        commands,
                        parent,
                        tokens,
                        &ButtonSpec {
                            key: format!("{key}.open.{row_index}"),
                            label: "Open in Improve".to_string(),
                            kind: ButtonKind::Ghost,
                        },
                    );
                    commands.entity(open).observe(|_: On<Activate>| {
                        let route = runtime::route_now();
                        runtime::write_route(Route {
                            level: route.level,
                            room: None,
                            scope: route.scope,
                            dest: Some("/improve".to_string()),
                        });
                    });
                }
            }
            _ => {
                line(
                    commands,
                    parent,
                    tokens,
                    &format!("{key}.unscoped"),
                    "The board cards are not loaded; the coach queue cannot be scoped to this board.",
                );
            }
        },
    }
}

/// The collaboration threads whose subject is a card on this board.
fn collab_status(commands: &mut Commands, parent: Entity, tokens: &Tokens) {
    let key = "board.collab";
    match state::read_status(MESSAGES) {
        ReadStatus::Idle | ReadStatus::Loading => {
            line(
                commands,
                parent,
                tokens,
                &format!("{key}.loading"),
                "Reading…",
            );
        }
        ReadStatus::Denied => {
            line(
                commands,
                parent,
                tokens,
                &format!("{key}.denied"),
                "Not granted for this role.",
            );
        }
        ReadStatus::Failed(problem) => {
            line(commands, parent, tokens, &format!("{key}.problem"), problem);
        }
        ReadStatus::Ready(messages) => match state::read_status(CARDS) {
            ReadStatus::Ready(cards) => {
                let rows = board_flow::collab_rows(&messages, &cards);
                if rows.is_empty() {
                    line(commands, parent, tokens, &format!("{key}.empty"), "None.");
                    return;
                }
                for (row_index, row) in rows.iter().take(MAX_ROWS).enumerate() {
                    line(
                        commands,
                        parent,
                        tokens,
                        &format!("{key}.{row_index}"),
                        row.line(),
                    );
                }
            }
            _ => {
                line(
                    commands,
                    parent,
                    tokens,
                    &format!("{key}.unscoped"),
                    "The board cards are not loaded; the collaboration threads cannot be scoped to this board.",
                );
            }
        },
    }
}

fn line(
    commands: &mut Commands,
    parent: Entity,
    tokens: &Tokens,
    key: &str,
    text: impl Into<String>,
) -> Entity {
    let entity = style::spawn_line(commands, parent, tokens, TextRole::Body, text);
    commands.entity(entity).insert(UiKey::new(key));
    entity
}
