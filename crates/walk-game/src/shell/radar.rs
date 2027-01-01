//! A north-up minimap drawn from the same floor geometry as the building map.

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use bevy::ui_widgets::Activate;

use crate::building::{
    has_andon,
    scene::{CORD_POSITION, FigureMarker},
};
use crate::look::CondensedFont;
use crate::model::building::Building;
use crate::model::layout::{SLAB_D, SLAB_W, map_floor};
use crate::model::navigation::ClickWalk;
use crate::model::traversal::{
    LIFT_BACK, LIFT_DOOR, LIFT_WIDTH, LIFT_X, STAIR_BOTTOM, STAIR_LEFT, STAIR_RIGHT, STAIR_TOP,
};
use crate::ui::render::focus::UiKey;
use crate::ui::render::style;
use crate::ui::render::widgets::button::{self, ButtonKind, ButtonSpec};
use crate::ui::tokens::Tokens;
use crate::world::{ActiveFloor, Avatar, Boom, BuildingData, pulse::Pulse, travel::Travel};

use super::map::{self, MapState};

#[derive(Component)]
pub(super) enum Marker {
    Player(u32),
    Colleague(String),
    Waypoint(u32),
    Beacon(u32),
    Trail(u32, usize),
}

#[derive(Component)]
pub(super) struct Readout;

/// These are desk counts, not a count of distinct jobs. Keep the rings on
/// the physical desks even when the people working there walk away.
#[derive(Clone, Copy, Component, PartialEq, Eq)]
enum Alert {
    Approval,
    Failed,
}

impl Alert {
    fn from_status(status: &str) -> Option<Self> {
        match status {
            "waiting_approval" => Some(Self::Approval),
            "failed" => Some(Self::Failed),
            _ => None,
        }
    }

    fn ink(self, tokens: &Tokens) -> Color {
        style::color(match self {
            Self::Approval => tokens.sunset,
            Self::Failed => tokens.danger,
        })
    }

    fn shape(self) -> BorderRadius {
        match self {
            Self::Approval => round(),
            Self::Failed => BorderRadius::ZERO,
        }
    }
}

#[derive(Component)]
struct Desk(String);

