//! The building section and a floor plan drawn from the walkable world's layout.

use bevy::input_focus::AutoFocus;
use bevy::input_focus::tab_navigation::TabIndex;
use bevy::picking::{events::PointerClick, pointer::PointerButton};
use bevy::prelude::*;
use bevy::ui_widgets::{Activate, ValueChange};

use super::PendingRoom;
use crate::building::has_andon;
use crate::building::scene::CORD_POSITION;
use crate::model::building::{Building, Level};
use crate::model::layout::{SLAB_D, SLAB_W, SLAB_X, SLAB_Z, map_floor};
use crate::model::navigation::ClickWalk;
use crate::model::traversal::{
    LIFT_BACK, LIFT_DOOR, LIFT_X, Mouth, STAIR_BOTTOM, STAIR_LEFT, STAIR_RIGHT, STAIR_TOP, Shaft,
};
use crate::ui::render::Theme;
use crate::ui::render::focus::UiKey;
use crate::ui::render::style::{self, TextRole};
use crate::ui::render::widgets::button::{self, ButtonKind, ButtonSpec};
use crate::ui::render::widgets::list::{self, ListRowSpec, ListSpec};
use crate::ui::render::widgets::modal::{self, ModalSpec, ModalStack};
use crate::ui::tokens::{Rgba, Tokens};
use crate::world::{ActiveFloor, Avatar, BuildingData, PendingFloor};

const KEY: &str = "building-map";

#[derive(Resource, Default)]
pub(crate) struct MapState {
    pub requested: bool,
    view: Option<MapView>,
    walk_target: Option<(u32, Vec2)>,
}

