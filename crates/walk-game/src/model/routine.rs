//! Local performance only. Neither a gesture nor a trip to a chair indicates job status.
pub mod commute;

use super::collision::{AVATAR_RADIUS, Aabb2, COLLEAGUE_RADIUS, CollisionMap};
use super::navigation::Clearance;
use super::seating::{PlayerSeat, SeatAssignment, SeatingPhase};
use bevy_ecs::component::Component;
use bevy_math::Vec2;

/// What someone is doing with their hands. Set dressing for the floor: it is
/// drawn from the clock and never from, or as, the state of any work item.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Activity {
    /// Typing and reading at a desk, or simply standing.
    #[default]
    Rest,
    /// Looking at a phone held in front of the chest.
    Screen,
    /// A phone held to the ear.
    Call,
    Coffee,
}

/// Length of one spell. Everyone's spells start at a different moment.
const SPELL: f32 = 34.;

impl Activity {
    pub fn at(seed: usize, clock: f32, seated: bool) -> Self {
        let t = clock + (seed % 1009) as f32 * 0.73;
        let spell = (t / SPELL) as usize;
        let into = t - spell as f32 * SPELL;
        // Put everything down between spells.
        if !(3. ..SPELL - 5.).contains(&into) {
            return Self::Rest;
        }
        let draw = (seed.wrapping_mul(0x9e37) ^ spell.wrapping_mul(0x5bd1)) >> 3;
        match (draw % 12, seated) {
            (0 | 1, _) | (2, false) => Self::Coffee,
            (3, _) | (4 | 5, false) => Self::Screen,
            (6, _) => Self::Call,
            _ => Self::Rest,
        }
    }

    /// How far a cup is on its way to the lips, 0 to 1.
    pub fn sip(seed: usize, clock: f32) -> f32 {
        let t = (clock + (seed % 13) as f32 * 0.9) % 8.6;
        let x = ((t - 2.).min(4.3 - t) / 0.8).clamp(0., 1.);
        x * x * (3. - 2. * x)
    }
}

#[derive(Component)]
pub struct FloorRoutine {
    pub stride: Vec2,
    pub greeting: f32,
    pub welcoming: bool,
    pub exchange: Option<super::character_motion::PeerCue>,
    home: Vec2,
    seed: usize,
    elapsed: f32,
    dwell: f32,
    near_for: f32,
    greeted: bool,
    outing: Option<Outing>,
    passing: Option<Passing>,
    next_walk: f32,
    trips: usize,
    desk_break: bool,
}

impl FloorRoutine {
    pub fn new(home: Vec2, seed: usize) -> Self {
        Self {
            stride: Vec2::ZERO,
            greeting: 0.,
            welcoming: false,
            exchange: None,
            home,
            seed,
            elapsed: 0.,
            dwell: 0.,
            near_for: 0.,
            greeted: false,
            outing: None,
            passing: None,
            next_walk: 0.6 + (seed % 8) as f32 * 0.72,
            trips: 0,
            desk_break: false,
        }
    }

    /// Keep a little hysteresis so walking along the edge of a group doesn't
    /// produce a repeated wave. Only the person being approached acknowledges us.
    pub fn notice(&mut self, distance: f32, approached: bool, dt: f32) {
        self.elapsed += dt;
        if distance > 4.2 {
            self.greeted = false;
        }
        if approached && !self.greeted && distance < 3.0 {
            self.greeted = true;
            self.welcoming = true;
            self.near_for = 0.;
        }
        self.near_for += dt;
        self.welcoming &= self.near_for < 2.8 && distance < 3.6 && approached;
        let t = self.near_for;
        self.greeting = if self.welcoming {
            ((t - 0.18) * 4.).clamp(0., 1.) * ((1.65 - t) * 3.).clamp(0., 1.)
        } else {
            (self.greeting - dt * 4.).max(0.)
        };
    }

    /// Whether someone's day begins in their chair. Most do. The rest are up
    /// on a break when the floor opens, and the first thing they do is walk.
    pub fn opens_seated(&self, assignment: &SeatAssignment) -> bool {
        !self.on_early_break(assignment)
    }

