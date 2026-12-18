//! A shoulder camera with solid avoidance, plus an eye-height first-person view.

use bevy::prelude::*;

use crate::model::camera::{CameraArm, clear_reach, crowd_reach};
use crate::model::collision::{AVATAR_RADIUS, CollisionMap};
use crate::model::traversal::{LIFT_DOOR, LIFT_X, floor_base};

use super::{ActiveFloor, Avatar, Boom, travel::Travel};

const FOCUS_HEIGHT: f32 = 1.45;
const EYE_HEIGHT: f32 = 1.64;
const SHOULDER: f32 = 0.38;
// A centred walking camera needs room to see past both shoulders. During a
// conversation the lens moves sideways and can safely frame a closer shot.
const WALK_CLEARANCE: f32 = 1.15;
const TALK_CLEARANCE: f32 = AVATAR_RADIUS + 0.35;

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

/// Ease into a two-person shot along the collision-tested camera ray. Leaving
/// the conversation restores the user's orbit and zoom without changing them.
#[derive(Default)]
pub(super) struct ConversationShot {
    partner: Option<Entity>,
    weight: f32,
    moving: f32,
    manual: bool,
    shoulder: f32,
    yaw: Option<f32>,
    depth: f32,
    stairs: f32,
    cabin: f32,
    offset: Vec3,
}

