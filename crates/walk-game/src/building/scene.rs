//! The floor's content: the enclosed interior, its furniture and its people.
//!
//! One `FloorRoot` owns everything below. `furnish` builds the shell (walls, glazing, ceiling
//! and light coves, columns), the zone carpets, one station per room in its kind's shape with
//! its props, a figure at each station, the lift, the stairs, the andon cord and the planting —
//! and registers one collider for every solid it spawns, so the map the avatar is stopped by is
//! the geometry the player sees. Nothing here is a collision guess: the box added beside a desk
//! is the box drawn there.
//!
//! Every station body is pickable and carries `StationMarker`, which the inventory counts, so
//! the e2e spec proves the renderer spawned what the plan says.

use std::collections::HashMap;

use bevy::light::NotShadowCaster;
use bevy::prelude::*;

use crate::model::building::{Building, hex_to_srgb};
use crate::model::collision::{Aabb2, CollisionMap, WALL_THICKNESS};
use crate::model::layout::map_floor;
use crate::world::{ActiveFloor, Avatar, PendingFloor, RoomId, Selection};

use super::StationKind;
use super::materials::Art;
use super::plan_floor;

/// The storey's clear height to the underside of the ceiling.
pub const ROOM_HEIGHT: f32 = 3.45;
/// The ceiling slab's thickness.
const CEILING_THICKNESS: f32 = 0.12;
/// The glass curtain wall sits on the slab's south edge, inset by the wall thickness.
const GLASS_Z: f32 = 12.45;
/// Six ceiling lights per floor; the sun is the seventh light and the only shadow caster.
pub const FLOOR_LIGHTS: usize = 6;

/// One station's live marker: what the inventory publishes and the spec asserts.
#[derive(Component, Clone, Debug)]
pub struct StationMarker {
    pub room: String,
    pub kind: &'static str,
    pub label: String,
    pub zone: String,
    /// The zone's accent colour, the station's material tint (`#rrggbb`).
    pub colour: String,
    /// World x of the station's body (the inventory publishes it for the collision spec).
    pub x: f32,
    /// World z of the station's body.
    pub z: f32,
}

/// A live fixture marker: `lift`, `stairs` or `cord`.
#[derive(Component, Clone, Copy, Debug)]
pub struct FixtureMarker {
    pub kind: &'static str,
}

/// A figure standing at a station. The root entity sways; the inventory counts the markers.
#[derive(Component, Clone, Copy, Debug)]
pub struct FigureMarker {
    /// The sway's phase offset, so the floor's figures do not move in lockstep.
    pub phase: f32,
}

/// One floor's material lookups that depend on the building's palette.
struct FloorPalette {
    accents: HashMap<String, Handle<StandardMaterial>>,
}

fn accent_for<'a>(
    palette: &'a mut FloorPalette,
    materials: &mut Assets<StandardMaterial>,
    hex: &str,
) -> &'a Handle<StandardMaterial> {
    palette.accents.entry(hex.to_string()).or_insert_with(|| {
        let [r, g, b] = hex_to_srgb(hex).unwrap_or([0.6, 0.6, 0.6]);
        materials.add(StandardMaterial {
            base_color: Color::srgb(r, g, b),
            perceptual_roughness: 0.55,
            ..default()
        })
    })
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

fn mesh_at(
    parent: &mut ChildSpawnerCommands,
    mesh: &Handle<Mesh>,
    mat: &Handle<StandardMaterial>,
    x: f32,
    y: f32,
    z: f32,
    scale: Vec3,
) {
    parent.spawn((
        Mesh3d(mesh.clone()),
        MeshMaterial3d(mat.clone()),
        Transform::from_xyz(x, y, z).with_scale(scale),
        Pickable::IGNORE,
    ));
}

/// Registers a solid at the same plan position the caller just drew.
fn solid(colliders: &mut CollisionMap, cx: f32, cz: f32, w: f32, d: f32) {
    colliders.add(Aabb2::from_centre(cx, cz, w, d));
}