    fn on_early_break(&self, assignment: &SeatAssignment) -> bool {
        assignment.start_after >= 9. && self.seed % 3 == 1
    }

    pub fn activity(&self, person: usize, clock: f32, seated: bool) -> Activity {
        if self.exchange.is_some() || self.welcoming || self.passing.is_some() {
            return Activity::Rest;
        }
        Activity::at(person, clock, seated)
    }

    pub fn resting_yaw(&self, seated: bool) -> f32 {
        if seated {
            return std::f32::consts::PI;
        }
        if let Some(pass) = &self.passing {
            let direction = pass.origin - pass.aside;
            return direction.x.atan2(direction.y);
        }
        if let Some(walk) = &self.outing {
            // Turn toward the next leg while the feet are planted.
            let (start, end) = walk.leg();
            let direction = end - start;
            return direction.x.atan2(direction.y);
        }
        // Look between the workstation and aisle, lingering at each end.
        let phase = self.seed as f32 * 2.4 + self.elapsed * (0.33 + (self.seed % 4) as f32 * 0.045);
        -1.60 + 0.91 * (phase.sin() * 1.8).tanh()
    }

    /// A long, uneven spell at the desk, so a floor empties one chair at a
    /// time. The opening spell is cut short by up to its whole length, or
    /// every neighbour would stand up for the first time together.
    fn sitting(&self) -> f32 {
        let spell = 55. + (self.seed * 37 % 61) as f32;
        if self.trips == 0 {
            spell * (0.35 + (self.seed * 29 % 64) as f32 / 97.)
        } else {
            spell
        }
    }

    pub fn desk(
        &mut self,
        assignment: &mut SeatAssignment,
        position: &mut Vec2,
        map: &CollisionMap,
        player: &PlayerSeat,
        paused: bool,
        dt: f32,
    ) {
        let yielding = !player.walks() && player.seat == assignment.seat;
        if assignment.make_room(player) || (paused && !yielding) {
            return;
        }
        let before = assignment.phase;
        self.dwell += dt;
        match before {
            SeatingPhase::Seated if self.dwell >= self.sitting() => assignment.release(),
            SeatingPhase::Standing if !yielding && self.dwell >= 4. + (self.seed % 5) as f32 => {
                assignment.phase = SeatingPhase::Moving
            }
            // Straighten before taking the first step away from the chair.
            SeatingPhase::Returning if self.dwell < 0.32 && !yielding => return,
            _ => {}
        }
        if assignment.phase == before {
            assignment.advance(position, map, dt);
        }
        if before != assignment.phase {
            if assignment.phase == SeatingPhase::Standing {
                self.desk_break = false;
                self.next_walk = 0.7 + (self.seed % 4) as f32 * 0.35;
            }
            self.dwell = 0.;
        }
    }

    /// Reserve the whole return path, including while its owner is stopped
    /// talking. The home-to-chair strip stays free even when the chair is empty.
    pub fn reserve(&self, traffic: &mut Traffic, seat: Option<Vec2>) {
        traffic.reserve(self.home, seat.unwrap_or(self.home));
        if let Some(walk) = &self.outing {
            walk.reserve(traffic);
        }
        if let Some(pass) = &self.passing {
            traffic.reserve(pass.origin, pass.aside);
        }
    }

    /// Keep normal walking approaches to a desk available for conversations.
    /// A jogger can also ask someone standing at their station to make space.
    pub fn passing(
        &mut self,
        position: &mut Vec2,
        assignment: Option<&SeatAssignment>,
        map: &CollisionMap,
        traffic: &mut Traffic,
        dt: f32,
    ) -> bool {
        if self.passing.is_none() {
            if self.outing.is_none()
                && (traffic.velocity.length_squared() < 2.1_f32.powi(2)
                    || assignment.is_some_and(|seat| {
                        !matches!(seat.phase, SeatingPhase::Standing | SeatingPhase::Assigned)
                    }))
            {
                return false;
            }
            let Some(aside) = traffic.passing_space(self.home, *position, map) else {
                return false;
            };
            self.pause_patrol();
            traffic.reserve(*position, aside);
            self.passing = Some(Passing {
                origin: *position,
                aside,
                returning: false,
                clear_for: 0.,
            });
        }
        let pass = self.passing.as_mut().unwrap();
        if pass.advance(position, traffic.visitor, dt) {
            self.passing = None;
        }
        true
    }

