//! The nine-floor content (plan §7.1 `bevy/building`, F-UI3): the station kinds the mock draws,
//! the floor plan the scene furnishes and the spec asserts, and the per-floor fixtures.
//!
//! The plan is plain data, so the native half is testable without a renderer; `scene` and
//! `inventory` are wasm-only and consume it.

use crate::model::building::{Building, LEVELS};
use crate::model::collision::{Aabb2, COLLEAGUE_RADIUS, CharacterBody, CollisionMap};
use crate::model::layout::map_floor;

#[cfg(target_arch = "wasm32")]
pub mod inventory;
#[cfg(target_arch = "wasm32")]
pub mod materials;
#[cfg(target_arch = "wasm32")]
pub mod scene;
pub mod workstations;

/// The top storey. This crate's floor indices are top-down: 0 is S2, which has no Change
/// Management side and therefore no andon cord (SPEC §4.1, ECS §3).
pub const TOP_LEVEL: u32 = 0;

/// The four station kinds the mock's room seed carries (`desk`, `board`, `council`, `server`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum StationKind {
    Desk,
    Board,
    Council,
    Server,
}

impl StationKind {
    pub const ALL: [StationKind; 4] = [
        StationKind::Desk,
        StationKind::Board,
        StationKind::Council,
        StationKind::Server,
    ];

    /// The model's `kind` string.
    pub fn code(self) -> &'static str {
        match self {
            StationKind::Desk => "desk",
            StationKind::Board => "board",
            StationKind::Council => "council",
            StationKind::Server => "server",
        }
    }

    pub fn from_code(code: &str) -> Option<Self> {
        StationKind::ALL
            .into_iter()
            .find(|kind| kind.code() == code)
    }

    /// The station's footprint (width, depth) in metres, from the mock's `desk`/`display`/
    /// `server` geometry.
    pub fn footprint(self) -> (f32, f32) {
        match self {
            StationKind::Desk => (1.75, 0.93),
            StationKind::Board => (2.02, 0.45),
            StationKind::Council => (2.45, 1.2),
            StationKind::Server => (1.36, 0.94),
        }
    }

    /// The station's tallest point in metres: the label anchor and the sheet's lens.
    pub fn height(self) -> f32 {
        match self {
            StationKind::Desk => 1.23,
            StationKind::Board => 1.83,
            StationKind::Council => 1.09,
            StationKind::Server => 2.38,
        }
    }
}

/// One room's station on a floor, placed by the mock's `mapFloor` layout.
#[derive(Clone, Debug, PartialEq)]
pub struct Station {
    pub room: String,
    pub label: String,
    pub agent: String,
    pub role: String,
    pub task: String,
    pub kind: StationKind,
    pub zone: String,
    /// The zone's accent colour (`#rrggbb`), the station's material tint.
    pub colour: String,
    pub x: f32,
    pub z: f32,
    pub index: usize,
}

/// The fixtures a floor carries. The lift and the stairs are on every floor; the andon cord
/// hangs on every floor below the top.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Fixtures {
    pub lift: bool,
    pub stairs: bool,
    pub cord: bool,
}

/// One floor's content plan: its identity, its stations in layout order, its fixtures and any
/// dynamic tenant stations beyond the free-slot capacity (reported, never drawn).
#[derive(Clone, Debug, PartialEq)]
pub struct FloorPlan {
    pub level: u32,
    pub code: String,
    pub title: String,
    pub name: String,
    pub stations: Vec<Station>,
    pub fixtures: Fixtures,
    pub overflow: Vec<String>,
}

/// One andon cord per floor below the top; the top floor has no Change Management side.
pub fn has_andon(level: u32) -> bool {
    level > TOP_LEVEL && level < LEVELS
}