/// Furnish one floor under the caller's `FloorRoot` (local coordinates, y = 0 at the slab top).
#[allow(clippy::too_many_arguments)]
pub fn furnish(
    parent: &mut ChildSpawnerCommands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    art: &Art,
    building: &Building,
    level: u32,
    colliders: &mut CollisionMap,
) {
    let Some(plan) = plan_floor(building, level) else {
        return;
    };
    let cube = meshes.add(Cuboid::new(1.0, 1.0, 1.0));
    let sphere = meshes.add(Sphere::new(0.13));
    let cylinder = meshes.add(Cylinder::new(0.5, 1.0));
    let plane = meshes.add(Plane3d::default());
    let mut palette = FloorPalette {
        accents: HashMap::new(),
    };

    spawn_shell(parent, &cube, &plane, art, colliders);
    spawn_floor_finish(parent, &cube, art, building, level, &mut palette, materials);

    for station in &plan.stations {
        spawn_station(
            parent,
            &cube,
            &cylinder,
            art,
            &mut palette,
            materials,
            station,
        );
        solid(
            colliders,
            station.x,
            station.z + station_collider_offset(station.kind),
            station_collider_size(station.kind).0,
            station_collider_size(station.kind).1,
        );
    }

    for station in &plan.stations {
        spawn_figure(
            parent,
            &cube,
            &sphere,
            art,
            station.x + 0.74,
            station.z + 1.12,
            station.index + level as usize,
        );
    }

    spawn_lift(parent, &cube, art, colliders);
    spawn_stairs(parent, &cube, art, colliders);
    if plan.fixtures.cord {
        spawn_cord(parent, &cube, &cylinder, art, colliders);
    }
    spawn_plants(parent, &sphere, &cylinder, art, colliders);
}

/// The station's solid, in plan: the body plus the chairs in front of it.
pub fn station_collider_size(kind: StationKind) -> (f32, f32) {
    let (w, d) = kind.footprint();
    match kind {
        StationKind::Desk => (w + 0.15, d + 1.35),
        StationKind::Council => (w + 0.3, d + 1.9),
        StationKind::Board => (w + 0.1, d + 0.35),
        StationKind::Server => (w + 0.1, d + 0.1),
    }
}

/// Where the station's solid sits relative to the body's centre: the chairs are on the aisle
/// side, so the box shifts towards them for the seated kinds.
pub fn station_collider_offset(kind: StationKind) -> f32 {
    match kind {
        StationKind::Desk | StationKind::Council => 0.45,
        StationKind::Board => -0.1,
        StationKind::Server => 0.0,
    }
}

