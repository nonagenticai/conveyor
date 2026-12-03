//! The third-person boom camera: it orbits the avatar and follows it around the floor.

use bevy::prelude::*;

use super::{Avatar, Boom};

/// The point the camera looks at, above the avatar's feet.
const FOCUS_HEIGHT: f32 = 1.15;

/// The camera transform for a boom around an avatar standing at `avatar`.
pub fn boom_transform(avatar: Vec3, boom: &Boom) -> Transform {
    let focus = avatar + Vec3::new(0.0, FOCUS_HEIGHT, 0.0);
    let offset = Quat::from_euler(EulerRot::YXZ, boom.yaw, -boom.pitch, 0.0)
        * Vec3::new(0.0, 0.0, boom.distance);
    Transform::from_translation(focus + offset).looking_at(focus, Vec3::Y)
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
