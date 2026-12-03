//! The floor's content: the slab, the zone bands, one station per room in its kind's shape,
//! a figure at each station, the lift landing, the stairs and the andon cord.
//!
//! The world part owns the floor's lifecycle (one `FloorRoot`, despawned on a floor change);
//! this module furnishes a root. Every station body is pickable and carries `StationMarker`,
//! which the inventory counts, so the e2e spec proves the renderer spawned what the plan says.

use std::collections::HashMap;

use bevy::prelude::*;

use crate::model::building::{Building, hex_to_srgb};
use crate::model::layout::map_floor;
use crate::world::{ActiveFloor, PendingFloor, RoomId, Selection};

use super::{Station, StationKind, plan_floor};

/// The agent tints the mock cycles through (`colors[]` in game.html).
const AGENT_COLOURS: [&str; 6] = [
    "#659887", "#cc9d70", "#9699be", "#729daf", "#c58879", "#b6a36c",
];

/// One station's live marker: what the inventory publishes and the spec asserts.
#[derive(Component, Clone, Debug)]
pub struct StationMarker {
    pub room: String,
    pub kind: &'static str,
    pub label: String,
    pub zone: String,
    /// The zone's accent colour, the station's material tint (`#rrggbb`).
    pub colour: String,
}

/// A live fixture marker: `lift`, `stairs` or `cord`.
#[derive(Component, Clone, Copy, Debug)]
pub struct FixtureMarker {
    pub kind: &'static str,
}

type Cache = HashMap<String, Handle<StandardMaterial>>;

fn material(hex: &str) -> StandardMaterial {
    let [r, g, b] = hex_to_srgb(hex).unwrap_or([0.6, 0.6, 0.6]);
    StandardMaterial {
        base_color: Color::srgb(r, g, b),
        perceptual_roughness: 0.92,
        ..default()
    }
}

fn handle_for(
    cache: &mut Cache,
    materials: &mut Assets<StandardMaterial>,
    hex: &str,
) -> Handle<StandardMaterial> {
    cache
        .entry(hex.to_string())
        .or_insert_with(|| materials.add(material(hex)))
        .clone()
}

#[allow(clippy::too_many_arguments)]
fn cube_at(
    parent: &mut ChildSpawnerCommands,
    cube: &Handle<Mesh>,
    mat: &Handle<StandardMaterial>,
    x: f32,
    y: f32,
    z: f32,
    w: f32,
    h: f32,
    d: f32,
) {
    parent.spawn((
        Mesh3d(cube.clone()),
        MeshMaterial3d(mat.clone()),
        Transform::from_xyz(x, y, z).with_scale(Vec3::new(w, h, d)),
        Pickable::IGNORE,
    ));
}

/// Furnish one floor under the caller's `FloorRoot` (local coordinates, y = 0 at the slab top).
pub fn furnish(
    parent: &mut ChildSpawnerCommands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    building: &Building,
    level: u32,
) {
    let Some(plan) = plan_floor(building, level) else {
        return;
    };
    let cube = meshes.add(Cuboid::new(1.0, 1.0, 1.0));
    let capsule = meshes.add(Capsule3d::new(0.24, 1.15));
    let pole = meshes.add(Cylinder::new(0.05, 1.8));
    let mut cache: Cache = HashMap::new();

    let slab = handle_for(&mut cache, materials, "#c7c4b1");
    let lift = handle_for(&mut cache, materials, "#718482");
    let stair = handle_for(&mut cache, materials, "#bdbea9");
    let cord = handle_for(&mut cache, materials, "#c94f42");
    let leg = handle_for(&mut cache, materials, "#757f76");

    // The floor slab: 32 x 21.6, top at the root's y.
    cube_at(parent, &cube, &slab, 0.0, -0.1, 1.8, 32.0, 0.2, 21.6);

    // The zone bands: the mock's floor zones, with their accent strip at the far edge.
    let layout = map_floor(&building.rooms_on(level));
    for band in &layout.bands {
        let zone = building.zone(&band.zone);
        let base = handle_for(
            &mut cache,
            materials,
            zone.map(|zone| zone.base.as_str()).unwrap_or("#c8caba"),
        );
        cube_at(
            parent,
            &cube,
            &base,
            band.x + band.w / 2.0,
            0.02,
            band.z + band.d / 2.0,
            band.w,
            0.04,
            band.d,
        );
        let accent = handle_for(
            &mut cache,
            materials,
            zone.map(|zone| zone.colour.as_str()).unwrap_or("#a5dabb"),
        );
        cube_at(
            parent,
            &cube,
            &accent,
            band.x + band.w / 2.0,
            0.06,
            band.z + band.d + 0.1,
            band.w,
            0.06,
            0.2,
        );
    }

    for station in &plan.stations {
        spawn_station(parent, &cube, &mut cache, materials, station);
    }

    // A figure at each station, cycling the mock's tints by the station's position and floor.
    for station in &plan.stations {
        let tint = handle_for(
            &mut cache,
            materials,
            AGENT_COLOURS[(station.index + level as usize) % AGENT_COLOURS.len()],
        );
        parent.spawn((
            Mesh3d(capsule.clone()),
            MeshMaterial3d(tint),
            Transform::from_xyz(station.x + 0.85, 0.85, station.z + 1.15),
            Pickable::IGNORE,
        ));
    }

    spawn_lift(parent, &cube, &lift);
    spawn_stairs(parent, &cube, &stair);
    if plan.fixtures.cord {
        spawn_cord(parent, &cube, &pole, &cord);
    }
}

