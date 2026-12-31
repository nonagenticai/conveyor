//! The street below the terrace. Share each vehicle mesh across both lanes.
//! Headlights paint the asphalt with additive gradients, without extra light slots.
use super::environment::{scenery, upload};
use super::lighting::Lighting;
use crate::model::boulevard::{LANES, PAVEMENT_TOP, SPACING, panels::Panels, position};
use crate::model::boulevard::{car_presence, shops, vehicle, walker_presence};
use bevy::{light::NotShadowCaster, prelude::*};

#[derive(Component)]
pub(super) struct Car {
    lane: usize,
    offset: f32,
}

#[derive(Resource)]
pub(super) struct Street {
    reflections: Handle<StandardMaterial>,
    pools: Handle<StandardMaterial>,
    surface: Handle<StandardMaterial>,
    finish: Handle<StandardMaterial>,
    lamps: Handle<StandardMaterial>,
}

fn beams() -> Panels {
    let mut panels = Panels::default();
    for side in [-1.0_f32, 1.] {
        for (start, end, color) in [
            (2., 6.1, [1., 0.83, 0.52, 1.]),
            (-2., -3.5, [0.85, 0.012, 0.003, 1.]),
        ] {
            let point = |x, z| Vec3::new(x, 0.018, side * 0.59 + z);
            for edge in [-1., 1.] {
                panels.quad(
                    [
                        point(start, 0.),
                        point(start, edge * 0.34),
                        point(end, edge * 0.86),
                        point(end, 0.),
                    ],
                    [color, [0.; 4], [0.; 4], [0.; 4]],
                );
            }
        }
    }
    panels
}

pub(super) fn spawn(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let [surface, rooms] = std::array::from_fn(|_| {
        materials.add(StandardMaterial {
            unlit: true,
            ..default()
        })
    });
    // Additive layers skip the fog, which would tint their dark edges.
    let [reflections, pools, lamps] = std::array::from_fn(|_| {
        materials.add(StandardMaterial {
            unlit: true,
            fog_enabled: false,
            cull_mode: None,
            alpha_mode: AlphaMode::Add,
            depth_bias: -40.,
            ..default()
        })
    });
    let arcade = shops::build(super::monitor::glyph);
    for (panels, material) in [
        (arcade.shell, &surface),
        (arcade.rooms, &rooms),
        (arcade.glow, &lamps),
        (arcade.glints, &reflections),
    ] {
        commands.spawn(scenery(&mut meshes, panels, material));
    }
    let finish = materials.add(StandardMaterial {
        unlit: true,
        cull_mode: None,
        ..default()
    });
    let cars = [
        ([0.52, 0.24, 0.05], false),
        ([0.10, 0.17, 0.25], true),
        ([0.60, 0.58, 0.53], false),
        ([0.36, 0.045, 0.038], true),
        ([0.055, 0.06, 0.07], false),
    ]
    .map(|(color, wagon)| upload(&mut meshes, vehicle::build(color, wagon, true)));
    let beam = upload(&mut meshes, beams());
    for (lane, z) in LANES.into_iter().enumerate() {
        for (i, offset) in SPACING.into_iter().enumerate() {
            commands
                .spawn((
                    Car { lane, offset },
                    Transform::from_xyz(position(lane, offset, 0.), 0., z)
                        .with_rotation(Quat::from_rotation_y(lane as f32 * std::f32::consts::PI)),
                    cars[(i * 3 + lane) % cars.len()].clone(),
                    MeshMaterial3d(finish.clone()),
                    NotShadowCaster,
                    Pickable::IGNORE,
                ))
                .with_child((
                    beam.clone(),
                    MeshMaterial3d(pools.clone()),
                    NotShadowCaster,
                    Pickable::IGNORE,
                ));
        }
    }
    commands.insert_resource(Street {
        reflections,
        pools,
        surface,
        finish,
        lamps,
    });
}

pub(super) fn drive(
    time: Res<Time>,
    mut cars: Query<(&Car, &mut Transform)>,
    lighting: Res<Lighting>,
    street: Res<Street>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    for (car, mut pose) in &mut cars {
        let x = position(car.lane, car.offset, time.elapsed_secs());
        pose.translation.x = x;
        pose.scale = Vec3::splat(car_presence(x));
    }
    let night = lighting.night.blend();
    let wet = lighting.rain.blend();
    let value = 1. - night * 0.50 - wet * (0.30 - 0.16 * night);
    let shine = (0.16 + 0.84 * night + 0.12 * wet).min(1.);
    for (handle, color) in [
        (
            &street.reflections,
            Color::linear_rgba(1., 1., 1., wet * (0.14 + 0.53 * night)),
        ),
        // Wet stone darkens; at night the street keeps the lamps' warmth.
        (
            &street.surface,
            Color::linear_rgb(value * 0.98, value * 0.96, value),
        ),
        (&street.lamps, Color::linear_rgb(shine, shine, shine)),
        (
            &street.finish,
            Color::linear_rgb(value, value, value + 0.12 * night),
        ),
        (
            &street.pools,
            Color::linear_rgba(1., 1., 1., 0.16 + night * 0.47 + wet * 0.29),
        ),
    ] {
        if materials
            .get(handle)
            .is_some_and(|mat| mat.base_color != color)
            && let Some(mut mat) = materials.get_mut(handle)
        {
            mat.base_color = color;
        }
    }
}

#[derive(Component)]
pub(crate) struct Pedestrian {
    pub(super) speed: f32,
    pub(super) phase: f32,
    lane: usize,
    offset: f32,
    height: f32,
}

/// Only B3 can see beneath the canopy. Keep these rigs out of the office
/// population, interaction queries and animation budget on every other floor.
pub(super) fn stroll(
    mut commands: Commands,
    active: Res<super::ActiveFloor>,
    character: Res<super::character::Character>,
    gltfs: Res<Assets<bevy::gltf::Gltf>>,
    time: Res<Time>,
    mut walkers: Query<(Entity, &Pedestrian, &mut Transform)>,
) {
    use crate::model::{boulevard, building::LEVELS};
    if active.level != LEVELS - 1 {
        for (root, ..) in &walkers {
            commands.entity(root).despawn();
        }
        return;
    }
    let now = time.elapsed_secs();
    if !walkers.is_empty() {
        for (_, person, mut pose) in &mut walkers {
            let (x, _) = boulevard::stroll(person.lane, person.offset, now);
            pose.translation.x = x;
            pose.scale = Vec3::splat(person.height * walker_presence(x));
        }
        return;
    }
    let Some(scene) = gltfs
        .get(&character.sam)
        .and_then(|model| model.scenes.first())
    else {
        return;
    };
    for (lane, z) in boulevard::FOOTPATH.into_iter().enumerate() {
        let yaw = if lane == 0 { 1. } else { -1. } * std::f32::consts::FRAC_PI_2;
        for (index, offset) in boulevard::WALKERS.into_iter().enumerate() {
            let (x, speed) = boulevard::stroll(lane, offset, now);
            let scale = [0.94, 1.02, 0.98, 1.04][(index + lane) % 4];
            commands.spawn((
                Pedestrian {
                    lane,
                    offset,
                    height: scale,
                    speed: speed / scale,
                    phase: (index as f32 * 0.33 + lane as f32 * 0.57).fract(),
                },
                Transform::from_xyz(x, PAVEMENT_TOP, z)
                    .with_rotation(Quat::from_rotation_y(yaw))
                    .with_scale(Vec3::splat(scale)),
                Visibility::Inherited,
                super::character::IgnoreScenePicking,
                bevy::world_serialization::WorldAssetRoot(scene.clone()),
            ));
        }
    }
}
