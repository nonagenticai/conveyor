//! Replay the game controller in Bevy without a renderer. The fixture maps isolate the
//! collision and floor handoff, while the browser demo checks the authored building.

use std::time::Duration;

use bevy_app::{App, FixedUpdate, Update};
use bevy_ecs::prelude::{Res, ResMut, Resource};
use bevy_math::{Vec2, Vec3};
use bevy_time::{Fixed, Time, TimePlugin, TimeUpdateStrategy, Virtual};
use serde_json::Value;
use walk_game::model::building::Building;
use walk_game::model::collision::{AVATAR_RADIUS, Aabb2, CollisionMap};
use walk_game::model::lift::{Lift, LiftPhase};
use walk_game::model::locomotion::{GroundMotion, GroundStep};
use walk_game::model::simulation::{
    MAX_FRAME_DELTA, PhysicalArrival, Press, PressOutcome, Presses, STEP,
};
use walk_game::model::traversal::{
    LIFT_DOOR, LIFT_X, STAIR_BOTTOM, STAIR_LEFT, STAIR_RIGHT, STAIR_TOP, STOREY_HEIGHT,
    StairFlight, StairLinks, floor_base,
};
use walk_stairs::{BUILDING_JSON, Mouth, rails};

const O1: u32 = 5;
const B1: u32 = 6;
const COLLISION_FACE: f32 = 11.15;
const STAIR_CENTRE: f32 = (STAIR_LEFT + STAIR_RIGHT) / 2.0;

#[derive(Debug, PartialEq)]
struct Tick {
    position: Vec3,
    floor: u32,
    stairs: Option<StairFlight>,
    lift: LiftPhase,
    doors: f32,
    arrival: Option<u32>,
    blocked: bool,
}

#[derive(Resource)]
struct Replay {
    position: Vec3,
    floor: u32,
    maps: [CollisionMap; 2],
    stair_links: StairLinks,
    ground: GroundMotion,
    stairs: Option<StairFlight>,
    lift: Lift,
    trace: Vec<Tick>,
    ticks: usize,
    held: Vec2,
}

impl Replay {
    fn new(position: Vec3, floor: u32) -> Self {
        Self {
            position,
            floor,
            maps: Default::default(),
            stair_links: Building::load().stairs,
            ground: GroundMotion::default(),
            stairs: None,
            lift: Lift::default(),
            trace: Vec::new(),
            ticks: 0,
            held: Vec2::ZERO,
        }
    }

    fn step(&mut self, input: Vec2, dt: f32, presses: &mut Presses, pending: &mut PhysicalArrival) {
        let mut arrival = None;
        let blocked = pending.target.is_some();
        if blocked {
            self.ground = GroundMotion::default();
            presses.0.clear();
        } else {
            self.ticks += 1;
            if self.lift.locks_movement() {
                self.ground = GroundMotion::default();
            } else {
                arrival = self.ground.step(
                    &mut self.position,
                    &mut self.stairs,
                    GroundStep {
                        colliders: &self.maps[(self.floor - O1) as usize],
                        characters: &[],
                        stairs: &self.stair_links,
                        floor: self.floor,
                        intent: input,
                        running: false,
                        lift_doors: self.lift.doors,
                        kata_doors: 0.0,
                        dt,
                    },
                );
            }
            if arrival.is_some() || self.stairs.is_some() || self.lift.locks_movement() {
                presses.0.clear();
            } else {
                while let Some(press) = presses.0.pop_front() {
                    let outcome =
                        press.apply(&mut self.lift, self.floor, self.position.x, self.position.z);
                    assert!(matches!(outcome, PressOutcome::Handled));
                }
            }
            if arrival.is_none() {
                let riding = self.lift.locks_movement();
                arrival = self
                    .lift
                    .tick(self.floor, self.position.x, self.position.z, dt);
                if let Some(target) = arrival {
                    self.position.y = floor_base(target);
                } else if riding {
                    self.position.y = floor_base(self.floor) + self.lift.car_offset;
                }
            }
            pending.target = arrival;
        }
        self.trace.push(Tick {
            position: self.position,
            floor: pending.target.unwrap_or(self.floor),
            stairs: self.stairs,
            lift: self.lift.phase,
            doors: self.lift.doors,
            arrival,
            blocked,
        });
    }
}

fn apply_arrival(mut replay: ResMut<Replay>, mut arrival: ResMut<PhysicalArrival>) {
    if let Some(target) = arrival.target.take() {
        replay.floor = target;
        replay.ground = GroundMotion::default();
    }
}

