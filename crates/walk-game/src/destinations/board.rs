//! The board section (D1, #1387): the conveyor's lanes and cards as a real work surface.
//!
//! The section draws the board view's lanes as columns and the cards page's rows under their
//! lane, with each card's versioned actions (Edit, Move, Archive) and each lane's own. A move
//! is a lane picker — the JS client's own move is a sheet, not a drag — and an archive is a
//! destructive sheet that refuses an empty approval id before any request is sent. The sheet's
//! submit is consumed by [`crate::destinations::plugin`] and sent through the platform bridge;
//! the outcome line is painted in place, so a refusal keeps the typed values on screen.
//!
//! Every state the issue names is rendered honestly: the board's own read failure verbatim, a
//! lane with no card named (never a silent gap), and an action the manifest does not grant
//! drawn as no control at all.

pub(super) mod overview;

use std::collections::BTreeMap;

use bevy::prelude::*;
use bevy::ui_widgets::Activate;

use crate::destinations::screen;
use crate::destinations::screens::{self, ActionSpec, BoardSpec};
use crate::destinations::state::{self, DescribeStatus, ReadStatus};
use crate::model::board_flow::{self, Capacity, Checklist};
use crate::platform::runtime;
use crate::ui::render::focus::UiKey;
use crate::ui::render::style::{self, TextRole};
use crate::ui::render::widgets::button::{self, ButtonKind, ButtonSpec};
use crate::ui::render::widgets::form::{self, FormSpec, Forms};
use crate::ui::tokens::Tokens;

/// The lane columns' width (two or three lanes per row at the panel's width).
const LANE_WIDTH: f32 = 30.0;

/// The board section's keyed root.
#[allow(clippy::too_many_arguments)]
pub(in crate::destinations) fn spawn_board(
    commands: &mut Commands,
    root: Entity,
    tokens: &Tokens,
    forms: &mut Forms,
    preserved: &screen::Preserved,
    spec: &BoardSpec,
    board_index: usize,
    cards_index: usize,
) {
    let block = commands
        .spawn((
            UiKey::new("dest.board"),
            Node {
                width: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(tokens.space[1]),
                ..default()
            },
        ))
        .id();
    commands.entity(root).add_child(block);

    let board = match state::read_status(board_index) {
        ReadStatus::Idle | ReadStatus::Loading => {
            style::spawn_line(
                commands,
                block,
                tokens,
                TextRole::Hint,
                "reading the board…",
            );
            return;
        }
        ReadStatus::Denied => {
            style::spawn_line(
                commands,
                block,
                tokens,
                TextRole::Hint,
                "Your role cannot read this board.",
            );
            return;
        }
        ReadStatus::Failed(message) => {
            style::spawn_line(commands, block, tokens, TextRole::Body, message);
            return;
        }
        ReadStatus::Ready(board) => board,
    };
    let (cards, unavailable) = match state::read_status(cards_index) {
        ReadStatus::Ready(page) => (page, None),
        ReadStatus::Failed(message) => {
            style::spawn_line(commands, block, tokens, TextRole::Body, message);
            (serde_json::Value::Null, Some("Cards unavailable."))
        }
        ReadStatus::Denied => (
            serde_json::Value::Null,
            Some("Your role cannot read cards."),
        ),
        _ => (serde_json::Value::Null, Some("Loading cards...")),
    };
    let lanes = screens::lanes(&board, spec);
    if lanes.is_empty() {
        style::spawn_line(
            commands,
            block,
            tokens,
            TextRole::Hint,
            "No lanes on this board.",
        );
        return;
    }
    // screens::lanes unwraps each list in source order. The wrapper carries
    // the total count, which can exceed the number in the loaded cards page.
    let capacities: Vec<_> = board
        .get(spec.lanes_key.as_str())
        .and_then(serde_json::Value::as_array)
        .into_iter()
        .flatten()
        .map(Capacity::from_entry)
        .collect();
    let rows = screens::rows(&cards);
    let grouped: Vec<_> = lanes
        .iter()
        .map(|lane| {
            screens::lane_cards(&rows, lane, &spec.lane_key)
                .into_iter()
                .map(|card| (card, board_flow::checklist(card)))
                .collect::<Vec<_>>()
        })
        .collect();
    if let Some(name) = board
        .pointer("/board/name")
        .and_then(serde_json::Value::as_str)
    {
        style::spawn_line(commands, block, tokens, TextRole::Subtitle, name);
    }
    if cards
        .get("next_cursor")
        .is_some_and(|cursor| !cursor.is_null())
    {
        style::spawn_line(
            commands,
            block,
            tokens,
            TextRole::Hint,
            format!(
                "Filters cover the first {} cards. WIP counts cover the full lanes.",
                rows.len()
            ),
        );
    }
    overview::filters(
        commands,
        block,
        tokens,
        &lanes,
        &grouped,
        &capacities,
        unavailable.is_none(),
    );

    let lanes_row = commands
        .spawn(Node {
            width: Val::Percent(100.0),
            flex_direction: FlexDirection::Row,
            flex_wrap: FlexWrap::Wrap,
            align_items: AlignItems::Start,
            column_gap: Val::Px(tokens.space[2]),
            row_gap: Val::Px(tokens.space[2]),
            ..default()
        })
        .id();
    commands.entity(block).add_child(lanes_row);

    for (index, lane) in lanes.iter().enumerate() {
        spawn_lane(
            commands,
            lanes_row,
            tokens,
            spec,
            lane,
            Column {
                index,
                load: capacities[index],
                cards: &grouped[index],
                unavailable,
            },
        );
    }

    spawn_sheet(
        commands,
        block,
        tokens,
        forms,
        preserved,
        &lanes,
        &capacities,
    );
}

