//! Three views of the same fictional sign-in contract. All labels, messages and
//! explanations are local. Selecting a symbol changes only the inspector.
use super::Showcase;
use crate::look::CondensedFont;
use crate::model::pilot::{CASES, Outcome, Role};
use crate::ui::{
    render::{
        focus::UiKey,
        style::{self, TextRole},
        widgets::button::{self, ButtonKind, ButtonSpec},
    },
    tokens::Tokens,
};
use bevy::{
    input_focus::tab_navigation::TabIndex,
    prelude::*,
    ui_widgets::{Activate, Button as WidgetButton},
};

const CYAN: Color = Color::srgb(0.40, 0.88, 1.);
const ROSE: Color = Color::srgb(1., 0.51, 0.76);
const MINT: Color = Color::srgb(0.45, 0.96, 0.74);
const GOLD: Color = Color::srgb(1., 0.79, 0.43);
const INK: Color = Color::srgb(0.94, 0.97, 1.);

type Item = (&'static str, &'static str);
const LAYERS: &[Item] = &[
    (
        "Member sign-in",
        "The access team owns the member sign-in process. It relies on the application layer to check each identity.",
    ),
    (
        "Account access",
        "The business service lets members enter the Meridian portal. Its outcome is access to the correct account.",
    ),
    (
        "Verify identity",
        "The identity function checks the credentials and account state before authorizing a session.",
    ),
    (
        "Authentication",
        "The application service exposes one sign-in result to the business process. Failed checks never return a token.",
    ),
    (
        "Key operations",
        "The security module signs session tokens without exposing its private key to the application.",
    ),
    (
        "Token signing",
        "The technology service provides a signed token to the identity function after the checks pass.",
    ),
];
const PROCESS: &[Item] = &[
    (
        "Check credentials",
        "The identity service checks the submitted credentials against the member record.",
    ),
    (
        "Valid?",
        "This exclusive gateway chooses one route. Only valid credentials on an active account take the Yes branch.",
    ),
    (
        "Issue session",
        "The portal accepts a signed token and opens the member's workspace. The success path ends here.",
    ),
    (
        "Deny access",
        "The portal returns a generic refusal and records the attempt. The failure path ends without a token.",
    ),
];
const SEQUENCE: &[Item] = &[
    (
        "1  Sign in",
        "The portal calls the identity service and waits for a decision. This sequence follows a successful sign-in.",
    ),
    (
        "2  Sign token",
        "After validating the account, the identity service calls the signing service with the session claims.",
    ),
    (
        "3  Token",
        "The signer returns a signed token. The signing key stays inside the security module.",
    ),
    (
        "4  Session",
        "The identity service replies to the portal. The member can now open the workspace.",
    ),
];

const REFUSED: Item = (
    "1  Sign in",
    "The portal asks Identity to check the submitted account. No signing request follows.",
);
const RETRY: &[Item] = &[
    REFUSED,
    (
        "2  Retry",
        "The portal keeps the form available for another attempt.",
    ),
];
const RECOVERY: &[Item] = &[
    REFUSED,
    (
        "2  Recovery",
        "The account is locked. The portal offers a recovery route without granting access.",
    ),
];
const EXPIRY: &[Item] = &[
    (
        "1  Check",
        "The portal asks Identity whether the session still covers this private project.",
    ),
    (
        "2  Sign in",
        "The session expired. The portal asks the member to sign in again.",
    ),
];
const LOCKED_PROCESS: &[Item] = &[
    PROCESS[0],
    (
        "Valid?",
        "The credentials match, but the account is locked. The gateway takes the No branch.",
    ),
    PROCESS[2],
    (
        "Deny access",
        "The portal withholds the session and offers account recovery. No token is requested.",
    ),
];
const EXPIRED_PROCESS: &[Item] = &[
    (
        "Check session",
        "Identity checks the current session before returning private data.",
    ),
    ("Valid?", "An expired session takes the No branch."),
    ("Open project", "Only a valid session can grant access."),
    (
        "Sign in again",
        "Return to sign-in without revealing project details.",
    ),
];