#[derive(SystemParam)]
pub(super) struct DeskAlerts<'w, 's> {
    pulse: Res<'w, Pulse>,
    theme: Res<'w, crate::ui::render::Theme>,
    spawned: Query<'w, 's, (), Added<Desk>>,
    desks: Query<
        'w,
        's,
        (&'static Desk, &'static mut Node, &'static mut BorderColor),
        Without<Marker>,
    >,
    legend: Query<
        'w,
        's,
        (&'static Alert, &'static mut Node, &'static Children),
        (Without<Marker>, Without<Desk>),
    >,
    labels: Query<'w, 's, &'static mut Text, Without<Readout>>,
}

impl DeskAlerts<'_, '_> {
    fn update(&mut self) {
        // The HUD is rebuilt on floor, scale and theme changes. Between
        // rebuilds, only a new job snapshot or a session reset needs paint.
        if !self.pulse.is_changed() && self.spawned.is_empty() {
            return;
        }
        let mut approvals = 0;
        let mut failures = 0;
        for (desk, mut node, mut border) in &mut self.desks {
            if let Some(alert) = self.pulse.status(&desk.0).and_then(Alert::from_status) {
                match alert {
                    Alert::Approval => approvals += 1,
                    Alert::Failed => failures += 1,
                }
                if node.display == Display::None || node.border_radius != alert.shape() {
                    node.display = Display::Flex;
                    node.border_radius = alert.shape();
                    *border = BorderColor::all(alert.ink(&self.theme.tokens));
                }
            } else if node.display != Display::None {
                node.display = Display::None;
            }
        }
        for (alert, mut node, children) in &mut self.legend {
            let count = match alert {
                Alert::Approval => approvals,
                Alert::Failed => failures,
            };
            let display = if count == 0 {
                Display::None
            } else {
                Display::Flex
            };
            if node.display != display {
                node.display = display;
            }
            let Some(child) = children.iter().find(|&id| self.labels.contains(id)) else {
                continue;
            };
            let Ok(mut label) = self.labels.get_mut(child) else {
                continue;
            };
            let text = match (alert, count) {
                (_, 0) => String::new(),
                (Alert::Approval, 1) => "1 approval".into(),
                (Alert::Approval, _) => format!("{count} approvals"),
                (Alert::Failed, _) => format!("{count} failed"),
            };
            if label.0 != text {
                label.0 = text;
            }
        }
    }
}

fn round() -> BorderRadius {
    BorderRadius::all(Val::Percent(50.))
}

pub(super) fn spawn(
    commands: &mut Commands,
    parent: Entity,
    tokens: &Tokens,
    building: &Building,
    floor: u32,
    (narrow, tiny): (bool, bool),
) {
    let card = commands
        .spawn((
            UiKey::new("hud.minimap"),
            Pickable::IGNORE,
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(16.0),
                bottom: Val::Px(16.0),
                // The touch pads reach 173 in from the right. Under 355 wide the map
                // gives way to them. The tiny layout has no pads.
                right: if narrow && !tiny { px(176.) } else { Val::Auto },
                width: if narrow && !tiny {
                    Val::Auto
                } else {
                    px(if narrow { 163. } else { 205. })
                },
                max_width: if narrow { px(163.) } else { Val::Auto },
                flex_direction: FlexDirection::Column,
                border_radius: BorderRadius::all(Val::Px(tokens.radius)),
                padding: UiRect::all(Val::Px(6.0)),
                row_gap: Val::Px(5.0),
                border: UiRect::all(Val::Px(1.0)),
                ..default()
            },
            BackgroundColor(style::color(tokens.panel)),
            BorderColor::all(style::color(tokens.panel_border)),
        ))
        .id();
    commands.entity(parent).add_child(card);
    let plan = commands
        .spawn((
            Pickable::IGNORE,
            Node {
                // The Map button below still opens the full plan.
                display: if tiny { Display::None } else { Display::Flex },
                width: Val::Percent(100.0),
                aspect_ratio: Some(SLAB_W / SLAB_D),
                overflow: Overflow::clip(),
                border: UiRect::all(Val::Px(1.0)),
                ..default()
            },
            BackgroundColor(style::color(tokens.field)),
            BorderColor::all(style::color(tokens.field_border)),
        ))
        .id();
    commands.entity(card).add_child(plan);
    let layout = map_floor(&building.rooms_on(floor));
    // A faint grid gives the open lobby a scale even on sparse floors.
    commands.entity(plan).with_children(|grid| {
        for (vertical, span) in [(true, SLAB_W), (false, SLAB_D)] {
            for i in 1..(span / 4.).ceil() as usize {
                let offset = Val::Percent(i as f32 * 400. / span);
                grid.spawn((
                    Pickable::IGNORE,
                    Node {
                        position_type: PositionType::Absolute,
                        left: if vertical { offset } else { Val::Px(0.) },
                        top: if vertical { Val::Px(0.) } else { offset },
                        width: if vertical {
                            Val::Px(1.)
                        } else {
                            Val::Percent(100.)
                        },
                        height: if vertical {
                            Val::Percent(100.)
                        } else {
                            Val::Px(1.)
                        },
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.52, 0.78, 0.88, 0.10)),
                ));
            }
        }
    });
    map::draw_bands(commands, tokens, plan, building, &layout.bands);
    commands.entity(plan).with_children(|map| {
        for point in layout.points {
            map.spawn((
                Pickable::IGNORE,
                Node {
                    height: Val::Px(2.5),
                    ..marker_at(point.x, point.z, 5.)
                },
                BackgroundColor(style::color(tokens.wood_dark)),
            ));
            map.spawn((
                Desk(point.room.clone()),
                Pickable::IGNORE,
                Node {
                    display: Display::None,
                    border: UiRect::all(Val::Px(2.)),
                    ..marker_at(point.x, point.z, 10.)
                },
                BorderColor::default(),
            ));
            map.spawn((
                Marker::Colleague(point.room),
                Visibility::Hidden,
                Pickable::IGNORE,
                Node {
                    border_radius: round(),
                    ..marker_at(point.x, point.z, 4.)
                },
                BackgroundColor(style::color(tokens.parchment)),
            ));
        }
        // Floor features use the same extents as physical traversal, so a
        // landing is visible even as the player marker reaches its opposite end.
        for (x, z, w, d, stairs) in [
            (
                LIFT_X - LIFT_WIDTH / 2.,
                LIFT_BACK,
                LIFT_WIDTH,
                LIFT_DOOR - LIFT_BACK,
                false,
            ),
            (
                STAIR_LEFT,
                STAIR_BOTTOM,
                STAIR_RIGHT - STAIR_LEFT,
                STAIR_TOP - STAIR_BOTTOM,
                true,
            ),
        ] {
            map.spawn((
                Pickable::IGNORE,
                Node {
                    width: Val::Percent(100. * w / SLAB_W),
                    height: Val::Percent(100. * d / SLAB_D),
                    border: UiRect::all(Val::Px(1.)),
                    border_radius: BorderRadius::all(Val::Px(2.)),
                    ..map::point(x, z)
                },
                BorderColor::all(style::color(tokens.accent_secondary)),
                BackgroundColor(style::color(tokens.wood_dark)),
            ))
            .with_children(|symbol| {
                for i in 1..if stairs { 6 } else { 2 } {
                    symbol.spawn((
                        Pickable::IGNORE,
                        Node {
                            position_type: PositionType::Absolute,
                            left: Val::Percent(if stairs { 8. } else { 50. }),
                            top: Val::Percent(if stairs { i as f32 * 100. / 6. } else { 8. }),
                            width: if stairs {
                                Val::Percent(84.)
                            } else {
                                Val::Px(1.)
                            },
                            height: if stairs {
                                Val::Px(1.)
                            } else {
                                Val::Percent(84.)
                            },
                            ..default()
                        },
                        BackgroundColor(style::color(tokens.muted)),
                    ));
                }
            });
        }
        let andon = has_andon(floor).then_some((
            "ANDON",
            CORD_POSITION.x,
            CORD_POSITION.y + 1.25,
            tokens.accent,
        ));
        for (text, x, z, ink) in [
            ("LIFT", LIFT_X, LIFT_DOOR + 0.25, tokens.accent_secondary),
            (
                "STAIRS",
                (STAIR_LEFT + STAIR_RIGHT) / 2.,
                STAIR_TOP + 0.1,
                tokens.accent_secondary,
            ),
        ]
        .into_iter()
        .chain(andon)
        {
            map.spawn((
                Pickable::IGNORE,
                Node {
                    width: Val::Px(34.),
                    margin: UiRect::left(Val::Px(-17.)),
                    ..map::point(x, z)
                },
                Text::new(text),
                TextFont::from_font_size(10.5),
                TextLayout::justify(Justify::Center),
                TextColor(style::color(ink)),
                CondensedFont,
            ));
        }
        if has_andon(floor) {
            map.spawn((
                Pickable::IGNORE,
                Node {
                    border_radius: round(),
                    border: UiRect::all(Val::Px(2.)),
                    ..marker_at(CORD_POSITION.x, CORD_POSITION.y, 9.)
                },
                BorderColor::all(style::color(tokens.accent)),
                BackgroundColor(style::color(tokens.wood_dark)),
            ));
        }
        // The scale bar follows the plan's inner width on both HUD sizes.
        map.spawn((
            Pickable::IGNORE,
            Node {
                position_type: PositionType::Absolute,
                bottom: Val::Px(5.),
                left: Val::Px(6.),
                height: Val::Px(4.),
                width: Val::Percent(500. / SLAB_W),
                border: UiRect::all(Val::Px(1.)).with_top(Val::Px(0.)),
                ..default()
            },
            BorderColor::all(style::color(tokens.muted)),
        ));
        for (label, node) in [
            (
                "5 m",
                Node {
                    bottom: Val::Px(10.),
                    left: Val::Px(6.),
                    ..default()
                },
            ),
            (
                "N",
                Node {
                    top: Val::Px(3.),
                    right: Val::Px(6.),
                    ..default()
                },
            ),
        ] {
            map.spawn((
                Pickable::IGNORE,
                Node {
                    position_type: PositionType::Absolute,
                    ..node
                },
                Text::new(label),
                TextFont::from_font_size(12.),
                TextColor(style::color(tokens.muted)),
                CondensedFont,
            ));
        }
        // The key shares the scale bar's baseline so alerts never push
        // the map into the seat offer or touch controls.
        map.spawn((
            Pickable::IGNORE,
            Node {
                position_type: PositionType::Absolute,
                bottom: Val::Px(1.),
                left: Val::Percent(25.),
                column_gap: Val::Px(6.),
                ..default()
            },
        ))
        .with_children(|legend| {
            for (alert, key) in [(Alert::Approval, "approval"), (Alert::Failed, "failed")] {
                let ink = alert.ink(tokens);
                legend
                    .spawn((
                        alert,
                        Pickable::IGNORE,
                        Node {
                            display: Display::None,
                            align_items: AlignItems::Center,
                            column_gap: Val::Px(3.),
                            ..default()
                        },
                    ))
                    .with_children(|entry| {
                        entry.spawn((
                            Pickable::IGNORE,
                            Node {
                                width: Val::Px(8.),
                                height: Val::Px(8.),
                                border_radius: alert.shape(),
                                border: UiRect::all(Val::Px(2.)),
                                ..default()
                            },
                            BorderColor::all(ink),
                        ));
                        entry.spawn((
                            Pickable::IGNORE,
                            UiKey::new(format!("hud.minimap.{key}")),
                            Text::new(""),
                            TextFont::from_font_size(12.),
                            TextColor(ink),
                            CondensedFont,
                        ));
                    });
            }
        });
        for i in 0..32 {
            map.spawn((
                Marker::Trail(floor, i),
                Visibility::Hidden,
                Pickable::IGNORE,
                marker_at(0., 0., 2.5),
                UiTransform::default(),
                BackgroundColor(style::color(tokens.accent)),
            ));
        }
        map.spawn((
            Marker::Beacon(floor),
            Visibility::Hidden,
            Pickable::IGNORE,
            Node {
                border_radius: round(),
                border: UiRect::all(Val::Px(1.5)),
                ..marker_at(0., 0., 18.)
            },
            BorderColor::all(style::color(tokens.accent)),
        ));
        map.spawn((
            Marker::Waypoint(floor),
            UiKey::new("hud.minimap.pin"),
            Visibility::Hidden,
            Pickable::IGNORE,
            Node {
                border: UiRect::all(Val::Px(1.)),
                ..marker_at(0., 0., 9.)
            },
            BorderColor::all(style::color(tokens.wood_dark)),
            UiTransform::from_rotation(Rot2::radians(std::f32::consts::FRAC_PI_4)),
            BackgroundColor(style::color(tokens.accent)),
        ));
        map.spawn((
            Marker::Player(floor),
            UiKey::new("hud.minimap.player"),
            Visibility::Hidden,
            Pickable::IGNORE,
            Node {
                border_radius: BorderRadius::all(Val::Percent(50.0)),
                ..marker_at(0.0, 0.0, 16.0)
            },
            BackgroundColor(style::color(tokens.accent_secondary)),
            UiTransform::default(),
        ))
        .with_children(|arrow| {
            // The fan and arrow rotate together. The world stays north-up.
            for i in 0..6 {
                let w = 9. + i as f32 * 2.5;
                arrow.spawn((
                    Pickable::IGNORE,
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(8. - w / 2.),
                        top: Val::Px(-3. - i as f32 * 2.),
                        width: Val::Px(w),
                        height: Val::Px(2.1),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.39, 0.98, 0.93, 0.49 - i as f32 * 0.07)),
                ));
            }
            for (x, y, height, angle) in [
                (5.0, 2.0, 7.0, std::f32::consts::FRAC_PI_4),
                (9.0, 2.0, 7.0, -std::f32::consts::FRAC_PI_4),
                (7.0, 4.0, 10.0, 0.0),
            ] {
                arrow.spawn((
                    Pickable::IGNORE,
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(x),
                        top: Val::Px(y),
                        width: Val::Px(2.0),
                        height: Val::Px(height),
                        ..default()
                    },
                    UiTransform::from_rotation(Rot2::radians(angle)),
                    BackgroundColor(style::color(tokens.wood_dark)),
                ));
            }
        });
    });

    let map_button = button::spawn_button(
        commands,
        card,
        tokens,
        &ButtonSpec {
            key: "hud.map".into(),
            label: if narrow { "Map" } else { "Map   M" }.into(),
            kind: ButtonKind::Default,
        },
    );
    commands
        .entity(map_button)
        .entry::<Node>()
        .and_modify(|mut n| {
            n.justify_content = JustifyContent::SpaceBetween;
            n.padding.left = Val::Px(9.);
            n.padding.right = Val::Px(9.);
        });
    commands
        .entity(map_button)
        .with_child((
            Readout,
            UiKey::new("hud.minimap.readout"),
            Pickable::IGNORE,
            Text::new(""),
            TextFont::from_font_size(13.),
            TextColor(style::color(tokens.accent_secondary)),
            CondensedFont,
        ))
        .observe(|_: On<Activate>, mut state: ResMut<MapState>| state.requested = true);
}

