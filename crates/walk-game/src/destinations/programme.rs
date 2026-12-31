//! The portfolio and programme dashboard panels (#3672 BGG.20–21).
//!
//! Draws the dashboard on `/portfolio` (investment queue, budget and capacity, stakeholders,
//! scoped organisation and RACI) and on `/portfolio/:programme_id` (delivery timeline, benefits,
//! programme metrics and streams, stakeholders, scoped organisation and RACI) from the screen's
//! own settled reads. Every read is shown in its honest state — loading, denied, empty, or the
//! server's refusal verbatim — and a denied or failed read never hides the granted sections.

pub(super) mod delivery;
use bevy::prelude::*;
pub(super) use delivery::overview;
use serde_json::Value;

use crate::destinations::state::{self, ReadStatus};
use crate::model::programme_dashboard::{self, DashRow};
use crate::ui::render::focus::UiKey;
use crate::ui::render::style::{self, TextRole};
use crate::ui::tokens::Tokens;

/// Read indices of `/portfolio` in `data/screens.json`: the existing `portfolios.list` and
/// `programmes.list` are 0 and 1; the dashboard reads follow.
const PF_IN_FLIGHT: usize = 2;
const PF_BUDGETS: usize = 3;
const PF_STAKEHOLDERS: usize = 4;
const PF_FLOW: usize = 5;
const PF_SEATS: usize = 6;
const PF_RACI: usize = 7;

/// Read indices of `/portfolio/:programme_id` in `data/screens.json`: `programmes.get` is 0.
const PR_PROGRAMME: usize = 0;
const PR_BENEFITS: usize = 1;
const PR_TRANCHES: usize = 2;
const PR_METRICS: usize = 3;
const PR_STREAMS: usize = 4;
const PR_STAKEHOLDERS: usize = 5;
const PR_SEATS: usize = 6;
const PR_RACI: usize = 7;

/// The most rows a dashboard section draws; the reads stay whole in the model and on the server.
const MAX_ROWS: usize = 20;

/// Draws the Portfolio dashboard from the screen's settled reads.
pub(super) fn spawn_portfolio(commands: &mut Commands, parent: Entity, tokens: &Tokens) {
    titled(
        commands,
        parent,
        tokens,
        "pf.heading",
        "Portfolio dashboard",
    );
    let dashboard = column(commands, parent, tokens);

    heading(commands, dashboard, tokens, "Investment queue");
    in_flight_section(commands, dashboard, tokens);

    heading(commands, dashboard, tokens, "Budget and capacity");
    rows_status(
        commands,
        dashboard,
        tokens,
        "pf.budget",
        PF_BUDGETS,
        programme_dashboard::budget_rows,
    );
    flow_section(commands, dashboard, tokens, "pf.flow", PF_FLOW);

    heading(commands, dashboard, tokens, "Stakeholders");
    rows_status(
        commands,
        dashboard,
        tokens,
        "pf.stakeholder",
        PF_STAKEHOLDERS,
        programme_dashboard::stakeholder_rows,
    );

    heading(commands, dashboard, tokens, "Organisation and RACI");
    rows_status(
        commands,
        dashboard,
        tokens,
        "pf.seat",
        PF_SEATS,
        programme_dashboard::seat_rows,
    );
    rows_status(
        commands,
        dashboard,
        tokens,
        "pf.raci",
        PF_RACI,
        programme_dashboard::raci_rows,
    );
}