/// The shell: slab, three walls, the glass curtain wall, the ceiling and its light coves, the
/// columns and the skirting.
fn spawn_shell(
    parent: &mut ChildSpawnerCommands,
    cube: &Handle<Mesh>,
    plane: &Handle<Mesh>,
    art: &Art,
    colliders: &mut CollisionMap,
) {
    let half_h = ROOM_HEIGHT / 2.0;
    let slab_w = 32.0;
    let slab_d = 21.6;
    let slab_z = 1.8;

    // The slab under everything.
    cube_at(
        parent, cube, &art.floor, 0.0, -0.25, slab_z, slab_w, 0.5, slab_d,
    );

    // The three painted walls (north, west, east).
    cube_at(
        parent,
        cube,
        &art.wall,
        0.0,
        half_h,
        -9.0 + WALL_THICKNESS / 2.0,
        slab_w,
        ROOM_HEIGHT,
        WALL_THICKNESS,
    );
    for side in [-1.0, 1.0] {
        cube_at(
            parent,
            cube,
            &art.wall,
            side * (16.0 - WALL_THICKNESS / 2.0),
            half_h,
            slab_z,
            WALL_THICKNESS,
            ROOM_HEIGHT,
            slab_d,
        );
    }

    // Skirting along the three walls, and the wainscot panel above it.
    cube_at(
        parent,
        cube,
        &art.baseboard,
        0.0,
        0.07,
        -8.66,
        slab_w - 0.6,
        0.14,
        0.06,
    );
    cube_at(
        parent,
        cube,
        &art.wainscot,
        0.0,
        0.62,
        -8.64,
        slab_w - 0.6,
        1.0,
        0.07,
    );
    for side in [-1.0, 1.0] {
        cube_at(
            parent,
            cube,
            &art.baseboard,
            side * 15.66,
            0.07,
            slab_z,
            0.06,
            0.14,
            slab_d - 0.6,
        );
        cube_at(
            parent,
            cube,
            &art.wainscot,
            side * 15.64,
            0.62,
            slab_z,
            0.07,
            1.0,
            slab_d - 0.6,
        );
    }

    // The glass curtain wall: a continuous pane, a bottom rail and the mullions that break it.
    // The pane is a non-shadow-caster: a blended transparent surface in Bevy still casts an
    // opaque shadow, and a full-wall shadow would shut the sun out of the whole floor.
    parent.spawn((
        Mesh3d(cube.clone()),
        MeshMaterial3d(art.glass.clone()),
        Transform::from_xyz(0.0, ROOM_HEIGHT / 2.0 + 0.15, GLASS_Z).with_scale(Vec3::new(
            slab_w - 2.0 * WALL_THICKNESS,
            ROOM_HEIGHT - 0.3,
            0.05,
        )),
        Pickable::IGNORE,
        NotShadowCaster,
    ));
    cube_at(
        parent,
        cube,
        &art.mullion,
        0.0,
        0.08,
        GLASS_Z,
        slab_w - 2.0 * WALL_THICKNESS,
        0.16,
        0.2,
    );
    cube_at(
        parent,
        cube,
        &art.mullion,
        0.0,
        ROOM_HEIGHT - 0.06,
        GLASS_Z,
        slab_w - 2.0 * WALL_THICKNESS,
        0.12,
        0.2,
    );
    let mullions = 13;
    for index in 0..=mullions {
        let t = index as f32 / mullions as f32;
        let x = -(slab_w / 2.0 - WALL_THICKNESS) + t * (slab_w - 2.0 * WALL_THICKNESS);
        cube_at(
            parent,
            cube,
            &art.mullion,
            x,
            half_h + 0.15,
            GLASS_Z,
            0.1,
            ROOM_HEIGHT - 0.3,
            0.22,
        );
    }

    // The ceiling and its emissive coves.
    cube_at(
        parent,
        cube,
        &art.ceiling,
        0.0,
        ROOM_HEIGHT + CEILING_THICKNESS / 2.0,
        slab_z,
        slab_w,
        CEILING_THICKNESS,
        slab_d,
    );
    for z in [-6.2_f32, -1.2, 3.8] {
        cube_at(
            parent,
            cube,
            &art.cove,
            0.0,
            ROOM_HEIGHT - 0.03,
            z,
            25.0,
            0.04,
            0.16,
        );
    }
    for x in [-8.0_f32, 8.0] {
        cube_at(
            parent,
            cube,
            &art.cove,
            x,
            ROOM_HEIGHT - 0.03,
            slab_z,
            0.16,
            0.04,
            15.0,
        );
    }

    // The structural columns: one row near the glazing.
    for x in [-12.0_f32, -4.0, 4.0, 12.0] {
        cube_at(
            parent,
            cube,
            &art.concrete,
            x,
            half_h,
            9.0,
            0.56,
            ROOM_HEIGHT,
            0.56,
        );
        solid(colliders, x, 9.0, 0.62, 0.62);
    }

    // The ceiling's fixtures: the emissive coves above are the visible light; these are the
    // warm pools they cast. Six per floor, no shadows (the sun is the one shadow caster).
    for (x, z) in [
        (-8.0_f32, 5.0_f32),
        (0.0, 5.0),
        (8.0, 5.0),
        (-8.0, -4.5),
        (0.0, -4.5),
        (8.0, -4.5),
    ] {
        parent.spawn((
            PointLight {
                intensity: 7_000.0,
                range: 14.0,
                color: Color::srgb(1.0, 0.90, 0.78),
                shadow_maps_enabled: false,
                ..default()
            },
            Transform::from_xyz(x, ROOM_HEIGHT - 0.18, z),
        ));
    }

    // The city beyond the glass and the ground far below it, both unlit. The plane's base
    // geometry lies in XZ with its normal up, so the backdrop turns it to face the room.
    parent.spawn((
        Mesh3d(plane.clone()),
        MeshMaterial3d(art.city.clone()),
        Transform::from_xyz(0.0, 14.0, 160.0)
            .with_rotation(Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2))
            .with_scale(Vec3::new(260.0, 1.0, 130.0)),
        Pickable::IGNORE,
    ));
    parent.spawn((
        Mesh3d(plane.clone()),
        MeshMaterial3d(art.ground.clone()),
        Transform::from_xyz(0.0, -14.0, 70.0).with_scale(Vec3::new(400.0, 1.0, 200.0)),
        Pickable::IGNORE,
    ));
}

