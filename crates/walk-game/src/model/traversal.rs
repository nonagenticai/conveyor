//! Geometry shared by the rendered stairs and the grounded controller.

use super::building::LEVELS;
use super::collision::{AVATAR_RADIUS, Aabb2};

pub const STOREY_HEIGHT: f32 = 3.6;
pub const STAIR_LEFT: f32 = 8.9;
pub const STAIR_RIGHT: f32 = 12.1;
pub const STAIR_BOTTOM: f32 = 1.65;
pub const STAIR_TOP: f32 = 7.25;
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

    pub fn entering(floor: u32, x: f32, from_z: f32, to_z: f32) -> Option<Self> {
        if !(STAIR_LEFT + AVATAR_RADIUS..=STAIR_RIGHT - AVATAR_RADIUS).contains(&x) {
            return None;
        }
        if from_z >= STAIR_TOP && to_z < STAIR_TOP && floor + 1 < LEVELS {
            return Some(Self { upper: floor });
        }
        if from_z <= STAIR_BOTTOM && to_z > STAIR_BOTTOM && floor > 0 {
            return Some(Self { upper: floor - 1 });
        }
        None
    }

    pub fn support_y(self, z: f32) -> f32 {
        let fraction = ((z - STAIR_BOTTOM) / (STAIR_TOP - STAIR_BOTTOM)).clamp(0.0, 1.0);
        floor_base(self.lower()) + fraction * STOREY_HEIGHT
    }

    pub fn landing(self, z: f32) -> Option<u32> {
        if z >= STAIR_TOP {
            Some(self.upper)
        } else if z <= STAIR_BOTTOM {
            Some(self.lower())
        } else {
            None
        }
    }
}

pub const LIFT_X: f32 = 5.85;
pub const LIFT_BACK: f32 = 1.65;
pub const LIFT_DOOR: f32 = 4.65;
pub const LIFT_WIDTH: f32 = 2.8;
pub const LIFT_LEAF_DEPTH: f32 = 0.08;

/// The leaves slide to the jambs. While their gap is narrower than the body at
/// `x`, stop the depth sweep at the face of the door and leave side motion free.
pub fn stop_at_lift_door(x: f32, from_z: f32, to_z: f32, open: f32) -> f32 {
    let offset = (x - LIFT_X).abs();
    let half_width = LIFT_WIDTH / 2.0;
    if offset >= half_width || offset + AVATAR_RADIUS <= half_width * open {
        return to_z;
    }

    let clearance = AVATAR_RADIUS + LIFT_LEAF_DEPTH / 2.0;
    if from_z >= LIFT_DOOR && to_z < from_z {
        return to_z.max(from_z.min(LIFT_DOOR + clearance));
    }
    if from_z < LIFT_DOOR && to_z > from_z {
        return to_z.min(from_z.max(LIFT_DOOR - clearance));
    }
    to_z
}

pub fn inside_lift(x: f32, z: f32) -> bool {
    (x - LIFT_X).abs() < LIFT_WIDTH / 2.0 - AVATAR_RADIUS
        && (LIFT_BACK + AVATAR_RADIUS..LIFT_DOOR - AVATAR_RADIUS).contains(&z)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stair_support_is_continuous_in_both_directions_on_every_pair() {
        let centre = (STAIR_LEFT + STAIR_RIGHT) / 2.0;
        for upper in 0..LEVELS - 1 {
            let down = StairFlight::entering(upper, centre, STAIR_TOP, STAIR_TOP - 0.02).unwrap();
            let up = StairFlight::entering(upper + 1, centre, STAIR_BOTTOM, STAIR_BOTTOM + 0.02)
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
    fn rails_and_end_stops_leave_no_unserved_flight() {
        assert!(StairFlight::entering(5, STAIR_LEFT, STAIR_TOP, STAIR_TOP - 0.02).is_none());
        assert!(StairFlight::entering(0, 10.0, STAIR_BOTTOM, STAIR_BOTTOM + 0.02).is_none());
        assert!(StairFlight::entering(LEVELS - 1, 10.0, STAIR_TOP, STAIR_TOP - 0.02).is_none());
    }
}
