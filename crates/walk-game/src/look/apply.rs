//! Adopting the downloaded look assets into the running game.
//!
//! Everything here is progressive: the generated art and the analytic sky are live from the
//! first frame, and each real asset replaces its placeholder when the fetch lands. The one
//! exception is the floor's first frames — a generated surface that is already on screen — so
//! a slow network degrades the look rather than delaying the game (the 60 s Slow-4G row).

use bevy::math::Affine2;
use bevy::prelude::*;
use bevy::text::FontSource;
use bevy::world_serialization::WorldAssetRoot;

use crate::building::materials::Art;
use crate::model::art::mip_chain;
use crate::world::FloorRoot;
use crate::world::LookStats;
use crate::world::environment;

use super::assets::{LookArt, LookFonts, LookModels, LookSky, LookTextures, SkyCube};

/// Marks a `TextFont` that wants the display serif (the wordmark and screen titles).
#[derive(Component)]
pub struct DisplayFont;

/// Marks a `TextFont` that wants the condensed grotesque (HUD labels and buttons).
#[derive(Component)]
pub struct CondensedFont;

/// Marks a palm scene root so its glTF materials can be re-dressed as sunset silhouettes.
#[derive(Component)]
pub(crate) struct PalmMarker(Handle<StandardMaterial>);

/// A palm whose scene has already been re-dressed.
#[derive(Component)]
pub(crate) struct PalmsDressed;

/// A fixed terrace beyond the curtain wall. The near crowns frame the view while the far
/// crowns sit in the haze, so both layers move against the skyline at different rates.
pub(crate) const TERRACE_HEIGHT: f32 = 2.8;
// World x, depth, scale and rotation about the trunk.
pub(crate) const PALMS: [(f32, f32, f32, f32); 7] = [
    (-22.0, 27.0, 7.5, 0.3),
    (-20.0, 48.0, 8.3, 1.8),
    (-14.0, 31.0, 7.0, 0.9),
    (3.0, 46.0, 8.7, 2.4),
    (8.0, 25.0, 8.0, 0.6),
    (13.0, 36.0, 7.2, 1.5),
    (27.0, 31.0, 7.7, 2.8),
];

/// The back wall's inner face: the wordmark and the neon strips hang here, in the default
/// camera's view.
const BACK_WALL_Z: f32 = -8.30;

/// Replaces the analytic environment with the baked HDRI once its bytes are in memory.
pub fn adopt_sky(
    mut commands: Commands,
    sky: Option<ResMut<LookSky>>,
    cubes: Res<Assets<SkyCube>>,
    mut images: ResMut<Assets<Image>>,
    camera: Query<Entity, With<Camera3d>>,
    mut look: ResMut<LookStats>,
) {
    let Some(mut sky) = sky else {
        return;
    };
    if sky.adopted {
        return;
    }
    let Some(cube) = cubes.get(&sky.cube) else {
        return;
    };
    let Some(camera) = camera.iter().next() else {
        return;
    };
    let environment = environment::build_from(
        cube.specular_size,
        cube.specular_levels,
        cube.specular.clone(),
        cube.diffuse_size,
        cube.diffuse.clone(),
        &mut images,
    );
    commands.entity(camera).insert(environment);
    sky.adopted = true;
    look.sky_source = "hdri";
}

/// The real sunset plate replaces the generated backdrop once its texture is ready.
pub fn adopt_backdrop(
    art: Option<Res<Art>>,
    art_images: Option<Res<LookArt>>,
    images: Res<Assets<Image>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut look: ResMut<LookStats>,
) {
    let (Some(art), Some(art_images)) = (art, art_images) else {
        return;
    };
    if look.backdrop == "hdri" || !images.contains(&art_images.backdrop) {
        return;
    }
    let Some(mut city) = materials.get_mut(&art.city) else {
        return;
    };
    city.base_color_texture = Some(art_images.backdrop.clone());
    look.backdrop = "hdri";
}

/// Points the generated materials at the real maps once each set has loaded, and builds the
/// CPU mip chains the WebGL2 sampler needs.
pub fn upgrade_textures(
    art: Option<Res<Art>>,
    library: Option<ResMut<LookTextures>>,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut look: ResMut<LookStats>,
) {
    let (Some(art), Some(mut library)) = (art, library) else {
        return;
    };
    let mut applied_maps = 0;
    if let Some(set) = library.floor.as_mut()
        && apply_set(
            set,
            // Honed stone in full sun: low enough that the lit patches keep their
            // chips and joints instead of reaching white.
            &[(&art.floor, Color::srgb(0.78, 0.755, 0.72))],
            &mut images,
            &mut materials,
        )
    {
        applied_maps += 3;
        // The chips scatter the sun; a polished film would put a white glare
        // patch at the player's feet.
        if let Some(mut floor) = materials.get_mut(&art.floor)
            && floor.reflectance != 0.36
        {
            floor.reflectance = 0.36;
            // The scan's chips read as pebbles at walking height; repeat it tighter.
            floor.uv_transform = bevy::math::Affine2::from_scale(Vec2::splat(1.7));
        }
    }
    if let Some(set) = library.plaster.as_mut()
        && apply_set(
            set,
            &[
                (&art.wall, Color::srgb(0.96, 0.94, 0.89)),
                (&art.concrete, Color::srgb(0.72, 0.70, 0.67)),
                (&art.ceiling, Color::srgb(1.0, 0.99, 0.97)),
            ],
            &mut images,
            &mut materials,
        )
    {
        applied_maps += 3;
    }
    if let Some(set) = library.wood.as_mut()
        && apply_set(
            set,
            &[
                (&art.wainscot, Color::srgb(0.72, 0.61, 0.50)),
                (&art.wood, Color::srgb(0.95, 0.86, 0.72)),
                (&art.wood_dark, Color::srgb(0.55, 0.48, 0.42)),
            ],
            &mut images,
            &mut materials,
        )
    {
        applied_maps += 3;
    }
    if applied_maps > library.applied {
        library.applied = applied_maps;
        look.asset_textures = applied_maps;
    }
}

