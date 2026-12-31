//! S3a (#2574) — every staged blog workflow hands its output to a parent process.
//!
//! `process.call` copies only a child's LAST succeeded step output to the parent, so each graph's
//! final node must be its hand-off artefact:
//!
//! * `blog.research`: `slices` (`blog.beat_slices`) is last and returns the beat slice map plus the
//!   merged dossier and the outline; the outline planner runs between `merge` and `slices`.
//! * `blog.divergent_authoring`: `shape_guard` runs before `render`; `render` is last so the
//!   hand-off is its `RenderOut` (`html`, `sha256`, `document_id`), and a refused shape guard
//!   stops the run before anything renders.
//! * `blog.review`: each `applyN` feeds `renderN` → `checkN` → `recheckN`; `recheckN`'s Decision
//!   branches on `eq`: `Passed` → that attempt's terminal `render_finalN` (last succeeded output,
//!   a `RenderOut`), `Recheck` → the next `fix`, `Terminal` → a typed refusal, never a render.
//!
//! The tests drive each definition through the workflow scheduler with production-shaped agent
//! outputs (`{"output": "<model JSON text>"}`) and production-shaped action outputs.

use std::collections::BTreeMap;

use conveyor_blog::{
    ArticleSections, Attempt, CheckReport, ClaimMapResult, ClaimState, EditorVerdict, FixerRequest,
    RecheckLoop, SentenceMapping, Severity, apply_fixer, changed_beats,
};
use conveyor_domain::template::{StepOutcome, TemplateCtx};
use conveyor_workflow::blog::{
    ArticleDraft, Commission, DRAFT_BEATS, FramingsPlanIn, check_shape,
    divergent_authoring_definition, framings_plan,
};
use conveyor_workflow::blog_research::{
    ResearchPlanIn, compose_research, definition as research_definition, research_plan,
};
use conveyor_workflow::blog_review::{
    ReviewConvergeIn, ReviewPlanIn, review_converge, review_definition, review_plan,
};
use conveyor_workflow::engine::RecordedStep;
use conveyor_workflow::scheduler::{HostResult, Plan, Positions, apply, plan as sched_plan};
use conveyor_workflow::{Engine, RunStatus};
use serde_json::{Value, json};
use uuid::Uuid;

const CLAIM: &str = "The goal is throughput, not local efficiency.";
const DOSSIER_TOML: &str = "[meta]\nslug = \"handoff\"\ntitle = \"Handoff\"\n";
const OUTLINE_JSON: &str = r#"{"outline":"The seven-beat article outline.","beat_claims":{"claim":["c1"],"transfer":["c2"],"mechanism":["c3"],"frontier":["c4"]}}"#;

fn ctx(run_id: Uuid, workflow_key: &str, inputs: &Value, rows: &[RecordedStep]) -> TemplateCtx {
    TemplateCtx {
        run: json!({"id": run_id.to_string(), "inputs": inputs}),
        steps: rows
            .iter()
            .map(|row| StepOutcome {
                output: row.output.clone(),
            })
            .collect(),
        card: json!({}),
        board: json!({}),
        process: json!({"key": workflow_key, "version": 1}),
        loops: json!({}),
        nodes: json!({}),
        position: rows.len() + 1,
    }
}

fn agent_output(text: &str) -> Value {
    json!({"output": text, "turns": 1, "tool_calls": []})
}

fn contract() -> Value {
    json!({
        "title": "The Bounded Queue",
        "description": "x".repeat(120),
        "claim": CLAIM,
        "series": "origins",
        "audience": "engineering leaders",
        "roles": "leader:high, consultant:medium",
        "topics": "queues, throughput",
        "rqs": "rq1:supports",
        "evidence": "measurement",
        "sources": "msp-5",
        "research": "research/handoff-review.toml",
        "published": "2026-12-09",
        "updated": "2026-12-09",
        "og_slug": "bounded-queue",
        "share_text": "The bounded queue sets the pace."
    })
}

fn questions() -> Value {
    json!([
        {"question": "Why a queue?", "answer": "It bounds the work in flight."},
        {"question": "What breaks it?", "answer": "An unbounded producer."},
        {"question": "How is it measured?", "answer": "By queue depth and wait time."}
    ])
}

fn draft_sections() -> Vec<Value> {
    vec![
        json!({"id": "claim", "text": CLAIM}),
        json!({"id": "classical", "text": "The classical account says a faster station raises throughput."}),
        json!({"id": "transfer", "text": "The analogy does not transfer to the constrained resource."}),
        json!({"id": "mechanism", "text": "A bounded queue sets the pace of the whole line."}),
        json!({"id": "evidence", "text": "The measurement holds {{cite:msp-5, ch. 4, pp. 61-74}}."}),
        json!({"id": "frontier", "text": "A shallower queue that still saturates would prove this wrong."}),
        json!({"id": "action", "text": "Measure the queue, not the station."}),
    ]
}

fn article_draft() -> Value {
    json!({"sections": draft_sections(), "questions": questions()})
}

fn beat_slices_inputs() -> Value {
    let map: BTreeMap<String, String> = DRAFT_BEATS
        .iter()
        .map(|beat| ((*beat).to_owned(), format!("slice-{beat}")))
        .collect();
    serde_json::to_value(map).expect("beat slices serialise")
}

fn article_sections() -> ArticleSections {
    let mut beats = BTreeMap::new();
    for beat in DRAFT_BEATS {
        beats.insert(beat.to_owned(), format!("the {beat} beat"));
    }
    beats.insert("claim".to_owned(), CLAIM.to_owned());
    ArticleSections {
        order: DRAFT_BEATS.iter().map(|beat| (*beat).to_owned()).collect(),
        beats,
    }
}

