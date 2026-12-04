//! Keyboard and pointer input: movement with collision and sliding, the boom's orbit, the lift
//! keys and E to inspect.

use bevy::input::mouse::{AccumulatedMouseMotion, AccumulatedMouseScroll};
use bevy::prelude::*;

use crate::building::scene::FigureMarker;
use crate::model::building::LEVELS;
use crate::model::collision::{AVATAR_RADIUS, COLLEAGUE_RADIUS, CharacterBody, CollisionMap};
use crate::model::layout::map_floor;
use crate::model::locomotion::{JOG_SPEED, STAIR_SPEED, WALK_SPEED};
use crate::model::traversal::{
    LIFT_DOOR, LIFT_WIDTH, LIFT_X, STAIR_BOTTOM, STAIR_LEFT, STAIR_RIGHT, STAIR_TOP, StairFlight,
};

use super::travel::{LiftPhase, Travel, near_lift};
use super::{ActiveFloor, Avatar, Boom, BuildingData, PendingFloor, Selection};

/// How close the avatar must stand for E to open a room's sheet.
const INSPECT_RANGE: f32 = 3.5;

#[derive(Default, Resource)]
pub(super) struct Motion {
    velocity: Vec2,
    pub speed: f32,
    pub direction: Vec2,
    pub intent: Vec2,
}

/// WASD moves the avatar relative to the camera's yaw; Shift runs; solids stop and slide it.
#[allow(clippy::too_many_arguments)]
pub(super) fn move_avatar(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    boom: Res<Boom>,
    capture: Res<crate::ui::render::KeyboardCapture>,
    colliders: Res<CollisionMap>,
    active: Res<ActiveFloor>,
    mut travel: ResMut<Travel>,
    mut pending: ResMut<PendingFloor>,
    mut motion: ResMut<Motion>,
    mut avatar: Query<&mut Transform, (With<Avatar>, Without<FigureMarker>)>,
    figures: Query<(&Transform, &FigureMarker), Without<Avatar>>,
) {
    if capture.0 || travel.lift_locks_movement() || pending.0.is_some() {
        *motion = Motion::default();
        return;
    }
    let Ok(mut avatar) = avatar.single_mut() else {
        return;
    };
    let forward = Vec2::new(-boom.yaw.sin(), -boom.yaw.cos());
    let right = Vec2::new(boom.yaw.cos(), -boom.yaw.sin());
    let mut direction = Vec2::ZERO;
    if keys.pressed(KeyCode::KeyW) {
        direction += forward;
    }
    if keys.pressed(KeyCode::KeyS) {
        direction -= forward;
    }
    if keys.pressed(KeyCode::KeyD) {
        direction += right;
    }
    if keys.pressed(KeyCode::KeyA) {
        direction -= right;
    }
    let speed = if travel.stairs.is_some() {
        STAIR_SPEED
    } else if keys.pressed(KeyCode::ShiftLeft) || keys.pressed(KeyCode::ShiftRight) {
        JOG_SPEED
    } else {
        WALK_SPEED
    };
    let dt = time.delta_secs().min(0.1);
    if dt <= 0.0 {
        return;
    }
    let pos = avatar.translation;
    let intent = direction.normalize_or_zero();
    let acceleration = if intent == Vec2::ZERO { 12.0 } else { 7.5 };
    let turn_factor = if motion.velocity.length_squared() > 0.04 {
        0.45 + 0.55 * ((motion.velocity.normalize().dot(intent) + 1.0) / 2.0)
    } else {
        1.0
    };
    let desired = intent * speed * turn_factor;
    let change = (desired - motion.velocity).clamp_length_max(acceleration * dt);
    motion.velocity += change;
    let step = motion.velocity * dt;
    let characters: Vec<_> = figures
        .iter()
        .filter(|(_, figure)| figure.level == active.level)
        .map(|(transform, _)| CharacterBody {
            x: transform.translation.x,
            z: transform.translation.z,
            radius: COLLEAGUE_RADIUS,
        })
        .collect();
    let (mut x, mut z) =
        colliders.resolve_with_characters(pos.x, pos.z, step.x, step.y, AVATAR_RADIUS, &characters);
    if travel.doors < 0.95
        && (x - LIFT_X).abs() < LIFT_WIDTH / 2.0
        && (pos.z - LIFT_DOOR) * (z - LIFT_DOOR) <= 0.0
    {
        // Keep the body on its side of the door plane while the leaves are closed.
        z = pos.z;
    }
    if travel.stairs.is_none() {
        travel.stairs = StairFlight::entering(active.level, x, pos.z, z);
    }
    if let Some(flight) = travel.stairs {
        x = x.clamp(STAIR_LEFT + AVATAR_RADIUS, STAIR_RIGHT - AVATAR_RADIUS);
        avatar.translation.y = flight.support_y(z);
        if let Some(landing) = flight.landing(z) {
            travel.stairs = None;
            if landing != active.level {
                travel.physical_arrival = true;
                pending.0 = Some(landing);
            }
        }
    }
    motion.direction = Vec2::new(x - pos.x, z - pos.z);
    motion.velocity = motion.direction / dt;
    motion.speed = motion.velocity.length();
    motion.intent = intent;
    avatar.translation.x = x;
    avatar.translation.z = z;
}