struct MapView {
    parent: Entity,
    floor: u32,
    content: Option<(u32, Entity)>,
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn sync(
    mut commands: Commands,
    theme: Res<Theme>,
    building: Res<BuildingData>,
    active: Res<ActiveFloor>,
    avatar: Query<&Transform, With<Avatar>>,
    windows: Query<&Window>,
    scale: Res<UiScale>,
    mut stack: ResMut<ModalStack>,
    mut state: ResMut<MapState>,
    mut walk: ResMut<ClickWalk>,
) {
    let tokens = &theme.tokens;
    if std::mem::take(&mut state.requested) {
        if stack.is_open(KEY) {
            modal::close_modal(&mut commands, &mut stack, KEY);
        } else if stack.top().is_none() {
            let compact = style::compact_viewport(&windows, &scale);
            state.view = Some(open(
                &mut commands,
                tokens,
                &mut stack,
                &building.0,
                active.level,
                compact,
            ));
        }
    }
    if !stack.is_open(KEY) {
        state.view = None;
        // The next fixed frame samples capture from the closed modal.
        if let Some((floor, target)) = state.walk_target.take()
            && floor == active.level
            && stack.top().is_none()
        {
            walk.request(floor, target);
        }
        return;
    }
    let Some(view) = state.view.as_mut() else {
        return;
    };
    if view.content.is_some_and(|(floor, _)| floor == view.floor) {
        return;
    }
    let Some(level) = building.0.level(view.floor) else {
        return;
    };
    if let Some((_, content)) = view.content.take() {
        commands.entity(content).despawn();
    }
    let here = if view.floor == active.level {
        avatar.single().ok().map(|avatar| avatar.translation)
    } else {
        None
    };
    let compact = style::compact_viewport(&windows, &scale);
    let content = show_floor(
        &mut commands,
        tokens,
        view.parent,
        &building.0,
        level,
        here,
        compact,
    );
    view.content = Some((view.floor, content));
}

fn open(
    commands: &mut Commands,
    tokens: &Tokens,
    stack: &mut ModalStack,
    building: &Building,
    active: u32,
    compact: bool,
) -> MapView {
    let dialog = modal::open_modal(
        commands,
        tokens,
        stack,
        ModalSpec {
            key: KEY,
            title: "Building map".to_string(),
            width: 900.0,
        },
    );
    let row = commands
        .spawn(Node {
            // On a narrow viewport or at 200 percent zoom the floor list stacks above the
            // plan instead of squeezing both columns (#3527 BGG.2).
            flex_direction: if compact {
                FlexDirection::Column
            } else {
                FlexDirection::Row
            },
            align_items: if compact {
                AlignItems::Stretch
            } else {
                AlignItems::FlexStart
            },
            row_gap: Val::Px(tokens.space[1]),
            ..style::row_node(tokens)
        })
        .id();
    commands.entity(dialog).add_child(row);
    let column = |width, grow| Node {
        width,
        flex_grow: grow,
        min_width: Val::Px(0.0),
        flex_direction: FlexDirection::Column,
        row_gap: Val::Px(tokens.space[1]),
        ..default()
    };
    let section = commands
        .spawn(column(
            if compact {
                Val::Percent(100.0)
            } else {
                Val::Percent(25.0)
            },
            0.0,
        ))
        .id();
    let parent = commands
        .spawn(column(
            if compact {
                Val::Percent(100.0)
            } else {
                Val::Px(0.0)
            },
            if compact { 0.0 } else { 1.0 },
        ))
        .id();
    commands.entity(row).add_children(&[section, parent]);
    style::spawn_line(commands, section, tokens, TextRole::Label, "Floors");
    let rows = building
        .levels
        .iter()
        .map(|level| ListRowSpec {
            title: format!("{} · {}", level.code, level.title),
            subtitle: if level.index == active {
                "Current floor"
            } else {
                ""
            }
            .into(),
        })
        .collect();
    let (floors, floor_rows) = list::spawn_list(
        commands,
        section,
        tokens,
        &ListSpec {
            key: "map.floors",
            rows,
            active: building
                .levels
                .iter()
                .position(|level| level.index == active),
            max_height: if compact { 160.0 } else { 395.0 },
        },
    );
    commands.entity(floors).insert(AutoFocus);
    for (row, level) in floor_rows.iter().zip(&building.levels) {
        commands
            .entity(*row)
            .insert(UiKey::new(format!("map.floor.{}", level.code)));
    }
    let levels: Vec<u32> = building.levels.iter().map(|level| level.index).collect();
    commands.entity(floors).observe(
        move |selection: On<ValueChange<Entity>>,
              mut commands: Commands,
              mut state: ResMut<MapState>| {
            if let Some(view) = state.view.as_mut()
                && let Some(index) = floor_rows.iter().position(|row| *row == selection.value)
            {
                list::select_row(&mut commands, floors, &floor_rows, Some(index));
                view.floor = levels[index];
            }
        },
    );
    let close = button::spawn_button(
        commands,
        section,
        tokens,
        &ButtonSpec {
            key: "map.close".into(),
            label: "Close".into(),
            kind: ButtonKind::Ghost,
        },
    );
    commands.entity(close).observe(
        |_: On<Activate>, mut commands: Commands, mut stack: ResMut<ModalStack>| {
            modal::close_modal(&mut commands, &mut stack, KEY);
        },
    );
    MapView {
        parent,
        floor: active,
        content: None,
    }
}

fn show_floor(
    commands: &mut Commands,
    tokens: &Tokens,
    parent: Entity,
    building: &Building,
    level: &Level,
    here: Option<Vec3>,
    compact: bool,
) -> Entity {
    let content = commands
        .spawn(Node {
            width: Val::Percent(100.0),
            flex_direction: FlexDirection::Column,
            row_gap: Val::Px(tokens.space[1]),
            ..default()
        })
        .id();
    commands.entity(parent).add_child(content);
    let heading = commands.spawn(style::row_node(tokens)).id();
    commands.entity(content).add_child(heading);
    let label = style::spawn_line(
        commands,
        heading,
        tokens,
        TextRole::Label,
        format!("{} · {}", level.code, level.name),
    );
    commands.entity(label).insert(UiKey::new("map.preview"));
    let spacer = commands.spawn(style::spacer()).id();
    commands.entity(heading).add_child(spacer);
    let travel = button::spawn_button(
        commands,
        heading,
        tokens,
        &ButtonSpec {
            key: "map.travel".into(),
            label: if here.is_some() {
                "Back to walk".into()
            } else {
                format!("Shortcut to {}", level.code)
            },
            kind: ButtonKind::Primary,
        },
    );
    let floor = level.index;
    commands.entity(travel).observe(
        move |_: On<Activate>,
              mut commands: Commands,
              mut stack: ResMut<ModalStack>,
              active: Res<ActiveFloor>,
              mut pending: ResMut<PendingFloor>| {
            if active.level != floor {
                pending.0 = Some(floor);
            }
            modal::close_modal(&mut commands, &mut stack, KEY);
        },
    );
    let plan = commands
        .spawn((
            UiKey::new("map.plan"),
            Node {
                width: Val::Percent(100.0),
                max_width: if compact {
                    Val::Vh(45.0)
                } else {
                    Val::Vh(61.0)
                },
                aspect_ratio: Some(SLAB_W / SLAB_D),
                align_self: AlignSelf::Center,
                flex_shrink: 0.0,
                border: UiRect::all(Val::Px(1.0)),
                border_radius: BorderRadius::all(Val::Px(tokens.radius)),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(style::color(tokens.field)),
            BorderColor::all(style::color(tokens.field_border)),
        ))
        .id();
    commands.entity(content).add_child(plan);
    if here.is_some() {
        commands.entity(plan).observe(
            move |mut click: On<PointerClick>,
                  mut commands: Commands,
                  mut stack: ResMut<ModalStack>,
                  mut map: ResMut<MapState>,
                  active: Res<ActiveFloor>| {
                if click.original_event_target() == plan
                    && click.button == PointerButton::Primary
                    && stack.top() == Some(KEY)
                    && active.level == floor
                    && let Some(local) = click.hit.position
                {
                    // The UI hit is relative to the plan's centre, with edges at ±0.5.
                    let target = Vec2::new(
                        SLAB_X + (local.x + 0.5) * SLAB_W,
                        SLAB_Z + (local.y + 0.5) * SLAB_D,
                    );
                    map.walk_target = Some((floor, target));
                    modal::close_modal(&mut commands, &mut stack, KEY);
                    click.propagate(false);
                }
            },
        );
        style::spawn_line(
            commands,
            content,
            tokens,
            TextRole::Hint,
            "Pick open floor, a stair approach, the lift or the andon cord. Esc cancels the walk.",
        );
    }
    let rooms = building.rooms_on(floor);
    let layout = map_floor(&rooms);
    draw_bands(commands, tokens, plan, building, &layout.bands);
    let lift_z = (LIFT_BACK + LIFT_DOOR) / 2.0;
    if here.is_some() {
        // The lift lobby in front of the doors is the walk target, not the shaft.
        walk_landmark(
            commands,
            tokens,
            plan,
            LIFT_X,
            lift_z,
            "Lift",
            "map.lift",
            floor,
            Vec2::new(LIFT_X, LIFT_DOOR + 0.94),
        );
    } else {
        landmark(commands, tokens, plan, LIFT_X, lift_z, "Lift");
    }
    // The Kata tower lift is offered only on the floors its car stops at (#3586 BGG.11).
    let kata = Shaft::Kata;
    if here.is_some() && kata.serves(floor) {
        walk_landmark(
            commands,
            tokens,
            plan,
            kata.x(),
            lift_z,
            "Kata lift",
            "map.kata_lift",
            floor,
            Vec2::new(kata.x(), kata.door() + 0.94),
        );
    } else if kata.serves(floor) {
        landmark(commands, tokens, plan, kata.x(), lift_z, "Kata lift");
    }
    let stair_x = (STAIR_LEFT + STAIR_RIGHT) / 2.;
    if here.is_some() {
        // Pin the open approach, never the shaft. Travel between floors
        // still requires walking through the landing.
        for (mouth, z, direction) in [
            (Mouth::Lower, STAIR_BOTTOM - 0.85, "Up"),
            (Mouth::Upper, STAIR_TOP + 0.85, "Down"),
        ] {
            let Some(flight) = building.stairs.flight(floor, mouth) else {
                continue;
            };
            let Some(next) = building.level(flight.other(floor)) else {
                continue;
            };
            let marker = button::spawn_button(
                commands,
                plan,
                tokens,
                &ButtonSpec {
                    key: format!("map.stairs.{}", direction.to_lowercase()),
                    label: format!("{direction} · {}", next.code),
                    kind: ButtonKind::Default,
                },
            );
            commands
                .entity(marker)
                .insert(Node {
                    width: Val::Px(78.),
                    height: Val::Px(32.),
                    margin: UiRect::left(Val::Px(-39.)).with_top(Val::Px(-16.)),
                    border: UiRect::all(Val::Px(1.)),
                    border_radius: BorderRadius::all(Val::Px(4.)),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    ..point(stair_x, z)
                })
                .observe(
                    move |_: On<Activate>,
                          mut commands: Commands,
                          mut stack: ResMut<ModalStack>,
                          mut map: ResMut<MapState>,
                          active: Res<ActiveFloor>| {
                        if active.level == floor && stack.top() == Some(KEY) {
                            map.walk_target = Some((floor, Vec2::new(stair_x, z)));
                            modal::close_modal(&mut commands, &mut stack, KEY);
                        }
                    },
                );
        }
    } else {
        landmark(
            commands,
            tokens,
            plan,
            stair_x,
            (STAIR_BOTTOM + STAIR_TOP) / 2.,
            "Stairs",
        );
    }
    if has_andon(floor) {
        if here.is_some() {
            // Stop inside the cord's 1.65 m inspection range on the open aisle.
            walk_landmark(
                commands,
                tokens,
                plan,
                CORD_POSITION.x,
                CORD_POSITION.y,
                "Andon",
                "map.andon",
                floor,
                Vec2::new(CORD_POSITION.x, CORD_POSITION.y - 0.85),
            );
        } else {
            landmark(
                commands,
                tokens,
                plan,
                CORD_POSITION.x,
                CORD_POSITION.y,
                "Andon",
            );
        }
    }
    if let Some(here) = here {
        landmark(commands, tokens, plan, here.x, here.z, "You");
    }
    let mut ids = Vec::new();
    let mut rows = Vec::new();
    for room in layout.points {
        let Some(record) = rooms.iter().find(|record| record.id == room.room) else {
            continue;
        };
        let number = ids.len() + 1;
        let marker = button::spawn_button(
            commands,
            plan,
            tokens,
            &ButtonSpec {
                key: format!("map.room.{}", room.room),
                label: number.to_string(),
                kind: ButtonKind::Default,
            },
        );
        commands.entity(marker).insert((
            // The named room list gives keyboard users one stop for all the markers.
            TabIndex(-1),
            Node {
                width: Val::Px(24.0),
                height: Val::Px(23.0),
                margin: UiRect::left(Val::Px(-12.0)).with_top(Val::Px(-11.5)),
                border: UiRect::all(Val::Px(1.0)),
                border_radius: BorderRadius::all(Val::Px(4.0)),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..point(room.x, room.z)
            },
        ));
        let id = room.room;
        rows.push(ListRowSpec {
            title: format!("{number} · {}", record.label),
            subtitle: String::new(),
        });
        ids.push(id.clone());
        commands.entity(marker).observe(
            move |_: On<Activate>,
                  mut commands: Commands,
                  mut stack: ResMut<ModalStack>,
                  mut pending: ResMut<PendingRoom>| {
                pending.0 = Some((floor, id.clone()));
                modal::close_modal(&mut commands, &mut stack, KEY);
            },
        );
    }
    let (legend, room_rows) = list::spawn_list(
        commands,
        content,
        tokens,
        &ListSpec {
            key: "map.rooms",
            rows,
            active: None,
            max_height: 118.0,
        },
    );
    commands.entity(legend).observe(
        move |selection: On<ValueChange<Entity>>,
              mut commands: Commands,
              mut stack: ResMut<ModalStack>,
              mut pending: ResMut<PendingRoom>| {
            if let Some(index) = room_rows.iter().position(|row| *row == selection.value) {
                pending.0 = Some((floor, ids[index].clone()));
                modal::close_modal(&mut commands, &mut stack, KEY);
            }
        },
    );
    style::spawn_line(
        commands,
        content,
        tokens,
        TextRole::Hint,
        if has_andon(floor) && Shaft::Kata.serves(floor) {
            "Landmarks: Lift, Kata lift and Andon walk you there; stairs use their buttons; You is your position."
        } else if has_andon(floor) {
            "Landmarks: Lift and Andon walk you there; stairs use their buttons; You is your position."
        } else if Shaft::Kata.serves(floor) {
            "Landmarks: Lift and Kata lift walk you there; stairs use their buttons; You is your position."
        } else {
            "Landmarks: Lift walks you there; stairs use their buttons; You is your position."
        },
    );
    content
}

pub(super) fn draw_bands(
    commands: &mut Commands,
    tokens: &Tokens,
    plan: Entity,
    building: &Building,
    bands: &[crate::model::layout::ZoneBand],
) {
    for band in bands {
        let edge = building
            .zone(&band.zone)
            .and_then(|zone| Rgba::from_hex(&zone.colour))
            .unwrap_or(tokens.accent_secondary);
        let fill = Rgba::with_alpha(edge.r, edge.g, edge.b, 0.18);
        let zone = commands
            .spawn((
                Pickable::IGNORE,
                Node {
                    width: Val::Percent(100.0 * band.w / SLAB_W),
                    height: Val::Percent(100.0 * band.d / SLAB_D),
                    border: UiRect::all(Val::Px(1.0)),
                    border_radius: BorderRadius::all(Val::Px(4.0)),
                    ..point(band.x, band.z)
                },
                BackgroundColor(style::color(fill)),
                BorderColor::all(style::color(Rgba::with_alpha(edge.r, edge.g, edge.b, 0.70))),
            ))
            .id();
        commands.entity(plan).add_child(zone);
    }
}

pub(super) fn point(x: f32, z: f32) -> Node {
    Node {
        position_type: PositionType::Absolute,
        left: Val::Percent(100.0 * (x - SLAB_X) / SLAB_W),
        top: Val::Percent(100.0 * (z - SLAB_Z) / SLAB_D),
        ..default()
    }
}

#[allow(clippy::too_many_arguments)]
fn walk_landmark(
    commands: &mut Commands,
    tokens: &Tokens,
    plan: Entity,
    x: f32,
    z: f32,
    text: &str,
    key: &str,
    floor: u32,
    target: Vec2,
) {
    let marker = button::spawn_button(
        commands,
        plan,
        tokens,
        &ButtonSpec {
            key: key.to_string(),
            label: text.to_string(),
            kind: ButtonKind::Default,
        },
    );
    commands
        .entity(marker)
        .insert(Node {
            width: Val::Px(78.0),
            height: Val::Px(32.0),
            margin: UiRect::left(Val::Px(-39.0)).with_top(Val::Px(-16.0)),
            border: UiRect::all(Val::Px(1.0)),
            border_radius: BorderRadius::all(Val::Px(4.0)),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..point(x, z)
        })
        .observe(
            move |_: On<Activate>,
                  mut commands: Commands,
                  mut stack: ResMut<ModalStack>,
                  mut map: ResMut<MapState>,
                  active: Res<ActiveFloor>| {
                if active.level == floor && stack.top() == Some(KEY) {
                    map.walk_target = Some((floor, target));
                    modal::close_modal(&mut commands, &mut stack, KEY);
                }
            },
        );
}

fn landmark(commands: &mut Commands, tokens: &Tokens, plan: Entity, x: f32, z: f32, text: &str) {
    let label = commands
        .spawn((
            Pickable::IGNORE,
            Node {
                padding: UiRect::axes(Val::Px(4.0), Val::Px(2.0)),
                ..point(x, z)
            },
            BackgroundColor(style::color(tokens.wood_dark)),
            Text::new(text),
            TextFont::from_font_size(tokens.font_hint),
            TextColor(style::color(tokens.accent_secondary)),
            crate::look::CondensedFont,
        ))
        .id();
    commands.entity(plan).add_child(label);
}