fn clock(replay: Replay) -> App {
    let mut virtual_time = Time::<Virtual>::default();
    virtual_time.set_max_delta(MAX_FRAME_DELTA);
    let mut app = App::new();
    app.add_plugins(TimePlugin)
        .insert_resource(Time::<Fixed>::from_duration(STEP))
        .insert_resource(virtual_time)
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::ZERO))
        .insert_resource(replay)
        .init_resource::<PhysicalArrival>()
        .init_resource::<Presses>()
        .add_systems(Update, apply_arrival);
    app
}

fn frame(app: &mut App, delta: Duration) {
    app.insert_resource(TimeUpdateStrategy::ManualDuration(delta));
    app.update();
}

fn journey(
    time: Res<Time<Fixed>>,
    mut replay: ResMut<Replay>,
    mut presses: ResMut<Presses>,
    mut arrival: ResMut<PhysicalArrival>,
) {
    let replay = &mut *replay;
    if arrival.target.is_some() {
        replay.step(Vec2::ZERO, time.delta_secs(), &mut presses, &mut arrival);
        return;
    }
    let tick = replay.ticks + 1;
    let input = match tick {
        1..=90 => Vec2::X,    // Ground movement ends at the obstructed rightward sweep.
        91..=170 => -Vec2::Y, // Enter the O1 flight.
        171..=265 => Vec2::Y, // Reverse before the lower landing.
        286..=750 if replay.floor == O1 => -Vec2::Y,
        751..=875 | 1053..=1108 => -Vec2::X, // Go around the outside of the lift car.
        896..=1032 => Vec2::Y,               // Walk along its side to the lobby.
        1220..=1280 => -Vec2::Y,             // Board through the open door.
        _ => Vec2::ZERO,
    };
    let press = match tick {
        1129 => Some(Press::UseLift),
        1300 => Some(Press::Floor(-1)),
        1301 => Some(Press::Interact),
        _ => None,
    };
    if let Some(press) = press {
        presses.0.push_back(press);
    }
    replay.step(input, time.delta_secs(), &mut presses, &mut arrival);
}

fn replay_at(fps: u32) -> Vec<Tick> {
    let mut replay = Replay::new(Vec3::new(10.2, floor_base(O1), STAIR_TOP + 0.6), O1);
    replay.maps[0].add(Aabb2::from_bounds(COLLISION_FACE, 7.6, 11.6, 8.5));
    let mut app = clock(replay);
    app.add_systems(FixedUpdate, journey);
    let delta = Duration::from_secs_f64(1.0 / f64::from(fps));
    for _ in 0..(fps * 25 + 2) {
        frame(&mut app, delta);
    }
    app.world_mut()
        .remove_resource::<Replay>()
        .unwrap()
        .trace
        .into_iter()
        .filter(|tick| !tick.blocked)
        .collect()
}

fn close_to(actual: f32, expected: f32) {
    assert!(
        (actual - expected).abs() < 0.00001,
        "{actual} != {expected}"
    );
}

fn check_walk_across_flight(stairs: &StairLinks, from: u32, to: u32, mouth_z: f32, direction: f32) {
    let colliders = CollisionMap::default();
    let mut ground = GroundMotion::default();
    let mut flight = None;
    let mut position = Vec3::new(STAIR_CENTRE, floor_base(from), mouth_z - direction * 0.2);
    for _ in 0..500 {
        let was_on_stairs = flight.is_some();
        let landing = ground.step(
            &mut position,
            &mut flight,
            GroundStep {
                colliders: &colliders,
                characters: &[],
                stairs,
                floor: from,
                intent: Vec2::Y * direction,
                running: false,
                lift_doors: 0.0,
                kata_doors: 0.0,
                dt: STEP.as_secs_f32(),
            },
        );
        if let Some(landing) = landing {
            assert!(was_on_stairs, "the route cannot skip the flight");
            assert_eq!(landing, to);
            assert_eq!(flight, None);
            close_to(position.y, floor_base(to));
            return;
        }
        let expected_y = if flight.is_some() {
            let rise = (position.z - STAIR_BOTTOM) / (STAIR_TOP - STAIR_BOTTOM);
            floor_base(from.max(to)) + rise * STOREY_HEIGHT
        } else {
            floor_base(from)
        };
        close_to(position.y, expected_y);
    }
    panic!("walking from level {from} did not reach level {to}");
}

