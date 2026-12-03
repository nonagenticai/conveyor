//! The per-floor scene lifecycle: the light, the avatar, the camera, the floor root and the
//! floor change. The floor's content — slab, zone bands, stations, figures, lift, stairs, cord —
//! is furnished by `crate::building::scene` (plan §7.1: `bevy/building` owns the content).
//!
//! One `FloorRoot` entity owns the whole active floor; a floor change despawns that root and
//! every child with it, so only the active floor is ever drawn and the previous floor's meshes
//! and materials are freed (the F-UI0 load/unload requirement).

use bevy::core_pipeline::tonemapping::Tonemapping;
use bevy::prelude::*;

use crate::building::scene;

use super::{
    ActiveFloor, Avatar, Boom, BuildingData, FloorRoot, PendingFloor, Selection,
    camera::boom_transform,
};

/// The storey the game opens on: O1, Teams & work packages (the mock's richest floor).
pub const START_LEVEL: u32 = 5;

/// The vertical distance between storeys in the world.
pub const STOREY_HEIGHT: f32 = 3.6;

/// The avatar capsule's centre above its floor.
pub const AVATAR_Y: f32 = 0.85;

/// The world y of a storey's slab top. Level 8 (B3) is the bottom at y = 0.
pub fn floor_base(level: u32) -> f32 {
    (crate::model::building::LEVELS - 1 - level) as f32 * STOREY_HEIGHT
}

/// Spawns the app's static scene: the light, the avatar, the camera, and the first floor.
pub(super) fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    building: Res<BuildingData>,
    active: Res<ActiveFloor>,
    boom: Res<Boom>,
) {
    commands.insert_resource(GlobalAmbientLight {
        color: Color::WHITE,
        brightness: 380.0,
        ..default()
    });
    commands.spawn((
        DirectionalLight {
            illuminance: 9_000.0,
            shadow_maps_enabled: true,
            ..default()
        },
        Transform::from_rotation(Quat::from_euler(EulerRot::XYZ, -0.95, -0.55, 0.0)),
    ));

    // In the aisle, clear of the andon post at (0, 5.65): the first smoke showed the red bar
    // passing through a capsule spawned there.
    let start = Vec3::new(0.0, floor_base(active.level) + AVATAR_Y, 4.6);
    commands.spawn((
        Avatar,
        Mesh3d(meshes.add(Capsule3d::new(0.26, 1.1))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(0.91, 0.78, 0.44),
            perceptual_roughness: 0.92,
            ..default()
        })),
        Transform::from_translation(start),
    ));
    commands.spawn((
        Camera3d::default(),
        // No filmic curve: the flat-shaded direction needs none, and `Tonemapping::None`
        // keeps the LUT assets (and their ktx2/zstd backends) out of the wasm build.
        Tonemapping::None,
        Projection::Perspective(PerspectiveProjection {
            fov: 50_f32.to_radians(),
            ..default()
        }),
        boom_transform(start, &boom),
    ));

    spawn_floor(
        &mut commands,
        &mut meshes,
        &mut materials,
        &building.0,
        active.level,
    );
}

/// Builds one floor under a fresh `FloorRoot` and returns the root.
pub fn spawn_floor(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    building: &crate::model::building::Building,
    level: u32,
) -> Entity {
    let root = commands
        .spawn((
            Transform::from_xyz(0.0, floor_base(level), 0.0),
            Visibility::default(),
            FloorRoot { level },
        ))
        .id();
    commands.entity(root).with_children(|parent| {
        scene::furnish(parent, meshes, materials, building, level);
    });
    root
}

/// Applies a requested floor change: free the old floor, move the avatar and camera, draw the new.
// A Bevy system's parameters are its dependencies; a 10-parameter system is normal here and
// splitting it would just move the same resources into a SystemParam struct for no benefit.
#[allow(clippy::too_many_arguments)]
pub(super) fn apply_floor_change(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    building: Res<BuildingData>,
    mut active: ResMut<ActiveFloor>,
    mut pending: ResMut<PendingFloor>,
    mut selection: ResMut<Selection>,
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
        avatar.translation.y = floor_base(target) + AVATAR_Y;
        if let Ok(mut camera) = camera.single_mut() {
            *camera = boom_transform(avatar.translation, &boom);
        }
    }
    spawn_floor(
        &mut commands,
        &mut meshes,
        &mut materials,
        &building.0,
        target,
    );
}
