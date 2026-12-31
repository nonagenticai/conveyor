//! #1979 variable-N end-to-end proof — the research and review lanes.
//!
//! This slice proves the two variable-length lanes of the blog convergence pipeline, driving
//! each published `Definition` through the scheduler so the engine resolves every step's real
//! `NodeRequest.input`:
//!
//! * **research** (`blog.research`): an 8-item deterministic plan. `blog.research_plan`,
//!   `blog.research_compose` and `blog.dossier_merge` are invoked as the **real actions** against
//!   the ephemeral Postgres harness; the eight researcher agent outputs are **recorded**. The test
//!   asserts each researcher iteration binds only its own item, the composed references flatten in
//!   plan order, the merge writes the dossier document plus its claim/artefact/open-question rows,
//!   and a second identical merge is a no-op.
//! * **review** (`blog.review`): a 6-sentence claim map with 6 unresolved sentences.
//!   `blog.review_plan`, `blog.review_converge`, `blog.review_certify` are the **real actions**;
//!   the `check`/`claim_map` setup outputs and the six verifier + editor agent outputs are
//!   **recorded**. The test asserts 6 verifier iterations, a passing convergence, and exactly one
//!   `blog_review` pass row.
//!
//! * **authoring** (`blog.divergent_authoring`): five framings. `blog.framings_plan`,
//!   `blog.cores_compose`, `blog.check_merge_plan`, `blog.check_shape` and `blog.render` are the
//!   **real actions**; the five writers, the judge and the synthesiser are **recorded** in their
//!   production shape (`{"output": "<model JSON text>"}`). The scheduler drives the whole lane
//!   through `synthesise`, `shape_guard` and `render`, in that order. Publish preparation proves the refusal order
//!   (`publish_not_configured` before the transport) and the idempotent beat→claim evidence write;
//!   a replay proves the article bytes and dossier identity.
//!
//! Where the review definition continues past `certify` into the bounded fix/recheck chain, this
//! test stops after `certify`; that chain is not part of the review-lane convergence proof.

use crate::blog_support;
use crate::support;

use base64::Engine as _;
use conveyor_actions::{ActionError, invoke, registry};
use conveyor_blog::model::Dossier;
use conveyor_blog::slice::claim_ids;
use conveyor_blog::{ArticleSections, ClaimMapResult, ClaimState, FixerRequest, SentenceMapping};
use conveyor_domain::template::{StepOutcome, TemplateCtx};
use conveyor_workflow::blog::{
    DRAFT_BEATS, WORKFLOW_KEY as AUTHORING_KEY, divergent_authoring_definition,
};
use conveyor_workflow::blog_research::{
    WORKFLOW_KEY as RESEARCH_KEY, definition as research_definition,
};
use conveyor_workflow::blog_review::{WORKFLOW_KEY as REVIEW_KEY, review_definition};
use conveyor_workflow::engine::RecordedStep;
use conveyor_workflow::scheduler::{HostResult, Plan, Positions, apply, plan as sched_plan};
use conveyor_workflow::{Engine, RunStatus};
use serde_json::{Value, json};
use uuid::Uuid;

/// The one scheduler tick's template context, `steps` built from the recorded rows (1-based).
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

/// Invoke one action through the real registry and return its `output` value. A refusal fails the
/// test with the action's own code and detail; a non-2xx status fails it with the body.
async fn invoke_action(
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
        "{action} returned {}: {}",
        outcome.status,
        outcome.body
    );
    outcome.body["output"].clone()
}

fn b64(bytes: &[u8]) -> String {
    base64::engine::general_purpose::STANDARD.encode(bytes)
}

/// The arithmetic-free scalar rendering of an rqs list for the outline prompt.
fn rqs_csv(rqs: &[String]) -> String {
    rqs.join(", ")
}

/// Store one captured source document through `documents.create` and return its id.
async fn document(pg: &support::Pg, seeded: &support::Seeded, title: &str, body: &[u8]) -> String {
    let outcome = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        blog_support::request(
            "documents.create",
            seeded.user_id,
            json!({
                "title": title,
                "content_type": "text/plain",
                "content_base64": b64(body),
            }),
        ),
    )
    .await
    .unwrap_or_else(|error| {
        panic!(
            "documents.create refused: {} — {}",
            error.code, error.detail
        )
    });
    assert_eq!(outcome.status, 201, "{}", outcome.body);
    outcome.body["output"]["id"]
        .as_str()
        .expect("document id")
        .to_owned()
}

/// Count rows under the tenant's scoped session. The runtime pool enforces row-level security, so a
/// bare `pg.runtime` query sees nothing; the owner pool with the tenant GUC set reads the tenant's
/// rows.
async fn count_rows(pg: &support::Pg, seeded: &support::Seeded, sql: &'static str) -> i64 {
    let mut tx = conveyor_store::begin_scoped(&pg.owner, seeded.tenant)
        .await
        .expect("begin a tenant-scoped read");
    sqlx::query_scalar(sql)
        .bind(seeded.tenant_id)
        .fetch_one(&mut *tx)
        .await
        .expect("count rows")
}

// ── research lane ────────────────────────────────────────────────────────────────────────────

const RESEARCH_N: usize = 8;

/// The observed shape of the research run.
struct ResearchRun {
    plan_items: Vec<Value>,
    /// `(iteration, resolved researcher user prompt)`, one per researcher agent step.
    researcher_prompts: Vec<(u32, String)>,
    /// The merge node's resolved input (its `research` is the flattened compose output).
    merge_input: Value,
    first_merge: Value,
    /// Node ids the scheduler drove, in order.
    emitted: Vec<String>,
}

/// Drive `blog.research` through the scheduler, invoking the deterministic actions for real and
/// recording the eight researcher agent outputs (one `ResearchRef` per item).
async fn drive_research(pg: &support::Pg, seeded: &support::Seeded) -> ResearchRun {
    let sources: Vec<String> = (1..=RESEARCH_N).map(|i| format!("src-{i}")).collect();
    let rqs: Vec<String> = (1..=RESEARCH_N)
        .map(|i| format!("RQ-{i}:supports"))
        .collect();
    let inputs = json!({
        "slug": "research-pipeline",
        "claim": "The bounded queue sets the pace of the whole line.",
        "rqs": rqs,
        "rqs_text": rqs_csv(&rqs),
        "sources": sources,
        "artefacts": Vec::<String>::new(),
        "series": "origins",
        "audience": "engineering leaders",
        "word_target": 1800,
        "vocabulary": null,
    });

    // One captured source document per plan item; the deterministic plan places sorted source `k`
    // in item `k`, so iteration `k` cites `src-k` and document `doc_ids[k-1]`.
    let mut doc_ids = Vec::with_capacity(RESEARCH_N);
    for k in 1..=RESEARCH_N {
        doc_ids.push(
            document(
                pg,
                seeded,
                &format!("captured source {k}"),
                format!(
                    "Chapter 4. Source {k} sets the pace.\nClaim {}: the bounded queue sets the pace.\n",
                    k - 1
                )
                .as_bytes(),
            )
            .await,
        );
    }

    let definition = research_definition();
    let mut engine = Engine::new(&definition).expect("the research graph starts");
    let run_id = Uuid::now_v7();
    let mut rows: Vec<RecordedStep> = Vec::new();
    let mut emitted = Vec::new();
    let mut plan_items = Vec::new();
    let mut researcher_prompts: Vec<(u32, String)> = Vec::new();
    let mut merge_input = json!(null);
    let mut first_merge = json!(null);

    for _ in 0..512 {
        let c = ctx(run_id, RESEARCH_KEY, &inputs, &rows);
        let positions = Positions::new(&rows);
        let step =
            sched_plan(&definition, &mut engine, run_id, &c, &positions).expect("plans a step");
        match step {
            Plan::Execute(request) => {
                emitted.push(request.node_id.clone());
                let output = match request.node_id.as_str() {
                    "research_plan" => {
                        let output =
                            invoke_action(pg, seeded, "blog.research_plan", request.input.clone())
                                .await;
                        plan_items = output["items"].as_array().cloned().unwrap_or_default();
                        output
                    }
                    "researcher" => {
                        let iteration = request
                            .iteration
                            .expect("a loop-body researcher carries its iteration");
                        let prompt = request.input["messages"][1]["content"]
                            .as_str()
                            .expect("the researcher user prompt")
                            .to_owned();
                        researcher_prompts.push((iteration, prompt));
                        let index = (iteration as usize) - 1;
                        let reference = json!([{
                            "source_id": format!("src-{}", index + 1),
                            "kind": "secondary",
                            "capture": {"document_id": &doc_ids[index]},
                            "claims": [{
                                "text": format!("Claim {index}: the bounded queue sets the pace."),
                                "locator": "ch. 4, pp. 61-74",
                            }],
                            "artefacts": [{
                                "claim": format!("Claim {index}: the bounded queue sets the pace."),
                                "kind": "repo_path",
                                "ref": format!("crates/blog/src/source_{index}.rs"),
                                "date": "2026-12-09",
                            }],
                            "open_questions": [format!("How does source {index} set the pace?")],
                        }]);
                        // A real researcher output is `{"output": "<model JSON text>"}`; compose
                        // parses the string, so record exactly that shape.
                        json!({"output": serde_json::to_string(&reference).expect("json")})
                    }
                    "research_compose" => {
                        invoke_action(pg, seeded, "blog.research_compose", request.input.clone())
                            .await
                    }
                    "merge" => {
                        merge_input = request.input.clone();
                        let output =
                            invoke_action(pg, seeded, "blog.dossier_merge", request.input.clone())
                                .await;
                        if first_merge.is_null() {
                            first_merge = output.clone();
                        }
                        output
                    }
                    "outline" => {
                        // The real merge wrote the dossier TOML; the outline planner binds its
                        // stable claim ids across the beats. Its output is the production agent
                        // shape: `{"output": "<model JSON text>"}`.
                        let toml = first_merge["dossier"]["toml"]
                            .as_str()
                            .expect("the merge output carries the dossier TOML");
                        let dossier = Dossier::parse_toml(toml).expect("the merged dossier parses");
                        let ids = claim_ids(&dossier);
                        assert!(
                            ids.len() >= 7,
                            "seven beats need distinct stable claim ids: {ids:?}"
                        );
                        let outline = json!({
                            "outline": "The seven-beat article outline.",
                            "beat_claims": {
                                "claim": [ids[0]],
                                "classical": [ids[4]],
                                "transfer": [ids[1]],
                                "mechanism": [ids[2]],
                                "evidence": [ids[5]],
                                "frontier": [ids[3]],
                                "action": [ids[6]],
                            }
                        });
                        json!({
                            "output": serde_json::to_string(&outline).expect("outline json"),
                            "turns": 1,
                            "tool_calls": []
                        })
                    }
                    "slices" => {
                        invoke_action(pg, seeded, "blog.beat_slices", request.input.clone()).await
                    }
                    other => panic!("unexpected research node {other}"),
                };
                let row = apply(
                    &definition,
                    &mut engine,
                    &request,
                    HostResult::succeeded(output),
                )
                .expect("applies the research outcome");
                rows.push(row);
            }
            Plan::Recorded(row) => rows.push(row),
            Plan::Finished(status) => {
                assert_eq!(
                    status,
                    conveyor_workflow::RunStatus::Succeeded,
                    "the research run completed"
                );
                return ResearchRun {
                    plan_items,
                    researcher_prompts,
                    merge_input,
                    first_merge,
                    emitted,
                };
            }
            other => panic!("unexpected research plan {other:?}"),
        }
    }
    panic!("the research run did not finish within 512 steps");
}

