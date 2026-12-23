//! FR retirement documentation consistency (2026-12-23 audit).
//!
//! @verify=PLANDEL.5.1 — the three stale FR references state FR is retired (realm `fr` removed,
//! no `fr` workloads or DNS) and the S14 cutover-gate needles remain intact.

use std::path::PathBuf;

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn read(relative: &str) -> String {
    let path = repo_root().join(relative);
    std::fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("read {}: {error}", path.display()))
}

/// @verify=PLANDEL.5.1
#[test]
fn fr_retirement_is_reflected_in_the_stale_docs() {
    let spec = read("docs/SPEC.md");
    let d16 = spec
        .lines()
        .find(|line| line.starts_with("| D16 |"))
        .expect("SPEC.md carries the D16 ingress-host row");
    assert!(
        d16.contains(
            "FR is retired (2026-12-23 audit: realm `fr` removed, no `fr` workloads or DNS)"
        ),
        "D16 states FR is retired per the 2026-12-23 audit: {d16}"
    );
    assert!(
        !d16.contains("remains the old app's host; the conveyor coexists"),
        "D16 no longer presents fr.nonagentic.ai as a live host: {d16}"
    );

    let live_state = read("docs/plans/02-source-map/40-live-state.md");
    assert!(
        live_state.contains("FR retired 2026-12-23"),
        "40-live-state.md labels its fr.nonagentic.ai reading historical and states FR retired"
    );
    assert!(
        live_state.contains("realm `fr` removed, no `fr` workloads or DNS"),
        "40-live-state.md records the audit facts (realm fr removed, no fr workloads/DNS)"
    );

    let s14 = read("docs/plans/slices/S14-cutover.md");
    let s14_flat = s14.split_whitespace().collect::<Vec<_>>().join(" ");
    assert!(
        s14_flat.contains("FR is retired (2026-12-23 audit"),
        "S14-cutover.md states FR is retired"
    );
    assert!(
        s14_flat.contains("Realm `fr` is removed and no `fr` workloads or DNS remain"),
        "S14-cutover.md records realm fr removed and no fr workloads/DNS"
    );
    assert!(
        s14.contains("FR and its old host are retired (2026-12-23 audit)"),
        "S14-cutover.md trap 2 states the old host is retired"
    );
    assert!(
        !s14.contains("The old host keeps the old app."),
        "S14-cutover.md no longer says the old host keeps the old app"
    );
    // The S14 cutover-gate needles must remain intact for check-s14-cutover-gate.py.
    for needle in [
        "There is no `docs/cutover/` tree",
        "recorded as unmet, never asserted",
        "never committed",
    ] {
        assert!(
            s14.contains(needle),
            "S14-cutover.md keeps the cutover-gate needle {needle:?}"
        );
    }
}
