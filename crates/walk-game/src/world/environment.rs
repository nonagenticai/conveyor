//! The sky carried by the camera and local light reflected by the architecture.
//!
//! The generation itself is pure and lives in `model::sky` (native-tested); this module
//! assembles the `Image` assets Bevy's renderer uploads. A camera-attached
//! `EnvironmentMapLight` is the one image-based lighting path Bevy 0.20 offers on WebGL2 —
//! reflection probes need binding arrays the WebGL2 backend does not have (`bevy_pbr` 0.20.1
//! `light_probe/environment_map.rs`, read 2026-12-03).
//!
//! Two maps, because the two halves of IBL want opposite things:
//!
//! - the **diffuse** map is the sky convolved over a wide cone (a 16 px face, no mips): what the
//!   walls bounce back as fill;
//! - the **specular** map is the sky with a mip chain whose cone widens as the mip rises, so a
//!   polished floor's reflection softens with its roughness instead of staying a mirror.

use bevy::asset::RenderAssetUsages;
use bevy::light::{EnvironmentMapLight, NotShadowCaster};
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;
use bevy::render::render_resource::{
    Extent3d, TextureDimension, TextureFormat, TextureViewDescriptor, TextureViewDimension,
};

use crate::model::sky;
use crate::model::traversal::{LIFT_WIDTH, Shaft};

/// The specular cube's face size at mip 0.
const SPECULAR_FACE: u32 = 64;

/// The diffuse cube's face size. It is convolved over a hemisphere, so detail would be lost
/// anyway; a small face keeps the boot cost and the GPU memory at nothing.
const DIFFUSE_FACE: u32 = 16;

/// The environment light's strength, in the units `EnvironmentMapLight::intensity` documents.
///
/// The sky's mean is about 1.1 and the diffuse convolution multiplies it by π, so this is
/// roughly 1 380 of irradiance — about twice the flat ambient the scene carried before it had a
/// sky (650), and a seventh of the 30 000 lux sun. Measured against the recorded frames.
pub(super) const INTENSITY: f32 = 360.0;

/// Wraps one cube's half-float bytes in the `Image` the renderer uploads.
pub(crate) fn cube_image(size: u32, levels: u32, data: Vec<u8>) -> Image {
    let mut image = Image::new_uninit(
        Extent3d {
            width: size,
            height: size,
            depth_or_array_layers: 6,
        },
        TextureDimension::D2,
        TextureFormat::Rgba16Float,
        RenderAssetUsages::RENDER_WORLD,
    );
    image.texture_descriptor.mip_level_count = levels;
    // The cube view is what the PBR shader binds as `texture_cube<f32>`.
    image.texture_view_descriptor = Some(TextureViewDescriptor {
        dimension: Some(TextureViewDimension::Cube),
        ..default()
    });
    image.data = Some(data);
    image
}

fn interior_diffuse(size: u32, mut data: Vec<u8>) -> Image {
    sky::add_interior_bounce(size, &mut data);
    cube_image(size, 1, data)
}

/// Builds the environment light: the two cubes and the intensity that puts them in the sun's
/// units.
pub fn build(images: &mut Assets<Image>) -> EnvironmentMapLight {
    let specular_levels = SPECULAR_FACE.ilog2() + 1;
    // A 64 px face is 1.4° per texel, so mip 0 keeps the sun's disc readable and each mip widens
    // the cone until the top one is nearly the whole hemisphere.
    let specular = images.add(cube_image(
        SPECULAR_FACE,
        specular_levels,
        sky::cube(SPECULAR_FACE, specular_levels, |level| {
            if level == 0 {
                0.0
            } else {
                0.09 * (1u32 << (level - 1)) as f32
            }
        }),
    ));
    // The diffuse map has no mips: the shader samples it at LOD 0, so the convolution is baked
    // into that one level.
    let diffuse = images.add(interior_diffuse(
        DIFFUSE_FACE,
        sky::cube(DIFFUSE_FACE, 1, |_| 0.95),
    ));

    EnvironmentMapLight {
        diffuse_map: diffuse,
        specular_map: specular,
        intensity: INTENSITY,
        ..default()
    }
}

