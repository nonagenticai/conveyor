//! The material library: every surface the game paints, built from the procedural art.
//!
//! Textures are generated once at boot (`model::art`) and uploaded as mipmapped images; the
//! materials are the cinematic direction — a polished terrazzo floor, woven zone carpets,
//! timber, brushed metal, painted plaster and a glass curtain wall — with the emissive surfaces
//! (screens, ceiling coves) that bloom makes read as light.
//!
//! `Art::textured` counts the materials that carry a base-colour texture; the state surface
//! publishes it, so the browser spec proves the look is textured rather than trusting prose.

mod signs;
use std::collections::HashMap;

use bevy::asset::RenderAssetUsages;
use bevy::image::{ImageAddressMode, ImageFilterMode, ImageSampler, ImageSamplerDescriptor};
use bevy::math::Affine2;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

use crate::model::art;
use crate::model::building::{Building, hex_to_srgb};

/// The generated material set for one boot.
#[derive(Resource)]
pub struct Art {
    pub(super) signs: HashMap<u32, signs::FloorSigns>,
    pub(super) skyline: [Handle<StandardMaterial>; 3],
    pub(super) cabin_directory: Handle<StandardMaterial>,
    pub(super) notebooks: HashMap<String, Handle<StandardMaterial>>,
    pub(super) boards: HashMap<String, Handle<StandardMaterial>>,
    pub(super) zone_headers: HashMap<String, Handle<StandardMaterial>>,
    /// Three silkscreen landscapes shared by the wall lightboxes.
    pub prints: [Handle<StandardMaterial>; 3],
    /// Walnut acoustic fins on graphite felt.
    pub fins: Handle<StandardMaterial>,
    pub(super) garden: Handle<StandardMaterial>,
    /// Soft contact under stationary furniture.
    pub contact: Handle<StandardMaterial>,
    /// The polished aisle floor.
    pub floor: Handle<StandardMaterial>,
    /// Painted plaster walls.
    pub wall: Handle<StandardMaterial>,
    /// The structural columns' concrete.
    pub concrete: Handle<StandardMaterial>,
    /// The ceiling plane.
    pub ceiling: Handle<StandardMaterial>,
    /// The skirting board along the walls.
    pub baseboard: Handle<StandardMaterial>,
    /// The panelled band above the skirting.
    pub wainscot: Handle<StandardMaterial>,
    /// One carpet per zone, tinted by the zone's base colour.
    pub carpets: HashMap<String, Handle<StandardMaterial>>,
    /// Timber: desk tops, board frames, council tables.
    pub wood: Handle<StandardMaterial>,
    /// Darker timber and shelving.
    pub wood_dark: Handle<StandardMaterial>,
    /// Brushed steel: legs, rails, lift doors.
    pub metal: Handle<StandardMaterial>,
    /// Dark metal: racks, monitor bodies.
    pub dark_metal: Handle<StandardMaterial>,
    /// Upholstery: chairs.
    pub fabric: Handle<StandardMaterial>,
    /// Figure clothing, cycled by station like the mock's agent tints.
    pub tints: Vec<Handle<StandardMaterial>>,
    /// The curtain wall's glazing.
    pub glass: Handle<StandardMaterial>,
    /// Window mullions and frames.
    pub mullion: Handle<StandardMaterial>,
    /// Emissive monitor glass.
    pub screen: Handle<StandardMaterial>,
    /// Emissive ceiling light coves.
    pub cove: Handle<StandardMaterial>,
    /// The far city backdrop (unlit).
    pub city: Handle<StandardMaterial>,
    pub(crate) windows: Handle<StandardMaterial>,
    pub(crate) facade: Handle<StandardMaterial>,
    /// The ground far below the building (unlit).
    pub ground: Handle<StandardMaterial>,
    /// Plant foliage.
    pub plant: Handle<StandardMaterial>,
    /// Pots, mugs, cups.
    pub ceramic: Handle<StandardMaterial>,
    /// Paper: sheets, notes, labels.
    pub paper: Handle<StandardMaterial>,
    /// Skin tones for the figures.
    pub skin: Vec<Handle<StandardMaterial>>,
    /// Hair.
    pub hair: Handle<StandardMaterial>,
    /// Trousers and shoes.
    pub trousers: Handle<StandardMaterial>,
    /// The andon cord's red.
    pub accent_red: Handle<StandardMaterial>,
    /// Emissive rack LEDs.
    pub led_green: Handle<StandardMaterial>,
    /// Emissive rack LEDs.
    pub led_amber: Handle<StandardMaterial>,
    /// The look surface's textured-material count.
    pub textured: usize,
    /// Materials carrying a normal map (LOOK-2's P3).
    pub normal_mapped: usize,
    /// The generated image count (the look surface's second number).
    pub images: usize,
}

