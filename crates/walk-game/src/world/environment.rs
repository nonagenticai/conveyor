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

use crate::model::boulevard::panels::{Panels, vary};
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

/// The two materials the whole district shares. `daylight` follows the sky
/// and `glow` is everything outside that shines, including the lit windows.
#[derive(Resource)]
pub(super) struct City {
    pub daylight: Handle<StandardMaterial>,
    pub glow: Handle<StandardMaterial>,
}

pub(super) fn upload(meshes: &mut Assets<Mesh>, panels: Panels) -> Mesh3d {
    let mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, panels.points)
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, panels.colors)
    .with_computed_flat_normals();
    Mesh3d(meshes.add(mesh))
}

/// Fixed panels in world space. The colours carry the light: nothing casts.
pub(super) fn scenery(
    meshes: &mut Assets<Mesh>,
    panels: Panels,
    material: &Handle<StandardMaterial>,
) -> impl Bundle {
    (
        upload(meshes, panels),
        MeshMaterial3d(material.clone()),
        NotShadowCaster,
        Pickable::IGNORE,
    )
}

const STEEL: Vec3 = Vec3::new(0.10, 0.115, 0.14);
const STONE: Vec3 = Vec3::new(0.40, 0.345, 0.285);
const CEDAR: Vec3 = Vec3::new(0.40, 0.20, 0.095);
const LAMP: [f32; 4] = [1.5, 0.80, 0.34, 1.];

/// The district, its railway and the planted terrace. A single track runs
/// between the terrace block and the towers behind it, so the train gives
/// the sunset depth as it passes.
pub(super) fn spawn_viaduct(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) {
    let daylight = materials.add(StandardMaterial {
        unlit: true,
        ..default()
    });
    // Draw behind the glass and the rain, which also blend. Fog would add
    // its own colour to the black surround of every additive panel.
    let glow = materials.add(StandardMaterial {
        unlit: true,
        fog_enabled: false,
        cull_mode: None,
        alpha_mode: AlphaMode::Add,
        depth_bias: -400.,
        ..default()
    });
    let (mut city, mut lights) = crate::model::boulevard::city::build();
    let mut viaduct = |x: f32, y: f32, z: f32, size: [f32; 3], colour: Vec3| {
        city.solid(Vec3::new(x, y + 11., z + 56.), size.into(), colour);
    };
    // The deck in bays, its parapets, and hammerhead piers beneath.
    for i in 0..24 {
        let x = i as f32 * 12. - 138.;
        let tone = 0.9 + 0.2 * vary(i, 0, 5);
        viaduct(x, -0.46, 0., [11.94, 0.92, 3.2], STONE * tone);
        viaduct(x, 0.16, -1.62, [11.94, 0.62, 0.14], STONE * tone * 1.15);
        viaduct(x, -0.04, -1.72, [12., 0.1, 0.16], STEEL);
    }
    for i in -5..=5 {
        let x = i as f32 * 24. + 10.;
        viaduct(x, -5.9, 0., [1.35, 10.4, 2.2], STONE * 0.82);
        viaduct(x, -1.23, 0., [4.8, 0.76, 2.5], STONE * 0.92);
        viaduct(x, -1.86, 0., [2.9, 0.52, 2.4], STONE * 0.86);
        // Catenary masts.
        viaduct(x, 2.6, 1.5, [0.16, 5., 0.16], STEEL);
        viaduct(x, 4.8, 0.7, [0.1, 0.1, 1.7], STEEL);
    }
    terrace(&mut city, &mut lights);
    // Cars waiting beside the terrace, one mesh with everything else.
    for (i, (x, z, turns)) in crate::model::boulevard::city::parked()
        .into_iter()
        .enumerate()
    {
        let colour = [
            [0.42, 0.43, 0.45],
            [0.09, 0.13, 0.20],
            [0.34, 0.07, 0.055],
            [0.55, 0.53, 0.48],
            [0.05, 0.055, 0.065],
        ][i % 5];
        let car = crate::model::boulevard::vehicle::build(colour, i % 3 == 0, false);
        city.append(&car, Vec3::new(x, -0.03, z), turns);
    }
    // The cabins are open shapes with visible insides.
    if let Some(mut finish) = materials.get_mut(&daylight) {
        finish.cull_mode = None;
    }
    commands.spawn(scenery(meshes, city, &daylight));
    commands.spawn(scenery(meshes, lights, &glow));
    spawn_train(commands, meshes, materials);
    commands.insert_resource(City { daylight, glow });
}

