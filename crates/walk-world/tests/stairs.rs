//! The canonical stair flight (ECS §6): continuous height, stop and reverse, and one floor change
//! only at the opposite landing. Every assertion goes through the public API.
//!
//! @verify=WALK-STAIR.1 walks_stops_reverses_and_crosses
//! @verify=WALK-STAIR.2 landings_are_adjacent_and_cadence_independent

mod common;

use std::time::Duration;

use walk_world::{Input, TIMESTEP, WalkWorld};

/// The first view node of `kind`.
fn node_xz(world: &WalkWorld, kind: &str) -> (f32, f32) {
    let view = world.view();
    let node = view
        .nodes
        .iter()
        .find(|node| node.kind == kind)
        .unwrap_or_else(|| panic!("no {kind} node on the active floor"));
    (node.transform[0], node.transform[2])
}

/// The horizontal direction from the avatar to the first view node of `kind`.
fn aim(world: &WalkWorld, kind: &str) -> (f32, f32) {
    let (ax, az) = node_xz(world, "avatar");
    let (nx, nz) = node_xz(world, kind);
    (nx - ax, nz - az)
}

/// The avatar's height in the current frame view; `Position.y` is quantized there.
fn avatar_y(world: &WalkWorld) -> f32 {
    world
        .view()
        .nodes
        .iter()
        .find(|node| node.kind == "avatar")
        .expect("the view always carries the avatar")
        .transform[1]
}

/// The horizontal distance from the avatar to the first stair node.
fn stair_distance(world: &WalkWorld) -> f32 {
    let (ax, az) = node_xz(world, "avatar");
    let (sx, sz) = node_xz(world, "stair");
    ((sx - ax).powi(2) + (sz - az).powi(2)).sqrt()
}

/// The canonical flight axis, from the avatar's starting position through the first stair node.
fn flight_axis(world: &WalkWorld) -> (f32, f32) {
    let (dx, dz) = aim(world, "stair");
    let length = (dx * dx + dz * dz).sqrt();
    (dx / length, dz / length)
}

#[test]
fn walks_stops_reverses_and_crosses() {
    let mut world = WalkWorld::new(common::building_config(0));
    world.advance(Duration::ZERO);
    let start = world.loaded_floor();
    assert!(
        world.view().nodes.iter().any(|node| node.kind == "stair"),
        "the lobby has a stair node"
    );
    let (dx, dz) = aim(&world, "stair");

    // Walk toward the landing and partway along the flight.
    let mut ticks = 0;
    while avatar_y(&world) == 0.0 && ticks < 400 {
        world.push_input(Input::Move { x: dx, z: dz });
        world.advance(TIMESTEP);
        ticks += 1;
    }
    let mid = avatar_y(&world);
    assert!(
        mid != 0.0 && mid.abs() < walk_world::system::vertical::STOREY_HEIGHT,
        "the height follows the flight, got {mid}"
    );
    assert_eq!(
        world.loaded_floor(),
        start,
        "the flight has not reached the far landing"
    );

    // Stop: the height holds and the active floor is untouched.
    world.push_input(Input::Stop);
    world.advance(TIMESTEP);
    let stopped = avatar_y(&world);
    assert_eq!(stopped, mid, "height is stable while stopped");
    world.advance(TIMESTEP);
    assert_eq!(
        avatar_y(&world),
        stopped,
        "height stays stable without input"
    );
    assert_eq!(
        world.loaded_floor(),
        start,
        "standing on a flight changes nothing"
    );

    // Reverse: retreat returns to the departure landing and leaves the floor alone.
    let mut ticks = 0;
    while avatar_y(&world) != 0.0 && ticks < 400 {
        world.push_input(Input::Move { x: -dx, z: -dz });
        world.advance(TIMESTEP);
        ticks += 1;
    }
    assert_eq!(avatar_y(&world), 0.0, "retreat returns to the landing");
    assert_eq!(
        world.loaded_floor(),
        start,
        "a retreat never switches the floor"
    );

    // Cross: only the opposite landing changes the floor, exactly once.
    let mut changes = 0;
    let mut previous = world.loaded_floor();
    let mut ticks = 0;
    while changes == 0 && ticks < 800 {
        world.push_input(Input::Move { x: dx, z: dz });
        world.advance(TIMESTEP);
        ticks += 1;
        let now = world.loaded_floor();
        if now != previous {
            changes += 1;
            previous = now;
        }
    }
    let to = world.loaded_floor();
    assert_eq!(changes, 1, "one complete traversal changes the floor once");
    assert_eq!(
        to.0.abs_diff(start.0),
        1,
        "the landing is on the adjacent floor"
    );
    assert_eq!(avatar_y(&world), 0.0, "the landed floor's plane is level");
    assert_eq!(world.view().floor, to, "the landed scene is the active one");
}