/// Builds the environment light from a baked HDRI cube pair (`look::assets::SkyCube`).
///
/// The baked file carries the same layout `build` generates: six faces, each face's mips
/// contiguous, RGBA16F. The intensity is shared, so swapping the source does not change the
/// room's exposure calibration or remove the indoor bounce.
pub fn build_from(
    specular_size: u32,
    specular_levels: u32,
    specular: Vec<u8>,
    diffuse_size: u32,
    diffuse: Vec<u8>,
    images: &mut Assets<Image>,
) -> EnvironmentMapLight {
    EnvironmentMapLight {
        diffuse_map: images.add(interior_diffuse(diffuse_size, diffuse)),
        specular_map: images.add(cube_image(specular_size, specular_levels, specular)),
        intensity: INTENSITY,
        ..default()
    }
}

/// Approximate the spill from the linear fixtures on their backing surfaces.
/// Bloom only scatters bright pixels in screen space, so it disappears as
/// soon as a fixture leaves the frame. The reflected light stays in the room.
/// All strips share one indexed mesh, no light slots or extra texture reads.
pub(super) fn fixture_spill(
    parent: &mut ChildSpawnerCommands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    level: u32,
) {
    use crate::building::scene::{ACOUSTIC_RAFTS, ROOM_HEIGHT};

    let mut positions = Vec::new();
    let mut normals = Vec::new();
    let mut colors = Vec::new();
    let mut indices = Vec::new();
    // Two short fades at the ends. Across the strip the bright core falls
    // away more quickly than the broad penumbra. Directions are half extents.
    let mut strip = |centre: Vec3, along: Vec3, across: Vec3, light: Vec3| {
        let normal = along.cross(across).normalize().to_array();
        let start = positions.len() as u32;
        let edge = 1. - (0.32 / along.length()).min(0.45);
        let profile = [0., 0.06, 0.20, 0.55, 1., 0.55, 0.20, 0.06, 0.];
        let stride = profile.len() as u32;
        for (u, gain) in [(-1., 0.), (-edge, 1.), (edge, 1.), (1., 0.)] {
            for (i, weight) in profile.into_iter().enumerate() {
                let v = 2. * i as f32 / (stride - 1) as f32 - 1.;
                let n = positions.len() as u32;
                // End the wash at its backing surface even for a cut-out
                // storey viewed from the stairs or the adjacent floor.
                let mut point = centre + along * u + across * v;
                point.y = point.y.min(ROOM_HEIGHT);
                point.z = point.z.min(12.34);
                positions.push(point.to_array());
                normals.push(normal);
                colors.push(light.extend(gain * weight).to_array());
                if n >= start + stride && i > 0 {
                    let a = n - stride - 1;
                    indices.extend([a, n - 1, n, a, n, a + 1]);
                }
            }
        }
    };

    // Perimeter coves graze the plaster above the wall art. The timber
    // header masks the upper half of the profile. A warmer secondary band
    // picks up the planted wall sill just above the chair rail.
    strip(
        Vec3::new(0., 3.24, -8.605),
        Vec3::X * 15.62,
        Vec3::Y * 0.94,
        Vec3::new(0.21, 0.119, 0.048),
    );
    strip(
        Vec3::new(0., 1.205, -8.597),
        Vec3::X * 3.03,
        Vec3::Y * 0.47,
        Vec3::new(0.25, 0.165, 0.061),
    );
    for side in [-1., 1.] {
        strip(
            Vec3::new(side * 15.625, 3.24, 1.8),
            Vec3::Z * (side * 10.46),
            Vec3::Y * 0.92,
            Vec3::new(0.19, 0.11, 0.046),
        );
        // A narrow line of reflected light breaks up the dark walnut
        // inside each of the column sconces, on both sides of the aisle.
        for x in [-12., -4., 4., 12.] {
            strip(
                Vec3::new(x, 1.61, 9. + side * 0.308),
                Vec3::Y * 0.99,
                -Vec3::X * (side * 0.205),
                Vec3::new(0.12, 0.158, 0.175),
            );
        }
    }
    // Sunlit strips on the stone along the bottom of the curtain wall.
    // Use the glass bays' spacing and let the mullions break the reflection.
    let bay = (32. - 2. * crate::model::collision::WALL_THICKNESS) / 13.;
    for i in -6..=6 {
        let centre = Vec3::new(i as f32 * bay, 0.008, 12.31);
        strip(
            centre,
            Vec3::X * (bay * 0.5),
            -Vec3::Z * 0.95,
            Vec3::new(0.30, 0.157, 0.061),
        );
    }
    // The stone beneath each bay throws a much broader, dimmer patch
    // back onto the soffit over the promenade. Skew the wash along the
    // sun's horizontal projection. End before the stair opening and leave
    // the outer half-bays clear of the solid side walls.
    let [sun_x, _, sun_z] = sky::sun_direction();
    let sweep = Vec3::new(sun_x / sun_z * 0.48, 0., 1.) * 2.14;
    for i in -5..=5 {
        strip(
            Vec3::new(i as f32 * bay + 0.35, ROOM_HEIGHT - 0.014, 10.16),
            Vec3::X * (bay * 0.54),
            sweep,
            Vec3::new(0.125, 0.074, 0.036),
        );
    }
    // Return a little of the same low light up the sunward side of
    // the concrete columns. Keep the wash below the timber collars.
    for x in [-12., -4., 4., 12.] {
        strip(
            Vec3::new(x - 0.283, 1.13, 9.),
            Vec3::Z * 0.28,
            Vec3::Y * 1.12,
            Vec3::new(0.135, 0.081, 0.035),
        );
    }
    // Rear rail and uprights in look::apply::dress_floors. Keep the wash
    // behind the raised lettering and in front of the planted wall.
    strip(
        Vec3::new(0., 2.92, -8.59),
        Vec3::X * 6.78,
        Vec3::Y * 0.48,
        Vec3::new(0.32, 0.018, 0.075),
    );
    for side in [-1., 1.] {
        strip(
            Vec3::new(side * 7.6, 1.55, -8.59),
            Vec3::Y * 1.47,
            -Vec3::X * 0.56,
            Vec3::new(0.014, 0.19, 0.32),
        );
        // Grazing light over the exposed ceiling along each raft edge.
        for (x, z, depth) in ACOUSTIC_RAFTS {
            strip(
                Vec3::new(x + side * 1.635, ROOM_HEIGHT - 0.012, z),
                -Vec3::Z * (depth * 0.5),
                Vec3::X * 0.72,
                Vec3::new(0.28, 0.18, 0.095),
            );
        }
    }
    let mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors)
    .with_inserted_indices(Indices::U32(indices));
    let spill = materials.add(StandardMaterial {
        alpha_mode: AlphaMode::Add,
        unlit: true,
        fog_enabled: false,
        ..default()
    });
    parent.spawn((
        Mesh3d(meshes.add(mesh)),
        MeshMaterial3d(spill.clone()),
        NotShadowCaster,
        Pickable::IGNORE,
    ));

    // Light from the car fans out across the landing. The fan starts at the
    // door plane and scales about its centre as the two leaves separate.
    let mut positions = Vec::new();
    let mut colors = Vec::new();
    let mut indices = Vec::new();
    for (z, gain) in [(0., 1.), (0.32, 0.8), (0.95, 0.36), (1.65, 0.12), (2.4, 0.)] {
        let half = LIFT_WIDTH * 0.5 + z * 0.28;
        for (x, edge) in [(-1., 0.), (-0.82, 0.72), (0., 1.), (0.82, 0.72), (1., 0.)] {
            let n = positions.len() as u32;
            positions.push([x * half, 0., z]);
            colors.push([0.38_f32, 0.24, 0.105, gain * edge]);
            if n >= 5 && !n.is_multiple_of(5) {
                indices.extend([n - 6, n - 1, n, n - 6, n, n - 5]);
            }
        }
    }
    let fan = Mesh::new(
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
    let fan = meshes.add(fan);
    for shaft in Shaft::ALL {
        parent.spawn((
            LiftSpill { shaft, level },
            Mesh3d(fan.clone()),
            MeshMaterial3d(spill.clone()),
            Transform::from_xyz(shaft.x(), 0.014, shaft.door() + 0.045),
            Visibility::Hidden,
            NotShadowCaster,
            Pickable::IGNORE,
        ));
    }
}

