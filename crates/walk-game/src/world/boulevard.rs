//! The street below the terrace. Share each vehicle mesh across both lanes.
//! Headlights paint the asphalt with additive gradients, without extra light slots.
use super::lighting::Lighting;
use crate::model::boulevard::{LANES, SPACING, position};
use bevy::{asset::RenderAssetUsages, light::NotShadowCaster, mesh::PrimitiveTopology, prelude::*};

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
}

type Paint = [f32; 4];
const TYRE: Paint = [0.008, 0.009, 0.014, 1.];
const CHROME: Paint = [0.46, 0.52, 0.61, 1.];
const GLASS: Paint = [0.025, 0.067, 0.105, 1.];

#[derive(Default)]
struct Panels {
    points: Vec<[f32; 3]>,
    colors: Vec<Paint>,
}

impl Panels {
    fn quad(&mut self, corners: [Vec3; 4], colors: [Paint; 4]) {
        for i in [0, 1, 2, 0, 2, 3] {
            self.points.push(corners[i].to_array());
            self.colors.push(colors[i]);
        }
    }

    fn block(&mut self, centre: Vec3, size: Vec3, color: Paint) {
        let half = size * 0.5;
        let axes = [Vec3::X, Vec3::Y, Vec3::Z];
        for i in 0..3 {
            let a = half * axes[(i + 1) % 3];
            let b = half * axes[(i + 2) % 3];
            for sign in [-1., 1.] {
                let p = centre + sign * half * axes[i];
                let a = sign * a;
                self.quad([p - a - b, p + a - b, p + a + b, p - a + b], [color; 4]);
            }
        }
    }

    fn finish(self) -> Mesh {
        Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::RENDER_WORLD,
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.points)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.colors)
        .with_computed_flat_normals()
    }
}

fn vehicle(paint: Paint, wagon: bool) -> Mesh {
    let mut body = Panels::default();
    let shade = |f| [paint[0] * f, paint[1] * f, paint[2] * f, 1.];
    let lower = shade(0.33_f32);
    let roof = if wagon { 1.56 } else { 1.39 };
    let rear = if wagon { -1.72 } else { -1.12 };
    // Cross-sections run from the rear bumper through the cabin to the bonnet.
    let sections = [
        (-2.19, 0.82, 0.76),
        (-2.01, 0.94, 0.87),
        (rear, roof, 0.68),
        (0.46, roof, 0.68),
        (1.24, 0.89, 0.85),
        (2.08, 0.78, 0.82),
        (2.21, 0.68, 0.74),
    ];
    body.block(Vec3::new(0., 0.46, 0.), Vec3::new(4.36, 0.44, 1.71), lower);
    body.block(Vec3::new(0., 0.245, 0.), Vec3::new(4.23, 0.09, 1.74), TYRE);
    for (i, pair) in sections.windows(2).enumerate() {
        let [(x, y, w), (u, v, d)] = [pair[0], pair[1]];
        let top = if i == 1 || i == 3 { GLASS } else { paint };
        body.quad(
            [
                Vec3::new(x, y, -w),
                Vec3::new(x, y, w),
                Vec3::new(u, v, d),
                Vec3::new(u, v, -d),
            ],
            [top; 4],
        );
        for s in [-1., 1.] {
            let a = Vec3::new(x, y, s * w);
            let b = Vec3::new(u, v, s * d);
            let c = Vec3::new(u, 0.63, s * 0.855);
            let e = Vec3::new(x, 0.63, s * 0.855);
            let l = a.lerp(e, ((y - 0.91) / (y - 0.63)).clamp(0., 1.));
            let r = b.lerp(c, ((v - 0.91) / (v - 0.63)).clamp(0., 1.));
            body.quad([e, c, r, l], [lower, lower, shade(0.73), shade(0.73)]);
            if (1..=3).contains(&i) {
                body.quad(
                    [l, r, b, a],
                    [GLASS, GLASS, [0.14, 0.21, 0.29, 1.], [0.14, 0.21, 0.29, 1.]],
                );
            }
        }
    }
    body.block(
        Vec3::new(-2.145, 0.73, 0.),
        Vec3::new(0.10, 0.20, 1.54),
        paint,
    );
    body.block(Vec3::new(2.19, 0.48, 0.), Vec3::new(0.05, 0.22, 0.96), TYRE);
    for s in [-1., 1.] {
        body.block(
            Vec3::new(-0.31, 1.12, s * 0.75),
            Vec3::new(0.085, roof - 0.91, 0.13),
            TYRE,
        );
        body.block(
            Vec3::new(0.94, 0.97, s * 0.91),
            Vec3::new(0.17, 0.10, 0.19),
            paint,
        );
        body.block(
            Vec3::new(2.2, 0.61, s * 0.62),
            Vec3::new(0.06, 0.103, 0.36),
            [9., 8., 6., 1.],
        );
        body.block(
            Vec3::new(-2.19, 0.69, s * 0.62),
            Vec3::new(0.06, 0.117, 0.38),
            [6., 0.025, 0.006, 1.],
        );
        for x in [-1.4, 1.39] {
            let centre = Vec3::new(x, 0.34, s * 0.89);
            for i in 0..20 {
                let rim = |j| {
                    let (sn, cs) = (j as f32 * std::f32::consts::TAU / 20.).sin_cos();
                    Vec3::new(cs, sn, 0.)
                };
                let (a, b) = (rim(i), rim(i + 1));
                let depth = Vec3::Z * s * 0.24;
                let p = centre + a * 0.34;
                let q = centre + b * 0.34;
                body.quad([p, q, q - depth, p - depth], [TYRE; 4]);
                body.quad([p, q, centre + b * 0.22, centre + a * 0.22], [TYRE; 4]);
                body.quad(
                    [
                        centre + a * 0.22,
                        centre + b * 0.22,
                        centre + b * 0.04,
                        centre + a * 0.04,
                    ],
                    [CHROME, CHROME, TYRE, TYRE],
                );
            }
        }
    }
    body.finish()
}

