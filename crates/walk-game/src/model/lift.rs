//! The main lift's physical controls and fixed-step progression.

use super::building::LEVELS;
use super::traversal::{LIFT_DOOR, LIFT_WIDTH, LIFT_X, floor_base, inside_lift};

const DOOR_TIME: f32 = 0.65;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LiftPhase {
    #[default]
    Closed,
    Calling,
    Opening,
    Open,
    Closing,
    Riding,
}

impl LiftPhase {
    pub fn label(self) -> &'static str {
        match self {
            Self::Closed => "closed",
            Self::Calling => "calling",
            Self::Opening => "opening",
            Self::Open => "open",
            Self::Closing => "closing",
            Self::Riding => "riding",
        }
    }
}

#[derive(Debug, Default)]
pub struct Lift {
    pub phase: LiftPhase,
    pub target: u32,
    pub doors: f32,
    pub car_offset: f32,
    elapsed: f32,
}

impl Lift {
    pub fn locks_movement(&self) -> bool {
        self.phase == LiftPhase::Riding
    }

    pub fn in_use(&self, x: f32, z: f32) -> bool {
        self.phase != LiftPhase::Closed && inside_lift(x, z)
    }

    pub fn can_select_floor(&self, x: f32, z: f32) -> bool {
        self.phase == LiftPhase::Open && inside_lift(x, z) && !in_doorway(x, z)
    }

    /// Begin a ride selected in the cabin. The simulation owns both the choice and departure.
    pub fn ride_to(&mut self, floor: u32, target: u32, x: f32, z: f32) {
        if target < LEVELS && target != floor && self.can_select_floor(x, z) {
            self.target = target;
            self.use_lift(floor, x, z);
        }
    }

    pub fn choose_floor(&mut self, current: u32, delta: i32) {
        let next = (self.target as i32 + delta).clamp(0, LEVELS as i32 - 1) as u32;
        if next == current {
            let skip = next as i32 + delta;
            if (0..LEVELS as i32).contains(&skip) {
                self.target = skip as u32;
            }
        } else {
            self.target = next;
        }
    }

    pub fn use_lift(&mut self, floor: u32, x: f32, z: f32) {
        match self.phase {
            LiftPhase::Closed if near_lift(x, z) => {
                self.target = if floor + 1 < LEVELS {
                    floor + 1
                } else {
                    floor - 1
                };
                self.phase = LiftPhase::Calling;
                self.elapsed = 0.0;
            }
            LiftPhase::Open if inside_lift(x, z) && self.target != floor => {
                self.phase = LiftPhase::Closing;
                self.elapsed = 0.0;
            }
            _ => {}
        }
    }

    /// Advance one simulation tick and return the destination when the car arrives.
    pub fn tick(&mut self, floor: u32, x: f32, z: f32, fixed_dt: f32) -> Option<u32> {
        match self.phase {
            LiftPhase::Closed | LiftPhase::Open => {}
            LiftPhase::Calling => {
                self.elapsed += fixed_dt;
                if self.elapsed >= 0.55 {
                    self.phase = LiftPhase::Opening;
                }
            }
            LiftPhase::Opening => {
                self.doors = (self.doors + fixed_dt / DOOR_TIME).min(1.0);
                if self.doors >= 1.0 {
                    self.phase = LiftPhase::Open;
                }
            }
            LiftPhase::Closing => {
                if in_doorway(x, z) || !inside_lift(x, z) {
                    self.phase = LiftPhase::Opening;
                    return None;
                }
                self.doors = (self.doors - fixed_dt / DOOR_TIME).max(0.0);
                if self.doors <= 0.0 {
                    self.phase = LiftPhase::Riding;
                    self.elapsed = 0.0;
                }
            }
            LiftPhase::Riding => {
                let target = self.target;
                let distance = floor_base(target) - floor_base(floor);
                let duration = 1.1 + 0.48 * target.abs_diff(floor) as f32;
                self.elapsed += fixed_dt;
                let t = (self.elapsed / duration).min(1.0);
                if t >= 1.0 {
                    self.car_offset = 0.0;
                    self.phase = LiftPhase::Opening;
                    self.target = floor;
                    return Some(target);
                }
                self.car_offset = distance * t * t * (3.0 - 2.0 * t);
            }
        }
        None
    }
}

pub fn near_lift(x: f32, z: f32) -> bool {
    (x - LIFT_X).abs() < 1.65 && (LIFT_DOOR..=LIFT_DOOR + 1.30).contains(&z)
}

fn in_doorway(x: f32, z: f32) -> bool {
    (x - LIFT_X).abs() < LIFT_WIDTH / 2.0 && (z - LIFT_DOOR).abs() < 0.40
}