/// @verify=R07.6/R07.7 — eight research items, real compose + merge, idempotent re-merge.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn research_lane_drives_eight_items_through_real_actions() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;

    let run = drive_research(&pg, &seeded).await;

    // The real plan partitioned into exactly eight items, in deterministic order.
    assert_eq!(
        run.plan_items.len(),
        RESEARCH_N,
        "the plan carries eight items"
    );
    for (index, item) in run.plan_items.iter().enumerate() {
        assert_eq!(item["id"], json!(format!("research-{}", index + 1)));
    }

    // (a) Eight researcher iterations, each bound to only its own item.
    assert_eq!(
        run.researcher_prompts.len(),
        RESEARCH_N,
        "one researcher row per plan item"
    );
    for (iteration, prompt) in &run.researcher_prompts {
        let item = &run.plan_items[(*iteration as usize) - 1];
        let question = item["question"].as_str().expect("item question");
        assert!(
            prompt.contains(question),
            "iteration {iteration} carries its own question {question:?}"
        );
        let own: Vec<&str> = item["source_ids"]
            .as_array()
            .expect("item source ids")
            .iter()
            .filter_map(Value::as_str)
            .collect();
        for id in &own {
            assert!(
                prompt.contains(id),
                "iteration {iteration} carries its own source {id}"
            );
        }
        for other in &run.plan_items {
            if other["id"] == item["id"] {
                continue;
            }
            let other_question = other["question"].as_str().expect("other question");
            assert!(
                !prompt.contains(other_question),
                "iteration {iteration} leaks another item's question"
            );
            for id in other["source_ids"].as_array().expect("other ids") {
                let id = id.as_str().expect("source id");
                assert!(
                    !prompt.contains(id),
                    "iteration {iteration} leaks another item's source {id}"
                );
            }
        }
    }

    // (b) The composed references flatten in plan order, and the merge received that array.
    let research = run.merge_input["research"]
        .as_array()
        .expect("the merge input's research is the composed array");
    assert_eq!(research.len(), RESEARCH_N, "eight references compose");
    for (index, reference) in research.iter().enumerate() {
        assert_eq!(
            reference["source_id"],
            json!(format!("src-{}", index + 1)),
            "reference {index} keeps plan order"
        );
    }

    // (c) The merge wrote the dossier document and its evidence rows.
    let dossier = &run.first_merge["dossier"];
    Uuid::parse_str(
        dossier["document_id"]
            .as_str()
            .expect("dossier document id"),
    )
    .expect("the merge stored a real tenant document");
    assert_eq!(
        run.first_merge["stats"]["sources"],
        json!(RESEARCH_N),
        "eight sources in the dossier"
    );
    assert_eq!(
        run.first_merge["stats"]["claims"],
        json!(RESEARCH_N),
        "one claim per source"
    );

    let claims = count_rows(
        &pg,
        &seeded,
        "SELECT count(*) FROM blog_claim WHERE tenant_id = $1",
    )
    .await;
    let artefacts = count_rows(
        &pg,
        &seeded,
        "SELECT count(*) FROM blog_artefact WHERE tenant_id = $1",
    )
    .await;
    let open_questions = count_rows(
        &pg,
        &seeded,
        "SELECT count(*) FROM blog_open_question WHERE tenant_id = $1",
    )
    .await;
    // Each typed `ResearchRef` carries one artefact and one open question, so both families are
    // written as non-zero rows agreeing with what the merge reported.
    assert_eq!(claims, run.first_merge["stats"]["claims"].as_i64().unwrap());
    assert_eq!(
        artefacts,
        run.first_merge["stats"]["artefacts"].as_i64().unwrap()
    );
    assert_eq!(
        open_questions,
        run.first_merge["stats"]["open_questions"].as_i64().unwrap()
    );
    assert_eq!(claims, RESEARCH_N as i64, "the eight claim rows exist");
    assert_eq!(
        artefacts, RESEARCH_N as i64,
        "one artefact row per research item"
    );
    assert_eq!(
        open_questions, RESEARCH_N as i64,
        "one open-question row per research item"
    );

    // The engine drove the whole research graph, including the one merge after the loop.
    for node in ["research_plan", "research_compose", "merge"] {
        assert!(
            run.emitted.contains(&node.to_string()),
            "the engine drove {node}"
        );
    }

    // (d) A second identical merge is a no-op: same content-addressed document, same rows.
    let second = invoke_action(&pg, &seeded, "blog.dossier_merge", run.merge_input.clone()).await;
    assert_eq!(
        second["dossier"]["document_id"], run.first_merge["dossier"]["document_id"],
        "a repeat merge returns the same content-addressed document"
    );
    assert_eq!(
        second["dossier"]["sha256"], run.first_merge["dossier"]["sha256"],
        "a repeat merge is byte-identical"
    );
    let claims_after = count_rows(
        &pg,
        &seeded,
        "SELECT count(*) FROM blog_claim WHERE tenant_id = $1",
    )
    .await;
    assert_eq!(
        claims_after, claims,
        "a repeat merge inserts no new claim rows"
    );
}

// ── review lane ─────────────────────────────────────────────────────────────────────────────

const REVIEW_N: usize = 6;

const REVIEW_DOSSIER: &str = r#"
[meta]
slug = "variable-review"
title = "Variable review"

[[source]]
id = "src-1"

[[source.claim]]
text = "A bounded queue sets the pace of the whole line."
sections = "ch. 4"
"#;

/// The dossier `blog.review` checks against for the seeded review chain: it matches the rendered
/// review contract (slug, `msp-5`, the manifest's RQ) and is merged through `blog.dossier_merge`
/// so the real `blog.check` ledger rows exist, as they do in the production article run.
const SEEDED_REVIEW_DOSSIER: &str = r#"
[meta]
slug = "seeded-review"
title = "Variable review"
rqs = ["RQ-1:supports"]

[[source]]
id = "msp-5"

[[source.claim]]
text = "A bounded queue sets the pace of the whole line."
chapters = "ch. 4"
pages = "pp. 1-2"
"#;

fn unresolved_sentence(index: usize) -> Value {
    json!({
        "text": format!("Sentence {} states a fact about the bounded queue.", index + 1),
        "state": "unresolved",
        "candidates": [{
            "kind": "artefact",
            "id": format!("c{:012}", index + 1),
            "text": format!("Artefact text {}", index + 1),
            "date": "2026-12-01",
        }],
    })
}

/// The observed shape of the review run.
struct ReviewRun {
    plan_items: Vec<Value>,
    verifier_prompts: Vec<(u32, String)>,
    convergence: Value,
    certified: Value,
    emitted: Vec<String>,
}

/// Drive `blog.review` through the scheduler to `certify`. `review_plan`, `review_converge` and
/// `review_certify` are real actions; `check`/`claim_map` and the verifier/editor agents are
/// recorded.
async fn drive_review(pg: &support::Pg, seeded: &support::Seeded) -> ReviewRun {
    let writer_run = Uuid::now_v7().to_string();
    let run_id = Uuid::now_v7();

    let sentences: Vec<Value> = (0..REVIEW_N).map(unresolved_sentence).collect();
    let slice_claim_ids: Vec<String> = (0..REVIEW_N).map(|i| format!("c{:012}", i + 1)).collect();
    // The claim map is a recorded setup fixture: this slice proves the review convergence, not
    // the article-to-dossier join, so it starts from six unresolved sentences.
    let claim_map_output = json!({
        "slug": "variable-review",
        "sentences": sentences,
        "slice_claim_ids": slice_claim_ids,
        "verbatim_claims": "none",
    });
    let check_output = json!({
        "evidence": {"first_40_words": "The bounded queue sets the pace of the whole line."},
    });

    let inputs = json!({
        "vocabulary": "",
        "article": {
            "slug": "variable-review",
            "source": "The bounded queue sets the pace of the whole line.",
            "og_cards": ["blog-variable-review"],
            "dossier_present": true
        },
        "slug": "variable-review",
        "body": "The bounded queue sets the pace of the whole line.",
        "dossier_toml": REVIEW_DOSSIER,
        "writer_run": writer_run,
        "failing_beat": "transfer",
        "dossier_slice": "",
        "sections": [{"id": "claim", "text": "The bounded queue sets the pace."}],
        "contract": {
            "sources": "msp-5",
            "evidence": "measured",
            "rqs": "RQ-1:supports",
            "published": "2026-12-09"
        },
    });

    let definition = review_definition();
    let mut engine = Engine::new(&definition).expect("the review graph starts");
    let mut rows: Vec<RecordedStep> = Vec::new();
    let mut emitted = Vec::new();
    let mut plan_items = Vec::new();
    let mut verifier_prompts: Vec<(u32, String)> = Vec::new();
    let mut convergence = json!(null);
    let mut certified = json!(null);

    for _ in 0..256 {
        let c = ctx(run_id, REVIEW_KEY, &inputs, &rows);
        let positions = Positions::new(&rows);
        let step = sched_plan(&definition, &mut engine, run_id, &c, &positions)
            .expect("plans a review step");
        match step {
            Plan::Execute(request) => {
                emitted.push(request.node_id.clone());
                let output = match request.node_id.as_str() {
                    "check" => check_output.clone(),
                    "claim_map" => claim_map_output.clone(),
                    "review_plan" => {
                        let output =
                            invoke_action(pg, seeded, "blog.review_plan", request.input.clone())
                                .await;
                        plan_items = output["items"].as_array().cloned().unwrap_or_default();
                        output
                    }
                    "verify" => {
                        let iteration = request
                            .iteration
                            .expect("a loop-body verifier carries its iteration");
                        let prompt = request.input["messages"][1]["content"]
                            .as_str()
                            .expect("the verifier user prompt")
                            .to_owned();
                        verifier_prompts.push((iteration, prompt));
                        // A real verifier output is `{"output": "<JSON verdict object>"}`.
                        let verdict = json!({
                            "sentence": format!(
                                "Sentence {iteration} states a fact about the bounded queue."
                            ),
                            "verdict": "pass",
                            "reason": "a dated artefact supports the sentence",
                            "artefact": format!("c{:012}", iteration),
                        });
                        json!({"output": serde_json::to_string(&verdict).expect("json")})
                    }
                    "converge" => {
                        let output = invoke_action(
                            pg,
                            seeded,
                            "blog.review_converge",
                            request.input.clone(),
                        )
                        .await;
                        convergence = output.clone();
                        output
                    }
                    "editor" => json!({"output": {
                        "row": "transfer",
                        "verdict": "pass",
                        "quote": "Sentence 1 states a fact about the bounded queue.",
                        "reason": "the transfer row is met",
                    }}),
                    "certify" => {
                        let output =
                            invoke_action(pg, seeded, "blog.review_certify", request.input.clone())
                                .await;
                        certified = output.clone();
                        let row = apply(
                            &definition,
                            &mut engine,
                            &request,
                            HostResult::succeeded(output),
                        )
                        .expect("applies the certify outcome");
                        rows.push(row);
                        // The review convergence proof ends at certify; the bounded fix/recheck
                        // chain is a separate concern (the next slice).
                        return ReviewRun {
                            plan_items,
                            verifier_prompts,
                            convergence,
                            certified,
                            emitted,
                        };
                    }
                    other => panic!("unexpected review node {other}"),
                };
                let row = apply(
                    &definition,
                    &mut engine,
                    &request,
                    HostResult::succeeded(output),
                )
                .expect("applies the review outcome");
                rows.push(row);
            }
            Plan::Recorded(row) => {
                if row.node_id == "review.ok" {
                    assert_eq!(
                        row.output,
                        json!(true),
                        "the plan routes into the sentence loop"
                    );
                }
                rows.push(row);
            }
            Plan::Finished(status) => panic!("the review run finished before certify: {status:?}"),
            other => panic!("unexpected review plan {other:?}"),
        }
    }
    panic!("the review run did not reach certify within 256 steps");
}

/// @verify=R08.2/R09.7 — six verifier iterations, a passing convergence, one pass row.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn review_lane_drives_six_verifiers_through_real_actions() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;

    let run = drive_review(&pg, &seeded).await;

    // The real review plan bound the six unresolved sentences into six items.
    assert_eq!(run.plan_items.len(), REVIEW_N, "six verifier items");

    // (a) Six verifier iterations, each bound to only its own sentence and candidates.
    assert_eq!(
        run.verifier_prompts.len(),
        REVIEW_N,
        "one verifier row per unresolved sentence"
    );
    for (iteration, prompt) in &run.verifier_prompts {
        let item = &run.plan_items[(*iteration as usize) - 1];
        let text = item["text"].as_str().expect("item text");
        assert!(
            prompt.contains(text),
            "iteration {iteration} carries its own sentence"
        );
        assert!(
            prompt.contains("Artefact text"),
            "iteration {iteration} carries its own candidates"
        );
    }

    // (b) The real convergence passed over all six verdicts.
    assert_eq!(
        run.convergence["ok"],
        json!(true),
        "the fact gate converged"
    );
    assert_eq!(run.convergence["resolved"], json!(REVIEW_N), "six resolved");
    assert_eq!(
        run.convergence["failing"].as_array().map(Vec::len),
        Some(0),
        "no sentence failed"
    );

    // (c) The real certify accepted and wrote exactly one pass row.
    assert_eq!(run.certified["accepted"], json!(true), "the review passed");
    assert_eq!(run.certified["publication_state"], json!("pass"));
    assert!(run.emitted.contains(&"certify".to_string()));

    let pass_rows = count_rows(
        &pg,
        &seeded,
        "SELECT count(*) FROM blog_review WHERE tenant_id = $1 AND verdict = 'pass'",
    )
    .await;
    assert_eq!(pass_rows, 1, "certify wrote exactly one pass row");
}

// ── review re-check chain on the seeded graph ────────────────────────────────────────────────

/// Parse the seeded `blog.review` workflow from `seed/processes/workflows/catalogue.yaml`.
fn seeded_review_definition() -> conveyor_workflow::Definition {
    #[derive(serde::Deserialize)]
    struct Envelope {
        workflows: Vec<Spec>,
    }
    #[derive(serde::Deserialize)]
    struct Spec {
        key: String,
        definition: conveyor_workflow::Definition,
    }
    let path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../seed/processes/workflows/catalogue.yaml");
    let raw = std::fs::read_to_string(&path).expect("read the workflow seed");
    let envelope: Envelope = serde_saphyr::from_str(&raw).expect("the catalogue parses");
    envelope
        .workflows
        .into_iter()
        .find(|spec| spec.key == REVIEW_KEY)
        .expect("blog.review is seeded")
        .definition
}

/// The repeating filler sentence (7 words) that keeps the rendered review fixture inside the
/// pinned `research` series word band (1000–1800) on every attempt: the fixer replaces only the
/// `transfer` beat, so the other six beats carry the padding.
const FILLER: &str = "The queue bounds the work in flight.";

/// The citation the simulated fixer adds to the passing attempt; it is the one source the review
/// contract declares (`sources: msp-5`).
const REVIEW_CITE_SUFFIX: &str = " It cites {{cite:msp-5, ch. 4, pp. 1-2}}.";