#[allow(clippy::too_many_arguments)]
pub(super) fn follow_camera(
    time: Res<Time>,
    boom: Res<Boom>,
    motion: Res<super::input::Motion>,
    (active, travel): (Res<ActiveFloor>, Res<Travel>),
    colliders: Res<CollisionMap>,
    prompt: Res<super::WorldPrompt>,
    selection: Res<super::Selection>,
    figures: Query<(Entity, &Transform, &crate::building::scene::FigureMarker), Without<Camera3d>>,
    mut shot: Local<ConversationShot>,
    mut arm: Local<CameraArm>,
    mut bystanders: Local<Vec<Vec3>>,
    windows: Query<&Window>,
    mut avatar: Query<(&Transform, &mut Visibility), (With<Avatar>, Without<Camera3d>)>,
    mut camera: Query<&mut Transform, (With<Camera3d>, Without<Avatar>)>,
) {
    let Ok((avatar, mut visibility)) = avatar.single_mut() else {
        return;
    };
    let Ok(mut camera) = camera.single_mut() else {
        return;
    };
    if boom.first_person {
        visibility.set_if_neq(Visibility::Hidden);
        *shot = ConversationShot::default();
        arm.reset();
        *camera = boom_transform(avatar.translation, &boom);
        return;
    }

    let dt = time.delta_secs().min(0.1);
    let ease = |rate: f32| 1. - (-rate * dt).exp();
    let shaft = travel.stairs.is_some();
    let p = avatar.translation;
    let portrait = windows.single().is_ok_and(|w| w.width() < w.height());
    // Ease the shoulder onto the door centreline before the jamb passes the lens.
    let cabin = ((2.20 - (p.x - LIFT_X).abs()) / 1.15).clamp(0., 1.)
        * ((LIFT_DOOR + 1.95 - p.z) / 1.4).clamp(0., 1.)
        * ((p.z - 1.) / 0.9).clamp(0., 1.);
    shot.cabin += (cabin - shot.cabin) * ease(10.);
    shot.stairs += (f32::from(shaft) - shot.stairs) * ease(9.);
    let pace = if shaft || prompt.speaking.is_some() || travel.lift.in_use(p.x, p.z) {
        0.
    } else {
        (motion.ground.speed / crate::model::locomotion::WALK_SPEED).min(1.25)
    };
    shot.moving += (pace - shot.moving) * ease(5.);
    let focus = p + Vec3::Y * (FOCUS_HEIGHT - 0.27 * shot.stairs - 0.18 * shot.moving);

    let previous = shot.partner;
    // Keep the partner in frame while inspecting their desk. Manual orbit
    // releases the shot until a new conversation starts.
    shot.partner = prompt.speaking.or_else(|| {
        let entity = previous?;
        let (_, pose, marker) = figures.get(entity).ok()?;
        (selection.room.as_ref() == Some(&marker.room)
            && marker.level == active.level
            && motion.ground.speed < 0.1
            && pose.translation.xz().distance(p.xz()) < 3.0)
            .then_some(entity)
    });
    // A speaker is the subject of the shot, never an obstacle. Retain the
    // exclusion when the player opens that colleague's workstation.
    bystanders.clear();
    if !shaft && !travel.lift.locks_movement() {
        let floor = Vec3::Y * floor_base(active.level);
        bystanders.extend(figures.iter().filter_map(|(id, pose, marker)| {
            (marker.level == active.level && Some(id) != shot.partner)
                .then_some(floor + pose.translation)
        }));
    }
    let changed = previous != shot.partner;
    if changed {
        shot.manual = false;
    }
    shot.manual |= boom.manual_orbit;
    let partner = shot
        .partner
        .and_then(|id| figures.get(id).ok())
        .map(|(_, pose, _)| pose);
    let engaged = !shaft && partner.is_some() && !shot.manual;
    if let Some(person) = partner.filter(|_| engaged) {
        // Figure transforms are local to the floor root. The camera and
        // player are world roots, including during a cross-floor arrival.
        let head = person.translation + Vec3::Y * (floor_base(active.level) + 1.46);
        shot.offset = head - focus;
    }
    let back = -shot.offset.xz().normalize_or_zero();
    let reverse = Vec3::new(back.x, 0., back.y);
    let side = Vec3::Y.cross(reverse);
    // Compare both shoulders at entry. Lock the choice so an idle gesture or
    // small changes in clearance cannot flip the shot across the action axis.
    if changed && engaged {
        let depth = if portrait { 2.15 } else { 1.52 };
        let lateral = if portrait { 0.58 } else { 0.91 };
        let score = |sign: f32| {
            let end = focus + reverse * depth + side * lateral * sign + Vec3::Y * 0.22;
            let reach = clear_reach(focus, end, &colliders, active.level, shaft, &travel.lift);
            let safe = crowd_reach(focus, end, reach, &bystanders);
            let eye = focus + (end - focus).normalize_or_zero() * safe;
            let target = focus + shot.offset;
            let line = target.distance(eye);
            // Penalise an obstructed view of the speaker even if the ray
            // from the player to that shoulder is clear.
            safe - (line - crowd_reach(target, eye, line, &bystanders))
        };
        shot.shoulder = if score(-1.) > score(1.) + 0.18 {
            -1.
        } else {
            1.
        };
    }

    // Rotate around the player rather than blending two opposite camera
    // positions through the player's head. Keep a bounded turn on reverse visits.
    let target_yaw = if engaged {
        back.x.atan2(back.y)
    } else {
        boom.yaw
    };
    let yaw = shot.yaw.unwrap_or(boom.yaw);
    let delta = target_yaw - yaw;
    let turn = delta.sin().atan2(delta.cos());
    let speed = if engaged { 4.4 } else { 8. };
    let yaw = if !engaged && shot.weight < 0.001 {
        boom.yaw
    } else {
        yaw + (turn * ease(if engaged { 8. } else { 14. })).clamp(-speed * dt, speed * dt)
    };
    shot.yaw = Some(yaw);
    // Delay the close-up until the subject is in front of the lens.
    let lock = if engaged {
        (1. - turn.abs() / 1.15).clamp(0., 1.)
    } else {
        0.
    };
    shot.weight += (lock - shot.weight) * ease(if shot.manual { 12. } else { 7. });
    let w = shot.weight;
    let right = Quat::from_rotation_y(yaw) * Vec3::X;
    let pitch = boom.pitch + 0.13 * shot.stairs;
    let rotation = Quat::from_euler(EulerRot::YXZ, yaw, -pitch, 0.);
    let length = boom.distance + 0.32 * shot.moving;
    let tight = shot.stairs.max(shot.cabin);
    let walk_length = length + (length.min(2.15) - length) * tight;
    let depth = if shot.depth > 0. {
        shot.depth
    } else {
        walk_length
    };
    shot.depth = depth + (walk_length - depth) * ease(12.);
    let shoulder = SHOULDER * (1. - tight) * if portrait { 0.62 } else { 1. };
    let walk = rotation * Vec3::Z * shot.depth + right * shoulder;
    let close = Quat::from_rotation_y(yaw) * Vec3::Z * if portrait { 2.15 } else { 1.52 }
        + right * shot.shoulder * if portrait { 0.58 } else { 0.91 }
        + Vec3::Y * 0.22;
    let desired = focus + walk.lerp(close, w);
    let eye = arm.resolve(
        focus,
        desired,
        &colliders,
        active.level,
        shaft,
        &travel.lift,
        &bystanders,
        dt,
    );
    let reach = eye.distance(focus);
    let hidden = arm.hide_avatar(
        reach,
        WALK_CLEARANCE + (TALK_CLEARANCE - WALK_CLEARANCE) * w,
    );
    visibility.set_if_neq(if hidden {
        Visibility::Hidden
    } else {
        Visibility::Inherited
    });

    let bias = if portrait { 0.065 } else { 0.22 };
    let target = focus + shot.offset - side * shot.shoulder * bias;
    let forward = rotation * Vec3::NEG_Z;
    let talking = (target - eye).normalize_or_zero();
    let look = forward.lerp(talking, w).try_normalize().unwrap_or(forward);
    *camera = Transform::from_translation(eye).looking_to(look, Vec3::Y);
}
