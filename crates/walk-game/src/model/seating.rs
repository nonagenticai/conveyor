//! Seat occupancy: the deterministic seat plan and the seated-agent state machine.
//!
//! Every desk room's figure — the one spawned for it, in the floor's layout order — is that
//! desk's seated agent. The plan is plain data (no renderer, no ECS), so the native tests drive
//! the whole machine: assigned → moving → seated → released → returning → standing. Movement is
//! a straight line resolved by the floor's existing collision sweep, so a colleague slides along
//! whatever solid already stops the avatar with.
//!
//! The seated pose is a documented compromise: neither rig carries a sitting clip (Sam's clips
//! are Idle_Standing, Walk_Relaxed, Walk_Brisk, Jog; Maya ships a single idle), so a seated
//! colleague is lowered to seat height by [`SEATED_DROP`] and its idle clip is frozen on a
//! deterministic frame (`world::character::drive_avatar`). The drop sinks the rig's straight
//! legs below the slab; the opaque floor hides them from the boom camera's eye level.

use bevy_math::Vec2;

use super::collision::{COLLEAGUE_RADIUS, CollisionMap};

/// The chair's offset from the station body: `spawn_chair` puts the task chair here, and the
/// seat is the chair.
pub const CHAIR_Z: f32 = 0.62;
/// The colleague's standing point beside the station — the figure's spawn and its return point.
pub const STANDING_X: f32 = 0.72;
pub const STANDING_Z: f32 = 1.55;
/// A colleague's pace to and from the seat, in metres per second — slower than the avatar's
/// walk, so the shift reads as a person rather than a courier.
pub const SEAT_SPEED: f32 = 1.05;
/// Arrival epsilon at the seat or the standing point, in metres.
pub const SEAT_ARRIVE: f32 = 0.04;
/// How far the figure is lowered when seated, in metres (see the module note on the pose).
pub const SEATED_DROP: f32 = 0.35;
/// Seconds after a floor is furnished before its shift starts. Colleagues stand at their
/// stations — the look every e2e colleague interaction pins — and only then walk to their
/// seats. The delay is deterministic per floor visit (the clock starts when the floor is
/// furnished) and outlasts the longest e2e colleague phase, so the specs keep seeing the
/// standing floor while a played floor fills up.
pub const SHIFT_START: f32 = 120.0;
/// Per-figure stagger, in seconds, so a floor's colleagues do not walk in lockstep.
pub const SHIFT_STAGGER: f32 = 0.4;

/// One colleague's place in the occupancy machine.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SeatingPhase {
    /// Assigned to the seat, standing at the station until the shift starts.
    Assigned,
    /// Walking to the seat.
    Moving,
    /// Seated at the desk.
    Seated,
    /// Released: walking back toward the standing point.
    Returning,
    /// Standing at the station again; the shift is over for this floor visit.
    Standing,
}

/// One colleague's seat assignment: where it stands, where it sits, when the shift starts and
/// where the machine currently is.
#[derive(Debug, Clone, PartialEq)]
pub struct SeatAssignment {
    /// The standing point beside the station (the figure's spawn and its return point).
    pub home: Vec2,
    /// The chair beside the station.
    pub seat: Vec2,
    /// Seconds after the floor is furnished before the walk starts (staggered by spawn index).
    pub start_after: f32,
    /// The current phase.
    pub phase: SeatingPhase,
    /// The assignment's own clock, advanced by [`SeatAssignment::advance`].
    age: f32,
}

impl SeatAssignment {
    /// A fresh assignment: the colleague stands until the shift starts.
    pub fn new(home: Vec2, seat: Vec2, start_after: f32) -> Self {
        Self {
            home,
            seat,
            start_after,
            phase: SeatingPhase::Assigned,
            age: 0.0,
        }
    }

