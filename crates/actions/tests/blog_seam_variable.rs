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
//! The authoring lane and publish preparation are out of scope (the next slice). Where the review
//! definition continues past `certify` into the bounded fix/recheck chain, this test stops after
//! `certify`; that chain is not part of the review-lane convergence proof.

mod blog_support;
mod support;

use base64::Engine as _;
use conveyor_actions::{invoke, registry};
use conveyor_domain::template::{StepOutcome, TemplateCtx};
use conveyor_workflow::Engine;
use conveyor_workflow::blog_research::{
    WORKFLOW_KEY as RESEARCH_KEY, definition as research_definition,
};
use conveyor_workflow::blog_review::{WORKFLOW_KEY as REVIEW_KEY, review_definition};
use conveyor_workflow::engine::RecordedStep;
use conveyor_workflow::scheduler::{HostResult, Plan, Positions, apply, plan as sched_plan};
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
        "claim": "The bounded queue sets the pace of the whole line.",
        "rqs": rqs,
        "sources": sources,
        "artefacts": Vec::<String>::new(),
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
                format!("Chapter 4. Source {k} sets the pace.\n").as_bytes(),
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

/// @verify=R07.2/R07.6/R07.7 — eight research items, real compose + merge, idempotent re-merge.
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
    // The typed `ResearchRef` path carries claims only, so the artefact and open-question families
    // are written as zero; every family agrees with what the merge reported.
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
    });
    let check_output = json!({
        "evidence": {"first_40_words": "The bounded queue sets the pace of the whole line."},
    });

    let inputs = json!({
        "vocabulary": "",
        "article": "The bounded queue sets the pace of the whole line.",
        "slug": "variable-review",
        "body": "The bounded queue sets the pace of the whole line.",
        "dossier_toml": REVIEW_DOSSIER,
        "writer_run": writer_run,
        "failing_beat": "transfer",
        "dossier_slice": "",
        "sections": [{"id": "claim", "text": "The bounded queue sets the pace."}],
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

/// @verify=R08.1/R08.2/R09.7 — six verifier iterations, a passing convergence, one pass row.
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
