//! A local, deterministic finish-to-start schedule. Week indices are half-open
//! boundaries so the same values drive the dates, bars and dependency lines.
use super::Showcase;
use crate::ui::{
    render::{
        focus::UiKey,
        style::{self, TextRole},
        widgets::button::{self, ButtonKind, ButtonSpec},
    },
    tokens::{Rgba, Tokens},
};
use bevy::{prelude::*, ui_widgets::Activate};

use crate::model::pilot::{Slot, TASKS, schedule};

const ROW: f32 = 46.;
const AXIS: f32 = 26.;

fn block(c: &mut Commands, parent: Entity, node: Node, fill: Color) -> Entity {
    let e = c
        .spawn((node, BackgroundColor(fill), Pickable::IGNORE))
        .id();
    c.entity(parent).add_child(e);
    e
}

fn control(
    c: &mut Commands,
    parent: Entity,
    t: &Tokens,
    key: &str,
    label: &str,
    active: bool,
) -> Entity {
    let id = button::spawn_button(
        c,
        parent,
        t,
        &ButtonSpec {
            label: label.to_owned(),
            key: format!("showcase.gantt.{key}"),
            kind: if active {
                ButtonKind::Primary
            } else {
                ButtonKind::Default
            },
        },
    );
    c.entity(id).entry::<Node>().and_modify(|mut n| {
        n.min_height = px(44.);
        n.flex_shrink = 0.;
        n.padding = UiRect::horizontal(px(6.));
    });
    id
}

fn at(start: u8, top: f32, width: Val, height: f32) -> Node {
    Node {
        position_type: PositionType::Absolute,
        left: percent(f32::from(start) * 100. / 12.),
        top: px(top),
        width,
        height: px(height),
        ..default()
    }
}

fn lane(i: usize) -> f32 {
    AXIS + ROW * (i as f32 + 0.5)
}

fn span(weeks: u8) -> Val {
    percent(f32::from(weeks) * 100. / 12.)
}

fn tint(t: &Tokens, slot: Slot, i: usize, state: &Showcase) -> Rgba {
    if state.critical {
        if slot.slack == 0 { t.accent } else { t.muted }
    } else if state.pilot.progress(i) == 100 || TASKS[i].weeks == 0 {
        t.success
    } else if i == 1 {
        t.accent
    } else {
        t.accent_secondary
    }
}

