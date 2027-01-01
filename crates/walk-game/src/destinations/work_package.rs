//! The work-package gallery panel (#3586 BGG.9).
//!
//! Draws the `/projects/:project_id/wp/:card_id` screen from the reads the census row already
//! makes — project, runs, `cards.spec_get` and the derived progress — as the story, the six
//! INVEST rows, one row per acceptance scenario with its Definition-of-Done evidence, and the
//! live record links. The server's parsed scenarios and DoD are shown as the server returned
//! them; this panel never re-derives a verdict or invents a missing record.

use bevy::prelude::*;
use bevy::ui_widgets::Activate;
use serde_json::Value;

use crate::destinations::screens;
use crate::destinations::state::{self, ReadStatus};
use crate::model::{project_wall, work_package};
use crate::platform::route::Route;
use crate::platform::runtime;
use crate::ui::render::focus::UiKey;
use crate::ui::render::style::{self, TextRole};
use crate::ui::render::widgets::button::{self, ButtonKind, ButtonSpec};
use crate::ui::tokens::Tokens;

/// Read indices of `/projects/:project_id/wp/:card_id` in `data/screens.json`: project, runs,
/// `cards.spec_get`, derived progress.
const PROJECT_READ: usize = 0;
const RUNS_READ: usize = 1;
const SPEC_READ: usize = 2;

fn rows(value: &Value) -> Vec<Value> {
    screens::rows(value).into_iter().cloned().collect()
}

