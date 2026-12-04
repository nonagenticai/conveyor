//! The per-floor scene lifecycle: the art, the light, the avatar, the camera, the floor root
//! and the floor change. The floor's content — shell, carpets, stations, figures, lift, stairs,
//! cord — is furnished by `crate::building::scene` (plan §7.1: `bevy/building` owns the content),
//! and every solid it spawns registers a collider in the shared `CollisionMap`.
//!
//! One `FloorRoot` entity owns the whole active floor; a floor change despawns that root and
//! every child with it, so only the active floor is ever drawn and the previous floor's meshes
//! and materials are freed (the F-UI0 load/unload requirement). The collision map is cleared and
//! rebuilt in the same pass, so the avatar is never stopped by the floor it left.

use bevy::camera::{Exposure, Hdr};
use bevy::core_pipeline::tonemapping::Tonemapping;
use bevy::light::CascadeShadowConfigBuilder;
use bevy::pbr::{DistanceFog, FogFalloff};
use bevy::post_process::bloom::Bloom;
use bevy::post_process::effect_stack::{ChromaticAberration, LensDistortion, Vignette};
use bevy::prelude::*;
use bevy::world_serialization::WorldAssetRoot;

use crate::building::materials::Art;
use crate::building::scene;
use crate::model::collision::CollisionMap;
use crate::model::sky::SUN_EULER;

use super::{
    ActiveFloor, Avatar, Boom, BuildingData, FloorRoot, LookStats, PendingFloor, Selection,
    camera::boom_transform, environment,
};

/// The storey the game opens on: O1, Teams & work packages (the mock's richest floor).
pub const START_LEVEL: u32 = 5;

/// The camera's exposure: Bevy's own default, EV100 9.7 (calibrated to Blender's implicit
/// exposure). It is named here rather than left implicit because the look surface publishes it —
/// a later re-light has one number to turn.
///
/// Measured 2026-12-03: pinning this to 0.0, which reads like "no exposure compensation", is
/// 2^9.7 ≈ 830× brighter and washes the whole frame to white. `Exposure::default()` is not zero.
pub const EXPOSURE_EV100: f32 = bevy::camera::Exposure::EV100_BLENDER;

/// The vertical distance between storeys in the world.
pub const STOREY_HEIGHT: f32 = 3.6;

/// The world y of a storey's slab top. Level 8 (B3) is the bottom at y = 0.
pub fn floor_base(level: u32) -> f32 {
    (crate::model::building::LEVELS - 1 - level) as f32 * STOREY_HEIGHT
}

/// Builds the material library once, before any floor is furnished.
pub(crate) fn build_art(
    mut commands: Commands,
    building: Res<BuildingData>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
) {
    let art = Art::build(&building.0, &mut materials, &mut images);
    commands.insert_resource(LookStats::from_art(&art));
    commands.insert_resource(art);
}

