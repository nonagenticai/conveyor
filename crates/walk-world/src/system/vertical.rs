//! Vertical circulation: a stair is walked geometry, a lift is a tick-based transit state
//! machine (ECS §6). Nothing here reads a wall clock; the `WorldClock` is the only clock.

use bevy_ecs::prelude::*;

use crate::building::LinkKind;
use crate::component::{
    Avatar, FloorId, LiftPhase, OnFloor, Position, StairAxis, Vec2, Vec3, Velocity, VerticalLink,
};
use crate::message::{FloorChanged, Input, InputIn};
use crate::resource::{SessionState, StairLeg, StairTransit, WorldClock};
use crate::scene::{STAIR_DOWN, STAIR_UP};
use crate::system::collision::STEP_SECS;

/// How close the avatar must be to the stair tread to take it.
pub const STAIR_REACH: f32 = 0.8;
/// The storey height one flight climbs, mirroring the renderer's constant.
pub const STOREY_HEIGHT: f32 = 3.6;
/// The horizontal length of one flight, in floor units.
pub const STAIR_RUN: f32 = 5.6;
/// The approach heading must be within about 45° of the flight axis to start the flight.
pub const STAIR_ENTRY_ALIGNMENT: f32 = 0.707;
/// The lift's call, boarding and per-floor travel, in fixed ticks.
pub const LIFT_CALL_TICKS: u64 = 20;
pub const LIFT_BOARD_TICKS: u64 = 20;
pub const LIFT_TRAVEL_TICKS: u64 = 30;

/// Walk a stair flight (ECS §6): the height follows the lane, retreat returns to the departure
/// floor, and only reaching the opposite landing changes the active floor.
#[allow(clippy::type_complexity)]
pub fn integrate_stairs(
    mut avatar: Query<(&mut Position, &mut OnFloor, &Velocity), With<Avatar>>,
    stairs: Query<(&Position, &VerticalLink, &StairAxis), Without<Avatar>>,
    mut transit: ResMut<StairTransit>,
    mut session: ResMut<SessionState>,
    mut changed: MessageWriter<FloorChanged>,
) {
    let Ok((mut position, mut on_floor, velocity)) = avatar.single_mut() else {
        return;
    };

    if let Some(leg) = transit.0.as_mut() {
        // A flight is tick-based: the step is the fixed timestep, never the render frame.
        let along = velocity.0.x * leg.dir.x + velocity.0.z * leg.dir.z;
        leg.distance = (leg.distance + along * STEP_SECS).clamp(0.0, STAIR_RUN);
        let progress = leg.distance / STAIR_RUN;
        let sign = if leg.ascending() { 1.0 } else { -1.0 };
        // The height is reasserted every tick, including stopped, because collision clears y.
        position.0 = Vec3::new(
            leg.node.x + leg.dir.x * leg.distance,
            sign * progress * STOREY_HEIGHT,
            leg.node.z + leg.dir.z * leg.distance,
        );
        if leg.distance <= 0.0 {
            // Retreat: back at the departure landing, the active floor never changed.
            position.0 = Vec3::new(
                leg.node.x - leg.dir.x * (STAIR_REACH * 0.5),
                0.0,
                leg.node.z - leg.dir.z * (STAIR_REACH * 0.5),
            );
            transit.0 = None;
        } else if leg.distance >= STAIR_RUN {
            let from = leg.departure;
            let to = leg.target();
            on_floor.0 = to;
            session.floor = to;
            // Arrive beside the opposite stair on the new floor, clear of its tread.
            let arrival = if leg.ascending() {
                STAIR_DOWN
            } else {
                STAIR_UP
            };
            position.0 = Vec3::new(arrival.x, 0.0, arrival.z + 1.2);
            changed.write(FloorChanged { from, to });
            transit.0 = None;
        }
        return;
    }

    // A stair is walked, not stood on: only a moving, head-on approach starts a flight.
    let speed = (velocity.0.x * velocity.0.x + velocity.0.z * velocity.0.z).sqrt();
    if speed <= 0.0 {
        return;
    }
    let heading = Vec2::new(velocity.0.x / speed, velocity.0.z / speed);
    for (stair, link, axis) in &stairs {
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
        if heading.x * axis.0.x + heading.z * axis.0.z < STAIR_ENTRY_ALIGNMENT {
            continue;
        }
        // The landing is served from behind the node; the far end is not an entrance.
        if (position.0.x - stair.0.x) * axis.0.x + (position.0.z - stair.0.z) * axis.0.z >= 0.0 {
            continue;
        }
        transit.0 = Some(StairLeg {
            lower: link.lower,
            upper: link.upper,
            node: Vec2::new(stair.0.x, stair.0.z),
            dir: axis.0,
            distance: 0.0,
            departure: on_floor.0,
        });
        // Step onto the first tread on the entry tick.
        position.0 = Vec3::new(stair.0.x, 0.0, stair.0.z);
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