fn review_fill(times: usize) -> String {
    std::iter::repeat_n(FILLER, times)
        .collect::<Vec<_>>()
        .join(" ")
}

/// The review article's initial sections: the claim equals the contract claim and the seven
/// beats are in order. Only `transfer` changes during the fix loop, and the padding keeps the
/// rendered visible word count inside the pinned research band at every attempt.
fn review_sections() -> ArticleSections {
    let mut beats = std::collections::BTreeMap::new();
    for beat in DRAFT_BEATS {
        let text = match beat {
            "claim" => format!("{CLAIM} {}", review_fill(30)),
            "transfer" => "the transfer beat".to_owned(),
            _ => review_fill(31),
        };
        beats.insert(beat.to_owned(), text);
    }
    ArticleSections {
        order: DRAFT_BEATS.iter().map(|beat| (*beat).to_owned()).collect(),
        beats,
    }
}

/// A clean authored article: the same seven padded beats, with the declared source cited in the
/// `evidence` beat so the real `blog.check` passes on the authored draft.
fn review_clean_sections() -> ArticleSections {
    let mut sections = review_sections();
    let evidence = sections
        .beats
        .get("evidence")
        .cloned()
        .expect("the evidence beat exists");
    sections.beats.insert(
        "evidence".to_owned(),
        format!("{evidence}{REVIEW_CITE_SUFFIX}"),
    );
    sections
}

/// The `blog.render` draft for an `ArticleSections` value and the fixture's questions.
fn review_draft(sections: &ArticleSections) -> Value {
    json!({
        "sections": sections
            .order
            .iter()
            .map(|id| json!({"id": id, "text": sections.beats.get(id).cloned().unwrap_or_default()}))
            .collect::<Vec<_>>(),
        "questions": review_questions(),
    })
}

fn review_questions() -> Value {
    json!([
        {"question": "Why a queue?", "answer": "It bounds the work in flight."},
        {"question": "What breaks it?", "answer": "An unbounded producer."},
        {"question": "How is it measured?", "answer": "By queue depth and wait time."}
    ])
}

const HOMEPAGE_TAXONOMY: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../docs/blog/fixtures/homepage/taxonomy-pinned.json"
));
const HOMEPAGE_ROLE_MAP: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../docs/blog/fixtures/homepage/role-map.md"
));
const HOMEPAGE_RESEARCH_QUESTIONS: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../docs/blog/fixtures/homepage/research-questions.md"
));
const HOMEPAGE_SOURCES: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../docs/blog/fixtures/homepage/sources.toml"
));
const HOMEPAGE_BUILD_PY: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../docs/blog/fixtures/homepage/build.py"
));

/// The pinned homepage vocabulary the real `blog.check` judges the rendered fixture against; no
/// synthetic id sets — the checker's own taxonomy, role map, RQ register and source registry.
fn review_vocabulary() -> Value {
    let input = conveyor_blog::VocabularyInput {
        content_ref: "e181075b3bc3b1cce6c9fdb9193610d8a51f4afd".to_owned(),
        taxonomy_json: HOMEPAGE_TAXONOMY.to_owned(),
        role_map_md: HOMEPAGE_ROLE_MAP.to_owned(),
        research_questions_md: HOMEPAGE_RESEARCH_QUESTIONS.to_owned(),
        sources_toml: HOMEPAGE_SOURCES.to_owned(),
        build_py: HOMEPAGE_BUILD_PY.to_owned(),
    };
    serde_json::to_value(
        conveyor_blog::load_vocabulary(&input).expect("the pinned vocabulary loads"),
    )
    .expect("the vocabulary serialises")
}

/// The render contract for the seeded review fixture, valid against the pinned vocabulary for
/// slug `seeded-review`: series `research` (word band 1000–1800), one declared source (`msp-5`),
/// the article's own dossier path and the declared OG card `blog-seeded-review`.
fn review_contract() -> Value {
    json!({
        "title": "The Bounded Queue",
        "description": "x".repeat(120),
        "claim": CLAIM,
        "series": "research",
        "audience": "leader",
        "roles": "principal-admin:primary",
        "topics": "throughput, determinism",
        "rqs": "RQ-1:supports",
        "evidence": "measured",
        "sources": "msp-5",
        "research": "research/seeded-review.toml",
        "published": "2026-12-09",
        "updated": "2026-12-09",
        "og_slug": "blog-seeded-review",
        "share_text": "A bounded queue sets the pace of the whole line and bounds the work in flight. #throughput"
    })
}

/// One production-shaped editor verdict.
fn editor_verdict(row: &str, verdict: &str, quote: &str, reason: &str) -> Value {
    json!({
        "row": row,
        "verdict": verdict,
        "quote": quote,
        "reason": reason
    })
}

fn editor_pass() -> Value {
    editor_verdict(
        "transfer",
        "pass",
        "The bounded queue sets the pace of the whole line.",
        "rows 3, 6 and 12 are met",
    )
}

fn editor_fail(row: &str, quote: &str) -> Value {
    editor_verdict(row, "fail", quote, "the judged row is not met")
}

fn editor_unverifiable() -> Value {
    editor_verdict(
        "transfer",
        "unverifiable",
        "The bounded queue sets the pace of the whole line.",
        "the evidence cannot settle the row",
    )
}

/// The per-beat slice document body stored for the review fixture: one small dossier per beat.
fn review_beat_slice_body(beat: &str) -> String {
    format!(
        "[meta]\nslug = \"seeded-review\"\ntitle = \"slice {beat}\"\n\n[[source]]\nid = \"msp-5\"\n\n[[source.claim]]\ntext = \"the {beat} slice claim\"\nchapters = \"ch. 4\"\n"
    )
}

/// The live B-023 source and the citation marker the simulated fixer adds: a book source whose
/// dossier claim is a captured secondary source (`§2 The stream`).
const LIVE_SOURCE: &str = "imai-gemba-kaizen";
const LIVE_CITE_SUFFIX: &str = " It cites {{cite:imai-gemba-kaizen, §2 The stream}}.";

/// The merged dossier the live B-023 review checked: `imai-gemba-kaizen` carries a `kind =
/// "secondary"` claim captured from the published secondary source (`§2 The stream`).
const LIVE_REVIEW_DOSSIER: &str = r#"
[meta]
slug = "seeded-review"
title = "Variable review"
rqs = ["RQ-1:supports"]

[[source]]
id = "imai-gemba-kaizen"

[[source.claim]]
text = "The stream publishes presence events on every run transition."
kind = "secondary"
sections = "§2 The stream"
url = "https://www.lean.org/lexicon-terms/visual-management/"
"#;

/// The per-beat slice for the live citation fixture: the evidence slice carries the captured
/// secondary claim and source id the fixer must cite.
fn live_review_beat_slice_body(beat: &str) -> String {
    format!(
        "[meta]\nslug = \"seeded-review\"\ntitle = \"slice {beat}\"\n\n[[source]]\nid = \"imai-gemba-kaizen\"\n\n[[source.claim]]\ntext = \"The stream publishes presence events on every run transition.\"\nkind = \"secondary\"\nsections = \"§2 The stream\"\nurl = \"https://www.lean.org/lexicon-terms/visual-management/\"\n"
    )
}

/// The live B-023 authored sections: an uncited article with internal `{{claim:…}}` markers and
/// the manifest source `imai-gemba-kaizen` declared in the contract.
fn live_review_sections() -> ArticleSections {
    let mut sections = review_sections();
    let evidence = sections
        .beats
        .get("evidence")
        .cloned()
        .expect("the evidence beat exists");
    sections.beats.insert(
        "evidence".to_owned(),
        format!(
            "The stream publishes presence events on every run transition. {{{{claim:c55c7c48a7a5c}}}} {evidence}"
        ),
    );
    sections
}

/// The render contract for the live citation fixture: same vocabulary-valid shape as
/// `review_contract`, declaring `sources: imai-gemba-kaizen`.
fn live_review_contract() -> Value {
    let mut contract = review_contract();
    contract["sources"] = json!(LIVE_SOURCE);
    contract
}

/// One seeded review fixture variant: the contract, merged dossier, per-beat slice body and the
/// citation suffix the simulated fixer appends on `check_cite_at`.
struct SeededReviewVariant {
    contract: Value,
    dossier: &'static str,
    beat_slice_body: fn(&str) -> String,
    cite_suffix: &'static str,
}

impl Default for SeededReviewVariant {
    fn default() -> Self {
        Self {
            contract: review_contract(),
            dossier: SEEDED_REVIEW_DOSSIER,
            beat_slice_body: review_beat_slice_body,
            cite_suffix: REVIEW_CITE_SUFFIX,
        }
    }
}

impl SeededReviewVariant {
    fn live() -> Self {
        Self {
            contract: live_review_contract(),
            dossier: LIVE_REVIEW_DOSSIER,
            beat_slice_body: live_review_beat_slice_body,
            cite_suffix: LIVE_CITE_SUFFIX,
        }
    }
}

struct SeededReviewRun {
    emitted: Vec<String>,
    rows: Vec<RecordedStep>,
    status: RunStatus,
    refusal: Option<ActionError>,
    render_inputs: std::collections::BTreeMap<String, Value>,
    render_outputs: std::collections::BTreeMap<String, Value>,
    check_inputs: std::collections::BTreeMap<String, Value>,
    recheck_inputs: std::collections::BTreeMap<String, Value>,
    editor_inputs: std::collections::BTreeMap<String, Value>,
    fix_inputs: std::collections::BTreeMap<String, Value>,
    apply_inputs: std::collections::BTreeMap<String, Value>,
}

/// Drive the **seeded** `blog.review` graph through the engine. `blog.check`, `blog.review_target`,
/// `blog.review_fix`, `blog.render`, `blog.review_recheck`, `blog.review_certify` and
/// `blog.split_refuse` are the real actions; the agents are a fake inference returning
/// production-shaped JSON text. `sections` is the authored draft; `initial_editor` is the
/// pre-fix verdict; `attempt_editors` are the fresh post-fix editor verdicts for attempts 1..3.
/// `check_cite_at` names the attempt whose fixer adds the contract's one declared citation (so the
/// real checker passes there); all other attempts leave the article uncited.
async fn drive_seeded_review(
    pg: &support::Pg,
    seeded: &support::Seeded,
    sections: ArticleSections,
    initial_editor: Value,
    attempt_editors: [Value; 3],
    check_cite_at: Option<u32>,
) -> SeededReviewRun {
    drive_seeded_review_variant(
        pg,
        seeded,
        sections,
        initial_editor,
        attempt_editors,
        check_cite_at,
        SeededReviewVariant::default(),
    )
    .await
}

