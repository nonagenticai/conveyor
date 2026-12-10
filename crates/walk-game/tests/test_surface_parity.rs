// @verify=G1970.P4.2 — the floor keeps time and its people move (#2147).
//!
//! The simulation runs on fixed ticks: the wall clock accumulates across them, and an NPC's
//! work cycle shifts between idle and working pace at the clock boundaries the model names.
//! Asserted deterministically — no renderer, no pixels. G1970.P4.1 (the selection highlight and
//! the hover tooltip) joins this file when its card lands.

use std::time::Duration;

use walk_game::model::simulation::{Pace, STEP, WallClock, WorkCycle};

#[test]
fn the_wall_clock_advances_across_fixed_ticks() {
    let mut clock = WallClock::default();
    assert_eq!(clock.elapsed(), Duration::ZERO);
    assert_eq!(clock.seconds(), 0);

    for _ in 0..600 {
        clock.tick();
    }
    // 600 steps at 60 Hz: ten seconds of floor time, to the nanosecond.
    assert_eq!(clock.elapsed(), STEP * 600);
    assert_eq!(clock.seconds(), 10);
}

#[test]
fn an_npc_shifts_between_idle_and_working_pace() {
    let mut clock = WallClock::default();
    let mut cycle = WorkCycle::new();
    assert_eq!(cycle.pace(), Pace::Working);

    // The first boundary is WORK_FOR: step 1200 carries the clock to 20.0000004 s, and the
    // cycle flips there. The second boundary is that flip's elapsed time plus IDLE_FOR — step
    // 1500 — and the floor is working again. Both indices are computed from STEP, so the test
    // cannot drift from the model's own arithmetic.
    let first = WorkCycle::WORK_FOR.as_nanos().div_ceil(STEP.as_nanos()) as usize;
    let after_first = STEP.as_nanos() * first as u128;
    let second = (after_first + WorkCycle::IDLE_FOR.as_nanos()).div_ceil(STEP.as_nanos()) as usize;

    let mut shifts: Vec<(usize, Pace)> = Vec::new();
    for index in 1..=(second + 30) {
        clock.tick();
        if cycle.tick(&clock) {
            shifts.push((index, cycle.pace()));
        }
    }
    assert_eq!(shifts, vec![(first, Pace::Idle), (second, Pace::Working)]);
    assert_eq!(first, 1200);
    assert_eq!(second, 1500);

    // The clock the cycle flipped against is the floor's own: twenty seconds of wall time have
    // passed by the first flip, to the second.
    assert!(clock.seconds() >= 20);
}

/// @verify=G1970.P4.1 — the floor renders what the simulation writes (#2147): the selection
/// highlight the `Selection` state writes marks exactly one station of the selected room, and
/// a hovered device or colleague names itself in the keyed overlay. The wasm render layer
/// (`building::scene`) applies these decisions unchanged — the gold tile under the floor root,
/// the `world.tooltip` line beside the cursor — so the native suite drives the decisions
/// themselves: deterministic, no renderer, no pixels.
#[test]
fn the_selection_marks_one_station_and_a_hovered_target_names_itself() {
    use walk_game::model::picking::{HoverTarget, Spot, highlighted_spot, tooltip_text};

    // The floor's spots, as the render layer lists them: two rooms, one carrying two stations.
    let spots = vec![
        Spot {
            room: "op1".to_owned(),
            x: -4.0,
            z: 2.0,
        },
        Spot {
            room: "op9".to_owned(),
            x: 3.0,
            z: -2.0,
        },
        Spot {
            room: "op9".to_owned(),
            x: 1.0,
            z: 0.0,
        },
    ];

    // Given the player selects a device or a colleague's room: the marked station is the
    // selected room's — the most north-westerly of its spots when a room carries several, so
    // the marked station is the same one whichever order the floor lists its spots in.
    let forward = highlighted_spot(Some("op9"), &spots).map(|index| &spots[index]);
    let reversed: Vec<Spot> = spots.iter().rev().cloned().collect();
    let backward = highlighted_spot(Some("op9"), &reversed).map(|index| &reversed[index]);
    assert_eq!(
        forward, backward,
        "the marked station does not flicker with the listing order"
    );
    assert_eq!(
        forward,
        Some(&spots[2]),
        "the marked station is the room's most north-westerly spot"
    );

    // When the scene renders the next frame, the selected entity carries the highlight the
    // Selection state writes: a mark exactly when the state names a room, and none otherwise.
    assert_eq!(
        highlighted_spot(None, &spots),
        None,
        "an empty selection marks nothing"
    );
    assert_eq!(
        highlighted_spot(Some("op4"), &spots),
        None,
        "a room with no station on the floor marks nothing"
    );

    // And hovering shows a name tooltip: the hovered target's own name — never its room,
    // never its role — and the pointer naming nothing leaves the overlay empty.
    assert_eq!(
        tooltip_text(Some(&HoverTarget::Device("op9".to_owned()))),
        "op9",
        "a hovered device is named by its station's label"
    );
    assert_eq!(
        tooltip_text(Some(&HoverTarget::Colleague("Lily Banks".to_owned()))),
        "Lily Banks",
        "a hovered colleague is named by their own name"
    );
    assert_eq!(
        tooltip_text(None),
        "",
        "the hovered target leaves the overlay empty"
    );
}
