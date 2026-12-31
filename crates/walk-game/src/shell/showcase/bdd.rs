//! A local Gherkin exercise. No credential fields, network reads or session
//! changes. The example's expected outcomes are independent of its simulator.
use super::Showcase;
use crate::look::CondensedFont;
use crate::ui::render::focus::UiKey;
use crate::ui::render::style::{self, color};
use crate::ui::render::widgets::button::{self, ButtonKind, ButtonSpec};
use crate::ui::tokens::{Rgba, Tokens};
use bevy::input_focus::tab_navigation::TabIndex;
use bevy::prelude::*;
use bevy::ui_widgets::{Activate, Button as WidgetButton};

use crate::model::pilot::CASES;

const STEPS: [&str; 3] = ["GIVEN", "WHEN", "THEN"];

fn child(commands: &mut Commands, parent: Entity, bundle: impl Bundle) -> Entity {
    let e = commands.spawn(bundle).id();
    commands.entity(parent).add_child(e);
    e
}

fn text(
    commands: &mut Commands,
    parent: Entity,
    copy: impl Into<String>,
    size: f32,
    ink: Rgba,
) -> Entity {
    child(
        commands,
        parent,
        (
            Pickable::IGNORE,
            Text::new(copy.into()),
            TextFont::from_font_size(size),
            TextColor(color(ink)),
            TextLayout {
                linebreak: LineBreak::WordOrCharacter,
                ..default()
            },
            CondensedFont,
            Node {
                width: percent(100.),
                ..default()
            },
        ),
    )
}

fn row() -> Node {
    Node {
        width: percent(100.),
        flex_wrap: FlexWrap::Wrap,
        align_items: AlignItems::Center,
        column_gap: px(8.),
        row_gap: px(6.),
        flex_shrink: 0.,
        ..default()
    }
}

// Sockets stay on the card edges as the flow switches from horizontal to
// vertical. Splitting the cable at its midpoint identifies both endpoints.
fn wire(commands: &mut Commands, parent: Entity, compact: bool, ends: [Rgba; 2]) {
    let line = child(
        commands,
        parent,
        (
            Pickable::IGNORE,
            Node {
                width: px(if compact { 8. } else { 54. }),
                height: px(if compact { 18. } else { 8. }),
                flex_direction: if compact {
                    FlexDirection::Column
                } else {
                    FlexDirection::Row
                },
                align_items: AlignItems::Center,
                flex_shrink: 0.,
                ..default()
            },
        ),
    );
    for (i, tint) in ends.into_iter().enumerate() {
        let glow = color(tint);
        let half = child(
            commands,
            line,
            (
                Pickable::IGNORE,
                Node {
                    width: if compact { px(2.) } else { percent(50.) },
                    height: if compact { percent(50.) } else { px(2.) },
                    align_items: AlignItems::Center,
                    justify_content: if i == 0 {
                        JustifyContent::Start
                    } else {
                        JustifyContent::End
                    },
                    flex_direction: if compact {
                        FlexDirection::Column
                    } else {
                        FlexDirection::Row
                    },
                    ..default()
                },
                BackgroundColor(glow),
                BoxShadow::new(glow.with_alpha(0.55), px(0.), px(0.), px(1.), px(5.)),
            ),
        );
        child(
            commands,
            half,
            (
                Pickable::IGNORE,
                Node {
                    width: px(7.),
                    height: px(7.),
                    border_radius: BorderRadius::MAX,
                    flex_shrink: 0.,
                    ..default()
                },
                BackgroundColor(glow),
            ),
        );
    }
}

