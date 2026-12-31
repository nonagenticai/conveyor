//! The Architecture wall panel (#3665 BGG.18–19).
//!
//! Draws the grouped Architecture wall over the screen's own settled reads on `/design/adm` and
//! `/architecture`: phase overview, artefact repository and search, contracts and waivers,
//! reviews, organisation context and related board records. Every read is shown in its honest
//! state — loading, denied, empty, or the server's refusal verbatim — and a denied or failed
//! read never hides the granted sections.

mod explorer;
use bevy::prelude::*;
use serde_json::Value;

use crate::destinations::meetings::panel::briefing;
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
            flex_shrink: 0.,
            flex_direction: FlexDirection::Column,
            row_gap: Val::Px(tokens.space[0]),
            ..default()
        })
        .id();
    commands.entity(parent).add_child(wall);
    explorer::spawn(commands, wall, tokens, base);

    // Give each source its own status, including the two overlapping
    // artefact reads. Pair cards only when the panel has room.
    let summary = briefing::row(commands, wall, tokens);
    let grid = commands
        .spawn(Node {
            flex_wrap: FlexWrap::Wrap,
            row_gap: px(tokens.space[1]),
            flex_shrink: 0.,
            ..style::row_node(tokens)
        })
        .id();
    commands.entity(wall).add_child(grid);
    use architecture_wall::*;
    type Parser = fn(&Value) -> Vec<WallRow>;
    let sources: [(&str, &str, usize, Parser); 9] = [
        ("Phase overview", "arch.phases", PROFILE, profile_rows),
        ("Related board records", "arch.board", BOARDS, board_rows),
        (
            "Artefact repository",
            "arch.artifact",
            ARTIFACTS,
            artifact_rows,
        ),
        ("Repository search", "arch.search", SEARCH, artifact_rows),
        ("Contracts", "arch.contract", CONTRACTS, contract_rows),
        ("Reviews", "arch.review", REVIEWS, review_rows),
        ("Waivers", "arch.waiver", WAIVERS, waiver_rows),
        ("Organisation seats", "arch.seat", SEATS, seat_rows),
        (
            "Departments",
            "arch.department",
            DEPARTMENTS,
            department_rows,
        ),
    ];
    let mut loaded = 0;
    let mut unavailable = 0;
    let mut first_issue = None;
    for (title, key, source, parse) in sources {
        let read = state::read_status(base + source);
        let tint = match &read {
            ReadStatus::Denied | ReadStatus::Failed(_) => {
                unavailable += 1;
                first_issue.get_or_insert(key);
                tokens.sunset
            }
            ReadStatus::Idle | ReadStatus::Loading => tokens.muted,
            ReadStatus::Ready(_) => {
                loaded += 1;
                tokens.accent_secondary
            }
        };
        let card = commands
            .spawn((
                Node {
                    width: Val::Auto,
                    flex_basis: px(332.),
                    min_width: px(0.),
                    flex_grow: 1.,
                    border: UiRect::top(px(2.)),
                    ..style::panel_node(tokens, tokens.space[2])
                },
                BackgroundColor(style::color(tokens.wood)),
                BorderColor::all(style::color(tint)),
            ))
            .id();
        commands.entity(grid).add_child(card);
        let heading = style::spawn_line(commands, card, tokens, TextRole::Subtitle, title);
        commands.entity(heading).insert((
            UiKey::new(format!("{key}.heading")),
            TextColor(style::color(tint)),
        ));
        rows_status(commands, card, tokens, key, read, parse);
    }
    let pending = sources.len() - loaded - unavailable;
    briefing::meter(
        commands,
        summary,
        tokens,
        "arch.sources",
        format!("Sources  /  {loaded} loaded · {pending} pending · {unavailable} unavailable"),
        &[
            (loaded, tokens.success),
            (pending, tokens.muted),
            (unavailable, tokens.sunset),
        ],
    );
    if let Some(key) = first_issue {
        briefing::jump(
            commands,
            summary,
            tokens,
            "arch.sources.issue".into(),
            "First unavailable source",
            format!("{key}.heading"),
        );
    }
}

fn rows_status(
    commands: &mut Commands,
    parent: Entity,
    tokens: &Tokens,
    key: &str,
    read: ReadStatus,
    parse: fn(&Value) -> Vec<WallRow>,
) {
    match read {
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
                briefing::records(
                    commands,
                    parent,
                    tokens,
                    key,
                    rows.iter().map(WallRow::line).collect(),
                );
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
    commands.entity(entity).insert((
        UiKey::new(key),
        TextLayout {
            linebreak: LineBreak::WordOrCharacter,
            ..default()
        },
    ));
    entity
}