/// Derive one floor's plan from the building data. `None` for a level outside the building.
pub fn plan_floor(building: &Building, level: u32) -> Option<FloorPlan> {
    let floor = building.level(level)?;
    let rooms = building.rooms_on(level);
    let layout = map_floor(&rooms);
    let mut stations = Vec::with_capacity(layout.points.len());
    for point in &layout.points {
        let room = rooms.iter().find(|room| room.id == point.room)?;
        let kind = StationKind::from_code(&room.kind)?;
        let colour = building
            .zone(&room.zone)
            .map(|zone| zone.colour.clone())
            .unwrap_or_default();
        stations.push(Station {
            room: room.id.clone(),
            label: room.label.clone(),
            agent: room.agent.clone(),
            role: room.role.clone(),
            task: room.task.clone(),
            kind,
            zone: room.zone.clone(),
            colour,
            x: point.x,
            z: point.z,
            index: point.index,
        });
    }
    Some(FloorPlan {
        level,
        code: floor.code.clone(),
        title: floor.title.clone(),
        name: floor.name.clone(),
        stations,
        fixtures: Fixtures {
            lift: true,
            stairs: true,
            cord: has_andon(level),
        },
        overflow: layout.overflow,
    })
}

/// The station counts per kind, in `StationKind::ALL` order.
pub fn counts(plan: &FloorPlan) -> [usize; 4] {
    StationKind::ALL.map(|kind| plan.stations.iter().filter(|s| s.kind == kind).count())
}

/// A swivel chair has a 28 cm caster radius and a back extending 30 cm.
pub const CHAIR_WIDTH: f32 = 0.60;

/// Match the rendered furniture. The walking controller adds the player's
/// radius when sweeping, so the boxes themselves need no extra aisle margin.
pub fn station_collider_size(kind: StationKind) -> (f32, f32) {
    match kind {
        StationKind::Desk | StationKind::Council => kind.footprint(),
        StationKind::Board => (1.90, 0.36), // including the two feet
        StationKind::Server => (1.36, 1.01), // including the front screen
    }
}

pub fn register_station(map: &mut CollisionMap, station: &Station) {
    let (w, d) = station_collider_size(station.kind);
    let offset = match station.kind {
        StationKind::Board => -0.18,
        StationKind::Server => 0.035,
        _ => 0.,
    };
    map.add(Aabb2::from_centre(station.x, station.z + offset, w, d));
    let mut chair = |dx, dz| {
        map.add(Aabb2::from_centre(
            station.x + dx,
            station.z + dz,
            CHAIR_WIDTH,
            CHAIR_WIDTH,
        ));
    };
    match station.kind {
        StationKind::Desk => chair(0., crate::model::seating::CHAIR_Z),
        StationKind::Council => {
            chair(-0.8, 0.92);
            chair(0.8, 0.92);
            chair(0., -0.92);
        }
        _ => {}
    }
}