    pub fn stepping_aside(&self) -> bool {
        self.passing.is_some()
    }

    /// Keep a paused walk's place and reservations, but start from rest on release.
    pub fn pause_patrol(&mut self) -> bool {
        if let Some(walk) = &mut self.outing {
            walk.speed = 0.;
            return true;
        }
        false
    }

    /// Return true while away from the desk. A visit can interrupt any leg.
    /// No chair animation starts until the walker is exactly back at home.
    pub fn patrol(
        &mut self,
        position: &mut Vec2,
        assignment: Option<&SeatAssignment>,
        map: &CollisionMap,
        traffic: &mut Traffic,
        dt: f32,
    ) -> bool {
        if self.outing.is_none() {
            if let Some(desk) = assignment {
                let between_shifts = desk.phase == SeatingPhase::Standing;
                let early = desk.phase == SeatingPhase::Assigned && self.on_early_break(desk);
                if self.desk_break || !(between_shifts || early) {
                    return false;
                }
            }
            self.next_walk -= dt;
            if self.next_walk > 0. {
                return false;
            }
            self.desk_break = assignment.is_some();
            let style = self.seed + self.trips;
            self.trips += 1;
            self.next_walk = 4. + (style % 6) as f32;
            let Some(end) = traffic.destination(self.home, style, map) else {
                return false;
            };
            let turn = traffic.extension(self.home, end, style, map);
            let around =
                turn.and_then(|corner| traffic.loop_back(self.home, end, corner, style, map));
            let walk = Outing {
                home: self.home,
                first: end,
                turn,
                around,
                speed: 0.,
                stop: 0.,
                stage: Stage::Outbound,
                linger: 1.25 + (style % 5) as f32 * 0.36,
                pace: 0.92 + (style % 4) as f32 * 0.11,
            };
            walk.reserve(traffic);
            self.outing = Some(walk);
        }
        let walk = self.outing.as_mut().unwrap();
        if walk.stop > 0. {
            walk.stop -= dt;
            return true;
        }
        let (_, target) = walk.leg();
        let delta = target - *position;
        if delta.length_squared() < 0.000001 {
            *position = target;
            walk.speed = 0.;
            (walk.stage, walk.stop) = match walk.stage {
                Stage::Outbound if walk.turn.is_some() => (Stage::Across, 0.46),
                Stage::Across => (Stage::Return, walk.linger),
                Stage::Return => (Stage::Home, 0.38),
                Stage::Outbound => (Stage::Home, walk.linger),
                Stage::Home => {
                    self.outing = None;
                    return false;
                }
            };
        } else {
            // Accelerate out of the turn and brake over the last few steps.
            walk.speed = (walk.speed + 3.2 * dt)
                .min(walk.pace)
                .min((4.8 * delta.length()).sqrt());
            *position += delta.clamp_length_max(walk.speed * dt);
        }
        true
    }
}

enum Stage {
    Outbound,
    Across,
    Return,
    Home,
}

struct Outing {
    home: Vec2,
    first: Vec2,
    turn: Option<Vec2>,
    around: Option<Vec2>,
    stage: Stage,
    speed: f32,
    pace: f32,
    stop: f32,
    linger: f32,
}

impl Outing {
    fn leg(&self) -> (Vec2, Vec2) {
        match self.stage {
            Stage::Outbound => (self.home, self.first),
            Stage::Across => (self.first, self.turn.unwrap()),
            Stage::Return => (self.turn.unwrap(), self.around.unwrap_or(self.first)),
            Stage::Home => (self.around.unwrap_or(self.first), self.home),
        }
    }

    fn reserve(&self, traffic: &mut Traffic) {
        traffic.reserve(self.home, self.first);
        if let Some(end) = self.turn {
            traffic.reserve(self.first, end);
            if let Some(corner) = self.around {
                traffic.reserve(end, corner);
                traffic.reserve(corner, self.home);
            }
        }
    }
}

