//! B-023 review batch targeting/fixing, no-progress refusal and the run-5-shaped multi-beat
//! convergence path.

use crate::{blog_support, support};

use conveyor_actions::{ActionError, InvokeOutcome, invoke, registry};
use conveyor_blog::{
    ArticleSections, ClaimMapInput, ClaimState, FixerRequest, SentenceMapping,
    beat_for_check_finding, beat_for_check_finding_with_sections,
};
use conveyor_workflow::blog_review::{ReviewConvergeIn, review_converge};
use serde_json::{Value, json};
use std::collections::BTreeMap;

async fn call(
    pg: &support::Pg,
    seeded: &support::Seeded,
    action: &str,
    input: Value,
) -> Result<InvokeOutcome, ActionError> {
    invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        blog_support::request(action, seeded.user_id, input),
    )
    .await
}

async fn ok(pg: &support::Pg, seeded: &support::Seeded, action: &str, input: Value) -> Value {
    let outcome = call(pg, seeded, action, input)
        .await
        .unwrap_or_else(|error| panic!("{action} refused: {} — {}", error.code, error.detail));
    assert!(
        (200..300).contains(&outcome.status),
        "{action} returned {}: {}",
        outcome.status,
        outcome.body
    );
    outcome.body["output"].clone()
}

async fn store_slice(pg: &support::Pg, seeded: &support::Seeded, beat: &str) -> String {
    let body = format!(
        "[meta]\nslug = \"batch-review\"\ntitle = \"slice {beat}\"\n\n[[source]]\nid = \"imai-gemba-kaizen\"\n\n[[source.claim]]\ntext = \"slice {beat} claim\"\nkind = \"secondary\"\nsections = \"§ slice {beat}\"\nurl = \"https://www.lean.org/lexicon-terms/visual-management/\"\n"
    );
    let created = ok(
        pg,
        seeded,
        "documents.compose",
        json!({"title": format!("slice {beat}"), "body": body}),
    )
    .await;
    created["id"]
        .as_str()
        .expect("the slice document id")
        .to_owned()
}

fn batch_sections() -> ArticleSections {
    let mut beats = BTreeMap::new();
    beats.insert(
        "claim".to_owned(),
        "Conveyor makes work visible.".to_owned(),
    );
    beats.insert(
        "classical".to_owned(),
        "The classical assertion is uncited.".to_owned(),
    );
    for beat in ["transfer", "mechanism", "evidence", "frontier", "action"] {
        beats.insert(
            beat.to_owned(),
            format!("The {beat} assertion is unsupported."),
        );
    }
    ArticleSections {
        order: [
            "claim",
            "classical",
            "transfer",
            "mechanism",
            "evidence",
            "frontier",
            "action",
        ]
        .into_iter()
        .map(str::to_owned)
        .collect(),
        beats,
    }
}

fn check_report(slug: &str) -> Value {
    json!({
        "slug": slug,
        "ok": false,
        "findings": [{
            "rule": "sources.external_uncited",
            "level": "error",
            "slug": slug,
            "message": "blog/batch-review.html: section 'classical' makes an external assertion without a citation to a dossier source claim: The classical assertion is uncited."
        }],
        "evidence": {
            "words": 10,
            "sections": [],
            "first_40_words": "first",
            "beats_present": [],
            "claim": "a claim",
            "generated": false
        }
    })
}

/// @verify=B023ORCH.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn review_target_returns_all_failing_beats_and_review_fix_applies_batch() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-b023-batch-target", "alice", "Alice").await;
    let sections = batch_sections();
    let mut beat_slices = BTreeMap::new();
    for beat in [
        "classical",
        "transfer",
        "mechanism",
        "evidence",
        "frontier",
        "action",
    ] {
        beat_slices.insert(beat.to_owned(), store_slice(&pg, &seeded, beat).await);
    }
    let failing: Vec<Value> = ["transfer", "mechanism", "evidence", "frontier", "action"]
        .iter()
        .map(|beat| {
            json!({
                "sentence": format!("The {beat} assertion is unsupported."),
                "reason": "no dated artefact supports this claim"
            })
        })
        .collect();
    let target = ok(
        &pg,
        &seeded,
        "blog.review_target",
        json!({
            "verdict": {
                "row": "transfer",
                "verdict": "pass",
                "quote": "The transfer assertion is unsupported.",
                "reason": "pass"
            },
            "convergence": {"ok": false, "failing": failing, "resolved": 1},
            "check": check_report("batch-review"),
            "sections": sections.clone(),
            "beat_slices": beat_slices,
            "dossier_toml": "[meta]\nslug = \"batch-review\"\ntitle = \"whole dossier\"\n"
        }),
    )
    .await;
    assert_eq!(target["beat"], json!("transfer"), "{target}");
    assert_eq!(target["source"], json!("convergence"), "{target}");
    let targets = target["targets"]
        .as_array()
        .expect("targets carries the per-beat list");
    let beats: Vec<&str> = targets
        .iter()
        .map(|item| item["beat"].as_str().expect("target beat"))
        .collect();
    assert_eq!(
        beats,
        vec![
            "transfer",
            "mechanism",
            "evidence",
            "frontier",
            "action",
            "classical"
        ],
        "every failing convergence and check beat is targeted deterministically: {target}"
    );
    for item in targets {
        let beat = item["beat"].as_str().expect("beat");
        assert!(
            item["beat_text"]
                .as_str()
                .is_some_and(|text| text.contains(beat) || beat == "classical"),
            "the target carries the current beat text: {item}"
        );
        assert!(
            item["dossier_slice"]
                .as_str()
                .is_some_and(|slice| slice.contains(&format!("slice {beat}"))),
            "the target carries its minimal slice: {item}"
        );
        assert_eq!(
            item["failures"].as_array().map(Vec::len),
            Some(1),
            "each target records its failure: {item}"
        );
        assert!(
            item["failures_text"]
                .as_str()
                .is_some_and(|text| !text.is_empty()),
            "the fixer prompt list is populated: {item}"
        );
    }
    assert_eq!(
        targets.last().map(|item| item["source"].clone()),
        Some(json!("check_finding")),
        "the classical check finding is a fixer target too: {target}"
    );

    let requests: Vec<Value> = targets
        .iter()
        .map(|item| {
            let beat = item["beat"].as_str().expect("beat");
            let fixer = FixerRequest {
                failing_beat: beat.to_owned(),
                replacement: format!("Fixed {beat} beat."),
                slice_claim_ids: vec!["c000000000001".to_owned()],
            };
            json!({"output": serde_json::to_string(&fixer).expect("fixer json")})
        })
        .collect();
    let fixed = ok(
        &pg,
        &seeded,
        "blog.review_fix",
        json!({"sections": sections.clone(), "requests": requests}),
    )
    .await;
    assert_eq!(
        fixed["changed_beats"],
        json!([
            "classical",
            "transfer",
            "mechanism",
            "evidence",
            "frontier",
            "action"
        ]),
        "the batch applies every per-beat patch: {fixed}"
    );
    assert_eq!(fixed["unchanged_beats"], json!([]));
    assert_eq!(fixed["requested_beats"].as_array().map(Vec::len), Some(6));
    assert_eq!(fixed["progressed"], json!(true));
    for beat in [
        "classical",
        "transfer",
        "mechanism",
        "evidence",
        "frontier",
        "action",
    ] {
        assert_eq!(
            fixed["sections"]["beats"][beat],
            json!(format!("Fixed {beat} beat.")),
            "beat {beat} carries its replacement"
        );
    }
}