/// A planted roof terrace over the shops. Coordinates are local to it.
fn terrace(city: &mut Panels, lights: &mut Panels) {
    use crate::look::apply::{PALMS, TERRACE_HEIGHT};
    use crate::model::boulevard::shops::SHOP_BACK;

    let origin = Vec3::new(0., TERRACE_HEIGHT, 35.);
    let mut add = |x: f32, y: f32, z: f32, w: f32, h: f32, d: f32, colour: Vec3| {
        city.solid(origin + Vec3::new(x, y, z), Vec3::new(w, h, d), colour);
    };
    let mut lamp = |x: f32, y: f32, z: f32, w: f32, h: f32, d: f32| {
        lights.block(origin + Vec3::new(x, y, z), Vec3::new(w, h, d), LAMP);
    };
    // The block behind the shops, then the projecting deck over them.
    let back = SHOP_BACK - origin.z;
    add(
        0.,
        -1.7,
        (16. + back) * 0.5,
        64.,
        2.4,
        16. - back,
        STONE * 0.7,
    );
    add(0., -0.44, 0., 64.6, 0.24, 32.6, STONE);
    add(0., -0.44, -16.34, 64.7, 0.3, 0.1, STEEL);
    for side in [-1., 1.] {
        for i in 0..9 {
            // Shallow pilasters give the flank walls a rhythm of shadow.
            let z = back + 1. + i as f32 * 3.2;
            add(side * 32.08, -1.65, z, 0.24, 2.3, 0.5, STONE);
        }
    }
    // Porcelain slabs across the whole deck, with a paler path joining the
    // palms, the tower entrance and the timber lounges.
    let path = |x: f32, z: f32| {
        (z + 6.9).abs() < 1.1
            || (z - 4.).abs() < 1.1
            || (((x + 8.).abs() < 1.1 || (x - 7.).abs() < 1.1) && z.abs() < 6.)
    };
    for i in 0..46 {
        for j in 0..23 {
            let x = (i as f32 - 22.5) * 1.4;
            let z = (j as f32 - 11.) * 1.4;
            let tone = 0.88 + 0.24 * vary(i, j, 13);
            let slab = if path(x, z) {
                Vec3::new(0.50, 0.44, 0.36)
            } else {
                Vec3::new(0.27, 0.25, 0.235)
            };
            add(x, -0.305, z, 1.375, 0.03, 1.375, slab * tone);
        }
    }
    let leaf = |i: usize, seed: usize| {
        Vec3::new(0.085, 0.17, 0.065).lerp(Vec3::new(0.20, 0.27, 0.09), vary(i, 7, seed))
    };
    // Raised beds: recessed plinth, broad coping and grasses of several
    // heights. Kept low so the passing train stays in view.
    for (bed, (x, z, _, _)) in PALMS.into_iter().enumerate() {
        let z = z - origin.z;
        add(x, -0.18, z, 5.2, 0.26, 3.8, STEEL);
        for side in [-1., 1.] {
            add(x, 0.09, z + side * 1.83, 5.35, 0.31, 0.26, STONE * 1.35);
            add(x + side * 2.545, 0.09, z, 0.26, 0.31, 3.4, STONE * 1.35);
        }
        add(x, 0.05, z, 4.86, 0.24, 3.42, Vec3::new(0.10, 0.07, 0.045));
        for i in 0..64 {
            let (dx, dz) = (vary(i, 0, bed) - 0.5, vary(i, 1, bed) - 0.5);
            let h = 0.22 + 0.5 * vary(i, 2, bed).powi(2);
            let w = 0.22 + 0.2 * vary(i, 3, bed);
            add(
                x + dx * 4.5,
                0.17 + h * 0.5,
                z + dz * 3.1,
                w,
                h,
                w * 0.8,
                leaf(i, bed),
            );
        }
        lamp(x, -0.03, z - 1.93, 4.6, 0.03, 0.03);
    }
    for (spot, (x, z)) in [(-2., -1.5), (-16., -11.2), (15., -11.2)]
        .into_iter()
        .enumerate()
    {
        // A slatted canopy over a boarded deck and two facing benches. The
        // narrow amber strips sit just below the front and rear beams.
        for board in 0..22 {
            let dz = (board as f32 - 10.5) * 0.25;
            let tone = 0.78 + 0.4 * vary(board, spot, 19);
            add(x, -0.24, z + dz, 7.8, 0.13, 0.235, CEDAR * tone * 0.8);
        }
        for side in [-1., 1.] {
            let beam = z + side * 2.3;
            for dx in [-3.35, 3.35] {
                add(x + dx, 1.1, beam, 0.16, 2.6, 0.16, STEEL);
                add(x + dx, -0.12, beam, 0.34, 0.1, 0.34, STEEL);
            }
            add(x, 2.47, beam, 7.52, 0.23, 0.2, STEEL * 1.2);
            lamp(x, 2.335, beam, 6.4, 0.035, 0.09);
            let seat = x + side * 1.92;
            add(seat, 0.0, z, 0.48, 0.34, 2.85, STEEL * 0.7);
            for slat in 0..4 {
                let dx = (slat as f32 - 1.5) * 0.195;
                add(seat + dx, 0.24, z, 0.17, 0.07, 3.24, CEDAR * 1.25);
            }
            for cushion in [-1.05, 0., 1.05] {
                let felt = Vec3::new(0.46, 0.42, 0.36) * (0.9 + 0.1 * cushion);
                add(seat, 0.34, z + cushion, 0.72, 0.14, 1., felt);
                add(
                    seat + side * 0.33,
                    0.62,
                    z + cushion,
                    0.16,
                    0.46,
                    0.98,
                    felt,
                );
            }
            let bed = x + side * 3.45;
            add(bed, 0.13, z, 0.83, 0.53, 4.2, STEEL);
            for i in 0..18 {
                let dz = (i as f32 - 8.5) * 0.23;
                let h = 0.35 + 0.45 * vary(i, spot, 23);
                let dx = 0.2 * (vary(i, spot, 24) - 0.5);
                add(
                    bed + dx,
                    0.4 + h * 0.5,
                    z + dz,
                    0.5,
                    h,
                    0.25,
                    leaf(i, spot + 40),
                );
            }
        }
        for i in -9..=9 {
            let tone = 0.85 + 0.3 * vary(i as usize & 31, spot, 29);
            add(x + i as f32 * 0.40, 2.68, z, 0.1, 0.2, 5.55, CEDAR * tone);
        }
        add(x, 0.0, z, 0.4, 0.34, 1.4, STEEL);
        add(x, 0.21, z, 1.0, 0.07, 2.0, STONE * 1.4);
        lamp(x, 0.32, z + 0.4, 0.13, 0.15, 0.13);
    }
    // Clear balustrades: the edges and posts are drawn, the panes left open.
    let rail = Vec3::new(0.34, 0.44, 0.47);
    for side in [-1., 1.] {
        let z = side * 15.8;
        add(0., -0.22, z, 64., 0.20, 0.16, STEEL);
        add(0., 0.79, z, 64., 0.05, 0.08, rail);
        add(side * 32., 0.79, 0., 0.08, 0.05, 31.6, rail);
        for i in -16..=16 {
            add(i as f32 * 2., 0.30, z, 0.045, 1.0, 0.06, rail);
        }
        for i in -7..=7 {
            add(side * 32., 0.27, i as f32 * 2., 0.06, 1.05, 0.045, rail);
        }
    }
    let posts = [-30., -21., -12., -3., 6., 15., 24., 30.];
    for x in posts {
        add(x, 0.02, -15.45, 0.18, 0.66, 0.18, STEEL);
        lamp(x, 0.39, -15.45, 0.2, 0.09, 0.2);
    }
    for x in posts {
        let floor = origin + Vec3::new(x, -0.283, -14.6);
        lights.pool(floor, 2.1, 1.3, Vec3::new(0.34, 0.18, 0.07));
    }
    // Pools under the canopies and beside each palm.
    for (x, z, wide, deep) in [
        (-2., -1.5, 4.4, 3.4),
        (-16., -11.2, 4.4, 3.4),
        (15., -11.2, 4.4, 3.4),
    ]
    .into_iter()
    .chain(PALMS.map(|(x, z, _, _)| (x, z - origin.z - 2.3, 3.2, 1.2)))
    {
        // Just above the boards, which stand proud of the paving.
        let floor = origin + Vec3::new(x, -0.165, z);
        lights.pool(floor, wide, deep, Vec3::new(0.38, 0.20, 0.08));
    }
}

