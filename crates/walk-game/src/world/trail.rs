//! Floor guidance projected onto the active slab. The textures are built once
//! and reused on every floor, including when a new trip replaces a previous one.
use super::{ActiveFloor, Avatar};
use crate::building::materials::image;
use crate::model::{navigation::ClickWalk, traversal::floor_base};
use bevy::{light::NotShadowCaster, prelude::*};

#[derive(Component)]
pub(super) enum Guide {
    Step(usize),
    Bend,
    Goal,
}

const STEPS: usize = 14;

fn decal(images: &mut Assets<Image>, goal: bool, ink: [u8; 4]) -> StandardMaterial {
    // Measured in local plane space. A dark keyline keeps the luminous
    // chevrons legible on sunlit stone as well as dark carpet.
    let mut pixels = Vec::with_capacity(64 * 64 * 4);
    for row in 0..64 {
        for col in 0..64 {
            let p = (Vec2::new(col as f32, row as f32) - Vec2::splat(31.5)) / 32.;
            let (distance, color) = if goal {
                let r = p.length();
                let ring = (r - 0.76).abs() - 0.053;
                let diamond = p.x.abs() + p.y.abs() - 0.29;
                (ring.min(diamond), ink)
            } else {
                // Both arms point toward -Z, the route marker's local forward.
                let arm = Vec2::new(0.65, 0.58);
                let q = Vec2::new(p.x.abs(), p.y + 0.29);
                let along = (q.dot(arm) / arm.length_squared()).clamp(0., 1.);
                (q.distance(arm * along) - 0.127, ink)
            };
            let rgba = if distance <= 0. {
                color
            } else {
                let alpha = (1. - distance / 0.135).clamp(0., 1.);
                [9, 15, 30, (230. * alpha.sqrt()) as u8]
            };
            pixels.extend_from_slice(&rgba);
        }
    }
    StandardMaterial {
        base_color_texture: Some(images.add(image(64, 64, pixels, true, false))),
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        ..default()
    }
}

pub(super) fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
) {
    let patch = meshes.add(Plane3d::default().mesh().size(1., 1.));
    let arrow = materials.add(decal(&mut images, false, [97, 255, 227, 255]));
    let bend = materials.add(decal(&mut images, false, [255, 201, 88, 255]));
    let goal = materials.add(decal(&mut images, true, [255, 91, 165, 255]));
    for (guide, material) in (0..STEPS)
        .map(|i| (Guide::Step(i), arrow.clone()))
        .chain([(Guide::Goal, goal), (Guide::Bend, bend)])
    {
        commands.spawn((
            guide,
            Mesh3d(patch.clone()),
            MeshMaterial3d(material),
            Transform::default(),
            Visibility::Hidden,
            NotShadowCaster,
            Pickable::IGNORE,
        ));
    }
}

pub(super) fn place(
    active: Res<ActiveFloor>,
    walk: Res<ClickWalk>,
    time: Res<Time>,
    clean: Res<super::CleanView>,
    player: Query<&Transform, With<Avatar>>,
    mut guides: Query<(&Guide, &mut Transform, &mut Visibility), Without<Avatar>>,
) {
    let Ok(player) = player.single() else { return };
    if clean.active {
        for (_, _, mut visible) in &mut guides {
            visible.set_if_neq(Visibility::Hidden);
        }
        return;
    }
    let origin = player.translation.xz();
    let path = walk.trail(active.level, origin);
    let goal = walk.target(active.level);
    // Point along the exit aisle. Keep the corner and destination readable
    // by suppressing ordinary arrows under each marker.
    let bend = walk
        .directions(active.level, origin)
        .and_then(|cue| cue.bend)
        .filter(|b| {
            (0.50..=10.).contains(&b.distance)
                && goal.is_some_and(|end| b.point.distance(end) > 0.85)
        });
    let height = floor_base(active.level) + 0.042;
    let phase = time.elapsed_secs() * 4.;
    for (guide, mut pose, mut visible) in &mut guides {
        match *guide {
            Guide::Step(index) => {
                let Some(&(p, dir)) = path.get(index).filter(|(p, _)| {
                    goal.is_some_and(|end| p.distance(end) > 0.58)
                        && bend.is_none_or(|b| b.point.distance(*p) > 0.57)
                }) else {
                    visible.set_if_neq(Visibility::Hidden);
                    continue;
                };
                pose.translation = Vec3::new(p.x, height, p.y);
                pose.rotation = Quat::from_rotation_y((-dir.x).atan2(-dir.y));
                // Index from the destination to keep the travelling pulse continuous
                // as the closest step disappears underneath the player.
                let wave = 0.5 + 0.5 * (phase + (path.len() - index) as f32 * 1.15).sin();
                pose.scale = Vec3::splat(0.44 + 0.13 * wave.powi(3));
            }
            Guide::Bend => {
                let Some(b) = bend else {
                    visible.set_if_neq(Visibility::Hidden);
                    continue;
                };
                pose.translation = Vec3::new(b.point.x, height + 0.001, b.point.y);
                pose.rotation = Quat::from_rotation_y((-b.exit.x).atan2(-b.exit.y));
                pose.scale = Vec3::splat(0.82);
            }
            Guide::Goal => {
                let Some(p) = goal else {
                    visible.set_if_neq(Visibility::Hidden);
                    continue;
                };
                pose.translation = Vec3::new(p.x, height + 0.002, p.y);
                pose.scale = Vec3::splat(0.91 + 0.07 * phase.sin());
            }
        }
        visible.set_if_neq(Visibility::Inherited);
    }
}