/// @verify=B023ORCH.3
/// @verify=B023RL.3
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn review_fix_no_progress_refuses_and_partial_batch_reports_unchanged_beat() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-b023-batch-noprogress", "alice", "Alice").await;
    let sections = batch_sections();

    let unchanged = |beat: &str| {
        let replacement = sections.beats.get(beat).cloned().expect("beat exists");
        let fixer = FixerRequest {
            failing_beat: beat.to_owned(),
            replacement,
            slice_claim_ids: Vec::new(),
        };
        json!({"output": serde_json::to_string(&fixer).expect("fixer json")})
    };
    let refused = call(
        &pg,
        &seeded,
        "blog.review_fix",
        json!({
            "sections": sections.clone(),
            "requests": [unchanged("classical"), unchanged("transfer")]
        }),
    )
    .await
    .expect_err("an unchanged batch is refused");
    assert_eq!(refused.status, 422, "{refused:?}");
    assert_eq!(refused.code, "review_fix_no_progress", "{refused:?}");
    assert!(
        refused.detail.contains("classical, transfer")
            && refused.detail.contains("unchanged replacement text")
            && refused.detail.contains("byte-identical"),
        "the refusal names the unchanged beats and the no-progress cause: {}",
        refused.detail
    );

    let changed = FixerRequest {
        failing_beat: "transfer".to_owned(),
        replacement: "The transfer beat is repaired.".to_owned(),
        slice_claim_ids: Vec::new(),
    };
    let partial = ok(
        &pg,
        &seeded,
        "blog.review_fix",
        json!({
            "sections": sections.clone(),
            "requests": [
                unchanged("classical"),
                {"output": serde_json::to_string(&changed).expect("fixer json")}
            ]
        }),
    )
    .await;
    assert_eq!(partial["changed_beats"], json!(["transfer"]));
    assert_eq!(partial["unchanged_beats"], json!(["classical"]));
    assert_eq!(partial["requested_beats"], json!(["classical", "transfer"]));
    assert_eq!(
        partial["progressed"],
        json!(false),
        "a partial batch reports no progress for the unchanged requested beat: {partial}"
    );
    assert_eq!(
        partial["sections"]["beats"]["classical"],
        sections.beats["classical"]
    );
    assert_eq!(
        partial["sections"]["beats"]["transfer"],
        json!("The transfer beat is repaired.")
    );
}

// ── run-5-shaped multi-beat fixture ─────────────────────────────────────────────────────────

const RUN5_DOSSIER: &str = r#"
[meta]
slug = "visual-management-visible-without-asking"
title = "A design document dated 2026-12-02 proposes that Conveyor makes the state of AI work visible on boards without asking anyone; no measurement yet shows visibility shortens feedback or reduces rework."
series = "origins"
rqs = ["RQ-8:context"]

[[source]]
id = "imai-gemba-kaizen"
kind = "secondary"
url = "https://web.archive.org/web/20261124070813/https://www.lean.org/lexicon-terms/visual-management/"
document_id = "4ace3da9-4fbd-5526-bdc8-86a41ba4c4e9"

[[source.claim]]
text = "Visual management is a Lean Enterprise Institute lexicon term."
kind = "secondary"
sections = "https://web.archive.org/web/20261124070813/https://www.lean.org/lexicon-terms/visual-management/"
url = "https://web.archive.org/web/20261124070813/https://www.lean.org/lexicon-terms/visual-management/"
stable_id = "ca99e61315442"

[[source.claim]]
text = "The placement in plain view of all tools, parts, production activities, and indicators of production system performance, so the status of the system can be understood at a glance by everyone involved."
kind = "secondary"
sections = "https://web.archive.org/web/20261124070813/https://www.lean.org/lexicon-terms/visual-management/"
url = "https://web.archive.org/web/20261124070813/https://www.lean.org/lexicon-terms/visual-management/"
stable_id = "c280435d2d990"

[[conveyor_claim]]
text = "Presence is a computed read projected from live run and lease state, never a stored heartbeat; there is no presence table and no heartbeat of its own."
stable_id = "cf9cf4efe8a9c"

[[conveyor_claim]]
text = "The stream adds one tenant-wide topic presence:<tenant> published on every run transition in the same transaction that appends the run's own event, replacing the walk's explicit presence gate."
stable_id = "caa78f39a3308"

[[artefact]]
claim = "cf9cf4efe8a9c"
kind = "repo_path"
ref = "docs/design/GEMBA-WALK-PRESENCE.md"
date = "2026-12-24"
note = "capture_status=design; capture_date=2026-12-02"

[[artefact]]
claim = "caa78f39a3308"
kind = "repo_path"
ref = "docs/design/GEMBA-WALK-PRESENCE.md"
date = "2026-12-24"
note = "capture_status=design; capture_date=2026-12-02"
"#;

const RUN5_CITE: &str = "{{cite:imai-gemba-kaizen, https://web.archive.org/web/20261124070813/https://www.lean.org/lexicon-terms/visual-management/}}";

const RUN5_BEATS: [&str; 6] = [
    "classical",
    "transfer",
    "mechanism",
    "evidence",
    "frontier",
    "action",
];