pub(super) fn draw(c: &mut Commands, parent: Entity, t: &Tokens, compact: bool, state: &Showcase) {
    let slots = schedule(state.pilot.delay);
    let finish = slots[TASKS.len() - 1].end;
    let selected = state.task.min(TASKS.len() - 1);
    let task = &TASKS[selected];
    let slot = slots[selected];
    let title = style::spawn_line(
        c,
        parent,
        t,
        TextRole::Subtitle,
        format!(
            "MERIDIAN   /   User authentication     -     Launch W{finish}  ({})",
            if state.pilot.delay {
                "+2 weeks"
            } else {
                "on plan"
            }
        ),
    );
    c.entity(title).insert((
        UiKey::new("showcase.gantt.finish"),
        TextColor(style::color(if state.pilot.delay {
            t.sunset
        } else {
            t.success
        })),
    ));
    let controls = block(
        c,
        parent,
        Node {
            flex_shrink: 0.,
            flex_wrap: FlexWrap::Wrap,
            column_gap: px(8.),
            row_gap: px(4.),
            ..default()
        },
        Color::NONE,
    );
    let delay = control(
        c,
        controls,
        t,
        "delay",
        if state.pilot.delay {
            "Restore plan"
        } else {
            "Add 2 weeks to 813"
        },
        state.pilot.delay,
    );
    c.entity(delay)
        .observe(|_: On<Activate>, mut view: ResMut<Showcase>| {
            view.pilot.delay = !view.pilot.delay;
            view.task = 1;
        });
    let critical = control(c, controls, t, "critical", "Critical path", state.critical);
    c.entity(critical)
        .observe(|_: On<Activate>, mut view: ResMut<Showcase>| {
            view.critical = !view.critical;
        });

    let chart_height = AXIS + TASKS.len() as f32 * ROW;
    let chart = block(
        c,
        parent,
        Node {
            width: percent(100.),
            height: px(chart_height),
            flex_shrink: 0.,
            column_gap: px(if compact { 6. } else { 16. }),
            padding: UiRect::right(px(10.)),
            ..default()
        },
        style::color(t.field),
    );
    let labels = block(
        c,
        chart,
        Node {
            width: px(if compact { 98. } else { 200. }),
            flex_shrink: 0.,
            flex_direction: FlexDirection::Column,
            row_gap: px(2.),
            padding: UiRect::top(px(AXIS + 1.)),
            ..default()
        },
        Color::NONE,
    );
    let scale = c
        .spawn((
            Text::new(if compact {
                "WEEK"
            } else {
                "WORKSTREAM    /    WEEK"
            }),
            TextFont::from_font_size(12.),
            TextColor(style::color(t.muted)),
            crate::look::CondensedFont,
            Pickable::IGNORE,
            Node {
                position_type: PositionType::Absolute,
                left: px(8.),
                top: px(5.),
                ..default()
            },
        ))
        .id();
    c.entity(labels).add_child(scale);
    let grid = block(
        c,
        chart,
        Node {
            flex_grow: 1.,
            min_width: px(0.),
            ..default()
        },
        Color::NONE,
    );

    for week in 0..12 {
        let column = block(
            c,
            grid,
            Node {
                justify_content: JustifyContent::Center,
                align_items: AlignItems::FlexStart,
                border: UiRect::left(px(1.)),
                padding: UiRect::top(px(5.)),
                ..at(week, 0., span(1), chart_height)
            },
            if week % 2 == 0 {
                style::color(t.accent_secondary).with_alpha(0.046)
            } else {
                Color::NONE
            },
        );
        c.entity(column)
            .insert(BorderColor::all(style::color(t.panel_border)));
        if !compact || week % 2 == 1 {
            let number = if compact {
                format!("{}", week + 1)
            } else {
                format!("W{:02}", week + 1)
            };
            let tick = c
                .spawn((
                    Text::new(number),
                    TextFont::from_font_size(11.),
                    TextColor(style::color(t.muted)),
                    crate::look::CondensedFont,
                    Pickable::IGNORE,
                ))
                .id();
            c.entity(column).add_child(tick);
        }
    }

    // Draw elbows behind the tasks. For parallel branches, one trunk can
    // feed several successors and the final link spans the available slack.
    for (i, task) in TASKS.iter().enumerate() {
        let current = slots[i];
        for &j in task.after {
            let predecessor = slots[j];
            let line = if state.critical && current.slack == 0 && predecessor.slack == 0 {
                style::color(t.accent)
            } else {
                style::color(t.muted).with_alpha(0.70)
            };
            block(
                c,
                grid,
                at(predecessor.end, lane(j), px(2.), lane(i) - lane(j) + 1.),
                line,
            );
            if predecessor.end < current.start {
                block(
                    c,
                    grid,
                    at(
                        predecessor.end,
                        lane(i) - 1.,
                        span(current.start - predecessor.end),
                        2.,
                    ),
                    line,
                );
            }
        }
    }
    let baseline = schedule(false);
    for (i, item) in TASKS.iter().enumerate() {
        let s = slots[i];
        let caption = if compact || item.weeks == 0 {
            item.name.to_owned()
        } else {
            format!("{}     {}%", item.name, state.pilot.progress(i))
        };
        let row = control(c, labels, t, &format!("task.{i}"), &caption, i == selected);
        c.entity(row)
            .observe(move |_: On<Activate>, mut view: ResMut<Showcase>| view.task = i);
        let ink = style::color(tint(t, s, i, state));
        if i == selected {
            block(
                c,
                grid,
                at(0, lane(i) - 22., percent(100.), 44.),
                ink.with_alpha(0.10),
            );
        }
        if state.pilot.delay && s.end != baseline[i].end {
            // Keep the original target visible under the revised schedule.
            let before = baseline[i];
            let line = if item.weeks == 0 {
                at(before.end, lane(i) + 13., span(s.end - before.end), 3.)
            } else {
                at(before.start, lane(i) + 13., span(item.weeks), 3.)
            };
            block(c, grid, line, style::color(t.sunset));
        }
        if !compact {
            let caption = if item.weeks == 0 {
                format!("{}   /   W{finish}", item.team)
            } else {
                format!("{}   /   {} weeks", item.team, s.end - s.start)
            };
            let mut note = at(s.end, lane(i) - 8., px(126.), 16.);
            if s.end > 10 || item.weeks == 0 {
                if item.weeks > 0 {
                    note.top = px(lane(i) - 20.);
                }
                note.left = Val::Auto;
                note.right = span(12 - s.start);
                note.justify_content = JustifyContent::End;
            }
            note.padding = UiRect::horizontal(px(12.));
            let info = block(c, grid, note, Color::NONE);
            let label = c
                .spawn((
                    Text::new(caption),
                    TextFont::from_font_size(13.),
                    TextColor(ink),
                    crate::look::CondensedFont,
                    Pickable::IGNORE,
                ))
                .id();
            c.entity(info).add_child(label);
        }
        if item.weeks == 0 {
            let mark = block(
                c,
                grid,
                Node {
                    margin: UiRect::left(px(-6.)),
                    ..at(s.end, lane(i) - 6., px(12.), 12.)
                },
                ink,
            );
            c.entity(mark)
                .insert(UiTransform::from_rotation(Rot2::radians(
                    std::f32::consts::FRAC_PI_4,
                )));
            continue;
        }
        let bar = block(
            c,
            grid,
            Node {
                border_radius: BorderRadius::all(px(5.)),
                border: UiRect::all(px(1.)),
                overflow: Overflow::clip(),
                ..at(s.start, lane(i) - 9., span(s.end - s.start), 18.)
            },
            ink.with_alpha(0.18),
        );
        c.entity(bar).insert(BorderColor::all(ink));
        if state.pilot.progress(i) > 0 {
            block(
                c,
                bar,
                Node {
                    width: percent(f32::from(state.pilot.progress(i))),
                    height: percent(100.),
                    ..default()
                },
                ink,
            );
        }
    }

    let timing = if task.weeks == 0 {
        format!("End of W{finish}")
    } else {
        format!(
            "W{} - W{}   /   {}% complete",
            slot.start + 1,
            slot.end,
            state.pilot.progress(selected)
        )
    };
    let slack = if slot.slack == 0 {
        "Critical path".to_owned()
    } else {
        format!("{} weeks of float", slot.slack)
    };
    let detail = style::spawn_line(
        c,
        parent,
        t,
        TextRole::Subtitle,
        format!(
            "{}    /    {}    /    {timing}    /    {slack}",
            task.name, task.team
        ),
    );
    c.entity(detail).insert((
        UiKey::new("showcase.gantt.detail"),
        TextColor(style::color(t.accent_secondary)),
    ));
    let explanation = if task.after.is_empty() {
        "First task. Approve access rules before implementation and documentation begin.".to_owned()
    } else {
        let dependencies = task
            .after
            .iter()
            .map(|&j| TASKS[j].name)
            .collect::<Vec<_>>()
            .join(" and ");
        format!(
            "Starts after {dependencies}.  {}",
            if state.critical {
                "Pink marks work with no float."
            } else {
                "Solid fill shows completed work."
            }
        )
    };
    let note = if state.pilot.delay {
        format!("{explanation}  Gold shows the original plan and the launch slip.")
    } else {
        explanation
    };
    style::spawn_line(c, parent, t, TextRole::Hint, note);
}
