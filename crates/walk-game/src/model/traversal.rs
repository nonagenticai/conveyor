//! Geometry shared by the rendered stairs and the grounded controller.

use super::building::{LEVELS, Level};
use super::collision::{AVATAR_RADIUS, Aabb2};

pub use walk_stairs::{Mouth, STAIR_BOTTOM, STAIR_LEFT, STAIR_RIGHT, STAIR_TOP, STOREY_HEIGHT};
pub const STAIR_STEPS: u32 = 20;
pub const STAIR_TREAD: f32 = (STAIR_TOP - STAIR_BOTTOM) / STAIR_STEPS as f32;
pub const STAIR_RISER: f32 = STOREY_HEIGHT / STAIR_STEPS as f32;

pub fn floor_base(level: u32) -> f32 {
    (LEVELS - 1 - level) as f32 * STOREY_HEIGHT
}

pub fn stairwell() -> Aabb2 {
    Aabb2::from_bounds(STAIR_LEFT, STAIR_BOTTOM, STAIR_RIGHT, STAIR_TOP)
}

/// One walkable flight, indexed by its higher floor. The higher landing is south.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StairFlight {
    pub upper: u32,
}

impl StairFlight {
    pub fn lower(self) -> u32 {
        self.upper + 1
    }

    pub fn other(self, floor: u32) -> u32 {
        if floor == self.upper {
            self.lower()
        } else {
            self.upper
        }
    }

    pub fn support_y(self, z: f32) -> f32 {
        floor_base(self.lower()) + walk_stairs::rise_fraction(z) * STOREY_HEIGHT
    }

    pub fn landing(self, z: f32) -> Option<u32> {
        walk_stairs::landing(z).map(|mouth| match mouth {
            Mouth::Lower => self.lower(),
            Mouth::Upper => self.upper,
        })
    }
}

/// Canonical flights indexed by their upper floor in the game's presentation order.
#[derive(Clone, Debug, Default)]
pub struct StairLinks([bool; (LEVELS - 1) as usize]);

impl StairLinks {
    pub(crate) fn load(levels: &[Level]) -> Self {
        const LINKS: &[(&str, &str)] = include!(concat!(env!("OUT_DIR"), "/stair_links.rs"));
        Self::from_codes(levels, LINKS)
    }

    pub fn from_codes(levels: &[Level], links: &[(&str, &str)]) -> Self {
        let mut stairs = Self::default();
        let index = |code: &str| {
            levels
                .iter()
                .find(|level| level.code == code)
                .map(|level| level.index)
        };
        for &(first, second) in links {
            if let (Some(a), Some(b)) = (index(first), index(second))
                && a.abs_diff(b) == 1
                && let Some(connection) = stairs.0.get_mut(a.min(b) as usize)
            {
                *connection = true;
            }
        }
        stairs
    }

    pub fn flight(&self, floor: u32, mouth: Mouth) -> Option<StairFlight> {
        let upper = match mouth {
            Mouth::Lower => floor.checked_sub(1)?,
            Mouth::Upper => floor,
        };
        self.0.get(upper as usize)?.then_some(StairFlight { upper })
    }

    /// The rail's inside face matches the shared crossing bounds. A rail
    /// centred on that face would block the last six centimetres on each side.
    pub fn landing_solids(&self, floor: u32) -> impl Iterator<Item = Aabb2> {
        let left = Aabb2::from_bounds(STAIR_LEFT - 0.12, STAIR_BOTTOM, STAIR_LEFT, STAIR_TOP);
        let right = Aabb2::from_bounds(STAIR_RIGHT, STAIR_BOTTOM, STAIR_RIGHT + 0.12, STAIR_TOP);
        [left, right].into_iter().chain(
            self.closed_landings(floor)
                .map(|z| Aabb2::from_bounds(STAIR_LEFT, z - 0.06, STAIR_RIGHT, z + 0.06)),
        )
    }

    pub fn closed_landings(&self, floor: u32) -> impl Iterator<Item = f32> {
        [(Mouth::Lower, STAIR_BOTTOM), (Mouth::Upper, STAIR_TOP)]
            .into_iter()
            .filter_map(move |(mouth, z)| self.flight(floor, mouth).is_none().then_some(z))
    }

    pub fn entering(&self, floor: u32, from: [f32; 2], to: [f32; 2]) -> Option<StairFlight> {
        self.flight(floor, walk_stairs::entry_mouth(from, to, AVATAR_RADIUS)?)
    }
}

pub const LIFT_X: f32 = 5.85;
pub const LIFT_BACK: f32 = 1.65;
pub const LIFT_DOOR: f32 = 4.65;
pub const LIFT_WIDTH: f32 = 2.8;
pub const LIFT_LEAF_DEPTH: f32 = 0.08;