/// Drive a graph to completion with a node-by-node host callback. `host` receives the resolved
/// request and returns either a succeeded output or a failure error class.
fn drive<F>(
    definition: &conveyor_workflow::Definition,
    workflow_key: &str,
    inputs: &Value,
    mut host: F,
) -> (Vec<String>, Vec<RecordedStep>, RunStatus)
where
    F: FnMut(&conveyor_workflow::scheduler::NodeRequest) -> Result<Value, String>,
{
    let mut engine = Engine::new(definition).expect("the definition starts");
    let run_id = Uuid::now_v7();
    let mut rows: Vec<RecordedStep> = Vec::new();
    let mut emitted: Vec<String> = Vec::new();
    for _ in 0..512 {
        let c = ctx(run_id, workflow_key, inputs, &rows);
        let positions = Positions::new(&rows);
        let step =
            sched_plan(definition, &mut engine, run_id, &c, &positions).expect("plans a step");
        match step {
            Plan::Execute(request) => {
                emitted.push(request.node_id.clone());
                let result = match host(&request) {
                    Ok(output) => HostResult::succeeded(output),
                    Err(error_class) => HostResult::failed(error_class),
                };
                let row =
                    apply(definition, &mut engine, &request, result).expect("applies the outcome");
                rows.push(row);
            }
            Plan::Recorded(row) => rows.push(row),
            Plan::Finished(status) => return (emitted, rows, status),
            other => panic!("unexpected plan {other:?}"),
        }
    }
    panic!("the run did not finish within 512 steps");
}

// ── blog.research ───────────────────────────────────────────────────────────────────────────

/// S3a.1 — research's last output is `blog.beat_slices`, carrying the beat slice
/// map, the merged dossier and the outline; the outline planner saw the brief and dossier TOML.
#[test]
fn research_handoff_is_the_slices_output() {
    let rqs: Vec<String> = vec!["RQ-1:supports".to_owned(), "RQ-2:challenges".to_owned()];
    let sources: Vec<String> = vec!["src-01".to_owned(), "src-02".to_owned()];
    let inputs = json!({
        "slug": "research-pipeline",
        "claim": CLAIM,
        "rqs": rqs,
        "rqs_text": "RQ-1:supports, RQ-2:challenges",
        "sources": sources,
        "artefacts": [],
        "series": "origins",
        "audience": "engineering leaders",
        "word_target": 1800,
        "vocabulary": null,
    });
    let plan_in = ResearchPlanIn {
        claim: CLAIM.to_owned(),
        rqs: rqs.clone(),
        sources: sources.clone(),
        artefacts: Vec::new(),
        questions: Vec::new(),
        max_items: None,
    };
    let plan_value = serde_json::to_value(research_plan(&plan_in)).expect("plan serialises");

    let definition = research_definition();
    let mut outline_input: Option<Value> = None;
    let mut slices_input: Option<Value> = None;

    let (emitted, rows, status) = drive(
        &definition,
        conveyor_workflow::blog_research::WORKFLOW_KEY,
        &inputs,
        |request| match request.node_id.as_str() {
            "research_plan" => Ok(plan_value.clone()),
            "researcher" => {
                let iteration = request
                    .iteration
                    .expect("a body node carries its iteration");
                let text = serde_json::to_string(&json!({
                    "source_id": format!("src-0{iteration}"),
                    "kind": "secondary"
                }))
                .expect("research json");
                Ok(agent_output(&text))
            }
            "research_compose" => {
                let items = request.input["items"]
                    .as_array()
                    .expect("the loop outputs resolve into items");
                let research = compose_research(items).expect("the outputs compose");
                Ok(json!({
                    "research": research,
                    "outline_vocabulary": conveyor_workflow::blog_research::outline_vocabulary_guidance(None)
                }))
            }
            "merge" => Ok(json!({
                "dossier": {
                    "document_id": "dossier-doc",
                    "sha256": "sha-dossier",
                    "toml": DOSSIER_TOML
                },
                "conflicts": [],
                "stats": {
                    "sources": 2,
                    "claims": 4,
                    "artefacts": 0,
                    "open_questions": 0,
                    "dropped": 0
                }
            })),
            "outline" => {
                // The outline node is an agent.run with no tools and the narrow cap profile.
                assert_eq!(request.input["model"], json!("local-llm"));
                assert_eq!(request.input["max_turns"], json!(8));
                assert_eq!(request.input["max_tool_calls"], json!(20));
                assert_eq!(request.input["timeout_ms"], json!(300_000));
                assert!(
                    request.input.get("tools").is_none(),
                    "the outline planner has no tools: {}",
                    request.input
                );
                let system = request.input["messages"][0]["content"]
                    .as_str()
                    .expect("system prompt");
                assert!(system.contains("You are a blog outline planner"));
                assert!(system.contains("beat_claims"));
                assert!(system.contains("must not name every claim in the dossier"));
                let user = request.input["messages"][1]["content"]
                    .as_str()
                    .expect("user prompt");
                assert!(user.contains(CLAIM), "the user prompt embeds the claim");
                assert!(user.contains("RQ-1:supports"), "embeds rqs");
                assert!(user.contains("origins"), "embeds series");
                assert!(user.contains("engineering leaders"), "embeds audience");
                assert!(user.contains("1800"), "embeds word_target");
                assert!(
                    user.contains(DOSSIER_TOML),
                    "embeds the merged dossier TOML"
                );
                outline_input = Some(request.input.clone());
                Ok(agent_output(OUTLINE_JSON))
            }
            "slices" => {
                assert_eq!(request.input["dossier"]["toml"], json!(DOSSIER_TOML));
                assert_eq!(request.input["outline_result"], json!(OUTLINE_JSON));
                slices_input = Some(request.input.clone());
                Ok(json!({
                    "beat_slices": {
                        "claim": "slice-claim",
                        "transfer": "slice-transfer",
                        "mechanism": "slice-mechanism",
                        "frontier": "slice-frontier"
                    },
                    "claim_ids": {
                        "claim": ["c1"],
                        "transfer": ["c2"],
                        "mechanism": ["c3"],
                        "frontier": ["c4"]
                    },
                    "dossier": {
                        "document_id": "dossier-doc",
                        "sha256": "sha-dossier",
                        "toml": DOSSIER_TOML
                    },
                    "outline": "The seven-beat article outline."
                }))
            }
            other => panic!("unexpected research node {other}"),
        },
    );

    assert_eq!(status, RunStatus::Succeeded);
    assert!(outline_input.is_some(), "the outline planner ran");
    assert!(slices_input.is_some(), "the slice action ran");
    let merge_at = emitted
        .iter()
        .position(|id| id == "merge")
        .expect("merge ran");
    let outline_at = emitted
        .iter()
        .position(|id| id == "outline")
        .expect("outline ran");
    let slices_at = emitted
        .iter()
        .position(|id| id == "slices")
        .expect("slices ran");
    assert!(
        merge_at < outline_at && outline_at < slices_at,
        "{emitted:?}"
    );

    let last = rows.last().expect("rows exist");
    assert_eq!(last.node_id, "slices", "slices is the last recorded node");
    let output = &last.output;
    assert!(
        output["beat_slices"].is_object(),
        "hand-off carries beat_slices"
    );
    assert!(
        output["dossier"]["toml"].is_string(),
        "hand-off carries dossier"
    );
    assert!(output["outline"].is_string(), "hand-off carries outline");
    assert_eq!(
        definition.nodes.last().map(|node| node.id.as_str()),
        Some("slices"),
        "slices is the definition's last node"
    );
}

