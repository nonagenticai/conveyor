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

/// The free-slot grid the reconciled tenant stations occupy on a floor (#3684): two rows of
/// seven stations in the open aisle south of the zone bands (z 8.9 and 11.3), clear of the
/// main and Kata lifts, the stairwell and the planters.
pub const DYNAMIC_COLUMNS: usize = 7;
pub const DYNAMIC_ROWS: usize = 2;
pub const DYNAMIC_SLOTS: usize = DYNAMIC_COLUMNS * DYNAMIC_ROWS;
const DYNAMIC_X0: f32 = -13.5;
const DYNAMIC_DX: f32 = 3.25;
const DYNAMIC_Z0: f32 = 8.9;
const DYNAMIC_DZ: f32 = 2.4;

/// The world point of one dynamic-station free slot on any floor, or `None` past the last
/// slot. Slots are deterministic and identical on every storey; the authored layout never
/// moves to make room for them.
pub fn dynamic_slot(index: usize) -> Option<(f32, f32)> {
    if index >= DYNAMIC_SLOTS {
        return None;
    }
    let column = index % DYNAMIC_COLUMNS;
    let row = index / DYNAMIC_COLUMNS;
    Some((
        DYNAMIC_X0 + column as f32 * DYNAMIC_DX,
        DYNAMIC_Z0 + row as f32 * DYNAMIC_DZ,
    ))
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

/// A floor's laid-out bands and points.
#[derive(Debug, Clone, PartialEq)]
pub struct FloorLayout {
    pub bands: Vec<ZoneBand>,
    pub points: Vec<RoomPoint>,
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
    for (slot, room) in rooms
        .iter()
        .copied()
        .filter(|room| is_dynamic_room(room))
        .enumerate()
    {
        let Some((x, z)) = dynamic_slot(slot) else {
            break;
        };
        points.push(RoomPoint {
            room: room.id.clone(),
            x,
            z,
            index: authored.len() + slot,
        });
    }
    FloorLayout { bands, points }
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

    #[test]
    fn every_dynamic_slot_sits_in_the_open_slab_clear_of_the_fixtures() {
        let mut seen = Vec::new();
        for index in 0..DYNAMIC_SLOTS {
            let (x, z) = dynamic_slot(index).expect("a slot in the grid");
            assert!(x >= SLAB_X && x <= SLAB_X + SLAB_W, "slot {index} x {x}");
            assert!(z >= SLAB_Z && z <= SLAB_Z + SLAB_D, "slot {index} z {z}");
            assert!(
                z > BAND_Z + BAND_D + 0.5,
                "slot {index} clears the zone bands"
            );
            assert!(
                !crate::model::traversal::stairwell().contains(x, z),
                "slot {index} avoids the stairs"
            );
            assert!(
                !crate::model::traversal::Shaft::ALL
                    .into_iter()
                    .any(|shaft| shaft.inside_lift(x, z) || shaft.near_lift(x, z)),
                "slot {index} avoids the lifts"
            );
            for (px, pz) in [(-13.4_f32, 6.4_f32), (-5.4, 6.4), (5.4, 6.4), (13.4, 6.4)] {
                assert!(
                    (x - px).hypot(z - pz) > 1.2,
                    "slot {index} avoids the planter at ({px}, {pz})"
                );
            }
            assert!(
                !seen.contains(&(x.to_bits(), z.to_bits())),
                "slot {index} is distinct"
            );
            seen.push((x.to_bits(), z.to_bits()));
        }
        assert!(dynamic_slot(DYNAMIC_SLOTS).is_none());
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
    }
}
