//! A shoulder camera with solid avoidance, plus an eye-height first-person view.

use bevy::prelude::*;

use crate::model::camera::{CameraArm, clear_reach_lifts, crowd_reach};
use crate::model::collision::{AVATAR_RADIUS, CollisionMap};
use crate::model::traversal::{STAIR_BOTTOM, STAIR_LEFT, STAIR_RIGHT, Shaft, floor_base};

use super::{ActiveFloor, Avatar, Boom, travel::Travel};

#[derive(Component)]
pub(super) struct PortraitLight;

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
    run: crate::model::camera::RunShot,
    film: crate::model::camera::FilmShot,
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
    (active, travel, lighting): (
        Res<ActiveFloor>,
        Res<Travel>,
        Res<super::lighting::Lighting>,
    ),
    colliders: Res<CollisionMap>,
    prompt: Res<super::WorldPrompt>,
    selection: Res<super::Selection>,
    figures: Query<(Entity, &Transform, &crate::building::scene::FigureMarker), Without<Camera3d>>,
    mut shot: Local<ConversationShot>,
    mut arm: Local<CameraArm>,
    mut bystanders: Local<Vec<Vec3>>,
    windows: Query<&Window>,
    mut fill: Query<
        (&mut Transform, &mut PointLight),
        (
            With<PortraitLight>,
            Without<Avatar>,
            Without<Camera3d>,
            Without<crate::building::scene::FigureMarker>,
        ),
    >,
    mut avatar: Query<(&Transform, &mut Visibility), (With<Avatar>, Without<Camera3d>)>,
    mut camera: Query<(&mut Transform, &mut Projection), (With<Camera3d>, Without<Avatar>)>,
) {
    let Ok((avatar, mut visibility)) = avatar.single_mut() else {
        return;
    };
    let Ok((mut camera, mut projection)) = camera.single_mut() else {
        return;
    };
    let mut lens = |degrees: f32, extra: f32| {
        if let Projection::Perspective(lens) = &mut *projection {
            lens.fov = boom.framing.fov(degrees) + extra.to_radians();
        }
    };
    if boom.first_person {
        lens(55., 0.);
        if let Ok((_, mut light)) = fill.single_mut() {
            light.intensity = 0.;
        }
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
    let aspect = windows
        .single()
        .map_or(16. / 9., |window| window.width() / window.height().max(1.));
    let portrait = aspect < 1.;
    // Ease the shoulder onto the door centreline before the jamb passes the lens.
    let cabin = Shaft::ALL
        .into_iter()
        .map(|shaft| {
            ((2.20 - (p.x - shaft.x()).abs()) / 1.15).clamp(0., 1.)
                * ((shaft.door() + 1.95 - p.z) / 1.4).clamp(0., 1.)
                * ((p.z - 1.) / 0.9).clamp(0., 1.)
        })
        .fold(0.0_f32, f32::max);
    shot.cabin += (cabin - shot.cabin) * ease(10.);
    shot.stairs += (f32::from(shaft) - shot.stairs) * ease(9.);
    let pace = if shaft || prompt.speaking.is_some() || travel.lifts.in_use(p.x, p.z) {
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
    if !shaft && !travel.lifts.locks_movement() {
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
        .map(|(_, pose, marker)| (pose, marker.maya));
    let engaged = !shaft && partner.is_some() && !shot.manual;
    if let Some((person, maya)) = partner.filter(|_| engaged) {
        // Figure transforms are local to the floor root. The camera and
        // player are world roots, including during a cross-floor arrival.
        let head = person.translation
            + Vec3::Y * (floor_base(active.level) + if maya { 1.38 } else { 1.46 });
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
            let reach = clear_reach_lifts(
                focus,
                end,
                &colliders,
                active.level,
                shaft,
                &[&travel.lifts.main, &travel.lifts.kata],
            );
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
    // When stepping off the bottom tread the camera is still above the
    // flight. Keep it close until the line of sight clears the rising steps.
    let landing = ((STAIR_RIGHT + 0.6 - p.x).min(p.x - STAIR_LEFT + 0.6) / 0.6).clamp(0., 1.)
        * ((p.z - STAIR_BOTTOM + 3.0) / 2.).clamp(0., 1.)
        * ((STAIR_BOTTOM + 1. - p.z) / 0.8).clamp(0., 1.)
        * (yaw.cos() * 1.5).clamp(0., 1.);
    let tight = shot.stairs.max(shot.cabin).max(landing);
    let back = Quat::from_rotation_y(yaw) * Vec3::Z;
    let facing = avatar.rotation * Vec3::Z;
    shot.film
        .advance(boom.framing.film, facing.dot(back), facing.dot(right), dt);
    let film = shot.film.weight * (1. - tight) * (1. - w);
    let pitch = boom.pitch + 0.13 * shot.stairs;
    let pitch = pitch + (shot.film.pitch() - pitch) * film;
    let rotation = Quat::from_euler(EulerRot::YXZ, yaw, -pitch, 0.);
    let length = boom.distance + 0.32 * shot.moving;
    let length = length + (shot.film.distance(boom.distance) - length) * film;
    let walk_length = length + (length.min(2.15) - length) * tight;
    let depth = if shot.depth > 0. {
        shot.depth
    } else {
        walk_length
    };
    shot.depth = depth + (walk_length - depth) * ease(12.);
    // Give the subject room beside the avatar even with a narrow phone
    // frustum. Keep the extra offset inside the same collision sweep.
    let zoom = boom.framing.zoom_weight();
    let offset = if portrait {
        SHOULDER * 0.62 + 0.19 * zoom
    } else {
        SHOULDER + 0.24 * zoom
    };
    let lateral = motion.ground.direction.normalize_or_zero().dot(right.xz());
    shot.run.advance(motion.ground.speed, lateral, dt);
    let room = (1. - tight) * (1. - zoom) * (1. - w);
    let lead = shot.run.lead * room * if portrait { 0.17 } else { 0.36 };
    let shoulder = (offset * boom.framing.shoulder() * (1. - tight) + lead) * (1. - film);
    let walk = rotation * Vec3::Z * shot.depth + right * shoulder;
    let close = Quat::from_rotation_y(yaw) * Vec3::Z * if portrait { 2.15 } else { 1.52 }
        + right * shot.shoulder * if portrait { 0.58 } else { 0.91 }
        + Vec3::Y * 0.22;
    let desired = focus + walk.lerp(close, w);
    let eye = arm.resolve_lifts(
        focus,
        desired,
        &colliders,
        active.level,
        shaft,
        &[&travel.lifts.main, &travel.lifts.kata],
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

    // A soft key just off the speaker's eyeline recovers faces against
    // bright glazing. Keep the range short and fade with manual orbit.
    if let Ok((mut pose, mut light)) = fill.single_mut() {
        // Reuse the portrait light as a soft edge on the near shoulder.
        // Fade out before moving the source between people.
        let intensity = if w > 0.01 {
            pose.translation =
                focus + shot.offset + reverse * 0.78 + side * shot.shoulder * 0.54 + Vec3::Y * 0.52;
            8800. * w * w
        } else if !hidden && (zoom > 0. || lighting.night.blend() > 0.) {
            // A broad, slightly warm key follows the camera at night.
            // Offset it across the cheek so the face still has modelling
            // against the bright exterior. Never stack two portrait lights.
            let night = lighting.night.blend();
            let key = night * (1. - 0.35 * zoom);
            pose.translation = focus
                + right * (shoulder + 0.35 * key)
                + rotation * Vec3::Z * 0.48
                + back * (0.29 * key)
                + Vec3::Y * (0.64 - 0.16 * key);
            let power = 2900. * zoom + (4500. + 2700. * film) * key;
            power * (1. - w * 100.) * (1. - tight)
        } else {
            0.
        };
        if light.intensity != intensity {
            light.intensity = intensity;
        }
    }
    // Hold the lens during a visit to frame the speaker. Only change
    // the aim and field of view, leaving the collision-tested eye in place.
    let detail = zoom * w * w;
    let bias = if portrait { 0.065 } else { 0.22 } * (1. - 0.6 * detail);
    // Leave the chin clear of the higher action card in portrait view.
    let rise = if portrait { 0.035 } else { 0.105 };
    let target = focus + shot.offset - side * shot.shoulder * bias + Vec3::Y * (rise * detail);
    // Hold a consistent chest-up frame across different approach distances.
    // Finish turning before tightening the lens, with more room on phones.
    let distance = eye.distance(target).max(0.5);
    let half_height = if portrait {
        0.94 - 0.31 * detail
    } else {
        0.63 - 0.23 * detail
    };
    let degrees = (2. * (half_height / distance).atan())
        .to_degrees()
        .clamp(17. - 6. * detail, 55.);
    // Compose only after collision resolution. If the eye is forced into
    // first person by an obstruction, do not turn it back toward the body.
    let framing = film * ((reach - WALK_CLEARANCE) / 0.6).clamp(0., 1.);
    let (height, nose_room, film_fov) = shot.film.composition(reach, aspect, zoom);
    lens(
        55. + (degrees - 55.) * w * w + (film_fov - 55.) * framing,
        5. * room * shot.run.width * (1. - film),
    );
    let forward = rotation * Vec3::NEG_Z;
    let actor = p + Vec3::Y * height + right * nose_room;
    let forward = forward
        .lerp((actor - eye).normalize_or_zero(), framing)
        .try_normalize()
        .unwrap_or(forward);
    let talking = (target - eye).normalize_or_zero();
    let look = forward.lerp(talking, w).try_normalize().unwrap_or(forward);
    *camera = Transform::from_translation(eye).looking_to(look, Vec3::Y);
}