/// Left-drag orbits the boom; the wheel zooms it; the arrow keys turn it.
pub(super) fn orbit(
    time: Res<Time>,
    buttons: Res<ButtonInput<MouseButton>>,
    motion: Res<AccumulatedMouseMotion>,
    scroll: Res<AccumulatedMouseScroll>,
    keys: Res<ButtonInput<KeyCode>>,
    capture: Res<crate::ui::render::KeyboardCapture>,
    mut boom: ResMut<Boom>,
) {
    if capture.0 {
        return;
    }
    if keys.just_pressed(KeyCode::KeyV) {
        boom.first_person = !boom.first_person;
    }
    if buttons.pressed(MouseButton::Left) && motion.delta != Vec2::ZERO {
        boom.yaw -= motion.delta.x * 0.005;
        boom.pitch = (boom.pitch + motion.delta.y * 0.004).clamp(0.05, 0.85);
    }
    let dt = time.delta_secs().min(0.1);
    if keys.pressed(KeyCode::ArrowLeft) {
        boom.yaw += 1.8 * dt;
    }
    if keys.pressed(KeyCode::ArrowRight) {
        boom.yaw -= 1.8 * dt;
    }
    if keys.pressed(KeyCode::ArrowUp) {
        boom.pitch = (boom.pitch - 1.1 * dt).clamp(0.05, 0.85);
    }
    if keys.pressed(KeyCode::ArrowDown) {
        boom.pitch = (boom.pitch + 1.1 * dt).clamp(0.05, 0.85);
    }
    if scroll.delta.y != 0.0 {
        boom.distance = (boom.distance - scroll.delta.y * 0.25).clamp(2.6, 7.5);
    }
}

/// PageDown travels one storey down, PageUp one storey up.
pub(super) fn floor_keys(
    keys: Res<ButtonInput<KeyCode>>,
    active: Res<ActiveFloor>,
    capture: Res<crate::ui::render::KeyboardCapture>,
    mut travel: ResMut<Travel>,
    avatar: Query<&Transform, With<Avatar>>,
    mut pending: ResMut<PendingFloor>,
) {
    if capture.0 || travel.stairs.is_some() || travel.lift_locks_movement() {
        return;
    }
    let delta = if keys.just_pressed(KeyCode::PageDown) {
        1
    } else if keys.just_pressed(KeyCode::PageUp) {
        -1
    } else {
        return;
    };
    if avatar.single().is_ok_and(|avatar| {
        let p = avatar.translation;
        travel.lift_in_use(p.x, p.z)
    }) {
        if travel.lift == LiftPhase::Open {
            travel.choose_floor(active.level, delta);
        }
    } else {
        let level = active.level as i32 + delta;
        if (0..LEVELS as i32).contains(&level) {
            pending.0 = Some(level as u32);
        }
    }
}

/// The current physical interaction, shown on the HUD.
#[derive(Clone, Debug, Default, PartialEq, Eq, Resource)]
pub(crate) struct WorldPrompt {
    pub hint: String,
    pub dialogue: String,
    pub speaking: Option<Entity>,
}

