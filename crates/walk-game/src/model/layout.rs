//! The floor layout: the mock's `mapFloor()` ported to plain data.
//!
//! A floor's rooms are grouped into zone bands along the west wall; each band's width is
//! proportional to the square root of its room count, and the rooms are laid out in a grid
//! inside the band. The scene turns these points into desks; the layout itself is pure data so
//! the native tests can pin it without a renderer.

use super::building::Room;

/// The building's floor slab, from the mock's `floorScene()`: x ∈ [-16, 16], z ∈ [-9, 12.6].
pub const SLAB_X: f32 = -16.0;
pub const SLAB_Z: f32 = -9.0;
pub const SLAB_W: f32 = 32.0;
pub const SLAB_D: f32 = 21.6;

/// The room band's depth and its z origin (the mock's `mapFloor`).
pub const BAND_Z: f32 = -8.25;
pub const BAND_D: f32 = 9.72;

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
    /// The position in the band's grid (the mock's `idx`).
    pub index: usize,
}

/// A floor's laid-out bands and points.
#[derive(Debug, Clone, PartialEq)]
pub struct FloorLayout {
    pub bands: Vec<ZoneBand>,
    pub points: Vec<RoomPoint>,
}

/// Lays out one floor exactly as the mock's `mapFloor()` does.
///
/// Zone order is the first-appearance order of the rooms, which is what the mock's
/// `new Set(rooms.map(r => r.zone))` produces; room order is the input order.
pub fn map_floor(rooms: &[&Room]) -> FloorLayout {
    let mut zones: Vec<&str> = Vec::new();
    for room in rooms {
        if !zones.contains(&room.zone.as_str()) {
            zones.push(room.zone.as_str());
        }
    }
    let weights: Vec<f32> = zones
        .iter()
        .map(|zone| {
            let count = rooms.iter().filter(|room| room.zone == *zone).count();
            (count as f32).sqrt().mul_add(1.8, 0.0).max(2.8)
        })
        .collect();
    let total: f32 = weights.iter().sum();

    let mut bands = Vec::with_capacity(zones.len());
    let mut points = Vec::with_capacity(rooms.len());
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

        let band_rooms: Vec<&&Room> = rooms.iter().filter(|room| room.zone == *zone).collect();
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
        assert_eq!(rooms.len(), 16);
        let layout = map_floor(&rooms);
        assert_eq!(layout.bands.len(), 2, "ops and change");
        assert_eq!(layout.points.len(), 16);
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
}
