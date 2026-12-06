//! Vertical circulation: a stair is walked geometry, a lift is a tick-based transit state
//! machine (ECS §6). Nothing here reads a wall clock; the `WorldClock` is the only clock.

use bevy_ecs::prelude::*;

use crate::building::LinkKind;
use crate::component::{
    Avatar, Collider, FloorId, LiftPhase, OnFloor, Position, Vec3, VerticalLink,
};
use crate::message::{FloorChanged, Input, InputIn};
use crate::resource::{SessionState, StairFlight, StairTransit, WorldClock};

// The east stairwell uses the rendered flight's dimensions. The lower mouth is north.
pub(crate) const STAIR_LEFT: f32 = 8.9;
pub(crate) const STAIR_RIGHT: f32 = 12.1;
pub(crate) const STAIR_BOTTOM: f32 = 1.65;
pub(crate) const STAIR_TOP: f32 = 7.25;
/// The storey height one flight climbs.
pub const STOREY_HEIGHT: f32 = 3.6;
/// The lift's call, boarding and per-floor travel, in fixed ticks.
pub const LIFT_CALL_TICKS: u64 = 20;
pub const LIFT_BOARD_TICKS: u64 = 20;
pub const LIFT_TRAVEL_TICKS: u64 = 30;

/// Resolve the stair support after horizontal collision. Keep the active level until the avatar
/// reaches a landing and express height relative to that level's plane.
#[allow(clippy::type_complexity)]
pub fn integrate_stairs(
    mut avatar: Query<(&mut Position, &mut OnFloor, &Collider), With<Avatar>>,
    stairs: Query<(&VerticalLink, &FloorId)>,
    mut transit: ResMut<StairTransit>,
    mut session: ResMut<SessionState>,
    mut changed: MessageWriter<FloorChanged>,
) {
    let Ok((mut position, mut on_floor, body)) = avatar.single_mut() else {
        return;
    };
    let from = on_floor.0;
    let start = transit.step_origin;
    let width = body.half_extents.x;
    let rail_left = STAIR_LEFT + width;
    let rail_right = STAIR_RIGHT - width;
    let position = &mut position.0;

    if transit.flight.is_none() {
        let mut served = stairs
            .iter()
            .filter(|(link, floor)| {
                link.kind == LinkKind::Stair
                    && floor.0 == from
                    && link.upper.0.checked_sub(link.lower.0) == Some(1)
            })
            .peekable();
        if served.peek().is_none() {
            return;
        }
        let mouth = if start.z <= STAIR_BOTTOM && position.z > STAIR_BOTTOM {
            Some(STAIR_BOTTOM)
        } else if start.z >= STAIR_TOP && position.z < STAIR_TOP {
            Some(STAIR_TOP)
        } else {
            None
        };
        if let Some(mouth) = mouth {
            let fraction = (mouth - start.z) / (position.z - start.z);
            let crossing_x = start.x + (position.x - start.x) * fraction;
            if (rail_left..=rail_right).contains(&crossing_x) {
                transit.flight = served
                    .find(|(link, _)| {
                        let landing = if mouth == STAIR_BOTTOM {
                            link.lower
                        } else {
                            link.upper
                        };
                        landing == from
                    })
                    .map(|(link, _)| StairFlight {
                        lower: link.lower,
                        upper: link.upper,
                    });
            }
        }
        if transit.flight.is_none() {
            // The shaft edge blocks side entry and stair mouths with no connection.
            let shaft_left = STAIR_LEFT - width;
            let shaft_right = STAIR_RIGHT + width;
            if (shaft_left..shaft_right).contains(&position.x)
                && position.z > STAIR_BOTTOM
                && position.z < STAIR_TOP
            {
                if start.z <= STAIR_BOTTOM || start.z >= STAIR_TOP {
                    position.z = start.z.clamp(STAIR_BOTTOM, STAIR_TOP);
                } else if start.x <= shaft_left || start.x >= shaft_right {
                    position.x = start.x.clamp(shaft_left, shaft_right);
                }
            }
            return;
        }
    }

    if let Some(flight) = transit.flight {
        position.x = position.x.clamp(rail_left, rail_right);
        let landing = if position.z <= STAIR_BOTTOM {
            Some(flight.lower)
        } else if position.z >= STAIR_TOP {
            Some(flight.upper)
        } else {
            None
        };
        if let Some(to) = landing {
            transit.flight = None;
            position.y = 0.0;
            if from != to {
                on_floor.0 = to;
                session.floor = to;
                changed.write(FloorChanged { from, to });
            }
        } else {
            let slope = (position.z - STAIR_BOTTOM) / (STAIR_TOP - STAIR_BOTTOM);
            let relative = if from == flight.lower {
                slope
            } else {
                slope - 1.0
            };
            position.y = relative * STOREY_HEIGHT;
        }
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
    mut transit: ResMut<StairTransit>,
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
            transit.flight = None;
            position.0 = Vec3::new(lift_position.0.x, 0.0, lift_position.0.z - 1.5);
            changed.write(FloorChanged { from, to: target });
        }
    }
}