/// A short detour while a visitor crosses the original route. Both the
/// detour and the interrupted walk remain reserved through a conversation.
struct Passing {
    origin: Vec2,
    aside: Vec2,
    returning: bool,
    clear_for: f32,
}

impl Passing {
    fn advance(&mut self, position: &mut Vec2, visitor: Vec2, dt: f32) -> bool {
        if *position == self.aside {
            if visitor.distance(self.origin) < 1.65 {
                self.clear_for = 0.;
            } else {
                self.clear_for += dt;
            }
            self.returning = self.clear_for >= 0.32;
        }
        let target = if self.returning {
            self.origin
        } else {
            self.aside
        };
        let speed = if self.returning { 1.1 } else { 1.65 };
        let delta = target - *position;
        let next = if delta.length() <= dt * speed {
            target
        } else {
            *position + delta.normalize_or_zero() * dt * speed
        };
        // The visitor may turn mid-pass. Check the swept step, not just
        // the planned route, and allow separating motion at close range.
        let step = next - *position;
        let t = ((visitor - *position).dot(step) / step.length_squared().max(f32::EPSILON))
            .clamp(0., 1.);
        if t > 0. && visitor.distance(*position + step * t) < AVATAR_RADIUS + COLLEAGUE_RADIUS + 0.1
        {
            self.returning = !self.returning;
            self.clear_for = 0.;
            return false;
        }
        *position = next;
        self.returning && *position == self.origin
    }
}

/// A small list of reserved aisle strips on the current floor. Built once per
/// frame, updated immediately when two walkers depart on the same tick.
#[derive(Default)]
pub struct Traffic {
    lanes: Vec<(Vec2, Aabb2)>,
    visitor: Vec2,
    velocity: Vec2,
    previous: Option<Vec2>,
    sample_time: f32,
}

impl Traffic {
    pub fn reset(&mut self, visitor: Vec2) {
        self.lanes.clear();
        self.visitor = visitor;
        self.velocity = Vec2::ZERO;
        self.previous = None;
        self.sample_time = 0.;
    }

    /// Sample several fixed simulation ticks together. A 120 Hz display
    /// sees duplicate transforms between ticks, not alternating stops and runs.
    pub fn track(&mut self, visitor: Vec2, dt: f32) {
        self.lanes.clear();
        self.visitor = visitor;
        let previous = *self.previous.get_or_insert(visitor);
        self.sample_time += dt;
        let delta = visitor - previous;
        if self.sample_time >= 0.05 || delta.length_squared() > 0.5 {
            self.velocity = delta / self.sample_time.max(f32::EPSILON);
            // Never project a teleport down the aisle.
            if self.velocity.length_squared() > 4.5_f32.powi(2) {
                self.velocity = Vec2::ZERO;
            }
            self.sample_time = 0.;
            self.previous = Some(visitor);
        }
    }

    /// Plan new walks around somebody who keeps no lane of their own.
    pub fn occupy(&mut self, position: Vec2) {
        self.reserve(position, position);
    }

    fn passing_space(&self, home: Vec2, position: Vec2, map: &CollisionMap) -> Option<Vec2> {
        let speed = self.velocity.length();
        if speed < 0.85 {
            return None;
        }
        let forward = self.velocity / speed;
        let offset = position - self.visitor;
        let ahead = offset.dot(forward);
        let side = forward.perp();
        let lateral = offset.dot(side);
        if !(1.05..=1.1 + speed * 0.74).contains(&ahead) || lateral.abs() > 0.7 {
            return None;
        }
        if map.solids.iter().any(|solid| {
            solid
                .segment_entry(self.visitor.to_array(), position.to_array())
                .is_some()
        }) {
            return None;
        }
        let clear = Clearance::new(map, &[]);
        let preferred = 1_f32.copysign(lateral);
        for sign in [preferred, -preferred] {
            let distance = 0.99 - sign * lateral;
            // Do not cross in front of someone too close to finish the step.
            if sign != preferred && ahead < speed * distance / 1.65 + 0.65 {
                continue;
            }
            let aside = position + side * (sign * distance);
            if self.open_lane(home, position, aside, &clear) && clear.connects(aside, position) {
                return Some(aside);
            }
        }
        None
    }

