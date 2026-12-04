//! A shoulder camera with solid avoidance, plus an eye-height first-person view.

use bevy::prelude::*;

use crate::model::collision::CollisionMap;
use crate::model::traversal::{LIFT_BACK, LIFT_DOOR, LIFT_WIDTH, LIFT_X, floor_base};

use super::{ActiveFloor, Avatar, Boom, travel::Travel};

const FOCUS_HEIGHT: f32 = 1.45;
const EYE_HEIGHT: f32 = 1.64;
const SHOULDER: f32 = 0.38;

pub fn boom_transform(avatar: Vec3, boom: &Boom) -> Transform {
    let rotation = Quat::from_euler(EulerRot::YXZ, boom.yaw, -boom.pitch, 0.0);
    if boom.first_person {
        return Transform::from_translation(avatar + Vec3::Y * EYE_HEIGHT).with_rotation(rotation);
    }
    let focus = avatar + Vec3::Y * FOCUS_HEIGHT;
    let shoulder = Quat::from_rotation_y(boom.yaw) * Vec3::X * SHOULDER;
    Transform::from_translation(focus + shoulder + rotation * Vec3::Z * boom.distance)
        .looking_at(focus + shoulder, Vec3::Y)
}

pub(super) fn follow_camera(
    time: Res<Time>,
    boom: Res<Boom>,
    active: Res<ActiveFloor>,
    travel: Res<Travel>,
    colliders: Res<CollisionMap>,
    mut avatar: Query<(&Transform, &mut Visibility), (With<Avatar>, Without<Camera3d>)>,
    mut camera: Query<&mut Transform, (With<Camera3d>, Without<Avatar>)>,
) {
    let Ok((avatar, mut visibility)) = avatar.single_mut() else {
        return;
    };
    let Ok(mut camera) = camera.single_mut() else {
        return;
    };
    let mut desired = boom_transform(avatar.translation, &boom);
    let next_visibility = if boom.first_person {
        Visibility::Hidden
    } else {
        Visibility::Inherited
    };
    let perspective_changed = *visibility != next_visibility;
    if perspective_changed {
        *visibility = next_visibility;
    }
    if boom.first_person {
        *camera = desired;
        return;
    }

    let shaft = travel.stairs.is_some();
    let focus = avatar.translation + Vec3::Y * if shaft { 1.18 } else { FOCUS_HEIGHT };
    if shaft {
        let rotation = Quat::from_euler(EulerRot::YXZ, boom.yaw, -boom.pitch - 0.13, 0.0);
        desired.translation = focus + rotation * Vec3::Z * boom.distance.min(2.15);
    }
    let offset = desired.translation - focus;
    let in_car = travel.lift_in_use(avatar.translation.x, avatar.translation.z);
    let mut fraction = 1.0_f32;
    let mut clip_axis = |start: f32, step: f32, min: f32, max: f32| {
        if step > 1e-4 {
            fraction = fraction.min((max - start) / step);
        } else if step < -1e-4 {
            fraction = fraction.min((min - start) / step);
        }
    };
    if in_car {
        clip_axis(
            focus.x,
            offset.x,
            LIFT_X - LIFT_WIDTH / 2.0 + 0.15,
            LIFT_X + LIFT_WIDTH / 2.0 - 0.15,
        );
        clip_axis(focus.z, offset.z, LIFT_BACK + 0.15, LIFT_DOOR - 0.13);
        clip_axis(FOCUS_HEIGHT, offset.y, 0.36, 2.46);
    } else {
        clip_axis(focus.x, offset.x, -15.45, 15.45);
        clip_axis(focus.z, offset.z, -8.45, 12.06);
        if !shaft {
            let base = floor_base(active.level);
            clip_axis(focus.y - base, offset.y, 0.40, 3.17);
        }
    }
    if !shaft && !in_car {
        let start = [focus.x, focus.z];
        let end = [desired.translation.x, desired.translation.z];
        for solid in &colliders.solids {
            let expanded = solid.expand(0.13);
            if !expanded.contains(start[0], start[1])
                && let Some(hit) = expanded.segment_entry(start, end)
            {
                fraction = fraction.min(hit - 0.025);
            }
        }
    }
    desired.translation = focus + offset * fraction.clamp(0.08, 1.0);
    let shoulder = Quat::from_rotation_y(boom.yaw) * Vec3::X * SHOULDER;
    desired = desired.looking_at(focus + shoulder * fraction.clamp(0.0, 1.0), Vec3::Y);
    // Retract on the first frame of an obstruction, then ease back out.
    let retreating =
        camera.translation.distance_squared(focus) > desired.translation.distance_squared(focus);
    let smoothing = if retreating || perspective_changed {
        1.0
    } else {
        1.0 - (-15.0 * time.delta_secs()).exp()
    };
    camera.translation = camera.translation.lerp(desired.translation, smoothing);
    camera.rotation = camera.rotation.slerp(desired.rotation, smoothing);
}
