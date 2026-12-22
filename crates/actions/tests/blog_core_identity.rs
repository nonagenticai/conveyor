//! `@verify=BID.6` — the real `blog.cores_compose` and `blog.check_merge_plan` actions repair the
//! live B-023 core identity failure (2026-12-20: every writer echoed the article slug as `slot`
//! and `A`/`B`/`C` as `framing`) from the planned framing seeds passed by the workflow.

use crate::blog_support;
use crate::support;

use conveyor_actions::{invoke, registry};
use conveyor_workflow::blog::{FramingSlot, JUDGE_RUBRIC, MergeGuardResult};
use serde_json::{Value, json};

fn planned_seeds() -> Vec<FramingSlot> {
    vec![
        FramingSlot {
            slot: "A".to_owned(),
            framing_id: "constraint-first".to_owned(),
            argument_from: "Argue from the governing constraint.".to_owned(),
        },
        FramingSlot {
            slot: "B".to_owned(),
            framing_id: "practitioner-lesson".to_owned(),
            argument_from: "Argue from a dated defect.".to_owned(),
        },
        FramingSlot {
            slot: "C".to_owned(),
            framing_id: "measured-mechanism".to_owned(),
            argument_from: "Argue from a mechanism and measurement.".to_owned(),
        },
    ]
}

/// Three collected writer outputs shaped like the live failure: the slug in `slot` and the slot
/// letter in `framing`, with a valid boundary/falsifier so only identity blocks the guard.
fn live_cores() -> Vec<Value> {
    let slug = "visual-management-visible-without-asking";
    ["A", "B", "C"]
        .iter()
        .map(|letter| {
            let boundary = "write-once storage";
            let falsifier = "a faster non-bottleneck raises throughput";
            let core = json!({
                "slot": slug,
                "framing": letter,
                "sections": [
                    {"id": "claim", "text": "The goal is throughput, not local efficiency."},
                    {"id": "transfer", "text": format!("Conveyor keeps the constraint, but {boundary} does not transfer.")},
                    {"id": "mechanism", "text": "A bounded queue sets the pace of the whole system."},
                    {"id": "frontier", "text": format!("The claim would be disproved if {falsifier}.")}
                ],
                "boundary": boundary,
                "falsifier": falsifier
            });
            json!({"output": serde_json::to_string(&core).expect("core serialises")})
        })
        .collect()
}

fn judgement_json() -> Value {
    let scores = json!({
        "falsifiable_claim": 8,
        "named_boundary": 7,
        "evidence_coverage": 6,
        "audience_fit": 5,
        "retrieval_headings": 4
    });
    let core_beats = ["claim", "transfer", "mechanism", "frontier"];
    let mut core_index = 0usize;
    let merge_plan: Vec<Value> = [
        "claim",
        "classical",
        "transfer",
        "mechanism",
        "evidence",
        "frontier",
        "action",
    ]
    .iter()
    .map(|beat| {
        if core_beats.contains(beat) {
            let slot = ["A", "B", "C"][core_index % 3];
            core_index += 1;
            json!({
                "beat": beat,
                "source": {"kind": "slot", "slot": slot}
            })
        } else {
            json!({
                "beat": beat,
                "source": {"kind": "slice", "document_id": format!("slice-{beat}")}
            })
        }
    })
    .collect();
    json!({
        "ranking": ["A", "B", "C"],
        "scores": {"A": scores.clone(), "B": scores.clone(), "C": scores},
        "disqualifications": [],
        "merge_plan": merge_plan,
        "reconciliation_notes": "one core per planned slot"
    })
}

async fn invoke_ok(
    pg: &support::Pg,
    seeded: &support::Seeded,
    action: &str,
    input: Value,
) -> Value {
    let outcome = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        blog_support::request(action, seeded.user_id, input),
    )
    .await
    .unwrap_or_else(|error| panic!("{action} refused: {} — {}", error.code, error.detail));
    assert!(
        (200..300).contains(&outcome.status),
        "{action} status {}: {}",
        outcome.status,
        outcome.body
    );
    outcome.body
}

/// @verify=BID.6
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn real_actions_repair_live_slug_letter_cores() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-bid-1", "alice", "Alice").await;
    let seeds = serde_json::to_value(planned_seeds()).expect("seeds serialise");
    let cores = live_cores();

    let composed = invoke_ok(
        &pg,
        &seeded,
        "blog.cores_compose",
        json!({
            "cores": cores.clone(),
            "plan": seeds.clone(),
            "rubric": JUDGE_RUBRIC
        }),
    )
    .await;
    let prompt = composed["output"]["prompt"]
        .as_str()
        .expect("the composed judge prompt");
    for heading in [
        "## Core A (constraint-first)",
        "## Core B (practitioner-lesson)",
        "## Core C (measured-mechanism)",
    ] {
        assert!(prompt.contains(heading), "missing {heading:?}: {prompt}");
    }
    assert!(
        !prompt.contains("visual-management-visible-without-asking"),
        "the article slug is gone from the Core headings: {prompt}"
    );

    let guarded = invoke_ok(
        &pg,
        &seeded,
        "blog.check_merge_plan",
        json!({
            "judgement": serde_json::to_string(&judgement_json()).expect("judgement serialises"),
            "cores": cores.clone(),
            "plan": seeds.clone()
        }),
    )
    .await;
    let result: MergeGuardResult =
        serde_json::from_value(guarded["output"].clone()).expect("the merge guard result");
    assert!(result.ok, "the repaired cores pass: {result:?}");
    assert_eq!(result.verdict, conveyor_workflow::blog::MergeVerdict::Pass);
    for slot in ["A", "B", "C"] {
        assert!(
            result.qualifying_slots.iter().any(|name| name == slot),
            "slot {slot} qualifies: {result:?}"
        );
    }

    // A core count different from the planned seed count still refuses typed.
    let mismatch = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        blog_support::request(
            "blog.cores_compose",
            seeded.user_id,
            json!({
                "cores": cores[..1],
                "plan": seeds.clone(),
                "rubric": JUDGE_RUBRIC
            }),
        ),
    )
    .await
    .expect_err("a count mismatch refuses");
    assert_eq!(mismatch.status, 422, "{mismatch:?}");
    assert_eq!(mismatch.code, "action-invalid-input", "{mismatch:?}");
    assert!(
        mismatch
            .errors
            .iter()
            .any(|error| error.code == "core_plan_mismatch"),
        "the refusal names core_plan_mismatch: {:?}",
        mismatch.errors
    );

    // A core naming another planned slot still refuses typed.
    let mut conflict = cores.clone();
    conflict[0] = json!({
        "output": serde_json::to_string(&json!({
            "slot": "B",
            "framing": "practitioner-lesson",
            "sections": []
        }))
        .expect("core serialises")
    });
    let refused = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        blog_support::request(
            "blog.check_merge_plan",
            seeded.user_id,
            json!({
                "judgement": serde_json::to_string(&judgement_json()).expect("judgement serialises"),
                "cores": conflict,
                "plan": seeds
            }),
        ),
    )
    .await
    .expect_err("a conflicting identity refuses");
    assert_eq!(refused.status, 422, "{refused:?}");
    assert!(
        refused
            .errors
            .iter()
            .any(|error| error.code == "core_identity_conflict"),
        "the refusal names core_identity_conflict: {:?}",
        refused.errors
    );
}
