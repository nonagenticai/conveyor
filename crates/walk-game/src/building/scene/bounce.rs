//! Small pools of bounced light and contact shade on horizontal surfaces.
//! WebGL's light budget is already allocated to the ceiling and portrait
//! lights. Batch the fixed details for a whole floor in a single draw.
use super::{super::Station, StationKind};
use bevy::asset::RenderAssetUsages;
use bevy::light::NotShadowCaster;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;

pub(super) fn spawn(
    parent: &mut ChildSpawnerCommands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    stations: &[Station],
) {
    let mut positions = Vec::new();
    let mut colors = Vec::new();
    let mut indices = Vec::new();
    // Work in linear light. Draw the contact shadows last so rims and
    // feet stay dark even when they are inside the falloff of a lamp.
    let shade = Vec3::new(0.005, 0.006, 0.012);
    let mut pool = |center: Vec3, radii: Vec2, color: Vec3, strength: f32| {
        let start = positions.len() as u32;
        let sides = 16;
        positions.push(center.to_array());
        colors.push(color.extend(strength).to_array());
        for (ring, (radius, gain)) in [(0.36, 0.78), (0.7, 0.22), (1., 0.)]
            .into_iter()
            .enumerate()
        {
            let base = positions.len() as u32;
            for step in 0..sides {
                let t = step as f32 * std::f32::consts::TAU / sides as f32;
                let delta = Vec2::from_angle(t) * radii * radius;
                positions.push((center + Vec3::new(delta.x, 0., -delta.y)).to_array());
                colors.push(color.extend(strength * gain).to_array());
                let a = base + step;
                let b = base + (step + 1) % sides;
                if ring == 0 {
                    indices.extend([start, a, b]);
                } else {
                    indices.extend([a - sides, a, b, a - sides, b, b - sides]);
                }
            }
        }
    };
    for x in [-12., -4., 4., 12.] {
        pool(Vec3::new(x, 0.007, 9.), Vec2::new(0.91, 0.79), shade, 0.64);
    }
    for station in stations.iter().filter(|s| s.kind == StationKind::Desk) {
        let origin = Vec3::new(station.x, 0., station.z);
        let mut desk = |x, y, z, w, d, colour, opacity| {
            pool(
                origin + Vec3::new(x, y, z),
                Vec2::new(w, d),
                colour,
                opacity,
            );
        };
        // Offset the lamp pool toward the writing surface. The two levels
        // follow the top of the timber and the raised felt pad respectively.
        desk(
            -0.45,
            0.792,
            -0.096,
            0.408,
            0.36,
            Vec3::new(1.0, 0.58, 0.23),
            0.29,
        );
        desk(
            0.,
            0.796,
            0.103,
            0.296,
            0.105,
            Vec3::new(0.13, 0.54, 0.85),
            0.18,
        );
        desk(-0.52, 0.793, -0.22, 0.15, 0.12, shade, 0.72);
        desk(-0.50, 0.793, 0.16, 0.104, 0.098, shade, 0.66);
        desk(0., 0.793, -0.14, 0.30, 0.156, shade, 0.72);
        desk(0.58, 0.793, -0.286, 0.27, 0.17, shade, 0.65);
        desk(0., 0.797, 0.12, 0.30, 0.122, shade, 0.61);
        desk(0.30, 0.797, 0.12, 0.083, 0.094, shade, 0.56);
        for side in [-1., 1.] {
            desk(side * 0.674, 0.030, 0., 0.15, 0.57, shade, 0.72);
        }
    }
    let mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(
        Mesh::ATTRIBUTE_NORMAL,
        vec![Vec3::Y.to_array(); positions.len()],
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors)
    .with_inserted_indices(Indices::U32(indices));
    parent.spawn((
        Mesh3d(meshes.add(mesh)),
        MeshMaterial3d(materials.add(StandardMaterial {
            alpha_mode: AlphaMode::Blend,
            unlit: true,
            fog_enabled: false,
            ..default()
        })),
        Pickable::IGNORE,
        NotShadowCaster,
    ));
}
