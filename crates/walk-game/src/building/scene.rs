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

mod bounce;
mod furniture;
mod stairs;

use std::collections::HashMap;

use bevy::light::NotShadowCaster;
use bevy::prelude::*;

use crate::destinations::plugin::PendingStationDestination;
use crate::model::building::ZoneFilter;
use crate::model::building::{Building, carpet_colour, hex_to_srgb};
use crate::model::character_motion::attention::{Turn, Welcome};
use crate::model::character_motion::identity::{self, Identity};
use crate::model::collision::{Aabb2, CollisionMap, WALL_THICKNESS};
use crate::model::layout::{
    COLUMN_CLEARANCE, COLUMN_SOLID, COLUMN_XS, COLUMN_Z, CORD_SOLID, GLASS_Z, PLANTER_SOLID,
    PLANTERS, map_floor,
};
use crate::model::navigation::ClickWalk;
use crate::model::picking::{HoverTarget, Spot, highlighted_spot, tooltip_text};
pub(crate) use crate::model::routine::FloorRoutine;
use crate::model::routine::commute::Errand;
use crate::model::seating::{
    PlayerSeat, SEATED_DROP, SeatAssignment, SeatCandidate, SeatingPhase, seat_plan,
};
use crate::model::simulation::{Press, Presses, WallClock};
use crate::model::targeting;
use crate::model::traversal::{
    LIFT_BACK, LIFT_DOOR, LIFT_LEAF_DEPTH, LIFT_WIDTH, LIFT_X, Mouth, STAIR_BOTTOM, STAIR_LEFT,
    STAIR_RIGHT, STAIR_RISER, STAIR_STEPS, STAIR_TOP, STAIR_TREAD, Shaft, StairLinks, floor_base,
};
use crate::ui::render::focus::UiKey;
use crate::world::character::DemoModel;
use crate::world::travel::Travel;
use crate::world::{
    ActiveFloor, Avatar, Boom, BuildingData, FloorRoot, RoomId, Selection, WorldPrompt,
};

use super::materials::Art;
use super::plan_floor;
use super::{StationKind, colleague_body, register_station};

/// The storey's clear height to the underside of the ceiling.
pub const ROOM_HEIGHT: f32 = 3.45;
/// Centre and depth of each ceiling raft, shared with the cove light spill.
pub(crate) const ACOUSTIC_RAFTS: [(f32, f32, f32); 7] = [
    (-12., -3.5, 9.),
    (-7., -3.5, 9.),
    (-2., -3.5, 9.),
    (3., -3.5, 9.),
    (-12., 5.35, 5.9),
    (-7., 5.35, 5.9),
    (-2., 5.35, 5.9),
];
/// The ceiling slab's thickness.
const CEILING_THICKNESS: f32 = 0.12;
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
    swivel: [Entity; 2],
    /// The current sit height in the figure's own units, blended toward `settle` while seated
    /// and back to 0 otherwise; the figure's local y is `-drop` times its stature.
    pub drop: f32,
    /// How far this person's hips are above the chair.
    settle: f32,
}