fn flow(commands: &mut Commands, board: Entity, t: &Tokens, compact: bool, state: &Showcase) {
    let flow = child(
        commands,
        board,
        Node {
            width: percent(100.),
            flex_direction: if compact {
                FlexDirection::Column
            } else {
                FlexDirection::Row
            },
            align_items: AlignItems::Center,
            padding: UiRect::vertical(px(5.)),
            flex_shrink: 0.,
            ..default()
        },
    );
    let colors = [t.accent_secondary, t.accent, t.success];
    for (i, clause) in CASES[state.bdd].clauses.iter().enumerate() {
        if i > 0 {
            wire(commands, flow, compact, [colors[i - 1], colors[i]]);
        }
        let selected = state.step == i;
        let tint = colors[i];
        let button = child(
            commands,
            flow,
            (
                WidgetButton,
                ButtonKind::Ghost,
                TabIndex(0),
                UiKey::new(format!("showcase.bdd.step.{i}")),
                Node {
                    width: if compact { percent(100.) } else { px(0.) },
                    min_width: px(0.),
                    flex_grow: if compact { 0. } else { 1. },
                    padding: UiRect::all(px(2.)),
                    border: UiRect::all(px(1.)),
                    border_radius: BorderRadius::all(px(12.)),
                    ..default()
                },
                BackgroundColor(Color::NONE),
                BorderColor::all(Color::NONE),
                BoxShadow::new(
                    color(tint).with_alpha(if selected { 0.48 } else { 0.14 }),
                    px(0.),
                    px(0.),
                    px(1.),
                    px(12.),
                ),
            ),
        );
        commands
            .entity(button)
            .observe(move |_: On<Activate>, mut state: ResMut<Showcase>| state.step = i);
        let face = child(
            commands,
            button,
            (
                Pickable::IGNORE,
                Node {
                    width: percent(100.),
                    height: px(if compact { 76. } else { 104. }),
                    border: UiRect::all(px(if selected { 2. } else { 1. })),
                    border_radius: BorderRadius::all(px(9.)),
                    flex_direction: FlexDirection::Column,
                    justify_content: JustifyContent::Center,
                    padding: UiRect::axes(px(12.), px(7.)),
                    row_gap: px(4.),
                    ..default()
                },
                BackgroundColor(
                    color(t.wood_dark).mix(&color(tint), if selected { 0.19 } else { 0.06 }),
                ),
                BorderColor::all(color(tint)),
            ),
        );
        let title = child(
            commands,
            face,
            (
                Pickable::IGNORE,
                Node {
                    justify_content: JustifyContent::SpaceBetween,
                    ..row()
                },
            ),
        );
        let heading = text(commands, title, STEPS[i], 19., tint);
        commands.entity(heading).insert(Node {
            width: percent(49.),
            ..default()
        });
        let action = text(
            commands,
            title,
            if selected { "INSPECTING" } else { "INSPECT" },
            11.,
            t.muted,
        );
        commands.entity(action).insert(Node {
            width: px(62.),
            ..default()
        });
        text(
            commands,
            face,
            *clause,
            if compact { 16. } else { 20. },
            t.ink,
        );
    }
}