/// 16 external/classical assertions (no citation) spread across the six beats.
const RUN5_EXTERNAL: [(&str, &str); 16] = [
    (
        "classical",
        "Visual management is a Lean Enterprise Institute lexicon term.",
    ),
    (
        "classical",
        "Lean manufacturing places tools in plain view for production activities.",
    ),
    (
        "classical",
        "The gemba walk takes a leader to the place where work happens.",
    ),
    (
        "classical",
        "Kaizen cycles use visible indicators of production system performance.",
    ),
    (
        "transfer",
        "Standardized work in lean manufacturing makes status understood at a glance.",
    ),
    (
        "transfer",
        "A gemba walk observes conditions firsthand in the classical tradition.",
    ),
    (
        "transfer",
        "Factory boards in manufacturing show production activities to everyone involved.",
    ),
    (
        "mechanism",
        "Lean practice treats visual management as a placement in plain view.",
    ),
    (
        "mechanism",
        "The andon cord in manufacturing signals a production system condition.",
    ),
    (
        "mechanism",
        "Kaizen and standardized work pair visible status with daily improvement.",
    ),
    (
        "evidence",
        "Manufacturing studies link gemba walks with indicators at a glance.",
    ),
    (
        "evidence",
        "The lean literature describes visual management with tools and parts.",
    ),
    (
        "frontier",
        "A classical gemba walk records what the board shows at a glance.",
    ),
    (
        "frontier",
        "Lean manufacturing practice expects visible production activities.",
    ),
    (
        "action",
        "Teams in lean manufacturing start with a gemba walk and visual management.",
    ),
    (
        "action",
        "Kaizen cycles use factory boards and standardized work for daily review.",
    ),
];

/// 8 present-tense design-only claims (unbuilt_as_built against the design-only dossier) with
/// `{{claim:<stable-id>}}` markers in the run-5 shape.
const RUN5_DESIGN: [(&str, &str, &str); 8] = [
    (
        "transfer",
        "Presence is a computed read projected from live run and lease state, never a stored heartbeat.",
        "cf9cf4efe8a9c",
    ),
    (
        "transfer",
        "The stream adds one tenant-wide topic on every run transition.",
        "caa78f39a3308",
    ),
    (
        "mechanism",
        "The board reflects run state without a separate heartbeat mechanism.",
        "cf9cf4efe8a9c",
    ),
    (
        "mechanism",
        "The mechanism operates within the existing event stream.",
        "caa78f39a3308",
    ),
    (
        "evidence",
        "The constraints are sound as architecture.",
        "cf9cf4efe8a9c",
    ),
    (
        "evidence",
        "This approach eliminates a separate heartbeat store.",
        "cf9cf4efe8a9c",
    ),
    (
        "frontier",
        "Presence publication is tied to the transaction boundary of each run transition.",
        "caa78f39a3308",
    ),
    (
        "action",
        "The board shows current state without a polling cycle.",
        "caa78f39a3308",
    ),
];

const RUN5_UNSUPPORTED: (&str, &str) = (
    "evidence",
    "The service sends weekly email summaries to team owners.",
);

fn run5_sections() -> ArticleSections {
    let mut beats: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for beat in RUN5_BEATS {
        beats.insert(beat.to_owned(), Vec::new());
    }
    for (beat, text) in RUN5_EXTERNAL {
        beats
            .get_mut(beat)
            .expect("beat exists")
            .push(text.to_owned());
    }
    for (beat, text, claim_id) in RUN5_DESIGN {
        beats
            .get_mut(beat)
            .expect("beat exists")
            .push(format!("{text} {{{{claim:{claim_id}}}}}"));
    }
    beats
        .get_mut(RUN5_UNSUPPORTED.0)
        .expect("beat exists")
        .push(RUN5_UNSUPPORTED.1.to_owned());
    ArticleSections {
        order: RUN5_BEATS.iter().map(|beat| (*beat).to_owned()).collect(),
        beats: beats
            .into_iter()
            .map(|(beat, sentences)| (beat, sentences.join(" ")))
            .collect(),
    }
}

fn sections_body(sections: &ArticleSections) -> String {
    sections
        .order
        .iter()
        .filter_map(|beat| sections.beats.get(beat))
        .map(String::as_str)
        .collect::<Vec<_>>()
        .join("\n\n")
}

fn run5_claim_map(sections: &ArticleSections) -> conveyor_blog::ClaimMapResult {
    conveyor_blog::claim_map(&ClaimMapInput {
        slug: "visual-management-visible-without-asking".to_owned(),
        body: sections_body(sections),
        dossier_toml: RUN5_DOSSIER.to_owned(),
        sections: Some(sections.clone()),
    })
    .expect("the run-5 dossier parses")
}

fn run5_fixed_sections() -> ArticleSections {
    let mut beats: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for beat in RUN5_BEATS {
        beats.insert(beat.to_owned(), Vec::new());
    }
    for (beat, text) in RUN5_EXTERNAL {
        beats
            .get_mut(beat)
            .expect("beat exists")
            .push(format!("{text} {RUN5_CITE}"));
    }
    for (beat, _text, claim_id) in RUN5_DESIGN {
        let attributed = match claim_id {
            "cf9cf4efe8a9c" => {
                "A design document dated 2026-12-02 proposes that presence is a computed read projected from live run and lease state."
            }
            _ => {
                "A design document dated 2026-12-02 proposes that the stream adds one tenant-wide topic on every run transition."
            }
        };
        beats
            .get_mut(beat)
            .expect("beat exists")
            .push(format!("{attributed} {{{{claim:{claim_id}}}}}"));
    }
    // The unsupported claim is removed rather than kept unsupported.
    ArticleSections {
        order: RUN5_BEATS.iter().map(|beat| (*beat).to_owned()).collect(),
        beats: beats
            .into_iter()
            .map(|(beat, sentences)| (beat, sentences.join(" ")))
            .collect(),
    }
}