struct Column<'a> {
    index: usize,
    load: Capacity,
    cards: &'a [(&'a serde_json::Value, Checklist)],
    unavailable: Option<&'static str>,
}

fn spawn_lane(
    commands: &mut Commands,
    parent: Entity,
    tokens: &Tokens,
    spec: &BoardSpec,
    lane: &serde_json::Value,
    data: Column<'_>,
) {
    let lane_id = screens::row_id(lane);
    let column = commands
        .spawn((
            UiKey::new(format!("dest.board.lane.{lane_id}")),
            overview::Lane {
                index: data.index,
                mine: data.cards.iter().any(|(card, _)| overview::mine(card)),
                over: overview::over(data.load),
                unfinished: data
                    .cards
                    .iter()
                    .any(|(_, tasks)| overview::unfinished(tasks)),
                blocked: data.cards.iter().any(|(_, tasks)| tasks.blocker.is_some()),
            },
            Node {
                width: Val::Percent(LANE_WIDTH),
                min_width: Val::Px(245.0),
                max_width: percent(100),
                flex_grow: 1.,
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(tokens.space[1]),
                padding: UiRect::all(Val::Px(tokens.space[2])),
                border: UiRect::all(Val::Px(1.0)),
                border_radius: BorderRadius::all(Val::Px(tokens.radius)),
                ..default()
            },
            BackgroundColor(style::color(tokens.panel)),
            BorderColor::all(style::color(tokens.panel_border)),
        ))
        .id();
    commands.entity(parent).add_child(column);

    let heading = style::spawn_line(
        commands,
        column,
        tokens,
        TextRole::Subtitle,
        screens::row_name(lane),
    );
    commands.entity(heading).insert((
        TextColor(style::color(tokens.ink)),
        TextLayout {
            linebreak: LineBreak::WordOrCharacter,
            ..default()
        },
    ));
    overview::capacity(commands, column, tokens, &lane_id, data.load);
    let header = overview::row(commands, column, tokens);
    for action in &spec.lane_actions {
        if !runtime::granted(&action.action) {
            continue;
        }
        let key = format!("dest.board.lane.{lane_id}.{}", action.action);
        let button_entity = button::spawn_button(
            commands,
            header,
            tokens,
            &ButtonSpec {
                key,
                label: action.label().to_string(),
                kind: ButtonKind::Ghost,
            },
        );
        let action = action.clone();
        let row = lane.clone();
        commands
            .entity(button_entity)
            .observe(move |_: On<Activate>| state::board_action(&action, &row));
    }

    if data.cards.is_empty() {
        let message = match data.unavailable {
            Some(reason) => reason,
            None if data.load.cards.is_some_and(|n| n > 0) => {
                "No cards from this lane on the loaded page."
            }
            None => spec.empty_lane.as_str(),
        };
        let empty = style::spawn_line(commands, column, tokens, TextRole::Hint, message);
        commands
            .entity(empty)
            .insert(UiKey::new(format!("dest.board.empty.{lane_id}")));
        return;
    }
    for (card, tasks) in data.cards {
        spawn_card(commands, column, tokens, spec, card, tasks);
    }
}