/// E acts on the current fixture or person; Esc restores the walk.
#[allow(clippy::too_many_arguments)]
pub(super) fn interact(
    keys: Res<ButtonInput<KeyCode>>,
    building: Res<BuildingData>,
    active: Res<ActiveFloor>,
    capture: Res<crate::ui::render::KeyboardCapture>,
    avatar: Query<&Transform, With<Avatar>>,
    figures: Query<(Entity, &Transform, &crate::building::scene::FigureMarker), Without<Avatar>>,
    mut travel: ResMut<Travel>,
    mut prompt: ResMut<WorldPrompt>,
    mut selection: ResMut<Selection>,
) {
    if capture.0 {
        prompt.set_hint("");
        return;
    }
    if travel.stairs.is_some() {
        prompt.set_hint("Stairwell");
        return;
    }
    if keys.just_pressed(KeyCode::Escape) {
        selection.room = None;
        prompt.clear_dialogue();
    }
    let Ok(avatar) = avatar.single() else {
        return;
    };
    let p = avatar.translation;
    let pressed = keys.just_pressed(KeyCode::KeyE);
    if travel.lift_locks_movement() {
        prompt.set_hint("Lift in transit");
        return;
    }
    if travel.lift_in_use(p.x, p.z) {
        let code = building
            .0
            .level(travel.lift_target)
            .map_or("—", |floor| floor.code.as_str());
        match travel.lift {
            LiftPhase::Open => {
                prompt.set_hint(&format!(
                    "E  Ride to {code}    Page Up / Down  Select floor"
                ));
                if pressed {
                    travel.use_lift(active.level, p.x, p.z);
                }
            }
            _ => prompt.set_hint("Lift doors moving"),
        }
        return;
    }
    if near_lift(p.x, p.z) {
        prompt.set_hint(match travel.lift {
            LiftPhase::Closed => "E  Call lift",
            LiftPhase::Open => "Walk into the lift",
            _ => "Lift arriving",
        });
        if pressed {
            travel.use_lift(active.level, p.x, p.z);
        }
        return;
    }
    if (STAIR_LEFT..=STAIR_RIGHT).contains(&p.x)
        && ((p.z - STAIR_TOP).abs() < 1.35 || (p.z - STAIR_BOTTOM).abs() < 1.35)
    {
        prompt.set_hint("Stairs  ·  Walk through the landing");
        return;
    }
    let colleague = figures
        .iter()
        .filter(|(_, _, figure)| figure.level == active.level)
        .map(|(entity, transform, figure)| {
            let d = (transform.translation.x - p.x).hypot(transform.translation.z - p.z);
            (entity, figure, d)
        })
        .filter(|(_, _, distance)| *distance < 1.45)
        .min_by(|a, b| a.2.total_cmp(&b.2));
    if prompt.speaking.is_some() && colleague.map(|(entity, _, _)| entity) != prompt.speaking {
        prompt.clear_dialogue();
    }
    if let Some((entity, person, _)) = colleague {
        if prompt.speaking == Some(entity) {
            prompt.set_hint("E  Open their workstation    Esc  Leave");
            if pressed {
                selection.room = Some(person.room.clone());
                prompt.clear_dialogue();
            }
        } else {
            prompt.set_hint(&format!("E  Talk to {}", person.name));
            if pressed {
                prompt.speaking = Some(entity);
                prompt.dialogue =
                    format!("{} · You can open my workstation from here.", person.name);
                prompt.set_hint("E  Open their workstation    Esc  Leave");
            }
        }
        return;
    }
    let rooms = building.0.rooms_on(active.level);
    let layout = map_floor(&rooms);
    let nearest = layout
        .points
        .iter()
        .map(|point| {
            let distance = (point.x - avatar.translation.x).hypot(point.z - avatar.translation.z);
            (distance, point.room.clone())
        })
        .filter(|(distance, _)| *distance <= INSPECT_RANGE)
        .min_by(|a, b| a.0.total_cmp(&b.0));
    if let Some((_, room)) = nearest {
        let label = rooms
            .iter()
            .find(|candidate| candidate.id == room)
            .map_or("workstation", |room| room.label.as_str());
        prompt.set_hint(&format!("E  Open {label}"));
        if pressed {
            selection.room = Some(room);
        }
    } else {
        prompt.set_hint("");
    }
}

impl WorldPrompt {
    fn set_hint(&mut self, value: &str) {
        if self.hint != value {
            self.hint = value.to_owned();
        }
    }

    fn clear_dialogue(&mut self) {
        self.speaking = None;
        self.dialogue.clear();
    }
}