/// @verify=S3a.4 — a refused research plan fails at `split_refuse` and never reaches the outline
/// or slice hand-off.
#[test]
fn refused_research_plan_stops_before_the_handoff() {
    let rqs: Vec<String> = (1..=9).map(|i| format!("RQ-{i}:supports")).collect();
    let sources: Vec<String> = (1..=9).map(|i| format!("src-{i:02}")).collect();
    let inputs = json!({
        "slug": "research-pipeline",
        "claim": CLAIM,
        "rqs": rqs,
        "rqs_text": "nine research questions",
        "sources": sources,
        "artefacts": [],
        "series": "origins",
        "audience": "engineering leaders",
        "word_target": 1800,
        "vocabulary": null,
    });
    let plan_in = ResearchPlanIn {
        claim: CLAIM.to_owned(),
        rqs: rqs.clone(),
        sources: sources.clone(),
        artefacts: Vec::new(),
        questions: Vec::new(),
        max_items: None,
    };
    let plan_value = serde_json::to_value(research_plan(&plan_in)).expect("plan serialises");
    assert_eq!(plan_value["kind"], json!("needs_split"));

    let (emitted, _rows, status) = drive(
        &research_definition(),
        conveyor_workflow::blog_research::WORKFLOW_KEY,
        &inputs,
        |request| match request.node_id.as_str() {
            "research_plan" => Ok(plan_value.clone()),
            "split_refuse" => Err("needs_split".to_owned()),
            other => panic!("a refused plan must not execute {other}"),
        },
    );

    assert_eq!(status, RunStatus::Failed);
    assert!(emitted.contains(&"split_refuse".to_string()));
    assert!(
        !emitted.iter().any(|id| id == "outline" || id == "slices"),
        "no hand-off node runs on a refused plan: {emitted:?}"
    );
}

// ── blog.divergent_authoring ────────────────────────────────────────────────────────────────

struct AuthoringDrive {
    emitted: Vec<String>,
    rows: Vec<RecordedStep>,
    status: RunStatus,
    render_input: Option<Value>,
    shape_ok: bool,
}

