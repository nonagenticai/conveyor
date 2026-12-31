//! Contract 813 as a heist board. No credential fields, network reads or session
//! changes. The example's expected outcomes are independent of its simulator.
use super::Showcase;
use crate::building::materials;
use crate::look::CondensedFont;
use crate::model::contract_art::{self, FRAME_SLICE, Picture};
use crate::model::contract_board::{self as plan, CABLES, Cable, Card, Source};
use crate::model::pilot::{CASES, Stamp};
use crate::ui::render::focus::UiKey;
use crate::ui::render::style::color;
use crate::ui::render::widgets::button::{self, ButtonKind, ButtonSpec};
use crate::ui::tokens::{Rgba, Tokens};
use bevy::asset::RenderAssetUsages;
use bevy::input_focus::tab_navigation::TabIndex;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use bevy::ui_widgets::{Activate, Button as WidgetButton};

const STEPS: [&str; 3] = ["GIVEN", "WHEN", "THEN"];
const STORY: [(&str, &str); 3] = [
    ("AS A", "Meridian planner"),
    ("I WANT", "to sign in"),
    ("SO THAT", "I can review private projects"),
];

// The paper stays cream in both contrast modes, so its inks are fixed too.
const PAPER: Color = Color::srgb(0.95, 0.915, 0.835);
const PENCIL: Rgba = Rgba::rgb(0.10, 0.10, 0.15);
const LABEL: Rgba = Rgba::rgb(0.60, 0.10, 0.31);

/// The board's generated pictures, uploaded the first time it opens.
pub(super) struct Art {
    frame: Handle<Image>,
    star: Handle<Image>,
    pin: Handle<Image>,
    portrait: Handle<Image>,
    photos: [Handle<Image>; CASES.len()],
}

impl Art {
    pub(super) fn new(images: &mut Assets<Image>) -> Self {
        let frame = contract_art::frame();
        // Mips would blend across the nine slices, so the frame has none.
        let frame = images.add(Image::new(
            Extent3d {
                width: frame.width,
                height: frame.height,
                depth_or_array_layers: 1,
            },
            TextureDimension::D2,
            frame.data,
            TextureFormat::Rgba8UnormSrgb,
            RenderAssetUsages::RENDER_WORLD,
        ));
        let mut add =
            |p: Picture| images.add(materials::image(p.width, p.height, p.data, true, false));
        Self {
            frame,
            star: add(contract_art::star()),
            pin: add(contract_art::pin()),
            portrait: add(contract_art::portrait()),
            photos: std::array::from_fn(|i| add(contract_art::photo(i))),
        }
    }
}

/// A stamp on its way down to the paper, in seconds since it left the hand.
#[derive(Component, Default)]
pub(super) struct Landing(f32);

const LAND: f32 = 0.2;

pub(super) fn land(
    delta: f32,
    stamps: &mut Query<(Entity, &mut Landing, &mut UiTransform)>,
    commands: &mut Commands,
) {
    for (entity, mut stamp, mut pose) in stamps {
        stamp.0 = (stamp.0 + delta).min(LAND);
        let left = 1. - stamp.0 / LAND;
        pose.scale = Vec2::splat(1. + 1.1 * left * left);
        if stamp.0 >= LAND {
            commands.entity(entity).remove::<Landing>();
        }
    }
}

struct Board<'a, 'w, 's> {
    c: &'a mut Commands<'w, 's>,
    t: &'a Tokens,
    art: &'a Art,
    state: &'a Showcase,
    compact: bool,
}

fn column(gap: f32) -> Node {
    Node {
        flex_direction: FlexDirection::Column,
        row_gap: px(gap),
        flex_shrink: 0.,
        ..default()
    }
}

fn row(gap: f32) -> Node {
    Node {
        width: percent(100.),
        align_items: AlignItems::Center,
        column_gap: px(gap),
        flex_shrink: 0.,
        ..default()
    }
}

