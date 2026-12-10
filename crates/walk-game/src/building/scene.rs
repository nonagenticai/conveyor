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

use crate::destinations::plugin::PendingStationDestination;
use crate::model::building::ZoneFilter;
use crate::model::building::{Building, hex_to_srgb};
use crate::model::collision::{
    Aabb2, COLLEAGUE_RADIUS, CharacterBody, CollisionMap, WALL_THICKNESS,
};
use crate::model::layout::map_floor;
use crate::model::picking::{HoverTarget, Spot, highlighted_spot, tooltip_text};
use crate::model::seating::{
    PlayerSeat, PlayerSeatPhase, SEATED_DROP, SeatAssignment, SeatCandidate, seat_plan,
};
use crate::model::simulation::{Press, Presses, WallClock, WorkCycle};
use crate::model::traversal::{
    LIFT_BACK, LIFT_DOOR, LIFT_LEAF_DEPTH, LIFT_WIDTH, LIFT_X, Mouth, STAIR_BOTTOM, STAIR_LEFT,
    STAIR_RIGHT, STAIR_RISER, STAIR_STEPS, STAIR_TOP, STAIR_TREAD, StairLinks, floor_base,
};
use crate::ui::render::focus::UiKey;
use crate::world::character::DemoModel;
use crate::world::travel::Travel;
use crate::world::{ActiveFloor, Avatar, FloorRoot, RoomId, Selection, WorldPrompt};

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
/// A pointer-selected colleague remains available while the player stands within this distance.
pub(crate) const COLLEAGUE_CONTEXT_RANGE: f32 = 3.5;
const DEVICE_RANGE: f32 = 4.5;

/// One station's live marker: what the inventory publishes and the spec asserts.
#[derive(Component, Clone, Debug)]
pub struct StationMarker {
    pub room: String,
    pub kind: &'static str,
    pub label: String,
    pub zone: String,
    /// The zone's accent colour, the station's material tint (`#rrggbb`).
    pub colour: String,
    pub destination: Option<&'static str>,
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
#[derive(Component, Clone, Debug)]
pub struct FigureMarker {
    /// The sway's phase offset, so the floor's figures do not move in lockstep.
    pub phase: f32,
    pub level: u32,
    pub room: String,
    pub workstation: String,
    pub name: String,
    pub role: String,
    pub task: String,
    pub maya: bool,
}

/// A separate launch target on the station, such as a monitor or board face.
#[derive(Component)]
pub(crate) struct WorkstationDevice {
    pub room: String,
    /// The device's name: its station's label, what the hover tooltip shows (#2147
    /// G1970.P4.1).
    pub name: String,
    pub probe: Vec3,
}

/// A colleague's seat occupancy: the deterministic plan from `model::seating` plus the live
/// sit blend. Only desk stations carry it; every other figure keeps the standing behaviour.
#[derive(Component)]
pub(crate) struct SeatedAgent {
    pub assignment: SeatAssignment,
    /// The current sit height, blended toward `SEATED_DROP` while seated and back to 0
    /// otherwise; the figure's local y is `-drop`.
    pub drop: f32,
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
    // The materials carry normal maps, and Bevy's PBR fragment shader only samples one when the
    // mesh has a tangent attribute — the whole normal-mapping block is gated on VERTEX_TANGENTS
    // (bevy_pbr 0.20.1 `pbr_fragment.wesl`). Bevy's primitive generators do not write tangents,
    // so they are generated here, once per primitive, before any station uses it.
    let mut add = |primitive: Mesh| {
        let handle = meshes.add(primitive);
        if let Some(mut mesh) = meshes.get_mut(&handle) {
            // Every primitive the game builds has UVs, so this only fails on a degenerate mesh;
            // failing loudly beats shipping a silently flat surface.
            mesh.generate_tangents()
                .expect("a primitive with UVs must generate tangents");
        }
        handle
    };
    let cube = add(Cuboid::new(1.0, 1.0, 1.0).into());
    let sphere = add(Sphere::new(0.13).into());
    let cylinder = add(Cylinder::new(0.5, 1.0).into());
    let plane = add(Plane3d::default().into());
    let mut palette = FloorPalette {
        accents: HashMap::new(),
    };

    spawn_shell(
        parent,
        &cube,
        &plane,
        art,
        colliders,
        level,
        &building.stairs,
    );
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

    // The seat plan is derived once from the station list — desk stations in layout order,
    // each one's own figure as its seated agent — and spawn_figure attaches each assignment
    // to the figure spawned for that station. No randomness, no per-frame work.
    let candidates: Vec<SeatCandidate> = plan
        .stations
        .iter()
        .map(|station| SeatCandidate {
            desk: station.kind == StationKind::Desk,
            x: station.x,
            z: station.z,
        })
        .collect();
    let seats = seat_plan(&candidates);
    for (index, station) in plan.stations.iter().enumerate() {
        spawn_figure(parent, station, level, index, seats[index].clone());
    }

