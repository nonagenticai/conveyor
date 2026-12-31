//! The floor layout: the mock's `mapFloor()` ported to plain data.
//!
//! A floor's rooms are grouped into zone bands along the west wall; each band's width is
//! proportional to the square root of its room count, and the rooms are laid out in a grid
//! inside the band. The scene turns these points into desks; the layout itself is pure data so
//! the native tests can pin it without a renderer.

use super::building::Room;
use super::population::is_dynamic_room;

/// The building's floor slab, from the mock's `floorScene()`: x ∈ [-16, 16], z ∈ [-9, 12.6].
pub const SLAB_X: f32 = -16.0;
pub const SLAB_Z: f32 = -9.0;
pub const SLAB_W: f32 = 32.0;
pub const SLAB_D: f32 = 21.6;

/// The room band's depth and its z origin (the mock's `mapFloor`).
pub const BAND_Z: f32 = -8.25;
pub const BAND_D: f32 = 9.72;

/// The glass curtain wall's z and the rail/mullion depth framing it; the scene uses the same
/// constant and the free-slot grid stays clear of the rail.
pub const GLASS_Z: f32 = 12.45;
pub const GLASS_RAIL_DEPTH: f32 = 0.22;
/// The four structural columns near the glazing: their x centres, their z, and the solid and
/// collar extents the floor carries (the scene registers the solid collider).
pub const COLUMN_XS: [f32; 4] = [-12.0, -4.0, 4.0, 12.0];
pub const COLUMN_Z: f32 = 9.0;
pub const COLUMN_SOLID: f32 = 0.62;
pub const COLUMN_CLEARANCE: f32 = 0.615;
/// The four planters in the open aisle and the square solid each one registers.
pub const PLANTERS: [(f32, f32); 4] = [(-13.4, 6.4), (-5.4, 6.4), (5.4, 6.4), (13.4, 6.4)];
pub const PLANTER_SOLID: f32 = 0.55;
/// The clearance a planter's foliage keeps from a dynamic station's occupied box.
pub const PLANTER_CLEARANCE: f32 = 0.65;
/// The andon cord's floor point and the square solid it registers.
pub const CORD_POSITION: (f32, f32) = (0.0, 5.65);
pub const CORD_SOLID: f32 = 0.20;
/// The player's spawn and unsafe-landing point on every floor.
pub const SPAWN_POINT: (f32, f32) = (-3.0, 4.2);
/// The desk body (`StationKind::Desk.footprint()`), chair and standing figure a dynamic
/// station occupies; a native test in `building` pins these to the scene geometry.
pub const DYNAMIC_DESK_FOOTPRINT: (f32, f32) = (1.75, 0.93);
pub const DYNAMIC_CHAIR_WIDTH: f32 = 0.60;
/// The clearance every dynamic slot keeps around its occupied box.
pub const DYNAMIC_MARGIN: f32 = 0.10;

/// The occupied box of one dynamic desk station — desk body, chair and standing figure — with
/// [`DYNAMIC_MARGIN`] on every side: `(min_x, min_z, max_x, max_z)`.
pub fn dynamic_footprint(x: f32, z: f32) -> (f32, f32, f32, f32) {
    let desk_half_w = DYNAMIC_DESK_FOOTPRINT.0 / 2.0;
    let desk_half_d = DYNAMIC_DESK_FOOTPRINT.1 / 2.0;
    let chair_half = DYNAMIC_CHAIR_WIDTH / 2.0;
    let standing_x = x + crate::model::seating::STANDING_X;
    let standing_z = z + crate::model::seating::STANDING_Z;
    let radius = crate::model::collision::COLLEAGUE_RADIUS;
    let chair_z = z + crate::model::seating::CHAIR_Z;
    let minimum_x = (x - desk_half_w).min(x - chair_half);
    let maximum_x = (standing_x + radius)
        .max(x + chair_half)
        .max(x + desk_half_w);
    let minimum_z = z - desk_half_d;
    let maximum_z = (chair_z + chair_half)
        .max(standing_z + radius)
        .max(z + desk_half_d);
    (
        minimum_x - DYNAMIC_MARGIN,
        minimum_z - DYNAMIC_MARGIN,
        maximum_x + DYNAMIC_MARGIN,
        maximum_z + DYNAMIC_MARGIN,
    )
}