// @verify=WALK-STAIR-ADAPTER.1
#[test]
fn game_stairs_follow_canonical_links_and_swept_landings() {
    let building = Building::load();
    let graph: Value = serde_json::from_str(BUILDING_JSON).unwrap();
    let level = |code: &str| {
        building
            .levels
            .iter()
            .find(|level| level.code == code)
            .unwrap_or_else(|| panic!("canonical floor {code} must exist in the game"))
            .index
    };
    assert_eq!(level("O1"), O1);
    assert_eq!(level("B1"), B1);

    let links = graph["links"].as_array().unwrap();
    let stairs: Vec<_> = links
        .iter()
        .filter(|link| link["kind"] == "stair")
        .collect();
    assert_eq!(stairs.len(), building.levels.len() - 1);
    for link in &stairs {
        let codes = link["floors"].as_array().unwrap();
        let [mut upper, mut lower] = [
            level(codes[0].as_str().unwrap()),
            level(codes[1].as_str().unwrap()),
        ];
        if upper > lower {
            std::mem::swap(&mut upper, &mut lower);
        }
        let flight = Some(StairFlight { upper });
        for (mouth, from, to, z, direction) in [
            (Mouth::Upper, upper, lower, STAIR_TOP, -1.0),
            (Mouth::Lower, lower, upper, STAIR_BOTTOM, 1.0),
        ] {
            assert_eq!(building.stairs.flight(from, mouth), flight);
            let before = z - direction * 0.1;
            let after = z + direction * 0.1;
            assert_eq!(
                building
                    .stairs
                    .entering(from, [STAIR_CENTRE, before], [STAIR_LEFT, after]),
                flight,
                "the swept mouth is reached before the step ends outside a rail",
            );
            assert_eq!(
                building.stairs.entering(
                    from,
                    [STAIR_LEFT - 1.0, before],
                    [STAIR_LEFT + AVATAR_RADIUS + 0.3, after]
                ),
                None,
                "entering the corridor after crossing the mouth does not board the stair",
            );
            check_walk_across_flight(&building.stairs, from, to, z, direction);
        }
    }

    let mid_z = (STAIR_TOP + STAIR_BOTTOM) / 2.0;
    for side in [STAIR_LEFT - 0.5, STAIR_RIGHT + 0.5] {
        assert_eq!(
            building
                .stairs
                .entering(O1, [side, mid_z], [STAIR_CENTRE, mid_z]),
            None,
            "enter only through a landing",
        );
    }
    assert_eq!(building.stairs.flight(level("S2"), Mouth::Lower), None);
    assert_eq!(building.stairs.flight(level("B3"), Mouth::Upper), None);

    let disconnected: Vec<_> = stairs
        .iter()
        .filter(|link| link["id"] != "stair-east-o1-b1")
        .map(|link| {
            (
                link["floors"][0].as_str().unwrap(),
                link["floors"][1].as_str().unwrap(),
            )
        })
        .collect();
    let without_b1_link = StairLinks::from_codes(&building.levels, &disconnected);
    assert_eq!(without_b1_link.flight(O1, Mouth::Upper), None);
    assert_eq!(
        without_b1_link.entering(
            O1,
            [STAIR_CENTRE, STAIR_TOP],
            [STAIR_CENTRE, STAIR_TOP - 0.1]
        ),
        None,
    );
    assert_eq!(without_b1_link.flight(B1, Mouth::Lower), None);
    assert_eq!(
        without_b1_link.entering(
            B1,
            [STAIR_CENTRE, STAIR_BOTTOM],
            [STAIR_CENTRE, STAIR_BOTTOM + 0.1]
        ),
        None,
    );
}

fn stalled_frame_keeps_the_fractional_tick() {
    let replay = Replay::new(Vec3::new(10.2, floor_base(O1), STAIR_TOP + 0.6), O1);
    let mut app = clock(replay);
    app.add_systems(FixedUpdate, journey);
    let tick = app.world().resource::<Time<Fixed>>().timestep();
    let sixty_hz_step = Duration::from_secs_f64(1.0 / 60.0);
    assert_eq!(tick, sixty_hz_step);
    let remainder = tick / 2;
    frame(&mut app, Duration::ZERO); // Bevy's first real-time update has no delta.
    frame(&mut app, remainder);
    assert!(app.world().resource::<Replay>().trace.is_empty());
    assert_eq!(app.world().resource::<Time<Fixed>>().overstep(), remainder);

    frame(&mut app, Duration::from_secs(2));
    assert_eq!(app.world().resource::<Replay>().trace.len(), 6);
    assert_eq!(app.world().resource::<Time<Fixed>>().overstep(), remainder);

    frame(&mut app, tick - remainder);
    assert_eq!(app.world().resource::<Replay>().trace.len(), 7);
    assert_eq!(
        app.world().resource::<Time<Fixed>>().overstep(),
        Duration::ZERO
    );
}