pub(super) fn draw(
    commands: &mut Commands,
    parent: Entity,
    tokens: &Tokens,
    compact: bool,
    state: &Showcase,
) {
    let tabs = commands
        .spawn(Node {
            flex_shrink: 0.,
            flex_wrap: FlexWrap::Wrap,
            row_gap: px(4.),
            column_gap: px(5.),
            ..default()
        })
        .id();
    commands.entity(parent).add_child(tabs);
    let diagram = state.diagram.min(2);
    for (i, label) in ["ArchiMate", "BPMN", "UML"].iter().enumerate() {
        let tab = button::spawn_button(
            commands,
            tabs,
            tokens,
            &ButtonSpec {
                key: format!("demo.arch.tab.{i}"),
                label: (*label).into(),
                kind: if diagram == i {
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
                if compact {
                    n.padding = UiRect::horizontal(px(9.));
                    n.flex_grow = 1.;
                }
            });
        commands
            .entity(tab)
            .observe(move |_: On<Activate>, mut view: ResMut<Showcase>| {
                view.diagram = i;
                view.element = None;
            });
    }
    let case = &CASES[state.bdd];
    let observed = state.pilot.outcome(state.bdd);
    let outcome = observed.unwrap_or(case.expected);
    let signed = outcome == Outcome::Workspace;
    let trace = style::spawn_line(
        commands,
        parent,
        tokens,
        TextRole::Body,
        format!(
            "{}   /   {}",
            case.title,
            observed
                .map(Outcome::trace)
                .unwrap_or("Expected path. Run Gherkin to verify.")
        ),
    );
    commands.entity(trace).insert((
        UiKey::new("demo.arch.trace"),
        TextColor(if observed.is_none() {
            GOLD
        } else if signed {
            MINT
        } else {
            ROSE
        }),
    ));
    let sequence = match outcome {
        Outcome::Workspace => SEQUENCE,
        Outcome::Retry => RETRY,
        Outcome::ContactSupport => RECOVERY,
        Outcome::SignIn => EXPIRY,
    };
    let process = match outcome {
        Outcome::SignIn => EXPIRED_PROCESS,
        Outcome::ContactSupport => LOCKED_PROCESS,
        _ => PROCESS,
    };
    let (heading, items, height) = match diagram {
        0 => ("Layered view   /   Realization and serving", LAYERS, 286.),
        1 => ("Process   /   Exclusive decision", process, 345.),
        _ if signed => ("Sequence   /   Successful sign-in", sequence, 310.),
        _ => ("Sequence   /   No token requested", sequence, 190.),
    };
    let link = style::spawn_line(
        commands,
        parent,
        tokens,
        TextRole::Subtitle,
        format!("{heading}   /   {}", outcome.link(diagram)),
    );
    commands.entity(link).insert(UiKey::new("demo.arch.link"));
    let root = commands
        .spawn((
            Node {
                width: percent(100.),
                height: px(height),
                flex_shrink: 0.,
                border_radius: BorderRadius::all(px(10.)),
                ..default()
            },
            BackgroundColor(Color::srgb(0.035, 0.062, 0.114)),
        ))
        .id();
    commands.entity(parent).add_child(root);
    let selected = state
        .element
        .unwrap_or_else(|| outcome.focus(diagram))
        .min(items.len() - 1);
    let mut chart = Chart {
        commands,
        root,
        items,
        selected,
        compact,
        marks: Vec::new(),
    };
    match diagram {
        0 => chart.layers(outcome),
        1 => chart.process(signed),
        _ => chart.sequence(signed),
    }
    let (title, body) = items[selected];
    let detail = commands
        .spawn((
            Node {
                flex_shrink: 0.,
                border: UiRect::left(px(3.)),
                ..style::panel_node(tokens, 10.)
            },
            BackgroundColor(style::color(tokens.button)),
            BorderColor::all(style::color(tokens.accent_secondary)),
        ))
        .id();
    commands.entity(parent).add_child(detail);
    let line = style::spawn_line(commands, detail, tokens, TextRole::Subtitle, title);
    commands.entity(line).insert(UiKey::new("demo.arch.detail"));
    style::spawn_line(commands, detail, tokens, TextRole::Body, body);
}

// Horizontal coordinates follow the panel width. Vertical coordinates and
// narrow symbols stay in logical pixels so a gateway stays square on phones.
struct Chart<'a, 'w, 's> {
    commands: &'a mut Commands<'w, 's>,
    root: Entity,
    items: &'static [Item],
    selected: usize,
    compact: bool,
    marks: Vec<Entity>,
}

