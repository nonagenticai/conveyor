//! A guided trip uses exactly the same doors, passenger controls and floor
//! arrival as a manual walk. Only the lobby and final approach use pathfinding.
use super::lift::{Lift, LiftPhase};
use super::navigation::{ClickWalk, NavigationStep};
use super::traversal::{LIFT_DOOR, LIFT_X, inside_lift};
use bevy_math::Vec2;

const LOBBY: Vec2 = Vec2::new(LIFT_X, LIFT_DOOR + 0.94);
const CABIN: Vec2 = Vec2::new(LIFT_X, LIFT_DOOR - 1.25);

#[derive(Default, PartialEq)]
enum Leg {
    #[default]
    Start,
    Approach,
    Board,
    Ride,
    Exit,
}

#[derive(Default)]
pub(super) struct Journey {
    pub room: String,
    pub hint: String,
    name: String,
    floor: u32,
    code: String,
    leg: Leg,
    blocked: f32,
}

impl ClickWalk {
    pub fn guide(&mut self, level: u32, room: &str, name: &str, floor_code: &str) {
        self.cancel();
        self.journey = Some(Journey {
            room: room.into(),
            name: name.into(),
            floor: level,
            code: floor_code.into(),
            hint: format!("Walking to {name}    Esc  Cancel"),
            ..Default::default()
        });
    }

    pub fn guiding(&self) -> bool {
        self.journey.is_some()
    }

    /// During boarding face into the cabin, then look back toward the
    /// landing as the doors close. The orbit system respects manual look.
    pub fn cabin_yaw(&self) -> Option<f32> {
        match self.journey.as_ref()?.leg {
            Leg::Board => Some(0.0),
            Leg::Ride | Leg::Exit => Some(std::f32::consts::PI),
            _ => None,
        }
    }

    pub fn waiting_to_start(&self) -> bool {
        self.journey.as_ref().is_some_and(|j| j.leg == Leg::Start)
    }

