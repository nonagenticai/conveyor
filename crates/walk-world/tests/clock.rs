#[path = "common/mod.rs"]
mod common;

use std::time::Duration;

use serde_json::json;
use walk_world::{FrameView, Input, Outcome, Problem, TIMESTEP, WalkWorld, wasm};

fn move_right() -> Input {
    Input::Move { x: 1.0, z: 0.0 }
}

fn moving_world() -> WalkWorld {
    let mut world = WalkWorld::new(common::config(1, 0));
    world.advance(Duration::ZERO);
    world.push_input(move_right());
    world
}

fn avatar_position(view: &FrameView) -> [f32; 3] {
    view.nodes
        .iter()
        .find(|node| node.kind == "avatar")
        .expect("frame contains the avatar")
        .transform
}

// @verify=WALK-CLOCK.1
#[test]
fn fixed_ticks_follow_elapsed_time() {
    let first_half = TIMESTEP / 2;
    let second_half = TIMESTEP - first_half;
    let mut slow = moving_world();
    let mut normal = moving_world();
    let mut fast = moving_world();
    let start = normal.view();

    for pair in 1..=6 {
        for offset in 1..=2 {
            let tick = (pair - 1) * 2 + offset;
            fast.advance(first_half);
            assert_eq!(fast.view(), normal.view(), "before tick {tick}");
            fast.advance(second_half);
            normal.advance(TIMESTEP);
            assert_eq!(fast.view(), normal.view(), "at tick {tick}");
        }
        slow.advance(TIMESTEP * 2);
        assert_eq!(slow.view(), normal.view(), "at tick {}", pair * 2);
    }
    assert!(avatar_position(&normal.view())[0] > avatar_position(&start)[0]);

    let mut stalled = moving_world();
    let mut reference = moving_world();
    stalled.advance(TIMESTEP * 10 + first_half);
    for _ in 0..4 {
        reference.advance(TIMESTEP);
    }
    assert_eq!(stalled.view(), reference.view(), "catch-up caps at four");

    stalled.advance(Duration::ZERO);
    assert_eq!(stalled.view(), reference.view(), "no whole-tick backlog");
    stalled.advance(second_half - Duration::from_nanos(1));
    assert_eq!(stalled.view(), reference.view(), "one nanosecond short");

    stalled.advance(Duration::from_nanos(1));
    reference.advance(TIMESTEP);
    assert_eq!(
        stalled.view(),
        reference.view(),
        "stall's fraction survived"
    );
}

// @verify=WALK-CLOCK.2
#[test]
fn pending_input_survives_projection_frames() {
    let mut world = WalkWorld::new(common::config(1, 0));
    world.set_manifest(common::manifest());
    world.advance(TIMESTEP);

    let subject = common::record("a");
    world.push_input(Input::Submit {
        action: "cards.move".into(),
        input: json!({"id": "a", "list_id": "b"}),
        if_match: Some(1),
        approval_id: None,
        subject: Some(subject.clone()),
    });
    world.push_snapshot(&common::snapshot(1, &["a"]));
    world.advance(Duration::ZERO);
    assert!(common::has_record(&world, "a"));
    assert!(world.drain_calls().is_empty());

    let quarter = TIMESTEP / 4;
    for _ in 0..3 {
        world.advance(quarter);
        world.advance(Duration::ZERO);
        assert!(world.drain_calls().is_empty());
        assert_eq!(world.context(subject.clone()).pending, None);
    }

    world.advance(TIMESTEP - quarter * 3);
    let calls = world.drain_calls();
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0].action, "cards.move");
    assert_eq!(world.context(subject.clone()).pending, Some(calls[0].id));

    let problem = Problem::new(403, "approval_required", "Forbidden", "no approval");
    world.resolve(calls[0].id, Outcome::Refused(problem.clone()));
    world.advance(Duration::ZERO);
    let context = world.context(subject.clone());
    assert_eq!(context.pending, None);
    assert_eq!(context.problem, Some(problem));

    world.advance(TIMESTEP * 3);
    assert!(
        world.drain_calls().is_empty(),
        "later ticks never replay it"
    );
    assert_eq!(world.context(subject).pending, None);
}

// @verify=WALK-CLOCK.3
#[test]
fn wasm_milliseconds_preserve_the_fixed_clock() {
    let config = common::config(1, 0);
    let config_json = serde_json::to_string(&config).expect("config JSON");
    let mut native = WalkWorld::new(config);
    let mut edge = wasm::new_json(1, &config_json).expect("WASM world");
    native.push_input(move_right());
    let input_json = serde_json::to_string(&move_right()).expect("input JSON");
    wasm::push_input_json(&mut edge, &input_json).expect("WASM input");

    let first_half = TIMESTEP / 2;
    let second_half = TIMESTEP - first_half;
    for (milliseconds, native_elapsed) in [
        (8.333333, first_half),
        (-250.0, Duration::ZERO),
        (f64::NAN, Duration::ZERO),
        (f64::NEG_INFINITY, Duration::ZERO),
        (8.333334, second_half),
        (175.000003, TIMESTEP * 10 + first_half),
        (8.333334, second_half),
        (8.333333, first_half),
        (f64::INFINITY, TIMESTEP * 4),
        (f64::MAX, TIMESTEP * 4),
        (8.333334, second_half),
    ] {
        wasm::advance_json(&mut edge, milliseconds);
        native.advance(native_elapsed);
        assert_eq!(
            wasm::view_json(&edge),
            serde_json::to_string(&native.view()).expect("native view JSON"),
            "view after {milliseconds} ms"
        );
    }
}