/// @verify=B023RUN5.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn run5_shape_multi_beat_review_converges() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-b023-run5", "alice", "Alice").await;
    let initial = run5_sections();
    assert_eq!(initial.beats.len(), 6);
    let map = run5_claim_map(&initial);
    let uncited = map
        .sentences
        .iter()
        .filter(|sentence| {
            sentence
                .reason
                .as_deref()
                .is_some_and(|reason| reason.starts_with("uncited_external"))
        })
        .count();
    let unbuilt = map
        .sentences
        .iter()
        .filter(|sentence| {
            sentence
                .reason
                .as_deref()
                .is_some_and(|reason| reason.starts_with("unbuilt_as_built"))
        })
        .count();
    let unsupported: Vec<&SentenceMapping> = map
        .sentences
        .iter()
        .filter(|sentence| {
            sentence.state == ClaimState::Unresolved && sentence.text.contains("weekly email")
        })
        .collect();
    assert_eq!(
        uncited, 16,
        "16 run-5 external assertions are uncited: {:?}",
        map.sentences
    );
    assert_eq!(
        unbuilt, 8,
        "8 run-5 design claims are unbuilt_as_built: {:?}",
        map.sentences
    );
    assert_eq!(
        unsupported.len(),
        1,
        "1 run-5 claim is unsupported: {:?}",
        map.sentences
    );
    assert_eq!(
        map.sentences.len(),
        25,
        "the fixture reproduces the 25-sentence run-5 failure shape"
    );

    // The review round's convergence fails all 25 sentences and targets every beat.
    let failing: Vec<Value> = map
        .sentences
        .iter()
        .map(|sentence| {
            json!({
                "sentence": sentence.text,
                "reason": sentence.reason.clone().unwrap_or_else(|| "no dated artefact supports this claim".to_owned())
            })
        })
        .collect();
    let mut beat_slices = BTreeMap::new();
    for beat in RUN5_BEATS {
        beat_slices.insert(beat.to_owned(), store_slice(&pg, &seeded, beat).await);
    }
    let target = ok(
        &pg,
        &seeded,
        "blog.review_target",
        json!({
            "verdict": {
                "row": "evidence",
                "verdict": "pass",
                "quote": "The evidence is design material.",
                "reason": "pass"
            },
            "convergence": {"ok": false, "failing": failing, "resolved": 0},
            "check": {"slug": "visual-management-visible-without-asking", "ok": false, "findings": [], "evidence": {"words": 100, "sections": [], "first_40_words": "first", "beats_present": [], "claim": "a claim", "generated": false}},
            "sections": initial.clone(),
            "beat_slices": beat_slices,
            "dossier_toml": RUN5_DOSSIER
        }),
    )
    .await;
    let targets = target["targets"]
        .as_array()
        .expect("targets carries the per-beat list");
    let targeted: Vec<&str> = targets
        .iter()
        .map(|item| item["beat"].as_str().expect("target beat"))
        .collect();
    assert_eq!(
        targeted.len(),
        RUN5_BEATS.len(),
        "every failing beat is targeted: {target}"
    );
    for beat in RUN5_BEATS {
        assert!(
            targeted.contains(&beat),
            "beat {beat} is targeted: {target}"
        );
    }
    let failures = targets
        .iter()
        .map(|item| item["failures"].as_array().map(Vec::len).unwrap_or(0))
        .sum::<usize>();
    assert_eq!(
        failures, 25,
        "all 25 failing sentences are carried into the per-beat targets: {target}"
    );
    for item in targets {
        assert!(
            item["failures_text"]
                .as_str()
                .is_some_and(|text| !text.is_empty()),
            "the beat carries its failing evidence list: {item}"
        );
    }

    // The batch fixer replaces every beat with per-sentence citations, design attribution and the
    // unsupported claim removed; the fixed draft's deterministic failures are gone and the fact
    // gate converges with passing verdicts for the remaining cited external sentences.
    let fixed = run5_fixed_sections();
    let requests: Vec<Value> = RUN5_BEATS
        .iter()
        .map(|beat| {
            let beat = *beat;
            let fixer = FixerRequest {
                failing_beat: beat.to_owned(),
                replacement: fixed
                    .beats
                    .get(beat)
                    .cloned()
                    .expect("the fixed beat exists"),
                slice_claim_ids: vec!["c9cf4efe8a9c".to_owned()],
            };
            json!({"output": serde_json::to_string(&fixer).expect("fixer json")})
        })
        .collect();
    let applied = ok(
        &pg,
        &seeded,
        "blog.review_fix",
        json!({"sections": initial.clone(), "requests": requests}),
    )
    .await;
    assert_eq!(
        applied["changed_beats"].as_array().map(Vec::len),
        Some(RUN5_BEATS.len()),
        "the batch changes every beat: {applied}"
    );
    assert_eq!(applied["unchanged_beats"], json!([]));
    let fixed_sections: ArticleSections =
        serde_json::from_value(applied["sections"].clone()).expect("fixed sections parse");
    let fixed_map = run5_claim_map(&fixed_sections);
    assert_eq!(
        fixed_map
            .sentences
            .iter()
            .filter(|sentence| {
                sentence.reason.as_deref().is_some_and(|reason| {
                    reason.starts_with("uncited_external") || reason.starts_with("unbuilt_as_built")
                })
            })
            .count(),
        0,
        "the fixed draft clears uncited and unbuilt failures: {:?}",
        fixed_map.sentences
    );
    let verdicts: Vec<Value> = fixed_map
        .sentences
        .iter()
        .filter(|sentence| sentence.state == ClaimState::Unresolved)
        .map(|sentence| {
            json!({
                "output": serde_json::to_string(&json!({
                    "sentence": sentence.text,
                    "verdict": "pass",
                    "reason": "not_a_claim",
                    "artefact": null
                }))
                .expect("verdict json")
            })
        })
        .collect();
    let convergence = review_converge(&ReviewConvergeIn {
        sentences: fixed_map.sentences,
        verdicts,
        cleared: Vec::new(),
    });
    assert!(
        convergence.ok,
        "the fixed run-5-shaped draft converges: {:?}",
        convergence.failing
    );
}

// ── B-023 review fixer prompt, citation beat routing and word-band guard ─────────────────────

const BAND_CLAIM: &str = "The goal is throughput, not local efficiency.";
const BAND_FILLER: &str = "The queue bounds the work in flight.";

fn band_fill(times: usize) -> String {
    std::iter::repeat_n(BAND_FILLER, times)
        .collect::<Vec<_>>()
        .join(" ")
}

/// Seven beats padded inside the research series word band (1000–1800 visible words).
fn band_sections() -> ArticleSections {
    let mut beats = BTreeMap::new();
    for beat in [
        "claim",
        "classical",
        "transfer",
        "mechanism",
        "evidence",
        "frontier",
        "action",
    ] {
        let text = if beat == "claim" {
            format!("{BAND_CLAIM} {}", band_fill(23))
        } else {
            band_fill(23)
        };
        beats.insert(beat.to_owned(), text);
    }
    ArticleSections {
        order: [
            "claim",
            "classical",
            "transfer",
            "mechanism",
            "evidence",
            "frontier",
            "action",
        ]
        .into_iter()
        .map(str::to_owned)
        .collect(),
        beats,
    }
}

