//! Same-floor wayfinding over the live collision map. Routes supply movement intent.

use std::collections::VecDeque;

use bevy_ecs::prelude::Resource;
use bevy_math::Vec2;

use super::collision::{AVATAR_RADIUS, Aabb2, CharacterBody, CollisionMap};
use super::seating::SeatDestination;
use super::traversal::{Shaft, stairwell};

#[cfg(any(test, target_arch = "wasm32"))]
pub(crate) mod sign;

const CELL: f32 = 0.45;
// A finer grid reaches the two inner T2 desks through their narrow aisle.
const VISIT_CELL: f32 = 0.25;
const CLEARANCE: f32 = AVATAR_RADIUS + 0.10;
const ARRIVAL: f32 = 0.14;
const MAX_CELLS: usize = 12_000;

/// Distance and first significant bend on the current walking leg.
/// Travel between floors is deliberately excluded.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Directions {
    pub remaining: f32,
    pub bend: Option<Bend>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bend {
    pub distance: f32,
    pub point: Vec2,
    pub exit: Vec2,
    pub turn: Turn,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Turn {
    Left,
    Right,
    Back,
}

impl Directions {
    pub fn cue(self, to_lift: bool) -> String {
        let end = if to_lift { "to lift" } else { "remaining" };
        if self.remaining < 1. {
            return if to_lift { "At the lift" } else { "Arriving" }.into();
        }
        let next = match self.bend {
            Some(bend) => {
                let action = match bend.turn {
                    Turn::Left => "Turn left",
                    Turn::Right => "Turn right",
                    Turn::Back => "Turn back",
                };
                if bend.distance < 1. {
                    action.into()
                } else {
                    format!("{action} in {:.0} m", bend.distance)
                }
            }
            None => "Continue".into(),
        };
        format!("{next}   /   {:.0} m {end}", self.remaining.ceil())
    }
}

#[derive(Default, Resource)]
pub struct ClickWalk {
    pub(super) journey: Option<super::journey::Journey>,
    pending: Option<(u32, Vec2)>,
    route: Option<(u32, VecDeque<Vec2>)>,
    visit: Option<(String, String)>,
    arrived: Option<String>,
    pub(super) seat: Option<SeatDestination>,
    seat_arrival: Option<SeatDestination>,
    destination: Vec2,
    retries: u8,
    stalled: f32,
    closest: Option<f32>,
    unavailable: f32,
}

impl ClickWalk {
    pub fn request(&mut self, floor: u32, target: Vec2) {
        *self = Self {
            pending: Some((floor, target)),
            destination: target,
            ..Self::default()
        };
    }

    pub fn visit(&mut self, floor: u32, position: Vec2, room: &str, name: &str) {
        self.request(floor, position);
        self.visit = Some((room.to_owned(), format!("Walking to {name}    Esc  Cancel")));
    }

    pub fn visiting(&self) -> Option<&str> {
        self.visit
            .as_ref()
            .map(|(room, _)| room.as_str())
            .or_else(|| self.journey.as_ref().map(|j| j.room.as_str()))
    }

    pub fn take_arrival(&mut self) -> Option<String> {
        self.arrived.take()
    }

    pub fn take_seat_arrival(&mut self) -> Option<SeatDestination> {
        self.seat_arrival.take()
    }

    /// The seat arrival a completed walk left, before `seat_route::arrive` claims or drops it.
    pub fn pending_seat_arrival(&self) -> Option<&SeatDestination> {
        self.seat_arrival.as_ref()
    }

    pub fn cancel(&mut self) {
        *self = Self::default();
    }

    pub(crate) fn fail_route(&mut self) {
        self.cancel();
        self.unavailable = 2.5;
    }

    /// The end of the pending or planned walk, if it belongs on this map.
    pub fn target(&self, floor: u32) -> Option<Vec2> {
        if let Some((origin, point)) = self.pending {
            return (origin == floor).then_some(point);
        }
        self.route
            .as_ref()
            .filter(|(origin, _)| *origin == floor)
            .and_then(|(_, route)| route.back().copied())
    }

    /// Measure the actual polyline. Summing spaced floor decals cuts across
    /// bends and undercounts the first and last partial intervals.
    pub fn directions(&self, floor: u32, position: Vec2) -> Option<Directions> {
        let (level, route) = self.route.as_ref()?;
        if *level != floor || route.is_empty() || self.pending.is_some() {
            return None;
        }
        let mut start = position;
        let mut incoming = Vec2::ZERO;
        let mut remaining = 0.;
        let mut bend = None;
        for &point in route {
            let segment = point - start;
            let length = segment.length();
            if length <= f32::EPSILON {
                continue;
            }
            let exit = segment / length;
            // Ignore small steering corrections. In the floor's X/Z plane
            // north is -Z, so a positive signed turn leads to the right.
            let dot = incoming.dot(exit);
            if bend.is_none() && incoming != Vec2::ZERO && dot < 0.82 {
                bend = Some(Bend {
                    point: start,
                    exit,
                    distance: remaining,
                    turn: if dot < -0.94 {
                        Turn::Back
                    } else if incoming.perp_dot(exit) > 0. {
                        Turn::Right
                    } else {
                        Turn::Left
                    },
                });
            }
            remaining += length;
            start = point;
            incoming = exit;
        }
        Some(Directions { remaining, bend })
    }

    /// Sample a fixed travel distance along the route. Unlike the floor
    /// markers, this point moves continuously as the player rounds a bend.
    pub fn look_ahead(&self, floor: u32, position: Vec2, distance: f32) -> Option<Vec2> {
        let (origin, path) = self.route.as_ref()?;
        if *origin != floor {
            return None;
        }
        let mut start = position;
        let mut remaining = distance.max(0.);
        for &end in path {
            let length = end.distance(start);
            if length > remaining {
                return Some(start.lerp(end, remaining / length));
            }
            start = end;
            remaining -= length;
        }
        path.back().copied()
    }

    /// Sample backwards from the destination so markers stay planted as the
    /// walker moves. Carry the spacing across bends instead of cutting corners.
    pub fn trail(&self, floor: u32, position: Vec2) -> Vec<(Vec2, Vec2)> {
        let Some((level, route)) = &self.route else {
            return vec![];
        };
        let Some(&destination) = route.back().filter(|_| *level == floor) else {
            return vec![];
        };
        let mut end = destination;
        let mut marks = Vec::new();
        let mut gap = 0.35;
        for start in route.iter().rev().skip(1).copied().chain([position]) {
            let length = end.distance(start);
            let dir = (end - start).normalize_or_zero();
            while gap < length {
                let point = end - dir * gap;
                if point.distance(position) > 0.55 {
                    marks.push((point, dir));
                }
                gap += 0.85;
            }
            gap -= length;
            end = start;
        }
        marks.reverse();
        marks
    }

    pub fn hint(&self) -> Option<&str> {
        if let Some(journey) = &self.journey {
            Some(&journey.hint)
        } else if self.route.is_some() {
            Some(
                self.visit
                    .as_ref()
                    .map_or("Walking to map pin    Esc  Cancel", |(_, hint)| hint),
            )
        } else if self.unavailable > 0.0 {
            Some("No clear walking route to that point")
        } else {
            None
        }
    }

    pub fn steer(&mut self, step: NavigationStep<'_>) -> Vec2 {
        let NavigationStep {
            floor,
            position,
            colliders,
            characters,
            speed,
            dt,
        } = step;
        if let Some((origin, target)) = self.pending.take() {
            if origin != floor {
                self.cancel();
                return Vec2::ZERO;
            }
            self.closest = None;
            // Aim for the chair's approach point. A conversation stops short
            // of a person, which can be on the wrong side of a desk.
            let visiting = self.visit.is_some() && self.seat.is_none();
            let cell = if self.visit.is_some() {
                VISIT_CELL
            } else {
                CELL
            };
            let mut path = plan_grid(position, target, colliders, characters, visiting, cell);
            // Same coarse-then-fine grid as `plan`: the coarse grid can step over a gap
            // between desks that a body still fits through.
            if path.is_none() && cell == CELL {
                path = plan_grid(
                    position, target, colliders, characters, visiting, VISIT_CELL,
                );
            }
            self.route = path.map(|path| (floor, path));
            if self.route.is_none() {
                self.fail_route();
            }
        }
        self.unavailable = (self.unavailable - dt).max(0.0);
        let Some((origin, route)) = self.route.as_mut() else {
            return Vec2::ZERO;
        };
        if *origin != floor {
            self.cancel();
            return Vec2::ZERO;
        }
        while route
            .front()
            .is_some_and(|point| point.distance_squared(position) <= ARRIVAL * ARRIVAL)
        {
            route.pop_front();
            self.closest = None;
            self.stalled = 0.;
        }
        let Some(next) = route.front() else {
            let arrival = self.visit.take().map(|(room, _)| room);
            let seat = self.seat.take();
            self.cancel();
            if seat.is_some() {
                self.seat_arrival = seat;
            } else {
                self.arrived = arrival;
            }
            return Vec2::ZERO;
        };
        // Sliding against furniture can register speed without ever getting
        // closer. Require measurable progress on this leg before resetting.
        let distance = next.distance(position);
        let progressed = self.closest.is_none_or(|best| distance < best - 0.02);
        if progressed {
            self.closest = Some(distance);
            self.stalled = 0.;
        }
        if speed < 0.04 || !progressed {
            self.stalled += dt;
        }
        if self.stalled > 0.55 {
            // Someone may have stepped into the aisle. Preserve the original
            // pin or colleague, not the old route's snapped end point.
            if self.retries < 2 {
                self.retries += 1;
                self.stalled = 0.;
                self.pending = Some((floor, self.destination));
                return Vec2::ZERO;
            }
            self.cancel();
            self.unavailable = 2.5;
            return Vec2::ZERO;
        }
        (*next - position).normalize_or_zero()
    }
}

pub struct NavigationStep<'a> {
    pub floor: u32,
    pub position: Vec2,
    pub colliders: &'a CollisionMap,
    pub characters: &'a [CharacterBody],
    pub speed: f32,
    pub dt: f32,
}