/// The floor finish: the zone carpets with their accent strips.
#[allow(clippy::too_many_arguments)]
fn spawn_floor_finish(
    parent: &mut ChildSpawnerCommands,
    cube: &Handle<Mesh>,
    art: &Art,
    building: &Building,
    level: u32,
    palette: &mut FloorPalette,
    materials: &mut Assets<StandardMaterial>,
) {
    let layout = map_floor(&building.rooms_on(level));
    for band in &layout.bands {
        let carpet = art.carpets.get(&band.zone).cloned().unwrap_or_else(|| {
            art.carpets
                .values()
                .next()
                .cloned()
                .unwrap_or_else(|| art.fabric.clone())
        });
        cube_at(
            parent,
            cube,
            &carpet,
            band.x + band.w / 2.0,
            0.012,
            band.z + band.d / 2.0,
            band.w,
            0.024,
            band.d,
        );
        let accent = building
            .zone(&band.zone)
            .map(|zone| zone.colour.clone())
            .unwrap_or_else(|| "#a5dabb".to_string());
        let accent = accent_for(palette, materials, &accent).clone();
        cube_at(
            parent,
            cube,
            &accent,
            band.x + band.w / 2.0,
            0.05,
            band.z + band.d + 0.12,
            band.w,
            0.05,
            0.18,
        );
    }
}