fn spawn_train(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) {
    let mut train = Panels::default();
    let shell = Vec3::new(0.30, 0.32, 0.35);
    train.solid(Vec3::Y * 0.32, Vec3::new(36., 0.64, 1.98), STEEL * 0.5);
    for car in [-12.4, 0., 12.4] {
        train.solid(Vec3::new(car, 1.55, 0.), Vec3::new(12., 2.36, 2.5), shell);
        train.solid(Vec3::new(car, 2.82, 0.), Vec3::new(10.8, 0.2, 2.28), STEEL);
        train.solid(
            Vec3::new(car + 2., 3., 0.),
            Vec3::new(2.6, 0.24, 1.5),
            STEEL,
        );
        let stripe = Vec3::new(0.62, 0.13, 0.075);
        train.solid(
            Vec3::new(car, 0.92, -1.26),
            Vec3::new(12., 0.13, 0.04),
            stripe,
        );
        for pane in 0..8 {
            let x = car + (pane as f32 - 3.5) * 1.42;
            let warm = [0.72, 0.92, 0.84][pane % 3];
            train.block(
                Vec3::new(x, 1.86, -1.26),
                Vec3::new(1.19, 0.98, 0.04),
                [warm, warm * 0.65, warm * 0.34, 1.],
            );
            // Seat backs and a few passengers against the light.
            for seat in 0..2 {
                let rider = 0.2 + 0.3 * vary(pane, seat, car as i32 as usize & 63);
                train.block(
                    Vec3::new(x - 0.28 + seat as f32 * 0.55, 1.37 + rider * 0.5, -1.285),
                    Vec3::new(0.25, rider, 0.012),
                    [0.10, 0.065, 0.05, 1.],
                );
            }
        }
    }
    for (x, colour) in [(-18., [1.4, 0.04, 0.02, 1.]), (18., [2.4, 2.1, 1.75, 1.])] {
        train.block(
            Vec3::new(x, 1.18, -1.29),
            Vec3::new(0.7, 0.28, 0.06),
            colour,
        );
    }
    let finish = materials.add(StandardMaterial {
        unlit: true,
        ..default()
    });
    commands.spawn((
        Train,
        scenery(meshes, train, &finish),
        Transform::from_xyz(-36., 11., 56.),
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