    pub fn follow(
        &mut self,
        step: NavigationStep<'_>,
        lift: &mut Lift,
        person: Option<Vec2>,
    ) -> Vec2 {
        let Some(mut trip) = self.journey.take() else {
            return self.steer(step);
        };
        let p = step.position;
        let floor = step.floor;
        let mut intent = Vec2::ZERO;
        if trip.leg == Leg::Start {
            if inside_lift(p.x, p.y) {
                trip.leg = if trip.floor == floor {
                    Leg::Exit
                } else {
                    Leg::Board
                };
            } else if trip.floor != floor {
                self.request(floor, LOBBY);
                trip.hint = format!("Lift to {} · {}    Esc  Cancel", trip.code, trip.name);
                trip.leg = Leg::Approach;
            }
        }
        if trip.leg == Leg::Ride && trip.floor == floor {
            trip.leg = Leg::Exit;
            trip.hint = format!("{} · Leaving lift    Esc  Cancel", trip.code);
        }
        if matches!(trip.leg, Leg::Board | Leg::Exit) && lift.phase == LiftPhase::Open {
            trip.blocked = if step.speed < 0.04 {
                trip.blocked + step.dt
            } else {
                0.
            };
            if trip.blocked > 1.0 {
                self.fail_route();
                return Vec2::ZERO;
            }
        }
        match trip.leg {
            Leg::Start => {
                if let Some(position) = person {
                    self.visit(floor, position, &trip.room, &trip.name);
                    return self.steer(step);
                }
                self.fail_route();
                return Vec2::ZERO;
            }
            Leg::Approach => {
                intent = self.steer(step);
                if self.target(floor).is_none() {
                    if p.distance(LOBBY) > 0.28 {
                        self.fail_route();
                        return Vec2::ZERO;
                    }
                    if lift.phase == LiftPhase::Closed {
                        lift.use_lift(floor, p.x, p.y);
                    }
                    trip.leg = Leg::Board;
                    trip.hint = format!("Board lift · {}    Esc  Cancel", trip.code);
                }
            }
            Leg::Board if lift.phase == LiftPhase::Open => {
                if p.distance(CABIN) <= 0.16 && lift.can_select_floor(p.x, p.y) {
                    lift.ride_to(floor, trip.floor, p.x, p.y);
                    trip.leg = Leg::Ride;
                    trip.hint = format!("Riding to {} · {}    Esc  Cancel", trip.code, trip.name);
                } else {
                    intent = (CABIN - p).normalize_or_zero();
                }
            }
            Leg::Exit if lift.phase == LiftPhase::Open => {
                if p.y >= LOBBY.y - 0.15 {
                    trip.leg = Leg::Start;
                } else {
                    intent = (LOBBY - p).normalize_or_zero();
                }
            }
            _ => {}
        }
        self.journey = Some(trip);
        intent
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::building::{
        colleague_body, plan_floor, station_collider_offset, station_collider_size,
    };
    use crate::model::building::Building;
    use crate::model::collision::{Aabb2, CollisionMap};
    use crate::model::locomotion::{GroundMotion, GroundStep};
    use bevy_math::{Vec3, Vec3Swizzles};

    #[test]
    fn ride_and_walk_from_operations_to_every_station() {
        let building = Building::load();
        let geometry = |floor| {
            let stations = plan_floor(&building, floor).unwrap().stations;
            let mut map = CollisionMap::default();
            for s in &stations {
                let (w, d) = station_collider_size(s.kind);
                map.add(Aabb2::from_centre(
                    s.x,
                    s.z + station_collider_offset(s.kind),
                    w,
                    d,
                ));
            }
            let bodies = stations.iter().map(colleague_body).collect::<Vec<_>>();
            (map, bodies, stations)
        };
        let (origin, people, _) = geometry(5);
        let mut missed = vec![];
        for level in &building.levels {
            let (destination, staff, stations) = geometry(level.index);
            for (s, body) in stations.iter().zip(&staff) {
                let mut floor = 5;
                let mut p = Vec3::new(-3., 0., 4.2);
                let mut lift = Lift::default();
                let mut ground = GroundMotion::default();
                let mut walk = ClickWalk::default();
                walk.guide(level.index, &s.room, &s.agent, &level.code);
                let mut arrived = false;
                let dt = 1. / 60.;
                let mut stairs = None;
                for _ in 0..3000 {
                    let (colliders, characters) = if floor == 5 {
                        (&origin, &people)
                    } else {
                        (&destination, &staff)
                    };
                    if !lift.locks_movement() {
                        let intent = walk.follow(
                            NavigationStep {
                                floor,
                                position: p.xz(),
                                colliders,
                                characters,
                                speed: ground.speed,
                                dt,
                            },
                            &mut lift,
                            (floor == level.index).then_some(Vec2::new(body.x, body.z)),
                        );
                        ground.step(
                            &mut p,
                            &mut stairs,
                            GroundStep {
                                floor,
                                colliders,
                                characters,
                                stairs: &building.stairs,
                                intent,
                                running: false,
                                lift_doors: lift.doors,
                                dt,
                            },
                        );
                        assert!(stairs.is_none());
                    }
                    if let Some(target) = lift.tick(floor, p.x, p.z, dt) {
                        assert!(inside_lift(p.x, p.z));
                        floor = target;
                    }
                    if let Some(room) = walk.take_arrival() {
                        assert_eq!(floor, level.index);
                        assert_eq!(room, s.room);
                        assert!(p.xz().distance(Vec2::new(body.x, body.z)) < 3.5);
                        arrived = true;
                        break;
                    }
                    if walk.visiting().is_none() {
                        break;
                    }
                }
                if !arrived {
                    missed.push((s.room.clone(), p.xz(), lift.phase));
                }
            }
        }
        assert!(missed.is_empty(), "{missed:?}");
    }

    #[test]
    fn cancelling_a_trip_does_not_issue_a_lift_command() {
        let mut walk = ClickWalk::default();
        walk.guide(2, "lead3", "Sofia", "T2");
        assert_eq!(walk.visiting(), Some("lead3"));
        walk.cancel();
        assert!(!walk.guiding());
        assert_eq!(walk.visiting(), None);
        assert!(walk.hint().is_none());
    }
}
