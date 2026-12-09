//! R02 unit tests for the typed figure plan (`conveyor_blog::figure`).

use conveyor_blog::figure::{BEATS, FigurePlan, KINDS, lookup, parse};
use serde_json::{Value, json};

fn entry(id: &str, kind: &str, beat: &str, source: &str, render: &str, alt: &str) -> Value {
    json!({
        "id": id,
        "kind": kind,
        "beat": beat,
        "source": source,
        "render": render,
        "alt": alt,
    })
}

fn plan(figures: Vec<Value>) -> Value {
    json!({ "figures": figures })
}

fn checked_error(plan_json: Value, beats: &[&str]) -> &'static str {
    let plan: FigurePlan = parse(&plan_json).expect("the plan document parses");
    plan.check(beats)
        .expect_err("the plan must be refused")
        .code()
}

#[test]
fn kinds_are_the_seven_spec_kinds() {
    assert_eq!(
        KINDS,
        [
            "mermaid",
            "bpmn",
            "chart",
            "screenshot",
            "image",
            "model",
            "found"
        ]
    );
    assert_eq!(BEATS.len(), 7);
}

#[test]
fn minimal_valid_plan_is_accepted() {
    let json = plan(vec![entry(
        "fig-1",
        "mermaid",
        "mechanism",
        "figures/fig-1.mmd",
        "figures/fig-1.svg",
        "The token flow through the two hops.",
    )]);
    let parsed = parse(&json).expect("a minimal plan parses");
    assert_eq!(parsed.figures.len(), 1);
    assert_eq!(parsed.figures[0].id, "fig-1");
    assert!(parsed.check(&BEATS).is_ok());
}

#[test]
fn unknown_kind_is_refused() {
    let json = plan(vec![entry(
        "fig-1",
        "architecture",
        "mechanism",
        "figures/fig-1.src",
        "figures/fig-1.svg",
        "An unknown kind.",
    )]);
    assert_eq!(checked_error(json, &BEATS), "figure_kind_unknown");
}

#[test]
fn duplicate_id_is_refused() {
    let json = plan(vec![
        entry(
            "fig-1",
            "chart",
            "evidence",
            "figures/fig-1.csv",
            "figures/fig-1.svg",
            "First.",
        ),
        entry(
            "fig-1",
            "chart",
            "frontier",
            "figures/fig-1.csv",
            "figures/fig-1.svg",
            "Second.",
        ),
    ]);
    assert_eq!(checked_error(json, &BEATS), "figure_id_duplicate");
}

#[test]
fn unknown_or_unassigned_beat_is_refused() {
    // A beat outside the seven.
    let outside = plan(vec![entry(
        "fig-1",
        "image",
        "appendix",
        "figures/fig-1.png",
        "figures/fig-1.png",
        "An unassigned figure.",
    )]);
    assert_eq!(checked_error(outside, &BEATS), "figure_beat_unknown");

    // A beat in the seven that the article does not assign.
    let unassigned = plan(vec![entry(
        "fig-1",
        "image",
        "action",
        "figures/fig-1.png",
        "figures/fig-1.png",
        "An unassigned figure.",
    )]);
    assert_eq!(
        checked_error(unassigned, &["mechanism"]),
        "figure_beat_unknown"
    );
}

#[test]
fn missing_source_is_refused() {
    let json = plan(vec![entry(
        "fig-1",
        "bpmn",
        "transfer",
        "",
        "figures/fig-1.svg",
        "The hand-off.",
    )]);
    assert_eq!(checked_error(json, &BEATS), "figure_source_missing");
}

#[test]
fn missing_render_is_refused() {
    let json = plan(vec![entry(
        "fig-1",
        "screenshot",
        "claim",
        "figures/fig-1.png",
        "",
        "The service's own screen.",
    )]);
    assert_eq!(checked_error(json, &BEATS), "figure_render_missing");
}

#[test]
fn missing_alt_is_refused() {
    let json = plan(vec![entry(
        "fig-1",
        "model",
        "classical",
        "figures/fig-1.model",
        "figures/fig-1.png",
        "",
    )]);
    assert_eq!(checked_error(json, &BEATS), "figure_alt_missing");
}

#[test]
fn whitespace_only_paths_count_as_missing() {
    for index in 0..3 {
        let mut fields = vec![
            "fig-1".to_string(),
            "model".to_string(),
            "classical".to_string(),
            "figures/fig-1.model".to_string(),
            "figures/fig-1.png".to_string(),
            "A model render.".to_string(),
        ];
        fields[index + 3] = "   ".to_string();
        let json = plan(vec![entry(
            &fields[0], &fields[1], &fields[2], &fields[3], &fields[4], &fields[5],
        )]);
        let expected = match index {
            0 => "figure_source_missing",
            1 => "figure_render_missing",
            _ => "figure_alt_missing",
        };
        assert_eq!(checked_error(json, &BEATS), expected);
    }
}

#[test]
fn empty_plan_is_refused() {
    let parsed = parse(&plan(Vec::new())).expect("an empty plan document parses");
    assert_eq!(
        parsed
            .check(&BEATS)
            .expect_err("an empty plan is refused")
            .code(),
        "figure_plan_empty"
    );
}

#[test]
fn unknown_fields_are_refused() {
    let json = json!({ "figures": [], "caption": "extra" });
    let error = parse(&json).expect_err("an unknown plan field is refused");
    assert_eq!(error.code(), "figure_plan_invalid");
}

#[test]
fn lookup_finds_a_hit_and_misses() {
    let json = plan(vec![entry(
        "fig-1",
        "found",
        "evidence",
        "figures/fig-1.jpg",
        "figures/fig-1.jpg",
        "Found media.",
    )]);
    let parsed = parse(&json).expect("the plan parses");
    let hit = lookup(&parsed, "fig-1").expect("the id is present");
    assert_eq!(hit.beat, "evidence");
    assert!(lookup(&parsed, "fig-missing").is_none());
}