    spawn_lift(parent, &cube, art, colliders, level);
    spawn_stair_landing(
        parent,
        &cube,
        art,
        colliders,
        building.stairs.flight(level, Mouth::Lower).is_some(),
    );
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
    level: u32,
    stairs: &StairLinks,
) {
    let half_h = ROOM_HEIGHT / 2.0;
    let slab_w = 32.0;
    let slab_d = 21.6;
    let slab_z = 1.8;

    // The slab under everything.
    slab(
        parent,
        cube,
        &art.floor,
        -0.25,
        0.5,
        stairs.flight(level, Mouth::Upper).is_some(),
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
    slab(
        parent,
        cube,
        &art.ceiling,
        ROOM_HEIGHT + CEILING_THICKNESS / 2.0,
        CEILING_THICKNESS,
        stairs.flight(level, Mouth::Lower).is_some(),
    );
    for z in [-6.2_f32, -1.2, 3.8] {
        cube_at(
            parent,
            cube,
            &art.cove,
            -1.8,
            ROOM_HEIGHT - 0.03,
            z,
            20.0,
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

/// Draw the slab around the same opening the movement controller uses.
fn slab(
    parent: &mut ChildSpawnerCommands,
    cube: &Handle<Mesh>,
    material: &Handle<StandardMaterial>,
    y: f32,
    thickness: f32,
    opening: bool,
) {
    let lift_left = LIFT_X - LIFT_WIDTH / 2.0;
    let lift_right = LIFT_X + LIFT_WIDTH / 2.0;
    for (left, right, cutout) in [
        (-16.0, lift_left, None),
        (lift_left, lift_right, Some((LIFT_BACK, LIFT_DOOR))),
        (lift_right, STAIR_LEFT, None),
        (
            STAIR_LEFT,
            STAIR_RIGHT,
            opening.then_some((STAIR_BOTTOM, STAIR_TOP)),
        ),
        (STAIR_RIGHT, 16.0, None),
    ] {
        let gaps = cutout.map_or([(-9.0, 12.6), (0.0, 0.0)], |(north, south)| {
            [(-9.0, north), (south, 12.6)]
        });
        for (north, south) in gaps.into_iter().filter(|(north, south)| north < south) {
            cube_at(
                parent,
                cube,
                material,
                (left + right) / 2.0,
                y,
                (north + south) / 2.0,
                right - left,
                thickness,
                south - north,
            );
        }
    }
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
        // Each band owns a clone of its zone's carpet material, so the zone filter can dim one
        // band without touching the shared art handle every other band and floor reads (#2147
        // G1970.P2.2). The clone is per band at furnish time, never in `build_art`, so the art
        // inventory still counts the palette's carpets and not the floor's copies.
        let own = {
            let base = materials.get(&carpet).map(|shared| shared.base_color);
            match base {
                Some(base) => materials.add(StandardMaterial {
                    base_color: base,
                    ..default()
                }),
                None => carpet.clone(),
            }
        };
        let tint = materials.get(&own).map(|material| material.base_color);
        parent.spawn((
            Mesh3d(cube.clone()),
            MeshMaterial3d(own),
            Transform::from_xyz(band.x + band.w / 2.0, 0.012, band.z + band.d / 2.0)
                .with_scale(Vec3::new(band.w, 0.024, band.d)),
            Pickable::IGNORE,
            ZoneCarpet {
                zone: band.zone.clone(),
                // The band's own colour in the space the filter writes back — linear, so the
                // dim multiplies components that mean the same thing on both sides.
                colour: match tint {
                    Some(tint) => {
                        let lin = tint.to_linear();
                        [lin.red, lin.green, lin.blue, lin.alpha]
                    }
                    None => [0.0, 0.0, 0.0, 1.0],
                },
            },
        ));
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
            parent
                .spawn((
                    Transform::from_xyz(x, 0.79, z - 0.14),
                    Visibility::default(),
                    DemoModel::Monitor,
                    WorkstationDevice {
                        room: station.room.clone(),
                        name: station.label.clone(),
                        probe: Vec3::new(0.0, 0.27, 0.0),
                    },
                ))
                .observe(on_device_click)
                .observe(on_device_hover)
                .observe(on_hover_out);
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
            cube_at(
                parent,
                cube,
                &art.dark_metal,
                x,
                0.87,
                z - 0.17,
                0.64,
                0.24,
                0.15,
            );
            spawn_device(
                parent,
                cube,
                &art.screen,
                station,
                Vec3::new(x, 0.88, z - 0.085),
                Vec3::new(0.54, 0.17, 0.026),
            );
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
            spawn_device(
                parent,
                cube,
                &art.paper,
                station,
                Vec3::new(x, 1.16, z - 0.085),
                Vec3::new(1.7, 1.5, 0.03),
            );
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
            spawn_device(
                parent,
                cube,
                &art.screen,
                station,
                Vec3::new(x - 0.11, 1.69, z + 0.527),
                Vec3::new(0.61, 0.14, 0.026),
            );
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

pub(crate) fn colleague_body(station: &super::Station) -> CharacterBody {
    CharacterBody {
        // Beside the desk, not in front of it. The old approach point (+1.55 on the aisle
        // side) stood the figure between the camera and the monitor, so its silhouette
        // covered the monitor's projected point: a click aimed at the workstation landed
        // on the colleague and the destination never opened (#1970 WALK-STATIONS.1, measured
        // at both a 0.6 m and a 2.5 m strafe). At this offset the sight line to the monitor
        // clears the figure from the aisle side; a seated colleague still takes the chair.
        x: station.x + 1.35,
        z: station.z + 0.55,
        radius: COLLEAGUE_RADIUS,
    }
}

/// A colleague at an approach point beside the station. A desk station's figure carries its
/// seat assignment and lives out the occupancy machine; every other figure just stands.
fn spawn_figure(
    parent: &mut ChildSpawnerCommands,
    station: &super::Station,
    level: u32,
    index: usize,
    seat: Option<SeatAssignment>,
) {
    let maya = index.is_multiple_of(2);
    let body = colleague_body(station);
    let mut figure = parent.spawn((
        Transform::from_xyz(body.x, 0.0, body.z)
            .with_rotation(Quat::from_rotation_y(std::f32::consts::PI)),
        Visibility::default(),
        FigureMarker {
            phase: index as f32 * 0.71,
            level,
            room: station.room.clone(),
            workstation: station.label.clone(),
            name: station.agent.clone(),
            role: station.role.clone(),
            task: station.task.clone(),
            maya,
        },
        if maya {
            DemoModel::Maya
        } else {
            DemoModel::Sam
        },
    ));
    figure
        .observe(on_colleague_click)
        .observe(on_colleague_hover)
        .observe(on_hover_out);
    if let Some(assignment) = seat {
        figure.insert(SeatedAgent {
            assignment,
            drop: 0.0,
        });
    }
}

#[derive(Component)]
pub(crate) struct LiftCar(u32);

#[derive(Component)]
pub(crate) struct LiftDoor {
    side: f32,
    level: u32,
}

fn spawn_lift(
    parent: &mut ChildSpawnerCommands,
    cube: &Handle<Mesh>,
    art: &Art,
    colliders: &mut CollisionMap,
    level: u32,
) {
    let depth = LIFT_DOOR - LIFT_BACK;
    let centre_z = (LIFT_BACK + LIFT_DOOR) / 2.0;
    let half_width = LIFT_WIDTH / 2.0;
    parent
        .spawn((
            Mesh3d(cube.clone()),
            MeshMaterial3d(art.cove.clone()),
            Transform::from_xyz(LIFT_X + half_width + 0.12, 1.25, LIFT_DOOR + 0.05)
                .with_scale(Vec3::new(0.23, 0.42, 0.13)),
            FixtureMarker { kind: "lift" },
        ))
        .observe(on_lift_click);
    for side in [-1.0, 1.0] {
        let x = LIFT_X + side * half_width;
        cube_at(
            parent,
            cube,
            &art.dark_metal,
            x,
            1.39,
            LIFT_DOOR,
            0.20,
            2.78,
            0.24,
        );
        solid(colliders, x, centre_z, 0.12, depth);
    }
    solid(colliders, LIFT_X, LIFT_BACK, LIFT_WIDTH, 0.12);
    cube_at(
        parent,
        cube,
        &art.dark_metal,
        LIFT_X,
        2.7,
        LIFT_DOOR,
        LIFT_WIDTH,
        0.26,
        0.24,
    );
    cube_at(
        parent,
        cube,
        &art.cove,
        LIFT_X,
        2.71,
        LIFT_DOOR + 0.14,
        0.72,
        0.08,
        0.04,
    );
    parent
        .spawn((Transform::default(), Visibility::default(), LiftCar(level)))
        .with_children(|car| {
            cube_at(
                car, cube, &art.wood, LIFT_X, 0.015, centre_z, LIFT_WIDTH, 0.025, depth,
            );
            cube_at(
                car,
                cube,
                &art.wainscot,
                LIFT_X,
                1.3,
                LIFT_BACK,
                LIFT_WIDTH,
                2.6,
                0.13,
            );
            cube_at(
                car,
                cube,
                &art.ceiling,
                LIFT_X,
                2.62,
                centre_z,
                LIFT_WIDTH,
                0.12,
                depth,
            );
            cube_at(
                car, cube, &art.cove, LIFT_X, 2.55, centre_z, 1.75, 0.035, 0.48,
            );
            cube_at(
                car,
                cube,
                &art.mullion,
                LIFT_X,
                0.98,
                LIFT_BACK + 0.15,
                2.3,
                0.04,
                0.08,
            );
            for side in [-1.0, 1.0] {
                cube_at(
                    car,
                    cube,
                    &art.wood_dark,
                    LIFT_X + side * half_width,
                    1.35,
                    centre_z,
                    0.12,
                    2.6,
                    depth,
                );
                car.spawn((
                    Mesh3d(cube.clone()),
                    MeshMaterial3d(art.metal.clone()),
                    Transform::from_xyz(LIFT_X + side * half_width / 2.0, 1.3, LIFT_DOOR)
                        .with_scale(Vec3::new(half_width, 2.59, LIFT_LEAF_DEPTH)),
                    LiftDoor { side, level },
                    Pickable::IGNORE,
                ));
            }
            car.spawn((
                Mesh3d(cube.clone()),
                MeshMaterial3d(art.cove.clone()),
                Transform::from_xyz(LIFT_X + 1.31, 1.24, LIFT_DOOR - 0.65)
                    .with_scale(Vec3::new(0.05, 0.47, 0.27)),
            ))
            .observe(on_lift_panel_click);
        });
}

pub(crate) fn animate_lift(
    active: Res<ActiveFloor>,
    travel: Res<Travel>,
    mut car: Query<(&LiftCar, &mut Transform, &mut Visibility), Without<LiftDoor>>,
    mut doors: Query<(&LiftDoor, &mut Transform), Without<LiftCar>>,
) {
    for (part, mut transform, mut visibility) in &mut car {
        transform.translation.y = if part.0 == active.level {
            travel.lift.car_offset
        } else {
            0.0
        };
        *visibility = if part.0 != active.level && travel.lift.locks_movement() {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        };
    }
    for (door, mut transform) in &mut doors {
        let open = if door.level == active.level {
            travel.lift.doors
        } else {
            0.0
        };
        transform.translation.x = LIFT_X + door.side * (LIFT_WIDTH / 4.0 + LIFT_WIDTH / 2.0 * open);
    }
}

fn spawn_stair_landing(
    parent: &mut ChildSpawnerCommands,
    cube: &Handle<Mesh>,
    art: &Art,
    colliders: &mut CollisionMap,
    has_north_flight: bool,
) {
    let width = STAIR_RIGHT - STAIR_LEFT;
    let mid_x = (STAIR_LEFT + STAIR_RIGHT) / 2.0;
    parent.spawn((
        Mesh3d(cube.clone()),
        MeshMaterial3d(art.cove.clone()),
        Transform::from_xyz(mid_x, 0.025, STAIR_TOP + 0.08)
            .with_scale(Vec3::new(width, 0.035, 0.11)),
        FixtureMarker { kind: "stairs" },
        Pickable::IGNORE,
    ));
    for x in [STAIR_LEFT, STAIR_RIGHT] {
        let mid_z = (STAIR_BOTTOM + STAIR_TOP) / 2.0;
        solid(colliders, x, mid_z, 0.12, STAIR_TOP - STAIR_BOTTOM);
        cube_at(
            parent,
            cube,
            &art.mullion,
            x,
            1.08,
            mid_z,
            0.07,
            0.065,
            STAIR_TOP - STAIR_BOTTOM,
        );
        for z in [STAIR_BOTTOM, mid_z, STAIR_TOP] {
            cube_at(parent, cube, &art.mullion, x, 0.52, z, 0.05, 1.04, 0.05);
        }
    }
    if !has_north_flight {
        // Close off a north landing without a flight.
        solid(colliders, mid_x, STAIR_BOTTOM, width, 0.12);
        cube_at(
            parent,
            cube,
            &art.mullion,
            mid_x,
            1.04,
            STAIR_BOTTOM,
            width,
            0.07,
            0.065,
        );
        for x in [STAIR_LEFT, mid_x, STAIR_RIGHT] {
            cube_at(
                parent,
                cube,
                &art.mullion,
                x,
                0.50,
                STAIR_BOTTOM,
                0.055,
                1.0,
                0.055,
            );
        }
    }
}

/// Flights live independently of the adjacent furnished floors so a preview can never duplicate them.
pub(crate) fn spawn_stair_flights(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    art: &Art,
    stairs: &StairLinks,
) {
    let cube = meshes.add(Cuboid::new(1.0, 1.0, 1.0));
    let mid_x = (STAIR_LEFT + STAIR_RIGHT) / 2.0;
    let width = STAIR_RIGHT - STAIR_LEFT;
    let run = STAIR_TOP - STAIR_BOTTOM;
    let angle = -crate::model::traversal::STOREY_HEIGHT.atan2(run);
    for flight in
        (0..crate::model::building::LEVELS).filter_map(|level| stairs.flight(level, Mouth::Upper))
    {
        let base = floor_base(flight.lower());
        commands
            .spawn((Transform::from_xyz(0.0, base, 0.0), Visibility::default()))
            .with_children(|flight| {
                for step in 0..STAIR_STEPS {
                    let t = step as f32 + 0.5;
                    let top = t * STAIR_RISER;
                    let z = STAIR_BOTTOM + t * STAIR_TREAD;
                    cube_at(
                        flight,
                        &cube,
                        &art.concrete,
                        mid_x,
                        top - 0.13,
                        z,
                        width,
                        0.26,
                        STAIR_TREAD + 0.005,
                    );
                    cube_at(
                        flight,
                        &cube,
                        &art.metal,
                        mid_x,
                        top + 0.012,
                        z - STAIR_TREAD * 0.43,
                        width - 0.06,
                        0.023,
                        0.035,
                    );
                }
                for x in [STAIR_LEFT + 0.10, STAIR_RIGHT - 0.10] {
                    for step in [0.0, 5.0, 10.0, 15.0, 20.0] {
                        cube_at(
                            flight,
                            &cube,
                            &art.dark_metal,
                            x,
                            step * STAIR_RISER + 0.5,
                            STAIR_BOTTOM + step * STAIR_TREAD,
                            0.055,
                            1.0,
                            0.055,
                        );
                    }
                    flight.spawn((
                        Mesh3d(cube.clone()),
                        MeshMaterial3d(art.metal.clone()),
                        Transform::from_xyz(
                            x,
                            1.0 + crate::model::traversal::STOREY_HEIGHT / 2.0,
                            (STAIR_BOTTOM + STAIR_TOP) / 2.0,
                        )
                        .with_rotation(Quat::from_rotation_x(angle))
                        .with_scale(Vec3::new(
                            0.08,
                            0.065,
                            run.hypot(crate::model::traversal::STOREY_HEIGHT),
                        )),
                        Pickable::IGNORE,
                    ));
                }
            });
    }
}

pub(crate) const CORD_POSITION: Vec2 = Vec2::new(0.0, 5.65);

pub(crate) fn near_andon_cord(position: Vec3) -> bool {
    position.xz().distance(CORD_POSITION) <= 1.65
}

fn spawn_cord(
    parent: &mut ChildSpawnerCommands,
    cube: &Handle<Mesh>,
    cylinder: &Handle<Mesh>,
    art: &Art,
    colliders: &mut CollisionMap,
) {
    for (mesh, y, scale) in [
        (cylinder, 0.9, Vec3::new(0.06, 1.8, 0.06)),
        (cube, 1.72, Vec3::new(0.5, 0.12, 0.08)),
    ] {
        let mut handle = parent.spawn((
            Mesh3d(mesh.clone()),
            MeshMaterial3d(art.accent_red.clone()),
            Transform::from_xyz(CORD_POSITION.x, y, CORD_POSITION.y).with_scale(scale),
        ));
        handle.observe(on_cord_click);
        if mesh == cube {
            handle.insert(FixtureMarker { kind: "cord" });
        }
    }
    solid(colliders, CORD_POSITION.x, CORD_POSITION.y, 0.2, 0.2);
}

fn on_cord_click(
    mut click: On<PointerClick>,
    active: Res<ActiveFloor>,
    roots: Query<&crate::world::FloorRoot>,
    parents: Query<&ChildOf>,
    avatar: Query<&Transform, With<Avatar>>,
    mut panel: ResMut<crate::shell::andon::AndonPanelState>,
) {
    if let Ok(avatar) = avatar.single()
        && let Ok(parent) = parents.get(click.entity)
        && roots
            .get(parent.parent())
            .is_ok_and(|root| root.level == active.level)
        && near_andon_cord(avatar.translation)
    {
        panel.requested = true;
    }
    click.propagate(false);
}

fn on_lift_panel_click(
    mut click: On<PointerClick>,
    mut panel: ResMut<crate::shell::lift_panel::LiftPanelState>,
) {
    panel.requested = true;
    click.propagate(false);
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
                destination: super::workstations::destination(&station.room),
                x,
                z,
            },
        ))
        .observe(on_room_click);
}

fn spawn_device(
    parent: &mut ChildSpawnerCommands,
    mesh: &Handle<Mesh>,
    material: &Handle<StandardMaterial>,
    station: &super::Station,
    position: Vec3,
    size: Vec3,
) {
    parent
        .spawn((
            Mesh3d(mesh.clone()),
            MeshMaterial3d(material.clone()),
            Transform::from_translation(position).with_scale(size),
            WorkstationDevice {
                room: station.room.clone(),
                name: station.label.clone(),
                probe: Vec3::ZERO,
            },
        ))
        .observe(on_device_click)
        .observe(on_device_hover)
        .observe(on_hover_out);
}

/// Turn toward the player during a conversation and settle back toward the desk.
pub(crate) fn sway_figures(
    time: Res<Time>,
    prompt: Res<WorldPrompt>,
    avatar: Query<&Transform, With<Avatar>>,
    mut figures: Query<(Entity, &mut Transform), (With<FigureMarker>, Without<Avatar>)>,
) {
    let Ok(avatar) = avatar.single() else { return };
    let blend = 1.0 - (-8.0 * time.delta_secs()).exp();
    for (entity, mut transform) in &mut figures {
        let delta = avatar.translation - transform.translation;
        let yaw = if prompt.speaking == Some(entity) {
            delta.x.atan2(delta.z)
        } else {
            std::f32::consts::PI
        };
        transform.rotation = transform.rotation.slerp(Quat::from_rotation_y(yaw), blend);
    }
}

/// Drive every seated colleague through its assignment: the walk from the station to the
/// chair, the sit, and the walk home after a release. Only the active floor's figures move —
/// the collision map is the active floor's, so a preview floor's figures would slide through
/// the wrong geometry. The sit height blends toward `SEATED_DROP` (the lowered, frozen stance:
/// neither rig carries a sitting clip — see `model::seating`); the rotation stays with
/// `sway_figures`, whose resting yaw already faces the desk.
pub(crate) fn update_seating(
    time: Res<Time>,
    active: Res<ActiveFloor>,
    colliders: Res<CollisionMap>,
    mut figures: Query<(&FigureMarker, &mut Transform, &mut SeatedAgent), Without<Avatar>>,
) {
    let dt = time.delta_secs().min(0.1);
    let blend = 1.0 - (-8.0 * dt).exp();
    for (figure, mut transform, mut seated) in &mut figures {
        if figure.level != active.level {
            continue;
        }
        let mut position = Vec2::new(transform.translation.x, transform.translation.z);
        seated.assignment.advance(&mut position, &colliders, dt);
        transform.translation.x = position.x;
        transform.translation.z = position.y;
        let target = if seated.assignment.seated() {
            SEATED_DROP
        } else {
            0.0
        };
        seated.drop += (target - seated.drop) * blend;
        transform.translation.y = -seated.drop;
    }
}

/// The floor's wall clock: one fixed step per simulation tick (#2147 G1970.P4.2). The clock
/// accumulates only through the fixed loop — a stalled frame adds nothing it did not simulate —
/// and the HUD's keyed `hud.clock` line reads it, so the floor's time is one fact the whole
/// game shares, rendered game and native replay alike.
pub(crate) fn tick_wall_clock(mut clock: ResMut<WallClock>) {
    clock.tick();
}

/// Advance every colleague's work cycle against the floor's clock (#2147 G1970.P4.2): the
/// decision is the model's — [`crate::model::seating::advance_paces`] flips each pace at the
/// clock's boundaries — and this system only hands it the cycles the floor's figures carry.
/// No renderer work: the pace is model state the native suite drives, and the keyed `hud.clock`
/// line is the scenario's honest visible surface.
pub(crate) fn advance_colleague_paces(
    clock: Res<WallClock>,
    mut figures: Query<&mut SeatedAgent, Without<Avatar>>,
) {
    let mut paces: Vec<&mut WorkCycle> = figures
        .iter_mut()
        .map(|seated| &mut seated.assignment.pace)
        .collect();
    crate::model::seating::advance_paces(&mut paces, &clock);
}

/// One zone carpet band on the floor finish, tagged with the zone it wears and its own undimmed
/// colour, so [`apply_zone_filter`] can paint the filter's decision onto the room the player is
/// standing in (#2147 G1970.P2.2). The colour is the band's material's own `base_color` at
/// furnish time — the dim is a function of this, never of a guess.
#[derive(Component, Clone, Debug)]
pub struct ZoneCarpet {
    pub zone: String,
    /// The band's undimmed `base_color`, as RGBA components.
    pub colour: [f32; 4],
}

/// How far a dimmed band is pulled down from its own colour. The floor is never dark everywhere
/// and never half-lit: [`ZoneFilter::dims`] is the exact complement of its highlights.
pub(crate) const CARPET_DIM: f32 = 0.34;

/// The carpet colour the filter asks for: the band's own colour when its zone is highlighted,
/// and that colour pulled down by [`CARPET_DIM`] when it is dimmed. Pure, so the native tests
/// drive the decision without a renderer.
pub(crate) fn carpet_colour(colour: [f32; 4], dims: bool) -> [f32; 4] {
    let factor = if dims { CARPET_DIM } else { 1.0 };
    [
        colour[0] * factor,
        colour[1] * factor,
        colour[2] * factor,
        colour[3],
    ]
}

/// Paints the zone filter onto the floor's carpets: a dimmed zone is the floor narrowed away
/// from, and the highlighted zone keeps the colour the art gave it.
pub(crate) fn apply_zone_filter(
    filter: Res<ZoneFilter>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut carpets: Query<(&ZoneCarpet, &MeshMaterial3d<StandardMaterial>)>,
) {
    for (carpet, mesh) in &mut carpets {
        let Some(mut material) = materials.get_mut(&mesh.0) else {
            continue;
        };
        let dims = filter.dims(&carpet.zone);
        let [r, g, b, a] = carpet_colour(carpet.colour, dims);
        material.base_color = Color::LinearRgba(bevy::color::LinearRgba::new(r, g, b, a));
    }
}

/// The avatar's sit blend — the player's counterpart to a colleague's `SeatedAgent::drop`.
#[derive(Resource, Default)]
pub struct PlayerSeatDrop(pub f32);

/// The seat the seat control is offering this frame, written by `sync_seat_controls` and read by
/// the take-seat observer: the claim's arguments are the floor's facts, decided once, not
/// re-derived from the pointer at click time.
#[derive(Resource, Default)]
pub struct SeatOffer {
    /// The point the player stood at when the seat was claimed.
    pub home: Vec2,
    /// The chair the player claims.
    pub seat: Vec2,
    /// The role the seat carries, named by the floor.
    pub role: String,
    /// The room the seat belongs to, empty when no station is in reach.
    pub room: String,
}

/// How close the player must be for a station to offer its seat: the same reach the workstation
/// click already uses, so "in reach" means one thing in this world.
pub(crate) const SEAT_RANGE: f32 = DEVICE_RANGE;

/// The station the seat control offers, as `(chair, room, role)`: the nearest one within
/// [`SEAT_RANGE`] whose room still carries a role. Pure, so the native tests drive the reach
/// without a renderer, and so the seat the player takes is named by the floor — a room with no
/// role offers no seat rather than inventing one.
pub(crate) fn seat_offer(
    position: Vec2,
    stations: &[(Vec2, String, String)],
) -> Option<(Vec2, String, String)> {
    stations
        .iter()
        .filter(|(_, _, role)| !role.is_empty())
        .filter(|(chair, _, _)| (chair - position).length() <= SEAT_RANGE)
        .min_by(|left, right| {
            let a = (left.0 - position).length();
            let b = (right.0 - position).length();
            a.partial_cmp(&b).unwrap_or(std::cmp::Ordering::Equal)
        })
        .map(|(chair, room, role)| (chair.clone(), room.clone(), role.clone()))
}

/// The player's own seat machine, the keyed counterpart to the colleague machine above
/// (#2147 G1970.P2.1). A free player is untouched — `world::input::move_avatar` is what holds
/// their motion, and it asks [`PlayerSeat::walks`] before it lets them walk. Once claimed, the
/// avatar walks the straight line to the chair through the same collision sweep a colleague's
/// walk uses, so the seat the player ends in is the seat the model says it is.
pub(crate) fn update_player_seat(
    time: Res<Time>,
    colliders: Res<CollisionMap>,
    mut seat: ResMut<PlayerSeat>,
    mut drop: ResMut<PlayerSeatDrop>,
    mut avatar: Query<&mut Transform, With<Avatar>>,
) {
    if seat.walks() {
        return;
    }
    let Ok(mut avatar) = avatar.single_mut() else {
        return;
    };
    let dt = time.delta_secs().min(0.1);
    let blend = 1.0 - (-8.0 * dt).exp();
    let mut position = Vec2::new(avatar.translation.x, avatar.translation.z);
    seat.advance(&mut position, &colliders, dt);
    avatar.translation.x = position.x;
    avatar.translation.z = position.y;
    let target = if seat.seated() { SEATED_DROP } else { 0.0 };
    drop.0 += (target - drop.0) * blend;
    avatar.translation.y = -drop.0;
}

/// Whether the seat control's stand control is offered: only an occupying player stands, exactly
/// as [`PlayerSeat::release`] refuses anyone else. Pure, so the gate is tested without a world.
pub(crate) fn stand_offered(phase: PlayerSeatPhase) -> bool {
    phase == PlayerSeatPhase::Seated
}

/// A click on a station opens that room's work sheet.
fn on_room_click(
    mut click: On<PointerClick>,
    active: Res<ActiveFloor>,
    roots: Query<&crate::world::FloorRoot>,
    rooms: Query<(&RoomId, &ChildOf)>,
    mut prompt: ResMut<WorldPrompt>,
    mut selection: ResMut<Selection>,
) {
    if let Ok((id, parent)) = rooms.get(click.entity)
        && roots
            .get(parent.parent())
            .is_ok_and(|root| root.level == active.level)
    {
        selection.room = Some(id.0.clone());
        prompt.clear_dialogue();
    }
    click.propagate(false);
}

#[allow(clippy::too_many_arguments)]
fn on_device_click(
    mut click: On<PointerClick>,
    active: Res<ActiveFloor>,
    roots: Query<&crate::world::FloorRoot>,
    avatar: Query<&Transform, With<Avatar>>,
    devices: Query<(&WorkstationDevice, &Transform, &ChildOf)>,
    mut figures: Query<(&FigureMarker, &mut SeatedAgent)>,
    mut prompt: ResMut<WorldPrompt>,
    mut pending: ResMut<PendingStationDestination>,
    mut selection: ResMut<Selection>,
) {
    if let Ok(avatar) = avatar.single()
        && let Ok((device, position, parent)) = devices.get(click.entity)
        && roots
            .get(parent.parent())
            .is_ok_and(|root| root.level == active.level)
    {
        if avatar.translation.xz().distance(position.translation.xz()) <= DEVICE_RANGE {
            // Clicking the monitor of a seated colleague ends their shift: they stand and walk
            // home. The destination still opens — releasing the seat and opening the workstation
            // are one gesture, like pulling the chair out.
            for (figure, mut seated) in &mut figures {
                if figure.room == device.room {
                    seated.assignment.release();
                }
            }
            if let Some(path) = super::workstations::destination(&device.room) {
                pending.0 = Some(path.to_owned());
                prompt.clear_dialogue();
            }
        } else {
            // A click that cannot act says why (#1970 P3.3): the device is out of range, so
            // the click selects its room and the HUD states the remedy instead of the click
            // being swallowed in silence. The room-screen projection can report a point
            // covered by the room's own device face, so a far click on a board's screen lands
            // here — selecting the room is what that click meant (P5.3).
            selection.room = Some(device.room.clone());
            prompt.clear_dialogue();
            prompt.dialogue = "Walk closer to use the workstation.".to_string();
        }
    }
    click.propagate(false);
}

/// Whether a swallowed click was aimed at the room's monitor: the figure's silhouette covers
/// the monitor's projected point, so the ray ends on the figure and the intent is lost unless
/// the pointer position says otherwise (#1970 P3.3).
fn device_aimed_at(
    pointer: Vec2,
    room: &str,
    devices: &Query<(&WorkstationDevice, &Transform)>,
    cameras: &Query<(&Camera, &GlobalTransform)>,
) -> bool {
    let Ok((camera, transform)) = cameras.single() else {
        return false;
    };
    devices
        .iter()
        .filter(|(device, _)| device.room == room)
        .any(|(_, device)| {
            camera
                .world_to_viewport(transform, device.translation)
                .is_ok_and(|viewport| viewport.distance(pointer) < 24.0)
        })
}

#[allow(clippy::too_many_arguments)]
fn on_colleague_click(
    mut click: On<PointerClick>,
    active: Res<ActiveFloor>,
    avatar: Query<&Transform, With<Avatar>>,
    figures: Query<(&FigureMarker, &Transform)>,
    devices: Query<(&WorkstationDevice, &Transform)>,
    cameras: Query<(&Camera, &GlobalTransform)>,
    mut prompt: ResMut<WorldPrompt>,
    mut selection: ResMut<Selection>,
) {
    if let Ok(avatar) = avatar.single()
        && let Ok((figure, position)) = figures.get(click.entity)
        && figure.level == active.level
    {
        if avatar.translation.xz().distance(position.translation.xz()) <= COLLEAGUE_CONTEXT_RANGE {
            selection.room = None;
            prompt.begin_colleague(click.entity, figure);
        } else if device_aimed_at(click.pointer.position, &figure.room, &devices, &cameras) {
            // The figure only stood on the ray: the click was aimed at the room's monitor, so
            // the answer is the monitor's — the same words the device's own out-of-range
            // branch gives (#1970 P3.3). Without this the swallowed click is silence, or the
            // colleague's apology for a question never asked.
            selection.room = Some(figure.room.clone());
            prompt.clear_dialogue();
            prompt.dialogue = "Walk closer to use the workstation.".to_string();
        } else {
            // A click on a colleague beyond conversation range says why, exactly as the
            // out-of-range device click does (#1970 P3.3): the room is selected and the
            // remedy stated, instead of the click being swallowed in silence.
            selection.room = Some(figure.room.clone());
            prompt.clear_dialogue();
            prompt.dialogue = "Walk closer to talk to them.".to_string();
        }
    }
    click.propagate(false);
}

/// Pointer and keyboard use the same physical call/boarding rules.
fn on_lift_click(mut click: On<PointerClick>, mut presses: ResMut<Presses>) {
    presses.0.push_back(Press::UseLift);
    click.propagate(false);
}

// ── #2147 G1970.P4.1: the floor renders what the simulation writes ───────────────────────

/// The prototype's gold: the colour the selection highlight wears.
pub const SELECTION_GOLD: [f32; 4] = [1.0, 0.84, 0.0, 1.0];

/// The highlight the floor wears under the selected entity: a thin gold tile under the marked
/// station, a child of the floor root, so a floor change frees it with the floor. Its presence
/// follows the `Selection` state exactly — [`apply_selection_highlight`] is the only writer,
/// and an empty selection leaves no tile. Which station is marked is
/// [`crate::model::picking::highlighted_spot`]'s decision (#2147 G1970.P4.1).
#[derive(Component, Clone, Debug)]
pub struct SelectionTile {
    /// The room the tile marks.
    pub room: String,
    /// The gold the tile wears, as RGBA components.
    pub colour: [f32; 4],
}

/// The tile's extent and slab: a gold plate laid on the carpet, wide enough to read under any
/// station footprint, resting on the carpet's top face.
const TILE_SIZE: f32 = 1.9;
const TILE_Y: f32 = 0.032;
const TILE_THICKNESS: f32 = 0.016;

/// Turns the `Selection` state into the floor's gold tile: the marked station's identity is
/// the model's decision, the tile is its render. The click systems write `Selection`; this
/// system draws the consequence, so the floor renders what the simulation writes
/// (#2147 G1970.P4.1). A tile is kept only while it still marks the selected room, so an
/// empty selection, a selection that moved, or a room with no station on this floor all leave
/// the floor bare.
#[allow(clippy::too_many_arguments)]
pub fn apply_selection_highlight(
    mut commands: Commands,
    selection: Res<Selection>,
    active: Res<ActiveFloor>,
    stations: Query<(&StationMarker, &ChildOf)>,
    roots: Query<&FloorRoot>,
    tiles: Query<(Entity, &SelectionTile)>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mesh: Local<Option<Handle<Mesh>>>,
    gold: Local<Option<Handle<StandardMaterial>>>,
) {
    // The active floor's spots and the roots they hang from, as one list.
    let mut spots: Vec<Spot> = Vec::new();
    let mut parents: Vec<Entity> = Vec::new();
    for (marker, parent) in &stations {
        if roots
            .get(parent.parent())
            .is_ok_and(|root| root.level == active.level)
        {
            spots.push(Spot {
                room: marker.room.clone(),
                x: marker.x,
                z: marker.z,
            });
            parents.push(parent.parent());
        }
    }

    let marked = highlighted_spot(selection.room.as_deref(), &spots);
    let existing = tiles.iter().next();

    // A tile stays only while it still marks the selected room; anything else leaves.
    let keep = match (marked, existing) {
        (Some(index), Some((entity, tile))) if tile.room == spots[index].room => Some(entity),
        _ => None,
    };
    if let Some((entity, _)) = existing
        && Some(entity) != keep
    {
        commands.entity(entity).despawn();
    }
    if keep.is_some() {
        return;
    }
    let Some(index) = marked else {
        return;
    };
    let spot = &spots[index];
    let root = parents[index];

    // Once per world: the tile's mesh and its gold.
    let mesh = mesh.get_or_insert_with(|| meshes.add(Cuboid::new(1.0, 1.0, 1.0).into()));
    let gold = gold.get_or_insert_with(|| {
        materials.add(StandardMaterial {
            base_color: Color::srgba(
                SELECTION_GOLD[0],
                SELECTION_GOLD[1],
                SELECTION_GOLD[2],
                SELECTION_GOLD[3],
            ),
            // The tile's own light, so the gold reads even in a station's shadow — the same
            // `LinearRgba` emissive the floor's coves and LEDs wear.
            emissive: bevy::color::LinearRgba::rgb(
                SELECTION_GOLD[0],
                SELECTION_GOLD[1],
                SELECTION_GOLD[2],
            ),
            perceptual_roughness: 0.4,
            ..default()
        })
    });
    let tile = commands
        .spawn((
            Mesh3d(mesh.clone()),
            MeshMaterial3d(gold.clone()),
            Transform::from_xyz(spot.x, TILE_Y, spot.z).with_scale(Vec3::new(
                TILE_SIZE,
                TILE_THICKNESS,
                TILE_SIZE,
            )),
            SelectionTile {
                room: spot.room.clone(),
                colour: SELECTION_GOLD,
            },
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(root).add_child(tile);
}

/// What the pointer is over: the one seam between picking and the tooltip line. Written by
/// the hover observers at the spawn sites (device, colleague), read by [`hover_tooltip`]; a
/// target that leaves clears only the name it wrote (#2147 G1970.P4.1).
#[derive(Resource, Default)]
pub struct Hovered {
    /// The hovered target, as the floor names it.
    pub target: Option<HoverTarget>,
    /// The hovered entity, so a `PointerOut` clears only the name it wrote.
    pub entity: Option<Entity>,
    /// The pointer's position in window space, where the line sits beside the cursor.
    pub position: Vec2,
}

fn on_device_hover(
    mut over: On<PointerOver>,
    devices: Query<&WorkstationDevice>,
    mut hovered: ResMut<Hovered>,
) {
    if let Ok(device) = devices.get(over.entity) {
        hovered.target = Some(HoverTarget::Device(device.name.clone()));
        hovered.entity = Some(over.entity);
        hovered.position = over.pointer.position;
    }
}

fn on_colleague_hover(
    mut over: On<PointerOver>,
    figures: Query<&FigureMarker>,
    mut hovered: ResMut<Hovered>,
) {
    if let Ok(figure) = figures.get(over.entity) {
        hovered.target = Some(HoverTarget::Colleague(figure.name.clone()));
        hovered.entity = Some(over.entity);
        hovered.position = over.pointer.position;
    }
}

fn on_hover_out(mut out: On<PointerOut>, mut hovered: ResMut<Hovered>) {
    if hovered.entity == Some(out.entity) {
        hovered.target = None;
        hovered.entity = None;
    }
}

/// The overlay line's key: the bridge names it the way the work sheet names its lines.
pub const TOOLTIP_KEY: &str = "world.tooltip";

/// The tooltip line: one keyed UI text node, maintained by [`hover_tooltip`]. It is UI, not
/// floor content — a floor change never touches it.
#[derive(Component)]
pub struct TooltipLine;

/// The line's layer and ink: above the nameplates (z 8), below the game bar (z 10), in the
/// selection's gold family so the two read as one language.
const TOOLTIP_Z: i32 = 9;
const TOOLTIP_INK: Color = Color::srgb(1.0, 0.93, 0.75);
/// The line's offset from the cursor, in pixels.
const TOOLTIP_LIFT: Vec2 = Vec2::new(14.0, 18.0);

/// Renders the hover seam: one keyed UI line (`world.tooltip`) whose text is
/// [`tooltip_text`] of the hovered target, beside the cursor; when the pointer names nothing
/// the line is empty and hidden, but stays keyed (#2147 G1970.P4.1). The line is spawned at
/// the first hover and lives for the app's life.
pub fn hover_tooltip(
    hovered: Res<Hovered>,
    mut commands: Commands,
    mut lines: Query<(Entity, &mut Node, &mut Text), With<TooltipLine>>,
) {
    let text = tooltip_text(hovered.target.as_ref());
    match lines.iter_mut().next() {
        Some((_, mut node, mut line)) => {
            if line.0 != text {
                line.0 = text;
            }
            place_tooltip(&mut node, hovered.position, !text.is_empty());
        }
        None if !text.is_empty() => {
            let mut node = Node {
                position_type: PositionType::Absolute,
                ..default()
            };
            place_tooltip(&mut node, hovered.position, true);
            commands.spawn((
                TooltipLine,
                UiKey::new(TOOLTIP_KEY),
                GlobalZIndex(TOOLTIP_Z),
                Pickable::IGNORE,
                node,
                Text::new(text),
                TextFont::from_font_size(14.0),
                TextColor(TOOLTIP_INK),
                TextShadow {
                    color: Color::srgba(0.0, 0.0, 0.0, 0.6),
                    offset: Vec2::new(1.0, 1.0),
                },
            ));
        }
        None => {}
    }
}

/// Positions the line beside the cursor, or hides it when there is nothing to name. The
/// pointer's position is window pixels, y down — the space the nameplates' projection writes
/// in, so the two never disagree.
fn place_tooltip(node: &mut Node, position: Vec2, shown: bool) {
    node.left = Val::Px(position.x + TOOLTIP_LIFT.x);
    node.top = Val::Px(position.y + TOOLTIP_LIFT.y);
    node.display = if shown { Display::Flex } else { Display::None };
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The filter's decision on a carpet is a function of the band's own colour and whether the
    /// zone is dimmed: a highlighted band keeps the colour the art gave it, a dimmed band is
    /// pulled down by `CARPET_DIM` and keeps its alpha, so the floor is never transparent.
    #[test]
    fn a_highlighted_band_keeps_its_colour_and_a_dimmed_band_is_pulled_down() {
        let own = [0.25, 0.5, 0.75, 1.0];
        assert_eq!(carpet_colour(own, false), own);
        let dimmed = carpet_colour(own, true);
        assert!((dimmed[0] - 0.25 * CARPET_DIM).abs() < 1e-6);
        assert!((dimmed[1] - 0.5 * CARPET_DIM).abs() < 1e-6);
        assert!((dimmed[2] - 0.75 * CARPET_DIM).abs() < 1e-6);
        assert_eq!(dimmed[3], 1.0);
    }

    /// A dimmed band is darker than the band the art painted: the filter narrows the floor, it
    /// does not repaint it in another colour.
    #[test]
    fn dimming_never_lifts_a_band_above_its_own_colour() {
        let own = [0.8, 0.1, 0.3, 1.0];
        let dimmed = carpet_colour(own, true);
        for index in 0..3 {
            assert!(dimmed[index] < own[index]);
        }
    }

    /// The seat the control offers is the nearest station in reach that carries a role: a room
    /// with no role offers no seat rather than inventing one, and a station out of reach is not
    /// offered at all.
    #[test]
    fn the_seat_offer_is_the_nearest_station_in_reach_that_carries_a_role() {
        let near = Vec2::new(1.0, 0.0);
        let far = Vec2::new(40.0, 0.0);
        let stations = vec![
            (far, "op1".to_owned(), "Operator".to_owned()),
            (near, "op9".to_owned(), String::new()),
            (
                Vec2::new(2.0, 0.0),
                "op8".to_owned(),
                "Solution design agent".to_owned(),
            ),
        ];
        let position = Vec2::ZERO;
        assert_eq!(
            seat_offer(position, &stations),
            Some((
                Vec2::new(2.0, 0.0),
                "op8".to_owned(),
                "Solution design agent".to_owned()
            ))
        );
        assert_eq!(seat_offer(position, &[]), None);
        let out_of_reach = vec![(far, "op1".to_owned(), "Operator".to_owned())];
        assert_eq!(seat_offer(position, &out_of_reach), None);
    }

    /// Only an occupying player stands, exactly as `PlayerSeat::release` refuses anyone else: the
    /// stand control and the model's own gate are the one decision.
    #[test]
    fn only_an_occupying_player_is_offered_the_stand_control() {
        assert!(stand_offered(PlayerSeatPhase::Seated));
        assert!(!stand_offered(PlayerSeatPhase::Free));
        assert!(!stand_offered(PlayerSeatPhase::Sitting));
        assert!(!stand_offered(PlayerSeatPhase::Standing));
    }
}