fn spawn_station(
    parent: &mut ChildSpawnerCommands,
    cube: &Handle<Mesh>,
    cache: &mut Cache,
    materials: &mut Assets<StandardMaterial>,
    station: &Station,
) {
    let (w, d) = station.kind.footprint();
    let x = station.x;
    let z = station.z;
    match station.kind {
        StationKind::Desk => {
            let legs = handle_for(cache, materials, "#757f76");
            for dx in [-w * 0.4, w * 0.35] {
                for dz in [-d * 0.3, d * 0.3] {
                    cube_at(parent, cube, &legs, x + dx, 0.45, z + dz, 0.13, 0.9, 0.13);
                }
            }
            let top = handle_for(cache, materials, "#d9c5a6");
            spawn_body(parent, cube, &top, station, x, 1.0, z, w, 0.16, d);
            let metal = handle_for(cache, materials, "#677776");
            cube_at(parent, cube, &metal, x, 1.08, z - 0.17, 0.25, 0.19, 0.25);
            let screen = handle_for(cache, materials, "#465b5c");
            cube_at(parent, cube, &screen, x, 1.23, z - 0.23, 0.9, 0.54, 0.09);
            let paper = handle_for(cache, materials, "#f1e7cd");
            cube_at(
                parent,
                cube,
                &paper,
                x + 0.48,
                1.09,
                z + 0.1,
                0.25,
                0.02,
                0.33,
            );
            spawn_chair(parent, cube, cache, materials, x, z + 0.9);
        }
        StationKind::Council => {
            let top = handle_for(cache, materials, "#caa881");
            spawn_body(parent, cube, &top, station, x, 1.0, z, w, 0.16, d);
            let tile = handle_for(cache, materials, "#f3edda");
            for j in 0..3 {
                cube_at(
                    parent,
                    cube,
                    &tile,
                    x - 0.7 + j as f32 * 0.55,
                    1.09,
                    z - 0.15,
                    0.37,
                    0.02,
                    0.31,
                );
            }
            let accent = handle_for(cache, materials, &station.colour);
            cube_at(parent, cube, &accent, x, 1.08, z - 0.15, 0.5, 0.12, 0.36);
            spawn_chair(parent, cube, cache, materials, x - 0.75, z + 0.92);
            spawn_chair(parent, cube, cache, materials, x + 0.7, z + 0.92);
        }
        StationKind::Board => {
            let frame = handle_for(cache, materials, "#68796e");
            spawn_body(
                parent,
                cube,
                &frame,
                station,
                x,
                0.97,
                z - 0.2,
                1.84,
                1.72,
                0.22,
            );
            let panel = handle_for(cache, materials, "#e0dfc7");
            cube_at(parent, cube, &panel, x, 1.16, z + 0.025, 1.65, 1.14, 0.05);
            let zone = handle_for(cache, materials, &station.colour);
            let wood = handle_for(cache, materials, "#dca473");
            let teal = handle_for(cache, materials, "#93b7ae");
            for j in 0..6 {
                let col = j % 3;
                let row = j / 3;
                let tint = if col == 0 {
                    &zone
                } else if j % 2 == 0 {
                    &teal
                } else {
                    &wood
                };
                cube_at(
                    parent,
                    cube,
                    tint,
                    x - 0.7 + col as f32 * 0.47,
                    0.9 + row as f32 * 0.45,
                    z + 0.09,
                    0.29,
                    0.24,
                    0.025,
                );
            }
            let rail = handle_for(cache, materials, "#859485");
            cube_at(parent, cube, &rail, x, 0.12, z - 0.24, 2.02, 0.14, 0.45);
        }
        StationKind::Server => {
            let body = handle_for(cache, materials, "#607476");
            spawn_body(parent, cube, &body, station, x, 1.19, z, 1.36, 2.38, 0.94);
            let shelf = handle_for(cache, materials, "#324b50");
            let green = handle_for(cache, materials, "#a6e2ae");
            let amber = handle_for(cache, materials, "#dfbb7d");
            for j in 0..7 {
                cube_at(
                    parent,
                    cube,
                    &shelf,
                    x,
                    0.16 + j as f32 * 0.29 + 0.11,
                    z + 0.467,
                    1.1,
                    0.22,
                    0.035,
                );
                let led = if (j + station.index) % 3 == 0 {
                    &green
                } else {
                    &amber
                };
                cube_at(
                    parent,
                    cube,
                    led,
                    x + 0.35,
                    0.26 + j as f32 * 0.29,
                    z + 0.49,
                    0.05,
                    0.05,
                    0.02,
                );
            }
        }
    }
}