fn band_contract() -> Value {
    json!({
        "title": "The Bounded Queue",
        "description": "x".repeat(120),
        "claim": BAND_CLAIM,
        "series": "research",
        "audience": "leader",
        "roles": "principal-admin:primary",
        "topics": "throughput",
        "rqs": "RQ-1:supports",
        "evidence": "measured",
        "sources": "msp-5",
        "research": "research/band-review.toml",
        "published": "2026-12-09",
        "updated": "2026-12-09",
        "og_slug": "blog-band-review",
        "share_text": "A bounded queue sets the pace of the whole line and bounds the work in flight. #throughput"
    })
}

fn band_vocabulary() -> Value {
    json!({
        "content_ref": "fixture",
        "digests": {},
        "taxonomy": {
            "beats": ["claim", "classical", "transfer", "mechanism", "evidence", "frontier", "action"],
            "beat_labels": {},
            "series": {"research": [1000, 1800]},
            "audience": ["leader"],
            "evidence": ["measured"],
            "stance": ["supports"],
            "relevance": ["primary"],
            "topics": ["throughput"]
        },
        "roles": ["principal-admin"],
        "rqs": {"RQ-1": "open"},
        "sources": [],
        "sources_metadata": {},
        "i18n_basenames": []
    })
}

fn band_questions() -> Value {
    json!([
        {"question": "Why a queue?", "answer": "It bounds the work in flight."},
        {"question": "What breaks it?", "answer": "An unbounded producer."},
        {"question": "How is it measured?", "answer": "By queue depth and wait time."}
    ])
}

/// `@verify=B023RW.2` — a citation URL-mismatch finding names the enclosing beat section and
/// routes `sources.cited_not_declared` to `mechanism`, not the `evidence` fallback.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn review_target_routes_citation_url_mismatch_to_mechanism() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-b023-citation-beat", "alice", "Alice").await;

    let article = r#"<main>
<section class="block" id="mechanism">
  <p>The stream <span class="cite">(imai-gemba-kaizen, https://wrong.example.test/lexicon)</span>.</p>
</section>
</main>"#;
    let dossier = r#"[meta]
slug = "batch-review"
title = "Batch review"

[[source]]
id = "imai-gemba-kaizen"

[[source.claim]]
text = "The stream publishes presence events on every run transition."
kind = "secondary"
sections = "§2 The stream"
url = "https://www.lean.org/lexicon-terms/visual-management/"
"#;
    let declared: std::collections::BTreeSet<String> =
        ["imai-gemba-kaizen".to_owned()].into_iter().collect();
    let sources_toml = "[imai-gemba-kaizen]\nkind = \"secondary\"\nform = \"book\"\n";
    let empty_sources = std::collections::BTreeSet::new();
    let empty_metadata = BTreeMap::new();
    let findings = conveyor_blog::ledger::check_dossier(&conveyor_blog::ledger::LedgerInput {
        slug: "batch-review",
        research_path: "research/batch-review.toml",
        article_source: article,
        dossier_toml: dossier,
        declared_sources: &declared,
        sources_toml: Some(sources_toml),
        vocabulary_sources: &empty_sources,
        vocabulary_metadata: &empty_metadata,
    });
    let finding = findings
        .iter()
        .find(|finding| finding.rule == "sources.cited_not_declared")
        .unwrap_or_else(|| panic!("the URL mismatch must yield a ledger finding: {findings:?}"));
    assert!(
        finding.message.contains("names a url no dossier claim")
            && finding.message.contains("(section 'mechanism')"),
        "the URL-mismatch finding names its enclosing section: {}",
        finding.message
    );
    assert_eq!(
        beat_for_check_finding("sources.cited_not_declared", &finding.message),
        Some("mechanism".to_owned()),
        "beat_for_check_finding routes the section-naming citation finding to mechanism"
    );

    let mut beats = BTreeMap::new();
    beats.insert(
        "claim".to_owned(),
        "Conveyor makes work visible.".to_owned(),
    );
    for beat in ["classical", "transfer", "evidence", "frontier", "action"] {
        beats.insert(beat.to_owned(), format!("The {beat} assertion."));
    }
    beats.insert(
        "mechanism".to_owned(),
        "The stream publishes presence events {{cite:imai-gemba-kaizen, https://wrong.example.test/lexicon}}."
            .to_owned(),
    );
    let sections = ArticleSections {
        order: [
            "claim",
            "classical",
            "transfer",
            "mechanism",
            "evidence",
            "frontier",
            "action",
        ]
        .into_iter()
        .map(str::to_owned)
        .collect(),
        beats,
    };
    let old_message = finding.message.replace(" (section 'mechanism')", "");
    assert_eq!(
        beat_for_check_finding_with_sections("sources.cited_not_declared", &old_message, &sections),
        Some("mechanism".to_owned()),
        "a message without a section locates the citation span in the mechanism beat slice"
    );

    let mut beat_slices = BTreeMap::new();
    beat_slices.insert(
        "mechanism".to_owned(),
        store_slice(&pg, &seeded, "mechanism").await,
    );
    let check = json!({
        "slug": "batch-review",
        "ok": false,
        "findings": [{
            "rule": finding.rule,
            "level": "error",
            "slug": "batch-review",
            "message": finding.message,
        }],
        "evidence": {
            "words": 100,
            "sections": ["mechanism"],
            "first_40_words": "first",
            "beats_present": ["mechanism"],
            "claim": "a claim",
            "generated": false
        }
    });
    let target = ok(
        &pg,
        &seeded,
        "blog.review_target",
        json!({
            "verdict": {
                "row": "evidence",
                "verdict": "pass",
                "quote": "The stream publishes presence events.",
                "reason": "pass"
            },
            "convergence": {"ok": true, "failing": [], "resolved": 1},
            "check": check,
            "sections": sections,
            "beat_slices": beat_slices,
            "dossier_toml": dossier
        }),
    )
    .await;
    assert_eq!(
        target["beat"],
        json!("mechanism"),
        "the target routes the citation URL mismatch to mechanism: {target}"
    );
    assert_eq!(target["source"], json!("check_finding"));
    assert!(
        target["reason"]
            .as_str()
            .is_some_and(|reason| reason.contains("section 'mechanism'")
                || reason.contains("names a url no dossier claim")),
        "the target carries the citation finding: {target}"
    );
}