fn marker_at(x: f32, z: f32, size: f32) -> Node {
    Node {
        width: Val::Px(size),
        height: Val::Px(size),
        margin: UiRect::left(Val::Px(-size / 2.0)).with_top(Val::Px(-size / 2.0)),
        ..map::point(x, z)
    }
}

// Show the current leg rather than measuring through floors or furniture.
fn readout(
    avatar: Vec2,
    walk: &ClickWalk,
    boom: &Boom,
    travel: &Travel,
    floor: u32,
    building: &Building,
) -> String {
    let code = |level| building.level(level).map_or("--", |l| l.code.as_str());
    if let Some(flight) = travel.stairs {
        return format!("{} / {}", code(flight.upper), code(flight.lower()));
    }
    if let Some(lift) = crate::model::traversal::Shaft::ALL
        .into_iter()
        .map(|shaft| travel.lifts.get(shaft))
        .find(|lift| lift.locks_movement())
    {
        return format!("Lift to {}", code(lift.target));
    }
    if let Some(route) = walk.directions(floor, avatar) {
        let tag = if walk.guiding() {
            "Lift"
        } else if walk.visiting().is_some() {
            "Visit"
        } else {
            "Pin"
        };
        return format!("{tag}   {:.0} m", route.remaining.ceil());
    }
    let octant = (-boom.yaw / std::f32::consts::FRAC_PI_4).round() as i32;
    let heading = ["N", "NE", "E", "SE", "S", "SW", "W", "NW"][octant.rem_euclid(8) as usize];
    format!("{}   /   {heading}", code(floor))
}

