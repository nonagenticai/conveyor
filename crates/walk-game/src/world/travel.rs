//! Adapts the fixed-step lift cars to the avatar and floor presentation.

use bevy::prelude::*;

use crate::model::lift::Lifts;
use crate::model::traversal::{StairFlight, floor_base};

use super::{ActiveFloor, Avatar, PendingFloor, PhysicalArrival};

pub use crate::model::lift::{LiftPhase, near_lift};

#[derive(Resource, Default)]
pub struct Travel {
    pub stairs: Option<StairFlight>,
    /// Both lift cars: the main lift and the Kata tower lift (#3586 BGG.11).
    pub lifts: Lifts,
}

impl Travel {
    pub fn reset(&mut self) {
        *self = Self::default();
    }
}

pub fn tick_lift(
    time: Res<Time<Fixed>>,
    active: Res<ActiveFloor>,
    mut travel: ResMut<Travel>,
    pending: Res<PendingFloor>,
    mut arrival: ResMut<PhysicalArrival>,
    mut avatar: Query<&mut Transform, With<Avatar>>,
) {
    if pending.0.is_some() || arrival.target.is_some() {
        return;
    }
    let Ok(mut avatar) = avatar.single_mut() else {
        return;
    };
    let position = avatar.translation;
    let riding = travel.lifts.locks_movement();
    let target = travel
        .lifts
        .tick(active.level, position.x, position.z, time.delta_secs());
    if let Some(target) = target {
        avatar.translation.y = floor_base(target);
        arrival.target = Some(target);
    } else if riding {
        avatar.translation.y = floor_base(active.level) + travel.lifts.car_offset();
    }
}
