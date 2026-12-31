//! Linked business, operating and acquisition views of the fictional branch pilot.
use super::Showcase;
use crate::look::CondensedFont;
use crate::ui::{
    render::{
        focus::UiKey,
        style::{self, TextRole},
        widgets::button::{self, ButtonKind, ButtonSpec},
    },
    tokens::{Rgba, Tokens},
};
use bevy::{
    input_focus::tab_navigation::TabIndex,
    prelude::*,
    ui_widgets::{Activate, Button as WidgetButton},
};

type Block = (&'static str, &'static str, &'static str);
const CANVAS: &[Block] = &[
    (
        "Key partners",
        "Branch networks",
        "Partner branches nominate planners and provide a local lead to coordinate the first week.",
    ),
    (
        "Key activities",
        "Verify access",
        "Check all four sign-in scenarios in Contract #813 before enrolling the first branch.",
    ),
    (
        "Key resources",
        "Identity service",
        "The service and its support team make account recovery available during the pilot.",
    ),
    (
        "Value proposition",
        "Private plans in one workspace",
        "Planners can open the latest project plan at any branch without circulating copies by email.",
    ),
    (
        "Relationships",
        "Local champions",
        "Each branch champion runs a weekly clinic and reports sign-in problems to Operations.",
    ),
    (
        "Channels",
        "Guided pilot",
        "Invite branch leads to a walkthrough, then onboard their first team in the portal.",
    ),
    (
        "Customer segments",
        "Regional planning teams",
        "Start with planners who share project ownership across multiple branches.",
    ),
    (
        "Cost structure",
        "$1,200 monthly support + $10 per seat",
        "At 80 seats the sample monthly cost is $2,000, including $800 of variable costs.",
    ),
    (
        "Revenue streams",
        "$40 per active seat each month",
        "At 80 active seats the sample brings in $3,200 per month, leaving $1,200 after support and seat costs.",
    ),
];
const OPERATIONS: &[Block] = &[
    (
        "01   Security",
        "Approve policy",
        "Security defines who may enter the workspace. The Identity team receives the approved policy at the end of week 2.",
    ),
    (
        "02   Identity",
        "Build sign-in",
        "Identity delivers Contract #813 and its four scenarios to Quality. Enablement prepares the branch guide in parallel.",
    ),
    (
        "03   Quality",
        "Verify outcomes",
        "Quality checks sign-in, rejection, account recovery and expiry. A failed check returns the contract to Identity.",
    ),
    (
        "04   Operations",
        "Run pilot",
        "Operations needs both the guide and verification evidence. The release lead reviews branch feedback before launch.",
    ),
];
const MARKET: &[Block] = &[
    (
        "Reach",
        "500 invited planners",
        "Branch leads invite planners with shared projects. Count each person once across participating branches.",
    ),
    (
        "Interest",
        "300 walkthroughs",
        "60% of invited planners attend a guided workspace tour. Follow up with those who request trial access.",
    ),
    (
        "Activation",
        "120 trial seats",
        "40% of attendees sign in and open their first private plan. Track failures against Contract #813.",
    ),
    (
        "Conversion",
        "80 paid seats",
        "Two thirds of trial users convert. Review renewal intent with branch leads before the next billing cycle.",
    ),
];

fn child(c: &mut Commands, p: Entity, b: impl Bundle) -> Entity {
    let e = c.spawn(b).id();
    c.entity(p).add_child(e);
    e
}

fn band(c: &mut Commands, p: Entity, vertical: bool) -> Entity {
    child(
        c,
        p,
        Node {
            flex_direction: if vertical {
                FlexDirection::Column
            } else {
                FlexDirection::Row
            },
            row_gap: px(6.),
            column_gap: px(6.),
            width: percent(100.),
            flex_shrink: 0.,
            ..default()
        },
    )
}

struct Map<'a> {
    t: &'a Tokens,
    state: &'a Showcase,
    data: &'static [Block],
    compact: bool,
}

