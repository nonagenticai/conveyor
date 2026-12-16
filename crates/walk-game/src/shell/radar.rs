//! A north-up minimap drawn from the same floor geometry as the building map.

use bevy::prelude::*;
use bevy::ui_widgets::Activate;

use crate::look::CondensedFont;
use crate::model::building::Building;
use crate::model::layout::map_floor;
use crate::model::navigation::ClickWalk;
use crate::model::traversal::{
    LIFT_BACK, LIFT_DOOR, LIFT_X, STAIR_BOTTOM, STAIR_LEFT, STAIR_RIGHT, STAIR_TOP,
};
use crate::ui::render::focus::UiKey;
use crate::ui::render::style;
use crate::ui::render::widgets::button::{self, ButtonKind, ButtonSpec};
use crate::ui::tokens::Tokens;
use crate::world::{ActiveFloor, Avatar, Boom};

use super::map::{self, MapState};

#[derive(Component)]
pub(super) enum Marker {
    Player(u32),
    Waypoint(u32),
}

pub(super) fn spawn(
    commands: &mut Commands,
    parent: Entity,
    tokens: &Tokens,
    building: &Building,
    floor: u32,
    narrow: bool,
) {
    let card = commands
        .spawn((
            UiKey::new("hud.minimap"),
            Pickable::IGNORE,
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(16.0),
                bottom: Val::Px(16.0),
                width: Val::Px(if narrow { 163.0 } else { 205.0 }),
                flex_direction: FlexDirection::Column,
                padding: UiRect::all(Val::Px(6.0)),
                row_gap: Val::Px(5.0),
                border: UiRect::all(Val::Px(1.0)),
                ..default()
            },
            BackgroundColor(style::color(tokens.wood_dark)),
            BorderColor::all(style::color(tokens.panel_border)),
        ))
        .id();
    commands.entity(parent).add_child(card);
    let plan = commands
        .spawn((
            Pickable::IGNORE,
            Node {
                width: Val::Percent(100.0),
                aspect_ratio: Some(crate::model::layout::SLAB_W / crate::model::layout::SLAB_D),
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
    map::draw_bands(commands, tokens, plan, building, &layout.bands);
    commands.entity(plan).with_children(|map| {
        for point in layout.points {
            map.spawn((
                Pickable::IGNORE,
                marker_at(point.x, point.z, 3.0),
                BackgroundColor(style::color(tokens.muted)),
            ));
        }
        for (text, x, z) in [
            ("L", LIFT_X, (LIFT_BACK + LIFT_DOOR) / 2.0),
            (
                "S",
                (STAIR_LEFT + STAIR_RIGHT) / 2.0,
                (STAIR_BOTTOM + STAIR_TOP) / 2.0,
            ),
        ] {
            map.spawn((
                Pickable::IGNORE,
                Node {
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    ..marker_at(x, z, 14.0)
                },
                BackgroundColor(style::color(tokens.wood_dark)),
            ))
            .with_child((
                Text::new(text),
                TextFont::from_font_size(11.0),
                TextColor(style::color(tokens.accent_secondary)),
                CondensedFont,
                Pickable::IGNORE,
            ));
        }
        map.spawn((
            Pickable::IGNORE,
            Node {
                position_type: PositionType::Absolute,
                right: Val::Px(4.0),
                top: Val::Px(2.0),
                ..default()
            },
            Text::new("N"),
            TextFont::from_font_size(11.0),
            TextColor(style::color(tokens.muted)),
            CondensedFont,
        ));
        map.spawn((
            Marker::Waypoint(floor),
            UiKey::new("hud.minimap.pin"),
            Visibility::Hidden,
            Pickable::IGNORE,
            marker_at(0.0, 0.0, 8.0),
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
            BackgroundColor(style::color(tokens.wood_dark)),
            UiTransform::default(),
        ))
        .with_children(|arrow| {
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
                    BackgroundColor(style::color(tokens.parchment)),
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
            label: "Building map  M".into(),
            kind: ButtonKind::Default,
        },
    );
    commands
        .entity(map_button)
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

pub(super) fn sync(
    active: Res<ActiveFloor>,
    avatar: Query<&Transform, With<Avatar>>,
    boom: Res<Boom>,
    walk: Res<ClickWalk>,
    mut markers: Query<(&Marker, &mut Node, &mut Visibility, &mut UiTransform)>,
) {
    for (marker, mut node, mut visible, mut transform) in &mut markers {
        let target = match *marker {
            Marker::Player(floor) if floor == active.level => {
                avatar.single().ok().map(|avatar| avatar.translation.xz())
            }
            Marker::Waypoint(floor) => walk.target(floor),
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
        }
    }
}