    /// Advance one step: the clock runs, and Moving/Returning walk a straight line toward the
    /// target, resolved by the floor's collision sweep. Returns the phase after the step.
    pub fn advance(
        &mut self,
        position: &mut Vec2,
        colliders: &CollisionMap,
        dt: f32,
    ) -> SeatingPhase {
        self.age += dt;
        match self.phase {
            SeatingPhase::Assigned => {
                if self.age >= self.start_after {
                    self.phase = SeatingPhase::Moving;
                }
            }
            SeatingPhase::Moving | SeatingPhase::Returning => {
                let target = match self.phase {
                    SeatingPhase::Moving => self.seat,
                    _ => self.home,
                };
                let to_target = target - *position;
                let distance = to_target.length();
                if distance <= SEAT_ARRIVE {
                    *position = target;
                    self.phase = match self.phase {
                        SeatingPhase::Moving => SeatingPhase::Seated,
                        _ => SeatingPhase::Standing,
                    };
                } else {
                    let step = to_target * ((SEAT_SPEED * dt) / distance).min(1.0);
                    // The plan's y is the world z; `resolve` takes (x, z, dx, dz).
                    let (x, z) =
                        colliders.resolve(position.x, position.y, step.x, step.y, COLLEAGUE_RADIUS);
                    *position = Vec2::new(x, z);
                }
            }
            SeatingPhase::Seated | SeatingPhase::Standing => {}
        }
        self.phase
    }

    /// Release the seat: only a seated colleague stands and returns. A release while the
    /// colleague is still walking to the desk leaves the assignment alone — the release is
    /// "while occupying the seat".
    pub fn release(&mut self) {
        if self.phase == SeatingPhase::Seated {
            self.phase = SeatingPhase::Returning;
        }
    }

    /// Whether the colleague currently occupies the seat.
    pub fn seated(&self) -> bool {
        self.phase == SeatingPhase::Seated
    }
}

/// One station's plan facts the seat assignment reads.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SeatCandidate {
    /// Whether the station is a desk — the only kind that seats an agent.
    pub desk: bool,
    pub x: f32,
    pub z: f32,
}