const AGENT_TINTS: [&str; 6] = [
    "#659887", "#cc9d70", "#9699be", "#729daf", "#c58879", "#b6a36c",
];

fn sampler(repeat: bool) -> ImageSampler {
    ImageSampler::Descriptor(ImageSamplerDescriptor {
        label: None,
        address_mode_u: if repeat {
            ImageAddressMode::Repeat
        } else {
            ImageAddressMode::ClampToEdge
        },
        address_mode_v: if repeat {
            ImageAddressMode::Repeat
        } else {
            ImageAddressMode::ClampToEdge
        },
        address_mode_w: ImageAddressMode::ClampToEdge,
        mag_filter: ImageFilterMode::Linear,
        min_filter: ImageFilterMode::Linear,
        mipmap_filter: ImageFilterMode::Linear,
        lod_min_clamp: 0.0,
        lod_max_clamp: 32.0,
        compare: None,
        anisotropy_clamp: 8,
        border_color: None,
    })
}

pub(crate) fn image(size: u32, height: u32, data: Vec<u8>, srgb: bool, repeat: bool) -> Image {
    let format = if srgb {
        TextureFormat::Rgba8UnormSrgb
    } else {
        TextureFormat::Rgba8Unorm
    };
    let (data, levels) = art::mip_chain(data, size, height);
    let mut image = Image::new_uninit(
        Extent3d {
            width: size,
            height,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        format,
        RenderAssetUsages::RENDER_WORLD,
    );
    image.texture_descriptor.mip_level_count = levels;
    image.data = Some(data);
    image.sampler = sampler(repeat);
    image
}

/// The colour a zone's base hex becomes once the (grey) carpet texture multiplies it: the
/// texture averages below white, so the tint is brightened to keep the mock's palette reading.
fn carpet_tint(hex: &str) -> Color {
    let [r, g, b] = hex_to_srgb(hex).unwrap_or([0.7, 0.7, 0.7]);
    Color::srgb(
        (r * 1.22).min(1.0),
        (g * 1.22).min(1.0),
        (b * 1.22).min(1.0),
    )
}

/// A small series of architectural prints. The sun, contour bands and offset
/// horizons change between panels, but they share the building's accent colours.
fn landscape(index: usize) -> Image {
    let (sky, sun, ridge, valley, ink) = match index {
        0 => (
            [245, 196, 146],
            [247, 66, 75],
            [209, 99, 86],
            [98, 53, 89],
            [31, 26, 60],
        ),
        1 => (
            [119, 204, 194],
            [255, 240, 181],
            [54, 154, 165],
            [35, 83, 115],
            [18, 38, 64],
        ),
        _ => (
            [76, 58, 121],
            [253, 183, 117],
            [189, 79, 132],
            [111, 53, 112],
            [29, 22, 57],
        ),
    };
    let mut data = Vec::with_capacity(384 * 192 * 4);
    let offset = index as f32 * 2.3;
    let centre = [0.28, 0.68, 0.48][index];
    for y in 0..192 {
        for x in 0..384 {
            let u = x as f32 / 384.;
            let v = y as f32 / 192.;
            let far = 0.5 + 0.11 * (10. * u + offset).sin() + 0.04 * (31. * u).cos();
            let mid = 0.62 + 0.12 * (7. * u - offset).cos();
            let near = 0.78 + 0.13 * (8. * u + offset).sin();
            let rgb = if !(6..378).contains(&x) || !(6..186).contains(&y) {
                [249, 229, 198]
            } else if v > near {
                if ((v - near) * 22.).fract() < 0.08 {
                    valley
                } else {
                    ink
                }
            } else if v > mid {
                valley
            } else if v > far {
                ridge
            } else if (2. * (u - centre)).powi(2) + (v - 0.39).powi(2) < 0.061 {
                sun
            } else {
                sky
            };
            data.extend_from_slice(&rgb);
            data.push(255);
        }
    }
    image(384, 192, data, true, false)
}

/// One tile covers eight vertical walnut fins. Baking the reveal and bevels
/// into a mipmapped texture avoids hundreds of narrow, shimmering meshes.
fn acoustic_tile() -> Image {
    let mut tile = Vec::with_capacity(128 * 128 * 4);
    for y in 0..128 {
        for x in 0..128 {
            let fibre = art::noise(x as f32 * 0.125, y as f32 * 0.015625, 16, 97);
            let gain = match x % 16 {
                0..=3 => 0.19,
                4 => 1.26,
                14 => 0.72,
                15 => 0.38,
                _ => 0.84 + fibre * 0.26,
            };
            tile.extend_from_slice(&[
                (201. * gain) as u8,
                (148. * gain) as u8,
                (103. * gain) as u8,
                255,
            ]);
        }
    }
    image(128, 128, tile, true, true)
}

/// Rounded footprint with a diffuse edge, shared by every desk.
fn furniture_contact() -> Image {
    let mut tile = Vec::with_capacity(64 * 64 * 4);
    for y in 0..64 {
        for x in 0..64 {
            let d = (Vec2::new(x as f32, y as f32) - Vec2::splat(31.5)).abs();
            let edge = (d - Vec2::new(13., 10.)).max(Vec2::ZERO).length() / 18.;
            let fade = (1. - edge * edge).max(0.);
            tile.extend_from_slice(&[9, 10, 19, (110. * fade * fade) as u8]);
        }
    }
    image(64, 64, tile, true, false)
}

/// Layer rosettes from the dark understory to the pale tips. Draw colour and
/// tangent-space relief together so each folded leaf catches the room lights
/// without an alpha-tested mesh or a shadow draw for every frond.
fn vertical_garden(images: &mut Assets<Image>) -> StandardMaterial {
    const W: i32 = 512;
    const H: i32 = 256;
    let mut leaves = [12, 32, 29, 255].repeat((W * H) as usize);
    let mut normals = [128, 128, 255, 255].repeat((W * H) as usize);
    let mut seed = 49u32;
    let mut random = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (seed >> 8) as f32 / 16777216.
    };
    for cluster in 0..540 {
        let x = random() * W as f32;
        let y = random() * H as f32;
        let hue = art::noise(x / 88., y / 75., 16, 86);
        let tint = Vec3::new(32., 103., 89.).lerp(Vec3::new(160., 188., 78.), hue);
        let size = 8. + 13. * random();
        let phase = random() * std::f32::consts::TAU;
        for i in 0..8 {
            let (sin, cos) = (phase + i as f32 * 2.4).sin_cos();
            let length = size * (1. - i as f32 * 0.065);
            let light = (0.34 + cluster as f32 / 920.) * (0.7 + random() * 0.5);
            // Stamp each pointed leaf along its vein, oversampling to
            // keep the edges continuous on diagonals.
            for step in 0..(length * 2.) as i32 {
                let t = step as f32 / (2. * length);
                let width = length * t * (1. - t);
                let radius = (width * 2.) as i32;
                for j in -radius..=radius {
                    let across = j as f32 * 0.5;
                    let u = (x + cos * t * length - sin * across).floor() as i32;
                    let v = (y + sin * t * length + cos * across).floor() as i32;
                    if !(0..W).contains(&u) || !(0..H).contains(&v) {
                        continue;
                    }
                    let offset = ((v * W + u) * 4) as usize;
                    let fold = across / width.max(0.5);
                    let vein = if j.abs() <= 1 { 0.22 } else { 0. };
                    let rgb = tint * light * (0.55 + t * 0.52 + fold * 0.2 + vein);
                    leaves[offset..offset + 3].copy_from_slice(&rgb.to_array().map(|c| c as u8));
                    let normal = Vec3::new(-sin * fold, -cos * fold, 1.65).normalize();
                    normals[offset..offset + 3]
                        .copy_from_slice(&normal.to_array().map(|n| (127.5 + n * 127.5) as u8));
                }
            }
        }
    }
    let texture = images.add(image(W as u32, H as u32, leaves, true, false));
    StandardMaterial {
        base_color_texture: Some(texture.clone()),
        normal_map_texture: Some(images.add(image(W as u32, H as u32, normals, false, false))),
        emissive_texture: Some(texture),
        emissive: LinearRgba::rgb(0.12, 0.16, 0.1),
        perceptual_roughness: 0.66,
        ..default()
    }
}