#[test]
fn landings_are_adjacent_and_cadence_independent() {
    // The same tick-indexed input at 30 and 60 fps: one 30 fps frame advances two fixed ticks.
    let two_ticks = Duration::from_nanos(TIMESTEP.as_nanos() as u64 * 2);
    let mut fast = WalkWorld::new(common::building_config(0));
    let mut slow = WalkWorld::new(common::building_config(0));
    fast.advance(Duration::ZERO);
    slow.advance(Duration::ZERO);
    let start = fast.loaded_floor();
    assert_eq!(slow.loaded_floor(), start);
    let (dx, dz) = aim(&fast, "stair");

    let mut frames = 0;
    while slow.loaded_floor() == start && frames < 800 {
        slow.push_input(Input::Move { x: dx, z: dz });
        slow.advance(two_ticks);
        for _ in 0..2 {
            fast.push_input(Input::Move { x: dx, z: dz });
            fast.advance(TIMESTEP);
        }
        frames += 1;
    }

    let to = slow.loaded_floor();
    assert_ne!(to, start, "the flight lands on the next floor");
    assert_eq!(
        to.0.abs_diff(start.0),
        1,
        "the crossing selects the configured adjacent floor"
    );
    assert_eq!(
        fast.loaded_floor(),
        to,
        "30 fps and 60 fps land on the same floor"
    );
    assert_eq!(slow.view().floor, to, "the landed scene is active");
    assert_eq!(
        fast.view(),
        slow.view(),
        "30 fps and 60 fps agree on the whole landed frame"
    );

    // A side approach never starts a flight, even inside the reach radius.
    let mut side = WalkWorld::new(common::building_config(0));
    side.advance(Duration::ZERO);
    let (ax, az) = flight_axis(&side);
    let mut ticks = 0;
    while stair_distance(&side) > 0.9 && ticks < 400 {
        side.push_input(Input::Move { x: ax, z: az });
        side.advance(TIMESTEP);
        ticks += 1;
    }
    // Sixty degrees off the axis: inward enough to enter the radius, too oblique to be served.
    let (ox, oz) = (ax * 0.5 - az * 0.866_025_4, ax * 0.866_025_4 + az * 0.5);
    for _ in 0..12 {
        side.push_input(Input::Move { x: ox, z: oz });
        side.advance(TIMESTEP);
    }
    assert_eq!(
        side.loaded_floor(),
        start,
        "a side swipe never changes the floor"
    );
    assert_eq!(avatar_y(&side), 0.0, "a side swipe never starts a flight");

    // Coming back from past the node is the unserved end: the landing is behind the node only.
    for _ in 0..12 {
        side.push_input(Input::Move { x: -ax, z: -az });
        side.advance(TIMESTEP);
    }
    assert_eq!(
        side.loaded_floor(),
        start,
        "an approach from the far end never changes the floor"
    );
    assert_eq!(avatar_y(&side), 0.0, "the far end starts no flight");
}