#[allow(clippy::too_many_arguments)]
pub(super) fn sync(
    active: Res<ActiveFloor>,
    building: Res<BuildingData>,
    travel: Res<Travel>,
    time: Res<Time>,
    mut lines: Query<&mut Text, With<Readout>>,
    avatar: Query<&Transform, With<Avatar>>,
    boom: Res<Boom>,
    people: Query<(&FigureMarker, &Transform)>,
    walk: Res<ClickWalk>,
    mut alerts: DeskAlerts,
    mut markers: Query<(&Marker, &mut Node, &mut Visibility, &mut UiTransform)>,
) {
    alerts.update();
    let trail = avatar
        .single()
        .map(|player| walk.trail(active.level, player.translation.xz()))
        .unwrap_or_default();
    if let (Ok(player), Ok(mut text)) = (avatar.single(), lines.single_mut()) {
        let line = readout(
            player.translation.xz(),
            &walk,
            &boom,
            &travel,
            active.level,
            &building.0,
        );
        if text.0 != line {
            text.0 = line;
        }
    }
    for (marker, mut node, mut visible, mut transform) in &mut markers {
        let target = match *marker {
            Marker::Player(floor) if floor == active.level => {
                avatar.single().ok().map(|avatar| avatar.translation.xz())
            }
            Marker::Trail(floor, i) if floor == active.level => trail.get(i).map(|p| p.0),
            Marker::Waypoint(floor) | Marker::Beacon(floor) => walk.target(floor),
            Marker::Colleague(ref room) => people
                .iter()
                .find(|(figure, _)| figure.level == active.level && figure.room == *room)
                .map(|(_, transform)| transform.translation.xz()),
            _ => None,
        };
        let Some(target) = target else {
            visible.set_if_neq(Visibility::Hidden);
            continue;
        };
        visible.set_if_neq(Visibility::Inherited);
        let point = map::point(target.x, target.y);
        if node.left != point.left || node.top != point.top {
            node.left = point.left;
            node.top = point.top;
        }
        if matches!(marker, Marker::Player(_)) {
            transform.set_if_neq(UiTransform::from_rotation(Rot2::radians(-boom.yaw)));
        } else if matches!(marker, Marker::Beacon(_)) {
            transform.scale = Vec2::splat(1. + 0.16 * (time.elapsed_secs() * 4.).sin());
        }
    }
}