/// Drive authoring to completion; `valid_draft` selects a draft that passes the shape guard or
/// one that fails it (the shape guard action then refuses with `shape_invalid`).
fn drive_authoring(valid_draft: bool) -> AuthoringDrive {
    let inputs = json!({
        "commission": {
            "series": "origins",
            "audience": "engineering leaders",
            "word_target": 1800,
            "requested_framings": 1
        },
        "outline": "An approved outline.",
        "beat_slices": beat_slices_inputs(),
        "claim": if valid_draft { CLAIM } else { "A different manifest claim." },
        "contract": contract(),
    });
    let framings_in = FramingsPlanIn {
        commission: Commission {
            series: "origins".to_owned(),
            audience: "engineering leaders".to_owned(),
            word_target: 1800,
            requested_framings: 1,
        },
        outline: "An approved outline.".to_owned(),
        beat_slices: serde_json::from_value(beat_slices_inputs()).expect("slice map"),
    };
    let framings_out = serde_json::to_value(framings_plan(&framings_in)).expect("framings");

    let draft_value = if valid_draft {
        article_draft()
    } else {
        // A draft whose claim beat does not equal the manifest claim fails the shape guard.
        json!({"sections": draft_sections(), "questions": questions()})
    };
    let draft_text = serde_json::to_string(&draft_value).expect("draft json");
    let parsed_draft: ArticleDraft =
        serde_json::from_value(draft_value.clone()).expect("the draft parses");
    let report = check_shape(&parsed_draft, inputs["claim"].as_str().expect("claim"));
    assert_eq!(
        report.ok, valid_draft,
        "the fixture's shape guard verdict matches the drive mode: {report:?}"
    );
    let report_value = serde_json::to_value(&report).expect("shape report serialises");

    let definition = divergent_authoring_definition();
    let mut render_input: Option<Value> = None;
    let (emitted, rows, status) = drive(
        &definition,
        conveyor_workflow::blog::WORKFLOW_KEY,
        &inputs,
        |request| match request.node_id.as_str() {
            "framings" => Ok(framings_out.clone()),
            "core" => {
                let core = json!({
                    "slot": "A",
                    "framing": "constraint-first",
                    "sections": [
                        {"id": "claim", "text": CLAIM},
                        {"id": "transfer", "text": "The analogy does not transfer past local efficiency at slot A."},
                        {"id": "mechanism", "text": "A bounded queue bounds the work in flight (A)."},
                        {"id": "frontier", "text": "Observing a shallower queue that still saturates at slot A would prove the claim wrong."}
                    ],
                    "boundary": "local efficiency at slot A",
                    "falsifier": "a shallower queue that still saturates at slot A"
                });
                Ok(agent_output(
                    &serde_json::to_string(&core).expect("core json"),
                ))
            }
            "cores_compose" => Ok(json!({"prompt": "## Core A\ncomposed judge prompt"})),
            "judge" => Ok(agent_output("{}")),
            "merge_guard" => Ok(json!({
                "ok": true,
                "verdict": "pass",
                "reasons": [],
                "disqualifications": [],
                "qualifying_slots": ["A"],
                "beat_unassigned": []
            })),
            "synthesise" => Ok(agent_output(&draft_text)),
            "shape_guard" => {
                assert_eq!(request.input["draft"], json!(draft_text));
                assert_eq!(request.input["manifest_claim"], inputs["claim"]);
                if valid_draft {
                    Ok(report_value.clone())
                } else {
                    Err("shape_invalid".to_owned())
                }
            }
            "render" => {
                assert_eq!(request.input["contract"], contract());
                assert_eq!(request.input["draft"], json!(draft_text));
                render_input = Some(request.input.clone());
                Ok(json!({
                    "html": "<main id=\"main\">rendered article</main>",
                    "sha256": "sha-render",
                    "document_id": "doc-render"
                }))
            }
            other => panic!("unexpected authoring node {other}"),
        },
    );
    AuthoringDrive {
        emitted,
        rows,
        status,
        render_input,
        shape_ok: report.ok,
    }
}

/// @verify=B05.7 / S3a.2 — shape check runs BEFORE render; render is the last node and its
/// `RenderOut.document_id` is the child's hand-off.
#[test]
fn authoring_handoff_is_the_render_output() {
    let run = drive_authoring(true);
    assert!(run.shape_ok);
    assert_eq!(run.status, RunStatus::Succeeded, "{:?}", run.emitted);
    assert!(run.render_input.is_some(), "render ran");

    let shape_at = run
        .emitted
        .iter()
        .position(|id| id == "shape_guard")
        .expect("shape_guard ran");
    let render_at = run
        .emitted
        .iter()
        .position(|id| id == "render")
        .expect("render ran");
    assert!(
        shape_at < render_at,
        "shape_guard must run before render: {:?}",
        run.emitted
    );

    let last = run.rows.last().expect("rows exist");
    assert_eq!(last.node_id, "render", "render is the last recorded node");
    assert_eq!(last.output["document_id"], json!("doc-render"));
    assert_eq!(last.output["sha256"], json!("sha-render"));
    assert!(last.output["html"].as_str().is_some());
    assert_eq!(
        divergent_authoring_definition()
            .nodes
            .last()
            .map(|node| node.id.as_str()),
        Some("render"),
        "render is the definition's last node"
    );
}

/// @verify=S3a.4 — a failed shape check is an action refusal: the run ends Failed and render
/// never runs, so no render document id is handed off.
#[test]
fn refused_shape_guard_stops_before_render() {
    let run = drive_authoring(false);
    assert!(!run.shape_ok);
    assert_eq!(run.status, RunStatus::Failed, "{:?}", run.emitted);
    assert!(run.emitted.contains(&"shape_guard".to_string()));
    assert!(
        !run.emitted.iter().any(|id| id == "render"),
        "render must not run after a refused shape guard: {:?}",
        run.emitted
    );
    assert!(run.render_input.is_none());
    assert!(
        !run.rows.iter().any(|row| row.node_id == "render"),
        "no render row exists"
    );
}

// ── blog.review ─────────────────────────────────────────────────────────────────────────────

struct ReviewDrive {
    emitted: Vec<String>,
    rows: Vec<RecordedStep>,
    status: RunStatus,
    render_input: Option<Value>,
}

/// Drive review to completion. `certify_ok` selects a passing certification or a refusal at
/// `certify` (which must stop before the fixer chain and render). `pass_at` picks the attempt
/// whose deterministic re-check and fresh editor verdict both clear (`None` fails all three
/// attempts). The apply/target/recheck nodes model the production actions: each fix targets the
/// derived `transfer` beat, each apply calls the real `conveyor_blog::apply_fixer`, and the
/// recheck derives `Passed` only when the check is clean AND the fresh editor verdict clears.
fn drive_review(certify_ok: bool, pass_at: Option<u32>) -> ReviewDrive {
    drive_review_sentences(
        certify_ok,
        pass_at,
        vec![SentenceMapping {
            text: "The bounded queue sets the pace.".to_owned(),
            state: ClaimState::Unresolved,
            claim_id: None,
            artefact: None,
            candidates: Vec::new(),
            reason: None,
        }],
        false,
    )
}