#[allow(clippy::too_many_arguments)]
fn spawn_station(
    parent: &mut ChildSpawnerCommands,
    cube: &Handle<Mesh>,
    cylinder: &Handle<Mesh>,
    art: &Art,
    palette: &mut FloorPalette,
    materials: &mut Assets<StandardMaterial>,
    station: &super::Station,
) {
    let (w, d) = station.kind.footprint();
    let x = station.x;
    let z = station.z;
    let accent = accent_for(palette, materials, &station.colour).clone();
    match station.kind {
        StationKind::Desk => {
            for dx in [-w * 0.4, w * 0.35] {
                for dz in [-d * 0.3, d * 0.3] {
                    cube_at(
                        parent,
                        cube,
                        &art.metal,
                        x + dx,
                        0.36,
                        z + dz,
                        0.07,
                        0.72,
                        0.07,
                    );
                }
            }
            spawn_body(parent, cube, &art.wood, station, x, 0.76, z, w, 0.06, d);
            // The monitor: stand, bezel, glowing screen.
            cube_at(
                parent,
                cube,
                &art.dark_metal,
                x,
                0.82,
                z - 0.16,
                0.09,
                0.08,
                0.09,
            );
            cube_at(
                parent,
                cube,
                &art.dark_metal,
                x,
                1.03,
                z - 0.2,
                0.66,
                0.42,
                0.04,
            );
            cube_at(
                parent,
                cube,
                &art.screen,
                x,
                1.03,
                z - 0.175,
                0.60,
                0.36,
                0.012,
            );
            // Keyboard, mouse, papers, mug.
            cube_at(
                parent,
                cube,
                &art.dark_metal,
                x,
                0.80,
                z + 0.12,
                0.44,
                0.02,
                0.16,
            );
            cube_at(
                parent,
                cube,
                &art.dark_metal,
                x + 0.3,
                0.80,
                z + 0.12,
                0.07,
                0.025,
                0.1,
            );
            cube_at(
                parent,
                cube,
                &art.paper,
                x + 0.52,
                0.80,
                z + 0.02,
                0.22,
                0.006,
                0.3,
            );
            mesh_at(
                parent,
                cylinder,
                &art.ceramic,
                x - 0.5,
                0.85,
                z + 0.16,
                Vec3::new(0.09, 0.1, 0.09),
            );
            spawn_chair(parent, cube, art, x, z + 0.62);
        }
        StationKind::Council => {
            for dx in [-w * 0.4, w * 0.4] {
                for dz in [-d * 0.32, d * 0.32] {
                    cube_at(
                        parent,
                        cube,
                        &art.metal,
                        x + dx,
                        0.35,
                        z + dz,
                        0.08,
                        0.7,
                        0.08,
                    );
                }
            }
            spawn_body(parent, cube, &art.wood, station, x, 0.72, z, w, 0.07, d);
            for j in 0..3 {
                cube_at(
                    parent,
                    cube,
                    &art.paper,
                    x - 0.72 + j as f32 * 0.58,
                    0.77,
                    z - 0.14,
                    0.36,
                    0.012,
                    0.28,
                );
            }
            cube_at(parent, cube, &accent, x, 0.765, z - 0.14, 0.5, 0.1, 0.34);
            spawn_chair(parent, cube, art, x - 0.8, z + 0.92);
            spawn_chair(parent, cube, art, x + 0.8, z + 0.92);
            spawn_chair(parent, cube, art, x, z - 0.92);
        }
        StationKind::Board => {
            spawn_body(
                parent,
                cube,
                &art.wood_dark,
                station,
                x,
                1.02,
                z - 0.2,
                1.9,
                1.78,
                0.2,
            );
            cube_at(parent, cube, &art.paper, x, 1.16, z - 0.085, 1.7, 1.5, 0.03);
            let teal = accent_for(palette, materials, "#93b7ae").clone();
            for j in 0..6 {
                let col = j % 3;
                let row = j / 3;
                let tint = if col == 0 {
                    &accent
                } else if j % 2 == 0 {
                    &teal
                } else {
                    &art.wood
                };
                cube_at(
                    parent,
                    cube,
                    tint,
                    x - 0.62 + col as f32 * 0.48,
                    0.78 + row as f32 * 0.46,
                    z - 0.055,
                    0.3,
                    0.26,
                    0.012,
                );
            }
            cube_at(parent, cube, &art.metal, x, 0.16, z - 0.12, 2.1, 0.06, 0.14);
            for j in 0..3 {
                mesh_at(
                    parent,
                    cylinder,
                    &art.dark_metal,
                    x - 0.3 + j as f32 * 0.12,
                    0.2,
                    z - 0.12,
                    Vec3::new(0.02, 0.1, 0.02),
                );
            }
        }
        StationKind::Server => {
            spawn_body(
                parent,
                cube,
                &art.dark_metal,
                station,
                x,
                1.19,
                z,
                1.36,
                2.38,
                0.94,
            );
            cube_at(
                parent,
                cube,
                &art.glass,
                x,
                1.19,
                z + 0.485,
                1.16,
                2.0,
                0.02,
            );
            for j in 0..7 {
                let y = 0.28 + j as f32 * 0.28;
                cube_at(parent, cube, &art.metal, x, y, z + 0.49, 1.08, 0.2, 0.03);
                let led = if (j + station.index).is_multiple_of(3) {
                    &art.led_green
                } else {
                    &art.led_amber
                };
                cube_at(parent, cube, led, x + 0.38, y, z + 0.51, 0.05, 0.05, 0.015);
                cube_at(parent, cube, led, x + 0.28, y, z + 0.51, 0.04, 0.04, 0.015);
            }
        }
    }
}

/// A task chair: seat, back, gas lift and a five-star base.
fn spawn_chair(parent: &mut ChildSpawnerCommands, cube: &Handle<Mesh>, art: &Art, x: f32, z: f32) {
    cube_at(parent, cube, &art.fabric, x, 0.46, z, 0.5, 0.09, 0.5);
    cube_at(
        parent,
        cube,
        &art.fabric,
        x,
        0.73,
        z + 0.23,
        0.5,
        0.56,
        0.08,
    );
    cube_at(parent, cube, &art.metal, x, 0.28, z, 0.06, 0.32, 0.06);
    cube_at(parent, cube, &art.dark_metal, x, 0.06, z, 0.56, 0.05, 0.1);
    cube_at(parent, cube, &art.dark_metal, x, 0.06, z, 0.1, 0.05, 0.56);
}

