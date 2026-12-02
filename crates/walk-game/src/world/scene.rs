//! The per-floor scene: the slab, zone bands, desks, figures, lift, stairs and andon cord.
//!
//! One `FloorRoot` entity owns the whole active floor; a floor change despawns that root and
//! every child with it, so only the active floor is ever drawn and the previous floor's meshes
//! and materials are freed (the F-UI0 load/unload requirement).

use std::collections::HashMap;

use bevy::core_pipeline::tonemapping::Tonemapping;
use bevy::prelude::*;

use crate::model::building::{Building, hex_to_srgb};
use crate::model::layout::map_floor;

use super::{
    ActiveFloor, Avatar, Boom, BuildingData, FloorRoot, PendingFloor, RoomId, Selection,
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

/// The agent tints the mock cycles through (`colors[]` in game.html).
const AGENT_COLOURS: [&str; 6] = [
    "#659887", "#cc9d70", "#9699be", "#729daf", "#c58879", "#b6a36c",
];

fn material(hex: &str) -> StandardMaterial {
    let [r, g, b] = hex_to_srgb(hex).unwrap_or([0.6, 0.6, 0.6]);
    StandardMaterial {
        base_color: Color::srgb(r, g, b),
        perceptual_roughness: 0.92,
        ..default()
    }
}

fn handle_for(
    cache: &mut HashMap<String, Handle<StandardMaterial>>,
    materials: &mut Assets<StandardMaterial>,
    hex: &str,
) -> Handle<StandardMaterial> {
    cache
        .entry(hex.to_string())
        .or_insert_with(|| materials.add(material(hex)))
        .clone()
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
        MeshMaterial3d(materials.add(material("#e8c66f"))),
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
    building: &Building,
    level: u32,
) -> Entity {
    let cube = meshes.add(Cuboid::new(1.0, 1.0, 1.0));
    let capsule = meshes.add(Capsule3d::new(0.24, 1.15));
    let pole = meshes.add(Cylinder::new(0.05, 1.8));

    let rooms = building.rooms_on(level);
    let layout = map_floor(&rooms);

    let root = commands
        .spawn((
            Transform::from_xyz(0.0, floor_base(level), 0.0),
            Visibility::default(),
            FloorRoot { level },
        ))
        .id();

    let mut cache: HashMap<String, Handle<StandardMaterial>> = HashMap::new();
    let slab = handle_for(&mut cache, materials, "#c7c4b1");
    let lift = handle_for(&mut cache, materials, "#718482");
    let stair = handle_for(&mut cache, materials, "#bdbea9");
    let cord = handle_for(&mut cache, materials, "#c94f42");

    commands.entity(root).with_children(|parent| {
        // The floor slab: 32 x 21.6, top at the root's y.
        parent.spawn((
            Mesh3d(cube.clone()),
            MeshMaterial3d(slab.clone()),
            Transform::from_xyz(0.0, -0.1, 1.8).with_scale(Vec3::new(32.0, 0.2, 21.6)),
        ));

        // The zone bands: the mock's floor zones, with their accent strip at the far edge.
        for band in &layout.bands {
            let zone = building.zone(&band.zone);
            let base = handle_for(
                &mut cache,
                materials,
                zone.map(|zone| zone.base.as_str()).unwrap_or("#c8caba"),
            );
            parent.spawn((
                Mesh3d(cube.clone()),
                MeshMaterial3d(base),
                Transform::from_xyz(band.x + band.w / 2.0, 0.02, band.z + band.d / 2.0)
                    .with_scale(Vec3::new(band.w, 0.04, band.d)),
                Pickable::IGNORE,
            ));
            let accent = handle_for(
                &mut cache,
                materials,
                zone.map(|zone| zone.colour.as_str()).unwrap_or("#a5dabb"),
            );
            parent.spawn((
                Mesh3d(cube.clone()),
                MeshMaterial3d(accent),
                Transform::from_xyz(band.x + band.w / 2.0, 0.06, band.z + band.d + 0.1)
                    .with_scale(Vec3::new(band.w, 0.06, 0.2)),
                Pickable::IGNORE,
            ));
        }

        // Desks and their agents. The desk is the pick target; the figure lets picks through.
        for point in &layout.points {
            let Some(room) = rooms.iter().find(|room| room.id == point.room) else {
                continue;
            };
            let zone = building.zone(&room.zone);
            let colour = zone.map(|zone| zone.colour.as_str()).unwrap_or("#a5dabb");
            let desk = handle_for(&mut cache, materials, colour);
            parent
                .spawn((
                    Mesh3d(cube.clone()),
                    MeshMaterial3d(desk),
                    Transform::from_xyz(point.x, 0.375, point.z)
                        .with_scale(Vec3::new(1.5, 0.75, 0.8)),
                    RoomId(room.id.clone()),
                ))
                .observe(on_room_click);

            let tint = AGENT_COLOURS[(point.index + level as usize) % AGENT_COLOURS.len()];
            let figure = handle_for(&mut cache, materials, tint);
            parent.spawn((
                Mesh3d(capsule.clone()),
                MeshMaterial3d(figure),
                Transform::from_xyz(point.x + 0.85, 0.85, point.z + 1.15),
                Pickable::IGNORE,
            ));
        }

        // The lift landing: a pad that clicks through to the next storey, with its frame.
        parent
            .spawn((
                Mesh3d(cube.clone()),
                MeshMaterial3d(lift.clone()),
                Transform::from_xyz(5.7, 0.03, 3.335).with_scale(Vec3::new(3.4, 0.06, 3.57)),
            ))
            .observe(on_lift_click);
        for (x, z) in [(4.05, 1.65), (7.35, 1.65), (4.05, 5.02), (7.35, 5.02)] {
            parent.spawn((
                Mesh3d(cube.clone()),
                MeshMaterial3d(lift.clone()),
                Transform::from_xyz(x, 1.2, z).with_scale(Vec3::new(0.12, 2.4, 0.12)),
                Pickable::IGNORE,
            ));
        }

        // The stairs on the east edge, rising towards the far wall.
        for step in 0..10 {
            let z = 4.4 - step as f32 * 0.75;
            let y = 0.08 + step as f32 * 0.16;
            parent.spawn((
                Mesh3d(cube.clone()),
                MeshMaterial3d(stair.clone()),
                Transform::from_xyz(10.2, y, z).with_scale(Vec3::new(3.0, 0.16, 0.75)),
                Pickable::IGNORE,
            ));
        }

        // The shared andon cord at the head of the aisle.
        parent.spawn((
            Mesh3d(pole),
            MeshMaterial3d(cord.clone()),
            Transform::from_xyz(0.0, 0.9, 5.65),
            Pickable::IGNORE,
        ));
        parent.spawn((
            Mesh3d(cube),
            MeshMaterial3d(cord),
            Transform::from_xyz(0.0, 1.55, 5.65).with_scale(Vec3::new(0.5, 0.06, 0.06)),
            Pickable::IGNORE,
        ));
    });

    root
}

/// A click on a desk opens that room's work sheet.
fn on_room_click(
    mut click: On<PointerClick>,
    rooms: Query<&RoomId>,
    mut selection: ResMut<Selection>,
) {
    if let Ok(id) = rooms.get(click.entity) {
        selection.room = Some(id.0.clone());
    }
    click.propagate(false);
}

/// A click on the lift pad travels one storey down, wrapping at the bottom.
fn on_lift_click(
    mut click: On<PointerClick>,
    active: Res<ActiveFloor>,
    mut pending: ResMut<PendingFloor>,
) {
    pending.0 = Some((active.level + 1) % crate::model::building::LEVELS);
    click.propagate(false);
}

/// Applies a requested floor change: free the old floor, move the avatar and camera, draw the new.
// A Bevy system's parameters are its dependencies; an 11-parameter system is normal here and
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
