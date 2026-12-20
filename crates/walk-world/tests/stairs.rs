//! Public acceptance for continuous stairs and fixed-tick floor activation.

#[path = "common/mod.rs"]
mod common;

use std::time::Duration;

use walk_world::{
    FrameView, Input, LevelId, RoomConfig, TIMESTEP, WalkWorld, WallConfig, WorldConfig,
};

const STAIR_LEFT: f32 = 8.9;
const STAIR_RIGHT: f32 = 12.1;
const SHAFT_X: f32 = (STAIR_LEFT + STAIR_RIGHT) / 2.0;
const LOWER_MOUTH: f32 = 1.65;
const UPPER_MOUTH: f32 = 7.25;
const STOREY_HEIGHT: f32 = 3.6;
const MAX_TICKS: usize = 450;
const HEIGHT_TOLERANCE: f32 = 0.002;

fn at(room: &str, x: f32, z: f32) -> WorldConfig {
    let mut config = common::building_config(0);
    let start = config
        .building
        .rooms
        .iter_mut()
        .find(|entry| entry.id == room)
        .expect("staging room exists in the building");
    start.x = x;
    start.z = z;
    config.rooms = vec![RoomConfig {
        id: start.id.clone(),
        label: start.label.clone(),
    }];
    config
}

fn new_world(config: WorldConfig) -> WalkWorld {
    let mut world = WalkWorld::new(config);
    world.advance(Duration::ZERO);
    world
}

fn avatar(frame: &FrameView) -> [f32; 3] {
    frame
        .nodes
        .iter()
        .find(|node| node.kind == "avatar")
        .expect("the frame contains the avatar")
        .transform
}

fn move_avatar(world: &mut WalkWorld, x: f32, z: f32) {
    world.push_input(Input::Move { x, z });
}

fn assert_floor(world: &WalkWorld, expected: LevelId) {
    assert_eq!(world.loaded_floor(), expected);
    assert_eq!(world.save().floor, expected);
    assert_eq!(world.view().floor, expected);
}

fn assert_close(actual: f32, expected: f32, tolerance: f32) {
    assert!(
        (actual - expected).abs() <= tolerance,
        "expected {expected} ± {tolerance}, got {actual}"
    );
}

fn assert_support(view: &FrameView, lower: LevelId) {
    let [_, y, z] = avatar(view);
    let floors_above_lower = i16::from(view.floor.0) - i16::from(lower.0);
    let actual_height = f32::from(floors_above_lower) * STOREY_HEIGHT + y;
    let progress = ((z - LOWER_MOUTH) / (UPPER_MOUTH - LOWER_MOUTH)).clamp(0.0, 1.0);
    assert_close(actual_height, progress * STOREY_HEIGHT, HEIGHT_TOLERANCE);
}

fn walk_until(
    world: &mut WalkWorld,
    lower: LevelId,
    direction: f32,
    reached: impl Fn(&FrameView) -> bool,
) -> FrameView {
    move_avatar(world, 0.0, direction);
    let mut previous = avatar(&world.view());
    for _ in 0..MAX_TICKS {
        world.advance(TIMESTEP);
        let frame = world.view();
        let current = avatar(&frame);
        assert!(
            (current[0] - previous[0]).hypot(current[2] - previous[2]) <= 0.051,
            "a 60 Hz walk step jumped from {previous:?} to {current:?}"
        );
        assert_support(&frame, lower);
        if reached(&frame) {
            return frame;
        }
        previous = current;
    }
    panic!("the avatar never reached its stair waypoint");
}

fn pause_and_retreat(world: &mut WalkWorld, lower: LevelId, departure: LevelId) {
    let descending = departure != lower;
    let direction = if descending { -1.0 } else { 1.0 };
    let mid_flight = walk_until(world, lower, direction, |frame| {
        assert_eq!(
            frame.floor, departure,
            "entry cannot change the active floor"
        );
        let z = avatar(frame)[2];
        if descending { z <= 5.9 } else { z >= 3.0 }
    });
    let stopped_at = avatar(&mid_flight);
    assert!(stopped_at[1].abs() > 0.5);

    world.push_input(Input::Stop);
    for _ in 0..4 {
        world.advance(TIMESTEP);
        assert_eq!(avatar(&world.view()), stopped_at);
        assert_floor(world, departure);
    }

    walk_until(world, lower, -direction, |frame| {
        assert_eq!(frame.floor, departure, "reversing cannot change floors");
        let z = avatar(frame)[2];
        if descending {
            z >= UPPER_MOUTH + 0.1
        } else {
            z <= LOWER_MOUTH - 0.1
        }
    });
    assert_eq!(avatar(&world.view())[1], 0.0, "back on the departure slab");
}

