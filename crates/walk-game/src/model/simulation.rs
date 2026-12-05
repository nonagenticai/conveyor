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