impl Art {
    /// Builds every material once, from the building's own zone palette.
    pub fn build(
        building: &Building,
        materials: &mut Assets<StandardMaterial>,
        images: &mut Assets<Image>,
    ) -> Self {
        let size = art::TEX;
        // Every map is generated at boot from the same noise fields, so a surface's albedo and
        // its relief describe the same material and the wasm carries none of it.
        let floor_tex = images.add(image(size, size, art::stone_slabs(size), true, true));
        let floor_rough = images.add(image(
            size,
            size,
            art::roughness_map(size, 0.14, 0.34, 3),
            false,
            true,
        ));
        let floor_normal = images.add(image(
            size,
            size,
            art::normal_map(size, art::stone_height, 7.0),
            false,
            true,
        ));
        let carpet_tex = images.add(image(size, size, art::carpet(size), true, true));
        let carpet_rough = images.add(image(
            size,
            size,
            art::roughness_map(size, 0.97, 0.10, 23),
            false,
            true,
        ));
        let carpet_normal = images.add(image(
            size,
            size,
            art::normal_map(size, art::carpet_height, 2.4),
            false,
            true,
        ));
        let wood_tex = images.add(image(size, size, art::wood(size), true, true));
        let wood_rough = images.add(image(
            size,
            size,
            art::roughness_map(size, 0.42, 0.30, 33),
            false,
            true,
        ));
        let wood_normal = images.add(image(
            size,
            size,
            art::normal_map(size, art::wood_height, 3.0),
            false,
            true,
        ));
        let brushed_tex = images.add(image(size, size, art::brushed(size), true, true));
        let brushed_rough = images.add(image(
            size,
            size,
            art::roughness_map(size, 0.30, 0.26, 43),
            false,
            true,
        ));
        let brushed_normal = images.add(image(
            size,
            size,
            art::normal_map(size, art::brushed_height, 1.6),
            false,
            true,
        ));
        let plaster_tex = images.add(image(size, size, art::plaster(size), true, true));
        let plaster_rough = images.add(image(
            size,
            size,
            art::roughness_map(size, 0.86, 0.14, 53),
            false,
            true,
        ));
        let plaster_normal = images.add(image(
            size,
            size,
            art::normal_map(size, art::plaster_height, 2.2),
            false,
            true,
        ));
        let city_tex = images.add(image(
            art::BACKDROP_W,
            art::BACKDROP_H,
            art::backdrop(art::BACKDROP_W, art::BACKDROP_H),
            true,
            false,
        ));
        let prints: [Handle<StandardMaterial>; 3] = std::array::from_fn(|index| {
            let print = images.add(landscape(index));
            materials.add(StandardMaterial {
                base_color_texture: Some(print.clone()),
                emissive_texture: Some(print),
                emissive: LinearRgba::rgb(0.65, 0.65, 0.65),
                perceptual_roughness: 0.82,
                ..default()
            })
        });
        let contact = materials.add(StandardMaterial {
            base_color_texture: Some(images.add(furniture_contact())),
            alpha_mode: AlphaMode::Blend,
            unlit: true,
            ..default()
        });
        let tile = images.add(acoustic_tile());
        let fins = materials.add(StandardMaterial {
            base_color_texture: Some(tile.clone()),
            emissive_texture: Some(tile),
            emissive: LinearRgba::rgb(0.23, 0.18, 0.15),
            uv_transform: Affine2::from_scale(Vec2::new(5., 1.)),
            perceptual_roughness: 0.78,
            ..default()
        });
        let signs: HashMap<_, _> = building
            .levels
            .iter()
            .map(|floor| {
                (
                    floor.index,
                    signs::FloorSigns::build(building, floor, images, materials),
                )
            })
            .collect();
        let zone_headers: HashMap<_, _> = building
            .zones
            .iter()
            .map(|zone| {
                (
                    zone.id.clone(),
                    signs::zone(&zone.label, &zone.colour, images, materials),
                )
            })
            .collect();
        let notebooks: HashMap<_, _> = building
            .rooms
            .iter()
            .filter(|room| room.kind == "desk")
            .map(|room| {
                (
                    room.id.clone(),
                    signs::notebook(room, building, images, materials),
                )
            })
            .collect();
        let boards: HashMap<_, _> = building
            .rooms
            .iter()
            .filter(|room| room.kind == "board")
            .map(|room| {
                (
                    room.id.clone(),
                    signs::brief(room, building, images, materials),
                )
            })
            .collect();
        let skyline: [Handle<StandardMaterial>; 3] =
            std::array::from_fn(|i| signs::skyline(i, images, materials));
        let cabin_directory = signs::cabin_directory(building, images, materials);
        let signs_count = notebooks.len()
            + boards.len()
            + skyline.len()
            + 1
            + zone_headers.len()
            + signs
                .values()
                .map(signs::FloorSigns::image_count)
                .sum::<usize>();
        let garden = materials.add(vertical_garden(images));
        let image_count = 21 + prints.len() + signs_count;

        // A warm, honed stone: the texture carries the slabs and the joints, so the tint is the
        // stone's own colour at mostly full strength rather than a grey multiplied down.
        let floor = materials.add(StandardMaterial {
            base_color: Color::srgb(0.80, 0.75, 0.68),
            base_color_texture: Some(floor_tex),
            metallic_roughness_texture: Some(floor_rough),
            normal_map_texture: Some(floor_normal),
            perceptual_roughness: 1.0,
            metallic: 0.05,
            reflectance: 0.55,
            uv_transform: Affine2::from_scale(Vec2::new(6.0, 4.0)),
            ..default()
        });
        let wall = materials.add(StandardMaterial {
            // Indirect bounce from the cove lighting over the plaster.
            emissive: LinearRgba::rgb(0.085, 0.088, 0.10),
            base_color: Color::srgb(0.88, 0.86, 0.82),
            base_color_texture: Some(plaster_tex.clone()),
            metallic_roughness_texture: Some(plaster_rough.clone()),
            normal_map_texture: Some(plaster_normal.clone()),
            perceptual_roughness: 1.0,
            uv_transform: Affine2::from_scale(Vec2::new(8.0, 1.5)),
            ..default()
        });
        let concrete = materials.add(StandardMaterial {
            base_color: Color::srgb(0.58, 0.57, 0.55),
            base_color_texture: Some(plaster_tex.clone()),
            metallic_roughness_texture: Some(plaster_rough.clone()),
            normal_map_texture: Some(plaster_normal.clone()),
            perceptual_roughness: 0.85,
            uv_transform: Affine2::from_scale(Vec2::new(2.0, 3.0)),
            ..default()
        });
        let ceiling = materials.add(StandardMaterial {
            emissive: LinearRgba::rgb(0.046, 0.051, 0.062),
            base_color: Color::srgb(0.90, 0.89, 0.87),
            base_color_texture: Some(plaster_tex),
            metallic_roughness_texture: Some(plaster_rough),
            perceptual_roughness: 0.95,
            uv_transform: Affine2::from_scale(Vec2::new(4.0, 3.0)),
            ..default()
        });
        let baseboard = materials.add(StandardMaterial {
            base_color: Color::srgb(0.20, 0.21, 0.22),
            perceptual_roughness: 0.55,
            metallic: 0.2,
            ..default()
        });
        let wainscot = materials.add(StandardMaterial {
            base_color: Color::srgb(0.40, 0.33, 0.26),
            base_color_texture: Some(wood_tex.clone()),
            metallic_roughness_texture: Some(wood_rough.clone()),
            normal_map_texture: Some(wood_normal.clone()),
            perceptual_roughness: 0.9,
            uv_transform: Affine2::from_scale(Vec2::new(3.0, 1.0)),
            ..default()
        });
        let wood = materials.add(StandardMaterial {
            base_color: Color::srgb(0.86, 0.66, 0.45),
            base_color_texture: Some(wood_tex.clone()),
            metallic_roughness_texture: Some(wood_rough.clone()),
            normal_map_texture: Some(wood_normal.clone()),
            perceptual_roughness: 1.0,
            reflectance: 0.45,
            uv_transform: Affine2::from_scale(Vec2::new(1.5, 1.0)),
            ..default()
        });
        let wood_dark = materials.add(StandardMaterial {
            base_color: Color::srgb(0.38, 0.30, 0.24),
            base_color_texture: Some(wood_tex),
            metallic_roughness_texture: Some(wood_rough),
            normal_map_texture: Some(wood_normal),
            perceptual_roughness: 1.0,
            uv_transform: Affine2::from_scale(Vec2::new(1.5, 1.0)),
            ..default()
        });
        let metal = materials.add(StandardMaterial {
            base_color: Color::srgb(0.78, 0.80, 0.82),
            base_color_texture: Some(brushed_tex.clone()),
            metallic_roughness_texture: Some(brushed_rough.clone()),
            normal_map_texture: Some(brushed_normal.clone()),
            metallic: 1.0,
            perceptual_roughness: 1.0,
            uv_transform: Affine2::from_scale(Vec2::new(1.0, 3.0)),
            ..default()
        });
        let dark_metal = materials.add(StandardMaterial {
            base_color: Color::srgb(0.24, 0.27, 0.30),
            base_color_texture: Some(brushed_tex),
            metallic_roughness_texture: Some(brushed_rough),
            normal_map_texture: Some(brushed_normal),
            metallic: 0.9,
            perceptual_roughness: 0.85,
            uv_transform: Affine2::from_scale(Vec2::new(1.0, 3.0)),
            ..default()
        });
        let fabric = materials.add(StandardMaterial {
            base_color: Color::srgb(0.30, 0.33, 0.37),
            base_color_texture: Some(carpet_tex.clone()),
            metallic_roughness_texture: Some(carpet_rough.clone()),
            normal_map_texture: Some(carpet_normal.clone()),
            perceptual_roughness: 1.0,
            uv_transform: Affine2::from_scale(Vec2::new(2.0, 2.0)),
            ..default()
        });
        let glass = materials.add(StandardMaterial {
            // The curtain wall must not mirror the bright interior over the exterior: the
            // LOOK-3 browser pass measured the sunset washed to white at reflectance 0.75.
            base_color: Color::srgba(0.70, 0.78, 0.84, 0.10),
            metallic: 0.0,
            perceptual_roughness: 0.08,
            reflectance: 0.28,
            alpha_mode: AlphaMode::Blend,
            double_sided: true,
            cull_mode: None,
            ..default()
        });
        let mullion = materials.add(StandardMaterial {
            base_color: Color::srgb(0.10, 0.11, 0.12),
            metallic: 0.85,
            perceptual_roughness: 0.38,
            ..default()
        });
        let screen = materials.add(StandardMaterial {
            base_color: Color::srgb(0.02, 0.03, 0.05),
            emissive: LinearRgba::rgb(0.16, 0.52, 0.95),
            perceptual_roughness: 0.08,
            ..default()
        });
        let cove = materials.add(StandardMaterial {
            base_color: Color::srgb(1.0, 0.96, 0.88),
            emissive: LinearRgba::rgb(2.7, 2.32, 1.95),
            ..default()
        });
        let city = materials.add(StandardMaterial {
            base_color: Color::WHITE,
            base_color_texture: Some(city_tex),
            unlit: true,
            ..default()
        });
        let windows = materials.add(StandardMaterial {
            base_color_texture: Some(images.add(image(
                128,
                256,
                art::office_windows(),
                true,
                false,
            ))),
            base_color: Color::BLACK,
            alpha_mode: AlphaMode::Add,
            unlit: true,
            ..default()
        });
        let facade = materials.add(StandardMaterial {
            base_color_texture: Some(images.add(image(128, 256, art::facade(), true, false))),
            unlit: true,
            ..default()
        });
        let ground = materials.add(StandardMaterial {
            base_color: Color::srgb(0.045, 0.05, 0.06),
            unlit: true,
            ..default()
        });
        let plant = materials.add(StandardMaterial {
            base_color: Color::srgb(0.26, 0.57, 0.32),
            perceptual_roughness: 0.72,
            ..default()
        });
        let ceramic = materials.add(StandardMaterial {
            base_color: Color::srgb(0.82, 0.79, 0.72),
            perceptual_roughness: 0.3,
            ..default()
        });
        let paper = materials.add(StandardMaterial {
            base_color: Color::srgb(0.92, 0.88, 0.78),
            perceptual_roughness: 0.9,
            ..default()
        });
        let skin: Vec<Handle<StandardMaterial>> = ["#e6c2a2", "#b9825a", "#7a5238"]
            .iter()
            .map(|hex| {
                let [r, g, b] = hex_to_srgb(hex).unwrap_or([0.8, 0.7, 0.6]);
                materials.add(StandardMaterial {
                    base_color: Color::srgb(r, g, b),
                    perceptual_roughness: 0.62,
                    ..default()
                })
            })
            .collect();
        let hair = materials.add(StandardMaterial {
            base_color: Color::srgb(0.10, 0.08, 0.06),
            perceptual_roughness: 0.75,
            ..default()
        });
        let trousers = materials.add(StandardMaterial {
            base_color: Color::srgb(0.13, 0.15, 0.18),
            base_color_texture: Some(carpet_tex.clone()),
            normal_map_texture: Some(carpet_normal.clone()),
            perceptual_roughness: 0.9,
            uv_transform: Affine2::from_scale(Vec2::new(2.0, 2.0)),
            ..default()
        });
        let accent_red = materials.add(StandardMaterial {
            base_color: Color::srgb(0.72, 0.13, 0.10),
            emissive: LinearRgba::rgb(0.35, 0.02, 0.01),
            perceptual_roughness: 0.5,
            ..default()
        });
        let led_green = materials.add(StandardMaterial {
            base_color: Color::srgb(0.2, 0.9, 0.35),
            emissive: LinearRgba::rgb(0.3, 2.4, 0.6),
            ..default()
        });
        let led_amber = materials.add(StandardMaterial {
            base_color: Color::srgb(0.95, 0.6, 0.15),
            emissive: LinearRgba::rgb(2.2, 1.0, 0.15),
            ..default()
        });

        let mut carpets = HashMap::new();
        for zone in &building.zones {
            let handle = materials.add(StandardMaterial {
                base_color: carpet_tint(&zone.base),
                base_color_texture: Some(carpet_tex.clone()),
                metallic_roughness_texture: Some(carpet_rough.clone()),
                normal_map_texture: Some(carpet_normal.clone()),
                perceptual_roughness: 1.0,
                uv_transform: Affine2::from_scale(Vec2::new(2.0, 1.0)),
                ..default()
            });
            carpets.insert(zone.id.clone(), handle);
        }

        let tints: Vec<Handle<StandardMaterial>> = AGENT_TINTS
            .iter()
            .map(|hex| {
                let [r, g, b] = hex_to_srgb(hex).unwrap_or([0.5, 0.5, 0.5]);
                materials.add(StandardMaterial {
                    base_color: Color::srgb(r, g, b),
                    base_color_texture: Some(carpet_tex.clone()),
                    normal_map_texture: Some(carpet_normal.clone()),
                    perceptual_roughness: 0.9,
                    uv_transform: Affine2::from_scale(Vec2::new(2.0, 2.0)),
                    ..default()
                })
            })
            .collect();

        let textured = [
            &floor,
            &wall,
            &ceiling,
            &wood,
            &wood_dark,
            &metal,
            &dark_metal,
            &fabric,
            &city,
            &facade,
            &windows,
            &garden,
            &contact,
            &fins,
        ]
        .len()
            + signs_count
            + prints.len()
            + carpets.len()
            + tints.len();

        // The surfaces whose relief the lights actually show: the city plate is a flat backdrop
        // and the painted ceiling and the glass carry no normal map.
        let normal_mapped = [
            &floor,
            &wall,
            &concrete,
            &wainscot,
            &wood,
            &wood_dark,
            &metal,
            &dark_metal,
            &fabric,
            &garden,
            &trousers,
        ]
        .len()
            + carpets.len()
            + tints.len();

        Self {
            signs,
            zone_headers,
            boards,
            notebooks,
            skyline,
            cabin_directory,
            prints,
            garden,
            contact,
            fins,
            floor,
            wall,
            concrete,
            ceiling,
            baseboard,
            wainscot,
            carpets,
            wood,
            wood_dark,
            metal,
            dark_metal,
            fabric,
            tints,
            glass,
            mullion,
            screen,
            cove,
            city,
            facade,
            windows,
            ground,
            plant,
            ceramic,
            paper,
            skin,
            hair,
            trousers,
            accent_red,
            led_green,
            led_amber,
            textured,
            normal_mapped,
            images: image_count,
        }
    }
}
