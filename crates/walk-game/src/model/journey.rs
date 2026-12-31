//! A guided trip uses exactly the same doors, passenger controls and floor
//! arrival as a manual walk. Only the lobby and final approach use pathfinding.
use super::lift::{LiftPhase, Lifts};
use super::navigation::{ClickWalk, NavigationStep};
use super::seating::SeatDestination;
use super::traversal::Shaft;
use bevy_math::Vec2;

fn lobby(shaft: Shaft) -> Vec2 {
    Vec2::new(shaft.x(), shaft.door() + 0.94)
}

fn cabin(shaft: Shaft) -> Vec2 {
    Vec2::new(shaft.x(), shaft.door() - 1.25)
}

/// The car a guided trip between two floors rides: the Kata car when both ends are Kata tower
/// stops, otherwise the main lift (which reaches every floor, including a transfer onto the
/// tower).
fn car_for(from: u32, to: u32) -> Shaft {
    if from != to && Shaft::Kata.serves(from) && Shaft::Kata.serves(to) {
        Shaft::Kata
    } else {
        Shaft::Main
    }
}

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
    shaft: Shaft,
    blocked: f32,
    seat: Option<SeatDestination>,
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

    pub fn guide_to_seat(&mut self, seat: SeatDestination, name: &str, floor_code: &str) {
        self.guide(seat.floor, &seat.room, name, floor_code);
        if let Some(trip) = &mut self.journey {
            trip.seat = Some(seat);
        }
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
        lifts: &mut Lifts,
        person: Option<Vec2>,
    ) -> Vec2 {
        let Some(mut trip) = self.journey.take() else {
            return self.steer(step);
        };
        let p = step.position;
        let floor = step.floor;
        let mut intent = Vec2::ZERO;
        if trip.leg == Leg::Start {
            if let Some(shaft) = Shaft::ALL
                .into_iter()
                .find(|shaft| shaft.inside_lift(p.x, p.y))
            {
                trip.shaft = shaft;
                trip.leg = if trip.floor == floor {
                    Leg::Exit
                } else {
                    Leg::Board
                };
            } else if trip.floor != floor {
                trip.shaft = car_for(floor, trip.floor);
                self.request(floor, lobby(trip.shaft));
                trip.hint = format!("Lift to {} · {}    Esc  Cancel", trip.code, trip.name);
                trip.leg = Leg::Approach;
            }
        }
        if trip.leg == Leg::Ride && trip.floor == floor {
            trip.leg = Leg::Exit;
            trip.hint = format!("{} · Leaving lift    Esc  Cancel", trip.code);
        }
        let open = lifts.get(trip.shaft).phase == LiftPhase::Open;
        if matches!(trip.leg, Leg::Board | Leg::Exit) && open {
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
        let lobby = lobby(trip.shaft);
        let cabin = cabin(trip.shaft);
        match trip.leg {
            Leg::Start => {
                if let Some(seat) = trip.seat.take() {
                    self.visit(floor, seat.aisle(), &trip.room, &trip.name);
                    self.seat = Some(seat);
                    return self.steer(step);
                }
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
                    if p.distance(lobby) > 0.28 {
                        self.fail_route();
                        return Vec2::ZERO;
                    }
                    let car = lifts.get_mut(trip.shaft);
                    if car.phase == LiftPhase::Closed {
                        car.use_lift(floor, p.x, p.y);
                    }
                    trip.leg = Leg::Board;
                    trip.hint = format!("Board lift · {}    Esc  Cancel", trip.code);
                }
            }
            Leg::Board if open => {
                let car = lifts.get_mut(trip.shaft);
                if p.distance(cabin) <= 0.16 && car.can_select_floor(p.x, p.y) {
                    car.ride_to(floor, trip.floor, p.x, p.y);
                    trip.leg = Leg::Ride;
                    trip.hint = format!("Riding to {} · {}    Esc  Cancel", trip.code, trip.name);
                } else {
                    intent = (cabin - p).normalize_or_zero();
                }
            }
            Leg::Exit if open => {
                if p.y >= lobby.y - 0.15 {
                    trip.leg = Leg::Start;
                } else {
                    intent = (lobby - p).normalize_or_zero();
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
    use crate::building::{colleague_body, plan_floor, register_station};
    use crate::model::building::Building;
    use crate::model::collision::CollisionMap;
    use crate::model::locomotion::{GroundMotion, GroundStep};
    use bevy_math::{Vec3, Vec3Swizzles};

    #[test]
    fn ride_and_walk_from_operations_to_every_station() {
        let building = Building::load();
        let geometry = |floor| {
            let stations = plan_floor(&building, floor).unwrap().stations;
            let mut map = CollisionMap::default();
            for s in &stations {
                register_station(&mut map, s);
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
                let mut lifts = Lifts::default();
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
                    if !lifts.locks_movement() {
                        let intent = walk.follow(
                            NavigationStep {
                                floor,
                                position: p.xz(),
                                colliders,
                                characters,
                                speed: ground.speed,
                                dt,
                            },
                            &mut lifts,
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
                                lift_doors: lifts.main.doors,
                                kata_doors: lifts.kata.doors,
                                dt,
                            },
                        );
                        assert!(stairs.is_none());
                    }
                    if let Some(target) = lifts.tick(floor, p.x, p.z, dt) {
                        assert!(
                            Shaft::ALL
                                .into_iter()
                                .any(|shaft| shaft.inside_lift(p.x, p.z))
                        );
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
                    missed.push((s.room.clone(), p.xz(), lifts.main.phase, lifts.kata.phase));
                }
            }
        }
        assert!(missed.is_empty(), "{missed:?}");
    }

    #[test]
    fn a_guided_visit_between_kata_stops_rides_the_kata_car() {
        let building = Building::load();
        let geometry = |floor| {
            let stations = plan_floor(&building, floor).unwrap().stations;
            let mut map = CollisionMap::default();
            for station in &stations {
                register_station(&mut map, station);
            }
            let bodies = stations.iter().map(colleague_body).collect::<Vec<_>>();
            (map, bodies, stations)
        };
        let (start_map, start_people, _) = geometry(2);
        let (target_map, target_people, stations) = geometry(3);
        let station = stations
            .iter()
            .find(|station| station.room == "km")
            .expect("T1 carries the Kata Management station");
        let body = colleague_body(station);
        let mut floor = 2;
        let mut p = Vec3::new(Shaft::Kata.x(), 0.0, Shaft::Kata.door() + 0.5);
        let mut lifts = Lifts::default();
        let mut ground = GroundMotion::default();
        let mut walk = ClickWalk::default();
        walk.guide(3, "km", "Anya Liu", "T1");
        let mut arrived = false;
        let dt = 1. / 60.;
        let mut stairs = None;
        for _ in 0..6000 {
            let (colliders, characters) = if floor == 2 {
                (&start_map, &start_people)
            } else {
                (&target_map, &target_people)
            };
            if !lifts.locks_movement() {
                let intent = walk.follow(
                    NavigationStep {
                        floor,
                        position: p.xz(),
                        colliders,
                        characters,
                        speed: ground.speed,
                        dt,
                    },
                    &mut lifts,
                    (floor == 3).then_some(Vec2::new(body.x, body.z)),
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
                        lift_doors: lifts.main.doors,
                        kata_doors: lifts.kata.doors,
                        dt,
                    },
                );
            }
            if let Some(target) = lifts.tick(floor, p.x, p.z, dt) {
                assert!(Shaft::Kata.inside_lift(p.x, p.z));
                floor = target;
            }
            if walk.take_arrival().is_some() {
                arrived = true;
                break;
            }
            if walk.visiting().is_none() {
                break;
            }
        }
        assert!(arrived, "the guide reached the Kata Management station");
        assert_eq!(floor, 3);
        assert_eq!(
            lifts.main.phase,
            LiftPhase::Closed,
            "the main lift never moved for a Kata tower trip"
        );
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
