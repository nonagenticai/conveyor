//! Draw the people passing through the active floor. The timetable and the
//! walking live in `model::routine::commute`; this module only supplies what
//! the camera can see and keeps the entities in step.
use bevy::prelude::*;

use super::{DemoModel, IgnoreScenePicking};
use crate::building::scene::FigureMarker;
use crate::model::character_motion::{attention::Turn, identity::Identity};
use crate::model::collision::CollisionMap;
use crate::model::routine::commute::{
    COMMUTERS, Errand, FLOOR_CAP, Portal, Surroundings, actor, visit,
};
use crate::world::{ActiveFloor, Avatar, BuildingData, FloorRoot, sightline_clear, travel::Travel};

/// Nobody appears or vanishes on screen, or close enough to be noticed by a
/// player who turns round at that moment.
fn unseen(
    door: Vec2,
    base: f32,
    level: u32,
    player: Vec2,
    colliders: &CollisionMap,
    travel: &Travel,
    camera: (&Camera, &GlobalTransform),
) -> bool {
    if player.distance(door) < 3.5 {
        return false;
    }
    let (lens, view) = camera;
    ![0.1, 1., 1.8].into_iter().any(|height| {
        let point = Vec3::new(door.x, base + height, door.y);
        lens.world_to_ndc(view, point).is_some_and(|ndc| {
            // A body is half a metre across: leave it a margin at the edges.
            ndc.x.abs() < 1.25 && ndc.y.abs() < 1.2 && (0. ..=1.).contains(&ndc.z)
        }) && sightline_clear(
            Some(colliders),
            level,
            &travel.lifts,
            view.translation(),
            point,
        )
    })
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(in crate::world) fn circulate(
    mut commands: Commands,
    time: Res<Time>,
    active: Res<ActiveFloor>,
    building: Res<BuildingData>,
    colliders: Res<CollisionMap>,
    travel: Res<Travel>,
    roots: Query<(Entity, &FloorRoot, &GlobalTransform)>,
    camera: Query<(&Camera, &GlobalTransform), With<Camera3d>>,
    avatar: Query<&Transform, With<Avatar>>,
    staff: Query<(&FigureMarker, &Transform), Without<Avatar>>,
    mut errands: Query<
        (Entity, &mut Errand, &mut Transform, &mut Turn, &ChildOf),
        (Without<Avatar>, Without<FigureMarker>),
    >,
    mut opened: Local<Option<Entity>>,
    mut people: Local<Vec<Vec2>>,
    mut next: Local<f32>,
) {
    let (Ok(avatar), Ok(camera)) = (avatar.single(), camera.single()) else {
        return;
    };
    let Some((root, _, base)) = roots.iter().find(|row| row.1.level == active.level) else {
        return;
    };
    let base = base.translation().y;
    let clock = time.elapsed_secs();
    let dt = time.delta_secs().min(0.1);
    let player = avatar.translation.xz();
    let blend = 1. - (-8. * dt).exp();
    let hidden = |door: Vec2| {
        unseen(
            door,
            base,
            active.level,
            player,
            &colliders,
            &travel,
            camera,
        )
    };
    people.clear();
    people.extend(
        staff
            .iter()
            .filter(|(marker, _)| marker.level == active.level)
            .map(|(_, at)| at.translation.xz()),
    );
    let cast = people.len();
    people.extend(
        errands
            .iter()
            .filter(|row| row.4.parent() == root)
            .map(|row| row.2.translation.xz()),
    );
    let mut present = [false; COMMUTERS];
    let mut index = cast;
    for (entity, mut errand, mut pose, mut turn, parent) in &mut errands {
        if parent.parent() != root {
            continue;
        }
        present[errand.number] = true;
        let own = people[index];
        // Everybody but this one: park their own mark far off the plan.
        people[index] = Vec2::splat(1e4);
        let around = Surroundings {
            map: &colliders,
            player,
            people: &people,
        };
        let remaining = visit(errand.number, clock)
            .filter(|v| v.level == active.level)
            .map_or(0., |v| v.remaining);
        let mut position = own;
        let stays = errand.advance(&mut position, remaining, &around, hidden(own), dt);
        people[index] = position;
        index += 1;
        if !stays {
            commands.entity(entity).despawn();
            continue;
        }
        if position != own {
            pose.translation.x = position.x;
            pose.translation.z = position.y;
        }
        let yaw = errand.facing.x.atan2(errand.facing.y);
        let rotation = if errand.walking() {
            *turn = Turn::default();
            pose.rotation.slerp(Quat::from_rotation_y(yaw), blend)
        } else {
            let forward = pose.rotation * Vec3::Z;
            let current = forward.x.atan2(forward.z);
            Quat::from_rotation_y(turn.advance(current, yaw, false, dt))
        };
        pose.rotation = rotation;
    }
    // A floor that has just been built opens with its visitors in place.
    let settled = *opened != Some(root);
    *opened = Some(root);
    // Planning a way in is the one costly step; a refused arrival can wait.
    if !settled && clock < *next {
        return;
    }
    *next = clock + 0.5;
    let mut count = index - cast;
    for (n, here) in present.into_iter().enumerate() {
        if here || count >= FLOOR_CAP {
            continue;
        }
        let Some(stay) = visit(n, clock).filter(|v| v.level == active.level) else {
            continue;
        };
        let portal = Portal::between(active.level, stay.other, &building.0.stairs);
        // Ask about the door first: it is cheap, and planning a route is not.
        if !settled && !hidden(portal.threshold(n % 2 == 1)) {
            continue;
        }
        let around = Surroundings {
            map: &colliders,
            player,
            people: &people,
        };
        let Some((errand, at)) = Errand::begin(n, &stay, portal, &around, settled) else {
            continue;
        };
        people.push(at);
        count += 1;
        let look = Identity::of(&actor(n));
        let yaw = errand.facing.x.atan2(errand.facing.y);
        commands.entity(root).with_child((
            Transform::from_xyz(at.x, 0., at.y)
                .with_rotation(Quat::from_rotation_y(yaw))
                .with_scale(Vec3::splat(look.height)),
            Visibility::default(),
            Turn::default(),
            errand,
            look,
            IgnoreScenePicking,
            if n % 3 == 1 {
                DemoModel::Maya
            } else {
                DemoModel::Sam
            },
        ));
    }
}