pub(super) struct Clearance<'a> {
    bounds: Aabb2,
    solids: Vec<Aabb2>,
    characters: &'a [CharacterBody],
}

impl<'a> Clearance<'a> {
    pub(super) fn new(map: &CollisionMap, characters: &'a [CharacterBody]) -> Self {
        // Same-floor navigation keeps clear of the vertical routes, whose transitions
        // require the player's own stair or lift controls. Both cabins are obstacles: a route
        // through closed lift doors walks into them and gives up.
        Self {
            bounds: map.bounds.expand(-CLEARANCE),
            solids: map
                .solids
                .iter()
                .copied()
                .chain([stairwell(), Shaft::Main.cabin(), Shaft::Kata.cabin()])
                .map(|solid| solid.expand(CLEARANCE))
                .collect(),
            characters,
        }
    }

    pub(super) fn connects(&self, from: Vec2, to: Vec2) -> bool {
        self.bounds.contains(to.x, to.y)
            && self.solids.iter().all(|solid| clears_box(*solid, from, to))
            && self.characters.iter().all(|body| {
                let center = Vec2::new(body.x, body.z);
                let delta = to - from;
                let toward = center - from;
                let reach = body.radius + CLEARANCE;
                if toward.length_squared() < reach * reach {
                    // A player can start close to a colleague and still move away.
                    return toward.dot(delta) <= 0.0
                        && center.distance_squared(to) >= reach * reach;
                }
                let t =
                    (toward.dot(delta) / delta.length_squared().max(f32::EPSILON)).clamp(0.0, 1.0);
                center.distance_squared(from + delta * t) >= reach * reach
            })
    }
}