// @verify=BEVY-TICK.1
#[test]
fn sixty_hz_traversal_is_render_cadence_independent() {
    let reference = replay_at(60);
    assert!(reference[0].position.x > 10.2);
    close_to(reference[89].position.x, COLLISION_FACE - AVATAR_RADIUS);
    assert_eq!(reference[169].stairs, Some(StairFlight { upper: O1 }));
    assert!(reference[169].position.y < floor_base(O1));
    assert!(reference[190].position.y > reference[169].position.y);
    let reversal = &reference[264];
    assert!(reference[..=264].iter().all(|tick| tick.floor == O1));
    assert_eq!(reversal.stairs, None);
    close_to(reversal.position.y, floor_base(O1));

    let arrivals: Vec<_> = reference
        .iter()
        .filter_map(|tick| tick.arrival.map(|floor| (floor, tick.position.y)))
        .collect();
    assert_eq!(arrivals, [(B1, floor_base(B1)), (O1, floor_base(O1))]);
    for (phase, tick) in [
        (LiftPhase::Calling, 1129),
        (LiftPhase::Open, 1220),
        (LiftPhase::Closing, 1301),
    ] {
        assert_eq!(reference[tick - 1].lift, phase, "lift phase at tick {tick}");
    }
    assert!(reference.iter().any(|tick| tick.lift == LiftPhase::Riding));
    let end = 1490; // Include the doors opening again on O1.
    assert_eq!(reference[end - 1].lift, LiftPhase::Open);
    for fps in [30, 120] {
        let candidate = replay_at(fps);
        assert!(candidate.len() >= end);
        for (index, (expected, observed)) in reference[..end].iter().zip(&candidate).enumerate() {
            assert_eq!(
                observed,
                expected,
                "{fps} fps at simulation tick {}",
                index + 1
            );
        }
    }
    stalled_frame_keeps_the_fractional_tick();
}

fn live_controls(
    time: Res<Time<Fixed>>,
    mut replay: ResMut<Replay>,
    mut presses: ResMut<Presses>,
    mut arrival: ResMut<PhysicalArrival>,
) {
    let held = replay.held;
    replay.step(held, time.delta_secs(), &mut presses, &mut arrival);
}

fn wait_for_phase(app: &mut App, phase: LiftPhase) {
    for _ in 0..180 {
        if app.world().resource::<Replay>().lift.phase == phase {
            return;
        }
        frame(app, STEP);
    }
    assert_eq!(app.world().resource::<Replay>().lift.phase, phase);
}

fn hold(app: &mut App, direction: Vec2) {
    app.world_mut().resource_mut::<Replay>().held = direction;
}

fn press(app: &mut App, command: Press) {
    app.world_mut()
        .resource_mut::<Presses>()
        .0
        .push_back(command);
}

fn call_through_a_split_frame(replay: Replay, command: Press) -> App {
    let mut app = clock(replay);
    app.add_systems(FixedUpdate, live_controls);
    let half = STEP / 2;
    frame(&mut app, Duration::ZERO);

    press(&mut app, command);
    frame(&mut app, half);
    let waiting = app.world().resource::<Replay>();
    assert!(waiting.trace.is_empty());
    assert_eq!(waiting.lift.phase, LiftPhase::Closed);
    assert_eq!(app.world().resource::<Presses>().0.len(), 1);
    frame(&mut app, STEP * 3 - half);
    let called = app.world().resource::<Replay>();
    assert_eq!(called.trace.len(), 3);
    assert!(
        called
            .trace
            .iter()
            .all(|sample| sample.lift == LiftPhase::Calling)
    );
    assert!(app.world().resource::<Presses>().0.is_empty());
    assert_eq!(called.lift.target, B1 + 1);
    wait_for_phase(&mut app, LiftPhase::Open);
    app
}