/// The Kata tower's own lift car, on the west side of the lobby (#3586 BGG.11).
pub const KATA_LIFT_X: f32 = -13.4;
/// The floors the Kata tower lift serves: T2 Kata Office, T1 Kata Management and the three
/// basements (B1–B3).
pub const KATA_STOPS: [u32; 5] = [2, 3, 6, 7, 8];

/// One of the building's two vertical lift shafts.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Shaft {
    /// The main lift, against the east stairs, stopping at all nine floors.
    #[default]
    Main,
    /// The Kata tower lift, serving only [`KATA_STOPS`].
    Kata,
}

const MAIN_STOPS: [u32; LEVELS as usize] = [0, 1, 2, 3, 4, 5, 6, 7, 8];

impl Shaft {
    pub const ALL: [Shaft; 2] = [Shaft::Main, Shaft::Kata];

    pub fn label(self) -> &'static str {
        match self {
            Self::Main => "Main lift",
            Self::Kata => "Kata lift",
        }
    }

    pub fn x(self) -> f32 {
        match self {
            Self::Main => LIFT_X,
            Self::Kata => KATA_LIFT_X,
        }
    }

    pub fn back(self) -> f32 {
        LIFT_BACK
    }

    pub fn door(self) -> f32 {
        LIFT_DOOR
    }

    pub fn width(self) -> f32 {
        LIFT_WIDTH
    }

    pub fn leaf_depth(self) -> f32 {
        LIFT_LEAF_DEPTH
    }

    /// The floors this shaft stops at, ascending.
    pub fn stops(self) -> &'static [u32] {
        match self {
            Self::Main => &MAIN_STOPS,
            Self::Kata => &KATA_STOPS,
        }
    }

    /// Whether this shaft stops at `floor`.
    pub fn serves(self, floor: u32) -> bool {
        self.stops().contains(&floor)
    }

    /// Whether a body at `(x, z)` stands inside this shaft's cabin.
    pub fn inside_lift(self, x: f32, z: f32) -> bool {
        (x - self.x()).abs() < self.width() / 2.0 - AVATAR_RADIUS
            && (self.back() + AVATAR_RADIUS..self.door() - AVATAR_RADIUS).contains(&z)
    }

    /// Whether `(x, z)` stands in the cabin or the lobby directly before its doors.
    pub fn near_lift(self, x: f32, z: f32) -> bool {
        (x - self.x()).abs() < 1.65 && (self.door()..=self.door() + 1.30).contains(&z)
    }

    /// Whether `(x, z)` is in the door's sweep band.
    pub fn in_doorway(self, x: f32, z: f32) -> bool {
        (x - self.x()).abs() < self.width() / 2.0 && (z - self.door()).abs() < 0.40
    }

    /// The leaves slide to the jambs. While their gap is narrower than the body at `x`, stop
    /// the depth sweep at the face of this shaft's door and leave side motion free.
    pub fn stop_at_lift_door(self, x: f32, from_z: f32, to_z: f32, open: f32) -> f32 {
        let offset = (x - self.x()).abs();
        let half_width = self.width() / 2.0;
        if offset >= half_width || offset + AVATAR_RADIUS <= half_width * open {
            return to_z;
        }
        let clearance = AVATAR_RADIUS + self.leaf_depth() / 2.0;
        if from_z >= self.door() && to_z < from_z {
            return to_z.max(from_z.min(self.door() + clearance));
        }
        if from_z < self.door() && to_z > from_z {
            return to_z.min(from_z.max(self.door() - clearance));
        }
        to_z
    }

    /// The cabin footprint for collision and camera checks.
    pub fn cabin(self) -> Aabb2 {
        Aabb2::from_bounds(
            self.x() - self.width() / 2.0,
            self.back(),
            self.x() + self.width() / 2.0,
            self.door(),
        )
    }
}

/// The main shaft's door rule; kept for the single-lift callers and tests.
pub fn stop_at_lift_door(x: f32, from_z: f32, to_z: f32, open: f32) -> f32 {
    Shaft::Main.stop_at_lift_door(x, from_z, to_z, open)
}