fn spawn_card(
    commands: &mut Commands,
    parent: Entity,
    tokens: &Tokens,
    spec: &BoardSpec,
    card: &serde_json::Value,
    tasks: &Checklist,
) {
    let card_id = screens::row_id(card);
    let block = commands
        .spawn((
            UiKey::new(format!("dest.board.card.{card_id}")),
            overview::Card {
                blocked: tasks.blocker.is_some(),
                unfinished: overview::unfinished(tasks),
                mine: overview::mine(card),
            },
            Node {
                width: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(tokens.space[0]),
                padding: UiRect::all(Val::Px(tokens.space[1])),
                border: UiRect::all(Val::Px(1.0)),
                border_radius: BorderRadius::all(Val::Px(tokens.radius)),
                ..default()
            },
            BackgroundColor(style::color(tokens.field)),
            BorderColor::all(style::color(if tasks.blocker.is_some() {
                tokens.danger
            } else {
                tokens.field_border
            })),
        ))
        .id();
    commands.entity(parent).add_child(block);

    let mut details = Vec::new();
    for column in &spec.card_columns {
        let value = screens::cell(card, &column.key);
        if column.key == "name" {
            let title = style::spawn_line(commands, block, tokens, TextRole::Value, value);
            commands.entity(title).insert(TextLayout {
                linebreak: LineBreak::WordOrCharacter,
                ..default()
            });
        } else {
            details.push(format!("{} {}", column.label, value));
        }
    }
    if !details.is_empty() {
        style::spawn_line(commands, block, tokens, TextRole::Hint, details.join(" · "));
    }
    overview::checklist(commands, block, tokens, &card_id, tasks);
    overview::assignment(commands, block, tokens, card, &card_id);
    let actions = overview::row(commands, block, tokens);
    overview::open_card(commands, actions, tokens, &card_id);
    for action in &spec.card_actions {
        spawn_action_button(commands, actions, tokens, card, &card_id, action);
    }
}

/// Draws one row action's control — absent entirely when the manifest does not grant it.
fn spawn_action_button(
    commands: &mut Commands,
    parent: Entity,
    tokens: &Tokens,
    row: &serde_json::Value,
    row_id: &str,
    action: &ActionSpec,
) {
    if !runtime::granted(&action.action) {
        return;
    }
    let key = format!("dest.board.card.{row_id}.{}", action.action);
    let button_entity = button::spawn_button(
        commands,
        parent,
        tokens,
        &ButtonSpec {
            key,
            label: action.label().to_string(),
            kind: if action.destructive {
                ButtonKind::Danger
            } else {
                ButtonKind::Ghost
            },
        },
    );
    let action = action.clone();
    let row = row.clone();
    commands
        .entity(button_entity)
        .observe(move |_: On<Activate>| state::board_action(&action, &row));
}