pub fn colleague_body(station: &Station) -> CharacterBody {
    CharacterBody {
        // Beside the desk, not in front of it. The old approach point (+1.55 on the aisle
        // side) stood the figure between the camera and the monitor, so its silhouette
        // covered the monitor's projected point: a click aimed at the workstation landed
        // on the colleague and the destination never opened (#1970 WALK-STATIONS.1, measured
        // at both a 0.6 m and a 2.5 m strafe). At this offset the sight line to the monitor
        // clears the figure from the aisle side; a seated colleague still takes the chair.
        x: station.x + crate::model::seating::STANDING_X,
        z: station.z + crate::model::seating::STANDING_Z,
        radius: COLLEAGUE_RADIUS,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn approach_desk_beside_chair_and_stop_at_actual_furniture() {
        let building = Building::load();
        let floor = plan_floor(&building, 5).unwrap();
        let desk = floor
            .stations
            .iter()
            .find(|s| s.room == "customer")
            .unwrap();
        let mut map = CollisionMap::default();
        register_station(&mut map, desk);
        let radius = crate::model::collision::AVATAR_RADIUS;
        let approach = |x| map.resolve(desk.x + x, desk.z + 3., 0., -4., radius).1 - desk.z;
        assert!((approach(0.) - (0.62 + 0.30 + radius)).abs() < 0.001);
        assert!((approach(-0.73) - (0.465 + radius)).abs() < 0.001);
        assert!((approach(0.73) - (0.465 + radius)).abs() < 0.001);
    }

    #[test]
    fn council_chairs_block_both_sides_without_sealing_the_centre_aisle() {
        let floor = plan_floor(&Building::load(), 1).unwrap();
        let table = floor
            .stations
            .iter()
            .find(|s| s.kind == StationKind::Council)
            .unwrap();
        let mut map = CollisionMap::default();
        register_station(&mut map, table);
        let radius = crate::model::collision::AVATAR_RADIUS;
        for (x, side, expected) in [
            (0., -1., 1.22),
            (0., 1., 0.60),
            (-0.8, 1., 1.22),
            (0.8, 1., 1.22),
        ] {
            let z = map
                .resolve(table.x + x, table.z + side * 3., 0., -side * 4., radius)
                .1;
            assert!(((z - table.z) * side - expected - radius).abs() < 0.001);
        }
    }

    #[test]
    fn every_room_on_every_floor_is_planned_with_its_kind() {
        let building = Building::load();
        for level in 0..LEVELS {
            let plan = plan_floor(&building, level).expect("a level in the building plans");
            assert_eq!(
                plan.stations.len(),
                building.rooms_on(level).len(),
                "level {level}: every room is one station"
            );
            for station in &plan.stations {
                assert!(!station.label.is_empty(), "{} is labelled", station.room);
                assert!(!station.role.is_empty(), "{} has its role", station.room);
                assert!(
                    crate::model::building::hex_to_srgb(&station.colour).is_some(),
                    "{} zone colour {} parses",
                    station.room,
                    station.colour
                );
            }
        }
        assert!(plan_floor(&building, LEVELS).is_none());
    }

    #[test]
    fn the_station_kinds_match_the_mocks_seed() {
        let building = Building::load();
        let mut totals = [0usize; 4];
        // The mock's makeState() room seed, per level in this crate's top-down order.
        let expected = [
            [1, 2, 2, 0],  // 0 S2
            [0, 1, 2, 0],  // 1 S1
            [11, 1, 3, 0], // 2 T2
            [5, 4, 2, 0],  // 3 T1 (plus the research office board)
            [7, 3, 0, 0],  // 4 O2
            [14, 3, 0, 0], // 5 O1 (13 + the customer home room)
            [0, 2, 0, 2],  // 6 B1
            [0, 1, 0, 3],  // 7 B2
            [0, 1, 0, 3],  // 8 B3
        ];
        for (level, row) in expected.iter().enumerate() {
            let plan = plan_floor(&building, level as u32).expect("plans");
            let got = counts(&plan);
            assert_eq!(&got, row, "level {level} station counts");
            for (total, count) in totals.iter_mut().zip(got) {
                *total += count;
            }
        }
        // 73 rooms: 38 desks, 18 boards, 9 councils, 8 racks.
        assert_eq!(totals, [38, 18, 9, 8]);
    }

    #[test]
    fn the_andon_cord_hangs_on_every_floor_below_the_top() {
        let building = Building::load();
        for level in 0..LEVELS {
            let plan = plan_floor(&building, level).expect("plans");
            assert_eq!(
                plan.fixtures.cord,
                level > TOP_LEVEL,
                "level {level} cord rule"
            );
            assert!(plan.fixtures.lift);
            assert!(plan.fixtures.stairs);
        }
        assert!(!has_andon(TOP_LEVEL));
        assert!(has_andon(LEVELS - 1));
        assert!(!has_andon(LEVELS));
    }

    #[test]
    fn the_kind_codes_round_trip() {
        for kind in StationKind::ALL {
            assert_eq!(StationKind::from_code(kind.code()), Some(kind));
        }
        assert_eq!(StationKind::from_code("cabinet"), None);
    }

    #[test]
    fn the_dynamic_slot_footprint_matches_the_desk_and_chair_geometry() {
        use crate::model::layout::{DYNAMIC_CHAIR_WIDTH, DYNAMIC_DESK_FOOTPRINT};
        assert_eq!(DYNAMIC_DESK_FOOTPRINT, StationKind::Desk.footprint());
        assert_eq!(DYNAMIC_CHAIR_WIDTH, CHAIR_WIDTH);
    }
}
