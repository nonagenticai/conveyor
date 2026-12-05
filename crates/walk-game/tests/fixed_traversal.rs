//! Replay the game controller in Bevy without a renderer. The fixture maps isolate the
//! collision and floor handoff, while the browser demo checks the authored building.

use std::time::Duration;

use bevy_app::{App, FixedUpdate, Update};
use bevy_ecs::prelude::{Res, ResMut, Resource};
use bevy_math::{Vec2, Vec3};
use bevy_time::{Fixed, Time, TimePlugin, TimeUpdateStrategy, Virtual};
use walk_game::model::collision::{AVATAR_RADIUS, Aabb2, CollisionMap};
use walk_game::model::lift::{Lift, LiftPhase};
use walk_game::model::locomotion::{GroundMotion, GroundStep};
use walk_game::model::simulation::{
    MAX_FRAME_DELTA, PhysicalArrival, Press, PressOutcome, Presses, STEP,
};
use walk_game::model::traversal::{LIFT_DOOR, LIFT_X, STAIR_TOP, StairFlight, floor_base};

const O1: u32 = 5;
const B1: u32 = 6;
const COLLISION_FACE: f32 = 11.15;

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
                        floor: self.floor,
                        intent: input,
                        running: false,
                        lift_doors: self.lift.doors,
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
