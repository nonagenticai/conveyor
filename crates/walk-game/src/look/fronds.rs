//! Reuse both leaf pivots in palm.glb. One shared mesh per tier keeps
//! the individual leaflets out of the ECS and avoids per-frame uploads.
use bevy::{
    asset::RenderAssetUsages,
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
};

#[derive(Resource)]
pub(super) struct Canopy {
    pub tiers: [Handle<Mesh>; 2],
    pub material: Handle<StandardMaterial>,
}

#[derive(Component)]
pub(super) struct Crown {
    pub rest: Quat,
    pub phase: f32,
}

pub(super) fn build(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    commands.insert_resource(Canopy {
        tiers: [meshes.add(fronds(false)), meshes.add(fronds(true))],
        material: materials.add(StandardMaterial {
            cull_mode: None,
            double_sided: true,
            perceptual_roughness: 0.87,
            ..default()
        }),
    });
}

fn fronds(upper: bool) -> Mesh {
    let mut positions = Vec::new();
    let mut normals = Vec::new();
    let mut colors = Vec::new();
    let mut indices = Vec::new();
    let mut ribbon = |points: [Vec3; 4], tint: Vec3| {
        let start = positions.len() as u32;
        let normal = (points[1] - points[0])
            .cross(points[2] - points[0])
            .normalize_or_zero();
        for (i, p) in points.into_iter().enumerate() {
            positions.push(p.to_array());
            normals.push(normal.to_array());
            colors.push((tint * if i < 2 { 0.66 } else { 1. }).extend(1.).to_array());
        }
        indices.extend([start, start + 1, start + 2, start + 2, start + 1, start + 3]);
    };
    for leaf in 0..8 {
        let k = leaf as f32;
        let angle = k * std::f32::consts::FRAC_PI_4 + (k * 2.7).sin() * 0.13;
        let out = Vec3::new(angle.cos(), 0., angle.sin());
        let side = Vec3::Y.cross(out);
        let length = if upper { 0.34 } else { 0.48 } + 0.06 * (k * 3.5).sin();
        let lift = if upper { 0.19 } else { 0.09 } + 0.042 * (k * 7.).cos();
        let tip = if upper { 0.06 } else { -0.14 };
        let spine = |u: f32| {
            out * (u * length)
                + Vec3::Y * (0.055 + 4. * lift * u * (1. - u) + tip * u)
                + side * (u * u * 0.046 * (k * 4.).sin())
        };
        for j in 0..24 {
            let u = j as f32 / 24.;
            let a = spine(u);
            let b = spine(u + 1. / 24.);
            let rib = side * (0.006 - 0.005 * u);
            ribbon(
                [a - rib, a + rib, b - rib, b + rib],
                Vec3::new(0.115, 0.14, 0.042),
            );
            if j < 2 {
                continue;
            }
            for sign in [-1., 1.] {
                let variation = (j as f32 * 17.3 + k * 3.4 + sign).sin();
                let spread = (u * std::f32::consts::PI).sin().sqrt() * (0.094 + 0.016 * variation);
                let bend = (side * sign + out * 0.64
                    - Vec3::Y * (if upper { 0.36 } else { 0.67 } + 0.15 * variation))
                    * spread;
                let mid = a.lerp(b, 0.5) + bend;
                let tint = Vec3::new(0.038, 0.104, 0.043) * (1. + variation * 0.25 + u * 0.3);
                ribbon([a, b, mid - out * 0.002, mid + out * 0.002], tint);
            }
        }
    }
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors)
    .with_inserted_indices(Indices::U32(indices))
}

pub(super) fn sway(
    time: Res<Time>,
    sky: Res<crate::world::lighting::Lighting>,
    mut crowns: Query<(&Crown, &mut Transform)>,
) {
    let t = time.elapsed_secs();
    let wet = sky.rain.blend();
    for (crown, mut transform) in &mut crowns {
        let phase = t * 1.72 + crown.phase;
        let gust = (0.62 * t + crown.phase * 0.4).sin();
        let lean = 0.058 * wet + (0.023 + 0.047 * wet) * (phase.sin() + gust * 0.53);
        transform.rotation = Quat::from_rotation_z(lean)
            * Quat::from_rotation_x(0.014 * (phase * 1.41).cos())
            * crown.rest;
    }
}