/// One floor's material lookups that depend on the building's palette.
struct FloorPalette {
    level: u32,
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
    let furniture = furniture::Furniture::build(add);
    let mut palette = FloorPalette {
        level,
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
    spawn_floor_finish(
        parent,
        &cube,
        &plane,
        art,
        building,
        level,
        &mut palette,
        materials,
    );

    bounce::spawn(parent, meshes, materials, &plan.stations);
    for station in &plan.stations {
        let (w, d) = station.kind.footprint();
        parent.spawn((
            Mesh3d(plane.clone()),
            MeshMaterial3d(art.contact.clone()),
            Transform::from_xyz(station.x, 0.029, station.z + 0.12).with_scale(Vec3::new(
                w + 0.75,
                1.,
                d + 1.15,
            )),
            Pickable::IGNORE,
            NotShadowCaster,
        ));
        spawn_station(
            parent,
            &cube,
            &cylinder,
            &plane,
            &furniture,
            art,
            &mut palette,
            materials,
            station,
        );
        register_station(colliders, station);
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
    // Cast the whole floor in layout order, so neighbours never dress alike.
    let ids: Vec<_> = plan
        .stations
        .iter()
        .map(|station| {
            let body = colleague_body(station);
            (
                identity::actor_id(&station.room, &station.agent),
                Vec2::new(body.x, body.z),
            )
        })
        .collect();
    let looks = identity::cast(ids.iter().map(|(id, at)| (id.as_str(), *at)));
    for (index, station) in plan.stations.iter().enumerate() {
        let occupant = seats[index].clone().map(|assignment| {
            let swivel = furniture.chair(parent, art, assignment.seat.x, assignment.seat.y, false);
            SeatedAgent {
                assignment,
                swivel,
                drop: 0.,
                settle: SEATED_DROP,
            }
        });
        // A vacant desk retains its chair and display without a fictitious holder.
        if let Some(id) = station.room.strip_prefix("position:")
            && crate::destinations::population::staffing_snapshot()
                .position(id)
                .is_none_or(|p| p.vacant)
        {
            continue;
        }
        spawn_figure(
            parent,
            station,
            level,
            index,
            looks[index].clone(),
            occupant,
        );
    }

    spawn_lift(parent, &cube, &plane, art, colliders, level, Shaft::Main);
    spawn_lift(parent, &cube, &plane, art, colliders, level, Shaft::Kata);
    spawn_stair_landing(parent, &cube, art, colliders, &building.stairs, level);
    if plan.fixtures.cord {
        spawn_cord(parent, &cube, &cylinder, art, colliders);
    }
    spawn_plants(parent, &sphere, &cylinder, art, colliders);
}

/// A lightbox suspended above the aisle. Plane UVs face the approaching
/// walker and the non-pickable casing stays above head height.
#[allow(clippy::too_many_arguments)]
fn suspended_sign(
    parent: &mut ChildSpawnerCommands,
    cube: &Handle<Mesh>,
    plane: &Handle<Mesh>,
    art: &Art,
    face: &Handle<StandardMaterial>,
    centre: Vec3,
    width: f32,
    reverse: bool,
) {
    use std::f32::consts::{FRAC_PI_2, PI};
    let height = width * 40. / 256.;
    let suspension = ROOM_HEIGHT - centre.y - height * 0.5;
    for side in [-1., 1.] {
        cube_at(
            parent,
            cube,
            &art.mullion,
            centre.x + side * width * 0.38,
            ROOM_HEIGHT - suspension * 0.5,
            centre.z,
            0.023,
            suspension,
            0.023,
        );
    }
    cube_at(
        parent,
        cube,
        &art.dark_metal,
        centre.x,
        centre.y,
        centre.z,
        width + 0.05,
        height + 0.05,
        0.08,
    );
    let rotation = Quat::from_rotation_y(if reverse { PI } else { 0. });
    parent.spawn((
        Mesh3d(plane.clone()),
        MeshMaterial3d(face.clone()),
        Transform::from_translation(centre + rotation * Vec3::Z * 0.044)
            .with_rotation(rotation * Quat::from_rotation_x(FRAC_PI_2))
            .with_scale(Vec3::new(width, 1., height)),
        Pickable::IGNORE,
        NotShadowCaster,
    ));
}

/// Shallow, framed lightboxes and planting above the wainscot. The living
/// wall sits behind the neon wordmark. Everything fits within the existing
/// skirting depth, so there is no new collision or input target.
fn spawn_gallery(
    parent: &mut ChildSpawnerCommands,
    cube: &Handle<Mesh>,
    plane: &Handle<Mesh>,
    art: &Art,
    level: u32,
) {
    use std::f32::consts::FRAC_PI_2;
    let up = Quat::from_rotation_x(FRAC_PI_2);
    let signs = &art.signs[&level];
    suspended_sign(
        parent,
        cube,
        plane,
        art,
        &signs.lift,
        Vec3::new(LIFT_X, 3.10, LIFT_DOOR),
        2.68,
        false,
    );
    suspended_sign(
        parent,
        cube,
        plane,
        art,
        &signs.lift,
        Vec3::new(Shaft::Kata.x(), 3.10, Shaft::Kata.door()),
        2.68,
        false,
    );
    let landing = (STAIR_LEFT + STAIR_RIGHT) * 0.5;
    if let Some(up) = &signs.up {
        suspended_sign(
            parent,
            cube,
            plane,
            art,
            up,
            Vec3::new(landing, 2.83, STAIR_BOTTOM - 0.25),
            2.85,
            true,
        );
    }
    if let Some(down) = &signs.down {
        suspended_sign(
            parent,
            cube,
            plane,
            art,
            down,
            Vec3::new(landing, 2.83, STAIR_TOP + 0.25),
            2.85,
            false,
        );
    }
    // A continuous planted recess behind the wordmark with a slim lit sill.
    cube_at(
        parent,
        cube,
        &art.wood_dark,
        0.,
        2.2,
        -8.658,
        6.,
        2.06,
        0.073,
    );
    parent.spawn((
        Mesh3d(plane.clone()),
        MeshMaterial3d(art.garden.clone()),
        Transform::from_xyz(0., 2.2, -8.615)
            .with_rotation(up)
            .with_scale(Vec3::new(5.88, 1., 1.95)),
        Pickable::IGNORE,
    ));
    cube_at(
        parent, cube, &art.cove, 0., 1.205, -8.61, 5.88, 0.023, 0.016,
    );
    for side in [-1., 1.] {
        let start = usize::from(side > 0.);
        // Floor directories and artwork flank the central wordmark. Different
        // widths break the repetition across the long walls.
        for (centre, yaw, width, height, face) in [
            (
                Vec3::new(5.18 * side, 2.11, -8.66),
                0.,
                4.04,
                1.515,
                &art.skyline[(start + level as usize) % art.skyline.len()],
            ),
            (
                Vec3::new(11.62 * side, 2.14, -8.66),
                0.,
                3.42,
                1.14,
                &signs.department,
            ),
            (
                Vec3::new(15.66 * side, 2.2, 9.94),
                -side * FRAC_PI_2,
                4.12,
                1.95,
                &art.garden,
            ),
            (
                Vec3::new(15.66 * side, 2.14, 0.),
                -side * FRAC_PI_2,
                2.52,
                1.26,
                &art.prints[(start + level as usize) % art.prints.len()],
            ),
        ] {
            let rotation = Quat::from_rotation_y(yaw);
            let normal = rotation * Vec3::Z;
            parent.spawn((
                Mesh3d(cube.clone()),
                MeshMaterial3d(art.dark_metal.clone()),
                Transform::from_translation(centre)
                    .with_rotation(rotation)
                    .with_scale(Vec3::new(width + 0.07, height + 0.07, 0.055)),
                Pickable::IGNORE,
            ));
            parent.spawn((
                Mesh3d(plane.clone()),
                MeshMaterial3d(face.clone()),
                Transform::from_translation(centre + normal * 0.032)
                    .with_rotation(rotation * up)
                    .with_scale(Vec3::new(width, 1., height)),
                Pickable::IGNORE,
            ));
        }
        // Architectural panels and a recessed warm-white strip, all inside
        // the skirting depth. Leave the existing central neon logo clear.
        for x in [8.78, 14.45] {
            cube_at(
                parent,
                cube,
                &art.fins,
                side * x,
                2.20,
                -8.661,
                1.9,
                2.07,
                0.07,
            );
        }
        for z in [-6., 5.65] {
            cube_at(
                parent,
                cube,
                &art.fins,
                side * 15.661,
                2.20,
                z,
                0.07,
                2.07,
                3.8,
            );
            cube_at(
                parent,
                cube,
                &signs.trim,
                side * 15.62,
                2.20,
                z - 1.6,
                0.018,
                2.04,
                0.033,
            );
        }
    }
    // Recessed perimeter coves, a timber head and a slim metal chair rail.
    for side in [-1., 1.] {
        cube_at(
            parent,
            cube,
            &art.wood_dark,
            side * 15.61,
            3.35,
            1.8,
            0.18,
            0.2,
            21.,
        );
        cube_at(
            parent,
            cube,
            &signs.trim,
            side * 15.55,
            3.238,
            1.8,
            0.06,
            0.025,
            21.,
        );
        cube_at(
            parent,
            cube,
            &art.metal,
            side * 15.645,
            1.14,
            1.8,
            0.11,
            0.04,
            21.,
        );
    }
    cube_at(
        parent,
        cube,
        &art.wood_dark,
        0.,
        3.35,
        -8.61,
        31.4,
        0.2,
        0.18,
    );
    cube_at(
        parent,
        cube,
        &signs.trim,
        0.,
        3.238,
        -8.55,
        31.4,
        0.025,
        0.06,
    );
    cube_at(parent, cube, &art.metal, 0., 1.14, -8.645, 31.4, 0.04, 0.11);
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

    spawn_gallery(parent, cube, plane, art, level);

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
    // Floating acoustic rafts. Two narrow light channels run along each
    // walnut soffit. Stop before the lift shaft, stairs and suspended signs.
    for (x, z, depth) in ACOUSTIC_RAFTS {
        cube_at(
            parent,
            cube,
            &art.dark_metal,
            x,
            ROOM_HEIGHT - 0.07,
            z,
            3.54,
            0.115,
            depth,
        );
        cube_at(
            parent,
            cube,
            &art.fins,
            x,
            ROOM_HEIGHT - 0.143,
            z,
            3.06,
            0.048,
            depth - 0.12,
        );
        for side in [-1., 1.] {
            cube_at(
                parent,
                cube,
                &art.cove,
                x + side * 1.635,
                ROOM_HEIGHT - 0.134,
                z,
                0.082,
                0.026,
                depth - 0.28,
            );
        }
    }

    // The structural columns: one row near the glazing.
    for x in COLUMN_XS {
        cube_at(
            parent,
            cube,
            &art.concrete,
            x,
            half_h,
            COLUMN_Z,
            0.56,
            ROOM_HEIGHT,
            0.56,
        );
        // The base and light collars stay within the column clearance.
        for (height, thickness, material) in [
            (0.12, 0.24, &art.dark_metal),
            (0.255, 0.03, &art.metal),
            (2.99, 0.065, &art.mullion),
            (3.04, 0.035, &art.signs[&level].trim),
            (3.25, 0.385, &art.wood_dark),
        ] {
            cube_at(
                parent,
                cube,
                material,
                x,
                height,
                COLUMN_Z,
                COLUMN_CLEARANCE,
                thickness,
                COLUMN_CLEARANCE,
            );
        }
        // Recessed floor-coloured sconces face both the desks and the
        // window promenade. Keep even the diffuser inside the existing solid.
        for side in [-1., 1.] {
            for (mat, offset, width, height) in [
                (&art.wood_dark, 0.285, 0.42, 2.635),
                (&art.metal, 0.293, 0.122, 1.68),
                (&art.mullion, 0.299, 0.094, 1.65),
                (&art.signs[&level].trim, 0.305, 0.052, 1.53),
            ] {
                cube_at(
                    parent,
                    cube,
                    mat,
                    x,
                    1.61,
                    COLUMN_Z + side * offset,
                    width,
                    height,
                    0.01,
                );
            }
        }
        solid(colliders, x, COLUMN_Z, COLUMN_SOLID, COLUMN_SOLID);
    }

    // Warmer task lighting at the back contrasts with skylight by the glass.
    // Keep the six existing light slots and limit overlap between rows.
    for (x, z) in [
        (-8.0_f32, 5.0_f32),
        (0.0, 5.0),
        (8.0, 5.0),
        (-8.0, -4.5),
        (0.0, -4.5),
        (8.0, -4.5),
    ] {
        parent.spawn((
            crate::world::lighting::CeilingLamp(if z < 0. { 27_000. } else { 23_000. }),
            PointLight {
                intensity: if z < 0. { 27_000. } else { 23_000. },
                range: 10.5,
                radius: 0.43,
                color: if z < 0. {
                    Color::srgb(1., 0.855, 0.69)
                } else {
                    Color::srgb(0.79, 0.91, 1.)
                },
                shadow_maps_enabled: false,
                ..default()
            },
            Transform::from_xyz(x, ROOM_HEIGHT - 0.18, z),
        ));
    }
}

/// Keep one skyline in world space so the view changes continuously on the
/// stairs and neighbouring floors never draw overlapping translucent vistas.
pub(crate) fn spawn_city(commands: &mut Commands, meshes: &mut Assets<Mesh>, art: &Art) {
    let plane = meshes.add(Plane3d::default());
    // `world::environment` builds the towers on this skyline.
    // The city beyond the glass and the ground far below it, both unlit. The plane's base
    // geometry lies in XZ with its normal up, so the backdrop turns it to face the room.
    commands.spawn((
        Mesh3d(plane.clone()),
        MeshMaterial3d(art.city.clone()),
        Transform::from_xyz(0.0, 33.0, 160.0)
            .with_rotation(Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2))
            .with_scale(Vec3::new(400.0, 1.0, 190.0)),
        Pickable::IGNORE,
        NotShadowCaster,
    ));
    commands.spawn((
        Mesh3d(plane.clone()),
        MeshMaterial3d(art.ground.clone()),
        Transform::from_xyz(0.0, -14.0, 70.0).with_scale(Vec3::new(400.0, 1.0, 200.0)),
        Pickable::IGNORE,
        NotShadowCaster,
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
    let kata = Shaft::Kata;
    let kata_left = kata.x() - kata.width() / 2.0;
    let kata_right = kata.x() + kata.width() / 2.0;
    for (left, right, cutout) in [
        (-16.0, kata_left, None),
        (kata_left, kata_right, Some((kata.back(), kata.door()))),
        (kata_right, lift_left, None),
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
    plane: &Handle<Mesh>,
    art: &Art,
    building: &Building,
    level: u32,
    palette: &mut FloorPalette,
    materials: &mut Assets<StandardMaterial>,
) {
    let layout = map_floor(&building.rooms_on(level));
    for band in &layout.bands {
        if let Some(header) = art.zone_headers.get(&band.zone) {
            suspended_sign(
                parent,
                cube,
                plane,
                art,
                header,
                Vec3::new(band.x + band.w * 0.5, 2.83, band.z + band.d + 0.12),
                band.w.min(3.2),
                false,
            );
        }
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
        let own = if let Some(mut band_material) = materials.get(&carpet).cloned() {
            // Preserve the weave, roughness and normal maps while keeping the
            // thread pitch uniform across narrow and wide zones.
            band_material.uv_transform =
                bevy::math::Affine2::from_scale(Vec2::new(band.w, band.d) * 0.42);
            materials.add(band_material)
        } else {
            carpet.clone()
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
        // A flush threshold with a metal reveal, a zone-coloured band
        // and a short illuminated centre beneath the hanging department sign.
        let centre = band.x + band.w / 2.;
        let edge = band.z + band.d;
        for (material, z, width, depth) in [
            (&art.metal, 0.035, band.w, 0.07),
            (&accent, 0.12, band.w, 0.1),
            (&art.dark_metal, 0.21, band.w, 0.08),
            (&art.cove, 0.264, band.w.min(1.6), 0.028),
        ] {
            cube_at(
                parent,
                cube,
                material,
                centre,
                0.009,
                edge + z,
                width,
                0.018,
                depth,
            );
        }
        // Repeat the suspended marker in an enamel floor inlay, legible
        // from the approach when the sign is above the first-person view.
        if let Some(header) = art.zone_headers.get(&band.zone) {
            let width = (band.w - 0.3).min(2.65);
            let z = edge + 0.64;
            cube_at(
                parent,
                cube,
                &art.metal,
                centre,
                0.004,
                z,
                width + 0.07,
                0.008,
                width * 0.19 + 0.07,
            );
            parent.spawn((
                Mesh3d(plane.clone()),
                MeshMaterial3d(header.clone()),
                Transform::from_xyz(centre, 0.011, z).with_scale(Vec3::new(
                    width,
                    1.,
                    width * 0.19,
                )),
                Pickable::IGNORE,
                NotShadowCaster,
            ));
        }
        for side in [-1., 1.] {
            cube_at(
                parent,
                cube,
                &accent,
                centre + side * (band.w / 2. - 0.045),
                0.025,
                edge - 0.55,
                0.09,
                0.004,
                1.1,
            );
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn spawn_station(
    parent: &mut ChildSpawnerCommands,
    cube: &Handle<Mesh>,
    cylinder: &Handle<Mesh>,
    plane: &Handle<Mesh>,
    furniture: &furniture::Furniture,
    art: &Art,
    palette: &mut FloorPalette,
    materials: &mut Assets<StandardMaterial>,
    station: &super::Station,
) {
    let (w, d) = station.kind.footprint();
    let x = station.x;
    let z = station.z;
    let accent = accent_for(palette, materials, &station.colour).clone();
    let signs = &art.signs[&palette.level];
    match station.kind {
        StationKind::Desk => {
            furniture.desk(parent, art, x, z);
            let finish = match palette.level {
                0..=1 => &art.wood_dark,
                2..=5 => &art.wood,
                _ => &art.metal,
            };
            spawn_body(parent, cube, finish, station, x, 0.76, z, w, 0.06, d);
            // Felt writing pad and a recessed pinstripe along the front edge.
            cube_at(
                parent,
                cube,
                &art.fabric,
                x + 0.055,
                0.792,
                z + 0.136,
                0.712,
                0.004,
                0.287,
            );
            cube_at(
                parent,
                cube,
                &accent,
                x,
                0.75,
                z + d * 0.5,
                w - 0.05,
                0.011,
                0.004,
            );
            // Keep the keyboard and central monitor clear. Some desks have
            // a reference library, others a small document tray.
            if station.index.is_multiple_of(2) {
                match palette.level {
                    0..=3 => {
                        for i in 0..4 {
                            let binding = if i == 2 { &accent } else { &art.wood_dark };
                            let height = 0.25 + 0.025 * (i % 3) as f32;
                            cube_at(
                                parent,
                                cube,
                                binding,
                                x + 0.48 + i as f32 * 0.072,
                                0.79 + height * 0.5,
                                z - 0.298,
                                0.066,
                                height,
                                0.196,
                            );
                        }
                    }
                    4..=5 => {
                        cube_at(
                            parent,
                            cube,
                            &art.dark_metal,
                            x + 0.58,
                            0.808,
                            z - 0.30,
                            0.34,
                            0.036,
                            0.19,
                        );
                        cube_at(
                            parent,
                            cube,
                            &art.paper,
                            x + 0.58,
                            0.84,
                            z - 0.30,
                            0.295,
                            0.04,
                            0.16,
                        );
                        cube_at(
                            parent,
                            cube,
                            &accent,
                            x + 0.58,
                            0.866,
                            z - 0.30,
                            0.30,
                            0.012,
                            0.165,
                        );
                    }
                    _ => {}
                }
            } else {
                mesh_at(
                    parent,
                    cylinder,
                    &art.ceramic,
                    x + 0.595,
                    0.852,
                    z - 0.288,
                    Vec3::new(0.146, 0.124, 0.146),
                );
                furniture.succulent(parent, art, x + 0.595, z - 0.288);
            }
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
            // A slim task light on the back corner and a zone-coloured
            // portfolio underneath the paper. Keep the monitor face clear.
            let lamp_x = x - 0.52;
            parent.spawn((
                crate::world::lighting::TaskLamp(palette.level),
                SpotLight {
                    color: Color::srgb(1., 0.81, 0.56),
                    range: 0.73,
                    radius: 0.065,
                    inner_angle: 0.31,
                    outer_angle: 0.89,
                    shadow_maps_enabled: false,
                    ..default()
                },
                Transform::from_xyz(lamp_x + 0.07, 1.155, z - 0.22)
                    .looking_to(Vec3::new(0.06, -1., 0.46), Vec3::Z),
                Visibility::Hidden,
            ));
            cube_at(
                parent,
                cube,
                &art.dark_metal,
                lamp_x,
                0.8,
                z - 0.22,
                0.16,
                0.02,
                0.13,
            );
            cube_at(
                parent,
                cube,
                &art.metal,
                lamp_x,
                0.995,
                z - 0.22,
                0.018,
                0.39,
                0.018,
            );
            cube_at(
                parent,
                cube,
                &art.dark_metal,
                lamp_x + 0.07,
                1.195,
                z - 0.22,
                0.29,
                0.034,
                0.062,
            );
            cube_at(
                parent,
                cube,
                &art.cove,
                lamp_x + 0.07,
                1.173,
                z - 0.22,
                0.24,
                0.012,
                0.048,
            );
            cube_at(
                parent,
                cube,
                &accent,
                x + 0.5,
                0.793,
                z + 0.02,
                0.31,
                0.006,
                0.33,
            );
            cube_at(
                parent,
                cube,
                &art.dark_metal,
                x + 0.39,
                0.801,
                z + 0.02,
                0.011,
                0.011,
                0.19,
            );
            mesh_at(
                parent,
                cylinder,
                &art.wood_dark,
                x - 0.5,
                0.901,
                z + 0.16,
                Vec3::new(0.075, 0.002, 0.075),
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
            // A reconciled tenant desk has no authored notebook print: draw it only when the
            // art library carries one for the room (#3684).
            if let Some(notebook) = art.notebooks.get(&station.room).cloned() {
                parent.spawn((
                    Mesh3d(plane.clone()),
                    MeshMaterial3d(notebook),
                    Transform::from_xyz(x + 0.52, 0.798, z + 0.02)
                        .with_scale(Vec3::new(0.22, 1., 0.30)),
                    Pickable::IGNORE,
                    NotShadowCaster,
                ));
            }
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
            let top = if palette.level <= 1 {
                &art.wood_dark
            } else {
                &art.wood
            };
            spawn_body(parent, cube, top, station, x, 0.72, z, w, 0.07, d);
            // Briefing folders and a recessed conference audio strip.
            for side in [-1., 1.] {
                cube_at(
                    parent,
                    cube,
                    &accent,
                    x + side * 0.79,
                    0.765,
                    z + 0.28,
                    0.39,
                    0.02,
                    0.28,
                );
                cube_at(
                    parent,
                    cube,
                    &art.paper,
                    x + side * 0.79,
                    0.779,
                    z + 0.28,
                    0.34,
                    0.008,
                    0.25,
                );
            }
            cube_at(
                parent,
                cube,
                &art.dark_metal,
                x,
                0.767,
                z + 0.29,
                0.52,
                0.024,
                0.113,
            );
            cube_at(
                parent,
                cube,
                &signs.trim,
                x,
                0.781,
                z + 0.29,
                0.38,
                0.004,
                0.018,
            );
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
            furniture.chair(parent, art, x - 0.8, z + 0.92, false);
            furniture.chair(parent, art, x + 0.8, z + 0.92, false);
            furniture.chair(parent, art, x, z - 0.92, true);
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
            // The cabinet and touch surface keep their existing hit areas.
            spawn_device(
                parent,
                cube,
                &art.dark_metal,
                station,
                Vec3::new(x, 1.16, z - 0.085),
                Vec3::new(1.7, 1.5, 0.03),
            );
            // Only an authored board has a brief print in the art library (#3684).
            if let Some(board) = art.boards.get(&station.room).cloned() {
                parent.spawn((
                    Mesh3d(plane.clone()),
                    MeshMaterial3d(board),
                    Transform::from_xyz(x, 1.16, z - 0.066)
                        .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2))
                        .with_scale(Vec3::new(1.66, 1., 1.46)),
                    Pickable::IGNORE,
                    NotShadowCaster,
                ));
            }
            // Flush aluminium feet, illuminated sill and lower speaker grille.
            for dx in [-0.73, 0.73] {
                cube_at(
                    parent,
                    cube,
                    &art.metal,
                    x + dx,
                    0.08,
                    z - 0.18,
                    0.14,
                    0.16,
                    0.36,
                );
            }
            cube_at(
                parent,
                cube,
                &art.dark_metal,
                x,
                0.37,
                z - 0.10,
                1.76,
                0.06,
                0.17,
            );
            cube_at(
                parent,
                cube,
                &signs.trim,
                x,
                0.367,
                z - 0.012,
                1.58,
                0.012,
                0.01,
            );
            cube_at(
                parent,
                cube,
                &art.fins,
                x,
                0.235,
                z - 0.09,
                1.69,
                0.155,
                0.025,
            );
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
            // The rack aisle shares the landing stripe, with a different
            // keying pattern on the application, cluster and hardware levels.
            for i in 0..palette.level.saturating_sub(5) {
                cube_at(
                    parent,
                    cube,
                    &signs.trim,
                    x - 0.44 + i as f32 * 0.26,
                    2.273,
                    z + 0.477,
                    0.22,
                    0.031,
                    0.015,
                );
            }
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

/// A colleague at an approach point beside the station. A desk station's figure carries its
/// seat assignment and lives out the occupancy machine; other figures inspect their stations.
fn spawn_figure(
    parent: &mut ChildSpawnerCommands,
    station: &super::Station,
    level: u32,
    index: usize,
    look: Identity,
    mut seat: Option<SeatedAgent>,
) {
    let maya = index.is_multiple_of(2);
    let body = colleague_body(station);
    let routine = FloorRoutine::new(Vec2::new(body.x, body.z), index + level as usize * 13);
    let mut at = Vec3::new(body.x, 0., body.z);
    if let Some(agent) = &mut seat {
        agent.settle = identity::settle(maya, look.height);
        // The floor opens at work: most people are already in their chairs.
        if routine.opens_seated(&agent.assignment) {
            agent.assignment.phase = SeatingPhase::Seated;
            agent.drop = agent.settle;
            let chair = agent.assignment.seat;
            at = Vec3::new(chair.x, -agent.drop * look.height, chair.y);
        }
    }
    let mut figure = parent.spawn((
        Transform::from_translation(at)
            .with_rotation(Quat::from_rotation_y(std::f32::consts::PI))
            .with_scale(Vec3::splat(look.height)),
        Visibility::default(),
        Turn::default(),
        routine,
        look,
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
    if let Some(occupant) = seat {
        figure.insert(occupant);
    }
}

#[derive(Component)]
pub(crate) struct LiftCar {
    shaft: Shaft,
    level: u32,
}

#[derive(Component)]
pub(crate) struct LiftDoor {
    shaft: Shaft,
    side: f32,
    level: u32,
}

fn spawn_lift(
    parent: &mut ChildSpawnerCommands,
    cube: &Handle<Mesh>,
    plane: &Handle<Mesh>,
    art: &Art,
    colliders: &mut CollisionMap,
    level: u32,
    shaft: Shaft,
) {
    let x0 = shaft.x();
    let back = shaft.back();
    let door = shaft.door();
    let width = shaft.width();
    let depth = door - back;
    let centre_z = (back + door) / 2.0;
    let half_width = width / 2.0;
    // The fixed shaft wraps the moving car, so a departing lift never
    // leaves a hole in the aisle wall. The fluted panels face both approaches.
    let signs = &art.signs[&level];
    for side in [-1., 1.] {
        let x = x0 + side * (half_width + 0.079);
        cube_at(
            parent,
            cube,
            &art.fins,
            x,
            ROOM_HEIGHT * 0.5,
            centre_z,
            0.024,
            ROOM_HEIGHT,
            depth - 0.04,
        );
        let face = x + side * 0.019;
        for (y, height, finish) in [
            (0.10, 0.2, &art.dark_metal),
            (2.65, 0.045, &signs.trim),
            (3.29, 0.04, &art.cove),
        ] {
            cube_at(
                parent,
                cube,
                finish,
                face,
                y,
                centre_z,
                0.025,
                height,
                depth - 0.04,
            );
        }
        let rotation = Quat::from_rotation_y(side * std::f32::consts::FRAC_PI_2);
        for (y, width, height, material) in [
            (1.83, 2.20, 2.20 * 40. / 256., &signs.lift),
            (
                1.17,
                2.20,
                2.20 * 192. / 512.,
                &art.skyline[level as usize % 3],
            ),
        ] {
            cube_at(
                parent,
                cube,
                &art.dark_metal,
                face,
                y,
                centre_z,
                0.032,
                height + 0.036,
                width + 0.036,
            );
            parent.spawn((
                Mesh3d(plane.clone()),
                MeshMaterial3d(material.clone()),
                Transform::from_xyz(face + side * 0.02, y, centre_z)
                    .with_rotation(rotation * Quat::from_rotation_x(std::f32::consts::FRAC_PI_2))
                    .with_scale(Vec3::new(width, 1., height)),
                Pickable::IGNORE,
                NotShadowCaster,
            ));
        }
        cube_at(
            parent,
            cube,
            &signs.trim,
            x0 + side * (half_width - 0.065),
            1.27,
            door + 0.124,
            0.024,
            2.52,
            0.012,
        );
    }
    cube_at(
        parent,
        cube,
        &art.fins,
        x0,
        ROOM_HEIGHT * 0.5,
        back - 0.085,
        width,
        ROOM_HEIGHT,
        0.025,
    );
    parent
        .spawn((
            Mesh3d(cube.clone()),
            MeshMaterial3d(art.cove.clone()),
            Transform::from_xyz(x0 + half_width + 0.12, 1.25, door + 0.05)
                .with_scale(Vec3::new(0.23, 0.42, 0.13)),
            FixtureMarker { kind: "lift" },
        ))
        .observe(on_lift_click);
    for side in [-1.0, 1.0] {
        let x = x0 + side * half_width;
        cube_at(
            parent,
            cube,
            &art.dark_metal,
            x,
            1.39,
            door,
            0.20,
            2.78,
            0.24,
        );
        solid(colliders, x, centre_z, 0.12, depth);
    }
    solid(colliders, x0, back, width, 0.12);
    cube_at(
        parent,
        cube,
        &art.dark_metal,
        x0,
        2.7,
        door,
        width,
        0.26,
        0.24,
    );
    cube_at(
        parent,
        cube,
        &art.cove,
        x0,
        2.71,
        door + 0.14,
        0.72,
        0.08,
        0.04,
    );
    parent
        .spawn((
            Transform::default(),
            Visibility::default(),
            LiftCar { shaft, level },
        ))
        .with_children(|car| {
            // Mount the directory, handrails and light channels to the moving
            // car. These shallow details stay within the existing wall margin.
            cube_at(
                car,
                cube,
                &art.dark_metal,
                x0,
                1.71,
                back + 0.078,
                1.32,
                1.21,
                0.025,
            );
            car.spawn((
                Mesh3d(plane.clone()),
                MeshMaterial3d(art.cabin_directory.clone()),
                Transform::from_xyz(x0, 1.71, back + 0.094)
                    .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2))
                    .with_scale(Vec3::new(1.27, 1., 1.16)),
                Pickable::IGNORE,
                NotShadowCaster,
            ));
            for side in [-1., 1.] {
                cube_at(
                    car,
                    cube,
                    &art.fins,
                    x0 + side * 1.04,
                    1.30,
                    back + 0.073,
                    0.54,
                    2.50,
                    0.014,
                );
                cube_at(
                    car,
                    cube,
                    &art.cove,
                    x0 + side * 0.735,
                    1.30,
                    back + 0.082,
                    0.022,
                    2.48,
                    0.017,
                );
                let x = x0 + side * (half_width - 0.085);
                cube_at(
                    car,
                    cube,
                    &art.metal,
                    x,
                    0.98,
                    centre_z,
                    0.047,
                    0.045,
                    depth - 0.36,
                );
                cube_at(
                    car,
                    cube,
                    &art.dark_metal,
                    x,
                    0.10,
                    centre_z,
                    0.035,
                    0.14,
                    depth - 0.13,
                );
                cube_at(
                    car,
                    cube,
                    &art.cove,
                    x,
                    2.46,
                    centre_z,
                    0.022,
                    0.035,
                    depth - 0.22,
                );
                cube_at(
                    car,
                    cube,
                    &art.cove,
                    x0 + side * 0.91,
                    2.54,
                    centre_z,
                    0.05,
                    0.025,
                    depth - 0.36,
                );
            }
            cube_at(
                car, cube, &art.wood, x0, 0.015, centre_z, width, 0.025, depth,
            );
            cube_at(car, cube, &art.wainscot, x0, 1.3, back, width, 2.6, 0.13);
            cube_at(
                car,
                cube,
                &art.ceiling,
                x0,
                2.62,
                centre_z,
                width,
                0.12,
                depth,
            );
            cube_at(car, cube, &art.cove, x0, 2.55, centre_z, 1.75, 0.035, 0.48);
            cube_at(
                car,
                cube,
                &art.mullion,
                x0,
                0.98,
                back + 0.15,
                2.3,
                0.04,
                0.08,
            );
            for side in [-1.0, 1.0] {
                cube_at(
                    car,
                    cube,
                    &art.wood_dark,
                    x0 + side * half_width,
                    1.35,
                    centre_z,
                    0.12,
                    2.6,
                    depth,
                );
                car.spawn((
                    Mesh3d(cube.clone()),
                    MeshMaterial3d(art.metal.clone()),
                    Transform::from_xyz(x0 + side * half_width / 2.0, 1.3, door)
                        .with_scale(Vec3::new(half_width, 2.59, LIFT_LEAF_DEPTH)),
                    LiftDoor { shaft, side, level },
                    Pickable::IGNORE,
                ));
            }
            car.spawn((
                Mesh3d(cube.clone()),
                MeshMaterial3d(art.cove.clone()),
                Transform::from_xyz(x0 + 1.31, 1.24, door - 0.65)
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
        let lift = travel.lifts.get(part.shaft);
        transform.translation.y = if part.level == active.level {
            lift.car_offset
        } else {
            0.0
        };
        *visibility = if part.level != active.level && lift.locks_movement() {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        };
    }
    for (door, mut transform) in &mut doors {
        let lift = travel.lifts.get(door.shaft);
        let open = if door.level == active.level {
            lift.doors
        } else {
            0.0
        };
        let geometry = door.shaft;
        transform.translation.x =
            geometry.x() + door.side * (geometry.width() / 4.0 + geometry.width() / 2.0 * open);
    }
}

fn spawn_stair_landing(
    parent: &mut ChildSpawnerCommands,
    cube: &Handle<Mesh>,
    art: &Art,
    colliders: &mut CollisionMap,
    links: &StairLinks,
    level: u32,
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
    colliders.solids.extend(links.landing_solids(level));
    for x in [STAIR_LEFT - 0.06, STAIR_RIGHT + 0.06] {
        let mid_z = (STAIR_BOTTOM + STAIR_TOP) / 2.0;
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
    for z in links.closed_landings(level) {
        cube_at(
            parent,
            cube,
            &art.mullion,
            mid_x,
            1.04,
            z,
            width,
            0.07,
            0.065,
        );
        for x in [STAIR_LEFT, mid_x, STAIR_RIGHT] {
            cube_at(parent, cube, &art.mullion, x, 0.50, z, 0.055, 1.0, 0.055);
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
    let parts = stairs::assembly(meshes, art);
    let mid_x = (STAIR_LEFT + STAIR_RIGHT) / 2.0;
    for flight in
        (0..crate::model::building::LEVELS).filter_map(|level| stairs.flight(level, Mouth::Upper))
    {
        let base = floor_base(flight.lower());
        for (mesh, finish) in &parts {
            commands.spawn((
                Mesh3d(mesh.clone()),
                MeshMaterial3d(finish.clone()),
                Transform::from_xyz(mid_x, base, STAIR_BOTTOM),
                Pickable::IGNORE,
            ));
        }
    }
}

pub(crate) const CORD_POSITION: Vec2 = Vec2::new(
    crate::model::layout::CORD_POSITION.0,
    crate::model::layout::CORD_POSITION.1,
);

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
    solid(
        colliders,
        CORD_POSITION.x,
        CORD_POSITION.y,
        CORD_SOLID,
        CORD_SOLID,
    );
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
    for (x, z) in PLANTERS {
        mesh_at(
            parent,
            cylinder,
            &art.ceramic,
            x,
            0.24,
            z,
            Vec3::new(0.46, 0.48, 0.46),
        );
        // A fan of lance-shaped leaves rising from the soil. All use
        // the same small sphere mesh, stretched around a common root.
        mesh_at(
            parent,
            cylinder,
            &art.wood_dark,
            x,
            0.482,
            z,
            Vec3::new(0.395, 0.01, 0.395),
        );
        for n in 0..9 {
            let tilt = 0.14 + n as f32 * 0.087;
            let height = 1.37 - n as f32 * 0.074;
            let rotation = Quat::from_rotation_y(n as f32 * 2.4 + x) * Quat::from_rotation_z(tilt);
            let centre = Vec3::new(x, 0.47, z) + rotation * Vec3::Y * (height * 0.48);
            parent.spawn((
                Mesh3d(sphere.clone()),
                MeshMaterial3d(art.plant.clone()),
                Transform::from_translation(centre)
                    .with_rotation(rotation)
                    .with_scale(Vec3::new(0.36, height / 0.26, 0.91)),
                Pickable::IGNORE,
            ));
        }
        solid(colliders, x, z, PLANTER_SOLID, PLANTER_SOLID);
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

/// Turn toward the visitor or briefly acknowledge a nearby colleague.
#[allow(clippy::too_many_arguments)]
pub(crate) fn sway_figures(
    time: Res<Time>,
    prompt: Res<WorldPrompt>,
    active: Res<ActiveFloor>,
    colliders: Res<CollisionMap>,
    walk: Res<ClickWalk>,
    mut exchange: Local<crate::model::character_motion::Exchange<Entity>>,
    avatar: Query<&Transform, With<Avatar>>,
    mut figures: Query<
        (
            Entity,
            &mut Transform,
            &mut FloorRoutine,
            Option<&SeatedAgent>,
            &FigureMarker,
            &mut Turn,
        ),
        Without<Avatar>,
    >,
    mut chairs: Query<&mut Transform, (Without<FigureMarker>, Without<Avatar>)>,
) {
    let Ok(avatar) = avatar.single() else { return };
    let dt = time.delta_secs().min(0.1);
    let blend = 1.0 - (-8.0 * dt).exp();
    let visitor = avatar.translation.xz();
    exchange.nearby.clear();
    for (entity, transform, routine, agent, marker, _) in figures.iter() {
        let p = transform.translation.xz();
        if marker.level == active.level
            && routine.stride == Vec2::ZERO
            && !routine.welcoming
            && prompt.speaking != Some(entity)
            && walk.visiting() != Some(&marker.room)
            && agent.is_none_or(|a| a.drop < 0.01 && !a.assignment.seated())
            && (12.25..=144.).contains(&visitor.distance_squared(p))
        {
            exchange.nearby.push((entity, p));
        }
    }
    let mut peers = exchange.advance(visitor, &colliders, dt);
    // The two standing models have different eye lines. Only the active
    // pair needs a height comparison, never a lookup for every actor.
    if let [Some((a, left)), Some((b, right))] = &mut peers
        && let Ok([first, second]) = figures.get_many([*a, *b])
    {
        left.drop = 0.09 * (f32::from(second.4.maya) - f32::from(first.4.maya));
        right.drop = -left.drop;
    }
    for (entity, mut transform, mut routine, agent, _, mut turn) in &mut figures {
        routine.exchange = peers
            .iter()
            .flatten()
            .find_map(|&(id, cue)| (id == entity).then_some(cue));
        let delta = avatar.translation - transform.translation;
        let stride = routine.stride;
        let yaw = if stride != Vec2::ZERO {
            stride.x.atan2(stride.y)
        } else if prompt.speaking == Some(entity) || routine.welcoming {
            delta.x.atan2(delta.z)
        } else if let Some(cue) = routine.exchange {
            cue.yaw()
        } else {
            routine.resting_yaw(agent.is_some_and(|a| a.drop > 0.05))
        };
        if stride == Vec2::ZERO {
            let forward = transform.rotation * Vec3::Z;
            let current = forward.x.atan2(forward.z);
            let seated = agent.is_some_and(|a| a.drop > 0.05);
            transform.rotation = Quat::from_rotation_y(turn.advance(current, yaw, seated, dt));
        } else {
            *turn = Turn::default();
            transform.rotation = transform.rotation.slerp(Quat::from_rotation_y(yaw), blend);
        }
        if let Some(agent) = agent {
            // The chair faces -Z at rest, while figure roots face +Z.
            // Match the already-smoothed turn until the occupant rises.
            for part in agent.swivel {
                let Ok(mut chair) = chairs.get_mut(part) else {
                    continue;
                };
                let rotation = if agent.assignment.seated() {
                    transform.rotation * Quat::from_rotation_y(std::f32::consts::PI)
                } else if chair.rotation.xyz().length_squared() > 0.000001 {
                    chair.rotation.slerp(Quat::IDENTITY, blend)
                } else {
                    Quat::IDENTITY
                };
                if chair.rotation != rotation {
                    chair.rotation = rotation;
                }
            }
        }
    }
}

/// Drive every seated colleague through its assignment: the walk from the station to the
/// chair, the sit, and the walk home after a release. Only the active floor's figures move —
/// the collision map is the active floor's, so a preview floor's figures would slide through
/// the wrong geometry. The sit height blends toward `SEATED_DROP` (with a procedural knee bend:
/// neither rig carries a sitting clip — see `model::seating`); the rotation stays with
/// `sway_figures`, whose resting yaw already faces the desk.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(crate) fn update_seating(
    player: Res<PlayerSeat>,
    mut welcome: Local<Welcome<Entity>>,
    mut traffic: Local<crate::model::routine::Traffic>,
    time: Res<Time>,
    active: Res<ActiveFloor>,
    colliders: Res<CollisionMap>,
    prompt: Res<WorldPrompt>,
    walk: Res<ClickWalk>,
    avatar: Query<&Transform, With<Avatar>>,
    mut figures: Query<
        (
            Entity,
            &FigureMarker,
            &mut Transform,
            &mut FloorRoutine,
            Option<&mut SeatedAgent>,
        ),
        Without<Avatar>,
    >,
    passers: Query<&Transform, (With<Errand>, Without<Avatar>, Without<FigureMarker>)>,
) {
    let Ok(visitor) = avatar.single() else { return };
    let here = visitor.translation.xz();
    let dt = time.delta_secs().min(0.1);
    let blend = 1.0 - (-8.0 * dt).exp();
    let nearest = figures
        .iter()
        .filter(|(_, f, t, _, _)| {
            f.level == active.level
                && walk.visiting().is_none_or(|room| room == f.room)
                && here.distance_squared(t.translation.xz()) < 9.
                && colliders.solids.iter().all(|solid| {
                    solid.contains(t.translation.x, t.translation.z)
                        || solid
                            .segment_entry(here.to_array(), t.translation.xz().to_array())
                            .is_none()
                })
        })
        .min_by(|a, b| {
            here.distance_squared(a.2.translation.xz())
                .total_cmp(&here.distance_squared(b.2.translation.xz()))
        })
        .map(|row| row.0);
    // Conversations take priority immediately. A passing walker only
    // attracts a greeting after a moment within clear sight of one person.
    let candidate = nearest.filter(|_| player.walks() && prompt.speaking.is_none());
    let attention = welcome.advance(candidate, dt);
    traffic.track(here, dt);
    for (_, figure, _, routine, agent) in figures.iter() {
        if figure.level == active.level {
            routine.reserve(&mut traffic, agent.map(|a| a.assignment.seat));
        }
    }
    for passer in &passers {
        traffic.occupy(passer.translation.xz());
    }
    for (entity, figure, mut transform, mut routine, agent) in &mut figures {
        if figure.level != active.level {
            continue;
        }
        let mut position = transform.translation.xz();
        let distance = here.distance(position);
        // A guided destination stays exactly where the route found it.
        // Unguided passers can step aside before a greeting takes priority.
        let engaged = walk.visiting() == Some(&figure.room) || prompt.speaking == Some(entity);
        let passing = !engaged
            && (routine.stepping_aside() || (player.walks() && !routine.welcoming))
            && routine.passing(
                &mut position,
                agent.as_ref().map(|a| &a.assignment),
                &colliders,
                &mut traffic,
                dt,
            );
        let approached =
            !passing && player.walks() && prompt.speaking.or(attention) == Some(entity);
        let already_welcoming = routine.welcoming;
        routine.notice(distance, approached, dt);
        if routine.welcoming && !already_welcoming && attention == Some(entity) {
            welcome.started();
        }
        let paused = engaged || routine.welcoming || distance < 1.65;
        let away = if passing || routine.stepping_aside() {
            true
        } else if paused {
            routine.pause_patrol()
        } else {
            routine.patrol(
                &mut position,
                agent.as_ref().map(|a| &a.assignment),
                &colliders,
                &mut traffic,
                dt,
            )
        };
        if let Some(mut seated) = agent {
            if !away {
                routine.desk(
                    &mut seated.assignment,
                    &mut position,
                    &colliders,
                    &player,
                    paused,
                    dt,
                );
            }
            let target = if seated.assignment.seated() {
                seated.settle
            } else {
                0.
            };
            seated.drop += (target - seated.drop) * blend;
            transform.translation.y = -seated.drop * transform.scale.y;
        }
        routine.stride = position - transform.translation.xz();
        transform.translation.x = position.x;
        transform.translation.z = position.y;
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
/// decision is the model's — `WorkCycle::tick` flips each pace at the clock's boundaries (the
/// batch helper `advance_paces` stays in the model for the native suite) — and this system
/// walks the floor's figures one at a time: a reborrow collected out of the query's iterator
/// cannot outlive the item that yielded it.
/// No renderer work: the pace is model state the native suite drives, and the keyed `hud.clock`
/// line is the scenario's honest visible surface.
pub(crate) fn advance_colleague_paces(
    clock: Res<WallClock>,
    mut figures: Query<&mut SeatedAgent, Without<Avatar>>,
) {
    for mut seated in figures.iter_mut() {
        seated.assignment.pace.tick(&clock);
    }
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
pub struct PlayerSeatDrop {
    pub drop: f32,
    pub stride: Vec2,
    pub occupied: bool,
    pub reverse: bool,
}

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

/// The station the seat control offers at the floor's own reach: the decision is the model's
/// (`model::seating::seat_offer`, natively tested), and this adapter only names how near "in
/// reach" is — [`SEAT_RANGE`], the same reach the workstation click uses, so "in reach" means
/// one thing in this world.
pub(crate) fn seat_offer(
    position: Vec2,
    stations: &[(Vec2, String, String)],
) -> Option<(Vec2, String, String)> {
    crate::model::seating::seat_offer(position, stations, SEAT_RANGE)
}

/// The player's own seat machine, the keyed counterpart to the colleague machine above
/// (#2147 G1970.P2.1). A free player is untouched — `world::input::move_avatar` is what holds
/// their motion, and it asks [`PlayerSeat::walks`] before it lets them walk. Once claimed, the
/// avatar walks the straight line to the chair — the same committed walk a colleague's uses, to
/// the point and not around it — so the seat the player ends in is the seat the model says it is.
pub(crate) fn update_player_seat(
    active: Res<ActiveFloor>,
    time: Res<Time>,
    colliders: Res<CollisionMap>,
    mut seat: ResMut<PlayerSeat>,
    mut drop: ResMut<PlayerSeatDrop>,
    mut avatar: Query<&mut Transform, With<Avatar>>,
) {
    if seat.walks() {
        *drop = PlayerSeatDrop::default();
        return;
    }
    let Ok(mut avatar) = avatar.single_mut() else {
        return;
    };
    let dt = time.delta_secs().min(0.1);
    let blend = 1.0 - (-8.0 * dt).exp();
    let mut position = Vec2::new(avatar.translation.x, avatar.translation.z);
    seat.advance(&mut position, &colliders, dt);
    drop.stride = position - avatar.translation.xz();
    drop.occupied = seat.seated();
    drop.reverse = seat.reverse;
    avatar.translation.x = position.x;
    avatar.translation.z = position.y;
    let target = if seat.seated() { SEATED_DROP } else { 0.0 };
    drop.drop = if seat.walks() {
        0.0
    } else {
        drop.drop + (target - drop.drop) * blend
    };
    avatar.translation.y = floor_base(active.level) - drop.drop;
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
    devices: Query<(&WorkstationDevice, &GlobalTransform, &ChildOf)>,
    mut figures: Query<(&FigureMarker, &mut SeatedAgent)>,
    building: Res<BuildingData>,
    (boom, seat, offer): (Res<Boom>, Res<PlayerSeat>, Res<SeatOffer>),
    colliders: Res<CollisionMap>,
    travel: Res<Travel>,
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
        // Pointer and keyboard rank the stations through the same resolver (#3527 BGG.1):
        // range, facing and visibility to the same floor-plan points.
        let rooms = building.0.rooms_on(active.level);
        let layout = map_floor(&rooms);
        let forward = (Quat::from_rotation_y(boom.yaw) * Vec3::NEG_Z).xz();
        let observer = targeting::Observer {
            x: avatar.translation.x,
            z: avatar.translation.z,
            forward_x: forward.x,
            forward_z: forward.y,
            first_person: boom.first_person,
        };
        let eye = avatar.translation + Vec3::Y * 1.6;
        let candidates: Vec<_> = layout
            .points
            .iter()
            .map(|point| {
                let focus = Vec3::new(point.x, avatar.translation.y + 1.0, point.z);
                let visible = crate::world::sightline_clear(
                    Some(&*colliders),
                    active.level,
                    &travel.lifts,
                    eye,
                    focus,
                );
                targeting::Candidate {
                    key: point.room.clone(),
                    x: point.x,
                    z: point.z,
                    visible,
                }
            })
            .collect();
        let chosen = targeting::best(&observer, &candidates, &targeting::Reach::STATION)
            .map(|index| candidates[index].key.clone());
        // Sitting at a desk is being at its screen, whatever the lowered eye line crosses.
        let own = seat.seated() && offer.room == device.room;
        // A click names its monitor. From the side a chair back can hide the desk's centre
        // while the screen itself stays in plain view.
        let screen = position.transform_point(device.probe);
        let seen = targeting::score(
            &observer,
            &targeting::Candidate {
                key: String::new(),
                x: screen.x,
                z: screen.z,
                visible: crate::world::sightline_clear(
                    Some(&*colliders),
                    active.level,
                    &travel.lifts,
                    eye,
                    screen,
                ),
            },
            &targeting::Reach::STATION,
        )
        .is_some();
        if own || seen || chosen.as_deref() == Some(device.room.as_str()) {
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
    figures: Query<(Entity, &FigureMarker, &Transform)>,
    devices: Query<(&WorkstationDevice, &Transform)>,
    cameras: Query<(&Camera, &GlobalTransform)>,
    boom: Res<Boom>,
    colliders: Res<CollisionMap>,
    travel: Res<Travel>,
    mut prompt: ResMut<WorldPrompt>,
    mut selection: ResMut<Selection>,
) {
    if let Ok(avatar) = avatar.single()
        && let Ok((_, figure, _position)) = figures.get(click.entity)
        && figure.level == active.level
    {
        // Pointer and keyboard resolve the same ranked colleague (#3527 BGG.1): range,
        // facing and visibility to the same figure positions.
        let forward = (Quat::from_rotation_y(boom.yaw) * Vec3::NEG_Z).xz();
        let observer = targeting::Observer {
            x: avatar.translation.x,
            z: avatar.translation.z,
            forward_x: forward.x,
            forward_z: forward.y,
            first_person: boom.first_person,
        };
        let eye = avatar.translation + Vec3::Y * 1.6;
        let on_floor: Vec<_> = figures
            .iter()
            .filter(|(_, candidate, _)| candidate.level == active.level)
            .collect();
        let candidates: Vec<_> = on_floor
            .iter()
            .map(|(_, candidate, transform)| {
                let head = transform.translation + Vec3::Y * 1.6;
                let visible = crate::world::sightline_clear(
                    Some(&*colliders),
                    active.level,
                    &travel.lifts,
                    eye,
                    head,
                );
                targeting::Candidate {
                    key: candidate.room.clone(),
                    x: transform.translation.x,
                    z: transform.translation.z,
                    visible,
                }
            })
            .collect();
        let chosen = targeting::best(&observer, &candidates, &targeting::Reach::COLLEAGUE)
            .map(|index| candidates[index].key.clone());
        if chosen.as_deref() == Some(figure.room.as_str()) {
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

/// Four gold registration corners keep the carpet visible below the workstation.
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
    mut mesh: Local<Option<Handle<Mesh>>>,
    mut gold: Local<Option<Handle<StandardMaterial>>>,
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
    let mesh = mesh.get_or_insert_with(|| {
        // Merge all four corners into one draw. The tile transform supplies the footprint.
        let mut corners =
            Mesh::from(Cuboid::new(0.09, 1., 0.015)).translated_by(Vec3::new(0., 0., 0.49));
        for x in [-1., 1.] {
            for z in [-1., 1.] {
                for (w, d, cx, cz) in [(0.23, 0.021, 0.385, 0.485), (0.021, 0.21, 0.485, 0.37)] {
                    let part = Mesh::from(Cuboid::new(w, 1., d)).translated_by(Vec3::new(
                        x * cx,
                        0.,
                        z * cz,
                    ));
                    corners
                        .merge(&part)
                        .expect("selection brackets use indexed boxes");
                }
            }
        }
        meshes.add(corners)
    });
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
    over: On<PointerOver>,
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
    over: On<PointerOver>,
    figures: Query<&FigureMarker>,
    mut hovered: ResMut<Hovered>,
) {
    if let Ok(figure) = figures.get(over.entity) {
        hovered.target = Some(HoverTarget::Colleague(figure.name.clone()));
        hovered.entity = Some(over.entity);
        hovered.position = over.pointer.position;
    }
}

fn on_hover_out(out: On<PointerOut>, mut hovered: ResMut<Hovered>) {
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
pub(crate) fn hover_tooltip(
    prompt: Res<WorldPrompt>,
    hovered: Res<Hovered>,
    mut commands: Commands,
    mut lines: Query<(Entity, &mut Node, &mut Text), With<TooltipLine>>,
) {
    // The speaker already has a nameplate and conversation card.
    let text = tooltip_text(
        hovered
            .target
            .as_ref()
            .filter(|_| prompt.speaking.is_none() || hovered.entity != prompt.speaking),
    );
    let visible = !text.is_empty();
    match lines.iter_mut().next() {
        Some((_, mut node, mut line)) => {
            if line.0 != text {
                line.0 = text;
            }
            place_tooltip(&mut node, hovered.position, visible);
        }
        None if visible => {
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