/// Drive review over an explicit claim map. An empty `sentences` list is the zero-iteration
/// sentence loop: `converge` still reads `loops.sentences.outputs` and must resolve `[]`.
fn drive_review_sentences(
    certify_ok: bool,
    pass_at: Option<u32>,
    sentences: Vec<SentenceMapping>,
    initial_editor_passes: bool,
) -> ReviewDrive {
    let map = ClaimMapResult {
        slug: "handoff-review".to_owned(),
        sentences: sentences.clone(),
        slice_claim_ids: vec!["c000000000001".to_owned()],
        verbatim_claims: "none".to_owned(),
    };
    let map_value = serde_json::to_value(&map).expect("claim map serialises");
    let plan_value = serde_json::to_value(review_plan(&ReviewPlanIn {
        sentences: sentences.clone(),
        cleared: Vec::new(),
    }))
    .expect("review plan serialises");
    // The collected verifier output is `{"output": "<JSON verdict text>", ...}`; converge
    // parses it, so the passing fixture supplies the production-shaped loop output.
    let passing_verdict = agent_output(
        r#"{"sentence":"The bounded queue sets the pace.","verdict":"pass","reason":"a dated artefact supports it","artefact":"c000000000001"}"#,
    );
    let verdicts = if sentences.is_empty() {
        Vec::new()
    } else {
        vec![passing_verdict]
    };
    let converge_value = serde_json::to_value(review_converge(&ReviewConvergeIn {
        sentences: sentences.clone(),
        verdicts,
        cleared: Vec::new(),
    }))
    .expect("convergence serialises");
    assert_eq!(
        converge_value["ok"],
        json!(true),
        "the passing fixture converges to ok: {converge_value}"
    );

    let initial_sections = article_sections();
    let beat_slices: BTreeMap<String, String> = DRAFT_BEATS
        .iter()
        .map(|beat| ((*beat).to_owned(), format!("slice-{beat}")))
        .collect();
    let inputs = json!({
        "vocabulary": {},
        "article": {
            "slug": "handoff-review",
            "source": "unused by the host",
            "og_cards": ["blog-handoff-review"],
            "dossier_present": true
        },
        "slug": "handoff-review",
        "body": "The bounded queue sets the pace.",
        "dossier_toml": "unused by the host",
        "beat_slices": beat_slices,
        "writer_run": "run-authoring-1",
        "sections": initial_sections,
        "contract": contract(),
        "questions": questions(),
    });

    let definition = review_definition();
    let mut apply_inputs: Vec<(String, Value)> = Vec::new();
    let mut fix_inputs: Vec<(String, Value)> = Vec::new();
    let mut render_input: Option<Value> = None;
    let mut applied: BTreeMap<String, Value> = BTreeMap::new();

    let (emitted, rows, status) = drive(
        &definition,
        conveyor_workflow::blog_review::WORKFLOW_KEY,
        &inputs,
        |request| {
            let node = request.node_id.as_str();
            let editor_verdict = |text: &str, verdict: &str| {
                agent_output(&format!(
                    r#"{{"row":"transfer","verdict":"{verdict}","quote":"{text}","reason":"the boundary is judged"}}"#
                ))
            };
            match node {
                "check" => Ok(json!({
                    "slug": "handoff-review",
                    "ok": true,
                    "findings": [],
                    "evidence": {
                        "words": 40,
                        "sections": DRAFT_BEATS,
                        "first_40_words": "The bounded queue sets the pace.",
                        "beats_present": DRAFT_BEATS,
                        "claim": CLAIM,
                        "generated": false
                    }
                })),
                id if id == "claim_map" || id.starts_with("claim_map") => Ok(map_value.clone()),
                id if id == "review_plan" || id.starts_with("review_plan") => {
                    Ok(plan_value.clone())
                }
                id if id == "verify" || id.starts_with("verify") => Ok(agent_output(
                    r#"{"sentence":"The bounded queue sets the pace.","verdict":"pass","reason":"a dated artefact supports it","artefact":"c000000000001"}"#,
                )),
                id if id == "converge" || id.starts_with("converge") => Ok(converge_value.clone()),
                "editor" => Ok(editor_verdict(
                    "The bounded queue sets the pace.",
                    if initial_editor_passes {
                        "pass"
                    } else {
                        "fail"
                    },
                )),
                "certify" => {
                    if certify_ok {
                        // A pass certifies clean; a fail is accepted=false with publication_state
                        // "fail" (the action returns Ok, not an error).
                        if initial_editor_passes {
                            Ok(json!({"publication_state": "pass", "accepted": true}))
                        } else {
                            Ok(json!({"publication_state": "fail", "accepted": false}))
                        }
                    } else {
                        Err("self_certification_refused".to_owned())
                    }
                }
                id if id.starts_with("certify_final") => {
                    Ok(json!({"publication_state": "pass", "accepted": true}))
                }
                id if id.starts_with("target") => {
                    let source_node = match id {
                        "target1" => "editor",
                        "target2" => "editor1",
                        _ => "editor2",
                    };
                    let target = json!({
                        "beat": "transfer",
                        "beat_text": "the transfer beat",
                        "dossier_slice": format!("the slice for {}", source_node),
                        "slice_document_id": "slice-transfer",
                        "source": "editor_row",
                        "evidence": "the transfer sentence was judged",
                        "reason": "the editor failed the transfer row",
                        "failures": [{
                            "source": "editor_row",
                            "evidence": "the transfer sentence was judged",
                            "reason": "the editor failed the transfer row"
                        }],
                        "failures_text": "- [editor_row] the transfer sentence was judged\n  reason: the editor failed the transfer row",
                        "word_budget_text": "not measured"
                    });
                    let mut output = target.clone();
                    output["targets"] = json!([target]);
                    Ok(output)
                }
                id if id.starts_with("fix") => {
                    let attempt = id.trim_start_matches("fix");
                    fix_inputs.push((id.to_owned(), request.input.clone()));
                    let fixer = FixerRequest {
                        failing_beat: "transfer".to_owned(),
                        replacement: format!("The transfer beat fixed at attempt {attempt}."),
                        slice_claim_ids: vec!["c000000000001".to_owned()],
                    };
                    Ok(agent_output(
                        &serde_json::to_string(&fixer).expect("fixer json"),
                    ))
                }
                id if id.starts_with("apply") => {
                    apply_inputs.push((id.to_owned(), request.input.clone()));
                    let sections: ArticleSections =
                        serde_json::from_value(request.input["sections"].clone())
                            .expect("the apply input carries ArticleSections");
                    let requests = request.input["requests"]
                        .as_array()
                        .expect("the apply input carries the per-beat requests array");
                    let mut next = sections.clone();
                    let mut requested_beats = Vec::new();
                    for raw in requests {
                        let value = match raw.get("output") {
                            Some(inner) => inner.clone(),
                            None => raw.clone(),
                        };
                        let fixer: FixerRequest = match value {
                            Value::String(text) => serde_json::from_str(&text)
                                .expect("the fixer output is FixerRequest JSON"),
                            other => serde_json::from_value(other).expect("FixerRequest"),
                        };
                        if !requested_beats.contains(&fixer.failing_beat) {
                            requested_beats.push(fixer.failing_beat.clone());
                        }
                        next = apply_fixer(&next, &fixer).expect("the failing beat exists");
                    }
                    let changed = changed_beats(&sections, &next);
                    let unchanged_beats: Vec<String> = requested_beats
                        .iter()
                        .filter(|beat| sections.beats.get(*beat) == next.beats.get(*beat))
                        .cloned()
                        .collect();
                    let progressed = unchanged_beats.is_empty();
                    let output = json!({
                        "sections": next,
                        "changed_beats": changed,
                        "unchanged_beats": unchanged_beats,
                        "requested_beats": requested_beats,
                        "progressed": progressed
                    });
                    applied.insert(id.to_owned(), output.clone());
                    Ok(output)
                }
                id if id.starts_with("render") => {
                    assert_eq!(request.input["contract"], contract());
                    if id.starts_with("render_final") || id == "render_clean" {
                        render_input = Some(request.input.clone());
                    }
                    Ok(json!({
                        "html": "<main id=\"main\">reviewed article</main>",
                        "sha256": "sha-reviewed",
                        "document_id": format!("doc-{id}"),
                        "body": "The bounded queue sets the pace.",
                        "sections": article_sections(),
                        "questions": questions()
                    }))
                }
                id if id.starts_with("check") => {
                    // The deterministic re-check on the rendered fixed article.
                    let attempt: u32 = id
                        .trim_start_matches("check")
                        .parse()
                        .expect("checkN names its attempt");
                    let ok = pass_at == Some(attempt);
                    let findings = if ok {
                        json!([])
                    } else {
                        json!([{
                            "rule": "transfer.boundary",
                            "level": "error",
                            "slug": "handoff-review",
                            "message": "the transfer beat still needs a fix"
                        }])
                    };
                    Ok(json!({
                        "slug": "handoff-review",
                        "ok": ok,
                        "findings": findings,
                        "evidence": {
                            "words": 40,
                            "sections": DRAFT_BEATS,
                            "first_40_words": "The bounded queue sets the pace.",
                            "beats_present": DRAFT_BEATS,
                            "claim": CLAIM,
                            "generated": false
                        }
                    }))
                }
                id if id.starts_with("editor") => {
                    let attempt: u32 = id
                        .trim_start_matches("editor")
                        .parse()
                        .expect("editorN names its attempt");
                    let verdict = if pass_at == Some(attempt) {
                        "pass"
                    } else {
                        "fail"
                    };
                    Ok(editor_verdict("The bounded queue sets the pace.", verdict))
                }
                id if id.starts_with("recheck") => {
                    let mut state: RecheckLoop =
                        serde_json::from_value(request.input["state"].clone()).unwrap_or_default();
                    let report: CheckReport =
                        serde_json::from_value(request.input["check"].clone())
                            .expect("the recheck input carries the typed CheckReport");
                    let editor: EditorVerdict = match &request.input["verdict"] {
                        Value::String(text) => serde_json::from_str(text)
                            .expect("the editor output is EditorVerdict JSON text"),
                        other => serde_json::from_value(other.clone()).expect("EditorVerdict"),
                    };
                    let attempt = if report.ok && editor.verdict.clears() {
                        Attempt::Passed
                    } else {
                        let finding = report
                            .findings
                            .iter()
                            .find(|finding| finding.level == Severity::Error)
                            .map(|finding| finding.message.clone())
                            .unwrap_or_else(|| editor.reason.clone());
                        Attempt::StillFailing {
                            verdict: editor.verdict,
                            finding,
                        }
                    };
                    state
                        .record(attempt)
                        .expect("within the three-attempt bound");
                    let decision = state.decision();
                    Ok(json!({"state": state, "decision": decision}))
                }
                id if id.starts_with("terminal_refuse")
                    || id.starts_with("split_refuse")
                    || id == "unaccepted_refuse" =>
                {
                    Err("review_terminal_fail".to_owned())
                }
                other => panic!("unexpected review node {other}"),
            }
        },
    );

    if certify_ok {
        let expected = if initial_editor_passes {
            0
        } else {
            pass_at.map_or(3, |attempt| attempt as usize)
        };
        assert_eq!(apply_inputs.len(), expected, "one apply per attempt ran");
        if expected >= 2 {
            assert_eq!(
                apply_inputs[1].1["sections"], applied["apply1"]["sections"],
                "apply2 consumes apply1's corrected sections"
            );
        }
        if expected >= 3 {
            assert_eq!(
                apply_inputs[2].1["sections"], applied["apply2"]["sections"],
                "apply3 consumes apply2's corrected sections"
            );
        }
        for (id, input) in &fix_inputs {
            let prompt = input["messages"][1]["content"]
                .as_str()
                .expect("the fixer user prompt");
            assert!(
                prompt.contains("Failing beat: transfer"),
                "{id} prompt names the derived beat: {prompt}"
            );
            assert!(
                prompt.contains("the slice for editor"),
                "{id} prompt carries the derived minimal slice: {prompt}"
            );
            assert!(
                !prompt.contains("dossier_toml") && !prompt.contains("unused by the host"),
                "{id} prompt never carries the whole dossier: {prompt}"
            );
        }
    } else {
        assert!(
            apply_inputs.is_empty(),
            "a refused certification stops before any fix attempt"
        );
    }

    ReviewDrive {
        emitted,
        rows,
        status,
        render_input,
    }
}