async fn drive_seeded_review_variant(
    pg: &support::Pg,
    seeded: &support::Seeded,
    sections: ArticleSections,
    initial_editor: Value,
    attempt_editors: [Value; 3],
    check_cite_at: Option<u32>,
    variant: SeededReviewVariant,
) -> SeededReviewRun {
    let definition = seeded_review_definition();
    let run_id = Uuid::now_v7();
    // A non-UUID authoring run id: the review's rejected outcome records no run parent when the
    // authoring run is not a row in this harness (the real article run names a UUID row).
    let writer_run = "seeded-review-writer".to_owned();
    let initial_sections = sections;
    // The per-beat slice documents the research child hands over (body text, as `store_slice`
    // writes them — never object-store bytes the fixer target could not read as TOML).
    let mut beat_slices = std::collections::BTreeMap::new();
    for beat in DRAFT_BEATS {
        let body = (variant.beat_slice_body)(beat);
        let outcome = invoke(
            &pg.runtime,
            registry(),
            seeded.tenant,
            blog_support::request(
                "documents.compose",
                seeded.user_id,
                json!({"title": format!("slice {beat}"), "body": body}),
            ),
        )
        .await
        .unwrap_or_else(|error| {
            panic!(
                "documents.compose refused: {} — {}",
                error.code, error.detail
            )
        });
        assert_eq!(outcome.status, 201, "{}", outcome.body);
        let document_id = outcome.body["output"]["id"]
            .as_str()
            .expect("document id")
            .to_owned();
        beat_slices.insert(beat.to_owned(), document_id);
    }
    // The initial article the review starts from is a real render of the fixture sections; its
    // `blog.check` run is real too.
    let initial = invoke_action(
        pg,
        seeded,
        "blog.render",
        json!({
            "contract": variant.contract.clone(),
            "draft": review_draft(&initial_sections),
        }),
    )
    .await;
    let initial_html = initial["html"]
        .as_str()
        .expect("the initial render carries html")
        .to_owned();
    // The review checks the merged dossier rows, as in production: merge the fixture dossier
    // first and hand the canonical TOML to the run.
    let merged = invoke_action(
        pg,
        seeded,
        "blog.dossier_merge",
        json!({ "documents": [{ "toml": variant.dossier }] }),
    )
    .await;
    let dossier_toml = merged["dossier"]["toml"]
        .as_str()
        .expect("the merged dossier TOML")
        .to_owned();
    let inputs = json!({
        "vocabulary": review_vocabulary(),
        "article": {
            "slug": "seeded-review",
            "source": initial_html,
            "og_cards": ["blog-seeded-review"],
            "dossier_present": true
        },
        "slug": "seeded-review",
        "body": "The bounded queue sets the pace of the whole line.",
        "dossier_toml": dossier_toml,
        "beat_slices": beat_slices,
        "writer_run": writer_run,
        "sections": initial_sections,
        "contract": variant.contract,
        "questions": review_questions(),
    });

    // One unresolved sentence so the sentence loop runs one iteration (a zero-item loop has no
    // `loops.sentences.outputs` binding), and the real convergence sees its passing verdict.
    let claim_map = ClaimMapResult {
        slug: "seeded-review".to_owned(),
        sentences: vec![SentenceMapping {
            text: "The bounded queue sets the pace of the whole line.".to_owned(),
            state: ClaimState::Unresolved,
            claim_id: None,
            artefact: None,
            candidates: Vec::new(),
            reason: None,
        }],
        slice_claim_ids: vec!["c000000000001".to_owned()],
        verbatim_claims: "none".to_owned(),
    };
    let claim_map_value = serde_json::to_value(&claim_map).expect("claim map serialises");

    let mut engine = Engine::new(&definition).expect("the seeded review graph starts");
    let mut rows: Vec<RecordedStep> = Vec::new();
    let mut emitted: Vec<String> = Vec::new();
    let mut refusal: Option<ActionError> = None;
    let mut render_inputs = std::collections::BTreeMap::new();
    let mut render_outputs = std::collections::BTreeMap::new();
    let mut check_inputs = std::collections::BTreeMap::new();
    let mut recheck_inputs = std::collections::BTreeMap::new();
    let mut editor_inputs = std::collections::BTreeMap::new();
    let mut fix_inputs = std::collections::BTreeMap::new();
    let mut apply_inputs = std::collections::BTreeMap::new();

    for _ in 0..512 {
        let c = ctx(run_id, REVIEW_KEY, &inputs, &rows);
        let positions = Positions::new(&rows);
        let step = sched_plan(&definition, &mut engine, run_id, &c, &positions)
            .expect("plans a seeded review step");
        match step {
            Plan::Execute(request) => {
                emitted.push(request.node_id.clone());
                let result = match request.node_id.as_str() {
                    "check" => HostResult::succeeded(
                        invoke_action(pg, seeded, "blog.check", request.input.clone()).await,
                    ),
                    id if id == "claim_map" || id.starts_with("claim_map") => {
                        HostResult::succeeded(claim_map_value.clone())
                    }
                    id if id == "review_plan" || id.starts_with("review_plan") => {
                        HostResult::succeeded(
                            invoke_action(pg, seeded, "blog.review_plan", request.input.clone())
                                .await,
                        )
                    }
                    id if id == "converge" || id.starts_with("converge") => HostResult::succeeded(
                        invoke_action(pg, seeded, "blog.review_converge", request.input.clone())
                            .await,
                    ),
                    id if id == "verify" || id.starts_with("verify") => {
                        let verdict = json!({
                            "sentence": "The bounded queue sets the pace of the whole line.",
                            "verdict": "pass",
                            "reason": "a dated artefact supports it",
                            "artefact": null
                        });
                        HostResult::succeeded(json!({
                            "output": serde_json::to_string(&verdict).expect("verdict json"),
                            "turns": 1,
                            "tool_calls": []
                        }))
                    }
                    "editor" => {
                        editor_inputs.insert("editor".to_owned(), request.input.clone());
                        HostResult::succeeded(json!({
                            "output": serde_json::to_string(&initial_editor).expect("editor json"),
                            "turns": 1,
                            "tool_calls": []
                        }))
                    }
                    id if id.starts_with("editor") => {
                        editor_inputs.insert(id.to_owned(), request.input.clone());
                        let attempt: usize = id
                            .trim_start_matches("editor")
                            .parse()
                            .expect("editorN names its attempt");
                        HostResult::succeeded(json!({
                            "output": serde_json::to_string(&attempt_editors[attempt - 1])
                                .expect("editor json"),
                            "turns": 1,
                            "tool_calls": []
                        }))
                    }
                    "certify" => {
                        let output =
                            invoke_action(pg, seeded, "blog.review_certify", request.input.clone())
                                .await;
                        HostResult::succeeded(output)
                    }
                    id if id.starts_with("certify_final") => {
                        let output =
                            invoke_action(pg, seeded, "blog.review_certify", request.input.clone())
                                .await;
                        HostResult::succeeded(output)
                    }
                    id if id.starts_with("target") => HostResult::succeeded(
                        invoke_action(pg, seeded, "blog.review_target", request.input.clone())
                            .await,
                    ),
                    id if id.starts_with("fix") => {
                        fix_inputs.insert(id.to_owned(), request.input.clone());
                        let attempt: u32 = id
                            .trim_start_matches("fix")
                            .parse()
                            .expect("fixN names its attempt");
                        let prompt = request.input["messages"][1]["content"]
                            .as_str()
                            .expect("the fixer user prompt");
                        let beat = prompt
                            .split_once("Failing beat: ")
                            .and_then(|(_, rest)| rest.split_once(". Current beat text:"))
                            .map(|(beat, _)| beat.trim().to_owned())
                            .expect("the fixer prompt names the derived failing beat");
                        let mut replacement =
                            format!("The {beat} beat fixed at attempt {attempt}.");
                        if check_cite_at == Some(attempt) {
                            replacement.push_str(variant.cite_suffix);
                        }
                        let fixer = FixerRequest {
                            failing_beat: beat,
                            replacement,
                            slice_claim_ids: vec!["c000000000001".to_owned()],
                        };
                        HostResult::succeeded(json!({
                            "output": serde_json::to_string(&fixer).expect("fixer json"),
                            "turns": 1,
                            "tool_calls": []
                        }))
                    }
                    id if id.starts_with("apply") => {
                        apply_inputs.insert(id.to_owned(), request.input.clone());
                        HostResult::succeeded(
                            invoke_action(pg, seeded, "blog.review_fix", request.input.clone())
                                .await,
                        )
                    }
                    id if id.starts_with("render") => {
                        let output =
                            invoke_action(pg, seeded, "blog.render", request.input.clone()).await;
                        render_inputs.insert(id.to_owned(), request.input.clone());
                        render_outputs.insert(id.to_owned(), output.clone());
                        HostResult::succeeded(output)
                    }
                    id if id.starts_with("check") => {
                        check_inputs.insert(id.to_owned(), request.input.clone());
                        HostResult::succeeded(
                            invoke_action(pg, seeded, "blog.check", request.input.clone()).await,
                        )
                    }
                    id if id.starts_with("recheck") => {
                        recheck_inputs.insert(id.to_owned(), request.input.clone());
                        HostResult::succeeded(
                            invoke_action(pg, seeded, "blog.review_recheck", request.input.clone())
                                .await,
                        )
                    }
                    id if id.starts_with("terminal_refuse")
                        || id.starts_with("split_refuse")
                        || matches!(id, "unaccepted_refuse" | "convergence_refuse") =>
                    {
                        match invoke(
                            &pg.runtime,
                            registry(),
                            seeded.tenant,
                            blog_support::request(
                                "blog.split_refuse",
                                seeded.user_id,
                                request.input.clone(),
                            ),
                        )
                        .await
                        {
                            Ok(outcome) => panic!(
                                "{id} refused the review but answered {}: {}",
                                outcome.status, outcome.body
                            ),
                            Err(error) => {
                                let class = error.code.to_owned();
                                refusal = Some(error);
                                HostResult::refused(class)
                            }
                        }
                    }
                    "clean" | "fixable" => {
                        let value = nodes_condition_value(&definition, &request, &c)
                            .expect("condition evaluates");
                        HostResult::succeeded(json!(value))
                    }
                    other => panic!("unexpected seeded review node {other}"),
                };
                let row = apply(&definition, &mut engine, &request, result)
                    .expect("applies the seeded review outcome");
                rows.push(row);
            }
            Plan::Recorded(row) => rows.push(row),
            Plan::Finished(status) => {
                return SeededReviewRun {
                    emitted,
                    rows,
                    status,
                    refusal,
                    render_inputs,
                    render_outputs,
                    check_inputs,
                    recheck_inputs,
                    editor_inputs,
                    fix_inputs,
                    apply_inputs,
                };
            }
            other => panic!("unexpected seeded review plan {other:?}"),
        }
    }
    panic!("the seeded review run did not finish within 512 steps");
}

/// Evaluate a condition node's predicate against the current context (the scheduler records
/// condition rows in-process; the host needs the same boolean for its simulator).
fn nodes_condition_value(
    definition: &conveyor_workflow::Definition,
    request: &conveyor_workflow::scheduler::NodeRequest,
    ctx: &TemplateCtx,
) -> Option<bool> {
    let node = definition.node(&request.node_id)?;
    conveyor_workflow::nodes::evaluate(node, ctx).ok()
}

fn fix_prompt(input: &Value) -> String {
    input["messages"][1]["content"]
        .as_str()
        .expect("the agent user prompt")
        .to_owned()
}

/// (a) A clean article (real `blog.check` ok + editor pass) renders immediately at `render_clean`
/// with zero fixer, target or re-check runs.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn seeded_review_clean_article_renders_without_any_fixer() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-seeded-review-clean", "alice", "Alice").await;
    let run = drive_seeded_review(
        &pg,
        &seeded,
        review_clean_sections(),
        editor_pass(),
        [editor_pass(), editor_pass(), editor_pass()],
        None,
    )
    .await;

    assert_eq!(run.status, RunStatus::Succeeded, "{:?}", run.emitted);
    assert!(run.refusal.is_none(), "{:?}", run.refusal);
    for ran in ["editor", "certify", "render_clean"] {
        assert!(
            run.emitted.contains(&ran.to_string()),
            "the clean path runs {ran}: {:?}",
            run.emitted
        );
    }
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
            !run.emitted.contains(&skipped.to_string()),
            "a clean article never runs {skipped}: {:?}",
            run.emitted
        );
    }
    let check_row = run
        .rows
        .iter()
        .find(|row| row.node_id == "check")
        .expect("the initial check ran");
    assert_eq!(
        check_row.output["ok"],
        json!(true),
        "the authored fixture is clean: {}",
        check_row.output
    );
    let last = run.rows.last().expect("rows exist");
    assert_eq!(last.node_id, "render_clean");
    assert!(last.output["document_id"].is_string(), "{}", last.output);
    assert_eq!(
        run.render_inputs["render_clean"]["draft"]["sections"][2]["text"],
        json!("the transfer beat"),
        "the clean render draws the authored sections untouched"
    );
}

/// (b) An editor FAIL on the authored draft enters `fix1` with the structural beat derived from
/// the editor's row (evidence, not always transfer) and the minimal per-beat slice, never the
/// whole dossier. (d) Fixing that non-transfer beat leaves the authored transfer text intact.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn seeded_review_editor_fail_derives_the_evidence_beat_and_its_slice() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-seeded-review-evidence", "alice", "Alice").await;
    let authored = review_clean_sections();
    let authored_transfer = authored
        .beats
        .get("transfer")
        .cloned()
        .expect("the authored transfer beat");
    let run = drive_seeded_review(
        &pg,
        &seeded,
        authored.clone(),
        editor_fail("evidence", "The measurement holds."),
        [editor_pass(), editor_pass(), editor_pass()],
        Some(1),
    )
    .await;

    assert_eq!(run.status, RunStatus::Succeeded, "{:?}", run.emitted);
    let target1 = run
        .rows
        .iter()
        .find(|row| row.node_id == "target1")
        .expect("target1 ran");
    assert_eq!(
        target1.output["beat"],
        json!("evidence"),
        "the editor's evidence row selects the evidence beat: {}",
        target1.output
    );
    assert_eq!(target1.output["source"], json!("editor_row"));
    let prompt = fix_prompt(&run.fix_inputs["fix1"]);
    assert!(
        prompt.contains("Failing beat: evidence"),
        "fix1 is told to change the evidence beat: {prompt}"
    );
    assert!(
        !prompt.contains("Failing beat: transfer"),
        "fix1 is not hardcoded to transfer: {prompt}"
    );
    assert!(
        prompt.contains("slice evidence") && prompt.contains("the evidence slice claim"),
        "fix1 receives the evidence beat's minimal slice: {prompt}"
    );
    assert!(
        !prompt.contains("Variable review") && !prompt.contains("title = \"slice transfer\""),
        "fix1 never receives the whole dossier or another beat's slice: {prompt}"
    );
    assert!(
        prompt.contains("Failing beat: evidence") && !prompt.contains(SEEDED_REVIEW_DOSSIER),
        "the full dossier is absent from the fixer prompt"
    );

    let apply1 = run
        .rows
        .iter()
        .find(|row| row.node_id == "apply1")
        .expect("apply1 ran");
    assert_eq!(
        apply1.output["changed_beats"],
        json!(["evidence"]),
        "only the derived beat changes: {}",
        apply1.output
    );
    assert_eq!(
        run.apply_inputs["apply1"]["sections"]["beats"]["transfer"],
        json!(authored_transfer),
        "the fixer starts from the authored sections: {}",
        run.apply_inputs["apply1"]
    );
    let render_final = run
        .render_inputs
        .get("render_final1")
        .expect("the terminal render ran");
    assert_eq!(
        render_final["draft"]["sections"][2]["text"],
        json!(authored_transfer),
        "the authored transfer beat is byte-identical after an evidence fix"
    );
    assert_eq!(
        render_final["draft"]["sections"][4]["text"],
        json!(format!(
            "The evidence beat fixed at attempt 1.{REVIEW_CITE_SUFFIX}"
        )),
        "the evidence beat carries the fix"
    );
    let last = run.rows.last().expect("rows exist");
    assert_eq!(last.node_id, "render_final1");
}