fn cross(world: &mut WalkWorld, lower: LevelId, from: LevelId, to: LevelId) {
    assert_floor(world, from);
    let direction = if to == lower { -1.0 } else { 1.0 };
    let landed = walk_until(world, lower, direction, |frame| frame.floor != from);
    assert_eq!(landed.floor, to);
    let [_, y, z] = avatar(&landed);
    assert_eq!(y, 0.0, "height is relative to the newly active slab");
    let mouth = if to == lower {
        LOWER_MOUTH
    } else {
        UPPER_MOUTH
    };
    assert!((z - mouth) * direction >= 0.0);
    assert_close(z, mouth, 0.051);
    world.advance(TIMESTEP * 3);
    assert_floor(world, to);
}

fn lift_arrival_clears_the_flight(mut world: WalkWorld, lower: LevelId, destination: LevelId) {
    let mid_flight = walk_until(&mut world, lower, -1.0, |frame| avatar(frame)[2] <= 5.9);
    assert!(avatar(&mid_flight)[1] < -0.5);
    world.push_input(Input::Stop);
    world.push_input(Input::UseLift { to: destination });
    for _ in 0..MAX_TICKS {
        world.advance(TIMESTEP);
        if world.loaded_floor() == destination {
            break;
        }
    }
    assert_floor(&world, destination);
    let lift_landing = avatar(&world.view());
    assert_eq!(lift_landing[1], 0.0);
    world.advance(TIMESTEP * 4);
    assert_floor(&world, destination);
    assert_eq!(
        avatar(&world.view()),
        lift_landing,
        "a prior stair flight cannot overwrite the lift arrival"
    );
}

// @verify=WALK-STAIR.1
#[test]
fn walks_stops_reverses_and_crosses() {
    let config = at("operations", SHAFT_X, UPPER_MOUTH + 0.3);
    let o1 = config.building.level_index("O1").unwrap();
    let b1 = config.building.level_index("B1").unwrap();
    let o2 = config.building.level_index("O2").unwrap();
    let mut world = new_world(config);

    pause_and_retreat(&mut world, b1, o1);
    cross(&mut world, b1, o1, b1);
    pause_and_retreat(&mut world, b1, b1);
    cross(&mut world, b1, b1, o1);
    lift_arrival_clears_the_flight(world, b1, o2);
}

fn compare_crossing(
    at_60: &mut WalkWorld,
    at_30: &mut WalkWorld,
    destination: LevelId,
    direction: f32,
) -> bool {
    move_avatar(at_60, 0.0, direction);
    move_avatar(at_30, 0.0, direction);
    for _ in 0..MAX_TICKS / 2 {
        at_60.advance(TIMESTEP);
        let landed_on_first_tick = at_60.loaded_floor() == destination;
        if landed_on_first_tick {
            assert_floor(at_60, destination);
        }
        at_60.advance(TIMESTEP);
        at_30.advance(TIMESTEP * 2);
        assert_eq!(at_30.view(), at_60.view());
        if at_30.loaded_floor() == destination {
            assert_floor(at_30, destination);
            return landed_on_first_tick;
        }
    }
    panic!("neither cadence reached its destination");
}

fn assert_no_flight(config: WorldConfig, floor: &str, x: f32, z: f32) {
    let expected = config.building.level_index(floor).unwrap();
    let mut world = new_world(config);
    move_avatar(&mut world, x, z);
    for _ in 0..40 {
        world.advance(TIMESTEP * 4);
        assert_floor(&world, expected);
        assert_eq!(avatar(&world.view())[1], 0.0);
    }
}