/// Spawns the app's static scene: the light, the avatar, the camera, and the first floor.
#[allow(clippy::too_many_arguments)]
pub(crate) fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
    art: Res<Art>,
    character: Res<super::character::Character>,
    building: Res<BuildingData>,
    active: Res<ActiveFloor>,
    boom: Res<Boom>,
    mut colliders: ResMut<CollisionMap>,
    mut look: ResMut<LookStats>,
) {
    // The sky's environment light: the room's fill and every surface's reflections. The cubemap
    // pair is generated at boot (`environment`), because the wasm ships no HDRI and WebGL2 has no
    // compute shader to filter one. It replaces most of the flat ambient the flat look relied on.
    let sky = environment::build(&mut images);

    // A little flat ambient on top: the environment map is a sky seen through glass, and the
    // interior's own bounce off warm floors and walls is not in it.
    commands.insert_resource(GlobalAmbientLight {
        // The LOOK-3 fill: the environment cube carries the room's bounce; this is the cool
        // sky-side fill that keeps the shadowed walls from going black.
        color: Color::srgb(0.46, 0.62, 0.72),
        brightness: 90.0,
        ..default()
    });
    // The sun: low from the south-west, so it rakes deep through the curtain wall and throws
    // the mullions' and furniture's shadows across the aisle. One shadow cascade (the WebGL2
    // cap); a steeper angle only lights the strip of floor beside the glass.
    commands.spawn((
        DirectionalLight {
            // Golden hour: warm and low; the strength is set against the real IBL so the
            // terrazzo reads as stone, not as white paper (measured in the browser).
            illuminance: 32_000.0,
            color: Color::srgb(1.0, 0.83, 0.63),
            shadow_maps_enabled: true,
            ..default()
        },
        CascadeShadowConfigBuilder {
            num_cascades: 1,
            maximum_distance: 60.0,
            first_cascade_far_bound: 60.0,
            ..default()
        }
        .build(),
        // The same angles the sky's sun disc is generated at, so the glint in the floor's
        // reflection and the light that casts the shadows are the same sun.
        Transform::from_rotation(Quat::from_euler(
            EulerRot::XYZ,
            SUN_EULER.0,
            SUN_EULER.1,
            SUN_EULER.2,
        )),
    ));

    // No second directional light: measured in the browser, adding one takes the sun's
    // shadow path away and the whole interior goes flat-dark. The shadow-side fill is the
    // ambient above plus the ceiling fixtures' pools.

    // The player: the rigged glTF character on its own root so it moves between floors; the
    // walk clip and its player are attached once the asset has loaded (`character` module).
    let avatar_start = Vec3::new(-3.0, floor_base(active.level), 4.2);
    commands.spawn((
        Avatar,
        Transform::from_translation(avatar_start),
        Visibility::default(),
        // The glTF world spawns as a child of the avatar; it appears once the asset loads.
        WorldAssetRoot(character.scene.clone()),
    ));

    commands.spawn((
        Camera3d::default(),
        // HDR is what bloom reads; the filmic curve is analytic (ACES fitted), so the ~5 MB of
        // tonemapping LUTs stay out of the wasm build.
        Hdr,
        Bloom {
            intensity: 0.18,
            low_frequency_boost: 0.7,
            ..default()
        },
        // The exterior haze: the room is inside the fresh-air distance, the city plate is
        // softened into the sunset rather than hidden by it.
        DistanceFog {
            color: Color::srgb(0.91, 0.62, 0.47),
            directional_light_color: Color::srgb(1.0, 0.75, 0.50),
            directional_light_exponent: 8.0,
            falloff: FogFalloff::Linear {
                start: 40.0,
                end: 400.0,
            },
        },
        // A cinematic frame: a soft vignette and two lens effects subtle enough to read as
        // glass, not as damage. All three are fragment-only passes (no compute), which is the
        // only kind WebGL2 can run.
        Vignette {
            intensity: 0.30,
            radius: 0.72,
            smoothness: 0.55,
            ..default()
        },
        ChromaticAberration {
            intensity: 0.008,
            max_samples: 4,
            ..default()
        },
        LensDistortion {
            intensity: 0.05,
            scale: 1.01,
            ..default()
        },
        Tonemapping::AcesFitted,
        Exposure {
            ev100: EXPOSURE_EV100,
        },
        // The one image-based lighting path Bevy 0.20 has on WebGL2: a camera-attached
        // environment map. Reflection probes need binding arrays WebGL2 does not have.
        sky,
        Projection::Perspective(PerspectiveProjection {
            // The reference frames' field of view: 55° reads as a person's view of the room
            // rather than the wide, distorted 58–70° of a floor-overview camera.
            fov: 55_f32.to_radians(),
            ..default()
        }),
        boom_transform(avatar_start, &boom),
    ));

    spawn_floor(
        &mut commands,
        &mut meshes,
        &mut materials,
        &art,
        &character.scene,
        &building.0,
        active.level,
        colliders.as_mut(),
    );
    look.colliders = colliders.len();
}

/// Builds one floor under a fresh `FloorRoot` and fills the collision map with its solids.
#[allow(clippy::too_many_arguments)]
pub fn spawn_floor(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    art: &Art,
    character: &Handle<bevy::world_serialization::WorldAsset>,
    building: &crate::model::building::Building,
    level: u32,
    colliders: &mut CollisionMap,
) -> Entity {
    colliders.clear();
    let root = commands
        .spawn((
            Transform::from_xyz(0.0, floor_base(level), 0.0),
            Visibility::default(),
            FloorRoot { level },
        ))
        .id();
    commands.entity(root).with_children(|parent| {
        scene::furnish(
            parent, meshes, materials, art, character, building, level, colliders,
        );
    });
    root
}

/// Applies a requested floor change: free the old floor, move the avatar and camera, draw the
/// new one and rebuild the collision map.
// A Bevy system's parameters are its dependencies; a 10-parameter system is normal here and
// splitting it would just move the same resources into a SystemParam struct for no benefit.
#[allow(clippy::too_many_arguments)]
pub(crate) fn apply_floor_change(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    art: Res<Art>,
    building: Res<BuildingData>,
    mut active: ResMut<ActiveFloor>,
    mut pending: ResMut<PendingFloor>,
    mut selection: ResMut<Selection>,
    mut colliders: ResMut<CollisionMap>,
    mut look: ResMut<LookStats>,
    character: Res<super::character::Character>,
    boom: Res<Boom>,
    roots: Query<Entity, With<FloorRoot>>,
    mut avatar: Query<&mut Transform, (With<Avatar>, Without<Camera3d>)>,
    mut camera: Query<&mut Transform, (With<Camera3d>, Without<Avatar>)>,
) {
    let Some(target) = pending.0.take() else {
        return;
    };
    if target == active.level || target >= crate::model::building::LEVELS {
        return;
    }
    for root in &roots {
        commands.entity(root).despawn();
    }
    active.level = target;
    selection.room = None;
    if let Ok(mut avatar) = avatar.single_mut() {
        avatar.translation.y = floor_base(target);
        if let Ok(mut camera) = camera.single_mut() {
            *camera = boom_transform(avatar.translation, &boom);
        }
    }
    spawn_floor(
        &mut commands,
        &mut meshes,
        &mut materials,
        &art,
        &character.scene,
        &building.0,
        target,
        colliders.as_mut(),
    );
    look.colliders = colliders.len();
}