fn clears_box(solid: Aabb2, from: Vec2, to: Vec2) -> bool {
    if !solid.contains(from.x, from.y) {
        return solid
            .segment_entry(from.to_array(), to.to_array())
            .is_none();
    }
    // At a wall or desk the player can already be in the extra clearance band.
    // Connect only through its closest edge so the first step moves away from the face.
    let edges = [
        (from.x - solid.min_x, to.x < solid.min_x),
        (solid.max_x - from.x, to.x > solid.max_x),
        (from.y - solid.min_z, to.y < solid.min_z),
        (solid.max_z - from.y, to.y > solid.max_z),
    ];
    let closest = edges
        .iter()
        .map(|(distance, _)| *distance)
        .fold(f32::INFINITY, f32::min);
    edges
        .into_iter()
        .any(|(distance, exits)| exits && distance <= closest + 0.002)
}

pub(super) fn plan(
    start: Vec2,
    target: Vec2,
    map: &CollisionMap,
    characters: &[CharacterBody],
    visiting: bool,
) -> Option<VecDeque<Vec2>> {
    let search = |cell| plan_grid(start, target, map, characters, visiting, cell);
    if visiting {
        return search(VISIT_CELL);
    }
    // The coarse grid can step over a gap between desks that a body still fits through.
    search(CELL).or_else(|| search(VISIT_CELL))
}