fn pools() -> Mesh {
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
    panels.finish()
}

/// Alternating shop windows, recessed mullions and slatted canopies. Bake
/// the fixtures into a single mesh and feather their wet-road reflections.
fn arcade() -> (Mesh, Mesh) {
    let mut fixtures = Panels::default();
    let mut reflections = Panels::default();
    let bronze = [0.09, 0.055, 0.038, 1.];
    for bay in -5_i32..5 {
        let x = bay as f32 * 6. + 3.;
        let tint = match bay.rem_euclid(3) {
            0 => [0.13, 0.74, 1., 1.],
            1 => [1., 0.22, 0.08, 1.],
            _ => [1., 0.58, 0.18, 1.],
        };
        let mut block =
            |dx, y, z, w, h, d, c| fixtures.block(Vec3::new(x + dx, y, z), Vec3::new(w, h, d), c);
        block(0., 2.23, 19.92, 5.95, 0.11, 2.4, bronze);
        block(0., 2.18, 18.75, 5.65, 0.036, 0.07, tint.map(|v| v * 3.));
        for pane in -2..=2 {
            let at = pane as f32 * 1.12;
            block(at, 1.13, 20.96, 1.08, 1.9, 0.04, [0.024, 0.039, 0.067, 1.]);
            for shelf in 0..3 {
                let y = 0.51 + shelf as f32 * 0.52;
                block(at, y, 20.9, 1.07, 0.06, 0.09, bronze);
                block(at, y - 0.034, 20.89, 0.99, 0.015, 0.07, tint);
                for i in 0..4 {
                    let h = 0.11 + ((i * 7 + shelf * 5 + pane + bay).rem_euclid(5) as f32) * 0.041;
                    block(
                        at - 0.36 + i as f32 * 0.24,
                        y + 0.03 + h / 2.,
                        20.895,
                        0.15,
                        h,
                        0.08,
                        [tint[0] * h, tint[1] * h, tint[2] * h, 1.],
                    );
                }
            }
        }
        // Keep the reflection on the asphalt, below the raised kerb.
        for i in 0..36 {
            let z = 18.27 - i as f32 * 0.14;
            let strength = (1. - i as f32 / 36.).powi(2);
            let half = 1.7 + 0.43 * (i as f32 * 4.3).sin();
            let at = |dx, dz| Vec3::new(x + dx, 0.013, z + dz);
            for edge in [-half, half] {
                let lit = [tint[0], tint[1], tint[2], strength];
                reflections.quad(
                    [at(0., 0.), at(edge, 0.), at(edge, -0.09), at(0., -0.09)],
                    [lit, [0.; 4], [0.; 4], lit],
                );
            }
        }
    }
    (fixtures.finish(), reflections.finish())
}