/// The deterministic seat plan for one floor, in figure-spawn order: each desk station's own
/// figure — spawned for it at its layout index — is its seated agent, and the seat is the chair
/// beside the station. Boards, councils and server racks stand. No randomness and no clock: the
/// plan is a pure function of the station list.
pub fn seat_plan(stations: &[SeatCandidate]) -> Vec<Option<SeatAssignment>> {
    stations
        .iter()
        .enumerate()
        .map(|(index, station)| {
            if !station.desk {
                return None;
            }
            let origin = Vec2::new(station.x, station.z);
            Some(SeatAssignment::new(
                origin + Vec2::new(STANDING_X, STANDING_Z),
                origin + Vec2::new(0.0, CHAIR_Z),
                SHIFT_START + index as f32 * SHIFT_STAGGER,
            ))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::collision::Aabb2;

    /// A desk like the floor's: the body plus the chair in front, the box the seat sits inside.
    fn desk_map() -> CollisionMap {
        let mut map = CollisionMap::default();
        map.add(Aabb2::from_centre(0.0, 0.45, 1.9, 2.28));
        map
    }

    #[test]
    fn the_plan_seats_each_desks_own_figure_in_spawn_order() {
        let stations = [
            SeatCandidate {
                desk: true,
                x: -13.07,
                z: -6.96,
            },
            SeatCandidate {
                desk: false,
                x: 4.92,
                z: -3.29,
            },
            SeatCandidate {
                desk: false,
                x: 0.22,
                z: -6.53,
            },
            SeatCandidate {
                desk: false,
                x: 4.92,
                z: -0.05,
            },
            SeatCandidate {
                desk: true,
                x: -4.85,
                z: -2.1,
            },
        ];
        let plan = seat_plan(&stations);
        assert_eq!(plan.len(), stations.len());
        assert!(plan[1].is_none() && plan[2].is_none() && plan[3].is_none());
        let first = plan[0].as_ref().expect("the first desk is seated");
        assert_eq!(
            first.home,
            Vec2::new(-13.07 + STANDING_X, -6.96 + STANDING_Z)
        );
        assert_eq!(first.seat, Vec2::new(-13.07, -6.96 + CHAIR_Z));
        assert_eq!(first.phase, SeatingPhase::Assigned);
        assert!(!first.seated());
        let last = plan[4].as_ref().expect("the last desk is seated");
        assert_eq!(last.home, Vec2::new(-4.85 + STANDING_X, -2.1 + STANDING_Z));
        assert_eq!(last.seat, Vec2::new(-4.85, -2.1 + CHAIR_Z));
        // Deterministic stagger: the spawn order sets the start, never a clock or a RNG.
        assert_eq!(first.start_after, SHIFT_START);
        assert_eq!(last.start_after, SHIFT_START + 4.0 * SHIFT_STAGGER);
        // The plan is pure: the same stations plan the same seats.
        assert_eq!(seat_plan(&stations), plan);
    }

    #[test]
    fn the_machine_runs_assigned_moving_seated_released_returning_standing() {
        let map = desk_map();
        let home = Vec2::new(STANDING_X, STANDING_Z);
        let seat = Vec2::new(0.0, CHAIR_Z);
        let mut assignment = SeatAssignment::new(home, seat, 1.0);
        let mut position = home;
        // Assigned: the shift has not started, so nobody moves.
        for _ in 0..30 {
            assert_eq!(
                assignment.advance(&mut position, &map, 0.016),
                SeatingPhase::Assigned
            );
        }
        assert_eq!(position, home);
        // Moving: the straight line closes on the chair.
        let mut saw_moving = false;
        for step in 0..1000 {
            let phase = assignment.advance(&mut position, &map, 0.016);
            if phase == SeatingPhase::Moving {
                saw_moving = true;
            }
            if phase == SeatingPhase::Seated {
                assert!(saw_moving, "the walk passed through Moving");
                assert_eq!(position, seat, "the colleague arrives on the chair");
                assert!(assignment.seated());
                // Seated holds: further steps do not move the colleague.
                for _ in 0..10 {
                    assert_eq!(
                        assignment.advance(&mut position, &map, 0.016),
                        SeatingPhase::Seated
                    );
                }
                assert_eq!(position, seat);
                break;
            }
            assert!(step < 999, "the walk to the seat must arrive");
        }
        // Released: the colleague stands and returns toward the spawn.
        assignment.release();
        assert_eq!(assignment.phase, SeatingPhase::Returning);
        assert!(!assignment.seated());
        for step in 0..1000 {
            let phase = assignment.advance(&mut position, &map, 0.016);
            if phase == SeatingPhase::Standing {
                assert_eq!(position, home, "the colleague returns to its station");
                break;
            }
            assert!(step < 999, "the return must arrive");
        }
        // Standing is terminal for this floor visit.
        for _ in 0..10 {
            assert_eq!(
                assignment.advance(&mut position, &map, 0.016),
                SeatingPhase::Standing
            );
        }
        assert_eq!(position, home);
    }

    #[test]
    fn a_release_before_the_seat_is_occupied_is_ignored() {
        let map = desk_map();
        let home = Vec2::new(STANDING_X, STANDING_Z);
        let mut assignment = SeatAssignment::new(home, Vec2::new(0.0, CHAIR_Z), 0.0);
        let mut position = home;
        assignment.advance(&mut position, &map, 0.016);
        assert_eq!(assignment.phase, SeatingPhase::Moving);
        assignment.release();
        assert_eq!(
            assignment.phase,
            SeatingPhase::Moving,
            "a colleague still walking to the desk is not released"
        );
        for _ in 0..1000 {
            if assignment.advance(&mut position, &map, 0.016) == SeatingPhase::Seated {
                break;
            }
        }
        assert!(assignment.seated());
        assignment.release();
        assert_eq!(assignment.phase, SeatingPhase::Returning);
    }

    #[test]
    fn the_walk_slides_on_the_floor_colliders_instead_of_passing_them() {
        let mut map = CollisionMap::default();
        // A solid wall between the standing point and the seat.
        map.add(Aabb2::from_centre(0.0, 1.5, 4.0, 0.3));
        let home = Vec2::new(0.0, 2.5);
        let mut assignment = SeatAssignment::new(home, Vec2::new(0.0, 0.62), 0.0);
        let mut position = home;
        for _ in 0..300 {
            assignment.advance(&mut position, &map, 0.016);
        }
        // The colleague never crosses the wall: it holds at the south face plus its radius.
        let face = 1.5 + 0.3 / 2.0 + COLLEAGUE_RADIUS;
        assert!(
            (position.y - face).abs() < 0.01,
            "the wall holds the colleague at its face, position = {position:?}"
        );
        assert_eq!(position.x, 0.0);
    }
}