/// The pickable station body: the room's sheet subject and the inventory's row.
#[allow(clippy::too_many_arguments)]
fn spawn_body(
    parent: &mut ChildSpawnerCommands,
    cube: &Handle<Mesh>,
    mat: &Handle<StandardMaterial>,
    station: &Station,
    x: f32,
    y: f32,
    z: f32,
    w: f32,
    h: f32,
    d: f32,
) {
    parent
        .spawn((
            Mesh3d(cube.clone()),
            MeshMaterial3d(mat.clone()),
            Transform::from_xyz(x, y, z).with_scale(Vec3::new(w, h, d)),
            RoomId(station.room.clone()),
            StationMarker {
                room: station.room.clone(),
                kind: station.kind.code(),
                label: station.label.clone(),
                zone: station.zone.clone(),
                colour: station.colour.clone(),
            },
        ))
        .observe(on_room_click);
}

fn spawn_chair(
    parent: &mut ChildSpawnerCommands,
    cube: &Handle<Mesh>,
    cache: &mut Cache,
    materials: &mut Assets<StandardMaterial>,
    x: f32,
    z: f32,
) {
    let seat = handle_for(cache, materials, "#757f76");
    cube_at(parent, cube, &seat, x, 0.45, z, 0.5, 0.08, 0.5);
    cube_at(parent, cube, &seat, x, 0.75, z + 0.26, 0.5, 0.55, 0.08);
}

fn spawn_lift(
    parent: &mut ChildSpawnerCommands,
    cube: &Handle<Mesh>,
    lift: &Handle<StandardMaterial>,
) {
    parent
        .spawn((
            Mesh3d(cube.clone()),
            MeshMaterial3d(lift.clone()),
            Transform::from_xyz(5.7, 0.03, 3.335).with_scale(Vec3::new(3.4, 0.06, 3.57)),
            FixtureMarker { kind: "lift" },
        ))
        .observe(on_lift_click);
    for (x, z) in [(4.05, 1.65), (7.35, 1.65), (4.05, 5.02), (7.35, 5.02)] {
        cube_at(parent, cube, lift, x, 1.2, z, 0.12, 2.4, 0.12);
    }
}

fn spawn_stairs(
    parent: &mut ChildSpawnerCommands,
    cube: &Handle<Mesh>,
    stair: &Handle<StandardMaterial>,
) {
    for step in 0..10 {
        let z = 4.4 - step as f32 * 0.75;
        let y = 0.08 + step as f32 * 0.16;
        if step == 0 {
            parent.spawn((
                Mesh3d(cube.clone()),
                MeshMaterial3d(stair.clone()),
                Transform::from_xyz(10.2, y, z).with_scale(Vec3::new(3.0, 0.16, 0.75)),
                FixtureMarker { kind: "stairs" },
                Pickable::IGNORE,
            ));
        } else {
            cube_at(parent, cube, stair, 10.2, y, z, 3.0, 0.16, 0.75);
        }
    }
}

fn spawn_cord(
    parent: &mut ChildSpawnerCommands,
    cube: &Handle<Mesh>,
    pole: &Handle<Mesh>,
    cord: &Handle<StandardMaterial>,
) {
    parent.spawn((
        Mesh3d(pole.clone()),
        MeshMaterial3d(cord.clone()),
        Transform::from_xyz(0.0, 0.9, 5.65),
        FixtureMarker { kind: "cord" },
        Pickable::IGNORE,
    ));
    parent.spawn((
        Mesh3d(cube.clone()),
        MeshMaterial3d(cord.clone()),
        Transform::from_xyz(0.0, 1.55, 5.65).with_scale(Vec3::new(0.5, 0.06, 0.06)),
        Pickable::IGNORE,
    ));
}

/// A click on a station opens that room's work sheet.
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