/// @verify=B06.4 / S3a.3 — review renders the cumulative REVIEWED sections after `recheck3` and
/// hands the parent the reviewed `RenderOut.document_id`.
#[test]
fn review_handoff_is_the_reviewed_render_output() {
    let run = drive_review(true, Some(3));
    assert_eq!(run.status, RunStatus::Succeeded, "{:?}", run.emitted);

    let recheck3_at = run
        .emitted
        .iter()
        .position(|id| id == "recheck3")
        .expect("recheck3 ran");
    let render_at = run
        .emitted
        .iter()
        .position(|id| id == "render_final3")
        .expect("the terminal render ran");
    assert!(
        recheck3_at < render_at,
        "the terminal render runs after recheck3: {:?}",
        run.emitted
    );

    let render_input = run.render_input.expect("the terminal render ran");
    let draft = &render_input["draft"];
    let sections = draft["sections"].as_array().expect("draft sections");
    assert_eq!(
        sections
            .iter()
            .map(|section| section["id"].as_str().expect("id"))
            .collect::<Vec<_>>(),
        DRAFT_BEATS.to_vec(),
        "the draft carries the seven beats in order"
    );
    assert_eq!(
        sections[2]["text"],
        json!("The transfer beat fixed at attempt 3."),
        "the reviewed transfer beat is the third cumulative fix"
    );
    assert_eq!(
        sections[0]["text"],
        json!(CLAIM),
        "the untouched claim beat is byte-identical"
    );
    for (index, beat) in DRAFT_BEATS.iter().enumerate() {
        if *beat == "transfer" || *beat == "claim" {
            continue;
        }
        assert_eq!(
            sections[index]["text"],
            json!(format!("the {beat} beat")),
            "the untouched {beat} beat is byte-identical"
        );
    }
    assert_eq!(
        draft["questions"],
        questions(),
        "the closing questions travel into the render draft"
    );

    let last = run.rows.last().expect("rows exist");
    assert_eq!(
        last.node_id, "render_final3",
        "the terminal render is the last recorded node"
    );
    assert_eq!(last.output["document_id"], json!("doc-render_final3"));
    assert_eq!(last.output["sha256"], json!("sha-reviewed"));
    assert!(
        last.output["html"]
            .as_str()
            .is_some_and(|html| html.contains("reviewed article"))
    );
    let definition = review_definition();
    let terminals: Vec<&str> = definition
        .nodes
        .iter()
        .filter(|node| node.id.starts_with("render_final"))
        .map(|node| node.id.as_str())
        .collect();
    assert_eq!(
        terminals,
        vec!["render_final1", "render_final2", "render_final3"],
        "each Passed branch has its own terminal render node"
    );
}