fn bounds(x: f32, y: f32, width: Val, h: f32) -> Node {
    Node {
        position_type: PositionType::Absolute,
        left: percent(x),
        top: px(y - h / 2.),
        width,
        height: px(h),
        align_items: AlignItems::Center,
        justify_content: JustifyContent::Center,
        ..default()
    }
}
fn centered() -> UiTransform {
    UiTransform::from_xy(percent(-50.), px(0.))
}

impl Chart<'_, '_, '_> {
    fn shape(&mut self, node: Node, color: Color) -> Entity {
        let e = self
            .commands
            .spawn((node, centered(), Pickable::IGNORE, BackgroundColor(color)))
            .id();
        self.commands.entity(self.root).add_child(e);
        e
    }

    fn text(&mut self, parent: Entity, label: &str, color: Color, size: f32) -> Entity {
        let text = self
            .commands
            .spawn((
                Text::new(label),
                TextColor(color),
                TextFont::from_font_size(size),
                TextLayout::justify(Justify::Center),
                Pickable::IGNORE,
                CondensedFont,
            ))
            .id();
        self.commands.entity(parent).add_child(text);
        text
    }

    fn caption(&mut self, x: f32, y: f32, width: f32, label: &str, color: Color) {
        let frame = self.shape(bounds(x, y, percent(width), 19.), Color::NONE);
        self.text(frame, label, color, if self.compact { 12. } else { 15. });
    }

    fn element(&mut self, i: usize, node: Node, accent: Color, kind: &str) {
        let active = self.selected == i;
        let gateway = kind == "X";
        let e = self
            .commands
            .spawn((
                WidgetButton,
                TabIndex(0),
                UiKey::new(format!("demo.arch.item.{i}")),
                if active {
                    ButtonKind::Primary
                } else {
                    ButtonKind::Default
                },
                Node {
                    flex_direction: FlexDirection::Column,
                    border: UiRect::all(px(if active { 2. } else { 1. })),
                    ..node
                },
                centered(),
                BackgroundColor::default(),
                BorderColor::default(),
            ))
            .observe(move |_: On<Activate>, mut view: ResMut<Showcase>| {
                view.element = Some(i);
            })
            .id();
        self.commands.entity(self.root).add_child(e);
        self.marks.push(e);
        if gateway {
            let mut transform = centered();
            transform.rotation = Rot2::degrees(45.);
            self.commands.entity(e).insert(transform);
            let mark = self.text(e, "X", INK, 23.);
            self.commands
                .entity(mark)
                .insert(UiTransform::from_rotation(Rot2::degrees(-45.)));
        } else {
            if !kind.is_empty() {
                self.text(
                    e,
                    kind,
                    if active { INK } else { accent },
                    if self.compact { 11. } else { 13. },
                );
            }
            self.text(
                e,
                self.items[i].0,
                if active || !kind.is_empty() {
                    INK
                } else {
                    accent
                },
                if self.compact { 15. } else { 19. },
            );
        }
    }

    fn vertical(&mut self, x: f32, a: f32, b: f32, ink: Color) {
        self.shape(bounds(x, (a + b) * 0.5, px(2.), (a - b).abs()), ink);
    }

    fn horizontal(&mut self, a: f32, b: f32, y: f32, ink: Color, dashed: bool) {
        let count = if dashed {
            if self.compact { 6 } else { 13 }
        } else {
            1
        };
        let step = (b - a) / count as f32;
        for i in 0..count {
            self.shape(
                bounds(
                    a + (i as f32 + 0.5) * step,
                    y,
                    percent(step.abs() * if dashed { 0.62 } else { 1. }),
                    2.,
                ),
                ink,
            );
        }
    }

    fn arrow(&mut self, x: f32, y: f32, angle: f32, ink: Color) {
        let e = self.shape(
            Node {
                border: UiRect {
                    right: px(2.),
                    top: px(2.),
                    ..default()
                },
                ..bounds(x, y, px(10.), 10.)
            },
            Color::NONE,
        );
        let mut transform = centered();
        transform.rotation = Rot2::degrees(45. + angle);
        self.commands
            .entity(e)
            .insert((transform, BorderColor::all(ink)));
    }

    /// A denied outcome marks the services it reaches. The theme owns a
    /// button's border, so the mark is a halo and a tag.
    fn mark(&mut self, i: usize, role: Role) {
        let Some(&e) = self.marks.get(i) else { return };
        let label = match role {
            Role::Active => return,
            Role::Affected => {
                self.commands.entity(e).insert(BoxShadow::new(
                    ROSE.with_alpha(0.8),
                    px(0.),
                    px(0.),
                    px(2.),
                    px(10.),
                ));
                "AFFECTED"
            }
            Role::Idle => "IDLE",
        };
        let (ink, fill) = if role == Role::Idle {
            (INK, Color::srgb(0.24, 0.28, 0.36))
        } else {
            (Color::srgb(0.12, 0.02, 0.07), ROSE)
        };
        let tag = self.text(e, label, ink, 12.);
        self.commands.entity(tag).insert((
            UiKey::new(format!("demo.arch.role.{i}")),
            BackgroundColor(fill),
            Node {
                position_type: PositionType::Absolute,
                top: px(-9.),
                right: px(18.),
                padding: UiRect::horizontal(px(6.)),
                ..default()
            },
        ));
    }

    fn layers(&mut self, outcome: Outcome) {
        let signed = outcome == Outcome::Workspace;
        for (i, (ink, left, right)) in [
            (GOLD, "BUSINESS PROCESS", "BUSINESS SERVICE"),
            (CYAN, "APPLICATION FUNCTION", "APPLICATION SERVICE"),
            (MINT, "TECHNOLOGY FUNCTION", "TECHNOLOGY SERVICE"),
        ]
        .into_iter()
        .enumerate()
        {
            let skipped = i == 2 && !signed;
            let ink = if skipped { INK.with_alpha(0.52) } else { ink };
            let y = 44. + i as f32 * 99.;
            self.shape(
                Node {
                    border_radius: BorderRadius::all(px(8.)),
                    ..bounds(50., y, percent(98.), 76.)
                },
                ink.with_alpha(0.085),
            );
            self.horizontal(43., 56., y, ink, true);
            self.arrow(55., y, 0., ink);
            self.vertical(54., y - 7., y + 7., ink);
            if !self.compact {
                self.caption(50., y - 17., 14., "realizes", ink);
            }
            if i > 0 {
                self.vertical(77., y - 29., y - 49., ink);
                self.horizontal(23., 77., y - 49., ink, false);
                self.vertical(23., y - 49., y - 62., ink);
                self.arrow(23., y - 63., -90., ink);
                self.caption(
                    12.,
                    y - 49.,
                    19.,
                    if skipped { "idle" } else { "serves" },
                    ink,
                );
            }
            for (j, (x, kind)) in [(23., left), (77., right)].into_iter().enumerate() {
                self.element(
                    i * 2 + j,
                    Node {
                        border_radius: BorderRadius::all(px(if j == 1 { 29. } else { 9. })),
                        ..bounds(x, y, percent(40.), 58.)
                    },
                    ink,
                    kind,
                );
                self.mark(i * 2 + j, outcome.role(i * 2 + j));
            }
        }
    }

    fn event(&mut self, x: f32, y: f32, end: bool, ink: Color) {
        let e = self.shape(
            Node {
                border_radius: BorderRadius::MAX,
                border: UiRect::all(px(if end { 4. } else { 1.5 })),
                ..bounds(x, y, px(26.), 26.)
            },
            Color::NONE,
        );
        self.commands.entity(e).insert(BorderColor::all(ink));
    }

    fn process(&mut self, signed: bool) {
        self.event(50., 22., false, CYAN);
        self.caption(28., 22., 32., "Request", CYAN);
        self.vertical(50., 35., 54., CYAN);
        self.arrow(50., 48., 90., CYAN);
        self.element(
            0,
            Node {
                border_radius: BorderRadius::all(px(10.)),
                ..bounds(50., 78., percent(48.), 48.)
            },
            CYAN,
            "",
        );
        self.vertical(50., 102., 124., CYAN);
        self.arrow(50., 117., 90., CYAN);
        self.caption(74., 156., 26., "Valid?", GOLD);
        self.element(1, bounds(50., 156., px(46.), 46.), GOLD, "X");
        self.vertical(50., 188., 203., GOLD);
        for (i, (x, ink, choice)) in [(24., MINT, "Yes"), (76., ROSE, "No")]
            .into_iter()
            .enumerate()
        {
            let on_path = (i == 0) == signed;
            let ink = if on_path { ink } else { INK.with_alpha(0.48) };
            self.horizontal(50., x, 203., ink, !on_path);
            self.caption((50. + x) / 2., 190., 14., choice, ink);
            self.vertical(x, 203., 231., ink);
            self.arrow(x, 224., 90., ink);
            self.element(
                i + 2,
                Node {
                    border_radius: BorderRadius::all(px(10.)),
                    ..bounds(x, 255., percent(42.), 48.)
                },
                ink,
                "",
            );
            self.vertical(x, 279., 300., ink);
            self.arrow(x, 293., 90., ink);
            self.event(x, 314., true, ink);
        }
    }

    fn sequence(&mut self, signed: bool) {
        for (x, label, ink) in [
            (12., "Portal", CYAN),
            (50., "Identity", ROSE),
            (
                88.,
                if signed { "Signer" } else { "Idle" },
                if signed { MINT } else { INK.with_alpha(0.5) },
            ),
        ] {
            let head = self.shape(
                Node {
                    border: UiRect::all(px(1.)),
                    ..bounds(x, 27., percent(22.), 36.)
                },
                ink.with_alpha(0.12),
            );
            self.commands.entity(head).insert(BorderColor::all(ink));
            self.text(head, label, ink, if self.compact { 15. } else { 18. });
            for i in 0..if signed { 25 } else { 13 } {
                self.vertical(
                    x,
                    45. + i as f32 * 10.,
                    51. + i as f32 * 10.,
                    ink.with_alpha(0.52),
                );
            }
        }
        let duration = if signed { 183. } else { 61. };
        for (x, ink) in [(12., CYAN), (50., ROSE)] {
            self.shape(bounds(x, 106. + duration * 0.5, px(7.), duration), ink);
        }
        if signed {
            self.shape(bounds(88., 198., px(7.), 62.), MINT);
        }
        let messages: &[_] = if signed {
            &[
                (12., 50., CYAN),
                (50., 88., ROSE),
                (88., 50., MINT),
                (50., 12., ROSE),
            ]
        } else {
            &[(12., 50., CYAN), (50., 12., ROSE)]
        };
        for (i, &(from, to, ink)) in messages.iter().enumerate() {
            let y = 106. + i as f32 * 61.;
            self.horizontal(from, to, y, ink, from > to);
            let right = from < to;
            self.arrow(
                to + if right { -1.5 } else { 1.5 },
                y,
                if right { 0. } else { 180. },
                ink,
            );
            self.element(
                i,
                Node {
                    border_radius: BorderRadius::all(px(6.)),
                    ..bounds((from + to) / 2., y - 29., percent(32.), 44.)
                },
                ink,
                "",
            );
        }
    }
}