/// (c) After a fix, the editor re-runs on the fixed text; a check-clean article whose fresh
/// editor verdict still fails drives `Recheck` to the next fix, and a later pass renders.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn seeded_review_l2_failure_on_fixed_text_drives_retry() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-seeded-review-retry-l2", "alice", "Alice").await;
    let attempt1_fail = editor_fail("transfer", "The transfer beat fixed at attempt 1.");
    let attempt2_pass = editor_pass();
    let run = drive_seeded_review(
        &pg,
        &seeded,
        review_clean_sections(),
        editor_fail("transfer", "the transfer beat"),
        [attempt1_fail, attempt2_pass.clone(), attempt2_pass],
        None,
    )
    .await;

    assert_eq!(run.status, RunStatus::Succeeded, "{:?}", run.emitted);
    for ran in [
        "target1",
        "fix1",
        "check1",
        "editor1",
        "recheck1",
        "target2",
        "fix2",
        "check2",
        "editor2",
        "recheck2",
        "render_final2",
    ] {
        assert!(
            run.emitted.contains(&ran.to_string()),
            "the L2 retry chain runs {ran}: {:?}",
            run.emitted
        );
    }
    let check1_row = run
        .rows
        .iter()
        .find(|row| row.node_id == "check1")
        .expect("check1 ran");
    assert_eq!(
        check1_row.output["ok"],
        json!(true),
        "the mechanical check passes attempt 1: {}",
        check1_row.output
    );
    let editor1_prompt = fix_prompt(&run.editor_inputs["editor1"]);
    assert!(
        editor1_prompt.contains("fixed at attempt 1."),
        "editor1 re-runs on the fixed article text: {editor1_prompt}"
    );
    let recheck1 = run
        .rows
        .iter()
        .find(|row| row.node_id == "recheck1")
        .expect("recheck1 ran");
    assert_eq!(
        recheck1.output["decision"],
        json!("Recheck"),
        "a check-clean article with a failing fresh editor verdict still rechecks: {}",
        recheck1.output
    );
    assert_eq!(recheck1.output["state"]["last"], json!("fail"));
    assert!(
        run.recheck_inputs["recheck1"]["verdict"]
            .as_str()
            .is_some_and(|text| text.contains("\"verdict\":\"fail\"")),
        "recheck1 consumes editor1's fresh failing verdict, not the pre-fix one: {}",
        run.recheck_inputs["recheck1"]["verdict"]
    );
    let editor2_prompt = fix_prompt(&run.editor_inputs["editor2"]);
    assert!(
        editor2_prompt.contains("fixed at attempt 2."),
        "editor2 re-runs on the second fixed text: {editor2_prompt}"
    );
    let recheck2 = run
        .rows
        .iter()
        .find(|row| row.node_id == "recheck2")
        .expect("recheck2 ran");
    assert_eq!(recheck2.output["decision"], json!("Passed"));
    let last = run.rows.last().expect("rows exist");
    assert_eq!(last.node_id, "render_final2");
    assert_eq!(
        run.render_inputs["render_final2"]["draft"]["sections"][2]["text"],
        json!("The transfer beat fixed at attempt 2."),
    );
}

/// (c, terminal half) Three failing attempts end at the typed Terminal refusal naming the last
/// verdict; the fresh editor ran on every fixed attempt and no terminal render runs.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn seeded_review_three_failing_attempts_refuse_with_the_last_verdict() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-seeded-review-terminal", "alice", "Alice").await;
    let run = drive_seeded_review(
        &pg,
        &seeded,
        review_sections(),
        editor_fail("transfer", "the transfer beat"),
        [
            editor_fail("transfer", "the transfer beat fixed at attempt 1."),
            editor_fail("transfer", "the transfer beat fixed at attempt 2."),
            editor_fail("transfer", "the transfer beat fixed at attempt 3."),
        ],
        None,
    )
    .await;

    assert_eq!(run.status, RunStatus::Failed, "{:?}", run.emitted);
    for ran in [
        "target1",
        "fix1",
        "editor1",
        "recheck1",
        "target2",
        "fix2",
        "editor2",
        "recheck2",
        "target3",
        "fix3",
        "editor3",
        "recheck3",
        "terminal_refuse3",
    ] {
        assert!(
            run.emitted.contains(&ran.to_string()),
            "the bounded chain runs {ran}: {:?}",
            run.emitted
        );
    }
    for attempt in 1..=3 {
        let editor_prompt = fix_prompt(&run.editor_inputs[&format!("editor{attempt}")]);
        assert!(
            editor_prompt.contains(&format!("fixed at attempt {attempt}.")),
            "editor{attempt} judges the fixed article text: {editor_prompt}"
        );
    }
    assert!(
        !run.emitted.iter().any(|id| id.starts_with("render_final")),
        "no terminal hand-off renders a failed article: {:?}",
        run.emitted
    );
    let recheck3 = run
        .rows
        .iter()
        .find(|row| row.node_id == "recheck3")
        .expect("recheck3 ran");
    assert_eq!(
        recheck3.output["decision"]["Terminal"]["last_verdict"],
        json!("fail"),
        "the terminal decision names the last verdict: {}",
        recheck3.output
    );
    assert_eq!(
        recheck3.output["decision"]["Terminal"]["attempts"],
        json!(3)
    );
    assert_eq!(recheck3.output["state"]["attempts"], json!(3));

    for attempt in 1..=3 {
        let node_id = format!("check{attempt}");
        let row = run
            .rows
            .iter()
            .find(|row| row.node_id == node_id)
            .unwrap_or_else(|| panic!("{node_id} ran"));
        assert_eq!(
            row.output["ok"],
            json!(false),
            "{node_id} fails the real checker: {}",
            row.output
        );
        assert!(
            row.output["findings"]
                .as_array()
                .is_some_and(|findings| findings
                    .iter()
                    .any(|finding| finding["rule"] == "sources.declared_not_cited")),
            "{node_id} carries the real finding: {}",
            row.output
        );
    }

    let refusal = run.refusal.expect("the terminal refusal failed the run");
    assert_eq!(refusal.status, 422, "{}", refusal.detail);
    assert_eq!(
        refusal.code, "review_terminal_fail",
        "the typed refusal code names the last verdict: {}",
        refusal.detail
    );
    assert!(
        refusal.detail.contains("the last verdict was fail"),
        "the refusal detail names the last verdict: {}",
        refusal.detail
    );
    let last = run.rows.last().expect("rows exist");
    assert_eq!(last.node_id, "terminal_refuse3");
}

/// A check failing while the editor passes still enters the fix loop; the first attempt that adds
/// the declared citation passes both checks and renders its terminal output.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn seeded_review_first_recheck_passed_renders_terminal_output() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-seeded-review-pass", "alice", "Alice").await;
    let run = drive_seeded_review(
        &pg,
        &seeded,
        review_sections(),
        editor_fail("transfer", "the transfer beat"),
        [editor_pass(), editor_pass(), editor_pass()],
        Some(1),
    )
    .await;

    assert_eq!(run.status, RunStatus::Succeeded, "{:?}", run.emitted);
    assert!(run.refusal.is_none());
    for ran in [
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
            run.emitted.contains(&ran.to_string()),
            "the first passing attempt runs {ran}: {:?}",
            run.emitted
        );
    }
    for skipped in [
        "fix2",
        "apply2",
        "recheck2",
        "render_final2",
        "terminal_refuse1",
    ] {
        assert!(
            !run.emitted.contains(&skipped.to_string()),
            "a first-attempt Passed skips {skipped}: {:?}",
            run.emitted
        );
    }

    let recheck1 = run
        .rows
        .iter()
        .find(|row| row.node_id == "recheck1")
        .expect("recheck1 ran");
    assert_eq!(recheck1.output["decision"], json!("Passed"));
    assert_eq!(recheck1.output["state"]["attempts"], json!(1));
    assert_eq!(recheck1.output["state"]["passed"], json!(true));
    assert_eq!(
        run.recheck_inputs["recheck1"]["check"]["ok"],
        json!(true),
        "recheck1 consumed the typed check report"
    );
    assert!(
        run.recheck_inputs["recheck1"]["verdict"]
            .as_str()
            .is_some_and(|text| text.contains("\"verdict\":\"pass\"")),
        "recheck1 consumed the fresh editor's production-shaped JSON text: {}",
        run.recheck_inputs["recheck1"]["verdict"]
    );
    let check1 = &run.check_inputs["check1"];
    assert_eq!(check1["vocabulary"], review_vocabulary());
    assert_eq!(check1["article"]["slug"], json!("seeded-review"));
    assert_eq!(
        check1["article"]["source"], run.render_outputs["render1"]["html"],
        "check1 checks the HTML render1 produced"
    );
    assert_eq!(check1["article"]["og_cards"], json!(["blog-seeded-review"]));
    assert_eq!(check1["article"]["dossier_present"], json!(true));
    assert!(
        check1["article"]["dossier_toml"]
            .as_str()
            .is_some_and(|toml| toml.contains("slug = \"seeded-review\"")),
        "check1 carries the merged dossier bytes: {check1}"
    );
    let check1_row = run
        .rows
        .iter()
        .find(|row| row.node_id == "check1")
        .expect("check1 ran");
    assert_eq!(
        check1_row.output["ok"],
        json!(true),
        "the real blog.check passes the rendered attempt: {}",
        check1_row.output
    );
    assert_eq!(
        check1_row.output["findings"],
        json!([]),
        "the rendered article carries no finding: {}",
        check1_row.output
    );
    assert_eq!(
        run.render_inputs["render1"]["draft"]["sections"][2]["text"],
        json!(format!(
            "The transfer beat fixed at attempt 1.{REVIEW_CITE_SUFFIX}"
        )),
        "render1 rendered the corrected sections"
    );
    assert!(
        fix_prompt(&run.editor_inputs["editor1"]).contains("fixed at attempt 1."),
        "editor1 re-ran on the fixed article text"
    );

    let last = run.rows.last().expect("rows exist");
    assert_eq!(last.node_id, "render_final1");
    assert!(last.output["document_id"].is_string(), "{}", last.output);
    assert!(last.output["sha256"].is_string(), "{}", last.output);
    assert!(
        last.output["html"]
            .as_str()
            .is_some_and(|html| html.contains("The transfer beat fixed at attempt 1.")),
        "the hand-off renders the corrected article: {}",
        last.output["html"]
    );
}

/// A fix that still fails derives `Recheck`: the next fix runs, the fresh editor re-runs on the
/// fixed text, and a later passing check + editor ends at that attempt's terminal render.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn seeded_review_failing_fix_rechecks_then_continues_to_the_next_fix() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-seeded-review-retry", "alice", "Alice").await;
    let run = drive_seeded_review(
        &pg,
        &seeded,
        review_sections(),
        editor_fail("transfer", "the transfer beat"),
        [
            editor_fail("transfer", "the transfer beat fixed at attempt 1."),
            editor_pass(),
            editor_pass(),
        ],
        Some(2),
    )
    .await;

    assert_eq!(run.status, RunStatus::Succeeded, "{:?}", run.emitted);
    for ran in [
        "fix1",
        "recheck1",
        "fix2",
        "apply2",
        "render2",
        "check2",
        "editor2",
        "recheck2",
        "render_final2",
    ] {
        assert!(
            run.emitted.contains(&ran.to_string()),
            "the retrying chain runs {ran}: {:?}",
            run.emitted
        );
    }
    let fix2_at = run
        .emitted
        .iter()
        .position(|id| id == "fix2")
        .expect("fix2");
    let recheck1_at = run
        .emitted
        .iter()
        .position(|id| id == "recheck1")
        .expect("recheck1");
    assert!(recheck1_at < fix2_at, "{:?}", run.emitted);
    assert!(
        !run.emitted.contains(&"fix3".to_string()),
        "the passing second attempt skips the third fix: {:?}",
        run.emitted
    );
    assert!(
        !run.emitted.contains(&"render_final1".to_string()),
        "a Recheck at attempt 1 does not render a hand-off: {:?}",
        run.emitted
    );

    let recheck1 = run
        .rows
        .iter()
        .find(|row| row.node_id == "recheck1")
        .expect("recheck1 ran");
    assert_eq!(recheck1.output["decision"], json!("Recheck"));
    assert_eq!(recheck1.output["state"]["attempts"], json!(1));
    assert_eq!(recheck1.output["state"]["last"], json!("fail"));
    let recheck2 = run
        .rows
        .iter()
        .find(|row| row.node_id == "recheck2")
        .expect("recheck2 ran");
    assert_eq!(recheck2.output["decision"], json!("Passed"));
    assert_eq!(recheck2.output["state"]["attempts"], json!(2));

    let check1_row = run
        .rows
        .iter()
        .find(|row| row.node_id == "check1")
        .expect("check1 ran");
    assert_eq!(
        check1_row.output["ok"],
        json!(false),
        "attempt 1 fails the real checker: {}",
        check1_row.output
    );
    assert!(
        check1_row.output["findings"]
            .as_array()
            .is_some_and(|findings| findings
                .iter()
                .any(|finding| finding["rule"] == "sources.declared_not_cited")),
        "the failing rule is the declared source never cited: {}",
        check1_row.output
    );
    let check2_row = run
        .rows
        .iter()
        .find(|row| row.node_id == "check2")
        .expect("check2 ran");
    assert_eq!(
        check2_row.output["ok"],
        json!(true),
        "attempt 2 passes the real checker: {}",
        check2_row.output
    );

    assert_eq!(
        run.check_inputs["check2"]["article"]["source"],
        run.render_outputs["render2"]["html"]
    );
    assert!(
        fix_prompt(&run.editor_inputs["editor2"]).contains("fixed at attempt 2."),
        "editor2 judges the second fixed article"
    );
    assert_eq!(
        run.render_inputs["render_final2"]["draft"]["sections"][2]["text"],
        json!(format!(
            "The transfer beat fixed at attempt 2.{REVIEW_CITE_SUFFIX}"
        ))
    );
    let last = run.rows.last().expect("rows exist");
    assert_eq!(last.node_id, "render_final2");
    assert!(
        last.output["html"]
            .as_str()
            .is_some_and(|html| html.contains("The transfer beat fixed at attempt 2.")),
        "{}",
        last.output["html"]
    );
}

