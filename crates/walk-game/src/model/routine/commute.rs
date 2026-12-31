//! Colleagues passing through: out of the lift or off the stairs, a few
//! minutes in the lobby on a call or with a friend, then on to another floor.
//! The timetable is a pure function of the clock, so everyone is in at most
//! one place whether or not that floor is drawn. They hold no post and no
//! task: nothing here reads or stands in for a tenant record.

use std::collections::VecDeque;

use bevy_ecs::component::Component;
use bevy_math::Vec2;

use super::super::collision::{AVATAR_RADIUS, COLLEAGUE_RADIUS, CharacterBody, CollisionMap};
use super::super::navigation::{Clearance, plan};
use super::super::traversal::{KATA_LIFT_X, KATA_STOPS, LIFT_X, Shaft, StairLinks};
use super::super::traversal::{Mouth, STAIR_BOTTOM, STAIR_LEFT, STAIR_RIGHT, STAIR_TOP};
use super::Activity;

/// The first eight travel in pairs, the rest alone.
pub const COMMUTERS: usize = 12;
const PAIRED: usize = 8;
/// Never more than this many on one floor, whatever the clock says.
pub const FLOOR_CAP: usize = 4;
/// The two floors each group goes between.
const ROUNDS: [(u32, u32); 8] = [
    (5, 0),
    (4, 1),
    (6, 2),
    (7, 3),
    (8, 5),
    (5, 2),
    (3, 4),
    (1, 0),
];
/// Seconds between leaving one floor and stepping out on the other.
const RIDE: f32 = 16.;
/// Turn for the door with this long left on the floor.
const DEPART: f32 = 16.;
const PACE: f32 = 1.22;
/// Closest anyone comes to the player: both bodies and a hand's breadth.
const BERTH: f32 = AVATAR_RADIUS + COLLEAGUE_RADIUS + 0.12;

fn group(n: usize) -> usize {
    if n < PAIRED { n / 2 } else { n - PAIRED / 2 }
}

/// The person travelling with this one, if any.
pub fn friend(n: usize) -> Option<usize> {
    (n < PAIRED).then_some(n ^ 1)
}