impl Map<'_> {
    fn tint(&self, i: usize) -> Rgba {
        let t = self.t;
        if self.state.strategy == 0 {
            match i {
                0..=2 => t.accent_secondary,
                3 => t.accent,
                4..=6 => t.success,
                _ => t.sunset,
            }
        } else {
            [t.accent_secondary, t.accent, t.sunset, t.success][i]
        }
    }

    fn tile(&self, c: &mut Commands, p: Entity, i: usize) {
        let selected = self.state.block == i;
        let tint = self.tint(i);
        let funnel = self.state.strategy == 2;
        let tile = child(
            c,
            p,
            (
                WidgetButton,
                ButtonKind::Ghost,
                TabIndex(0),
                UiKey::new(format!("showcase.strategy.block.{i}")),
                Node {
                    flex_basis: if !self.compact && !funnel {
                        px(0.)
                    } else {
                        Val::Auto
                    },
                    min_width: px(0.),
                    height: px(if funnel { 66. } else { 82. }),
                    min_height: px(if funnel { 66. } else { 82. }),
                    flex_grow: 1.,
                    flex_shrink: 0.,
                    padding: UiRect::all(px(2.)),
                    border: UiRect::all(px(1.)),
                    border_radius: BorderRadius::all(px(6.)),
                    ..default()
                },
                BackgroundColor(Color::NONE),
                BorderColor::all(Color::NONE),
            ),
        );
        c.entity(tile)
            .observe(move |_: On<Activate>, mut state: ResMut<Showcase>| state.block = i);
        let face = child(
            c,
            tile,
            (
                Pickable::IGNORE,
                Node {
                    width: percent(100.),
                    flex_direction: if funnel {
                        FlexDirection::Row
                    } else {
                        FlexDirection::Column
                    },
                    justify_content: if funnel {
                        JustifyContent::SpaceBetween
                    } else {
                        JustifyContent::Center
                    },
                    align_items: if funnel {
                        AlignItems::Center
                    } else {
                        AlignItems::Start
                    },
                    padding: UiRect::axes(px(10.), px(7.)),
                    row_gap: px(3.),
                    column_gap: px(8.),
                    border: if selected {
                        UiRect::all(px(2.))
                    } else {
                        UiRect::left(px(3.))
                    },
                    border_radius: BorderRadius::all(px(4.)),
                    ..default()
                },
                BackgroundColor(
                    style::color(self.t.wood)
                        .mix(&style::color(tint), if selected { 0.22 } else { 0.065 }),
                ),
                BorderColor::all(style::color(tint)),
            ),
        );
        let (title, summary, _) = self.data[i];
        let summary = match (self.state.strategy, i, self.state.pilot.verified()) {
            (0, 1, true) => "Access verified",
            (1, 2, true) => "4 / 4 passed",
            (1, 2, false) => "3 / 4 passed",
            (1, 3, true) => "Waiting for guide",
            (1, 3, false) => "Waiting for checks",
            _ => summary,
        };
        for (copy, size, ink) in [
            (title.to_uppercase(), 13., tint),
            (
                summary.to_owned(),
                if self.compact { 15. } else { 18. },
                self.t.ink,
            ),
        ] {
            child(
                c,
                face,
                (
                    Pickable::IGNORE,
                    Text::new(copy),
                    TextColor(style::color(ink)),
                    TextFont::from_font_size(size),
                    CondensedFont,
                    TextLayout {
                        linebreak: LineBreak::WordOrCharacter,
                        ..default()
                    },
                    Node {
                        width: percent(if funnel { 47. } else { 100. }),
                        ..default()
                    },
                ),
            );
        }
    }
}

pub(super) fn draw(c: &mut Commands, parent: Entity, t: &Tokens, compact: bool, state: &Showcase) {
    let (data, heading) = match state.strategy {
        0 => (CANVAS, "Business model canvas"),
        1 => (OPERATIONS, "Operating model   /   Branch pilot handoffs"),
        _ => (MARKET, "Go to market   /   16% forecast conversion"),
    };
    let map = Map {
        t,
        state,
        data,
        compact,
    };
    let tabs = band(c, parent, false);
    c.entity(tabs)
        .entry::<Node>()
        .and_modify(|mut n| n.flex_wrap = FlexWrap::Wrap);
    for (i, label) in ["Business model", "Operating model", "Go to market"]
        .into_iter()
        .enumerate()
    {
        let e = button::spawn_button(
            c,
            tabs,
            t,
            &ButtonSpec {
                key: format!("showcase.strategy.view.{i}"),
                label: label.into(),
                kind: if state.strategy == i {
                    ButtonKind::Primary
                } else {
                    ButtonKind::Default
                },
            },
        );
        c.entity(e).entry::<Node>().and_modify(|mut n| {
            n.min_height = px(44.);
            n.flex_grow = 1.;
        });
        c.entity(e)
            .observe(move |_: On<Activate>, mut s: ResMut<Showcase>| {
                s.strategy = i;
                s.block = 0;
            });
    }
    style::spawn_line(c, parent, t, TextRole::Title, heading);
    let focus = child(
        c,
        parent,
        (
            Node {
                flex_shrink: 0.,
                ..style::panel_node(t, 10.)
            },
            BackgroundColor(style::color(t.wood_dark)),
            BorderColor::all(style::color(map.tint(state.block))),
        ),
    );
    let (title, _, detail) = data[state.block];
    let label = style::spawn_line(c, focus, t, TextRole::Label, title.to_uppercase());
    c.entity(label)
        .insert(TextColor(style::color(map.tint(state.block))));
    let line = style::spawn_line(c, focus, t, TextRole::Subtitle, detail);
    c.entity(line)
        .insert(UiKey::new("showcase.strategy.detail"));
    match state.strategy {
        0 if !compact => {
            let main = band(c, parent, false);
            for indices in [&[0][..], &[1, 2], &[3], &[4, 5], &[6]] {
                let col = band(c, main, true);
                c.entity(col).entry::<Node>().and_modify(|mut n| {
                    n.width = px(0.);
                    n.flex_grow = 1.;
                    n.min_width = px(0.);
                    n.height = px(182.);
                });
                for &i in indices {
                    map.tile(c, col, i);
                }
            }
            let money = band(c, parent, false);
            for i in [7, 8] {
                map.tile(c, money, i);
            }
        }
        2 => {
            for (i, width) in [100., 60., 24., 16.].into_iter().enumerate() {
                let lane = band(c, parent, true);
                if !compact {
                    c.entity(lane).entry::<Node>().and_modify(move |mut n| {
                        // Fit labels in the narrow stages while preserving order.
                        n.width = percent(35. + width * 0.65);
                        n.align_self = AlignSelf::Center;
                    });
                }
                map.tile(c, lane, i);
            }
        }
        _ => {
            let path = band(c, parent, compact);
            for i in 0..data.len() {
                if i > 0 && state.strategy == 1 {
                    let arrow = child(
                        c,
                        path,
                        (
                            Pickable::IGNORE,
                            Text::new(if compact { "v" } else { ">" }),
                            TextFont::from_font_size(20.),
                            TextColor(style::color(t.muted)),
                            Node {
                                align_self: AlignSelf::Center,
                                ..default()
                            },
                        ),
                    );
                    c.entity(arrow).insert(CondensedFont);
                }
                map.tile(c, path, i);
            }
        }
    }
}