/// An unverifiable editor verdict is neither a pass nor a derivable fix beat: the graph refuses
/// typed and never runs a fixer or a render.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn seeded_review_unverifiable_editor_refuses_without_a_fixer() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-seeded-review-unverifiable", "alice", "Alice").await;
    let run = drive_seeded_review(
        &pg,
        &seeded,
        review_clean_sections(),
        editor_unverifiable(),
        [editor_pass(), editor_pass(), editor_pass()],
        None,
    )
    .await;

    assert_eq!(run.status, RunStatus::Failed, "{:?}", run.emitted);
    assert!(run.emitted.contains(&"unaccepted_refuse".to_string()));
    assert!(
        !run.emitted.iter().any(|id| id.starts_with("target")
            || id.starts_with("fix")
            || id.starts_with("render")),
        "an unverifiable verdict runs no fixer and no render: {:?}",
        run.emitted
    );
    let refusal = run
        .refusal
        .expect("the unverifiable refusal failed the run");
    assert_eq!(refusal.status, 422, "{}", refusal.detail);
    assert_eq!(refusal.code, "review_terminal_unverifiable", "{refusal:?}");
}

// ── authoring lane ──────────────────────────────────────────────────────────────────────────

const AUTHORING_N: usize = 5;
/// The article's claim: the render contract's `claim`, the draft's claim beat and the manifest
/// claim the shape guard compares against are one string.
const CLAIM: &str = "The goal is throughput, not local efficiency.";
const SLUG: &str = "bounded-queue";
/// The source the render contract registers and the evidence beat cites.
const SOURCE_ID: &str = "msp-5";

const SLOTS: [&str; AUTHORING_N] = ["A", "B", "C", "D", "E"];
const FRAMINGS: [&str; AUTHORING_N] = [
    "constraint-first",
    "practitioner-lesson",
    "measured-mechanism",
    "contrarian-case",
    "decision-trajectory",
];

/// The render contract, copied from `blog_seam.rs`'s working fixture: a 120-character
/// description, one registered source and the claim the draft's claim beat repeats.
fn authoring_contract() -> Value {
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
        "sources": SOURCE_ID,
        "research": format!("research/{SLUG}.toml"),
        "published": "2026-12-09",
        "updated": "2026-12-09",
        "og_slug": SLUG,
        "share_text": "The bounded queue sets the pace."
    })
}

/// One recorded writer output: a bare `ArgumentCore` for slot `index`. The boundary is repeated
/// in `transfer` and the falsifier in `frontier`, which is exactly what the merge guard checks.
fn core_value(index: usize) -> Value {
    let slot = SLOTS[index];
    let boundary = format!("local efficiency at slot {slot}");
    let falsifier = format!("a shallower queue that still saturates at slot {slot}");
    json!({
        "slot": slot,
        "framing": FRAMINGS[index],
        "sections": [
            {"id": "claim", "text": format!("Slot {slot}: a bounded queue sets the pace of the whole line.")},
            {"id": "transfer", "text": format!("The analogy does not transfer past {boundary}.")},
            {"id": "mechanism", "text": format!("A bounded queue bounds the work in flight ({slot}).")},
            {"id": "frontier", "text": format!("Observing {falsifier} would prove the claim wrong.")},
        ],
        "boundary": boundary,
        "falsifier": falsifier,
    })
}

/// The recorded judge verdict. It assigns all seven beats across all five slots, so the merge
/// guard's vocabulary — derived from the collected cores — must contain every slot to pass.
fn judgement_value() -> Value {
    let merge_plan: Vec<Value> = DRAFT_BEATS
        .iter()
        .enumerate()
        .map(|(index, beat)| {
            json!({
                "beat": beat,
                "source": {"kind": "slot", "slot": SLOTS[index % AUTHORING_N]},
            })
        })
        .collect();
    let mut scores = serde_json::Map::new();
    for slot in SLOTS {
        scores.insert(
            slot.to_owned(),
            json!({
                "falsifiable_claim": 9,
                "named_boundary": 8,
                "evidence_coverage": 7,
                "audience_fit": 9,
                "retrieval_headings": 8,
            }),
        );
    }
    json!({
        "ranking": SLOTS,
        "scores": Value::Object(scores),
        "disqualifications": [],
        "merge_plan": merge_plan,
        "reconciliation_notes": "one bounded, falsifiable core per framing",
    })
}

/// The recorded synthesiser output: the seven beats in fixed order (the claim beat equals
/// [`CLAIM`]) and three questions. The mechanism beat repeats [`CLAIM`], so the claim map resolves
/// it against the dossier artefact and `write_article_evidence` has a real beat→claim row.
fn article_draft() -> Value {
    json!({
        "sections": [
            {"id": "claim", "text": CLAIM},
            {"id": "classical", "text": "The classical account says a faster station raises throughput."},
            {"id": "transfer", "text": "The analogy does not transfer to the constrained resource."},
            {"id": "mechanism", "text": CLAIM},
            {"id": "evidence", "text": "The measurement holds {{cite:msp-5, ch. 4, pp. 61-74}}."},
            {"id": "frontier", "text": "A shallower queue that still saturates would prove this wrong."},
            {"id": "action", "text": "Measure the queue, not the station."},
        ],
        "questions": [
            {"question": "Why a queue?", "answer": "It bounds the work in flight."},
            {"question": "What breaks it?", "answer": "An unbounded producer."},
            {"question": "How is it measured?", "answer": "By queue depth and wait time."},
        ],
    })
}

/// Every `<section class="block" id="…">` id, in document order.
fn section_ids(html: &str) -> Vec<String> {
    const OPEN: &str = "<section class=\"block\" id=\"";
    let mut ids = Vec::new();
    let mut rest = html;
    while let Some(start) = rest.find(OPEN) {
        let after = &rest[start + OPEN.len()..];
        let end = after.find('"').expect("the id is quoted");
        ids.push(after[..end].to_owned());
        rest = &after[end..];
    }
    ids
}

/// What one authoring pass produced.
struct AuthoringRun {
    seeds: Vec<Value>,
    /// `(iteration, resolved writer user prompt)`, one per writer run.
    writer_prompts: Vec<(u32, String)>,
    composer_prompt: String,
    /// The merge guard's resolved input (its `cores` is the five collected writer outputs).
    guard_input: Value,
    guard: Value,
    shape: Value,
    html: String,
    html_sha: String,
    article_document: String,
    emitted: Vec<String>,
}

/// Drive `blog.divergent_authoring` through the scheduler: `framings_plan`, `cores_compose`,
/// `check_merge_plan`, `check_shape` and `render` are real actions; the five writers, the judge
/// and the synthesiser are recorded. Every recorded agent output uses its production shape,
/// `{"output": "<model JSON text>"}`: the writer outputs are parsed by `cores_compose` and
/// `check_merge_plan`, the judge output is embedded as a scalar in the synthesiser prompt and
/// parsed by `check_merge_plan`, and the synthesiser output is parsed by `check_shape` and then
/// `render` (the shape guard refuses before anything renders). The scheduler therefore drives
/// the whole lane through `shape_guard` to `render`.
async fn drive_authoring(
    pg: &support::Pg,
    seeded: &support::Seeded,
    slice_docs: &[String],
) -> AuthoringRun {
    let beats = [
        "claim",
        "transfer",
        "mechanism",
        "frontier",
        "classical",
        "evidence",
        "action",
    ];
    let beat_slices: std::collections::BTreeMap<String, String> = beats
        .iter()
        .zip(slice_docs)
        .map(|(beat, id)| ((*beat).to_owned(), id.clone()))
        .collect();
    let inputs = json!({
        "commission": {
            "series": "origins",
            "audience": "engineering leaders",
            "word_target": 1800,
            "requested_framings": AUTHORING_N,
        },
        "outline": "A bounded queue sets the pace of the whole line.",
        "beat_slices": beat_slices,
        "claim": CLAIM,
        "contract": authoring_contract(),
    });

    let definition = divergent_authoring_definition();
    let mut engine = Engine::new(&definition).expect("the authoring graph starts");
    let run_id = Uuid::now_v7();
    let mut rows: Vec<RecordedStep> = Vec::new();
    let mut emitted = Vec::new();
    let mut seeds = Vec::new();
    let mut writer_prompts: Vec<(u32, String)> = Vec::new();
    let mut composer_prompt = String::new();
    let mut guard_input = json!(null);
    let mut guard = json!(null);
    let mut shape = json!(null);
    let mut rendered = json!(null);

    for _ in 0..512 {
        let c = ctx(run_id, AUTHORING_KEY, &inputs, &rows);
        let positions = Positions::new(&rows);
        let step = sched_plan(&definition, &mut engine, run_id, &c, &positions)
            .expect("plans an authoring step");
        match step {
            Plan::Execute(request) => {
                emitted.push(request.node_id.clone());
                let output = match request.node_id.as_str() {
                    "framings" => {
                        let output =
                            invoke_action(pg, seeded, "blog.framings_plan", request.input.clone())
                                .await;
                        seeds = output["plan"]["seeds"]
                            .as_array()
                            .cloned()
                            .unwrap_or_default();
                        output
                    }
                    "core" => {
                        let iteration = request
                            .iteration
                            .expect("a loop-body writer carries its iteration");
                        let prompt = request.input["messages"][1]["content"]
                            .as_str()
                            .expect("the writer user prompt")
                            .to_owned();
                        writer_prompts.push((iteration, prompt));
                        let core = core_value((iteration as usize) - 1);
                        json!({"output": serde_json::to_string(&core).expect("json")})
                    }
                    "cores_compose" => {
                        let output =
                            invoke_action(pg, seeded, "blog.cores_compose", request.input.clone())
                                .await;
                        composer_prompt = output["prompt"]
                            .as_str()
                            .expect("the composed judge prompt")
                            .to_owned();
                        output
                    }
                    // A real judge output is `{"output": "<Judgement JSON text>"}`: the merge
                    // guard parses the text and the synthesiser prompt embeds it as a scalar.
                    "judge" => json!({
                        "output": serde_json::to_string(&judgement_value()).expect("judge json")
                    }),
                    "merge_guard" => {
                        guard_input = request.input.clone();
                        let output = invoke_action(
                            pg,
                            seeded,
                            "blog.check_merge_plan",
                            request.input.clone(),
                        )
                        .await;
                        guard = output.clone();
                        output
                    }
                    // A real synthesiser output is `{"output": "<ArticleDraft JSON text>"}`;
                    // `render` and `shape_guard` parse the text.
                    "synthesise" => json!({
                        "output": serde_json::to_string(&article_draft()).expect("draft json")
                    }),
                    "render" => {
                        let output =
                            invoke_action(pg, seeded, "blog.render", request.input.clone()).await;
                        rendered = output.clone();
                        output
                    }
                    "shape_guard" => {
                        let output =
                            invoke_action(pg, seeded, "blog.check_shape", request.input.clone())
                                .await;
                        shape = output.clone();
                        output
                    }
                    other => panic!("unexpected authoring node {other}"),
                };
                let row = apply(
                    &definition,
                    &mut engine,
                    &request,
                    HostResult::succeeded(output),
                )
                .expect("applies the authoring outcome");
                rows.push(row);
            }
            Plan::Recorded(row) => rows.push(row),
            Plan::Finished(status) => {
                assert_eq!(
                    status,
                    conveyor_workflow::RunStatus::Succeeded,
                    "the authoring run completed"
                );
                assert!(emitted.contains(&"merge_guard".to_string()));
                return AuthoringRun {
                    seeds,
                    writer_prompts,
                    composer_prompt,
                    guard_input,
                    guard,
                    shape,
                    html: rendered["html"].as_str().expect("html").to_owned(),
                    html_sha: rendered["sha256"].as_str().expect("sha256").to_owned(),
                    article_document: rendered["document_id"]
                        .as_str()
                        .expect("article document id")
                        .to_owned(),
                    emitted,
                };
            }
            other => panic!("unexpected authoring plan {other:?}"),
        }
    }
    panic!("the authoring run did not finish within 512 steps");
}