/// @verify=B06.4 — a first-attempt Passed decision renders immediately; no second fix runs.
#[test]
fn review_passes_at_the_first_recheck_and_skips_later_fixes() {
    let run = drive_review(true, Some(1));
    assert_eq!(run.status, RunStatus::Succeeded, "{:?}", run.emitted);
    assert!(run.emitted.contains(&"fix1".to_string()));
    assert!(run.emitted.contains(&"recheck1".to_string()));
    assert!(run.emitted.contains(&"certify_final1".to_string()));
    assert!(run.emitted.contains(&"render_final1".to_string()));
    let certify_at = run
        .emitted
        .iter()
        .position(|id| id == "certify_final1")
        .expect("certify_final1 ran");
    let render_at = run
        .emitted
        .iter()
        .position(|id| id == "render_final1")
        .expect("render_final1 ran");
    assert!(
        certify_at < render_at,
        "certify_final1 precedes render_final1: {:?}",
        run.emitted
    );
    let certify_row = run
        .rows
        .iter()
        .find(|row| row.node_id == "certify_final1")
        .expect("the certify_final1 row exists");
    assert_eq!(certify_row.output["accepted"], json!(true));
    for skipped in [
        "fix2",
        "apply2",
        "render2",
        "check2",
        "recheck2",
        "fix3",
        "render_final2",
    ] {
        assert!(
            !run.emitted.iter().any(|id| id == skipped),
            "{skipped} must not run after the first recheck passed: {:?}",
            run.emitted
        );
    }
    let render_input = run.render_input.expect("the terminal render ran");
    let transfer = &render_input["draft"]["sections"][2]["text"];
    assert_eq!(transfer, &json!("The transfer beat fixed at attempt 1."));
    let last = run.rows.last().expect("rows exist");
    assert_eq!(last.node_id, "render_final1");
    assert_eq!(last.output["document_id"], json!("doc-render_final1"));
}

