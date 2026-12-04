//! The third-person boom camera: it orbits the avatar, follows it, and never leaves the room.
//!
//! The boom is clipped against the interior box: when the orbit or the zoom would push the
//! camera through a wall, the ceiling or the floor, the boom shortens along its own line and
//! the camera still looks at the avatar. That is the camera half of "the room is enclosed".

use bevy::prelude::*;

use super::scene::STOREY_HEIGHT;
use super::{Avatar, Boom};

/// The point the camera looks at: the avatar's head.
const FOCUS_HEIGHT: f32 = 1.32;

/// How far the camera and its aim point sit to the avatar's right: the over-the-shoulder framing
/// that puts the character left of centre instead of dead in front of the view.
const SHOULDER: f32 = 0.42;

/// The interior volume the camera may occupy (inside the walls, under the ceiling).
const ROOM_MIN_X: f32 = -15.4;
const ROOM_MAX_X: f32 = 15.4;
const ROOM_MIN_Z: f32 = -8.5;
const ROOM_MAX_Z: f32 = 12.1;
const ROOM_MIN_Y: f32 = 0.55;
const ROOM_MAX_Y: f32 = 3.2;

/// The camera transform for a boom around an avatar standing at `avatar`.
pub fn boom_transform(avatar: Vec3, boom: &Boom) -> Transform {
    let focus = avatar + Vec3::new(0.0, FOCUS_HEIGHT, 0.0);
    let offset = Quat::from_euler(EulerRot::YXZ, boom.yaw, -boom.pitch, 0.0)
        * Vec3::new(0.0, 0.0, boom.distance);
    // The shoulder shift moves the camera and its aim together, so the avatar reads left of
    // centre and the aisle ahead stays visible instead of being filled by the character's back.
    let right = Quat::from_rotation_y(boom.yaw) * Vec3::X * SHOULDER;
    let t = clip_boom(avatar, focus, offset);
    Transform::from_translation(focus + right + offset * t).looking_at(focus + right, Vec3::Y)
}

/// The largest fraction of the boom that keeps the camera inside the room.
///
/// The camera box is the storey's interior, but the avatar and focus are world positions; the
/// vertical comparison is therefore taken relative to the storey's slab, which sits at an exact
/// multiple of the storey height. (Measured defect: comparing world y against the local box
/// collapsed the boom to its 0.12 floor on every floor above B3.)
fn clip_boom(avatar: Vec3, focus: Vec3, offset: Vec3) -> f32 {
    let base = (avatar.y / STOREY_HEIGHT).round() * STOREY_HEIGHT;
    let mut t = 1.0_f32;
    let axis = |f: f32, o: f32, min: f32, max: f32, t: &mut f32| {
        if o > 1e-4 {
            *t = t.min((max - f) / o);
        } else if o < -1e-4 {
            *t = t.min((min - f) / o);
        }
    };
    axis(focus.x, offset.x, ROOM_MIN_X, ROOM_MAX_X, &mut t);
    axis(focus.y - base, offset.y, ROOM_MIN_Y, ROOM_MAX_Y, &mut t);
    axis(focus.z, offset.z, ROOM_MIN_Z, ROOM_MAX_Z, &mut t);
    t.clamp(0.12, 1.0)
}

/// Follows the avatar, smoothing the boom's position between frames.
pub(super) fn follow_camera(
    time: Res<Time>,
    boom: Res<Boom>,
    avatar: Query<&Transform, (With<Avatar>, Without<Camera3d>)>,
    mut camera: Query<&mut Transform, (With<Camera3d>, Without<Avatar>)>,
) {
    let Ok(avatar) = avatar.single() else {
        return;
    };
    let Ok(mut camera) = camera.single_mut() else {
        return;
    };
    let desired = boom_transform(avatar.translation, &boom);
    let t = 1.0 - (-12.0 * time.delta_secs()).exp();
    camera.translation = camera.translation.lerp(desired.translation, t);
    camera.rotation = camera.rotation.slerp(desired.rotation, t);
}
