//! Vertical circulation: a stair is walked geometry, a lift is a tick-based transit state
//! machine (ECS §6). Nothing here reads a wall clock; the `WorldClock` is the only clock.

use bevy_ecs::prelude::*;

use crate::building::LinkKind;
use crate::component::{
    Avatar, FloorId, LiftPhase, OnFloor, Position, Vec3, Velocity, VerticalLink,
};
use crate::message::{FloorChanged, Input, InputIn};
use crate::resource::{SessionState, WorldClock};
use crate::scene::{STAIR_DOWN, STAIR_UP};

/// How close the avatar must be to the stair tread to take it.
pub const STAIR_REACH: f32 = 0.8;
/// The lift's call, boarding and per-floor travel, in fixed ticks.
pub const LIFT_CALL_TICKS: u64 = 20;
pub const LIFT_BOARD_TICKS: u64 = 20;
pub const LIFT_TRAVEL_TICKS: u64 = 30;

#[allow(clippy::type_complexity)]
pub fn integrate_stairs(
    mut avatar: Query<(&mut Position, &mut OnFloor, &Velocity), With<Avatar>>,
    stairs: Query<(&Position, &VerticalLink), Without<Avatar>>,
    mut session: ResMut<SessionState>,
    mut changed: MessageWriter<FloorChanged>,
) {
    let Ok((mut position, mut on_floor, velocity)) = avatar.single_mut() else {
        return;
    };
    if velocity.0.x == 0.0 && velocity.0.z == 0.0 {
        // A stair is walked, not stood on.
        return;
    }
    for (stair, link) in &stairs {
        if link.kind != LinkKind::Stair {
            continue;
        }
        if link.lower != on_floor.0 && link.upper != on_floor.0 {
            continue;
        }
        let dx = stair.0.x - position.0.x;
        let dz = stair.0.z - position.0.z;
        if dx * dx + dz * dz > STAIR_REACH * STAIR_REACH {
            continue;
        }
        let up = link.lower == on_floor.0;
        let to = if up { link.upper } else { link.lower };
        let from = on_floor.0;
        on_floor.0 = to;
        session.floor = to;
        // Arrive beside the opposite stair on the new floor, clear of its tread.
        let arrival = if up { STAIR_DOWN } else { STAIR_UP };
        position.0 = Vec3::new(arrival.x, 0.0, arrival.z + 1.2);
        changed.write(FloorChanged { from, to });
        break;
    }
}

#[allow(clippy::type_complexity)]
pub fn lift_transit(
    clock: Res<WorldClock>,
    mut reader: MessageReader<InputIn>,
    // The shaft is the one vertical link with no floor: stairs carry a `FloorId`, so this
    // query matches exactly one entity and `single_mut` cannot hit the stairs.
    mut lift: Query<(&mut VerticalLink, &Position), (Without<Avatar>, Without<FloorId>)>,
    mut avatar: Query<(&mut Position, &mut OnFloor), With<Avatar>>,
    mut session: ResMut<SessionState>,
    mut changed: MessageWriter<FloorChanged>,
) {
    let Ok((mut link, lift_position)) = lift.single_mut() else {
        return;
    };
    if link.kind != LinkKind::Lift {
        return;
    }
    let Ok((mut position, mut on_floor)) = avatar.single_mut() else {
        return;
    };
    let tick = clock.tick;

    for InputIn(input) in reader.read() {
        let Input::UseLift { to } = input else {
            continue;
        };
        if *to == on_floor.0 || to.0 < link.lower.0 || to.0 > link.upper.0 {
            continue;
        }
        if link.state.phase != LiftPhase::Idle {
            continue;
        }
        link.state.target = Some(*to);
        if link.state.at == on_floor.0 {
            link.state.phase = LiftPhase::Boarded;
            link.state.due_tick = tick + LIFT_BOARD_TICKS;
        } else {
            link.state.phase = LiftPhase::Arriving;
            link.state.due_tick = tick + LIFT_CALL_TICKS;
        }
    }

    if tick < link.state.due_tick {
        return;
    }
    match link.state.phase {
        LiftPhase::Idle => {}
        LiftPhase::Arriving => {
            link.state.at = on_floor.0;
            link.state.phase = LiftPhase::Boarded;
            link.state.due_tick = tick + LIFT_BOARD_TICKS;
        }
        LiftPhase::Boarded => {
            let Some(target) = link.state.target else {
                return;
            };
            let levels = u64::from(target.0.abs_diff(link.state.at.0)).max(1);
            link.state.phase = LiftPhase::Traveling;
            link.state.due_tick = tick + LIFT_TRAVEL_TICKS * levels;
        }
        LiftPhase::Traveling => {
            let Some(target) = link.state.target.take() else {
                return;
            };
            let from = on_floor.0;
            link.state.at = target;
            link.state.phase = LiftPhase::Idle;
            on_floor.0 = target;
            session.floor = target;
            position.0 = Vec3::new(lift_position.0.x, 0.0, lift_position.0.z - 1.5);
            changed.write(FloorChanged { from, to: target });
        }
    }
}