/// The open action's sheet: a move's lane picker, or the schema form with the row prefilled.
fn spawn_sheet(
    commands: &mut Commands,
    parent: Entity,
    tokens: &Tokens,
    forms: &mut Forms,
    preserved: &screen::Preserved,
    lanes: &[serde_json::Value],
    capacities: &[Capacity],
) {
    let Some(action) = state::board_action_state() else {
        return;
    };
    let sheet = commands
        .spawn((
            UiKey::new("dest.board.sheet"),
            Node {
                width: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(tokens.space[1]),
                padding: UiRect::all(Val::Px(tokens.space[2])),
                border: UiRect::all(Val::Px(1.0)),
                border_radius: BorderRadius::all(Val::Px(tokens.radius)),
                ..default()
            },
            BackgroundColor(style::color(tokens.panel)),
            BorderColor::all(style::color(tokens.panel_border)),
        ))
        .id();
    commands.entity(parent).add_child(sheet);
    let header = overview::row(commands, sheet, tokens);
    let heading = format!("{} · {}", action.label, screens::row_name(&action.row));
    let line = commands
        .spawn(style::line_bundle(tokens, TextRole::Label, heading))
        .id();
    commands.entity(header).add_child(line);
    let cancel = button::spawn_button(
        commands,
        header,
        tokens,
        &ButtonSpec {
            key: "dest.board.cancel".to_string(),
            label: "Cancel".to_string(),
            kind: ButtonKind::Ghost,
        },
    );
    commands
        .entity(cancel)
        .observe(|_: On<Activate>| state::board_cancel());

    if let Some(target) = action.move_to.as_deref() {
        // The move picker: every lane but the card's own.
        let current = action
            .row
            .get(target)
            .and_then(serde_json::Value::as_str)
            .unwrap_or_default();
        style::spawn_line(
            commands,
            sheet,
            tokens,
            TextRole::Hint,
            "Move the card into a lane:",
        );
        for (lane, load) in lanes.iter().zip(capacities) {
            let lane_id = screens::row_id(lane);
            if lane_id == current {
                continue;
            }
            let key = format!("dest.board.move.{lane_id}");
            let button_entity = button::spawn_button(
                commands,
                sheet,
                tokens,
                &ButtonSpec {
                    key,
                    label: format!("Move to {} · {}", screens::row_name(lane), load.label()),
                    kind: ButtonKind::Default,
                },
            );
            commands
                .entity(button_entity)
                .observe(move |_: On<Activate>| {
                    state::board_pick_lane(&lane_id);
                });
        }
        spawn_outcome(commands, sheet, tokens, &action);
        return;
    }

    match &action.form.describe {
        DescribeStatus::Loading => {
            style::spawn_line(
                commands,
                sheet,
                tokens,
                TextRole::Hint,
                "describing the action…",
            );
        }
        DescribeStatus::Failed(message) => {
            style::spawn_line(commands, sheet, tokens, TextRole::Body, message.clone());
        }
        DescribeStatus::Ready => {
            style::spawn_line(
                commands,
                sheet,
                tokens,
                TextRole::Hint,
                format!(
                    "{} · {}",
                    if action.form.effect.is_empty() {
                        "write"
                    } else {
                        &action.form.effect
                    },
                    if action.form.destructive {
                        "destructive: an approval id is required"
                    } else {
                        "no approval required"
                    }
                ),
            );
            let mut fields = action.form.fields.clone();
            // Fields the game fills itself — the row's identity, the convenor, a seeded type —
            // are not typed: the sheet shows only what the player decides, and the submit
            // merges the filled input back under the form's values.
            if let Some(map) = action.prefill.as_object() {
                fields.retain(|field| !map.contains_key(&field.name));
            }
            if action.form.destructive {
                fields.push(state::approval_field());
            }
            if fields.is_empty() {
                style::spawn_line(
                    commands,
                    sheet,
                    tokens,
                    TextRole::Hint,
                    "This action takes no more input.",
                );
            }
            // The row's prefill seeds the identifiers; the player's own keystrokes seed the
            // rest, so a rebuild between typing and submit does not eat the typed title
            // (W1970.P2.4). A successful write clears the drafts upstream, so the form
            // starts clean after one.
            let mut initial = prefilled(&action.row, &fields);
            for (field, value) in preserved.drafts_for(screen::board_form_key()) {
                initial.insert(field, value);
            }
            form::spawn_form(
                commands,
                sheet,
                tokens,
                forms,
                FormSpec {
                    key: screen::board_form_key(),
                    fields,
                    submit: format!("{} {}", action.label, screens::row_name(&action.row)),
                    notify: false,
                    initial,
                },
            );
        }
    }
    spawn_outcome(commands, sheet, tokens, &action);
}

/// The sheet's fields seeded from the row (Edit shows the card's own name).
fn prefilled(
    row: &serde_json::Value,
    fields: &[crate::ui::schema::FieldSpec],
) -> BTreeMap<String, String> {
    let mut initial = BTreeMap::new();
    for field in fields {
        let Some(value) = row.get(&field.name) else {
            continue;
        };
        let text = match value {
            serde_json::Value::String(text) => text.clone(),
            serde_json::Value::Null => continue,
            other => other.to_string(),
        };
        initial.insert(field.name.clone(), text);
    }
    initial
}

fn spawn_outcome(
    commands: &mut Commands,
    parent: Entity,
    tokens: &Tokens,
    action: &state::BoardAction,
) {
    let line = commands
        .spawn(style::line_bundle(
            tokens,
            TextRole::Body,
            action.form.outcome.clone().unwrap_or_default(),
        ))
        .id();
    commands
        .entity(line)
        .insert(UiKey::new("dest.board.outcome"));
    commands.entity(parent).add_child(line);
}