/// Whether `(x, z)` stands inside the main shaft's cabin.
pub fn inside_lift(x: f32, z: f32) -> bool {
    Shaft::Main.inside_lift(x, z)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::building::Building;

    #[test]
    fn stair_support_is_continuous_in_both_directions_on_every_pair() {
        let centre = (STAIR_LEFT + STAIR_RIGHT) / 2.0;
        let stairs = Building::load().stairs;
        for upper in 0..LEVELS - 1 {
            let down = stairs
                .entering(upper, [centre, STAIR_TOP], [centre, STAIR_TOP - 0.02])
                .unwrap();
            let up = stairs
                .entering(
                    upper + 1,
                    [centre, STAIR_BOTTOM],
                    [centre, STAIR_BOTTOM + 0.02],
                )
                .unwrap();
            assert_eq!(up, down);
            assert_eq!(down.landing(STAIR_TOP), Some(upper));
            assert_eq!(down.landing(STAIR_BOTTOM), Some(upper + 1));
            assert_eq!(down.landing((STAIR_TOP + STAIR_BOTTOM) / 2.0), None);
            assert!((down.support_y(STAIR_TOP) - floor_base(upper)).abs() < 1e-5);
            assert!((down.support_y(STAIR_BOTTOM) - floor_base(upper + 1)).abs() < 1e-5);
        }
    }

    #[test]
    fn closed_lift_stops_the_body_at_either_door_face() {
        let clearance = AVATAR_RADIUS + LIFT_LEAF_DEPTH / 2.0;
        let lobby_contact = LIFT_DOOR + clearance;
        let car_contact = LIFT_DOOR - clearance;
        for start in [lobby_contact + 0.02, lobby_contact + 0.25] {
            assert_eq!(
                stop_at_lift_door(LIFT_X, start, LIFT_DOOR - 1.0, 0.0),
                lobby_contact
            );
        }
        assert_eq!(
            stop_at_lift_door(LIFT_X, LIFT_DOOR - 1.0, LIFT_DOOR + 1.0, 0.0),
            car_contact
        );
        assert_eq!(
            stop_at_lift_door(LIFT_X, lobby_contact, lobby_contact + 0.1, 0.0),
            lobby_contact + 0.1
        );
    }

    #[test]
    fn lift_opening_uses_the_gap_at_the_body_position() {
        let outside = LIFT_DOOR + 0.5;
        let inside = LIFT_DOOR - 0.5;
        assert_eq!(stop_at_lift_door(LIFT_X, outside, inside, 0.5), inside);
        assert!(stop_at_lift_door(LIFT_X + 0.5, outside, inside, 0.5) > LIFT_DOOR);
        assert_eq!(
            stop_at_lift_door(LIFT_X + 0.5, outside, inside, 1.0),
            inside
        );
        assert_eq!(
            stop_at_lift_door(LIFT_X + LIFT_WIDTH, outside, inside, 0.0),
            inside
        );
    }

    #[test]
    fn the_kata_door_stops_at_the_kata_shaft_only() {
        let kata = Shaft::Kata;
        let clearance = AVATAR_RADIUS + kata.leaf_depth() / 2.0;
        let lobby = kata.door() + clearance;
        assert_eq!(
            kata.stop_at_lift_door(kata.x(), lobby + 0.1, kata.door() - 1.0, 0.0),
            lobby
        );
        assert_eq!(
            stop_at_lift_door(kata.x(), lobby + 0.1, kata.door() - 1.0, 0.0),
            kata.door() - 1.0
        );
        assert_eq!(
            kata.stop_at_lift_door(kata.x(), kata.door() - 1.0, lobby + 0.5, 0.0),
            kata.door() - clearance
        );
        assert_eq!(
            kata.stop_at_lift_door(kata.x(), lobby + 0.1, kata.door() - 1.0, 1.0),
            kata.door() - 1.0
        );
        assert!(kata.inside_lift(kata.x(), kata.door() - 0.8));
        assert!(!Shaft::Main.inside_lift(kata.x(), kata.door() - 0.8));
        assert!(kata.near_lift(kata.x(), kata.door() + 0.5));
        assert!(!Shaft::Main.near_lift(kata.x(), kata.door() + 0.5));
        assert!(kata.serves(2) && kata.serves(3) && kata.serves(8));
        assert!(!kata.serves(5));
        assert!(Shaft::Main.serves(5));
    }

    #[test]
    fn rails_and_end_stops_leave_no_unserved_flight() {
        let stairs = Building::load().stairs;
        assert!(
            stairs
                .entering(5, [STAIR_LEFT, STAIR_TOP], [STAIR_LEFT, STAIR_TOP - 0.02])
                .is_none()
        );
        assert!(
            stairs
                .entering(0, [10.0, STAIR_BOTTOM], [10.0, STAIR_BOTTOM + 0.02])
                .is_none()
        );
        assert!(
            stairs
                .entering(LEVELS - 1, [10.0, STAIR_TOP], [10.0, STAIR_TOP - 0.02])
                .is_none()
        );
    }
}