/// `@verify=B023RW.3` — `blog.review_fix` refuses a replacement set that reduces the rendered
/// article below the series minimum word count.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn review_fix_refuses_shrinking_replacement_below_series_minimum() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-b023-word-shrink", "alice", "Alice").await;
    let sections = band_sections();
    let shrink = |beat: &str| {
        json!({"output": serde_json::to_string(&FixerRequest {
            failing_beat: beat.to_owned(),
            replacement: "Short.".to_owned(),
            slice_claim_ids: Vec::new(),
        }).expect("fixer json")})
    };
    let refused = call(
        &pg,
        &seeded,
        "blog.review_fix",
        json!({
            "sections": sections,
            "requests": [shrink("classical"), shrink("evidence")],
            "contract": band_contract(),
            "vocabulary": band_vocabulary(),
            "questions": band_questions()
        }),
    )
    .await
    .expect_err("a replacement set dropping the article below the series minimum is refused");
    assert_eq!(refused.status, 422, "{refused:?}");
    assert_eq!(refused.code, "review_fix_word_shrink", "{refused:?}");
    assert!(
        refused.detail.contains("visible words")
            && refused
                .detail
                .contains("research series minimum of 1000 words")
            && refused.detail.contains("words.range")
            && refused.detail.contains("must never repair")
            && refused.detail.contains("classical, evidence"),
        "the refusal names the word counts, series minimum, beats and words.range repair rule: {}",
        refused.detail
    );
}

/// `@verify=B023RW.4` — a compliant replacement keeping the rendered article inside the series
/// band is accepted, and the fixer prompts carry the preserve/expand word-band rule.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn review_fix_accepts_compliant_replacement_and_prompt_keeps_word_band() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-b023-word-ok", "alice", "Alice").await;
    let sections = band_sections();
    let replacement = format!(
        "{} The repaired transfer keeps the word band.",
        band_fill(23)
    );
    let fixer = FixerRequest {
        failing_beat: "transfer".to_owned(),
        replacement: replacement.clone(),
        slice_claim_ids: Vec::new(),
    };
    let fixed = ok(
        &pg,
        &seeded,
        "blog.review_fix",
        json!({
            "sections": sections,
            "requests": [{"output": serde_json::to_string(&fixer).expect("fixer json")}],
            "contract": band_contract(),
            "vocabulary": band_vocabulary(),
            "questions": band_questions()
        }),
    )
    .await;
    assert_eq!(fixed["changed_beats"], json!(["transfer"]));
    assert_eq!(fixed["sections"]["beats"]["transfer"], json!(replacement));
    assert_eq!(fixed["progressed"], json!(true));

    let definition = conveyor_workflow::blog_review::review_definition();
    for id in ["fix1", "fix2", "fix3"] {
        let template = definition
            .node(id)
            .and_then(|node| node.input_template.as_ref())
            .expect("fixer node input template");
        for message in [0usize, 1] {
            let content = template["messages"][message]["content"]
                .as_str()
                .expect("fixer prompt content");
            assert!(
                content.contains("WORD BAND RULE")
                    && content.contains("words.range")
                    && content.contains("review_fix_word_shrink")
                    && (content.contains("never delete more words")
                        || content.contains("never delete sentences"))
                    && content.contains("stays at or above"),
                "{id} message {message} carries the word-band rule: {content}"
            );
        }
    }
}

/// A beat the previous fixer round left unchanged is re-targeted with a no-progress instruction
/// in its failure list so the next fixer prompt is stronger (supports B023RL.3).
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn review_target_reports_previous_unchanged_beat_in_failures() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-b023rl-previous-unchanged", "alice", "Alice").await;
    let sections = batch_sections();
    let mut beat_slices = BTreeMap::new();
    for beat in ["classical", "transfer"] {
        beat_slices.insert(beat.to_owned(), store_slice(&pg, &seeded, beat).await);
    }
    let check_ok = json!({
        "slug": "batch-review",
        "ok": true,
        "findings": [],
        "evidence": {
            "words": 10,
            "sections": [],
            "first_40_words": "first",
            "beats_present": [],
            "claim": "a claim",
            "generated": false
        }
    });
    let target = ok(
        &pg,
        &seeded,
        "blog.review_target",
        json!({
            "verdict": {
                "row": "transfer",
                "verdict": "pass",
                "quote": "The classical assertion is uncited.",
                "reason": "pass"
            },
            "convergence": {
                "ok": false,
                "failing": [
                    {
                        "sentence": "The classical assertion is uncited.",
                        "reason": "uncited_external: no citation marker"
                    },
                    {
                        "sentence": "The transfer assertion is unsupported.",
                        "reason": "no dated artefact supports this claim"
                    }
                ],
                "resolved": 1
            },
            "check": check_ok,
            "sections": sections,
            "beat_slices": beat_slices,
            "dossier_toml": "[meta]\nslug = \"batch-review\"\ntitle = \"whole dossier\"\n",
            "previous_unchanged": ["classical"]
        }),
    )
    .await;
    let targets = target["targets"]
        .as_array()
        .expect("targets carries the per-beat list");
    let classical = targets
        .iter()
        .find(|item| item["beat"] == "classical")
        .unwrap_or_else(|| panic!("classical is targeted: {target}"));
    let classical_failures = classical["failures"]
        .as_array()
        .expect("classical carries its failures");
    assert!(
        classical_failures
            .iter()
            .any(|failure| failure["source"] == "no_progress"),
        "the unchanged classical beat carries a no_progress failure: {classical}"
    );
    assert!(
        classical["failures_text"].as_str().is_some_and(|text| text
            .contains("previous fixer round returned the classical beat unchanged")
            && text.contains("do not return the current beat text unchanged")),
        "the fixer prompt's failure list carries the stronger re-target instruction: {classical}"
    );
    let transfer = targets
        .iter()
        .find(|item| item["beat"] == "transfer")
        .expect("transfer is targeted");
    assert!(
        !transfer["failures"]
            .as_array()
            .expect("transfer failures")
            .iter()
            .any(|failure| failure["source"] == "no_progress"),
        "a beat not in previous_unchanged gets no no_progress note: {transfer}"
    );
}