    fn reserve(&mut self, home: Vec2, end: Vec2) {
        let lo = home.min(end);
        let hi = home.max(end);
        let lane = Aabb2::from_bounds(lo.x, lo.y, hi.x, hi.y).expand(2. * COLLEAGUE_RADIUS + 0.14);
        self.lanes.push((home, lane));
    }

    fn destination(&self, home: Vec2, style: usize, map: &CollisionMap) -> Option<Vec2> {
        let clear = Clearance::new(map, &[]);
        let directions = [
            Vec2::Y,
            Vec2::X,
            -Vec2::Y,
            Vec2::new(0.6, 0.8),
            Vec2::new(0.8, -0.6),
        ];
        for length in [2.65 + (style % 4) as f32 * 0.34, 1.85, 1.12] {
            for i in 0..directions.len() {
                let end = home + directions[(i + style) % directions.len()] * length;
                if self.free(home, home, end, &clear) {
                    return Some(end);
                }
            }
        }
        None
    }

    /// Continue around a corner when an adjoining aisle is free. Keep some
    /// short errands, and alternate the preferred side between departures.
    fn extension(&self, home: Vec2, first: Vec2, style: usize, map: &CollisionMap) -> Option<Vec2> {
        if style.is_multiple_of(3) {
            return None;
        }
        let clear = Clearance::new(map, &[]);
        let forward = (first - home).normalize();
        let side = forward.perp() * if style.is_multiple_of(2) { 1. } else { -1. };
        for length in [2.55 + (style % 4) as f32 * 0.22, 1.7] {
            for direction in [side, -side, forward] {
                let end = first + direction * length;
                if self.free(home, first, end, &clear) {
                    return Some(end);
                }
            }
        }
        None
    }

    /// On some breaks take another aisle back. If a desk, a colleague's
    /// return route or the visitor blocks either side, keep the retrace.
    fn loop_back(
        &self,
        home: Vec2,
        first: Vec2,
        turn: Vec2,
        style: usize,
        map: &CollisionMap,
    ) -> Option<Vec2> {
        if style % 3 != 2 || (first - home).perp_dot(turn - first).abs() < 0.1 {
            return None;
        }
        let clear = Clearance::new(map, &[]);
        let corner = home + (turn - first);
        (self.free(home, turn, corner, &clear) && self.free(home, corner, home, &clear))
            .then_some(corner)
    }

    fn free(&self, home: Vec2, from: Vec2, end: Vec2, clear: &Clearance<'_>) -> bool {
        let visitor = Aabb2::from_centre(self.visitor.x, self.visitor.y, 3.4, 3.4);
        visitor
            .segment_entry(from.to_array(), end.to_array())
            .is_none()
            && self.open_lane(home, from, end, clear)
    }

    fn open_lane(&self, home: Vec2, from: Vec2, end: Vec2, clear: &Clearance<'_>) -> bool {
        clear.connects(from, end)
            && self.lanes.iter().all(|&(other, lane)| {
                other == home
                    || lane
                        .segment_entry(from.to_array(), end.to_array())
                        .is_none()
            })
    }
}

#[cfg(test)]
mod tests {
    use super::super::collision::Aabb2;
    use super::*;
    #[test]
    fn a_jogger_gets_room_then_the_colleague_returns_to_the_same_spot() {
        let home = Vec2::new(-6., 4.);
        let mut p = home;
        let mut routine = FloorRoutine::new(home, 1);
        let mut traffic = Traffic::default();
        let map = CollisionMap::default();
        let mut farthest = 0_f32;
        for i in 0..80 {
            let visitor = home + Vec2::Y * (-3.5 + i as f32 * 0.15);
            traffic.track(visitor, 0.05);
            routine.reserve(&mut traffic, None);
            let before = p;
            routine.passing(&mut p, None, &map, &mut traffic, 0.05);
            assert!(p.distance(before) < 0.084);
            assert!(p.distance(visitor) > AVATAR_RADIUS + COLLEAGUE_RADIUS);
            farthest = farthest.max(p.distance(home));
        }
        assert!(farthest > 0.95);
        assert!(!routine.stepping_aside());
        assert_eq!(p, home);
    }