fn plan_grid(
    start: Vec2,
    target: Vec2,
    map: &CollisionMap,
    characters: &[CharacterBody],
    visiting: bool,
    cell: f32,
) -> Option<VecDeque<Vec2>> {
    if !start.is_finite() || !target.is_finite() {
        return None;
    }
    let clear = Clearance::new(map, characters);
    if !clear.bounds.contains(target.x, target.y) {
        return None;
    }
    if !visiting && clear.connects(start, target) {
        return Some(VecDeque::from([target]));
    }
    let min = Vec2::new(clear.bounds.min_x, clear.bounds.min_z);
    let max = Vec2::new(clear.bounds.max_x, clear.bounds.max_z);

    let width = ((max.x - min.x) / cell).floor() as usize + 1;
    let depth = ((max.y - min.y) / cell).floor() as usize + 1;
    let count = width.checked_mul(depth)?;
    if count > MAX_CELLS {
        return None;
    }
    let point = |id: usize| min + Vec2::new((id % width) as f32, (id / width) as f32) * cell;
    let mut parent = vec![None; count];
    let mut queue = VecDeque::new();
    for (id, ancestor) in parent.iter_mut().enumerate() {
        let p = point(id);
        if start.distance_squared(p) <= cell * cell * 2.0 && clear.connects(start, p) {
            *ancestor = Some(id);
            queue.push_back(id);
        }
    }
    let mut nearest = None;
    let mut nearest_distance = if visiting {
        2.8_f32.powi(2)
    } else {
        (CELL * 1.5).powi(2)
    };
    while let Some(id) = queue.pop_front() {
        let p = point(id);
        let distance = p.distance_squared(target);
        if !visiting && distance <= CELL * CELL * 2.0 && clear.connects(p, target) {
            return Some(waypoints(start, id, Some(target), &parent, point, &clear));
        }
        // A colleague occupies the target. Approach from a clear aisle with
        // some space for conversation, even when the figure is seated.
        let visible = !visiting
            || (distance < nearest_distance.max(1.65_f32.powi(2))
                && map.solids.iter().all(|solid| {
                    solid.contains(target.x, target.y)
                        || solid
                            .segment_entry(p.to_array(), target.to_array())
                            .is_none()
                }));
        if visiting && visible && distance <= 1.65_f32.powi(2) && distance >= 1.0 {
            return Some(waypoints(start, id, None, &parent, point, &clear));
        }
        if visible && distance < nearest_distance {
            nearest = Some(id);
            nearest_distance = distance;
        }
        for neighbour in [
            (id % width > 0).then(|| id - 1),
            (id % width + 1 < width).then(|| id + 1),
            (id >= width).then(|| id - width),
            (id + width < count).then(|| id + width),
        ]
        .into_iter()
        .flatten()
        {
            if parent[neighbour].is_none() && clear.connects(p, point(neighbour)) {
                parent[neighbour] = Some(id);
                queue.push_back(neighbour);
            }
        }
    }
    // A map pin can snap by 1.5 cells. A visit can stop farther away when a
    // desk blocks the preferred approach, within conversation range.
    nearest.map(|id| waypoints(start, id, None, &parent, point, &clear))
}