/// The free-slot table the reconciled tenant stations occupy on any floor (#3684), computed
/// against the real floor geometry — the walls, the glass rail, the structural columns, the
/// andon cord, the main and Kata lift shafts and lobbies, the stairwell, the planters, the
/// player's spawn point and the authored zone band — and pinned by
/// `every_dynamic_slot_is_clear_of_the_floor_fixtures`. A floor with more dynamic stations than
/// slots reports the rest in [`FloorLayout::overflow`] instead of dropping them.
pub const DYNAMIC_SLOTS: &[(f32, f32)] = &[
    (-8.90, 3.60),
    (-6.10, 3.60),
    (-0.50, 3.60),
    (2.30, 3.60),
    (13.50, 3.60),
    (-8.90, 5.40),
    // Offset the desk behind spawn so a player can pass the standing
    // colleague at slot 1 and turn toward the chair from the cross aisle.
    (-2.95, 5.70),
    (2.30, 5.40),
    (-8.90, 7.20),
    (-3.30, 7.35),
    (-0.50, 7.35),
    (2.30, 7.20),
    (-14.50, 9.00),
    (-8.90, 9.00),
    (-0.50, 9.00),
    (7.90, 9.00),
    (13.50, 9.00),
    (-14.50, 10.80),
    (-11.70, 10.80),
    (-8.90, 10.80),
    (-6.10, 10.80),
    (-3.30, 10.80),
    (-0.50, 10.80),
    (2.30, 10.80),
    (5.10, 10.80),
    (7.90, 10.80),
    (10.70, 10.80),
    (13.50, 10.80),
];

/// The world point of one dynamic-station free slot on any floor, or `None` past the last
/// slot. Slots are deterministic and identical on every storey; the authored layout never
/// moves to make room for them.
pub fn dynamic_slot(index: usize) -> Option<(f32, f32)> {
    DYNAMIC_SLOTS.get(index).copied()
}

/// A zone's band on the floor.
#[derive(Debug, Clone, PartialEq)]
pub struct ZoneBand {
    /// The zone id this band paints.
    pub zone: String,
    /// Left edge.
    pub x: f32,
    /// Far edge.
    pub z: f32,
    /// Width.
    pub w: f32,
    /// Depth.
    pub d: f32,
}

/// One room's station point on the floor.
#[derive(Debug, Clone, PartialEq)]
pub struct RoomPoint {
    /// The room id.
    pub room: String,
    /// World x of the desk centre.
    pub x: f32,
    /// World z of the desk centre.
    pub z: f32,
    /// The position in the band's grid (the mock's `idx`), or the authored count plus the
    /// dynamic slot for a reconciled tenant station.
    pub index: usize,
}

/// A floor's laid-out bands, points and any dynamic stations beyond the slot capacity.
#[derive(Debug, Clone, PartialEq)]
pub struct FloorLayout {
    pub bands: Vec<ZoneBand>,
    pub points: Vec<RoomPoint>,
    /// Dynamic station room ids on the floor that had no free slot: reported, never silently
    /// dropped.
    pub overflow: Vec<String>,
}