    #[test]
    fn a_passing_step_cannot_enter_furniture_or_another_reserved_lane() {
        let home = Vec2::new(-6., 4.);
        let mut map = CollisionMap::default();
        let mut traffic = Traffic::default();
        traffic.track(home - Vec2::Y * 3.15, 0.05);
        traffic.track(home - Vec2::Y * 3., 0.05);
        map.add(Aabb2::from_centre(-7., 4., 0.5, 0.5));
        assert!(traffic.passing_space(home, home, &map).unwrap().x > home.x);
        traffic.reserve(home + Vec2::X, home + Vec2::X + Vec2::Y);
        assert_eq!(traffic.passing_space(home, home, &map), None);
    }

    #[test]
    fn the_loop_falls_back_to_retracing_when_the_return_aisle_is_busy() {
        let home = Vec2::new(-8., 4.);
        let first = home + Vec2::X * 3.;
        let end = first + Vec2::Y * 2.;
        let corner = home + Vec2::Y * 2.;
        let mut traffic = Traffic::default();
        let map = CollisionMap::default();
        assert_eq!(traffic.loop_back(home, first, end, 2, &map), Some(corner));
        traffic.reserve(corner - Vec2::X, corner + Vec2::X);
        assert_eq!(traffic.loop_back(home, first, end, 2, &map), None);
        traffic.reset(home + Vec2::Y);
        assert_eq!(traffic.loop_back(home, first, end, 2, &map), None);
    }

    #[test]
    fn most_chairs_are_taken_from_the_first_frame_and_stay_that_way() {
        use crate::building::{StationKind, colleague_body, plan_floor, register_station};
        use crate::model::building::Building;
        use crate::model::seating::{SeatCandidate, seat_plan};
        let floor = plan_floor(&Building::load(), 5).unwrap();
        let mut map = CollisionMap::default();
        floor
            .stations
            .iter()
            .for_each(|s| register_station(&mut map, s));
        let candidates: Vec<_> = floor
            .stations
            .iter()
            .map(|s| SeatCandidate {
                desk: s.kind == StationKind::Desk,
                x: s.x,
                z: s.z,
            })
            .collect();
        let mut staff = Vec::new();
        for (i, seat) in seat_plan(&candidates).into_iter().enumerate() {
            let Some(mut seat) = seat else { continue };
            let body = colleague_body(&floor.stations[i]);
            let mut at = Vec2::new(body.x, body.z);
            let routine = FloorRoutine::new(at, i + 65);
            if routine.opens_seated(&seat) {
                seat.phase = SeatingPhase::Seated;
                at = seat.seat;
            }
            staff.push((routine, seat, at));
        }
        let player = PlayerSeat::default();
        let mut traffic = Traffic::default();
        let (mut taken, mut lowest, mut most_moving) = (0, staff.len(), 0);
        let ticks = 6000;
        for tick in 0..ticks {
            traffic.reset(Vec2::new(-3., 11.));
            for (routine, seat, _) in &staff {
                routine.reserve(&mut traffic, Some(seat.seat));
            }
            let mut moving = 0;
            for (routine, seat, at) in &mut staff {
                let before = *at;
                if !routine.patrol(at, Some(seat), &map, &mut traffic, 0.05) {
                    routine.desk(seat, at, &map, &player, false, 0.05);
                }
                moving += usize::from(*at != before);
            }
            let seated = staff.iter().filter(|row| row.1.seated()).count();
            if tick == 0 {
                assert!(seated * 10 >= staff.len() * 6, "{seated}/{}", staff.len());
                assert!(seated < staff.len());
            }
            taken += seated;
            lowest = lowest.min(seated);
            most_moving = most_moving.max(moving);
        }
        let share = taken as f32 / (ticks * staff.len()) as f32;
        assert!((0.65..0.95).contains(&share), "{share}");
        assert!(lowest * 5 >= staff.len() * 2, "{lowest}/{}", staff.len());
        assert!(most_moving >= 1);
    }