// @verify=WALK-STAIR.2
#[test]
fn landings_are_adjacent_and_cadence_independent() {
    // At 3 m/s this start lands on tick 113, the first tick of a 30 fps frame.
    let mut config = at("operations", SHAFT_X, UPPER_MOUTH + 0.02);
    let o1 = config.building.level_index("O1").unwrap();
    let b1 = config.building.level_index("B1").unwrap();
    assert_eq!(o1.0.abs_diff(b1.0), 1);

    // Stage a destination-only wall just past the landing. The scene must install this
    // collider before the second tick of the same frame can move into it.
    let wall_z = 1.255;
    let room = config
        .building
        .rooms
        .iter_mut()
        .find(|room| room.id == "b1-runtime")
        .unwrap();
    room.x = SHAFT_X + 0.6;
    room.z = wall_z + 1.45;
    config.rooms.push(RoomConfig {
        id: room.id.clone(),
        label: room.label.clone(),
    });
    config.walls.push(WallConfig {
        route: "/landing-guard".into(),
        room: room.id.clone(),
        label: "B1 landing guard".into(),
        view: String::new(),
    });

    let mut at_60 = new_world(config.clone());
    let mut at_30 = new_world(config);
    assert!(
        compare_crossing(&mut at_60, &mut at_30, b1, -1.0),
        "the landing must leave one more tick in the same 30 fps frame"
    );
    let landed = at_30.view();
    assert!(
        landed
            .nodes
            .iter()
            .any(|node| node.kind == "wall" && node.label == "B1 landing guard"),
        "the landing activated the destination wall"
    );
    assert_close(avatar(&landed)[2], wall_z + 0.08 + 0.30, 0.002);
    compare_crossing(&mut at_60, &mut at_30, o1, 1.0);

    let building = walk_world::BuildingGraph::embedded();
    for link in building.stairs() {
        let (lower, upper) = link.levels(&building).unwrap();
        let mut config = at("operations", SHAFT_X, UPPER_MOUTH + 0.02);
        config
            .building
            .rooms
            .iter_mut()
            .find(|room| room.id == "operations")
            .unwrap()
            .floor = building.level(upper).unwrap().id.clone();
        let mut at_60 = new_world(config.clone());
        let mut at_30 = new_world(config);
        compare_crossing(&mut at_60, &mut at_30, lower, -1.0);
        compare_crossing(&mut at_60, &mut at_30, upper, 1.0);
    }

    let side = at(
        "operations",
        STAIR_LEFT - 0.5,
        (LOWER_MOUTH + UPPER_MOUTH) / 2.0,
    );
    assert_no_flight(side, "O1", 1.0, 0.0);
    assert_no_flight(
        at("s2-strategy", SHAFT_X, LOWER_MOUTH - 0.2),
        "S2",
        0.0,
        1.0,
    );
    assert_no_flight(
        at("b3-runtime", SHAFT_X, UPPER_MOUTH + 0.2),
        "B3",
        0.0,
        -1.0,
    );

    let mut disconnected = at("operations", SHAFT_X, UPPER_MOUTH + 0.2);
    disconnected
        .building
        .links
        .retain(|link| link.id != "stair-east-o1-b1");
    assert_no_flight(disconnected, "O1", 0.0, -1.0);
}

// WALK-STAIR-ADAPTER.1's canonical half: the shared rails band pins an on-flight lateral
// push here and in the game suite's twin assertion. The binding tag lives on the game test.
#[test]
fn an_on_flight_lateral_push_stays_between_the_rails() {
    let config = at("operations", SHAFT_X, UPPER_MOUTH + 0.3);
    let b1 = config.building.level_index("B1").unwrap();
    let mut world = new_world(config);

    // Enter through the upper mouth and stop while the flight is active.
    let mid_flight = walk_until(&mut world, b1, -1.0, |frame| avatar(frame)[2] <= 5.9);
    assert!(avatar(&mid_flight)[1] < -0.5);

    // The scene gives the avatar a 0.3 half-extent, so the rails are 9.2..=11.8.
    let rails = walk_stairs::rails(0.3);
    let start_x = avatar(&mid_flight)[0];
    assert!(start_x < *rails.end(), "the push needs room to be clamped");

    move_avatar(&mut world, 1.0, 0.0);
    let mut x = start_x;
    for _ in 0..MAX_TICKS {
        world.advance(TIMESTEP);
        x = avatar(&world.view())[0];
        assert!(
            rails.contains(&x),
            "a lateral push left the rails: {x} is outside {rails:?}"
        );
        if (x - *rails.end()).abs() <= 0.0001 {
            break;
        }
    }
    assert!(
        (x - *rails.end()).abs() <= 0.0001,
        "the clamp must pin the avatar to the rail, got {x} in {rails:?}"
    );
    for _ in 0..20 {
        world.advance(TIMESTEP);
        let held = avatar(&world.view())[0];
        assert!(rails.contains(&held));
        assert!(
            (held - x).abs() <= 0.001,
            "a held lateral push moved the pinned avatar from {x} to {held}"
        );
    }
}