#[derive(Component)]
pub(super) struct LiftSpill {
    shaft: Shaft,
    level: u32,
}

#[derive(Component)]
pub(super) struct Train;

/// The nearer skyline ends at z=54 and the next street starts at z=58.
/// A single track in that gap gives the sunset depth as the train passes
/// behind the nearer towers. Merge every carriage and light into one draw.
pub(super) fn spawn_viaduct(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) {
    let finish = materials.add(StandardMaterial {
        unlit: true,
        ..default()
    });
    let block = |x, y, z, width, height, depth, colour: [f32; 4]| {
        let mesh = Mesh::from(Cuboid::new(width, height, depth)).translated_by(Vec3::new(x, y, z));
        let colours = vec![colour; mesh.count_vertices()];
        mesh.with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colours)
    };
    let steel = [0.028, 0.036, 0.055, 1.];
    let shadow = [0.009, 0.014, 0.026, 1.];
    let mut bridge = block(0., -0.46, 0., 400., 0.92, 3.2, shadow);
    bridge
        .merge(&block(0., -0.12, -1.61, 400., 0.22, 0.05, steel))
        .expect("indexed viaduct");
    for i in -8..=7 {
        let x = i as f32 * 24. + 10.;
        bridge
            .merge(&block(x, -12.5, 0., 1.35, 25., 2.2, shadow))
            .expect("indexed pier");
        bridge
            .merge(&block(x, -1.23, 0., 4.8, 0.76, 2.5, steel))
            .expect("indexed cap");
    }
    commands.spawn((
        Mesh3d(meshes.add(bridge)),
        MeshMaterial3d(finish.clone()),
        Transform::from_xyz(0., 11., 56.),
        NotShadowCaster,
        Pickable::IGNORE,
    ));
    // The trees are rooted in a planted roof terrace. Extend the podium to
    // street level so basement windows also see a continuous building face.
    use crate::look::apply::{PALMS, TERRACE_HEIGHT};
    let stone = [0.09, 0.077, 0.062, 1.];
    let leaves = [0.022, 0.058, 0.036, 1.];
    let lamp = [1.1, 0.56, 0.21, 1.];
    let recess = crate::model::boulevard::SHOP_FRONT - 19.;
    let mut podium = block(0., -8.5, recess / 2., 64., 16., 32. - recess, steel);
    let mut add = |part: Mesh| podium.merge(&part).expect("indexed terrace");
    add(block(0., -0.44, 0., 64.6, 0.24, 32.6, stone));
    for level in 0..4 {
        let y = -2.35 - 3.85 * level as f32;
        add(block(0., y, -16.03 + recess, 63.8, 2.4, 0.08, shadow));
        for bay in -15..=15 {
            let x = 2. * bay as f32;
            add(block(x, y, -16.10 + recess, 0.16, 2.55, 0.18, stone));
            if (bay * 7 + level * 3) % 5 == 0 {
                add(block(
                    x + 0.97,
                    y + 0.1,
                    -16.09 + recess,
                    1.75,
                    1.92,
                    0.04,
                    [0.37, 0.21, 0.098, 1.],
                ));
            }
        }
    }
    // Two bands of paving join the palms, the tower entrance and the
    // timber lounges. The exposed stone between slabs acts as the joint.
    let paver = [0.23, 0.195, 0.154, 1.];
    let cedar = [0.23, 0.098, 0.038, 1.];
    let sage = [0.065, 0.136, 0.055, 1.];
    let glass_edge = [0.19, 0.32, 0.36, 1.];
    for z in [-6.9, 4.] {
        for i in -7..=7 {
            add(block(i as f32 * 2.8, -0.30, z, 2.74, 0.07, 2.1, paver));
        }
    }
    for x in [-8., 7.] {
        for i in 0..4 {
            add(block(
                x,
                -0.30,
                -4.74 + i as f32 * 2.18,
                2.1,
                0.07,
                2.12,
                paver,
            ));
        }
    }
    add(block(-8., -0.30, 5.5, 2.1, 0.07, 0.85, paver));
    // Raised beds have a recessed plinth, broad coping and tufts of
    // contrasting foliage. Kept low so the passing train stays in view.
    for (x, z, _, _) in PALMS {
        let z = z - 35.;
        add(block(x, -0.18, z, 5.2, 0.26, 3.8, steel));
        add(block(x, 0.09, z, 5.35, 0.31, 3.92, paver));
        add(block(x, 0.26, z, 4.94, 0.38, 3.56, leaves));
        for (dx, dz, h) in [(-1.6, -0.92, 0.48), (1.35, 0.75, 0.69), (0.9, -1.02, 0.34)] {
            add(block(x + dx, 0.42, z + dz, 1.42, h, 1.08, sage));
        }
    }
    for (x, z) in [(-2., -1.5), (-16., -11.2), (15., -11.2)] {
        // A slatted canopy, a matching deck and two facing benches. The
        // narrow amber strips sit just below the front and rear beams.
        add(block(x, -0.24, z, 7.8, 0.21, 5.5, cedar));
        for side in [-1., 1.] {
            let beam = z + side * 2.3;
            for dx in [-3.35, 3.35] {
                add(block(x + dx, 1.15, beam, 0.19, 2.64, 0.19, steel));
            }
            add(block(x, 2.47, beam, 7.52, 0.23, 0.24, steel));
            add(block(x, 2.34, beam, 6.4, 0.045, 0.13, lamp));
            let seat = x + side * 1.92;
            add(block(seat, 0.02, z, 0.48, 0.32, 2.85, shadow));
            add(block(seat, 0.29, z, 0.79, 0.22, 3.24, paver));
            add(block(seat + side * 0.35, 0.56, z, 0.18, 0.59, 3.24, cedar));
            let bed = x + side * 3.45;
            add(block(bed, 0.13, z, 0.83, 0.53, 4.2, steel));
            add(block(bed, 0.55, z, 0.75, 0.55, 4.05, leaves));
        }
        for i in -6..=6 {
            add(block(x + i as f32 * 0.60, 2.68, z, 0.25, 0.23, 5.55, cedar));
        }
        add(block(x, 0.03, z, 0.68, 0.34, 1.75, steel));
        add(block(x, 0.26, z, 1.1, 0.12, 2.1, paver));
    }
    // Draw the edges and fixing channels of clear balustrades, leaving
    // the panes open rather than adding a second translucent draw.
    for side in [-1., 1.] {
        let z = side * 15.8;
        add(block(0., -0.22, z, 64., 0.20, 0.16, steel));
        add(block(0., 0.79, z, 64., 0.07, 0.09, glass_edge));
        add(block(side * 32., 0.79, 0., 0.09, 0.07, 31.6, glass_edge));
        for i in -8..=8 {
            add(block(i as f32 * 4., 0.30, z, 0.06, 1.03, 0.08, glass_edge));
        }
        for i in -3..=3 {
            add(block(
                side * 32.,
                0.25,
                i as f32 * 4.,
                0.08,
                1.13,
                0.06,
                glass_edge,
            ));
        }
    }
    for x in [-30., -21., -12., -3., 6., 15., 24., 30.] {
        add(block(x, 0.12, -15.8, 0.25, 1.05, 0.25, shadow));
        add(block(x, 0.65, -15.8, 0.26, 0.18, 0.26, lamp));
    }
    commands.spawn((
        Mesh3d(meshes.add(podium)),
        MeshMaterial3d(finish.clone()),
        Transform::from_xyz(0., TERRACE_HEIGHT, 35.),
        NotShadowCaster,
        Pickable::IGNORE,
    ));

    let mut train = block(0., 0.32, 0., 36., 0.64, 1.98, shadow);
    for car in [-12.4, 0., 12.4] {
        let mut add = |part: Mesh| train.merge(&part).expect("indexed carriage");
        add(block(car, 1.55, 0., 12., 2.36, 2.5, steel));
        add(block(car, 2.82, 0., 10.8, 0.2, 2.28, shadow));
        add(block(
            car,
            0.92,
            -1.26,
            12.,
            0.13,
            0.04,
            [0.66, 0.12, 0.07, 1.],
        ));
        for pane in 0..8 {
            let x = car + (pane as f32 - 3.5) * 1.42;
            let warm = [0.72, 0.92, 0.84][pane % 3];
            add(block(
                x,
                1.86,
                -1.26,
                1.19,
                0.98,
                0.04,
                [warm, warm * 0.65, warm * 0.34, 1.],
            ));
        }
    }
    for (x, colour) in [(-18., [1.4, 0.04, 0.02, 1.]), (18., [2.4, 2.1, 1.75, 1.])] {
        train
            .merge(&block(x, 1.18, -1.29, 0.7, 0.28, 0.06, colour))
            .expect("indexed running lights");
    }
    commands.spawn((
        Train,
        Mesh3d(meshes.add(train)),
        MeshMaterial3d(finish),
        Transform::from_xyz(-36., 11., 56.),
        NotShadowCaster,
        Pickable::IGNORE,
    ));
}

pub(super) fn animate_lighting(
    time: Res<Time>,
    active: Res<super::ActiveFloor>,
    travel: Res<super::travel::Travel>,
    mut fans: Query<(&LiftSpill, &mut Transform, &mut Visibility), Without<Train>>,
    mut trains: Query<&mut Transform, With<Train>>,
) {
    for (spill, mut transform, mut visibility) in &mut fans {
        let open = travel.lifts.get(spill.shaft).doors;
        if active.level != spill.level || open <= 0.001 {
            visibility.set_if_neq(Visibility::Hidden);
            continue;
        }
        visibility.set_if_neq(Visibility::Inherited);
        if transform.scale.x != open {
            transform.scale = Vec3::new(open, 1., open.sqrt());
        }
    }
    // Constant speed, with the reset behind the ends of the skyline.
    for mut train in &mut trains {
        train.translation.x = (time.elapsed_secs() * 8. + 144.) % 360. - 180.;
    }
}