/// Seven stored beat-slice documents (the framings plan resolves every slice id through the
/// documents store before a writer starts).
async fn slice_documents(pg: &support::Pg, seeded: &support::Seeded) -> Vec<String> {
    let beats = [
        "claim",
        "transfer",
        "mechanism",
        "frontier",
        "classical",
        "evidence",
        "action",
    ];
    let mut ids = Vec::with_capacity(beats.len());
    for beat in beats {
        ids.push(
            document(
                pg,
                seeded,
                &format!("{beat} slice"),
                format!("Evidence for the {beat} beat.\n").as_bytes(),
            )
            .await,
        );
    }
    ids
}

/// @verify=R06.1 — five framings through real authoring actions: the plan resolves five seeds,
/// the loop writes five cores, and the composer carries all five.
/// @verify=R06.6 — the post-loop chain (composer, judge, guard) names completed nodes by id, so
/// the run advances without positional `steps.<n>` addressing.
/// @verify=R11.1 — the variable-N authoring lane drives the full lane end to end.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn authoring_lane_drives_five_framings_through_real_actions() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let slice_docs = slice_documents(&pg, &seeded).await;

    let run = drive_authoring(&pg, &seeded, &slice_docs).await;

    // (a) The real plan resolved five seeds, A..E, in order.
    assert_eq!(run.seeds.len(), AUTHORING_N, "five framing seeds");
    for (index, seed) in run.seeds.iter().enumerate() {
        assert_eq!(
            seed["slot"],
            json!(SLOTS[index]),
            "seed {index} keeps its slot"
        );
        assert_eq!(
            seed["framing_id"],
            json!(FRAMINGS[index]),
            "seed {index} keeps its framing"
        );
    }

    // (b) Five writer iterations, each bound to its own slot only.
    assert_eq!(
        run.writer_prompts.len(),
        AUTHORING_N,
        "one writer run per seed"
    );
    for (iteration, prompt) in &run.writer_prompts {
        let slot = SLOTS[(*iteration as usize) - 1];
        assert!(
            prompt.contains(&format!("Framing {slot}")),
            "iteration {iteration} binds its own slot {slot}: {prompt}"
        );
        for other in SLOTS {
            if other == slot {
                continue;
            }
            assert!(
                !prompt.contains(&format!("Framing {other}")),
                "iteration {iteration} leaks slot {other}"
            );
        }
        // The writer prompt names the four core-beat slices and only those: `classical`,
        // `evidence` and `action` are not a writer's to write.
        for id in slice_docs.iter().take(4) {
            assert!(
                prompt.contains(id),
                "iteration {iteration} carries the resolved core slice id {id}"
            );
        }
        for id in slice_docs.iter().skip(4) {
            assert!(
                !prompt.contains(id),
                "iteration {iteration} must not carry the non-core slice id {id}"
            );
        }
    }

    // (c) The real composer saw all five cores and emitted five core headings.
    assert_eq!(
        run.composer_prompt.matches("## Core ").count(),
        AUTHORING_N,
        "the judge prompt carries five core headings"
    );
    for (index, slot) in SLOTS.iter().enumerate() {
        assert!(
            run.composer_prompt
                .contains(&format!("## Core {slot} ({})", FRAMINGS[index])),
            "the composer prompt names core {slot}"
        );
    }

    // (d) The merge guard received all five collected cores and passed with all five qualifying.
    let cores = run.guard_input["cores"]
        .as_array()
        .expect("the guard input carries the loop outputs");
    assert_eq!(cores.len(), AUTHORING_N, "the merge guard sees five cores");
    assert_eq!(run.guard["ok"], json!(true), "the merge plan passed");
    assert_eq!(run.guard["verdict"], json!("pass"));
    assert!(
        run.guard["beat_unassigned"]
            .as_array()
            .is_some_and(Vec::is_empty),
        "every beat is assigned"
    );
    let qualifying: Vec<&str> = run.guard["qualifying_slots"]
        .as_array()
        .expect("qualifying slots")
        .iter()
        .filter_map(Value::as_str)
        .collect();
    for slot in SLOTS {
        assert!(
            qualifying.contains(&slot),
            "slot {slot} qualified: {qualifying:?}"
        );
    }

    // (e) The real shape guard passed the recorded draft.
    assert_eq!(run.shape["ok"], json!(true), "the shape guard passed");
    assert_eq!(
        run.shape["sections_ok"],
        json!(true),
        "seven sections in order"
    );
    assert_eq!(
        run.shape["claim_matches"],
        json!(true),
        "claim matches manifest"
    );

    // (f) The lane drove every remaining node: the production agent shape (`{"output": "<JSON
    //     text>"}`) is embedded as a scalar in the synthesiser prompt and parsed by the typed
    //     actions, so `synthesise`, `render` and `shape_guard` all executed.
    for node in ["synthesise", "render", "shape_guard"] {
        assert!(
            run.emitted.contains(&node.to_string()),
            "the engine drove {node}"
        );
    }

    // (g) The scheduler drove the plan, the five writers, the composer and the merge guard.
    for node in ["framings", "core", "cores_compose", "judge", "merge_guard"] {
        assert!(
            run.emitted.contains(&node.to_string()),
            "the engine drove {node}"
        );
    }

    // (h) The real render produced the article document with the seven beat sections.
    Uuid::parse_str(&run.article_document).expect("the render stored a tenant document");
    assert_eq!(
        section_ids(&run.html),
        [
            "claim",
            "classical",
            "transfer",
            "mechanism",
            "evidence",
            "frontier",
            "action"
        ],
        "the article carries one section per beat, in the fixed order"
    );
    assert_eq!(
        conveyor_blog::sha256_hex(run.html.as_bytes()),
        run.html_sha,
        "the article sha256 is the digest of its bytes"
    );
}

// ── publish preparation ────────────────────────────────────────────────────────────────────

/// A one-source, one-artefact dossier given inline. The claim text is repeated in the article's
/// mechanism beat, so the claim map resolves it; the artefact makes it a *resolved* claim the
/// evidence writer can insert.
const AUTHORING_DOSSIER: &str = r#"
[meta]
slug = "bounded-queue"
title = "Bounded queue"

[[source]]
id = "src-1"
kind = "secondary"

[[source.claim]]
text = "The goal is throughput, not local efficiency."
chapters = "ch. 4"

[[artefact]]
claim = "The goal is throughput, not local efficiency."
kind = "metric"
ref = "measurement 2026-12-01"
date = "2026-12-01"
"#;

/// The tenant's stored beat→claim rows for one article.
async fn count_evidence(pg: &support::Pg, seeded: &support::Seeded, slug: &str) -> i64 {
    let mut tx = conveyor_store::begin_scoped(&pg.owner, seeded.tenant)
        .await
        .expect("begin a tenant-scoped read");
    sqlx::query_scalar(
        "SELECT count(*) FROM blog_article_evidence WHERE tenant_id = $1 AND article_slug = $2",
    )
    .bind(seeded.tenant_id)
    .bind(slug)
    .fetch_one(&mut *tx)
    .await
    .expect("count the article evidence rows")
}

/// The publish order (R09.8/R10.2 in prose): no credential refuses before any transport.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn publish_refuses_without_a_credential_before_any_github_call() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;

    // A repository row with no sealed write credential.
    let repository_id = {
        let mut tx = conveyor_store::begin_scoped(&pg.owner, seeded.tenant)
            .await
            .expect("begin a tenant-scoped write");
        let repo = conveyor_store::repository::create_repository_tx(
            &mut tx,
            seeded.tenant,
            &conveyor_store::repository::NewRepository {
                provider: "github".to_owned(),
                url: "https://github.com/nonagenticai/homepage".to_owned(),
                default_branch: "main".to_owned(),
                installation_ref: None,
                credential_secret_id: None,
            },
        )
        .await
        .expect("the repository row");
        tx.commit().await.expect("commit the repository");
        repo.id
    };

    // A schema-valid four-artefact plan. `check_plan` runs first and passes; the repository is
    // then read and its missing `credential_secret_id` refuses `publish_not_configured` before
    // `GitHub::with_api` is constructed, so no branch, blob, commit or PR call can occur.
    let plan = json!({
        "repository_id": repository_id,
        "base": "main",
        "slug": SLUG,
        "files": [
            {"repo_path": format!("blog/{SLUG}.html"), "document_id": Uuid::now_v7()},
            {"repo_path": format!("docs/blog/research/{SLUG}.toml"), "document_id": Uuid::now_v7()},
            {"repo_path": format!("assets/og/blog-{SLUG}.png"), "document_id": Uuid::now_v7()},
            {"repo_path": "docs/blog/BACKLOG.md", "backlog_edit": {
                "anchor": "## Published",
                "row": format!("| {SLUG} |"),
            }},
        ],
    });

    let error = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        blog_support::request("blog.publish", seeded.user_id, plan),
    )
    .await
    .expect_err("a repository with no write credential cannot publish");
    assert_eq!(error.code, "publish_not_configured", "{}", error.detail);
    assert_eq!(error.status, 422);
}

/// The evidence writer records beat→claim rows after a certified pass, idempotently (R09.8).
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn evidence_rows_are_written_after_a_certified_pass_and_a_rerun_is_idempotent() {
    use conveyor_actions::blog::publish::write_article_evidence;

    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let slice_docs = slice_documents(&pg, &seeded).await;
    let authoring = drive_authoring(&pg, &seeded, &slice_docs).await;

    // Merge the inline dossier: one claim and one dated artefact, so the claim map resolves.
    let merged = invoke_action(
        &pg,
        &seeded,
        "blog.dossier_merge",
        json!({"documents": [{"toml": AUTHORING_DOSSIER}]}),
    )
    .await;
    assert_eq!(merged["stats"]["claims"], json!(1), "one merged claim");
    assert_eq!(
        merged["stats"]["artefacts"],
        json!(1),
        "one merged artefact"
    );
    let dossier_toml = merged["dossier"]["toml"]
        .as_str()
        .expect("the merged dossier TOML")
        .to_owned();

    // A fresh review run certifies a pass over exactly these dossier bytes.
    let certified = invoke_action(
        &pg,
        &seeded,
        "blog.review_certify",
        json!({
            "writer_run": "authoring-run-1",
            "verifier_run": "review-run-1",
            "verdict": {
                "row": "transfer",
                "verdict": "pass",
                "quote": "The analogy does not transfer to the constrained resource.",
                "reason": "the transfer beat names its boundary",
            },
            "convergence": {"ok": true, "failing": [], "resolved": 1},
            "dossier_toml": dossier_toml,
        }),
    )
    .await;
    assert_eq!(certified["accepted"], json!(true), "the review passed");
    assert_eq!(certified["publication_state"], json!("pass"));

    // The publish-side evidence writer is driven directly (it is private to the publish path).
    let mut tx = conveyor_store::begin_scoped(&pg.owner, seeded.tenant)
        .await
        .expect("begin a tenant-scoped write");
    let inserted =
        write_article_evidence(&mut tx, seeded.tenant, SLUG, &authoring.html, &dossier_toml)
            .await
            .expect("the certified pass admits the evidence write");
    tx.commit().await.expect("commit the evidence rows");
    assert!(inserted >= 1, "at least one beat→claim row was new");
    let after_first = count_evidence(&pg, &seeded, SLUG).await;
    assert_eq!(after_first, inserted as i64, "the new rows are readable");

    // A re-run inserts nothing and leaves the count unchanged.
    let mut tx = conveyor_store::begin_scoped(&pg.owner, seeded.tenant)
        .await
        .expect("begin a second tenant-scoped write");
    let inserted_again =
        write_article_evidence(&mut tx, seeded.tenant, SLUG, &authoring.html, &dossier_toml)
            .await
            .expect("a second identical write is a no-op");
    tx.commit().await.expect("commit the no-op");
    assert_eq!(inserted_again, 0, "no new rows on a re-run");
    assert_eq!(
        count_evidence(&pg, &seeded, SLUG).await,
        after_first,
        "the row count is unchanged"
    );
}

// ── replay ────────────────────────────────────────────────────────────────────────────────

/// @verify=R05.2 — the authoring lane replays byte-identically, and so does the dossier.
/// @verify=R11.3 — the variable-N replay is byte-identical: article bytes, dossier bytes and ids.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn authoring_replay_is_byte_identical() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let slice_docs = slice_documents(&pg, &seeded).await;

    let first = drive_authoring(&pg, &seeded, &slice_docs).await;
    let second = drive_authoring(&pg, &seeded, &slice_docs).await;

    assert_eq!(
        first.html, second.html,
        "the rendered article bytes are identical across replays"
    );
    assert_eq!(
        first.html_sha, second.html_sha,
        "the article sha256 is identical across replays"
    );

    // The dossier is content-addressed: the same inline bytes merge to the same identity.
    let one = invoke_action(
        &pg,
        &seeded,
        "blog.dossier_merge",
        json!({"documents": [{"toml": AUTHORING_DOSSIER}]}),
    )
    .await;
    let two = invoke_action(
        &pg,
        &seeded,
        "blog.dossier_merge",
        json!({"documents": [{"toml": AUTHORING_DOSSIER}]}),
    )
    .await;
    assert_eq!(
        one["dossier"]["document_id"], two["dossier"]["document_id"],
        "the dossier identity is identical across replays"
    );
    assert_eq!(
        one["dossier"]["sha256"], two["dossier"]["sha256"],
        "the dossier digest is identical across replays"
    );
}

