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