/// Draws the Programme dashboard from the screen's settled reads.
pub(super) fn spawn_programme(commands: &mut Commands, parent: Entity, tokens: &Tokens) {
    titled(
        commands,
        parent,
        tokens,
        "pr.heading",
        "Programme dashboard",
    );
    let dashboard = column(commands, parent, tokens);

    match state::read_status(PR_PROGRAMME) {
        ReadStatus::Ready(value) => {
            let name = match value.get("name").and_then(Value::as_str).map(str::trim) {
                Some(name) if !name.is_empty() => name.to_string(),
                _ => "the programme".to_string(),
            };
            let status = value
                .get("status")
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|status| !status.is_empty());
            let text = match status {
                Some(status) => format!("Programme: {name} - {status}"),
                None => format!("Programme: {name}"),
            };
            line(commands, dashboard, tokens, "pr.programme", text);
        }
        ReadStatus::Failed(problem) => {
            line(
                commands,
                dashboard,
                tokens,
                "pr.programme",
                format!("Programme unavailable - {problem}"),
            );
        }
        ReadStatus::Denied => {
            line(
                commands,
                dashboard,
                tokens,
                "pr.programme",
                "The programme read is not in this role's manifest.",
            );
        }
        ReadStatus::Idle | ReadStatus::Loading => {
            line(
                commands,
                dashboard,
                tokens,
                "pr.programme",
                "Reading the programme...",
            );
        }
    }

    heading(commands, dashboard, tokens, "Delivery timeline");
    rows_status(
        commands,
        dashboard,
        tokens,
        "pr.tranche",
        PR_TRANCHES,
        programme_dashboard::tranche_rows,
    );

    heading(commands, dashboard, tokens, "Benefits");
    rows_status(
        commands,
        dashboard,
        tokens,
        "pr.benefit",
        PR_BENEFITS,
        programme_dashboard::benefit_rows,
    );

    heading(commands, dashboard, tokens, "Programme metrics");
    if let ReadStatus::Ready(value) = state::read_status(PR_METRICS) {
        delivery::progress(commands, dashboard, tokens, &value, "realised", "planned");
    }
    rows_status(
        commands,
        dashboard,
        tokens,
        "pr.metric",
        PR_METRICS,
        programme_dashboard::metric_rows,
    );
    rows_status(
        commands,
        dashboard,
        tokens,
        "pr.stream",
        PR_STREAMS,
        programme_dashboard::stream_rows,
    );

    heading(commands, dashboard, tokens, "Stakeholders");
    rows_status(
        commands,
        dashboard,
        tokens,
        "pr.stakeholder",
        PR_STAKEHOLDERS,
        programme_dashboard::stakeholder_rows,
    );

    heading(commands, dashboard, tokens, "Organisation and RACI");
    rows_status(
        commands,
        dashboard,
        tokens,
        "pr.seat",
        PR_SEATS,
        programme_dashboard::seat_rows,
    );
    rows_status(
        commands,
        dashboard,
        tokens,
        "pr.raci",
        PR_RACI,
        programme_dashboard::raci_rows,
    );
}

/// The investment queue section: the derived portfolio progress, the in-flight projects and the
/// in-flight programmes, each drawn only from `portfolio.in_flight`'s settled output.
fn in_flight_section(commands: &mut Commands, parent: Entity, tokens: &Tokens) {
    match state::read_status(PF_IN_FLIGHT) {
        ReadStatus::Idle | ReadStatus::Loading => {
            status_line(commands, parent, tokens, "pf.queue.loading", "Reading...");
        }
        ReadStatus::Denied => {
            status_line(
                commands,
                parent,
                tokens,
                "pf.queue.denied",
                "Not granted for this role.",
            );
        }
        ReadStatus::Failed(problem) => {
            status_line(commands, parent, tokens, "pf.queue.problem", problem);
        }
        ReadStatus::Ready(value) => {
            if let Some(level) = value.pointer("/progress/portfolio") {
                delivery::progress(commands, parent, tokens, level, "done", "total");
            }
            match programme_dashboard::portfolio_progress(&value) {
                Some(row) => line(commands, parent, tokens, "pf.progress", row.line()),
                None => line(commands, parent, tokens, "pf.progress.empty", "None."),
            };
            let queue = programme_dashboard::queue_rows(&value);
            if queue.is_empty() {
                line(commands, parent, tokens, "pf.queue.empty", "None.");
            } else {
                draw_rows(commands, parent, tokens, "pf.queue", &queue);
            }
            let programmes = programme_dashboard::in_flight_programme_rows(&value);
            if programmes.is_empty() {
                line(commands, parent, tokens, "pf.programme.empty", "None.");
            } else {
                draw_rows(commands, parent, tokens, "pf.programme", &programmes);
            }
        }
    }
}