/// `@verify=B023RL.4` — a duplicate failing sentence targets EVERY beat that carries it, for both
/// an editor quote and a convergence failure, not only the first beat in article order.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn review_target_maps_duplicate_sentence_to_every_containing_beat() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-b023rl-duplicate", "alice", "Alice").await;
    const DUPLICATE: &str = "The duplicated design-only sentence survives in two beats.";
    let mut beats = BTreeMap::new();
    beats.insert(
        "claim".to_owned(),
        "Conveyor makes work visible.".to_owned(),
    );
    beats.insert(
        "classical".to_owned(),
        "The classical assertion is uncited.".to_owned(),
    );
    beats.insert(
        "transfer".to_owned(),
        "The transfer assertion is unsupported.".to_owned(),
    );
    beats.insert(
        "mechanism".to_owned(),
        "The mechanism assertion is unsupported.".to_owned(),
    );
    beats.insert(
        "evidence".to_owned(),
        format!("{DUPLICATE} The evidence sentence is design material."),
    );
    beats.insert(
        "frontier".to_owned(),
        format!("{DUPLICATE} The frontier sentence is design material."),
    );
    beats.insert(
        "action".to_owned(),
        "The action assertion is unsupported.".to_owned(),
    );
    let sections = ArticleSections {
        order: [
            "claim",
            "classical",
            "transfer",
            "mechanism",
            "evidence",
            "frontier",
            "action",
        ]
        .into_iter()
        .map(str::to_owned)
        .collect(),
        beats,
    };
    let mut beat_slices = BTreeMap::new();
    for beat in ["evidence", "frontier"] {
        beat_slices.insert(beat.to_owned(), store_slice(&pg, &seeded, beat).await);
    }
    let check_ok = json!({
        "slug": "batch-review",
        "ok": true,
        "findings": [],
        "evidence": {
            "words": 10,
            "sections": [],
            "first_40_words": "first",
            "beats_present": [],
            "claim": "a claim",
            "generated": false
        }
    });
    let dossier_toml = "[meta]\nslug = \"batch-review\"\ntitle = \"whole dossier\"\n";

    // An editor quote naming the duplicated sentence targets both evidence and frontier.
    let quoted = ok(
        &pg,
        &seeded,
        "blog.review_target",
        json!({
            "verdict": {
                "row": "status_fidelity",
                "verdict": "fail",
                "quote": DUPLICATE,
                "reason": "present-tense design-only sentence"
            },
            "convergence": {"ok": true, "failing": [], "resolved": 1},
            "check": check_ok,
            "sections": sections.clone(),
            "beat_slices": beat_slices.clone(),
            "dossier_toml": dossier_toml
        }),
    )
    .await;
    let quoted_beats: Vec<&str> = quoted["targets"]
        .as_array()
        .expect("targets carries the per-beat list")
        .iter()
        .map(|item| item["beat"].as_str().expect("target beat"))
        .collect();
    assert_eq!(
        quoted_beats,
        vec!["evidence", "frontier"],
        "the duplicated editor quote targets every beat containing it: {quoted}"
    );
    for item in quoted["targets"].as_array().expect("targets") {
        assert_eq!(item["source"], json!("editor_row"));
        assert_eq!(item["evidence"], json!(DUPLICATE));
    }

    // A convergence failure naming the same duplicated sentence also targets both beats.
    let converged = ok(
        &pg,
        &seeded,
        "blog.review_target",
        json!({
            "verdict": {
                "row": "transfer",
                "verdict": "pass",
                "quote": "The transfer assertion is unsupported.",
                "reason": "pass"
            },
            "convergence": {
                "ok": false,
                "failing": [{
                    "sentence": DUPLICATE,
                    "reason": "unbuilt_as_built: design-only sentence stated as built"
                }],
                "resolved": 1
            },
            "check": check_ok,
            "sections": sections,
            "beat_slices": beat_slices,
            "dossier_toml": dossier_toml
        }),
    )
    .await;
    let converged_beats: Vec<&str> = converged["targets"]
        .as_array()
        .expect("targets carries the per-beat list")
        .iter()
        .map(|item| item["beat"].as_str().expect("target beat"))
        .collect();
    assert_eq!(
        converged_beats,
        vec!["evidence", "frontier"],
        "the duplicated convergence sentence targets every beat containing it: {converged}"
    );
    for item in converged["targets"].as_array().expect("targets") {
        assert_eq!(item["source"], json!("convergence"));
        assert_eq!(item["evidence"], json!(DUPLICATE));
    }
}

/// `@verify=B023RUN3.15` — `blog.review_target` hands each of two targeted beats a share of the
/// article budget; `blog.review_fix` accepts both shares spent and refuses one word more.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn review_target_word_shares_match_the_review_fix_guard() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-b023-word-budget", "alice", "Alice").await;
    let mut sections = band_sections();
    for beat in ["transfer", "mechanism"] {
        let prose = sections.beats.get_mut(beat).expect("a beat");
        prose.push_str(&format!(" The {beat} sentence fails."));
        prose.push_str(&" filler".repeat(400));
    }
    let mut beat_slices = BTreeMap::new();
    for beat in ["transfer", "mechanism"] {
        beat_slices.insert(beat.to_owned(), store_slice(&pg, &seeded, beat).await);
    }
    let failing = |beat: &str| json!({"sentence": format!("The {beat} sentence fails."), "reason": "unsupported"});
    let measure = |min: u64| {
        let mut vocabulary = band_vocabulary();
        vocabulary["taxonomy"]["series"]["research"][0] = json!(min);
        vocabulary
    };
    let target_with = |vocabulary: Value| {
        json!({
            "verdict": {"row": "transfer", "verdict": "pass", "quote": "q", "reason": "pass"},
            "convergence": {
                "ok": false,
                "failing": [failing("transfer"), failing("mechanism")],
                "resolved": 0
            },
            "sections": sections,
            "beat_slices": beat_slices,
            "contract": band_contract(),
            "vocabulary": vocabulary,
            "questions": band_questions()
        })
    };
    // A zero minimum makes everything removable, which reads the article length off the shares.
    let all = ok(&pg, &seeded, "blog.review_target", target_with(measure(0))).await;
    let shares = |output: &Value| -> Vec<u64> {
        output["targets"]
            .as_array()
            .expect("targets")
            .iter()
            .map(|target| target["removable_words"].as_u64().expect("a share"))
            .collect()
    };
    let words: u64 = shares(&all).iter().sum();
    let vocabulary = measure(words - 7);
    let target = ok(
        &pg,
        &seeded,
        "blog.review_target",
        target_with(vocabulary.clone()),
    )
    .await;
    let shares = shares(&target);
    assert_eq!(shares, [4, 3], "{target}");
    for (item, share) in target["targets"]
        .as_array()
        .expect("targets")
        .iter()
        .zip(&shares)
    {
        assert!(
            item["word_budget_text"]
                .as_str()
                .is_some_and(|text| text.contains(&format!("at most {share} words shorter"))),
            "{item}"
        );
    }
    let fix = |extra: u64| {
        let requests: Vec<Value> = target["targets"]
            .as_array()
            .expect("targets")
            .iter()
            .zip(&shares)
            .map(|(item, share)| {
                let mut prose = item["beat_text"].as_str().expect("beat text").to_owned();
                for _ in 0..share + extra {
                    prose = prose
                        .strip_suffix(" filler")
                        .expect("enough filler")
                        .to_owned();
                }
                json!({
                    "failing_beat": item["beat"],
                    "replacement": prose,
                    "slice_claim_ids": []
                })
            })
            .collect();
        json!({
            "sections": sections,
            "requests": requests,
            "contract": band_contract(),
            "vocabulary": vocabulary,
            "questions": band_questions()
        })
    };
    let fixed = ok(&pg, &seeded, "blog.review_fix", fix(0)).await;
    assert_eq!(fixed["progressed"], json!(true));
    let refused = call(&pg, &seeded, "blog.review_fix", fix(1))
        .await
        .expect_err("more than the shown budget is refused");
    assert_eq!(refused.code, "review_fix_word_shrink", "{refused:?}");
}