/// A clean article (check ok + editor pass) goes straight to the terminal render with zero
/// fixer runs.
#[test]
fn clean_article_renders_without_any_fixer() {
    let run = drive_review_sentences(true, Some(1), Vec::new(), true);
    assert_eq!(run.status, RunStatus::Succeeded, "{:?}", run.emitted);
    assert!(run.emitted.contains(&"editor".to_string()));
    assert!(run.emitted.contains(&"certify".to_string()));
    assert!(run.emitted.contains(&"render_clean".to_string()));
    for skipped in [
        "target1",
        "fix1",
        "apply1",
        "render1",
        "check1",
        "editor1",
        "recheck1",
        "render_final1",
    ] {
        assert!(
            !run.emitted.iter().any(|id| id == skipped),
            "a clean article runs no {skipped}: {:?}",
            run.emitted
        );
    }
    let last = run.rows.last().expect("rows exist");
    assert_eq!(last.node_id, "render_clean");
    assert_eq!(last.output["document_id"], json!("doc-render_clean"));
    let render_input = run.render_input.expect("the clean terminal render ran");
    assert_eq!(
        render_input["draft"]["sections"][0]["text"],
        json!(CLAIM),
        "the clean render draws the authored sections"
    );
}

/// @verify=B06.4 — three failing re-checks end at the typed Terminal refusal and no hand-off
/// render runs.
#[test]
fn three_failing_rechecks_stop_at_the_terminal_refusal() {
    let run = drive_review(true, None);
    assert_eq!(run.status, RunStatus::Failed, "{:?}", run.emitted);
    assert!(run.emitted.contains(&"terminal_refuse3".to_string()));
    assert!(
        !run.emitted.iter().any(|id| id.starts_with("render_final")),
        "no terminal render runs on a failed article: {:?}",
        run.emitted
    );
    assert!(run.render_input.is_none());
    let last_recheck = run
        .rows
        .iter()
        .rev()
        .find(|row| row.node_id == "recheck3")
        .expect("recheck3 ran");
    assert_eq!(
        last_recheck.output["decision"]["Terminal"]["last_verdict"],
        json!("fail"),
        "the terminal decision names the last verdict: {}",
        last_recheck.output
    );
    assert_eq!(
        last_recheck.output["decision"]["Terminal"]["attempts"],
        json!(3)
    );
}

/// Engine regression (#2574 deliverable 4): an article with zero unresolved sentences is the
/// clean draft. The `sentences` loop takes zero iterations; `converge` must still resolve
/// `loops.sentences.outputs` as `[]` and pass, so the run reaches the editor and the terminal
/// render instead of faulting at template resolution.
#[test]
fn zero_unresolved_sentences_reaches_the_editor_and_terminal_render() {
    let run = drive_review_sentences(true, Some(1), Vec::new(), false);
    assert_eq!(
        run.status,
        RunStatus::Succeeded,
        "a zero-unresolved-sentence review completes: {:?}",
        run.emitted
    );
    assert!(
        !run.emitted.iter().any(|id| id == "verify"),
        "no verifier runs when nothing is unresolved: {:?}",
        run.emitted
    );
    assert!(
        run.emitted.contains(&"converge".to_string()),
        "converge ran and resolved the empty outputs: {:?}",
        run.emitted
    );
    assert!(
        run.emitted.contains(&"editor".to_string()),
        "the editor runs after an empty convergence passes: {:?}",
        run.emitted
    );
    assert!(
        run.emitted.contains(&"render_final1".to_string()),
        "the terminal render runs: {:?}",
        run.emitted
    );
    let last = run.rows.last().expect("rows exist");
    assert_eq!(last.node_id, "render_final1");
    assert_eq!(last.output["document_id"], json!("doc-render_final1"));
    let converge_row = run
        .rows
        .iter()
        .find(|row| row.node_id == "converge")
        .expect("converge row");
    assert_eq!(
        converge_row.output["ok"],
        json!(true),
        "empty claim map converges to ok: {}",
        converge_row.output
    );
}

/// @verify=S3a.4 — a refused certification stops the run before the fixer chain and render, so
/// no rendered document id is handed off.
#[test]
fn refused_review_certification_stops_before_render() {
    let run = drive_review(false, None);
    assert_eq!(run.status, RunStatus::Failed, "{:?}", run.emitted);
    assert!(run.emitted.contains(&"certify".to_string()));
    assert!(
        !run.emitted.iter().any(|id| id.starts_with("render")),
        "no render must run after a refused certification: {:?}",
        run.emitted
    );
    assert!(run.render_input.is_none());
    assert!(
        !run.rows.iter().any(|row| row.node_id.starts_with("render")),
        "no render row exists"
    );
}
