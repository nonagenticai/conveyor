//! The look's asset handles: the baked sky cube, the real PBR maps, the fonts, the palms and
//! the neon art. Loading is async; every consumer has a generated-art fallback, so a missing
//! file degrades the look rather than the game.
//!
//! The sky cube uses a custom [`AssetLoader`]: the bytes are already filtered and half-float
//! encoded, so the runtime only parses the header (`model::skycube`) and hands the two byte
//! ranges to `Image`s. `include_bytes!` was rejected: it would pull ~270 KB into the wasm
//! gzip budget that is served and cached separately as an asset.

use bevy::asset::io::Reader;
use bevy::asset::{AssetLoader, LoadContext, RenderAssetUsages};
use bevy::gltf::GltfAssetLabel;
use bevy::image::{
    ImageAddressMode, ImageFilterMode, ImageLoaderSettings, ImageSampler, ImageSamplerDescriptor,
};
use bevy::prelude::*;
use bevy::render::render_resource::TextureFormat;
use bevy::world_serialization::WorldAsset;

use crate::model::skycube;

/// One prefiltered environment: the specular mips and the diffuse cube, still in RGBA16F.
#[derive(Asset, TypePath, Clone)]
pub struct SkyCube {
    pub specular: Vec<u8>,
    pub diffuse: Vec<u8>,
    pub specular_size: u32,
    pub specular_levels: u32,
    pub diffuse_size: u32,
}

/// Parses the `.walkcube` container; the filtering happened offline.
#[derive(Default, TypePath)]
pub struct SkyCubeLoader;

impl AssetLoader for SkyCubeLoader {
    type Asset = SkyCube;
    type Settings = ();
    type Error = std::io::Error;

    async fn load(
        &self,
        reader: &mut dyn Reader,
        _settings: &(),
        _load_context: &mut LoadContext<'_>,
    ) -> Result<Self::Asset, Self::Error> {
        let mut bytes = Vec::new();
        reader.read_to_end(&mut bytes).await?;
        let layout = skycube::parse(&bytes)
            .map_err(|reason| std::io::Error::new(std::io::ErrorKind::InvalidData, reason))?;
        Ok(SkyCube {
            specular: bytes[layout.specular.0..layout.specular.1].to_vec(),
            diffuse: bytes[layout.diffuse.0..layout.diffuse.1].to_vec(),
            specular_size: layout.specular_size,
            specular_levels: layout.specular_levels,
            diffuse_size: layout.diffuse_size,
        })
    }

    fn extensions(&self) -> &[&str] {
        &["walkcube"]
    }
}

/// One real texture set: albedo (sRGB), tangent-space normal, packed metal-roughness.
pub struct TextureSet {
    pub albedo: Handle<Image>,
    pub normal: Handle<Image>,
    pub mr: Handle<Image>,
    /// Whether the material handles have already been pointed at these maps.
    pub applied: bool,
}

/// The three sets that replace the generated maps, plus the ones still to apply.
#[derive(Resource, Default)]
pub struct LookTextures {
    pub floor: Option<TextureSet>,
    pub plaster: Option<TextureSet>,
    pub wood: Option<TextureSet>,
    /// How many maps have been swapped into materials (published by the look surface).
    pub applied: usize,
}

/// The three faces: body copy, condensed labels/HUD, the display wordmark.
#[derive(Resource)]
pub struct LookFonts {
    pub body: Handle<Font>,
    pub condensed: Handle<Font>,
    pub display: Handle<Font>,
}

/// The palm scene shared by the exterior instances.
#[derive(Resource)]
pub struct LookModels {
    pub palm: Handle<WorldAsset>,
}

/// The sky bake and whether it replaced the generated one.
#[derive(Resource)]
pub struct LookSky {
    pub cube: Handle<SkyCube>,
    pub adopted: bool,
}

/// The neon wordmark and the sunset plate the scene dressing adopts.
#[derive(Resource, Default)]
pub struct LookArt {
    pub wordmark: Handle<Image>,
    pub backdrop: Handle<Image>,
}

/// A sampler for tiling surface maps: repeat, trilinear, anisotropic.
fn surface_sampler() -> ImageSampler {
    ImageSampler::Descriptor(ImageSamplerDescriptor {
        label: Some("look surface".into()),
        address_mode_u: ImageAddressMode::Repeat,
        address_mode_v: ImageAddressMode::Repeat,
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

fn surface_map(asset_server: &AssetServer, path: String, srgb: bool) -> Handle<Image> {
    asset_server
        .load_builder()
        .with_settings(move |settings: &mut ImageLoaderSettings| {
            settings.is_srgb = srgb;
            settings.texture_format = Some(if srgb {
                TextureFormat::Rgba8UnormSrgb
            } else {
                TextureFormat::Rgba8Unorm
            });
            settings.sampler = surface_sampler();
            settings.asset_usage = RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD;
        })
        .load::<Image>(path)
}

fn texture_set(asset_server: &AssetServer, prefix: &str) -> TextureSet {
    TextureSet {
        albedo: surface_map(
            asset_server,
            format!("look/textures/{prefix}_albedo.jpg"),
            true,
        ),
        normal: surface_map(
            asset_server,
            format!("look/textures/{prefix}_normal.jpg"),
            false,
        ),
        mr: surface_map(
            asset_server,
            format!("look/textures/{prefix}_mr.jpg"),
            false,
        ),
        applied: false,
    }
}

/// Loads every handle once; the systems in `apply` adopt each as it lands.
pub fn load(
    asset_server: Res<AssetServer>,
    mut commands: Commands,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    commands.insert_resource(LookTextures {
        floor: Some(texture_set(&asset_server, "terrazzo")),
        plaster: Some(texture_set(&asset_server, "plaster")),
        wood: Some(texture_set(&asset_server, "wood")),
        applied: 0,
    });
    commands.insert_resource(LookFonts {
        body: asset_server.load("look/fonts/Barlow-Regular.ttf"),
        condensed: asset_server.load("look/fonts/BarlowCondensed-SemiBold.ttf"),
        display: asset_server.load("look/fonts/DMSerifDisplay-Regular.ttf"),
    });
    let palm = asset_server.load(GltfAssetLabel::Scene(0).from_asset("look/models/palm.glb"));
    super::apply::spawn_palms(&mut commands, &mut materials, &palm);
    commands.insert_resource(LookModels { palm });
    commands.insert_resource(LookSky {
        cube: asset_server.load("look/sky/sky.walkcube"),
        adopted: false,
    });
    commands.insert_resource(LookArt {
        wordmark: asset_server.load("look/ui/wordmark.jpg"),
        backdrop: asset_server.load("look/backdrop/skyline.jpg"),
    });
}