    #[test]
    fn hands_are_busy_out_of_step_and_mostly_on_the_desk() {
        let people: Vec<usize> = (0..60)
            .map(|i| crate::model::character_motion::identity::seed(&format!("Person {i}")))
            .collect();
        let mut seen = std::collections::HashMap::new();
        let mut together = 0;
        for tick in 0..600 {
            let clock = tick as f32;
            let now: Vec<_> = people
                .iter()
                .map(|seed| Activity::at(*seed, clock, true))
                .collect();
            for activity in &now {
                *seen.entry(format!("{activity:?}")).or_insert(0) += 1;
            }
            together = together.max(now.iter().filter(|a| **a != Activity::Rest).count());
        }
        let share = |name: &str| seen[name] as f32 / 36_000.;
        assert!((0.55..0.85).contains(&share("Rest")), "{seen:?}");
        for name in ["Screen", "Call", "Coffee"] {
            assert!(share(name) > 0.03, "{seen:?}");
        }
        assert!(together < 36, "{together}");
        assert!((0..86).any(|t| Activity::sip(4, t as f32 * 0.1) > 0.99));
        assert!((0..86).any(|t| Activity::sip(4, t as f32 * 0.1) == 0.));
    }

    #[test]
    fn one_wave_per_approach() {
        let mut r = FloorRoutine::new(Vec2::ZERO, 0);
        r.notice(2., false, 0.5);
        assert_eq!(r.greeting, 0.);
        r.notice(2., true, 0.5);
        assert_eq!(r.greeting, 1.);
        r.notice(2., true, 3.);
        r.notice(3.1, true, 0.5);
        r.notice(2., true, 0.5);
        assert_eq!(r.greeting, 0.);
        r.notice(5., false, 1.);
        r.notice(2., true, 0.5);
        assert_eq!(r.greeting, 1.);
    }

    #[test]
    fn inspection_respects_solid_and_returns() {
        let home = Vec2::new(-6., 4.);
        let mut p = home;
        let mut r = FloorRoutine::new(home, 0);
        let mut map = CollisionMap::default();
        map.add(Aabb2::from_centre(-6., 5., 1., 0.4));
        let mut traffic = Traffic::default();
        let mut farthest = 0_f32;
        for _ in 0..240 {
            let away = r.patrol(&mut p, None, &map, &mut traffic, 0.05);
            assert!(!map.solids[0].expand(COLLEAGUE_RADIUS).contains(p.x, p.y));
            farthest = farthest.max(p.distance(home));
            if !away && farthest > 0. {
                break;
            }
        }
        assert!(farthest > 2.5);
        assert_eq!(p, home);
    }

    #[test]
    fn crossing_walks_and_visitor_get_space() {
        let home = Vec2::new(-6., 4.);
        let mut traffic = Traffic::default();
        let map = CollisionMap::default();
        assert_eq!(
            traffic.destination(home, 0, &map),
            Some(home + Vec2::Y * 2.65)
        );
        traffic.reserve(home + Vec2::new(-1., 2.), home + Vec2::new(1., 2.));
        assert_eq!(
            traffic.destination(home, 0, &map),
            Some(home + Vec2::X * 2.65)
        );
        traffic.reset(home + Vec2::Y * 2.);
        assert_ne!(
            traffic.destination(home, 0, &map),
            Some(home + Vec2::Y * 2.65)
        );
    }