// @verify=BEVY-TICK.2
#[test]
fn traversal_presses_survive_substeps_and_arrivals() {
    let beside_lift = Vec3::new(LIFT_X, floor_base(B1), LIFT_DOOR + 0.7);
    // Both the E key and the pointer marker must survive a zero-tick frame and call the car.
    drop(call_through_a_split_frame(
        Replay::new(beside_lift, B1),
        Press::Interact,
    ));

    let mut replay = Replay::new(beside_lift, B1);
    // Only the destination floor has this obstacle. The departing map leaves the car clear.
    let destination_face = LIFT_X + AVATAR_RADIUS + 0.03;
    replay.maps[0].add(Aabb2::from_bounds(
        destination_face,
        2.0,
        destination_face + 0.2,
        LIFT_DOOR,
    ));
    let mut app = call_through_a_split_frame(replay, Press::UseLift);

    hold(&mut app, -Vec2::Y);
    for _ in 0..10 {
        frame(&mut app, MAX_FRAME_DELTA);
    }
    hold(&mut app, Vec2::ZERO);
    assert!(app.world().resource::<Replay>().position.z < LIFT_DOOR - 0.40);
    press(&mut app, Press::Floor(-1));
    press(&mut app, Press::Interact);
    frame(&mut app, STEP * 3);
    let closing = app.world().resource::<Replay>();
    assert_eq!(closing.lift.target, O1); // A repeated choose would pass O1 and select O2.
    assert_eq!(closing.lift.phase, LiftPhase::Closing);
    assert!(app.world().resource::<Presses>().0.is_empty());

    hold(&mut app, Vec2::Y);
    wait_for_phase(&mut app, LiftPhase::Opening);
    let obstructed = app.world().resource::<Replay>();
    assert!((obstructed.position.z - LIFT_DOOR).abs() < 0.40);
    assert!(obstructed.lift.doors < 1.0);
    assert!(
        obstructed
            .trace
            .iter()
            .all(|sample| sample.arrival.is_none())
    );

    hold(&mut app, -Vec2::Y);
    for _ in 0..5 {
        frame(&mut app, MAX_FRAME_DELTA);
    }
    hold(&mut app, Vec2::ZERO);
    wait_for_phase(&mut app, LiftPhase::Open);
    press(&mut app, Press::UseLift);
    wait_for_phase(&mut app, LiftPhase::Riding);

    // An adjacent-floor ride lasts 1.58 s. Leave its arrival inside a six-tick frame.
    for _ in 0..15 {
        frame(&mut app, MAX_FRAME_DELTA);
    }
    assert_eq!(
        app.world().resource::<Replay>().lift.phase,
        LiftPhase::Riding
    );
    hold(&mut app, Vec2::X);
    frame(&mut app, MAX_FRAME_DELTA);
    let landed = app.world().resource::<Replay>();
    assert_eq!(landed.floor, O1);
    assert!(app.world().resource::<PhysicalArrival>().target.is_none());
    let after_arrival = &landed.trace[landed.trace.len() - 2..];
    assert_eq!(after_arrival[0].arrival, Some(O1));
    assert!(!after_arrival[0].blocked);
    assert_eq!(after_arrival[1].arrival, None);
    assert!(after_arrival[1].blocked);
    assert_eq!(after_arrival[1].position, after_arrival[0].position);
    assert_eq!(after_arrival[1].doors, after_arrival[0].doors);
    close_to(landed.position.x, LIFT_X);

    frame(&mut app, MAX_FRAME_DELTA);
    let moved = app.world().resource::<Replay>();
    close_to(moved.position.x, destination_face - AVATAR_RADIUS);
    assert_eq!(
        moved
            .trace
            .iter()
            .filter_map(|sample| sample.arrival)
            .collect::<Vec<_>>(),
        [O1]
    );
}

// WALK-STAIR-ADAPTER.1's game half: the shared rails band must pin the controller, matching
// the world consumer's clamp for the same on-flight lateral push.
#[test]
fn an_on_flight_lateral_push_stays_between_the_rails() {
    let rails = rails(AVATAR_RADIUS);
    let mid_z = (STAIR_TOP + STAIR_BOTTOM) / 2.0;
    // Start inside the flight beside the right-hand rail so the push must be clamped.
    let mut replay = Replay::new(Vec3::new(*rails.end() - 0.2, floor_base(O1), mid_z), O1);
    replay.stairs = Some(StairFlight { upper: O1 });
    assert!(replay.position.x < *rails.end());

    let mut app = clock(replay);
    app.add_systems(FixedUpdate, live_controls);
    frame(&mut app, Duration::ZERO);
    hold(&mut app, Vec2::X);
    for _ in 0..30 {
        frame(&mut app, STEP);
        let replay = app.world().resource::<Replay>();
        assert_eq!(
            replay.stairs,
            Some(StairFlight { upper: O1 }),
            "the lateral push must not leave the flight"
        );
        assert!(
            replay.position.x <= *rails.end(),
            "x {} exceeded the rail {}",
            replay.position.x,
            rails.end()
        );
    }
    let replay = app.world().resource::<Replay>();
    close_to(replay.position.x, *rails.end());
}