pub(super) fn draw(
    commands: &mut Commands,
    parent: Entity,
    tokens: &Tokens,
    compact: bool,
    state: &Showcase,
) {
    let t = tokens;
    let case = &CASES[state.bdd];
    let passed = state.pilot.passed();
    let board = child(
        commands,
        parent,
        (
            Node {
                flex_shrink: 0.,
                row_gap: px(10.),
                ..style::panel_node(t, if compact { 10. } else { 18. })
            },
            BackgroundColor(color(t.field)),
            BorderColor::all(color(t.accent_secondary).with_alpha(0.45)),
        ),
    );
    let header = child(
        commands,
        board,
        Node {
            justify_content: JustifyContent::SpaceBetween,
            ..row()
        },
    );
    let title = child(
        commands,
        header,
        Node {
            flex_direction: FlexDirection::Column,
            row_gap: px(2.),
            width: percent(if compact { 100. } else { 65. }),
            ..default()
        },
    );
    text(
        commands,
        title,
        "MERIDIAN    /    CONTRACT #813    /    GHERKIN",
        13.,
        t.accent_secondary,
    );
    text(
        commands,
        title,
        "User authentication",
        if compact { 24. } else { 32. },
        t.ink,
    );
    let goal = child(
        commands,
        header,
        Node {
            flex_direction: FlexDirection::Column,
            row_gap: px(5.),
            width: px(205.),
            ..default()
        },
    );
    let progress = text(
        commands,
        goal,
        format!("VERIFY CONTRACT     {passed} / 4 PASSED"),
        15.,
        t.ink,
    );
    commands
        .entity(progress)
        .insert(UiKey::new("showcase.bdd.progress"));
    let meter = child(
        commands,
        goal,
        Node {
            column_gap: px(4.),
            ..default()
        },
    );
    for i in 0..CASES.len() {
        child(
            commands,
            meter,
            (
                Node {
                    width: px(47.),
                    height: px(5.),
                    ..default()
                },
                BackgroundColor(color(if i < passed {
                    t.success
                } else {
                    t.field_border
                })),
            ),
        );
    }
    text(
        commands,
        board,
        "As a Meridian planner, I want to sign in so that I can review private projects.",
        16.,
        t.muted,
    );
    let tabs = child(commands, board, row());
    for (i, example) in CASES.iter().enumerate() {
        let tab = button::spawn_button(
            commands,
            tabs,
            t,
            &ButtonSpec {
                key: format!("showcase.bdd.scenario.{i}"),
                label: format!("0{}   {}", i + 1, example.title),
                kind: if i == state.bdd {
                    ButtonKind::Primary
                } else {
                    ButtonKind::Default
                },
            },
        );
        commands
            .entity(tab)
            .entry::<Node>()
            .and_modify(move |mut n| {
                n.min_height = px(44.);
                n.flex_basis = if compact { percent(46.) } else { px(0.) };
                n.flex_grow = 1.;
                n.padding = UiRect::axes(px(5.), px(6.));
            });
        commands
            .entity(tab)
            .observe(move |_: On<Activate>, mut s: ResMut<Showcase>| {
                s.bdd = i;
                s.element = 0;
                s.step = 0;
            });
    }
    flow(commands, board, t, compact, state);
    let inspect = child(
        commands,
        board,
        (
            Node {
                border: UiRect::left(px(4.)),
                padding: UiRect::all(px(12.)),
                flex_direction: FlexDirection::Column,
                row_gap: px(5.),
                ..default()
            },
            BorderColor::all(color([t.accent_secondary, t.accent, t.success][state.step])),
            BackgroundColor(color(t.parchment)),
        ),
    );
    text(
        commands,
        inspect,
        format!(
            "EVIDENCE   /   @verify-813.{}   /   {}",
            state.bdd + 1,
            STEPS[state.step]
        ),
        13.,
        t.wood_dark,
    );
    let details = text(commands, inspect, case.evidence[state.step], 17., t.wood);
    commands
        .entity(details)
        .insert(UiKey::new("showcase.bdd.evidence"));
    let footer = child(
        commands,
        board,
        Node {
            justify_content: JustifyContent::SpaceBetween,
            ..row()
        },
    );
    let (outcome, ink) = match state.pilot.outcome(state.bdd) {
        None => (
            "Pending. Simulate all four scenarios to finish the contract.",
            t.sunset,
        ),
        Some(observed) if observed == case.expected => (observed.trace(), t.success),
        Some(_) => (
            "Failed. The simulated result differs from the expected outcome.",
            t.danger,
        ),
    };
    let result = text(commands, footer, outcome, 16., ink);
    commands.entity(result).insert((
        UiKey::new("showcase.bdd.result"),
        Node {
            width: percent(if compact { 100. } else { 72. }),
            ..default()
        },
    ));
    let action = button::spawn_button(
        commands,
        footer,
        t,
        &ButtonSpec {
            key: "showcase.bdd.run".into(),
            label: if state.pilot.simulated() {
                "Reset simulation"
            } else {
                "Simulate all 4"
            }
            .into(),
            kind: ButtonKind::Primary,
        },
    );
    commands
        .entity(action)
        .entry::<Node>()
        .and_modify(|mut n| n.min_height = px(44.));
    commands
        .entity(action)
        .observe(|_: On<Activate>, mut state: ResMut<Showcase>| {
            state.pilot.toggle_suite();
            if !state.pilot.simulated() {
                state.bdd = 0;
            }
            state.element = 0;
            state.step = if state.pilot.simulated() { 2 } else { 0 };
        });
}