/// A stable actor id for the same face on both of their floors.
pub fn actor(n: usize) -> String {
    format!("{}{n}", super::super::character_motion::identity::PASSING)
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Visit {
    pub level: u32,
    /// The floor they came from and will go back to.
    pub other: u32,
    pub since: f32,
    pub remaining: f32,
    /// Counts every stay, to vary where they stand and what they do.
    pub round: usize,
}

/// Where commuter `n` is at this moment, or `None` while between floors.
pub fn visit(n: usize, clock: f32) -> Option<Visit> {
    let g = group(n);
    let (first, second) = *ROUNDS.get(g)?;
    let half = 74. + g as f32 * 6.5;
    // Start mid-stay on the first floor, so the building opens populated.
    let t = clock.max(0.) + 12. + g as f32 * 9.5;
    let round = (t / half) as usize;
    let since = t - round as f32 * half;
    let remaining = half - RIDE - since;
    let (level, other) = if round.is_multiple_of(2) {
        (first, second)
    } else {
        (second, first)
    };
    (remaining > 0.).then_some(Visit {
        level,
        other,
        since,
        remaining,
        round,
    })
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Portal {
    Lift(Shaft),
    Stairs(Mouth),
}

impl Portal {
    /// Neighbouring floors take the stairs when a flight joins them. The Kata
    /// tower's lift serves its own floors, the main lift everything else.
    pub fn between(level: u32, other: u32, stairs: &StairLinks) -> Self {
        let mouth = if other < level {
            Mouth::Lower
        } else {
            Mouth::Upper
        };
        if level.abs_diff(other) == 1 && stairs.flight(level, mouth).is_some() {
            Self::Stairs(mouth)
        } else if KATA_STOPS.contains(&level) && KATA_STOPS.contains(&other) {
            Self::Lift(Shaft::Kata)
        } else {
            Self::Lift(Shaft::Main)
        }
    }

    /// Where they step onto the floor, clear of the doors and the rail.
    pub fn threshold(self, partner: bool) -> Vec2 {
        let aside = if partner { 0.72 } else { 0. };
        match self {
            Self::Lift(shaft) => {
                let x = match shaft {
                    Shaft::Main => LIFT_X,
                    Shaft::Kata => KATA_LIFT_X,
                };
                Vec2::new(x - 0.36 + aside, shaft.cabin().max_z + 0.82)
            }
            Self::Stairs(mouth) => {
                let x = (STAIR_LEFT + STAIR_RIGHT) * 0.5 - 0.36 + aside;
                match mouth {
                    Mouth::Lower => Vec2::new(x, STAIR_BOTTOM - 0.85),
                    Mouth::Upper => Vec2::new(x, STAIR_TOP + 0.85),
                }
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Stage {
    Arriving,
    Staying,
    Leaving,
    /// At the door, until nobody is looking.
    Waiting,
}

/// One commuter on the floor that is drawn. The renderer owns the transform
/// and passes everyone else's position in.
#[derive(Component, Clone, Debug)]
pub struct Errand {
    pub number: usize,
    pub stride: Vec2,
    /// The way to face while standing.
    pub facing: Vec2,
    spot: Vec2,
    door: Vec2,
    route: VecDeque<Vec2>,
    stage: Stage,
    round: usize,
    speed: f32,
    held: f32,
}

/// What stands around a commuter this frame.
pub struct Surroundings<'a> {
    pub map: &'a CollisionMap,
    pub player: Vec2,
    /// Every other body, not including the commuter itself.
    pub people: &'a [Vec2],
}

impl Surroundings<'_> {
    fn bodies(&self) -> Vec<CharacterBody> {
        self.people
            .iter()
            .map(|p| CharacterBody {
                x: p.x,
                z: p.y,
                radius: COLLEAGUE_RADIUS,
            })
            .collect()
    }
}

/// A free place to stand in the lobby, chosen by the stay and not at random.
/// The second of a pair stands within arm's reach of the first.
fn spot(n: usize, round: usize, around: &Surroundings<'_>) -> Option<Vec2> {
    let lead = friend(n).map_or(n, |other| n.min(other));
    let clear = Clearance::new(around.map, &[]);
    let open = |p: Vec2| {
        clear.connects(p, p)
            && Shaft::ALL
                .into_iter()
                .all(|shaft| p.distance(Portal::Lift(shaft).threshold(false)) > 2.3)
            // Leave the arrival mark and the middle of the aisle to the player.
            && p.distance(Vec2::new(-3., 4.2)) > 2.2
            && around.player.distance(p) > 1.9
    };
    let side = |p: Vec2| p + Vec2::new(0.86, 0.12);
    (0..40).find_map(|i| {
        let k = lead * 7 + round * 11 + i * 5;
        let p = Vec2::new(
            -9.6 + (k * 13 % 41) as f32 * 0.5,
            5.1 + (k * 7 % 17) as f32 * 0.24,
        );
        let mine = if n == lead { p } else { side(p) };
        // Both halves of a pair test the same two marks, so they agree on
        // which one is free whoever asks first.
        (open(p)
            && (friend(n).is_none() || open(side(p)))
            && around.people.iter().all(|other| {
                let gap = other.distance(mine);
                gap > if friend(n).is_some() { 0.7 } else { 1.5 }
            }))
        .then_some(mine)
    })
}

impl Errand {
    /// Step out onto the floor. `settled` places them mid-stay, for a floor
    /// that has only just been built around the player.
    pub fn begin(
        number: usize,
        visit: &Visit,
        portal: Portal,
        around: &Surroundings<'_>,
        settled: bool,
    ) -> Option<(Self, Vec2)> {
        if visit.remaining < DEPART + 9. {
            return None;
        }
        let door = portal.threshold(number % 2 == 1);
        let spot = spot(number, visit.round, around)?;
        // Prove the way in, which is also the way out, before appearing.
        let route = plan(door, spot, around.map, &around.bodies(), false)?;
        let start = if settled { spot } else { door };
        if around.player.distance(start) < BERTH
            || around.people.iter().any(|p| p.distance(start) < 0.6)
        {
            return None;
        }
        let first = route.front().copied().unwrap_or(spot);
        Some((
            Self {
                number,
                stride: Vec2::ZERO,
                facing: (first - door).normalize_or(Vec2::Y),
                spot,
                door,
                route: if settled { VecDeque::new() } else { route },
                stage: if settled {
                    Stage::Staying
                } else {
                    Stage::Arriving
                },
                round: visit.round,
                speed: 0.,
                held: 0.,
            },
            start,
        ))
    }

    pub fn walking(&self) -> bool {
        self.stride != Vec2::ZERO
    }

    /// Talking with the friend beside them.
    pub fn chatting(&self) -> bool {
        self.stage == Stage::Staying && friend(self.number).is_some()
    }

    pub fn activity(&self, clock: f32) -> Activity {
        match self.stage {
            Stage::Waiting => Activity::Screen,
            // Friends talk with their hands free, apart from the odd coffee.
            _ if friend(self.number).is_some() => {
                if (self.number + self.round).is_multiple_of(3) {
                    Activity::Coffee
                } else {
                    Activity::Rest
                }
            }
            Stage::Staying => match (self.number + self.round + (clock / 31.) as usize) % 4 {
                0 | 1 => Activity::Screen,
                2 => Activity::Call,
                _ => Activity::Coffee,
            },
            _ if self.number.is_multiple_of(3) => Activity::Coffee,
            _ => Activity::Rest,
        }
    }

    /// Advance one frame. Returns false once they have left the floor, which
    /// only ever happens at the door and while `unseen`.
    pub fn advance(
        &mut self,
        position: &mut Vec2,
        remaining: f32,
        around: &Surroundings<'_>,
        unseen: bool,
        dt: f32,
    ) -> bool {
        self.stride = Vec2::ZERO;
        if dt <= 0. {
            return true;
        }
        if remaining < DEPART && matches!(self.stage, Stage::Arriving | Stage::Staying) {
            // Without a way out yet, stay put and ask again shortly.
            self.held -= dt;
            if self.held <= 0. {
                self.held = 0.8;
                if let Some(route) = plan(*position, self.door, around.map, &around.bodies(), false)
                {
                    self.route = route;
                    self.stage = Stage::Leaving;
                    self.held = 0.;
                }
            }
        }
        if self.stage == Stage::Waiting && unseen {
            return false;
        }
        let before = *position;
        // The player first, then a colleague on a stroll of their own.
        let intruder = (around.player.distance(before) < BERTH)
            .then_some(around.player)
            .or_else(|| {
                around
                    .people
                    .iter()
                    .copied()
                    .find(|p| p.distance(before) < 2. * COLLEAGUE_RADIUS + 0.06)
            });
        if let Some(intruder) = intruder {
            // Make room. The room's own solids stop them backing into a desk.
            let away = (before - intruder).normalize_or(Vec2::X) * (1.7 * dt);
            for turn in [0., 0.9, -0.9, 1.6, -1.6] {
                let step = Vec2::from_angle(turn).rotate(away);
                let (x, z) =
                    around
                        .map
                        .resolve(before.x, before.y, step.x, step.y, COLLEAGUE_RADIUS);
                let next = Vec2::new(x, z);
                if next.distance(intruder) > before.distance(intruder) + 0.2 * dt
                    && self.clear(before, next, around)
                {
                    *position = next;
                    break;
                }
            }
            self.speed = 0.;
            self.stride = *position - before;
            self.facing = (intruder - *position).normalize_or(self.facing);
            return true;
        }
        let target = match self.stage {
            Stage::Arriving | Stage::Leaving => self.route.front().copied(),
            // Drift back after making room for somebody.
            Stage::Staying => (self.spot.distance(before) > 0.05
                && self.spot.distance(around.player) > BERTH + 0.5
                && around.people.iter().all(|p| p.distance(self.spot) > 0.7))
            .then_some(self.spot),
            Stage::Waiting => None,
        };
        let Some(target) = target else {
            self.speed = 0.;
            match self.stage {
                Stage::Arriving => self.stage = Stage::Staying,
                Stage::Leaving => self.stage = Stage::Waiting,
                Stage::Waiting => self.facing = Vec2::NEG_Y,
                Stage::Staying => self.facing = self.outlook(before, around),
            }
            return true;
        };
        let delta = target - before;
        // Ease into the last mark; carry speed through the bends before it.
        let left = delta.length()
            + self
                .route
                .iter()
                .zip(self.route.iter().skip(1))
                .map(|(a, b)| a.distance(*b))
                .sum::<f32>();
        self.speed = (self.speed + 2.6 * dt)
            .min(PACE + (self.number % 4) as f32 * 0.06)
            .min((3.2 * left).sqrt().max(0.12));
        let next = before + delta.clamp_length_max(self.speed * dt);
        // Give way to the player early, and to anyone already standing there.
        let heading = delta.normalize_or_zero();
        let offset = around.player - before;
        let crossing = offset.length() < 1.5 && offset.dot(heading) > 0.;
        if crossing || !self.clear(before, next, around) {
            self.speed = 0.;
            self.held += dt;
            self.facing = if crossing {
                offset.normalize_or(self.facing)
            } else {
                heading
            };
            if self.held > 1.6 && !crossing {
                self.held = 0.;
                if let Some(end) = self.route.back().copied()
                    && let Some(route) = plan(before, end, around.map, &around.bodies(), false)
                {
                    self.route = route;
                }
            }
            return true;
        }
        self.held = 0.;
        *position = next;
        self.stride = next - before;
        self.facing = heading;
        if next.distance_squared(target) < 1e-6 && self.stage != Stage::Staying {
            self.route.pop_front();
        }
        true
    }

    /// No step may close on another body that is already near.
    fn clear(&self, from: Vec2, to: Vec2, around: &Surroundings<'_>) -> bool {
        around.people.iter().all(|p| {
            let gap = p.distance(to);
            gap > 2. * COLLEAGUE_RADIUS + 0.04 || gap > p.distance(from)
        }) && {
            let gap = around.player.distance(to);
            gap > BERTH || gap > around.player.distance(from)
        }
    }

    /// Friends face one another. Someone alone looks out of the windows.
    fn outlook(&self, at: Vec2, around: &Surroundings<'_>) -> Vec2 {
        if friend(self.number).is_some()
            && let Some(other) = around
                .people
                .iter()
                .filter(|p| p.distance(at) < 1.4)
                .min_by(|a, b| a.distance(at).total_cmp(&b.distance(at)))
        {
            return (*other - at).normalize_or(Vec2::Y);
        }
        Vec2::from_angle((self.number * 5 + self.round) as f32 * 0.7).lerp(Vec2::Y, 0.6)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::building::{colleague_body, plan_floor, register_station};
    use crate::model::building::{Building, LEVELS};

    fn floor(building: &Building, level: u32) -> (CollisionMap, Vec<Vec2>) {
        let mut map = CollisionMap::default();
        let mut people = Vec::new();
        for station in &plan_floor(building, level).unwrap().stations {
            register_station(&mut map, station);
            let body = colleague_body(station);
            people.push(Vec2::new(body.x, body.z));
        }
        for solid in building.stairs.landing_solids(level) {
            map.add(solid);
        }
        (map, people)
    }

    #[test]
    fn everyone_is_on_one_floor_at_a_time_and_no_floor_fills_up() {
        let mut met = [false; LEVELS as usize];
        for tick in 0..7200 {
            let clock = tick as f32 * 0.5;
            let mut count = [0; LEVELS as usize];
            for n in 0..COMMUTERS {
                assert_eq!(visit(n, clock), visit(n, clock));
                if let Some(v) = visit(n, clock) {
                    assert!(v.level < LEVELS && v.level != v.other);
                    count[v.level as usize] += 1;
                    met[v.level as usize] = true;
                    if let Some(other) = friend(n) {
                        assert_eq!(visit(other, clock).map(|o| o.level), Some(v.level));
                    }
                }
            }
            assert!(count.iter().all(|c| *c <= FLOOR_CAP), "{clock} {count:?}");
        }
        assert_eq!(met, [true; LEVELS as usize]);
    }

    #[test]
    fn a_departure_is_followed_by_an_arrival_on_the_other_floor() {
        for n in 0..COMMUTERS {
            let mut stays: Vec<Visit> = Vec::new();
            let mut gap = 0.;
            for tick in 0..12_000 {
                match visit(n, tick as f32 * 0.1) {
                    Some(v) if stays.last().is_none_or(|s| s.round != v.round) => {
                        if let Some(last) = stays.last() {
                            assert_eq!((last.level, last.other), (v.other, v.level));
                            assert!((gap - RIDE).abs() < 0.3, "{gap}");
                        }
                        gap = 0.;
                        stays.push(v);
                    }
                    Some(_) => {}
                    None => gap += 0.1,
                }
            }
            assert!(stays.len() > 8);
        }
    }

    #[test]
    fn stays_are_walked_from_door_to_door_without_touching_anyone() {
        let building = Building::load();
        let mut served = 0;
        for level in 0..LEVELS {
            let (map, staff) = floor(&building, level);
            let mut here: Vec<(Errand, Vec2)> = Vec::new();
            let (mut peak, mut chats) = (0, 0);
            for tick in 0..6000 {
                let dt = 0.05;
                let clock = tick as f32 * dt;
                // Walk the player up and down the lobby, straight through
                // wherever people like to stand, pausing at either end.
                let t = clock * 0.16;
                let player = Vec2::new(-1. + 8. * t.sin(), 6.4 + 0.9 * (t * 2.3).cos());
                for n in 0..COMMUTERS {
                    let Some(v) = visit(n, clock).filter(|v| v.level == level) else {
                        continue;
                    };
                    if here.iter().any(|(e, _)| e.number == n) {
                        continue;
                    }
                    let mut people = staff.clone();
                    people.extend(here.iter().map(|(_, p)| *p));
                    let around = Surroundings {
                        map: &map,
                        player,
                        people: &people,
                    };
                    let portal = Portal::between(level, v.other, &building.stairs);
                    if let Some((errand, at)) = Errand::begin(n, &v, portal, &around, tick == 0) {
                        assert!(tick == 0 || at == errand.door);
                        here.push((errand, at));
                        served += 1;
                    }
                }
                peak = peak.max(here.len());
                let mut i = 0;
                while i < here.len() {
                    let mut people = staff.clone();
                    people.extend(
                        here.iter()
                            .enumerate()
                            .filter(|(j, _)| *j != i)
                            .map(|(_, row)| row.1),
                    );
                    let around = Surroundings {
                        map: &map,
                        player,
                        people: &people,
                    };
                    let (errand, at) = &mut here[i];
                    let left = visit(errand.number, clock)
                        .filter(|v| v.level == level)
                        .map_or(0., |v| v.remaining);
                    let before = *at;
                    let unseen = tick % 200 > 100;
                    let stays = errand.advance(at, left, &around, unseen, dt);
                    let step = at.distance(before);
                    assert!(step <= 1.72 * dt, "{level} {step}");
                    assert_eq!(errand.stride, *at - before);
                    assert!(
                        map.solids.iter().all(|s| !s.contains(at.x, at.y)),
                        "{level} {at}"
                    );
                    for p in &people {
                        let gap = at.distance(*p);
                        assert!(gap > 0.5 || gap >= before.distance(*p), "{level} {gap}");
                    }
                    // The player keeps moving; the commuter never closes in.
                    let gap = at.distance(player);
                    assert!(gap > BERTH - 0.01 || gap >= before.distance(player) - 1e-4);
                    chats += usize::from(errand.chatting() && !errand.walking());
                    if stays {
                        i += 1;
                    } else {
                        assert!(unseen && at.distance(errand.door) < 0.9);
                        here.remove(i);
                    }
                }
            }
            assert!(peak <= FLOOR_CAP + 1, "{level} {peak}");
            assert!(chats > 0 || matches!(level, 8), "{level}");
        }
        assert!(served > 20, "{served}");
    }

    #[test]
    fn nobody_leaves_while_the_door_is_watched() {
        let building = Building::load();
        let (map, people) = floor(&building, 5);
        let around = Surroundings {
            map: &map,
            player: Vec2::new(-12., 10.),
            people: &people,
        };
        let v = visit(0, 0.).unwrap();
        let portal = Portal::between(5, v.other, &building.stairs);
        let (mut errand, mut at) = Errand::begin(0, &v, portal, &around, false).unwrap();
        for _ in 0..1200 {
            assert!(errand.advance(&mut at, 5., &around, false, 0.05));
        }
        assert_eq!(errand.stage, Stage::Waiting);
        assert_eq!(errand.activity(0.), Activity::Screen);
        assert!(!errand.advance(&mut at, 0., &around, true, 0.05));
    }
}
