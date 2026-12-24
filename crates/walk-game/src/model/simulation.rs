//! Timing and discrete controls shared by the rendered game and its native replay.

use std::collections::VecDeque;
use std::time::Duration;

use bevy_ecs::prelude::Resource;

use crate::model::building::LEVELS;
use crate::model::lift::{Lift, LiftPhase, near_lift};
use crate::model::traversal::Shaft;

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

    /// Resolve a press against both cars (#3586 BGG.11): the shaft the player stands in or
    /// before takes the press; the floor keys change floor only when neither car is in use.
    pub fn apply_cars(
        self,
        main: &mut Lift,
        kata: &mut Lift,
        floor: u32,
        x: f32,
        z: f32,
    ) -> PressOutcome {
        match self {
            Self::Floor(delta) => {
                let car = if main.in_use(x, z) {
                    main
                } else if kata.in_use(x, z) {
                    kata
                } else {
                    if let Some(target) = floor.checked_add_signed(delta)
                        && target < LEVELS
                    {
                        return PressOutcome::ChangeFloor(target);
                    }
                    return PressOutcome::Handled;
                };
                if car.phase == LiftPhase::Open {
                    car.choose_floor(floor, delta);
                }
            }
            Self::Interact
                if !Shaft::Main.near_lift(x, z)
                    && !Shaft::Kata.near_lift(x, z)
                    && !main.in_use(x, z)
                    && !kata.in_use(x, z) =>
            {
                return PressOutcome::InspectRoom;
            }
            Self::Interact | Self::UseLift => {
                let car =
                    if main.in_use(x, z) || (!kata.in_use(x, z) && Shaft::Main.near_lift(x, z)) {
                        main
                    } else {
                        kata
                    };
                car.use_lift(floor, x, z);
            }
            Self::RideTo(target) => {
                if main.can_select_floor(x, z) {
                    main.ride_to(floor, target, x, z);
                } else if kata.can_select_floor(x, z) {
                    kata.ride_to(floor, target, x, z);
                }
            }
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

/// The floor's wall clock: the simulated time accumulated across the fixed ticks.
///
/// The clock advances only through [`WallClock::tick`], which the simulation calls once per
/// fixed step — a stalled frame adds nothing it did not simulate, and a native replay drives
/// the same steps as the rendered game (#2147 G1970.P4.2).
#[derive(Debug, Clone, Default, PartialEq, Resource)]
pub struct WallClock {
    elapsed: Duration,
}

impl WallClock {
    /// Accumulate one fixed step.
    pub fn tick(&mut self) {
        self.elapsed += STEP;
    }

    /// The simulated time the floor has lived through.
    pub fn elapsed(&self) -> Duration {
        self.elapsed
    }

    /// The whole seconds the floor's clock shows.
    pub fn seconds(&self) -> u64 {
        self.elapsed.as_secs()
    }
}

/// The pace one NPC is at: the figure is either working or idle.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Pace {
    #[default]
    Idle,
    Working,
}

/// One NPC's work cycle: the pace it is at, and the wall-clock time the pace holds until.
///
/// The cycle is deterministic — [`WorkCycle::tick`] flips the pace only when the clock reaches
/// `until` — so a native replay can assert the exact boundary steps (#2147 G1970.P4.2).
#[derive(Debug, Clone, PartialEq)]
pub struct WorkCycle {
    pace: Pace,
    until: Duration,
}

impl WorkCycle {
    /// The stretch a working NPC holds its pace for.
    pub const WORK_FOR: Duration = Duration::from_secs(20);
    /// The idle stretch between work cycles.
    pub const IDLE_FOR: Duration = Duration::from_secs(5);

    /// A freshly planted NPC starts out working.
    pub fn new() -> Self {
        Self {
            pace: Pace::Working,
            until: Self::WORK_FOR,
        }
    }

    /// The pace the NPC is at right now.
    pub fn pace(&self) -> Pace {
        self.pace
    }

    /// Advance against the floor's clock, flipping the pace at every boundary the clock has
    /// reached. Returns whether the pace flipped on this call.
    pub fn tick(&mut self, clock: &WallClock) -> bool {
        let elapsed = clock.elapsed();
        if elapsed < self.until {
            return false;
        }
        self.pace = match self.pace {
            Pace::Working => Pace::Idle,
            Pace::Idle => Pace::Working,
        };
        self.until = elapsed
            + match self.pace {
                Pace::Working => Self::WORK_FOR,
                Pace::Idle => Self::IDLE_FOR,
            };
        true
    }
}

impl Default for WorkCycle {
    fn default() -> Self {
        Self::new()
    }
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