/// `@verify=B023CIT.4` — the live B-023 citation scenario: a pass editor verdict with a
/// `sources.declared_not_cited` check finding enters the fixer, the failing finding and slice
/// reach the fixer, and a replacement adding `{{cite:imai-gemba-kaizen, §2 The stream}}` passes
/// the real checker and renders the exact cite span.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn seeded_review_live_citation_fix_resolves_the_declared_source_check() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-seeded-review-live-cite", "alice", "Alice").await;
    let run = drive_seeded_review_variant(
        &pg,
        &seeded,
        live_review_sections(),
        editor_pass(),
        [editor_pass(), editor_pass(), editor_pass()],
        Some(1),
        SeededReviewVariant::live(),
    )
    .await;

    assert_eq!(run.status, RunStatus::Succeeded, "{:?}", run.emitted);
    assert!(run.refusal.is_none(), "{:?}", run.refusal);
    for ran in [
        "target1",
        "fix1",
        "apply1",
        "render1",
        "check1",
        "editor1",
        "recheck1",
        "certify_final1",
        "render_final1",
    ] {
        assert!(
            run.emitted.contains(&ran.to_string()),
            "the live citation fix runs {ran}: {:?}",
            run.emitted
        );
    }
    let certify_at = run
        .emitted
        .iter()
        .position(|id| id == "certify_final1")
        .expect("the passing fix loop certifies its review");
    let render_at = run
        .emitted
        .iter()
        .position(|id| id == "render_final1")
        .expect("the terminal render runs");
    assert!(
        certify_at < render_at,
        "certify_final1 runs before render_final1: {:?}",
        run.emitted
    );
    let certify_final_row = run
        .rows
        .iter()
        .find(|row| row.node_id == "certify_final1")
        .expect("the certify_final1 row exists");
    assert_eq!(
        certify_final_row.output["accepted"],
        json!(true),
        "the final review certifies a passing review: {}",
        certify_final_row.output
    );
    let initial_check = run
        .rows
        .iter()
        .find(|row| row.node_id == "check")
        .expect("the initial check ran");
    assert_eq!(initial_check.output["ok"], json!(false));
    assert!(
        initial_check.output["findings"]
            .as_array()
            .is_some_and(|findings| findings.iter().any(|finding| {
                finding["rule"] == "sources.declared_not_cited"
                    && finding["message"].as_str().is_some_and(|message| {
                        message
                            == "lists 'imai-gemba-kaizen' in sources: but never cites it (a book list is not a citation)"
                    })
            })),
        "the initial check reproduces the live finding: {}",
        initial_check.output
    );

    let target1 = run
        .rows
        .iter()
        .find(|row| row.node_id == "target1")
        .expect("target1 ran");
    assert_eq!(target1.output["beat"], json!("evidence"));
    assert_eq!(target1.output["source"], json!("check_finding"));
    assert!(
        target1.output["evidence"]
            .as_str()
            .is_some_and(|evidence| evidence.contains("lists 'imai-gemba-kaizen' in sources")),
        "the derived failing evidence names the uncited source: {}",
        target1.output
    );
    assert!(
        target1.output["dossier_slice"]
            .as_str()
            .is_some_and(|slice| slice.contains("id = \"imai-gemba-kaizen\"")
                && slice.contains("§2 The stream")),
        "the target carries the captured secondary slice: {}",
        target1.output
    );

    let fix1 = &run.fix_inputs["fix1"];
    let fix1_system = fix1["messages"][0]["content"]
        .as_str()
        .expect("fix1 system prompt");
    let fix1_user = fix1["messages"][1]["content"]
        .as_str()
        .expect("fix1 user prompt");
    assert!(
        fix1_system.contains("CITATION FIX RULE")
            && fix1_system.contains(
                "Copy the exact source id and locator from the Dossier slice's declared [[source]] claim for that source"
            )
            && fix1_system.contains("WORD BAND RULE"),
        "fix1 carries the citation repair rule after template resolution: {fix1_system}"
    );
    assert!(
        !fix1_system.contains("\\{{cite:"),
        "the template escape does not survive into the fixer prompt: {fix1_system}"
    );
    assert!(
        fix1_user.contains("Failure source: check_finding")
            && fix1_user.contains("lists 'imai-gemba-kaizen' in sources")
            && fix1_user.contains("§2 The stream"),
        "fix1 receives the failing evidence, reason and slice: {fix1_user}"
    );

    let check1 = run
        .rows
        .iter()
        .find(|row| row.node_id == "check1")
        .expect("check1 ran");
    assert_eq!(
        check1.output["ok"],
        json!(true),
        "the fixed article passes the real checker: {}",
        check1.output
    );
    assert!(
        check1.output["findings"]
            .as_array()
            .is_some_and(|findings| {
                findings.iter().all(|finding| {
                    !finding["rule"]
                        .as_str()
                        .is_some_and(|rule| rule.starts_with("sources."))
                })
            }),
        "no sources finding remains after the citation: {}",
        check1.output
    );
    assert_eq!(
        run.check_inputs["check1"]["article"]["source"],
        run.render_outputs["render1"]["html"]
    );

    let recheck1 = run
        .rows
        .iter()
        .find(|row| row.node_id == "recheck1")
        .expect("recheck1 ran");
    assert_eq!(recheck1.output["decision"], json!("Passed"));
    let final_html = run.render_outputs["render_final1"]["html"]
        .as_str()
        .expect("the terminal render html");
    assert!(
        final_html.contains("<span class=\"cite\">(imai-gemba-kaizen, §2 The stream)</span>"),
        "the terminal render carries the exact citation span: {final_html}"
    );
    assert!(
        !final_html.contains("{{cite:") && !final_html.contains("{{claim:"),
        "no internal marker survives the terminal render: {final_html}"
    );
}

/// `@verify=B023CIT.5` — the live B-023 citation scenario without a fixer citation repair: three
/// bounded attempts keep the pass editor verdict and the citation finding, recheck3 returns
/// Terminal naming pass and the finding, and terminal_refuse3 fails with `review_terminal_pass`
/// without rendering a failed article.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn seeded_review_live_citation_omission_terminates_review_terminal_pass() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-seeded-review-live-terminal", "alice", "Alice").await;
    let run = drive_seeded_review_variant(
        &pg,
        &seeded,
        live_review_sections(),
        editor_pass(),
        [editor_pass(), editor_pass(), editor_pass()],
        None,
        SeededReviewVariant::live(),
    )
    .await;

    assert_eq!(run.status, RunStatus::Failed, "{:?}", run.emitted);
    assert!(
        run.emitted.contains(&"terminal_refuse3".to_string()),
        "the persistent citation failure reaches terminal_refuse3: {:?}",
        run.emitted
    );
    assert!(
        !run.emitted
            .iter()
            .any(|id| id.starts_with("render_final") || id.starts_with("certify_final")),
        "no terminal certify or render runs for the failed article: {:?}",
        run.emitted
    );
    for attempt in 1..=3 {
        let node_id = format!("check{attempt}");
        let row = run
            .rows
            .iter()
            .find(|row| row.node_id == node_id)
            .unwrap_or_else(|| panic!("{node_id} ran"));
        assert_eq!(row.output["ok"], json!(false), "{node_id}: {}", row.output);
        assert!(
            row.output["findings"]
                .as_array()
                .is_some_and(|findings| findings.iter().any(|finding| {
                    finding["rule"] == "sources.declared_not_cited"
                        && finding["message"]
                            .as_str()
                            .is_some_and(|message| message.contains("imai-gemba-kaizen"))
                })),
            "{node_id} carries the live citation finding: {}",
            row.output
        );
        let fix_id = format!("fix{attempt}");
        let fix_system = run.fix_inputs[&fix_id]["messages"][0]["content"]
            .as_str()
            .expect("fixer system prompt");
        let fix_user = run.fix_inputs[&fix_id]["messages"][1]["content"]
            .as_str()
            .expect("fixer user prompt");
        assert!(
            fix_system.contains("CITATION FIX RULE"),
            "{fix_id} carries the citation repair rule: {fix_system}"
        );
        assert!(
            fix_user.contains("lists 'imai-gemba-kaizen' in sources"),
            "{fix_id} carries the failing evidence: {fix_user}"
        );
    }

    let recheck3 = run
        .rows
        .iter()
        .find(|row| row.node_id == "recheck3")
        .expect("recheck3 ran");
    assert_eq!(recheck3.output["state"]["attempts"], json!(3));
    assert_eq!(recheck3.output["state"]["last"], json!("pass"));
    assert_eq!(recheck3.output["state"]["passed"], json!(false));
    assert!(
        recheck3.output["state"]["last_finding"]
            .as_str()
            .is_some_and(|finding| finding.contains("imai-gemba-kaizen")),
        "recheck3 records the citation finding: {}",
        recheck3.output
    );
    assert_eq!(
        recheck3.output["decision"]["Terminal"]["last_verdict"],
        json!("pass"),
        "the terminal decision names the pass editor verdict: {}",
        recheck3.output
    );
    assert!(
        recheck3.output["decision"]["Terminal"]["finding"]
            .as_str()
            .is_some_and(|finding| finding.contains("imai-gemba-kaizen")),
        "the terminal decision names the citation finding: {}",
        recheck3.output
    );

    let refusal = run.refusal.expect("the terminal refusal failed the run");
    assert_eq!(refusal.status, 422, "{}", refusal.detail);
    assert_eq!(
        refusal.code, "review_terminal_pass",
        "the typed refusal names the pass verdict: {}",
        refusal.detail
    );
    assert!(
        refusal.detail.contains("the last verdict was pass"),
        "the refusal detail names the last verdict: {}",
        refusal.detail
    );
    let last = run.rows.last().expect("rows exist");
    assert_eq!(last.node_id, "terminal_refuse3");
}

/// `@verify=B023CIT.6` — the editor's row-evidence fail on an uncited declared source also
/// drives the repair: the reason names the missing source id, `blog.review_target` selects the
/// editor_row evidence target, and the fixer's citation rule adds the marker so the real checker
/// passes and the re-check is Passed.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn seeded_review_editor_row_citation_finding_repairs_and_passes() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-seeded-review-live-editor", "alice", "Alice").await;
    let editor_citation_fail = editor_verdict(
        "evidence",
        "fail",
        "The stream publishes presence events on every run transition.",
        "missing citation for imai-gemba-kaizen",
    );
    let run = drive_seeded_review_variant(
        &pg,
        &seeded,
        live_review_sections(),
        editor_citation_fail,
        [editor_pass(), editor_pass(), editor_pass()],
        Some(1),
        SeededReviewVariant::live(),
    )
    .await;

    assert_eq!(run.status, RunStatus::Succeeded, "{:?}", run.emitted);
    assert!(run.refusal.is_none(), "{:?}", run.refusal);
    for ran in [
        "target1",
        "fix1",
        "apply1",
        "check1",
        "recheck1",
        "certify_final1",
        "render_final1",
    ] {
        assert!(
            run.emitted.contains(&ran.to_string()),
            "the editor-row citation repair runs {ran}: {:?}",
            run.emitted
        );
    }
    let target1 = run
        .rows
        .iter()
        .find(|row| row.node_id == "target1")
        .expect("target1 ran");
    assert_eq!(target1.output["beat"], json!("evidence"));
    assert_eq!(target1.output["source"], json!("editor_row"));
    assert_eq!(
        target1.output["evidence"],
        json!("The stream publishes presence events on every run transition.")
    );
    assert!(
        target1.output["reason"]
            .as_str()
            .is_some_and(|reason| reason.contains("missing citation for imai-gemba-kaizen")),
        "the target carries the editor's missing-source reason: {}",
        target1.output
    );

    let fix1_system = run.fix_inputs["fix1"]["messages"][0]["content"]
        .as_str()
        .expect("fix1 system prompt");
    let fix1_user = run.fix_inputs["fix1"]["messages"][1]["content"]
        .as_str()
        .expect("fix1 user prompt");
    assert!(
        fix1_system.contains("CITATION FIX RULE")
            && fix1_system.contains("sources.declared_not_cited")
            && fix1_system.contains("sources.cited_not_declared")
            && fix1_system.contains("sources.citation_outside_span"),
        "fix1 carries the live v11 citation repair rule: {fix1_system}"
    );
    assert!(
        fix1_user.contains("Failure source: editor_row")
            && fix1_user.contains("missing citation for imai-gemba-kaizen")
            && fix1_user.contains(
                "your replacement MUST include that source's {{cite:<source-id>, <locator>}} marker"
            ),
        "fix1 receives the editor row, quote, missing-source reason and citation repair trigger: {fix1_user}"
    );

    let check1 = run
        .rows
        .iter()
        .find(|row| row.node_id == "check1")
        .expect("check1 ran");
    assert_eq!(check1.output["ok"], json!(true), "{}", check1.output);
    let recheck1 = run
        .rows
        .iter()
        .find(|row| row.node_id == "recheck1")
        .expect("recheck1 ran");
    assert_eq!(recheck1.output["decision"], json!("Passed"));
    let final_html = run.render_outputs["render_final1"]["html"]
        .as_str()
        .expect("the terminal render html");
    assert!(
        final_html.contains("<span class=\"cite\">(imai-gemba-kaizen, §2 The stream)</span>"),
        "the terminal render carries the exact citation span: {final_html}"
    );
}