pub(super) fn spawn(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let mut road = Panels::default();
    road.block(
        Vec3::new(0., -7., 15.55),
        Vec3::new(150., 14., 6.18),
        [0.045, 0.052, 0.073, 1.],
    );
    road.block(
        Vec3::new(0., 0., 19.91),
        Vec3::new(150., 0.22, 2.8),
        [0.18, 0.16, 0.14, 1.],
    );
    for z in [12.69, 18.42] {
        road.block(
            Vec3::new(0., 0.055, z),
            Vec3::new(150., 0.11, 0.27),
            [0.25, 0.23, 0.24, 1.],
        );
    }
    for i in -15..15 {
        road.block(
            Vec3::new(i as f32 * 5., 0.005, 15.55),
            Vec3::new(2., 0.01, 0.1),
            [0.91, 0.54, 0.12, 1.],
        );
    }
    let surface = materials.add(StandardMaterial {
        unlit: true,
        ..default()
    });
    commands.spawn((
        Mesh3d(meshes.add(road.finish())),
        MeshMaterial3d(surface.clone()),
        NotShadowCaster,
        Pickable::IGNORE,
    ));
    let (shops, glints) = arcade();
    let reflections = materials.add(StandardMaterial {
        unlit: true,
        cull_mode: None,
        alpha_mode: AlphaMode::Add,
        ..default()
    });
    for (mesh, material) in [
        (
            shops,
            materials.add(StandardMaterial {
                unlit: true,
                ..default()
            }),
        ),
        (glints, reflections.clone()),
    ] {
        commands.spawn((
            Mesh3d(meshes.add(mesh)),
            MeshMaterial3d(material),
            NotShadowCaster,
            Pickable::IGNORE,
        ));
    }
    let cars = [
        ([0.79, 0.33, 0.046, 1.], false),
        ([0.11, 0.19, 0.27, 1.], true),
        ([0.69, 0.68, 0.61, 1.], false),
        ([0.45, 0.042, 0.035, 1.], true),
    ]
    .map(|(color, wagon)| meshes.add(vehicle(color, wagon)));
    let finish = materials.add(StandardMaterial {
        unlit: true,
        cull_mode: None,
        ..default()
    });
    let beam = meshes.add(pools());
    let pools = materials.add(StandardMaterial {
        unlit: true,
        cull_mode: None,
        alpha_mode: AlphaMode::Add,
        ..default()
    });
    for (lane, z) in LANES.into_iter().enumerate() {
        for (i, offset) in SPACING.into_iter().enumerate() {
            commands
                .spawn((
                    Car { lane, offset },
                    Transform::from_xyz(position(lane, offset, 0.), 0., z)
                        .with_rotation(Quat::from_rotation_y(lane as f32 * std::f32::consts::PI)),
                    Mesh3d(cars[(i + lane) % cars.len()].clone()),
                    MeshMaterial3d(finish.clone()),
                    NotShadowCaster,
                    Pickable::IGNORE,
                ))
                .with_child((
                    Mesh3d(beam.clone()),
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
        pose.translation.x = position(car.lane, car.offset, time.elapsed_secs());
    }
    let night = lighting.night.blend();
    let wet = lighting.rain.blend();
    let value = 1. - night * 0.55 - wet * 0.22;
    for (handle, color) in [
        (
            &street.reflections,
            Color::linear_rgba(1., 1., 1., wet * (0.14 + 0.53 * night)),
        ),
        (&street.surface, Color::linear_rgb(value, value, value)),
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
            pose.translation.x = boulevard::stroll(person.lane, person.offset, now).0;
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
                    speed: speed / scale,
                    phase: (index as f32 * 0.33 + lane as f32 * 0.57).fract(),
                },
                Transform::from_xyz(x, 0.11, z)
                    .with_rotation(Quat::from_rotation_y(yaw))
                    .with_scale(Vec3::splat(scale)),
                Visibility::Inherited,
                super::character::IgnoreScenePicking,
                bevy::world_serialization::WorldAssetRoot(scene.clone()),
            ));
        }
    }
}
