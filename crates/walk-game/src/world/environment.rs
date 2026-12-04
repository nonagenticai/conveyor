//! The environment map the camera carries: the sky, wrapped as two cube images.
//!
//! The generation itself is pure and lives in `model::sky` (native-tested); this module only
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
use bevy::light::EnvironmentMapLight;
use bevy::prelude::*;
use bevy::render::render_resource::{
    Extent3d, TextureDimension, TextureFormat, TextureViewDescriptor, TextureViewDimension,
};

use crate::model::sky;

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
const INTENSITY: f32 = 360.0;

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
    let diffuse = images.add(cube_image(
        DIFFUSE_FACE,
        1,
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
/// room's exposure calibration.
pub fn build_from(
    specular_size: u32,
    specular_levels: u32,
    specular: Vec<u8>,
    diffuse_size: u32,
    diffuse: Vec<u8>,
    images: &mut Assets<Image>,
) -> EnvironmentMapLight {
    EnvironmentMapLight {
        diffuse_map: images.add(cube_image(diffuse_size, 1, diffuse)),
        specular_map: images.add(cube_image(specular_size, specular_levels, specular)),
        intensity: INTENSITY,
        ..default()
    }
}
