//! Same-floor wayfinding over the live collision map. Routes supply movement intent.

use std::collections::VecDeque;

use bevy_ecs::prelude::Resource;
use bevy_math::Vec2;

use super::collision::{AVATAR_RADIUS, Aabb2, CharacterBody, CollisionMap};
use super::traversal::{LIFT_BACK, LIFT_DOOR, LIFT_WIDTH, LIFT_X, stairwell};

const CELL: f32 = 0.45;
const CLEARANCE: f32 = AVATAR_RADIUS + 0.10;
const ARRIVAL: f32 = 0.14;
const MAX_CELLS: usize = 4_000;

#[derive(Default, Resource)]
pub struct ClickWalk {
    pending: Option<(u32, Vec2)>,
    route: Option<(u32, VecDeque<Vec2>)>,
    stalled: f32,
    unavailable: f32,
}

impl ClickWalk {
    pub fn request(&mut self, floor: u32, target: Vec2) {
        *self = Self {
            pending: Some((floor, target)),
            ..Self::default()
        };
    }

    pub fn cancel(&mut self) {
        *self = Self::default();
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

    pub fn hint(&self) -> Option<&'static str> {
        if self.route.is_some() {
            Some("Walking to map pin · Esc  Cancel")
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
                return Vec2::ZERO;
            }
            self.route = plan(position, target, colliders, characters).map(|path| (floor, path));
            if self.route.is_none() {
                self.unavailable = 2.5;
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
        }
        let Some(next) = route.front() else {
            self.cancel();
            return Vec2::ZERO;
        };
        self.stalled = if speed < 0.04 { self.stalled + dt } else { 0.0 };
        if self.stalled > 0.55 {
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

struct Clearance<'a> {
    bounds: Aabb2,
    solids: Vec<Aabb2>,
    characters: &'a [CharacterBody],
}

impl<'a> Clearance<'a> {
    fn new(map: &CollisionMap, characters: &'a [CharacterBody]) -> Self {
        let cabin = Aabb2::from_bounds(
            LIFT_X - LIFT_WIDTH / 2.0,
            LIFT_BACK,
            LIFT_X + LIFT_WIDTH / 2.0,
            LIFT_DOOR,
        );
        Self {
            bounds: map.bounds.expand(-CLEARANCE),
            // Same-floor navigation keeps clear of the vertical routes, whose transitions
            // require the player's own stair or lift controls.
            solids: map
                .solids
                .iter()
                .copied()
                .chain([stairwell(), cabin])
                .map(|solid| solid.expand(CLEARANCE))
                .collect(),
            characters,
        }
    }

    fn connects(&self, from: Vec2, to: Vec2) -> bool {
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

fn plan(
    start: Vec2,
    target: Vec2,
    map: &CollisionMap,
    characters: &[CharacterBody],
) -> Option<VecDeque<Vec2>> {
    if !start.is_finite() || !target.is_finite() {
        return None;
    }
    let clear = Clearance::new(map, characters);
    if !clear.bounds.contains(target.x, target.y) {
        return None;
    }
    if clear.connects(start, target) {
        return Some(VecDeque::from([target]));
    }
    let min = Vec2::new(clear.bounds.min_x, clear.bounds.min_z);
    let max = Vec2::new(clear.bounds.max_x, clear.bounds.max_z);
    let width = ((max.x - min.x) / CELL).floor() as usize + 1;
    let depth = ((max.y - min.y) / CELL).floor() as usize + 1;
    let count = width.checked_mul(depth)?;
    if count > MAX_CELLS {
        return None;
    }
    let point = |id: usize| min + Vec2::new((id % width) as f32, (id / width) as f32) * CELL;
    let mut parent = vec![None; count];
    let mut queue = VecDeque::new();
    for (id, ancestor) in parent.iter_mut().enumerate() {
        let p = point(id);
        if start.distance_squared(p) <= CELL * CELL * 2.0 && clear.connects(start, p) {
            *ancestor = Some(id);
            queue.push_back(id);
        }
    }
    let mut nearest = None;
    let mut nearest_distance = (CELL * 1.5).powi(2);
    while let Some(id) = queue.pop_front() {
        let p = point(id);
        let distance = p.distance_squared(target);
        if distance <= CELL * CELL * 2.0 && clear.connects(p, target) {
            return Some(waypoints(start, id, Some(target), &parent, point, &clear));
        }
        if distance < nearest_distance {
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
    // A click beside a solid may target the edge of its footprint. Approach it only when
    // the reachable final point is within one cell and a half of the requested position.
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
        let route = plan(start, goal, &map, &bodies).unwrap();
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
        assert!(plan(start, Vec2::new(-3.0, 3.0), &map, &[]).is_none());
        assert_eq!(
            plan(start, Vec2::new(-8.0, 3.0), &map, &[]).unwrap(),
            VecDeque::from([Vec2::new(-8.0, 3.0)]),
        );
    }
}