fn clean_report() -> Value {
    let mut report = check_report("batch-review");
    report["ok"] = json!(true);
    report["findings"] = json!([]);
    report
}

/// `@verify=B023ED.3` — one editor pass hands every listed sentence to its own section's fixer.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn five_editor_failures_reach_the_first_fix_round() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-b023-editor-list", "alice", "Alice").await;
    let mut sections = batch_sections();
    sections.beats.insert(
        "mechanism".to_owned(),
        "The design avoids drift. The stream removes stale rows.".to_owned(),
    );
    let expected = [
        ("transfer", "The transfer assertion is unsupported."),
        ("mechanism", "The design avoids drift."),
        ("mechanism", "The stream removes stale rows."),
        ("evidence", "The evidence assertion is unsupported."),
        ("action", "The action assertion is unsupported."),
    ];
    let mut beat_slices = BTreeMap::new();
    for beat in ["transfer", "mechanism", "evidence", "action"] {
        beat_slices.insert(beat.to_owned(), store_slice(&pg, &seeded, beat).await);
    }
    let failures: Vec<Value> = expected
        .iter()
        .enumerate()
        .map(|(index, (_, quote))| {
            json!({
                "row": "status_fidelity",
                "quote": quote,
                "reason": format!("stated as built, finding {index}")
            })
        })
        .collect();
    let target = ok(
        &pg,
        &seeded,
        "blog.review_target",
        json!({
            "verdict": {
                "row": "status_fidelity",
                "verdict": "fail",
                "quote": expected[0].1,
                "reason": "stated as built, finding 0",
                "failures": failures
            },
            "convergence": {"ok": true, "failing": [], "resolved": 5},
            "check": clean_report(),
            "sections": sections,
            "beat_slices": beat_slices,
            "dossier_toml": "[meta]\nslug = \"batch-review\"\ntitle = \"whole dossier\"\n"
        }),
    )
    .await;
    let targets = target["targets"].as_array().expect("targets");
    let handed: Vec<(&str, &str, &str)> = targets
        .iter()
        .flat_map(|item| {
            let beat = item["beat"].as_str().expect("beat");
            item["failures"]
                .as_array()
                .expect("failures")
                .iter()
                .map(move |failure| {
                    (
                        beat,
                        failure["evidence"].as_str().expect("evidence"),
                        failure["reason"].as_str().expect("reason"),
                    )
                })
        })
        .collect();
    assert_eq!(handed.len(), expected.len(), "{target}");
    for (index, (beat, quote)) in expected.iter().enumerate() {
        let reason = format!("stated as built, finding {index}");
        assert!(
            handed.contains(&(*beat, *quote, reason.as_str())),
            "{beat} receives {quote:?} with its own reason: {target}"
        );
    }
}

/// `@verify=B023ED.4` — one bad sentence still fails the draft, also when the verdict says pass.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn one_editor_failure_still_fails_the_draft() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-b023-editor-one", "alice", "Alice").await;
    let quote = "The design avoids drift.";
    let listed = json!([{"row": "status_fidelity", "quote": quote, "reason": "stated as built"}]);
    let convergence = json!({"ok": true, "failing": [], "resolved": 5});
    for verdict in [
        json!({"row": "status_fidelity", "verdict": "fail", "quote": quote,
               "reason": "stated as built", "failures": listed}),
        json!({"row": "transfer", "verdict": "pass", "quote": "The boundary is named.",
               "reason": "named", "failures": listed}),
    ] {
        let recheck = ok(
            &pg,
            &seeded,
            "blog.review_recheck",
            json!({
                "state": {},
                "check": clean_report(),
                "verdict": verdict,
                "convergence": convergence
            }),
        )
        .await;
        assert_eq!(recheck["state"]["passed"], json!(false), "{recheck}");
        assert!(
            recheck["state"]["last_finding"]
                .as_str()
                .is_some_and(|finding| finding.contains(quote)),
            "the attempt names the failing sentence: {recheck}"
        );
        let certified = ok(
            &pg,
            &seeded,
            "blog.review_certify",
            json!({
                "writer_run": "run-writer",
                "verifier_run": "run-review",
                "verdict": verdict,
                "convergence": convergence
            }),
        )
        .await;
        assert_eq!(certified["accepted"], json!(false), "{certified}");
        assert_eq!(certified["publication_state"], json!("fail"), "{certified}");
    }

    // Two listed failures: the recorded finding names both sentences, not only the first.
    let second = "The stream removes stale rows.";
    let recheck = ok(
        &pg,
        &seeded,
        "blog.review_recheck",
        json!({
            "state": {},
            "check": clean_report(),
            "verdict": {
                "row": "status_fidelity",
                "verdict": "fail",
                "quote": quote,
                "reason": "stated as built",
                "failures": [
                    {"row": "status_fidelity", "quote": quote, "reason": "stated as built"},
                    {"row": "status_fidelity", "quote": second, "reason": "asserted as working"}
                ]
            },
            "convergence": convergence
        }),
    )
    .await;
    assert_eq!(recheck["state"]["passed"], json!(false), "{recheck}");
    let finding = recheck["state"]["last_finding"]
        .as_str()
        .expect("the attempt records its finding");
    assert!(
        finding.contains(quote) && finding.contains(second),
        "the finding names both failing sentences: {finding}"
    );
}