    #[test]
    fn longer_outing_reserves_both_legs_and_retraces_after_an_interruption() {
        let home = Vec2::new(-8., 4.);
        let mut position = home;
        let mut routine = FloorRoutine::new(home, 1);
        let mut traffic = Traffic::default();
        let map = CollisionMap::default();
        let mut length = 0.;
        let mut corners = 0;
        let mut paused = false;
        let mut returned = false;
        for _ in 0..600 {
            traffic.reset(Vec2::ZERO);
            routine.reserve(&mut traffic, None);
            let before = position;
            let away = routine.patrol(&mut position, None, &map, &mut traffic, 0.05);
            let step = before.distance(position);
            length += step;
            assert!(step < 0.065);
            if let Some(walk) = &routine.outing {
                let end = walk.turn.unwrap();
                assert!(
                    traffic
                        .lanes
                        .iter()
                        .any(|(_, lane)| lane.contains(end.x, end.y))
                );
                assert!(
                    traffic
                        .lanes
                        .iter()
                        .any(|(_, lane)| lane.contains(home.x, home.y))
                );
                if step > 0. && position.distance(walk.first) < 0.00001 {
                    corners += 1;
                }
                if !paused && matches!(walk.stage, Stage::Across) && walk.speed > 0.8 {
                    assert!(routine.pause_patrol());
                    traffic.reset(Vec2::ZERO);
                    routine.reserve(&mut traffic, None);
                    assert_eq!(traffic.lanes.len(), 3);
                    let stopped = position;
                    routine.patrol(&mut position, None, &map, &mut traffic, 0.05);
                    assert!(stopped.distance(position) < 0.01);
                    paused = true;
                }
            } else if !away && paused {
                returned = true;
                break;
            }
        }
        assert!(returned && length > 11.);
        assert_eq!(corners, 2);
        assert_eq!(position, home);
    }

    #[test]
    fn second_stop_avoids_seats_visitor_and_furniture() {
        let home = Vec2::new(-8., 4.);
        let first = home + Vec2::X * 3.;
        let mut traffic = Traffic::default();
        let mut map = CollisionMap::default();
        // Block each of the three possible branches in turn.
        let south = first - Vec2::Y * 1.3;
        let north = first + Vec2::Y * 1.3;
        let ahead = first + Vec2::X * 1.3;
        traffic.reset(north + Vec2::Y);
        traffic.reserve(south - Vec2::X, south + Vec2::X);
        assert!(traffic.extension(home, first, 1, &map).unwrap().x > first.x);
        map.add(Aabb2::from_centre(ahead.x, ahead.y, 0.4, 0.4));
        assert_eq!(traffic.extension(home, first, 1, &map), None);
    }

    #[test]
    fn a_break_ends_at_home_before_the_next_seat_transition() {
        let home = Vec2::new(-6., 4.);
        let mut p = home;
        let mut r = FloorRoutine::new(home, 1);
        let mut assignment = SeatAssignment::new(home, home - Vec2::X, 10.);
        let map = CollisionMap::default();
        let player = PlayerSeat::default();
        let mut traffic = Traffic::default();
        let mut left = false;
        let mut returned = false;
        // Allow both legs plus the original ten-second desk delay.
        for _ in 0..650 {
            traffic.reset(Vec2::ZERO);
            r.reserve(&mut traffic, Some(assignment.seat));
            if r.patrol(&mut p, Some(&assignment), &map, &mut traffic, 0.05) {
                assert_eq!(assignment.phase, SeatingPhase::Assigned);
                left |= home.distance(p) > 2.;
            } else {
                if left && !returned {
                    assert_eq!(home, p);
                    returned = true;
                }
                r.desk(&mut assignment, &mut p, &map, &player, false, 0.05);
                if assignment.seated() {
                    break;
                }
            }
        }
        assert!(returned && assignment.seated());
    }

    #[test]
    fn repeated_desk_visits_respect_conversation_and_player_claim() {
        let mut p = Vec2::X;
        let mut r = FloorRoutine::new(p, 0);
        let mut seat = SeatAssignment::new(p, Vec2::ZERO, 0.);
        let map = CollisionMap::default();
        let mut player = PlayerSeat::default();
        let mut visits = 0;
        for _ in 0..3200 {
            let was = seat.seated();
            r.desk(&mut seat, &mut p, &map, &player, false, 0.05);
            if !was && seat.seated() {
                visits += 1;
            }
        }
        assert!((3..=8).contains(&visits), "{visits}");
        while !seat.seated() {
            r.desk(&mut seat, &mut p, &map, &player, false, 0.05);
        }
        for _ in 0..3000 {
            r.desk(&mut seat, &mut p, &map, &player, true, 0.05);
        }
        assert!(seat.seated());
        player.claim(Vec2::Y, Vec2::ZERO, "Visitor");
        for _ in 0..300 {
            r.desk(&mut seat, &mut p, &map, &player, true, 0.05);
        }
        assert_eq!(p, Vec2::X);
    }
}
