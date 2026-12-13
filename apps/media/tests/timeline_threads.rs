//! @verify=THR.P1.1 — the segment encoder's ffmpeg thread counts follow the job's CPU quota.
//!
//! The rule is pure: one thread per 500m of quota, clamped to the code's floor and ceiling. The
//! same rule is asserted at a low cap and a high cap; the argument pair the encoder emits is
//! asserted through the public `thread_args` builder, so a regression in how the flags are
//! spelled fails here and not only in a live render.

use conveyor_media::timeline::segment::{thread_args, threads_for_cpu_millis};

fn strings(values: &[&str]) -> Vec<String> {
    values.iter().map(|value| (*value).to_owned()).collect()
}

#[test]
fn threads_follow_the_cpu_cap() {
    // A 500m job — the dispatcher default the mf1 OOM was measured at — gets one encoder thread
    // and one filter thread: within the scenario's "at most 2 each".
    let low = threads_for_cpu_millis(500);
    assert_eq!(low, 1, "a 500m cap runs one thread per pool");
    assert!(low <= 2, "the scenario bounds a 500m job at 2 threads each");
    assert_eq!(
        thread_args(500),
        strings(&["-threads", "1", "-filter_complex_threads", "1"])
    );

    // A larger cap derives proportionally more: four cores of quota → four threads, and the two
    // pools stay in step.
    let mid = threads_for_cpu_millis(2000);
    assert_eq!(mid, 4, "a 2000m cap derives four threads");
    assert!(mid > low, "a larger cap derives proportionally more");
    assert_eq!(
        thread_args(2000),
        strings(&["-threads", "4", "-filter_complex_threads", "4"])
    );

    // The floor: a cap below one thread still gets one (ffmpeg cannot run a pool of zero), and
    // the pure function's zero — no declared quota — is that same floor.
    assert_eq!(threads_for_cpu_millis(0), 1);
    assert_eq!(threads_for_cpu_millis(250), 1);

    // The ceiling: even a 12-core host's quota cannot ask for more than the code's maximum, so
    // the frame pool stays bounded.
    assert_eq!(threads_for_cpu_millis(12_000), 8);
    assert_eq!(threads_for_cpu_millis(u32::MAX), 8);

    // Between the bounds the count never falls as the cap rises.
    let counts: Vec<u32> = (0..=16_000)
        .step_by(500)
        .map(threads_for_cpu_millis)
        .collect();
    assert!(
        counts.windows(2).all(|pair| pair[0] <= pair[1]),
        "thread counts must be monotonic in the cap: {counts:?}"
    );
}
