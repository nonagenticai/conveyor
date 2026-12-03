//! Keyboard and pointer input: movement with collision and sliding, the boom's orbit, the lift
//! keys and E to inspect.

use bevy::input::mouse::{AccumulatedMouseMotion, AccumulatedMouseScroll};
use bevy::prelude::*;

use crate::model::building::LEVELS;
use crate::model::collision::{AVATAR_RADIUS, CollisionMap};
use crate::model::layout::map_floor;

use super::{ActiveFloor, Avatar, Boom, BuildingData, PendingFloor, Selection};

const WALK_SPEED: f32 = 3.2;
const RUN_SPEED: f32 = 6.0;
/// How close the avatar must stand for E to open a room's sheet.
const INSPECT_RANGE: f32 = 3.5;

/// WASD moves the avatar relative to the camera's yaw; Shift runs; solids stop and slide it.
pub(super) fn move_avatar(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    boom: Res<Boom>,
    capture: Res<crate::ui::render::KeyboardCapture>,
    colliders: Res<CollisionMap>,
    mut avatar: Query<&mut Transform, With<Avatar>>,
) {
    if capture.0 {
        return;
    }
    let Ok(mut avatar) = avatar.single_mut() else {
        return;
    };
    let forward = Vec3::new(-boom.yaw.sin(), 0.0, -boom.yaw.cos());
    let right = Vec3::new(boom.yaw.cos(), 0.0, -boom.yaw.sin());
    let mut direction = Vec3::ZERO;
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
    if direction == Vec3::ZERO {
        return;
    }
    let speed = if keys.pressed(KeyCode::ShiftLeft) || keys.pressed(KeyCode::ShiftRight) {
        RUN_SPEED
    } else {
        WALK_SPEED
    };
    let step = direction.normalize() * speed * time.delta_secs().min(0.1);
    let (x, z) = colliders.resolve(
        avatar.translation.x,
        avatar.translation.z,
        step.x,
        step.z,
        AVATAR_RADIUS,
    );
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
    mut pending: ResMut<PendingFloor>,
) {
    if capture.0 {
        return;
    }
    let target = if keys.just_pressed(KeyCode::PageDown) {
        (active.level + 1 < LEVELS).then_some(active.level + 1)
    } else if keys.just_pressed(KeyCode::PageUp) {
        active.level.checked_sub(1)
    } else {
        None
    };
    if let Some(level) = target {
        pending.0 = Some(level);
    }
}

/// E opens the nearest room's sheet; Esc closes it.
pub(super) fn interact(
    keys: Res<ButtonInput<KeyCode>>,
    building: Res<BuildingData>,
    active: Res<ActiveFloor>,
    capture: Res<crate::ui::render::KeyboardCapture>,
    avatar: Query<&Transform, With<Avatar>>,
    mut selection: ResMut<Selection>,
) {
    if capture.0 {
        return;
    }
    if keys.just_pressed(KeyCode::Escape) {
        selection.room = None;
        return;
    }
    if !keys.just_pressed(KeyCode::KeyE) {
        return;
    }
    let Ok(avatar) = avatar.single() else {
        return;
    };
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
        selection.room = Some(room);
    }
}
