//! The per-floor scene lifecycle: the art, the light, the avatar, the camera, the floor root
//! and the floor change. The floor's content — shell, carpets, stations, figures, lift, stairs,
//! cord — is furnished by `crate::building::scene` (plan §7.1: `bevy/building` owns the content),
//! and every solid it spawns registers a collider in the shared `CollisionMap`.
//!
//! One `FloorRoot` entity owns the whole active floor; a floor change despawns that root and
//! every child with it, so only the active floor is ever drawn and the previous floor's meshes
//! and materials are freed (the F-UI0 load/unload requirement). The collision map is cleared and
//! rebuilt in the same pass, so the avatar is never stopped by the floor it left.

use bevy::camera::Hdr;
use bevy::core_pipeline::tonemapping::Tonemapping;
use bevy::light::CascadeShadowConfigBuilder;
use bevy::post_process::bloom::Bloom;
use bevy::prelude::*;

use crate::building::materials::Art;
use crate::building::scene;
use crate::model::collision::CollisionMap;

use super::{
    ActiveFloor, Avatar, Boom, BuildingData, FloorRoot, LookStats, PendingFloor, Selection,
    camera::boom_transform,
};

/// The storey the game opens on: O1, Teams & work packages (the mock's richest floor).
pub const START_LEVEL: u32 = 5;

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
    art: Res<Art>,
    building: Res<BuildingData>,
    active: Res<ActiveFloor>,
    boom: Res<Boom>,
    mut colliders: ResMut<CollisionMap>,
    mut look: ResMut<LookStats>,
) {
    // Interior fill: the sky through the curtain wall, bounced. This is the room's base level;
    // the sun only reaches the band of floor its low angle can enter through the glazing.
    commands.insert_resource(GlobalAmbientLight {
        color: Color::srgb(0.72, 0.80, 0.92),
        brightness: 650.0,
        ..default()
    });
    // The sun: low from the south-west, so it rakes deep through the curtain wall and throws
    // the mullions' and furniture's shadows across the aisle. One shadow cascade (the WebGL2
    // cap); a steeper angle only lights the strip of floor beside the glass.
    commands.spawn((
        DirectionalLight {
            illuminance: 30_000.0,
            color: Color::srgb(1.0, 0.94, 0.84),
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
        Transform::from_rotation(Quat::from_euler(EulerRot::XYZ, -0.35, -0.6, 0.0)),
    ));

    // No second directional light: measured in the browser, adding one takes the sun's
    // shadow path away and the whole interior goes flat-dark. The shadow-side fill is the
    // ambient above plus the ceiling fixtures' pools.

    // The player: the same figure builder the floor's people use, on its own root so it moves
    // between floors. Its feet sit on the slab, so the camera focus is a head above them.
    let avatar_start = Vec3::new(-3.0, floor_base(active.level), 4.2);
    let cube = meshes.add(Cuboid::new(1.0, 1.0, 1.0));
    let sphere = meshes.add(Sphere::new(0.13));
    let jacket = art.tints[1].clone();
    let skin = art.skin[0].clone();
    commands
        .spawn((
            Avatar,
            Transform::from_translation(avatar_start),
            Visibility::default(),
        ))
        .with_children(|figure| {
            scene::build_person(figure, &cube, &sphere, &art, &jacket, &skin);
        });

    commands.spawn((
        Camera3d::default(),
        // HDR is what bloom reads; the filmic curve is analytic (ACES fitted), so the ~5 MB of
        // tonemapping LUTs stay out of the wasm build.
        Hdr,
        Bloom {
            intensity: 0.14,
            low_frequency_boost: 0.6,
            ..default()
        },
        Tonemapping::AcesFitted,
        Projection::Perspective(PerspectiveProjection {
            fov: 58_f32.to_radians(),
            ..default()
        }),
        boom_transform(avatar_start, &boom),
    ));

    spawn_floor(
        &mut commands,
        &mut meshes,
        &mut materials,
        &art,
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
        scene::furnish(parent, meshes, materials, art, building, level, colliders);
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
        &building.0,
        target,
        colliders.as_mut(),
    );
    look.colliders = colliders.len();
}
