//! Physical circulation. Directory and deep-link requests still use `PendingFloor`.

use bevy::prelude::*;

use crate::model::building::LEVELS;
use crate::model::traversal::{
    LIFT_DOOR, LIFT_WIDTH, LIFT_X, StairFlight, floor_base, inside_lift,
};

use super::{ActiveFloor, Avatar, PendingFloor};

const DOOR_TIME: f32 = 0.65;

#[derive(Clone, Copy, PartialEq, Eq, Default)]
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

#[derive(Resource, Default)]
pub struct Travel {
    pub stairs: Option<StairFlight>,
    pub lift: LiftPhase,
    pub lift_target: u32,
    pub doors: f32,
    pub car_offset: f32,
    pub physical_arrival: bool,
    elapsed: f32,
}

impl Travel {
    pub fn reset(&mut self) {
        *self = Self::default();
    }

    pub fn lift_locks_movement(&self) -> bool {
        self.lift == LiftPhase::Riding
    }

    pub fn lift_in_use(&self, x: f32, z: f32) -> bool {
        self.lift != LiftPhase::Closed && inside_lift(x, z)
    }

    pub fn choose_floor(&mut self, current: u32, delta: i32) {
        let next = (self.lift_target as i32 + delta).clamp(0, LEVELS as i32 - 1) as u32;
        if next == current {
            let skip = next as i32 + delta;
            if (0..LEVELS as i32).contains(&skip) {
                self.lift_target = skip as u32;
            }
        } else {
            self.lift_target = next;
        }
    }

    pub fn use_lift(&mut self, floor: u32, x: f32, z: f32) {
        match self.lift {
            LiftPhase::Closed if near_lift(x, z) => {
                self.lift_target = if floor + 1 < LEVELS {
                    floor + 1
                } else {
                    floor - 1
                };
                self.lift = LiftPhase::Calling;
                self.elapsed = 0.0;
            }
            LiftPhase::Open if inside_lift(x, z) && self.lift_target != floor => {
                self.lift = LiftPhase::Closing;
                self.elapsed = 0.0;
            }
            _ => {}
        }
    }
}

pub fn near_lift(x: f32, z: f32) -> bool {
    (x - LIFT_X).abs() < 1.65 && (LIFT_DOOR..=LIFT_DOOR + 1.30).contains(&z)
}

pub fn tick_lift(
    time: Res<Time>,
    active: Res<ActiveFloor>,
    mut travel: ResMut<Travel>,
    mut pending: ResMut<PendingFloor>,
    mut avatar: Query<&mut Transform, With<Avatar>>,
) {
    let Ok(mut avatar) = avatar.single_mut() else {
        return;
    };
    let position = avatar.translation;
    let dt = time.delta_secs().min(0.10);
    match travel.lift {
        LiftPhase::Closed | LiftPhase::Open => {}
        LiftPhase::Calling => {
            travel.elapsed += dt;
            if travel.elapsed >= 0.55 {
                travel.lift = LiftPhase::Opening;
            }
        }
        LiftPhase::Opening => {
            travel.doors = (travel.doors + dt / DOOR_TIME).min(1.0);
            if travel.doors >= 1.0 {
                travel.lift = LiftPhase::Open;
            }
        }
        LiftPhase::Closing => {
            let in_threshold = (position.x - LIFT_X).abs() < LIFT_WIDTH / 2.0
                && (position.z - LIFT_DOOR).abs() < 0.40;
            if in_threshold || !inside_lift(position.x, position.z) {
                travel.lift = LiftPhase::Opening;
                return;
            }
            travel.doors = (travel.doors - dt / DOOR_TIME).max(0.0);
            if travel.doors <= 0.0 {
                travel.lift = LiftPhase::Riding;
                travel.elapsed = 0.0;
            }
        }
        LiftPhase::Riding => {
            let target = travel.lift_target;
            let from_y = floor_base(active.level);
            let distance = floor_base(target) - from_y;
            let duration = 1.1 + 0.48 * target.abs_diff(active.level) as f32;
            travel.elapsed += dt;
            let t = (travel.elapsed / duration).min(1.0);
            travel.car_offset = distance * t * t * (3.0 - 2.0 * t);
            avatar.translation.y = from_y + travel.car_offset;
            if t >= 1.0 {
                travel.car_offset = 0.0;
                travel.lift = LiftPhase::Opening;
                travel.lift_target = active.level;
                travel.physical_arrival = true;
                pending.0 = Some(target);
            }
        }
    }
}