/// One figure: trousers, torso and arms in the tint, a head and hair, on a swaying root.
fn spawn_figure(
    parent: &mut ChildSpawnerCommands,
    cube: &Handle<Mesh>,
    sphere: &Handle<Mesh>,
    art: &Art,
    x: f32,
    z: f32,
    tint_index: usize,
) {
    let tint = art.tints[tint_index % art.tints.len()].clone();
    let skin = art.skin[tint_index % art.skin.len()].clone();
    let phase = (tint_index as f32 * 0.7).rem_euclid(std::f32::consts::TAU);
    parent
        .spawn((
            Transform::from_xyz(x, 0.0, z),
            Visibility::default(),
            FigureMarker { phase },
        ))
        .with_children(|figure| build_person(figure, cube, sphere, art, &tint, &skin));
}

/// The humanoid every person is built from: shoes, trousers, torso and arms, head and hair.
/// The player's avatar uses the same builder on its own root (world::scene::setup).
pub fn build_person(
    figure: &mut ChildSpawnerCommands,
    cube: &Handle<Mesh>,
    sphere: &Handle<Mesh>,
    art: &Art,
    tint: &Handle<StandardMaterial>,
    skin: &Handle<StandardMaterial>,
) {
    // Legs and shoes.
    for side in [-0.11_f32, 0.11] {
        cube_at(
            figure,
            cube,
            &art.trousers,
            side,
            0.42,
            0.0,
            0.17,
            0.84,
            0.2,
        );
        cube_at(
            figure,
            cube,
            &art.dark_metal,
            side,
            0.04,
            0.06,
            0.17,
            0.08,
            0.28,
        );
    }
    // Torso and arms.
    cube_at(figure, cube, tint, 0.0, 1.1, 0.0, 0.44, 0.56, 0.26);
    for side in [-0.3_f32, 0.3] {
        cube_at(figure, cube, tint, side, 1.08, 0.0, 0.12, 0.56, 0.15);
        cube_at(figure, cube, skin, side, 0.79, 0.0, 0.1, 0.1, 0.11);
    }
    // Head and hair.
    mesh_at(figure, sphere, skin, 0.0, 1.52, 0.0, Vec3::splat(0.95));
    mesh_at(
        figure,
        sphere,
        &art.hair,
        0.0,
        1.56,
        -0.01,
        Vec3::new(1.0, 0.75, 1.0),
    );
}

fn spawn_lift(
    parent: &mut ChildSpawnerCommands,
    cube: &Handle<Mesh>,
    art: &Art,
    colliders: &mut CollisionMap,
) {
    parent
        .spawn((
            Mesh3d(cube.clone()),
            MeshMaterial3d(art.metal.clone()),
            Transform::from_xyz(5.7, 0.03, 3.335).with_scale(Vec3::new(3.4, 0.06, 3.57)),
            FixtureMarker { kind: "lift" },
        ))
        .observe(on_lift_click);
    for (x, z) in [(4.05, 1.65), (7.35, 1.65), (4.05, 5.02), (7.35, 5.02)] {
        cube_at(parent, cube, &art.mullion, x, 1.3, z, 0.14, 2.6, 0.14);
        solid(colliders, x, z, 0.24, 0.24);
    }
    // The call panel on the south-east post, with its lit button.
    cube_at(
        parent,
        cube,
        &art.dark_metal,
        7.35,
        1.15,
        5.12,
        0.12,
        0.28,
        0.1,
    );
    cube_at(parent, cube, &art.cove, 7.35, 1.2, 5.18, 0.06, 0.06, 0.02);
}

