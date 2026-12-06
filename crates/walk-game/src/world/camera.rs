//! A shoulder camera with solid avoidance, plus an eye-height first-person view.

use bevy::prelude::*;

use crate::model::collision::{AVATAR_RADIUS, CollisionMap};
use crate::model::locomotion::recover_boom_distance;
use crate::model::traversal::{LIFT_BACK, LIFT_DOOR, LIFT_WIDTH, LIFT_X, floor_base};

use super::{ActiveFloor, Avatar, Boom, travel::Travel};

const FOCUS_HEIGHT: f32 = 1.45;
const EYE_HEIGHT: f32 = 1.64;
const SHOULDER: f32 = 0.38;
const AVATAR_CLEARANCE: f32 = AVATAR_RADIUS + 0.12;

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
    (active, travel): (Res<ActiveFloor>, Res<Travel>),
    colliders: Res<CollisionMap>,
    mut shown_reach: Local<Option<f32>>,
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
    if boom.first_person {
        visibility.set_if_neq(Visibility::Hidden);
        *shown_reach = None;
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
    let in_car = travel
        .lift
        .in_use(avatar.translation.x, avatar.translation.z);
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
    // Interpolate the reach along the newly checked ray. Interpolating from the old
    // camera position can cut through a desk or door jamb as the avatar turns or moves.
    let boom_length = offset.length();
    let clear_reach = boom_length * fraction.clamp(0.0, 1.0);
    let reach = recover_boom_distance(
        shown_reach.unwrap_or(clear_reach),
        clear_reach,
        time.delta_secs(),
    );
    *shown_reach = Some(reach);
    visibility.set_if_neq(if reach < AVATAR_CLEARANCE {
        Visibility::Hidden
    } else {
        Visibility::Inherited
    });
    desired.translation = focus + offset * (reach / boom_length);
    let shoulder = Quat::from_rotation_y(boom.yaw) * Vec3::X * SHOULDER;
    desired.look_to(shoulder - offset, Vec3::Y);
    *camera = desired;
}