/// Applies one loaded set to its materials; returns whether it was applied this call.
fn apply_set(
    set: &mut super::assets::TextureSet,
    targets: &[(&Handle<StandardMaterial>, Color)],
    images: &mut Assets<Image>,
    materials: &mut Assets<StandardMaterial>,
) -> bool {
    if set.applied {
        return true;
    }
    if !(images.contains(&set.albedo) && images.contains(&set.normal) && images.contains(&set.mr)) {
        return false;
    }
    for handle in [&set.albedo, &set.normal, &set.mr] {
        add_mips(images, handle);
    }
    for (handle, tint) in targets {
        let Some(mut material) = materials.get_mut(*handle) else {
            continue;
        };
        material.base_color = *tint;
        material.base_color_texture = Some(set.albedo.clone());
        material.normal_map_texture = Some(set.normal.clone());
        material.metallic_roughness_texture = Some(set.mr.clone());
        material.metallic = 0.0;
        material.perceptual_roughness = 1.0;
    }
    set.applied = true;
    true
}

/// The JPEG loader produces one mip level; WebGL2 samples an incomplete texture as black, so
/// every surface map gets the same box-filtered chain the generated art carries.
fn add_mips(images: &mut Assets<Image>, handle: &Handle<Image>) {
    let Some(mut image) = images.get_mut(handle) else {
        return;
    };
    if image.texture_descriptor.mip_level_count > 1 {
        return;
    }
    let Some(data) = image.data.take() else {
        return;
    };
    let width = image.texture_descriptor.size.width;
    let height = image.texture_descriptor.size.height;
    let (data, levels) = mip_chain(data, width, height);
    image.data = Some(data);
    image.texture_descriptor.mip_level_count = levels;
}

/// Re-fonts every text still on Bevy's FiraMono default, and the marked display/condensed
/// roles. Runs each frame so rebuilt HUDs and newly spawned panels are caught.
pub fn apply_fonts(
    fonts: Option<Res<LookFonts>>,
    font_assets: Res<Assets<Font>>,
    mut texts: Query<(&mut TextFont, Option<&DisplayFont>, Option<&CondensedFont>)>,
    mut look: ResMut<LookStats>,
) {
    let Some(fonts) = fonts else {
        return;
    };
    let default_handle = Handle::<Font>::default();
    let mut loaded = 0;
    if font_assets.contains(&fonts.body) {
        loaded += 1;
    }
    if font_assets.contains(&fonts.condensed) {
        loaded += 1;
    }
    if font_assets.contains(&fonts.display) {
        loaded += 1;
    }
    look.fonts = loaded;

    for (mut text, display, condensed) in &mut texts {
        let target = if display.is_some() {
            &fonts.display
        } else if condensed.is_some() {
            &fonts.condensed
        } else {
            &fonts.body
        };
        if !font_assets.contains(target) {
            continue;
        }
        if matches!(&text.font, FontSource::Handle(handle) if handle == target) {
            continue;
        }
        let is_default =
            matches!(&text.font, FontSource::Handle(handle) if handle == &default_handle);
        if is_default || display.is_some() || condensed.is_some() {
            text.font = FontSource::Handle(target.clone());
        }
    }
}

/// Spawns the exterior palms once so they stay in place while the player changes floors.
pub(super) fn spawn_palms(
    commands: &mut Commands,
    materials: &mut Assets<StandardMaterial>,
    palm: &Handle<bevy::world_serialization::WorldAsset>,
) {
    let silhouette = materials.add(StandardMaterial {
        base_color: Color::srgb(0.025, 0.045, 0.035),
        perceptual_roughness: 0.92,
        metallic: 0.0,
        ..default()
    });
    for (x, z, scale, rotation) in PALMS {
        commands.spawn((
            WorldAssetRoot(palm.clone()),
            Transform::from_xyz(x, TERRACE_HEIGHT, z)
                .with_rotation(Quat::from_rotation_y(rotation))
                .with_scale(Vec3::splat(scale)),
            Visibility::default(),
            PalmMarker(silhouette.clone()),
            Pickable::IGNORE,
        ));
    }
}