/// Lays out one floor exactly as the mock's `mapFloor()` does for the authored rooms; the
/// reconciled tenant stations (`<kind>:<record_id>`) follow in the free-slot grid, never in a
/// zone band, so adding or removing one never moves an authored desk.
///
/// Zone order is the first-appearance order of the rooms, which is what the mock's
/// `new Set(rooms.map(r => r.zone))` produces; room order is the input order.
pub fn map_floor(rooms: &[&Room]) -> FloorLayout {
    let authored: Vec<&Room> = rooms
        .iter()
        .copied()
        .filter(|room| !is_dynamic_room(room))
        .collect();
    let mut zones: Vec<&str> = Vec::new();
    for room in &authored {
        if !zones.contains(&room.zone.as_str()) {
            zones.push(room.zone.as_str());
        }
    }
    let weights: Vec<f32> = zones
        .iter()
        .map(|zone| {
            let count = authored.iter().filter(|room| room.zone == *zone).count();
            (count as f32).sqrt().mul_add(1.8, 0.0).max(2.8)
        })
        .collect();
    let total: f32 = weights.iter().sum();

    let mut bands = Vec::with_capacity(zones.len());
    let mut points = Vec::with_capacity(authored.len());
    let mut start = -15.45_f32;
    for (zone, weight) in zones.iter().zip(weights.iter()) {
        let width = 23.05 * weight / total;
        let x = start + 0.33;
        let z = BAND_Z;
        let w = width - 0.66;
        let d = BAND_D;
        bands.push(ZoneBand {
            zone: (*zone).to_string(),
            x,
            z,
            w,
            d,
        });

        let band_rooms: Vec<&&Room> = authored.iter().filter(|room| room.zone == *zone).collect();
        let cols = band_rooms.len().min((w / 3.15).floor() as usize).max(1);
        let rows = band_rooms.len().div_ceil(cols);
        for (i, room) in band_rooms.iter().enumerate() {
            let row = i / cols;
            let count = cols.min(band_rooms.len() - row * cols);
            let px = x + w * (((i % cols) as f32 + 0.5) / count as f32);
            let pz = z + d * ((row as f32 + 0.53) / rows as f32);
            points.push(RoomPoint {
                room: room.id.clone(),
                x: px,
                z: pz,
                index: i,
            });
        }
        start += width;
    }
    let mut overflow = Vec::new();
    for (slot, room) in rooms
        .iter()
        .copied()
        .filter(|room| is_dynamic_room(room))
        .enumerate()
    {
        match dynamic_slot(slot) {
            Some((x, z)) => points.push(RoomPoint {
                room: room.id.clone(),
                x,
                z,
                index: authored.len() + slot,
            }),
            None => overflow.push(room.id.clone()),
        }
    }
    FloorLayout {
        bands,
        points,
        overflow,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::building::Building;

    #[test]
    fn the_largest_floor_lays_out_every_room() {
        let building = Building::load();
        let rooms = building.rooms_on(5);
        assert_eq!(rooms.len(), 17);
        let layout = map_floor(&rooms);
        assert_eq!(layout.bands.len(), 2, "ops and change");
        assert_eq!(layout.points.len(), 17);
        assert_eq!(layout.bands[0].zone, "ops");
        assert_eq!(layout.bands[1].zone, "change");
        for point in &layout.points {
            assert!(rooms.iter().any(|room| room.id == point.room));
        }
    }

    #[test]
    fn every_point_sits_inside_its_zone_band() {
        let building = Building::load();
        for level in 0..crate::model::building::LEVELS {
            let rooms = building.rooms_on(level);
            let layout = map_floor(&rooms);
            for point in &layout.points {
                let room = rooms.iter().find(|room| room.id == point.room).unwrap();
                let band = layout
                    .bands
                    .iter()
                    .find(|band| band.zone == room.zone)
                    .unwrap();
                assert!(
                    point.x >= band.x && point.x <= band.x + band.w,
                    "{} x {} outside band [{}, {}]",
                    point.room,
                    point.x,
                    band.x,
                    band.x + band.w
                );
                assert!(
                    point.z >= band.z && point.z <= band.z + band.d,
                    "{} z {} outside band",
                    point.room,
                    point.z
                );
            }
        }
    }

    #[test]
    fn the_layout_fits_the_slab() {
        let building = Building::load();
        for level in 0..crate::model::building::LEVELS {
            let layout = map_floor(&building.rooms_on(level));
            for band in &layout.bands {
                assert!(
                    band.x >= SLAB_X,
                    "band {} starts left of the slab",
                    band.zone
                );
                assert!(
                    band.x + band.w <= SLAB_X + SLAB_W,
                    "band {} ends right of the slab",
                    band.zone
                );
                assert!(band.z >= SLAB_Z);
                assert!(band.z + band.d <= SLAB_Z + SLAB_D);
            }
        }
    }

    type Rect = (f32, f32, f32, f32);

    fn rects_overlap(a: Rect, b: Rect) -> bool {
        a.0 < b.2 && b.0 < a.2 && a.1 < b.3 && b.1 < a.3
    }

    fn rect_point_distance(a: Rect, px: f32, pz: f32) -> f32 {
        let dx = (a.0 - px).max(0.0).max(px - a.2);
        let dz = (a.1 - pz).max(0.0).max(pz - a.3);
        dx.hypot(dz)
    }

    #[test]
    fn every_dynamic_slot_is_clear_of_the_floor_fixtures() {
        use crate::model::collision::{AVATAR_RADIUS, WALL_THICKNESS};
        use crate::model::traversal::{
            LIFT_WIDTH, STAIR_BOTTOM, STAIR_LEFT, STAIR_RIGHT, STAIR_TOP, Shaft,
        };

        let lift_jamb = 0.12;
        let stairs: Rect = (
            STAIR_LEFT - 0.12,
            STAIR_BOTTOM,
            STAIR_RIGHT + 0.12,
            STAIR_TOP + 0.15,
        );
        let cord: Rect = (
            CORD_POSITION.0 - CORD_SOLID / 2.0,
            CORD_POSITION.1 - CORD_SOLID / 2.0,
            CORD_POSITION.0 + CORD_SOLID / 2.0,
            CORD_POSITION.1 + CORD_SOLID / 2.0,
        );
        let column_half = COLUMN_SOLID.max(COLUMN_CLEARANCE) / 2.0;
        let inner_x_min = SLAB_X + WALL_THICKNESS;
        let inner_x_max = SLAB_X + SLAB_W - WALL_THICKNESS;
        let inner_z_min = SLAB_Z + WALL_THICKNESS;
        let glass_rail = GLASS_Z - GLASS_RAIL_DEPTH / 2.0;
        let authored_clear_z = BAND_Z + BAND_D + 1.4;
        let planter_clear = PLANTER_SOLID / 2.0 + PLANTER_CLEARANCE;

        assert_eq!(DYNAMIC_SLOTS.len(), 28, "the verified free-slot capacity");
        for (index, &(x, z)) in DYNAMIC_SLOTS.iter().enumerate() {
            assert_eq!(
                dynamic_slot(index),
                Some((x, z)),
                "slot {index} is reachable by index"
            );
            let footprint = dynamic_footprint(x, z);
            assert!(
                footprint.0 >= inner_x_min && footprint.2 <= inner_x_max,
                "slot {index} at ({x}, {z}) crosses the west or east wall"
            );
            assert!(
                footprint.1 >= inner_z_min,
                "slot {index} at ({x}, {z}) crosses the north wall"
            );
            assert!(
                footprint.3 <= glass_rail,
                "slot {index} at ({x}, {z}) reaches the glass rail ({GLASS_Z})"
            );
            assert!(
                footprint.1 >= authored_clear_z,
                "slot {index} at ({x}, {z}) intrudes on the authored zone band"
            );
            for shaft in Shaft::ALL {
                let body: Rect = (
                    shaft.x() - LIFT_WIDTH / 2.0 - lift_jamb,
                    shaft.back(),
                    shaft.x() + LIFT_WIDTH / 2.0 + lift_jamb,
                    shaft.door(),
                );
                let lobby: Rect = (
                    shaft.x() - 1.65,
                    shaft.door(),
                    shaft.x() + 1.65,
                    shaft.door() + 1.30,
                );
                assert!(
                    !rects_overlap(footprint, body),
                    "slot {index} at ({x}, {z}) overlaps the {} shaft",
                    shaft.label()
                );
                assert!(
                    !rects_overlap(footprint, lobby),
                    "slot {index} at ({x}, {z}) enters the {} lobby",
                    shaft.label()
                );
            }
            assert!(
                !rects_overlap(footprint, cord),
                "slot {index} at ({x}, {z}) overlaps the andon cord"
            );
            assert!(
                rect_point_distance(footprint, SPAWN_POINT.0, SPAWN_POINT.1) >= AVATAR_RADIUS,
                "slot {index} at ({x}, {z}) covers the spawn point"
            );
            assert!(
                !rects_overlap(footprint, stairs),
                "slot {index} at ({x}, {z}) overlaps the stairwell"
            );
            for column in COLUMN_XS {
                let column_rect: Rect = (
                    column - column_half,
                    COLUMN_Z - column_half,
                    column + column_half,
                    COLUMN_Z + column_half,
                );
                assert!(
                    !rects_overlap(footprint, column_rect),
                    "slot {index} at ({x}, {z}) overlaps the column at x={column}"
                );
            }
            for (px, pz) in PLANTERS {
                assert!(
                    rect_point_distance(footprint, px, pz) >= planter_clear,
                    "slot {index} at ({x}, {z}) crowds the planter at ({px}, {pz})"
                );
            }
            for (earlier, &(ex, ez)) in DYNAMIC_SLOTS.iter().enumerate().take(index) {
                assert!(
                    !rects_overlap(footprint, dynamic_footprint(ex, ez)),
                    "slot {index} at ({x}, {z}) overlaps slot {earlier} at ({ex}, {ez})"
                );
            }
        }
        assert!(dynamic_slot(DYNAMIC_SLOTS.len()).is_none());
    }

    #[test]
    fn a_floor_past_the_slot_capacity_reports_its_unplaced_stations() {
        let items: Vec<serde_json::Value> = (0..30)
            .map(|i| {
                serde_json::json!({
                    "id": format!("p{i:02}"),
                    "key": format!("P{i}"),
                    "name": format!("Project {i}"),
                    "status": "active"
                })
            })
            .collect();
        let mut population = crate::model::population::Population::new();
        population.apply(&crate::model::population::RecordReads {
            projects: Some(serde_json::json!({"items": items})),
            ..Default::default()
        });
        let mut building = Building::load();
        assert!(population.apply_to_building(&mut building));
        let plan = crate::building::plan_floor(&building, 4).expect("the O2 floor plans");
        let placed: Vec<&str> = plan
            .stations
            .iter()
            .filter(|station| station.room.starts_with("project:"))
            .map(|station| station.room.as_str())
            .collect();
        assert_eq!(placed.len(), DYNAMIC_SLOTS.len(), "every slot is used");
        assert_eq!(
            plan.stations.len(),
            10 + DYNAMIC_SLOTS.len(),
            "the ten authored O2 rooms stay plus the placed stations"
        );
        assert_eq!(
            plan.overflow.len(),
            30 - DYNAMIC_SLOTS.len(),
            "past the capacity the remaining stations are reported, not dropped"
        );
        let mut reported: Vec<&str> = placed
            .iter()
            .copied()
            .chain(plan.overflow.iter().map(String::as_str))
            .collect();
        reported.sort_unstable();
        let mut expected: Vec<String> = (0..30).map(|i| format!("project:p{i:02}")).collect();
        expected.sort_unstable();
        assert_eq!(
            reported,
            expected.iter().map(String::as_str).collect::<Vec<_>>(),
            "every dynamic room is placed or reported in overflow exactly once"
        );
        assert_eq!(
            building.rooms_on(4).len(),
            10 + 30,
            "the directory still lists every room on the floor"
        );
    }

    #[test]
    fn the_authored_points_do_not_move_when_dynamic_stations_are_added() {
        let mut building = Building::load();
        let authored_rooms = building.rooms_on(5);
        let authored = map_floor(&authored_rooms);
        let mut population = crate::model::population::Population::new();
        population.apply(&crate::model::population::RecordReads {
            wbs: vec![(
                "p1".to_string(),
                serde_json::json!({"items": [{
                    "kind": "work_package",
                    "title": "Package one",
                    "status": "in_progress",
                    "card_id": "c1"
                }]}),
            )],
            ..Default::default()
        });
        assert!(population.apply_to_building(&mut building));
        let rooms = building.rooms_on(5);
        assert_eq!(
            rooms.len(),
            18,
            "17 authored rooms plus the one dynamic work package"
        );
        let layout = map_floor(&rooms);
        assert_eq!(
            layout.bands, authored.bands,
            "the zone bands are the authored bands"
        );
        assert_eq!(layout.points.len(), 18);
        assert_eq!(
            &layout.points[..17],
            authored.points.as_slice(),
            "the authored points are unchanged"
        );
        let dynamic = &layout.points[17];
        assert_eq!(dynamic.room, "work-package:c1");
        assert_eq!((dynamic.x, dynamic.z), dynamic_slot(0).unwrap());
        assert!(layout.overflow.is_empty());
    }
}
