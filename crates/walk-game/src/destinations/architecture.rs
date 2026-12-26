//! The Architecture wall panel (#3665 BGG.18–19).
//!
//! Draws the grouped Architecture wall over the screen's own settled reads on `/design/adm` and
//! `/architecture`: phase overview, artefact repository and search, contracts and waivers,
//! reviews, organisation context and related board records. Every read is shown in its honest
//! state — loading, denied, empty, or the server's refusal verbatim — and a denied or failed
//! read never hides the granted sections.

use bevy::prelude::*;
use serde_json::Value;

use crate::destinations::state::{self, ReadStatus};
use crate::model::architecture_wall::{self, WallRow};
use crate::ui::render::focus::UiKey;
use crate::ui::render::style::{self, TextRole};
use crate::ui::tokens::Tokens;

/// Relative read index of the profile in both screens; the base is 0 on `/design/adm` and 1 on
/// `/architecture` (whose first read is `models.list`).
const PROFILE: usize = 0;
const BOARDS: usize = 1;
const CONTRACTS: usize = 2;
const ARTIFACTS: usize = 3;
const SEARCH: usize = 4;
const WAIVERS: usize = 5;
const REVIEWS: usize = 6;
const SEATS: usize = 7;
const DEPARTMENTS: usize = 8;

/// The most rows a wall section draws; the reads stay whole in the model and on the server.
const MAX_ROWS: usize = 20;

fn offset() -> usize {
    if state::open_path().as_deref() == Some("/architecture") {
        1
    } else {
        0
    }
}

/// Draws the grouped Architecture wall from the screen's settled reads.
pub(super) fn spawn(commands: &mut Commands, parent: Entity, tokens: &Tokens) {
    let base = offset();
    style::spawn_line(
        commands,
        parent,
        tokens,
        TextRole::Label,
        "Architecture wall",
    );
    let wall = commands
        .spawn(Node {
            width: Val::Percent(100.0),
            flex_direction: FlexDirection::Column,
            row_gap: Val::Px(tokens.space[0]),
            ..default()
        })
        .id();
    commands.entity(parent).add_child(wall);

    section(
        commands,
        wall,
        tokens,
        "Phase overview",
        "arch.phases",
        base + PROFILE,
        architecture_wall::profile_rows,
    );
    heading(commands, wall, tokens, "Artefact repository");
    rows_status(
        commands,
        wall,
        tokens,
        "arch.artifact",
        base + ARTIFACTS,
        architecture_wall::artifact_rows,
    );
    rows_status(
        commands,
        wall,
        tokens,
        "arch.search",
        base + SEARCH,
        architecture_wall::artifact_rows,
    );
    heading(commands, wall, tokens, "Contracts and waivers");
    rows_status(
        commands,
        wall,
        tokens,
        "arch.contract",
        base + CONTRACTS,
        architecture_wall::contract_rows,
    );
    rows_status(
        commands,
        wall,
        tokens,
        "arch.waiver",
        base + WAIVERS,
        architecture_wall::waiver_rows,
    );
    section(
        commands,
        wall,
        tokens,
        "Reviews",
        "arch.review",
        base + REVIEWS,
        architecture_wall::review_rows,
    );
    heading(commands, wall, tokens, "Organisation context");
    rows_status(
        commands,
        wall,
        tokens,
        "arch.seat",
        base + SEATS,
        architecture_wall::seat_rows,
    );
    rows_status(
        commands,
        wall,
        tokens,
        "arch.department",
        base + DEPARTMENTS,
        architecture_wall::department_rows,
    );
    section(
        commands,
        wall,
        tokens,
        "Related board records",
        "arch.board",
        base + BOARDS,
        architecture_wall::board_rows,
    );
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
    parse: fn(&Value) -> Vec<WallRow>,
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
    parse: fn(&Value) -> Vec<WallRow>,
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
        }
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