/// Keep the matte trunk and replace only the two authored leaf tiers.
pub(super) fn dress_palms(
    mut commands: Commands,
    roots: Query<(Entity, &PalmMarker, &Transform), Without<PalmsDressed>>,
    nodes: Query<(&Name, &Transform)>,
    canopy: Res<super::fronds::Canopy>,
    children: Query<&Children>,
    mut meshes: Query<&mut MeshMaterial3d<StandardMaterial>>,
    mut look: ResMut<LookStats>,
) {
    for (root, PalmMarker(silhouette), tree) in &roots {
        let mut stack = vec![(root, None)];
        let mut dressed = 0;
        while let Some((entity, mut tier)) = stack.pop() {
            if let Ok((name, transform)) = nodes.get(entity)
                && name.as_str() == "leafs"
            {
                tier = Some(usize::from(transform.scale.y > 1.1));
                commands.entity(entity).insert(super::fronds::Crown {
                    rest: transform.rotation,
                    phase: tree.translation.x * 0.21
                        + tree.translation.z * 0.08
                        + transform.scale.y,
                });
            }
            if let Ok(kids) = children.get(entity) {
                stack.extend(kids.iter().map(|child| (child, tier)));
            }
            if let Ok(mut material_slot) = meshes.get_mut(entity) {
                if let Some(i) = tier {
                    commands
                        .entity(entity)
                        .insert(Mesh3d(canopy.tiers[i].clone()));
                    material_slot.0 = canopy.material.clone();
                } else {
                    material_slot.0 = silhouette.clone();
                }
                dressed += 1;
            }
        }
        if dressed > 0 {
            look.palms_dressed += dressed;
            commands.entity(root).insert(PalmsDressed);
        }
    }
}

/// Publishes the westmost palm's world position and the number of exterior palms.
pub(super) fn track_palms(
    roots: Query<&GlobalTransform, With<PalmMarker>>,
    mut look: ResMut<LookStats>,
) {
    look.palms = roots.iter().len();
    if let Some(position) = roots
        .iter()
        .map(GlobalTransform::translation)
        .min_by(|a, b| a.x.total_cmp(&b.x))
    {
        look.palm_position = position.to_array();
    }
}

/// Publishes whether the palm scene parsed; the roots exist before their meshes do.
pub fn track_models(
    models: Option<Res<LookModels>>,
    scenes: Res<Assets<bevy::world_serialization::WorldAsset>>,
    mut look: ResMut<LookStats>,
) {
    look.palm_model = models
        .map(|models| scenes.contains(&models.palm))
        .unwrap_or(false);
}

/// Stamps the neon onto a newly spawned floor.
pub fn dress_floors(
    mut commands: Commands,
    floors: Query<Entity, Added<FloorRoot>>,
    art: Option<Res<LookArt>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut look: ResMut<LookStats>,
) {
    for root in &floors {
        let cube = meshes.add(Cuboid::new(1.0, 1.0, 1.0));
        let pink = materials.add(StandardMaterial {
            base_color: Color::BLACK,
            emissive: LinearRgba::rgb(6.0, 0.35, 2.0),
            ..default()
        });
        let cyan = materials.add(StandardMaterial {
            base_color: Color::BLACK,
            emissive: LinearRgba::rgb(0.35, 3.2, 4.8),
            ..default()
        });
        // The back wall's wordmark: a plane rotated +90° about X faces +Z, and its identity
        // uv reads upright and left-to-right (the four-way browser grid measured it).
        let plane = meshes.add(Plane3d::default());
        let sign = art.as_ref().map(|art| {
            materials.add(StandardMaterial {
                base_color: Color::BLACK,
                emissive: LinearRgba::rgb(4.0, 4.0, 4.0),
                emissive_texture: Some(art.wordmark.clone()),
                uv_transform: Affine2::IDENTITY,
                perceptual_roughness: 1.0,
                ..default()
            })
        });
        commands.entity(root).with_children(|parent| {
            // The back wall's neon: one long pink rail, two cyan uprights, the wordmark.
            parent.spawn((
                Mesh3d(cube.clone()),
                MeshMaterial3d(pink.clone()),
                Transform::from_xyz(0.0, 2.92, BACK_WALL_Z).with_scale(Vec3::new(13.0, 0.05, 0.05)),
                Pickable::IGNORE,
            ));
            for x in [-7.6_f32, 7.6] {
                parent.spawn((
                    Mesh3d(cube.clone()),
                    MeshMaterial3d(cyan.clone()),
                    Transform::from_xyz(x, 1.55, BACK_WALL_Z)
                        .with_scale(Vec3::new(0.05, 2.5, 0.05)),
                    Pickable::IGNORE,
                ));
            }
            if let Some(sign) = sign.clone() {
                parent.spawn((
                    Mesh3d(plane.clone()),
                    MeshMaterial3d(sign),
                    Transform::from_xyz(0.0, 2.42, BACK_WALL_Z + 0.04)
                        .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2))
                        .with_scale(Vec3::new(5.6, 1.0, 1.0)),
                    Pickable::IGNORE,
                ));
            }
        });
        look.neon = true;
    }
}