/// Place a node on the stage.
fn placed(card: Card) -> Node {
    Node {
        position_type: PositionType::Absolute,
        left: percent(card.x),
        top: percent(card.y),
        width: percent(card.w),
        height: percent(card.h),
        ..default()
    }
}

fn halo(ink: Color, alpha: f32, blur: f32) -> BoxShadow {
    BoxShadow::new(ink.with_alpha(alpha), px(0.), px(0.), px(1.), px(blur))
}

impl Board<'_, '_, '_> {
    fn add(&mut self, parent: Entity, bundle: impl Bundle) -> Entity {
        let e = self.c.spawn((Pickable::IGNORE, bundle)).id();
        self.c.entity(parent).add_child(e);
        e
    }

    fn text(&mut self, parent: Entity, copy: impl Into<String>, size: f32, ink: Rgba) -> Entity {
        self.add(
            parent,
            (
                Text::new(copy.into()),
                TextFont::from_font_size(size),
                TextColor(color(ink)),
                CondensedFont,
            ),
        )
    }

    fn picture(&mut self, parent: Entity, image: Handle<Image>, ink: Color, node: Node) -> Entity {
        self.add(
            parent,
            (
                ImageNode::new(image)
                    .with_color(ink)
                    .with_mode(NodeImageMode::Stretch),
                node,
            ),
        )
    }

    /// The transparent button around a drawn card. The theme owns its border,
    /// which is where the keyboard focus ring shows.
    fn hotspot(&mut self, parent: Entity, key: String, node: Node) -> Entity {
        let e = self
            .c
            .spawn((
                WidgetButton,
                ButtonKind::Ghost,
                TabIndex(0),
                UiKey::new(key),
                Node {
                    padding: UiRect::all(px(2.)),
                    border: UiRect::all(px(2.)),
                    min_width: px(0.),
                    min_height: px(44.),
                    flex_shrink: 0.,
                    ..node
                },
                BackgroundColor(Color::NONE),
                BorderColor::all(Color::NONE),
            ))
            .id();
        self.c.entity(parent).add_child(e);
        e
    }

    fn pin(&mut self, card: Entity, ink: Rgba) {
        self.picture(
            card,
            self.art.pin.clone(),
            color(ink),
            Node {
                position_type: PositionType::Absolute,
                left: percent(50.),
                top: px(-11.),
                width: px(24.),
                height: px(24.),
                margin: UiRect::left(px(-11.)),
                ..default()
            },
        );
    }

    /// Two borders with one rounded corner make each elbow of a cable.
    fn cable(&mut self, stage: Entity, cable: &Cable) {
        let t = self.t;
        let hues = [t.accent_secondary, t.accent, t.success];
        let pilot = self.state.pilot;
        let (start, lit) = match cable.source {
            Source::Story => (t.accent, pilot.lit(cable.target)),
            Source::Clause(i) => (hues[i], pilot.lit(cable.target)),
            // Only the open scenario's photograph feeds the clauses.
            Source::Photo(i) => (
                t.accent_secondary,
                i == self.state.bdd && pilot.lit(cable.target),
            ),
        };
        let strength = if lit { 0.95 } else { 0.24 };
        let inks = [start, hues[cable.target]].map(|ink| color(ink).with_alpha(strength));
        let ([ax, ay], [bx, by]) = (cable.from, cable.to);
        let centre = if cable.upright {
            [(ax + bx) / 2., cable.turn]
        } else {
            [cable.turn, (ay + by) / 2.]
        };
        for (i, [x, y]) in [cable.from, cable.to].into_iter().enumerate() {
            let line = px(if lit { 2. } else { 1.5 });
            let (left, top) = (x <= centre[0], y <= centre[1]);
            // An upright cable runs along its outer side, then along the turn.
            let (edge_left, edge_top) = if cable.upright {
                (left, !top)
            } else {
                (!left, top)
            };
            let mut border = UiRect::ZERO;
            if edge_left {
                border.left = line;
            } else {
                border.right = line;
            }
            if edge_top {
                border.top = line;
            } else {
                border.bottom = line;
            }
            let bend = CornerRadius::from(px(9.));
            let mut radius = BorderRadius::ZERO;
            match (edge_left, edge_top) {
                (true, true) => radius.top_left = bend,
                (true, false) => radius.bottom_left = bend,
                (false, true) => radius.top_right = bend,
                (false, false) => radius.bottom_right = bend,
            }
            self.add(
                stage,
                (
                    Node {
                        border,
                        border_radius: radius,
                        ..placed(Card {
                            x: x.min(centre[0]),
                            y: y.min(centre[1]),
                            w: (x - centre[0]).abs(),
                            h: (y - centre[1]).abs(),
                        })
                    },
                    BorderColor::all(inks[i]),
                ),
            );
        }
    }

    // Sockets sit above the cards they join, so they are drawn last.
    fn sockets(&mut self, stage: Entity, cable: &Cable) {
        let t = self.t;
        let hues = [t.accent_secondary, t.accent, t.success];
        let start = match cable.source {
            Source::Story => t.accent,
            Source::Clause(i) => hues[i],
            Source::Photo(_) => t.accent_secondary,
        };
        for ([x, y], ink) in [(cable.from, start), (cable.to, hues[cable.target])] {
            let glow = color(ink);
            self.add(
                stage,
                (
                    Node {
                        position_type: PositionType::Absolute,
                        left: percent(x),
                        top: percent(y),
                        width: px(9.),
                        height: px(9.),
                        margin: UiRect {
                            left: px(-4.5),
                            top: px(-4.5),
                            ..default()
                        },
                        border_radius: BorderRadius::MAX,
                        ..default()
                    },
                    BackgroundColor(glow),
                    halo(glow, 0.7, 7.),
                ),
            );
        }
    }

    fn story(&mut self, parent: Entity, node: Node) {
        let card = self.add(
            parent,
            (
                Node {
                    padding: UiRect::all(px(9.)),
                    column_gap: px(12.),
                    ..node
                },
                BackgroundColor(PAPER),
                UiTransform::from_rotation(Rot2::degrees(if self.compact { 0. } else { -1.6 })),
                BoxShadow::new(
                    Color::BLACK.with_alpha(0.6),
                    px(3.),
                    px(6.),
                    px(0.),
                    px(12.),
                ),
            ),
        );
        self.picture(
            card,
            self.art.portrait.clone(),
            Color::WHITE,
            Node {
                height: percent(100.),
                aspect_ratio: Some(184. / 232.),
                flex_shrink: 0.,
                ..default()
            },
        );
        let copy = self.add(
            card,
            Node {
                flex_grow: 1.,
                flex_basis: px(0.),
                min_width: px(0.),
                justify_content: JustifyContent::Center,
                ..column(3.)
            },
        );
        for (label, line) in STORY {
            self.text(copy, label, 12., LABEL);
            self.text(copy, line, if self.compact { 16. } else { 18. }, PENCIL);
        }
        self.pin(card, self.t.accent);
    }

    fn photo(&mut self, parent: Entity, i: usize, node: Node) {
        let t = self.t;
        let open = i == self.state.bdd;
        let tilt = [2.4, -2.2, -2.8, 2.];
        let card = self.hotspot(parent, format!("showcase.bdd.scenario.{i}"), node);
        self.c.entity(card).insert((
            UiTransform::from_rotation(Rot2::degrees(if self.compact { 0. } else { tilt[i] })),
            if open {
                halo(color(t.accent_secondary), 0.75, 16.)
            } else {
                BoxShadow::new(
                    Color::BLACK.with_alpha(0.55),
                    px(2.),
                    px(5.),
                    px(0.),
                    px(10.),
                )
            },
        ));
        self.c
            .entity(card)
            .observe(move |_: On<Activate>, mut s: ResMut<Showcase>| {
                s.bdd = i;
                s.element = None;
                s.step = 0;
            });
        let face = self.add(
            card,
            (
                Node {
                    width: percent(100.),
                    height: percent(100.),
                    padding: UiRect::new(px(6.), px(6.), px(6.), px(3.)),
                    ..column(2.)
                },
                BackgroundColor(PAPER),
            ),
        );
        self.picture(
            face,
            self.art.photos[i].clone(),
            Color::WHITE,
            Node {
                width: percent(100.),
                flex_grow: 1.,
                flex_basis: px(0.),
                min_height: px(0.),
                ..default()
            },
        );
        let caption = self.text(face, format!("0{}  {}", i + 1, CASES[i].title), 15., PENCIL);
        self.c.entity(caption).insert(Node {
            align_self: AlignSelf::Center,
            flex_shrink: 0.,
            ..default()
        });
        let pilot = self.state.pilot;
        let stamp = pilot.stamp(i);
        let ink = match stamp {
            Stamp::Verified => Rgba::rgb(0.03, 0.40, 0.23),
            Stamp::Evidence => Rgba::rgb(0.68, 0.10, 0.17),
            Stamp::Pending => Rgba::rgb(0.42, 0.31, 0.08),
            Stamp::Failed => Rgba::rgb(0.60, 0., 0.),
        };
        let mark = self.add(
            card,
            (
                Node {
                    position_type: PositionType::Absolute,
                    right: px(if self.compact { 6. } else { -12. }),
                    bottom: px(25.),
                    padding: UiRect::axes(px(6.), px(1.)),
                    border: UiRect::all(px(2.5)),
                    border_radius: BorderRadius::all(px(3.)),
                    ..default()
                },
                BackgroundColor(PAPER.with_alpha(0.88)),
                BorderColor::all(color(ink)),
                UiTransform::from_rotation(Rot2::degrees([-11., 9., -8., -12.][i])),
            ),
        );
        if pilot.landing() == Some(i) {
            self.c.entity(mark).insert(Landing::default());
        }
        let label = self.text(mark, stamp.label(), 17., ink);
        self.c
            .entity(label)
            .insert(UiKey::new(format!("showcase.bdd.stamp.{i}")));
        self.pin(
            card,
            if i % 2 == 0 {
                t.accent_secondary
            } else {
                t.accent
            },
        );
    }

    fn clause(&mut self, parent: Entity, i: usize, node: Node) {
        let t = self.t;
        let tint = color([t.accent_secondary, t.accent, t.success][i]);
        let lit = self.state.pilot.lit(i);
        let selected = self.state.step == i;
        let card = self.hotspot(
            parent,
            format!("showcase.bdd.step.{i}"),
            Node {
                border_radius: BorderRadius::all(px(12.)),
                ..node
            },
        );
        self.c.entity(card).insert(halo(
            tint,
            match (lit, selected) {
                (false, _) => 0.,
                (_, true) => 0.62,
                _ => 0.26,
            },
            if selected { 20. } else { 12. },
        ));
        self.c
            .entity(card)
            .observe(move |_: On<Activate>, mut s: ResMut<Showcase>| s.step = i);
        let face = self.add(
            card,
            (
                Node {
                    width: percent(100.),
                    height: percent(100.),
                    border: UiRect::all(px(if selected { 3. } else { 2. })),
                    border_radius: BorderRadius::all(px(9.)),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    padding: UiRect::axes(px(12.), px(4.)),
                    ..column(2.)
                },
                BackgroundColor(color(t.wood_dark).mix(
                    &tint,
                    match (lit, selected) {
                        (false, _) => 0.,
                        (_, true) => 0.24,
                        _ => 0.10,
                    },
                )),
                BorderColor::all(tint.with_alpha(if lit { 1. } else { 0.3 })),
            ),
        );
        let heading = self.text(face, STEPS[i], 22., t.ink);
        self.c.entity(heading).insert(TextColor(tint));
        let copy = self.text(
            face,
            CASES[self.state.bdd].clauses[i],
            if self.compact { 18. } else { 20. },
            t.ink,
        );
        self.c
            .entity(copy)
            .insert(TextLayout::justify(Justify::Center));
    }

    fn mission(&mut self, parent: Entity, node: Node) {
        let t = self.t;
        let side = if self.compact {
            AlignItems::Start
        } else {
            AlignItems::End
        };
        let goal = self.add(
            parent,
            Node {
                align_items: side,
                flex_direction: FlexDirection::Column,
                row_gap: px(1.),
                ..node
            },
        );
        self.text(goal, "MISSION OBJECTIVE", 15., t.accent_secondary);
        let size = if self.compact { 22. } else { 27. };
        self.text(goal, "VERIFY CONTRACT", size, t.ink);
        let progress = self.text(
            goal,
            format!("{} / 4 SCENARIOS PASSED", self.state.pilot.passed()),
            17.,
            if self.state.pilot.verified() {
                t.success
            } else {
                t.sunset
            },
        );
        self.c
            .entity(progress)
            .insert(UiKey::new("showcase.bdd.progress"));
        if !self.compact {
            self.text(
                goal,
                format!("@verify-813.{}", self.state.bdd + 1),
                15.,
                t.muted,
            );
        }
    }

    fn evidence(&mut self, parent: Entity, node: Node) {
        let t = self.t;
        let step = self.state.step;
        let slip = self.add(
            parent,
            (
                Node {
                    border: UiRect::left(px(5.)),
                    padding: UiRect::axes(px(13.), px(7.)),
                    justify_content: JustifyContent::Center,
                    flex_direction: FlexDirection::Column,
                    row_gap: px(3.),
                    ..node
                },
                BackgroundColor(PAPER),
                BorderColor::all(color([t.accent_secondary, t.accent, t.success][step])),
            ),
        );
        self.text(
            slip,
            format!(
                "EVIDENCE   /   @verify-813.{}   /   {}",
                self.state.bdd + 1,
                STEPS[step]
            ),
            13.,
            LABEL,
        );
        let copy = self.text(slip, CASES[self.state.bdd].evidence[step], 18., PENCIL);
        self.c
            .entity(copy)
            .insert(UiKey::new("showcase.bdd.evidence"));
    }

    fn result(&mut self, parent: Entity, node: Node) {
        let t = self.t;
        let (line, ink) = match self.state.pilot.stamp(self.state.bdd) {
            Stamp::Pending if self.state.pilot.running() => {
                ("Running the contract suite.", t.muted)
            }
            Stamp::Pending => ("Pending. Simulate all 4 to finish the contract.", t.sunset),
            Stamp::Failed => ("Failed. The result differs from the contract.", t.danger),
            Stamp::Evidence | Stamp::Verified => {
                (CASES[self.state.bdd].expected.trace(), t.success)
            }
        };
        let holder = self.add(
            parent,
            Node {
                align_items: AlignItems::Center,
                ..node
            },
        );
        let copy = self.text(holder, line, 17., ink);
        self.c
            .entity(copy)
            .insert(UiKey::new("showcase.bdd.result"));
    }

    fn status(&mut self, parent: Entity, node: Node) {
        let t = self.t;
        let pilot = self.state.pilot;
        let block = self.add(
            parent,
            Node {
                align_items: if self.compact {
                    AlignItems::Start
                } else {
                    AlignItems::End
                },
                justify_content: JustifyContent::Center,
                flex_direction: FlexDirection::Column,
                row_gap: px(4.),
                ..node
            },
        );
        let (word, ink) = if pilot.running() {
            ("RUNNING", t.accent_secondary)
        } else if pilot.verified() {
            ("VERIFIED", t.success)
        } else {
            ("AWAITING RUN", t.sunset)
        };
        for (key, line) in [
            ("status", format!("STATUS:  {word}")),
            ("dod", format!("DOD:  {}% VERIFIED", pilot.progress(3))),
        ] {
            let e = self.text(block, line, 18., ink);
            self.c
                .entity(e)
                .insert(UiKey::new(format!("showcase.bdd.{key}")));
        }
        let ready = self.add(
            block,
            Node {
                align_items: AlignItems::Center,
                column_gap: px(3.),
                ..default()
            },
        );
        self.text(ready, "INVEST: ", 18., t.ink);
        for letter in ["I", "N", "V", "E", "S", "T"] {
            let tile = self.add(
                ready,
                (
                    Node {
                        width: px(20.),
                        height: px(22.),
                        border: UiRect::all(px(1.5)),
                        border_radius: BorderRadius::all(px(3.)),
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::Center,
                        ..default()
                    },
                    BorderColor::all(color(t.success)),
                    BackgroundColor(color(t.success).with_alpha(0.12)),
                ),
            );
            self.text(tile, letter, 15., t.success);
        }
    }

    fn action(&mut self, parent: Entity, node: Node) {
        let pilot = self.state.pilot;
        let run = button::spawn_button(
            self.c,
            parent,
            self.t,
            &ButtonSpec {
                key: "showcase.bdd.run".into(),
                label: if pilot.running() {
                    "Skip to result"
                } else if pilot.simulated() {
                    "Reset simulation"
                } else {
                    "Simulate all 4"
                }
                .into(),
                kind: ButtonKind::Primary,
            },
        );
        self.c.entity(run).insert(Node {
            min_height: px(44.),
            padding: UiRect::axes(px(12.), px(6.)),
            border: UiRect::all(px(1.)),
            border_radius: BorderRadius::all(px(8.)),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..node
        });
        self.c
            .entity(run)
            .observe(|_: On<Activate>, mut state: ResMut<Showcase>| {
                state.element = None;
                if state.pilot.simulated() {
                    state.pilot.reset();
                    state.bdd = 0;
                    state.step = 0;
                } else {
                    state.pilot.run(super::reduced_motion());
                    state.step = if state.pilot.running() { 0 } else { 2 };
                }
            });
    }

    fn header(&mut self, board: Entity) {
        let t = self.t;
        let bar = self.add(
            board,
            Node {
                justify_content: JustifyContent::SpaceBetween,
                flex_wrap: FlexWrap::Wrap,
                row_gap: px(4.),
                ..row(12.)
            },
        );
        let title = self.add(
            bar,
            Node {
                max_width: percent(100.),
                ..column(0.)
            },
        );
        self.text(
            title,
            "HEIST BOARD   /   FICTIONAL RECORDS, CLOSE TO RESET",
            13.,
            t.accent_secondary,
        );
        let line = self.add(
            title,
            Node {
                flex_wrap: FlexWrap::Wrap,
                column_gap: px(9.),
                ..default()
            },
        );
        let size = if self.compact { 24. } else { 29. };
        self.text(line, "CONTRACT #813", size, t.accent);
        if !self.compact {
            self.text(line, "//", size, t.accent_secondary);
        }
        self.text(line, "USER AUTHENTICATION", size, t.ink);
        let rating = self.add(
            bar,
            Node {
                column_gap: px(3.),
                ..default()
            },
        );
        let side = if self.compact { 24. } else { 32. };
        for i in 0..CASES.len() {
            let ink = if i < self.state.pilot.passed() {
                color(t.accent)
            } else {
                Color::WHITE.with_alpha(0.2)
            };
            self.picture(
                rating,
                self.art.star.clone(),
                ink,
                Node {
                    width: px(side),
                    height: px(side),
                    ..default()
                },
            );
        }
    }

    /// The desktop board: pinned cards joined by cables.
    fn stage(&mut self, board: Entity) {
        let stage = self.add(
            board,
            Node {
                width: percent(100.),
                flex_grow: 1.,
                flex_shrink: 0.,
                min_height: px(plan::MIN_STAGE),
                ..default()
            },
        );
        // Quiet cables first, so the live route is never crossed out.
        for live in [false, true] {
            for cable in &CABLES {
                let quiet = matches!(cable.source, Source::Photo(i) if i != self.state.bdd);
                if quiet != live {
                    self.cable(stage, cable);
                }
            }
        }
        self.story(stage, placed(plan::STORY));
        for (i, card) in plan::PHOTOS.into_iter().enumerate() {
            self.photo(stage, i, placed(card));
        }
        for (i, card) in plan::CLAUSES.into_iter().enumerate() {
            self.clause(stage, i, placed(card));
        }
        for cable in &CABLES {
            self.sockets(stage, cable);
        }
        self.mission(stage, placed(plan::MISSION));
        self.evidence(stage, placed(plan::EVIDENCE));
        self.result(stage, placed(plan::RESULT));
        self.status(stage, placed(plan::STATUS));
        self.action(stage, placed(plan::ACTION));
    }

    /// The phone board: the same cards in reading order.
    fn stack(&mut self, board: Entity) {
        let full = || Node {
            width: percent(100.),
            flex_shrink: 0.,
            ..default()
        };
        let top = self.add(
            board,
            Node {
                justify_content: JustifyContent::SpaceBetween,
                ..row(8.)
            },
        );
        self.mission(top, default());
        self.action(top, default());
        self.story(
            board,
            Node {
                height: px(138.),
                margin: UiRect::vertical(px(6.)),
                ..full()
            },
        );
        let photos = self.add(
            board,
            Node {
                flex_wrap: FlexWrap::Wrap,
                justify_content: JustifyContent::SpaceBetween,
                row_gap: px(16.),
                margin: UiRect::vertical(px(6.)),
                ..full()
            },
        );
        for i in 0..CASES.len() {
            self.photo(
                photos,
                i,
                Node {
                    width: percent(47.5),
                    height: px(136.),
                    ..default()
                },
            );
        }
        let flow = self.add(
            board,
            Node {
                align_items: AlignItems::Center,
                width: percent(100.),
                ..column(0.)
            },
        );
        let t = self.t;
        for (i, ink) in [t.accent_secondary, t.accent, t.success]
            .into_iter()
            .enumerate()
        {
            if i > 0 {
                let lit = self.state.pilot.lit(i);
                self.add(
                    flow,
                    (
                        Node {
                            width: px(3.),
                            height: px(16.),
                            flex_shrink: 0.,
                            ..default()
                        },
                        BackgroundColor(color(ink).with_alpha(if lit { 1. } else { 0.25 })),
                    ),
                );
            }
            self.clause(
                flow,
                i,
                Node {
                    height: px(82.),
                    ..full()
                },
            );
        }
        self.evidence(board, full());
        self.result(board, full());
        self.status(board, full());
    }
}

pub(super) fn draw(
    commands: &mut Commands,
    parent: Entity,
    tokens: &Tokens,
    compact: bool,
    state: &Showcase,
    art: &Art,
) {
    let mut b = Board {
        c: commands,
        t: tokens,
        art,
        state,
        compact,
    };
    let board = b.add(
        parent,
        Node {
            width: percent(100.),
            flex_grow: 1.,
            padding: if compact {
                UiRect::axes(px(14.), px(18.))
            } else {
                UiRect::new(px(26.), px(26.), px(15.), px(16.))
            },
            ..column(if compact { 10. } else { 7. })
        },
    );
    b.add(
        board,
        (
            Node {
                position_type: PositionType::Absolute,
                left: px(0.),
                top: px(0.),
                width: percent(100.),
                height: percent(100.),
                ..default()
            },
            ImageNode::new(art.frame.clone()).with_mode(NodeImageMode::Sliced(TextureSlicer {
                border: BorderRect::all(FRAME_SLICE),
                max_corner_scale: 0.5,
                ..default()
            })),
        ),
    );
    b.header(board);
    if compact {
        b.stack(board);
    } else {
        b.stage(board);
    }
}