/// The flow summary section: the `metrics.flow` row and one row per unavailable figure.
fn flow_section(commands: &mut Commands, parent: Entity, tokens: &Tokens, key: &str, index: usize) {
    match state::read_status(index) {
        ReadStatus::Idle | ReadStatus::Loading => {
            status_line(
                commands,
                parent,
                tokens,
                &format!("{key}.loading"),
                "Reading...",
            );
        }
        ReadStatus::Denied => {
            status_line(
                commands,
                parent,
                tokens,
                &format!("{key}.denied"),
                "Not granted for this role.",
            );
        }
        ReadStatus::Failed(problem) => {
            status_line(commands, parent, tokens, &format!("{key}.problem"), problem);
        }
        ReadStatus::Ready(value) => {
            let flow = programme_dashboard::flow_rows(&value);
            if flow.is_empty() {
                line(commands, parent, tokens, &format!("{key}.empty"), "None.");
            } else {
                draw_rows(commands, parent, tokens, key, &flow);
            }
            let unavailable = programme_dashboard::flow_unavailable_rows(&value);
            if !unavailable.is_empty() {
                draw_rows(
                    commands,
                    parent,
                    tokens,
                    &format!("{key}.unavailable"),
                    &unavailable,
                );
            }
        }
    }
}

fn column(commands: &mut Commands, parent: Entity, tokens: &Tokens) -> Entity {
    let dashboard = commands
        .spawn(Node {
            width: Val::Percent(100.0),
            flex_direction: FlexDirection::Column,
            row_gap: Val::Px(tokens.space[0]),
            ..default()
        })
        .id();
    commands.entity(parent).add_child(dashboard);
    dashboard
}

fn heading(commands: &mut Commands, parent: Entity, tokens: &Tokens, text: &str) {
    delivery::section(commands, parent, tokens, text);
}

fn titled(commands: &mut Commands, parent: Entity, tokens: &Tokens, key: &str, text: &str) {
    let entity = style::spawn_line(commands, parent, tokens, TextRole::Label, text);
    commands.entity(entity).insert(UiKey::new(key));
}

fn status_line(
    commands: &mut Commands,
    parent: Entity,
    tokens: &Tokens,
    key: &str,
    text: impl Into<String>,
) -> Entity {
    line(commands, parent, tokens, key, text)
}

fn draw_rows(
    commands: &mut Commands,
    parent: Entity,
    tokens: &Tokens,
    key: &str,
    rows: &[DashRow],
) {
    if rows.len() > MAX_ROWS {
        style::spawn_line(
            commands,
            parent,
            tokens,
            TextRole::Hint,
            format!("Showing {MAX_ROWS} of {} loaded", rows.len()),
        );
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

fn rows_status(
    commands: &mut Commands,
    parent: Entity,
    tokens: &Tokens,
    key: &str,
    index: usize,
    parse: fn(&Value) -> Vec<DashRow>,
) {
    match state::read_status(index) {
        ReadStatus::Idle | ReadStatus::Loading => {
            status_line(
                commands,
                parent,
                tokens,
                &format!("{key}.loading"),
                "Reading...",
            );
        }
        ReadStatus::Denied => {
            status_line(
                commands,
                parent,
                tokens,
                &format!("{key}.denied"),
                "Not granted for this role.",
            );
        }
        ReadStatus::Failed(problem) => {
            status_line(commands, parent, tokens, &format!("{key}.problem"), problem);
        }
        ReadStatus::Ready(value) => {
            let rows = parse(&value);
            if rows.is_empty() {
                line(commands, parent, tokens, &format!("{key}.empty"), "None.");
            } else {
                draw_rows(commands, parent, tokens, key, &rows);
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