fn spawn_stairs(
    parent: &mut ChildSpawnerCommands,
    cube: &Handle<Mesh>,
    art: &Art,
    colliders: &mut CollisionMap,
) {
    for step in 0..10 {
        let z = 4.4 - step as f32 * 0.75;
        let y = 0.08 + step as f32 * 0.16;
        if step == 0 {
            // The marked flight: the inventory's `stairs` fixture is the renderer's own step.
            parent.spawn((
                Mesh3d(cube.clone()),
                MeshMaterial3d(art.wood_dark.clone()),
                Transform::from_xyz(10.2, y, z).with_scale(Vec3::new(3.0, 0.16, 0.75)),
                FixtureMarker { kind: "stairs" },
                Pickable::IGNORE,
            ));
        } else {
            cube_at(parent, cube, &art.wood_dark, 10.2, y, z, 3.0, 0.16, 0.75);
        }
    }
    // The stair well's solid: the whole run, so the avatar cannot climb through it.
    solid(colliders, 10.2, 1.4, 3.1, 7.4);
    // A handrail along the run.
    for step in 0..5 {
        let z = 4.2 - step as f32 * 1.5;
        let y = 0.9 + step as f32 * 0.32;
        cube_at(parent, cube, &art.metal, 8.72, y + 0.45, z, 0.05, 0.9, 0.05);
    }
    let rail = 6.25;
    let pitch = (0.16_f32 / 0.75).atan();
    parent.spawn((
        Mesh3d(cube.clone()),
        MeshMaterial3d(art.metal.clone()),
        Transform::from_xyz(8.72, 1.55, 2.0)
            .with_rotation(Quat::from_rotation_x(-pitch))
            .with_scale(Vec3::new(0.06, 0.06, rail)),
        Pickable::IGNORE,
    ));
}

fn spawn_cord(
    parent: &mut ChildSpawnerCommands,
    cube: &Handle<Mesh>,
    cylinder: &Handle<Mesh>,
    art: &Art,
    colliders: &mut CollisionMap,
) {
    mesh_at(
        parent,
        cylinder,
        &art.accent_red,
        0.0,
        0.9,
        5.65,
        Vec3::new(0.06, 1.8, 0.06),
    );
    parent.spawn((
        Mesh3d(cube.clone()),
        MeshMaterial3d(art.accent_red.clone()),
        Transform::from_xyz(0.0, 1.72, 5.65).with_scale(Vec3::new(0.5, 0.06, 0.06)),
        FixtureMarker { kind: "cord" },
        Pickable::IGNORE,
    ));
    solid(colliders, 0.0, 5.65, 0.2, 0.2);
}

fn spawn_plants(
    parent: &mut ChildSpawnerCommands,
    sphere: &Handle<Mesh>,
    cylinder: &Handle<Mesh>,
    art: &Art,
    colliders: &mut CollisionMap,
) {
    for (x, z) in [(-13.4_f32, 6.4), (-5.4, 6.4), (5.4, 6.4), (13.4, 6.4)] {
        mesh_at(
            parent,
            cylinder,
            &art.ceramic,
            x,
            0.24,
            z,
            Vec3::new(0.46, 0.48, 0.46),
        );
        // The trunk and a dense crown that starts at the pot's rim, not floating above it.
        mesh_at(
            parent,
            cylinder,
            &art.plant,
            x,
            0.82,
            z,
            Vec3::new(0.09, 1.2, 0.09),
        );
        for (dx, dy, dz, s) in [
            (0.0_f32, 1.02_f32, 0.0_f32, 0.9_f32),
            (0.24, 1.16, 0.08, 0.7),
            (-0.22, 1.1, -0.1, 0.66),
            (0.08, 1.34, -0.04, 0.6),
            (-0.1, 1.44, 0.12, 0.52),
        ] {
            mesh_at(
                parent,
                sphere,
                &art.plant,
                x + dx,
                0.42 + dy,
                z + dz,
                Vec3::splat(s),
            );
        }
        solid(colliders, x, z, 0.55, 0.55);
    }
}

/// The pickable station body: the room's sheet subject and the inventory's row.
#[allow(clippy::too_many_arguments)]
fn spawn_body(
    parent: &mut ChildSpawnerCommands,
    cube: &Handle<Mesh>,
    mat: &Handle<StandardMaterial>,
    station: &super::Station,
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
                x,
                z,
            },
        ))
        .observe(on_room_click);
}

/// The figures' idle sway: a small yaw around each root, phase-offset per figure.
pub fn sway_figures(
    time: Res<Time>,
    mut figures: Query<(&mut Transform, &FigureMarker), Without<Avatar>>,
) {
    let t = time.elapsed_secs();
    for (mut transform, figure) in &mut figures {
        transform.rotation = Quat::from_rotation_y((t * 0.35 + figure.phase).sin() * 0.10);
    }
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
