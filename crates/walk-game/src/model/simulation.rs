//! Timing and discrete controls shared by the rendered game and its native replay.

use std::collections::VecDeque;
use std::time::Duration;

use bevy_ecs::prelude::Resource;

use crate::model::building::LEVELS;
use crate::model::lift::{Lift, LiftPhase, near_lift};

/// One step at 60 Hz, rounded to the closest nanosecond.
pub const STEP: Duration = Duration::from_nanos(16_666_667);
/// Limit a stalled frame to six whole steps while retaining its fractional carry.
pub const MAX_FRAME_DELTA: Duration = Duration::from_nanos(6 * STEP.as_nanos() as u64);

#[derive(Clone, Copy)]
pub enum Press {
    Floor(i32),
    Interact,
    UseLift,
    RideTo(u32),
}

pub enum PressOutcome {
    Handled,
    InspectRoom,
    ChangeFloor(u32),
}

impl Press {
    /// Resolve a captured edge against the player's position on its simulation tick.
    pub fn apply(self, lift: &mut Lift, floor: u32, x: f32, z: f32) -> PressOutcome {
        match self {
            Self::Floor(delta) => {
                if lift.in_use(x, z) {
                    if lift.phase == LiftPhase::Open {
                        lift.choose_floor(floor, delta);
                    }
                } else if let Some(target) = floor.checked_add_signed(delta)
                    && target < LEVELS
                {
                    return PressOutcome::ChangeFloor(target);
                }
            }
            Self::Interact if !lift.in_use(x, z) && !near_lift(x, z) => {
                return PressOutcome::InspectRoom;
            }
            Self::Interact | Self::UseLift => lift.use_lift(floor, x, z),
            Self::RideTo(target) => lift.ride_to(floor, target, x, z),
        }
        PressOutcome::Handled
    }
}

/// Edges survive frames without a tick and are removed when processed.
#[derive(Default, Resource)]
pub struct Presses(pub VecDeque<Press>);

/// A stair or lift landing waits here until the frame installs the new floor's collision map.
#[derive(Default, Resource)]
pub struct PhysicalArrival {
    pub target: Option<u32>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::traversal::{LIFT_DOOR, LIFT_X};

    #[test]
    fn a_direct_lift_choice_needs_an_open_occupied_car_and_a_different_floor() {
        let floor = 5;
        let aboard = 3.2;
        let lobby = LIFT_DOOR + 0.6;
        let mut lift = Lift::default();
        Press::RideTo(0).apply(&mut lift, floor, LIFT_X, lobby);
        assert_eq!(lift.phase, LiftPhase::Closed);

        Press::UseLift.apply(&mut lift, floor, LIFT_X, lobby);
        for _ in 0..100 {
            assert_eq!(lift.tick(floor, LIFT_X, lobby, STEP.as_secs_f32()), None);
        }
        assert_eq!(lift.phase, LiftPhase::Open);
        let previous = lift.target;
        for (target, z) in [
            (0, lobby),
            (0, LIFT_DOOR - 0.36),
            (floor, aboard),
            (LEVELS, aboard),
        ] {
            Press::RideTo(target).apply(&mut lift, floor, LIFT_X, z);
            assert_eq!(lift.phase, LiftPhase::Open);
            assert_eq!(lift.target, previous);
        }

        Press::RideTo(0).apply(&mut lift, floor, LIFT_X, aboard);
        assert_eq!(lift.phase, LiftPhase::Closing);
        Press::RideTo(2).apply(&mut lift, floor, LIFT_X, aboard);
        assert_eq!(lift.target, 0);
        let arrived = (0..400).find_map(|_| lift.tick(floor, LIFT_X, aboard, STEP.as_secs_f32()));
        assert_eq!(arrived, Some(0));
        assert_eq!(lift.phase, LiftPhase::Opening);
    }
}