/// Draws the gallery from the screen's settled reads.
pub(super) fn spawn(commands: &mut Commands, parent: Entity, tokens: &Tokens) {
    let params = state::open_params();
    let card_id = params
        .get("card_id")
        .map(String::as_str)
        .unwrap_or_default()
        .to_string();
    let project_id = params
        .get("project_id")
        .map(String::as_str)
        .unwrap_or_default()
        .to_string();

    // The project line is honest about what the project read answered.
    match state::read_status(PROJECT_READ) {
        ReadStatus::Ready(value) => {
            let name = project_wall::project_of(&value)
                .and_then(|project| project.get("name"))
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|name| !name.is_empty())
                .unwrap_or("the project");
            line(
                commands,
                parent,
                tokens,
                "wp.project",
                format!("Project · {name}"),
            );
        }
        ReadStatus::Failed(problem) => {
            line(
                commands,
                parent,
                tokens,
                "wp.project",
                format!("Project unavailable · {problem}"),
            );
        }
        ReadStatus::Denied => {
            line(
                commands,
                parent,
                tokens,
                "wp.project",
                "The project read is not in this role's manifest.",
            );
        }
        ReadStatus::Idle | ReadStatus::Loading => {
            line(
                commands,
                parent,
                tokens,
                "wp.project",
                "Reading the project…",
            );
        }
    }

    let runs = match state::read_status(RUNS_READ) {
        ReadStatus::Ready(value) => rows(&value),
        _ => Vec::new(),
    };

    let page = match state::read_status(SPEC_READ) {
        ReadStatus::Ready(value) => value,
        ReadStatus::Denied => {
            line(
                commands,
                parent,
                tokens,
                "wp.spec.denied",
                "cards.spec_get is not in this role's manifest; the package gallery needs it.",
            );
            return;
        }
        ReadStatus::Failed(problem) => {
            line(
                commands,
                parent,
                tokens,
                "wp.spec.problem",
                format!("cards.spec_get refused · {problem}"),
            );
            return;
        }
        ReadStatus::Idle | ReadStatus::Loading => {
            line(
                commands,
                parent,
                tokens,
                "wp.loading",
                "Reading the work package spec…",
            );
            return;
        }
    };

    let spec = page.get("spec").cloned().unwrap_or(Value::Null);
    match work_package::story_sentence(&spec) {
        Some(story) => line(commands, parent, tokens, "wp.story", story),
        None => line(
            commands,
            parent,
            tokens,
            "wp.story.empty",
            "No work-package spec is stored for this card.",
        ),
    };

    let invest = work_package::invest_rows(spec.get("dor").unwrap_or(&Value::Null));
    line(
        commands,
        parent,
        tokens,
        "wp.invest.heading",
        "Definition of ready · INVEST",
    );
    let ready = invest.iter().filter(|row| row.met).count();
    let criteria = super::screen::overview::card(
        commands,
        parent,
        tokens,
        if ready == invest.len() {
            tokens.accent_secondary
        } else {
            tokens.sunset
        },
    );
    line(
        commands,
        criteria,
        tokens,
        "wp.readiness",
        format!("{ready} of {} criteria met", invest.len()),
    );
    for row in &invest {
        let parent = criteria;
        line(
            commands,
            parent,
            tokens,
            &format!("wp.invest.{}", row.key),
            work_package::invest_label(row),
        );
    }

    line(
        commands,
        parent,
        tokens,
        "wp.scenarios.heading",
        "Acceptance scenarios",
    );
    let scenarios = work_package::scenario_rows(&page);
    if scenarios.is_empty() {
        line(
            commands,
            parent,
            tokens,
            "wp.scenarios.empty",
            "No acceptance scenarios are recorded for this package.",
        );
    }
    if !scenarios.is_empty() {
        let verified = scenarios.iter().filter(|s| s.verified).count();
        line(
            commands,
            parent,
            tokens,
            "wp.verification",
            format!("{verified} of {} scenarios verified", scenarios.len()),
        );
    }
    for (index, scenario) in scenarios.iter().enumerate() {
        let parent = super::screen::overview::card(
            commands,
            parent,
            tokens,
            if scenario.verified {
                tokens.accent_secondary
            } else {
                tokens.sunset
            },
        );
        line(
            commands,
            parent,
            tokens,
            &format!("wp.scenario.{index}"),
            format!(
                "{} · {} · @verify={}",
                scenario.key, scenario.name, scenario.verify
            ),
        );
        if !scenario.steps.is_empty() {
            line(
                commands,
                parent,
                tokens,
                &format!("wp.scenario.steps.{index}"),
                scenario.steps.clone(),
            );
        }
        let verdict = if scenario.verified {
            format!("Verified · {}", scenario.evidence)
        } else {
            format!("Not verified · {}", scenario.evidence)
        };
        line(
            commands,
            parent,
            tokens,
            &format!("wp.evidence.{index}"),
            verdict,
        );
    }

    if let Some(waiver) = page
        .get("evidence_waiver")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|text| !text.is_empty())
    {
        line(
            commands,
            parent,
            tokens,
            "wp.waiver",
            format!("Evidence waiver · {waiver}"),
        );
    }

    line(commands, parent, tokens, "wp.links.heading", "Live records");
    let links = work_package::record_links(Some(&project_id), &card_id, &runs);
    if links.is_empty() {
        line(
            commands,
            parent,
            tokens,
            "wp.links.empty",
            "No live record is linked to this package.",
        );
        return;
    }
    for link in links {
        let button = button::spawn_button(
            commands,
            parent,
            tokens,
            &ButtonSpec {
                key: link.key.clone(),
                label: link.label.clone(),
                kind: ButtonKind::Default,
            },
        );
        let route = link.route.clone();
        commands.entity(button).observe(move |_: On<Activate>| {
            let mut current = runtime::route_now();
            current.dest = Some(route.clone());
            runtime::write_route(Route {
                level: current.level,
                room: None,
                scope: current.scope,
                dest: current.dest,
            });
        });
    }
}

fn line(
    commands: &mut Commands,
    parent: Entity,
    tokens: &Tokens,
    key: &str,
    text: impl Into<String>,
) -> Entity {
    let role = if key.ends_with(".heading") {
        TextRole::Eyebrow
    } else {
        TextRole::Body
    };
    let entity = style::spawn_line(commands, parent, tokens, role, text);
    commands.entity(entity).insert(TextLayout {
        linebreak: LineBreak::WordOrCharacter,
        ..default()
    });
    commands.entity(entity).insert(UiKey::new(key));
    entity
}