fn waypoints(
    start: Vec2,
    mut id: usize,
    target: Option<Vec2>,
    parent: &[Option<usize>],
    point: impl Fn(usize) -> Vec2,
    clear: &Clearance<'_>,
) -> VecDeque<Vec2> {
    let mut grid = VecDeque::new();
    if let Some(target) = target {
        grid.push_back(target);
    }
    while let Some(ancestor) = parent[id] {
        grid.push_front(point(id));
        if ancestor == id {
            break;
        }
        id = ancestor;
    }
    let mut route = VecDeque::new();
    let mut from = start;
    while let Some(first) = grid.pop_front() {
        let next = if let Some(index) = grid.iter().rposition(|&point| clear.connects(from, point))
        {
            grid.drain(..=index).next_back().unwrap_or(first)
        } else {
            first
        };
        route.push_back(next);
        from = next;
    }
    route
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_route_to_a_desk_behind_either_lift_goes_round_the_cabin() {
        let map = CollisionMap::default();
        for shaft in [Shaft::Main, Shaft::Kata] {
            let start = Vec2::new(shaft.x() + 1.6, shaft.door() + 0.6);
            let target = Vec2::new(shaft.x(), shaft.back() - 0.8);
            let route = plan(start, target, &map, &[], false).unwrap();
            assert_eq!(route.back(), Some(&target));
            let mut from = start;
            for to in route {
                assert!(
                    shaft
                        .cabin()
                        .segment_entry(from.to_array(), to.to_array())
                        .is_none(),
                    "{shaft:?}: {from} to {to} crosses the cabin"
                );
                from = to;
            }
        }
    }

    #[test]
    fn directions_measure_the_route_and_face_the_first_exit() {
        let mut walk = ClickWalk {
            route: Some((
                5,
                VecDeque::from([Vec2::ZERO, Vec2::X * 3., Vec2::new(3., -2.)]),
            )),
            ..Default::default()
        };
        let cue = walk.directions(5, Vec2::Y * 4.).unwrap();
        assert_eq!(cue.remaining, 9.);
        let bend = cue.bend.unwrap();
        assert_eq!(bend.point, Vec2::ZERO);
        assert_eq!(bend.exit, Vec2::X);
        assert_eq!(bend.turn, Turn::Right);
        assert_eq!(cue.cue(true), "Turn right in 4 m   /   9 m to lift");
        let next = walk.directions(5, Vec2::ZERO).unwrap();
        assert_eq!(next.cue(false), "Turn left in 3 m   /   5 m remaining");
        assert!(walk.directions(4, Vec2::ZERO).is_none());
        walk.cancel();
        assert!(walk.directions(5, Vec2::ZERO).is_none());
    }

    #[test]
    fn directions_ignore_small_corrections_and_announce_reversals() {
        let walk = ClickWalk {
            route: Some((5, VecDeque::from([Vec2::X, Vec2::new(2., 0.1), Vec2::X]))),
            ..Default::default()
        };
        let cue = walk.directions(5, Vec2::ZERO).unwrap();
        assert_eq!(cue.bend.unwrap().turn, Turn::Back);
        assert!(cue.cue(false).starts_with("Turn back in 2 m"));
    }

    #[test]
    fn trail_follows_bends_and_clears_on_cancel() {
        let mut walk = ClickWalk {
            route: Some((2, VecDeque::from([Vec2::X * 3., Vec2::new(3., 2.)]))),
            ..Default::default()
        };
        assert_eq!(walk.look_ahead(2, Vec2::X, 2.5), Some(Vec2::new(3., 0.5)));
        assert_eq!(
            walk.look_ahead(2, Vec2::new(1.1, 0.), 2.5),
            Some(Vec2::new(3., 0.6))
        );
        assert_eq!(walk.look_ahead(2, Vec2::ZERO, 10.), Some(Vec2::new(3., 2.)));
        assert!(walk.look_ahead(5, Vec2::ZERO, 2.5).is_none());
        let marks = walk.trail(2, Vec2::ZERO);
        assert!(marks.len() >= 4);
        assert_eq!(marks[0].1, Vec2::X);
        assert_eq!(marks.last().unwrap().1, Vec2::Y);
        assert!(marks.iter().all(|(p, _)| p.x == 3. || p.y == 0.));
        assert_eq!(marks.last(), walk.trail(2, Vec2::X).last());
        assert!(walk.trail(3, Vec2::ZERO).is_empty());
        walk.cancel();
        assert!(walk.trail(2, Vec2::ZERO).is_empty());
    }

    #[test]
    fn every_station_has_an_approach_among_the_desks_and_colleagues() {
        use crate::building::{colleague_body, plan_floor, register_station};
        let building = crate::model::building::Building::load();
        let mut unreachable = Vec::new();
        for level in &building.levels {
            let stations = plan_floor(&building, level.index).unwrap().stations;
            let mut bodies: Vec<_> = stations.iter().map(colleague_body).collect();
            let mut map = CollisionMap::default();
            for station in &stations {
                register_station(&mut map, station);
            }
            for seated in [false, true] {
                if seated {
                    for (station, body) in stations.iter().zip(&mut bodies) {
                        if station.kind == crate::building::StationKind::Desk {
                            body.x = station.x;
                            body.z = station.z + crate::model::seating::CHAIR_Z;
                        }
                    }
                }
                for (station, body) in stations.iter().zip(&bodies) {
                    let goal = Vec2::new(body.x, body.z);
                    let path = plan(Vec2::new(-3., 4.2), goal, &map, &bodies, true);
                    if path
                        .as_ref()
                        .and_then(|path| path.back())
                        .is_none_or(|end| end.distance(goal) >= 2.8)
                    {
                        unreachable.push((station.room.clone(), seated));
                    }
                }
            }
        }
        assert!(unreachable.is_empty(), "No route to {unreachable:?}");
    }

    #[test]
    fn a_new_obstacle_replans_the_walk_and_retries_are_bounded() {
        let map = CollisionMap::default();
        let body = [CharacterBody {
            x: -6.,
            z: 4.,
            radius: 0.28,
        }];
        let mut walk = ClickWalk::default();
        let start = Vec2::new(-8., 4.);
        let goal = Vec2::new(-4., 4.);
        walk.request(5, goal);
        let step = |characters| NavigationStep {
            floor: 5,
            position: start,
            colliders: &map,
            characters,
            speed: 0.,
            dt: 0.1,
        };
        assert_eq!(walk.steer(step(&[])), Vec2::X);
        for _ in 0..5 {
            walk.steer(step(&body));
        }
        assert!(walk.steer(step(&body)).y.abs() > 0.01);
        assert_eq!(walk.target(5), Some(goal));
        for _ in 0..13 {
            walk.steer(step(&body));
        }
        assert!(walk.target(5).is_none());
        assert!(walk.hint().unwrap().contains("No clear"));
    }

    #[test]
    fn drifting_sideways_does_not_keep_a_blocked_walk_alive() {
        let map = CollisionMap::default();
        let mut walk = ClickWalk::default();
        walk.request(5, Vec2::new(-4., 4.));
        for frame in 0..30 {
            walk.steer(NavigationStep {
                floor: 5,
                position: Vec2::new(-8., if frame % 2 == 0 { 4. } else { 4.05 }),
                colliders: &map,
                characters: &[],
                speed: 0.5,
                dt: 0.1,
            });
        }
        assert!(walk.target(5).is_none());
        assert!(walk.hint().unwrap().contains("No clear"));
    }

    #[test]
    fn visits_cannot_start_conversations_through_a_partition() {
        let mut map = CollisionMap::default();
        map.add(Aabb2::from_bounds(-6.0, -10.0, -5.9, 14.0));
        assert!(plan(Vec2::new(-8., 4.), Vec2::new(-5.4, 4.), &map, &[], true).is_none());
    }

    #[test]
    fn visits_stop_outside_the_body_and_only_report_completed_walks() {
        let map = CollisionMap::default();
        let body = [CharacterBody {
            x: -6.,
            z: 4.,
            radius: 0.28,
        }];
        let mut walk = ClickWalk::default();
        let goal = Vec2::new(-6., 4.);
        let step = |position| NavigationStep {
            floor: 5,
            position,
            colliders: &map,
            characters: &body,
            speed: 1.,
            dt: 0.016,
        };
        walk.visit(5, goal, "op9", "Lily Banks");
        walk.steer(step(Vec2::new(-9., 4.)));
        assert!(walk.hint().unwrap().contains("Lily Banks"));
        let end = walk.target(5).unwrap();
        assert!((1.0..=1.65).contains(&end.distance(goal)));
        walk.steer(step(end));
        assert_eq!(walk.take_arrival().as_deref(), Some("op9"));
        assert_eq!(walk.take_arrival(), None);
        walk.visit(5, goal, "op9", "Lily Banks");
        walk.cancel();
        walk.steer(step(end));
        assert_eq!(walk.take_arrival(), None);
    }

    #[test]
    fn the_plan_detours_around_solids_and_colleagues_to_the_exact_target() {
        let mut map = CollisionMap::default();
        map.add(Aabb2::from_centre(-6.0, 4.0, 2.6, 2.0));
        let bodies = [CharacterBody {
            x: -6.0,
            z: 5.7,
            radius: 0.28,
        }];
        let start = Vec2::new(-9.0, 4.0);
        let goal = Vec2::new(-3.0, 4.0);
        let route = plan(start, goal, &map, &bodies, false).unwrap();
        assert!(route.len() > 1);
        assert_eq!(route.back(), Some(&goal));
        let clear = Clearance::new(&map, &bodies);
        let mut origin = start;
        for point in route {
            assert!(clear.connects(origin, point));
            origin = point;
        }
    }

    #[test]
    fn the_plan_rejects_a_disconnected_target_and_leaves_a_wall_contact() {
        let mut map = CollisionMap::default();
        map.add(Aabb2::from_bounds(-6.0, -10.0, -5.0, 14.0));
        let start = Vec2::new(-6.35, 3.0);
        assert!(plan(start, Vec2::new(-3.0, 3.0), &map, &[], false).is_none());
        assert_eq!(
            plan(start, Vec2::new(-8.0, 3.0), &map, &[], false).unwrap(),
            VecDeque::from([Vec2::new(-8.0, 3.0)]),
        );
    }
}
