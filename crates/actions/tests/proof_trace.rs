//! #2580 — the language-neutral trace tier and its `traced` grade.
//!
//! @verify=TRACE-GRADE — a trace facts document rendered for one scenario run is checked and
//! recorded through the proof actions; the stored certificate carries `link_grade = traced` and
//! `trust = kernel`, and a gate policy requiring `extracted` refuses it.
//!
//! The pilot is `svc-10.2` (`docs/plans/architecture/services/AS-10-board-and-card.md`): an
//! invalid `cards.move` is refused `409 card-move-not-allowed` and the card keeps its state. The
//! test drives the shipped board path over real HTTP and Postgres, emits the JSON-Lines trace
//! from the observed responses, and pins it to the committed pilot fixture.
//!
//! `cargo test -p conveyor-actions --test proof_trace`.

#[path = "support/mod.rs"]
mod support;

use std::collections::HashMap;

use conveyor_actions::board::matrix;
use conveyor_actions::proof::render;
use serde_json::{Value, json};
use uuid::Uuid;

use support::proof;

const PILOT_TRACE: &str = include_str!("../../../proof/trace/pilot/svc-10.2.jsonl");
const PILOT_SCENARIO: &str = include_str!("../../../proof/trace/pilot/svc-10.2.scenario.json");
const TRACE_THEOREM: &str = "trace_ok";

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

fn id_of(value: &Value, field: &str) -> String {
    value[field]
        .as_str()
        .unwrap_or_else(|| panic!("{field} is not a string in {value}"))
        .to_owned()
}

fn parse_jsonl(text: &str) -> Vec<Value> {
    text.lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| serde_json::from_str(line).expect("a trace line is JSON"))
        .collect()
}

/// The pilot's facts document: the trace events and the scenario's requirements, pinned to the
/// committed `docs/SPEC_V2.md` and the embedded `TraceModel.lean`.
fn trace_facts(events: Vec<Value>) -> Value {
    let scenario: Value = serde_json::from_str(PILOT_SCENARIO).expect("the pilot scenario is JSON");
    json!({
        "kind": "trace",
        "spec_sha256": render::sha256_hex(include_bytes!("../../../docs/SPEC_V2.md")),
        "model_sha256": render::trace_model_sha256(),
        "verify": scenario["verify"],
        "events": events,
        "requirements": scenario["requirements"],
    })
}

/// The renderer's `trace` arm embeds the trace model and emits the per-run theorem; the exact
/// literal format is the contract the Python producer (`scripts/proof/trace.py`) mirrors.
#[test]
fn trace_renderer_matches_the_pilot_contract() {
    let facts = trace_facts(parse_jsonl(PILOT_TRACE));
    let source = render::render(&facts, TRACE_THEOREM).expect("the pilot trace renders");

    assert!(
        source.starts_with(render::TRACE_MODEL_SOURCE),
        "the trace model travels inside every trace certificate"
    );
    assert!(
        !source.contains("native_decide"),
        "a kernel trace certificate never names compiler-native reduction"
    );
    let expected_tail = "\
def traceEvents : List Event := [
  { seq := 1, kind := \"request\", fields := [(\"action\", \"cards.move\"), (\"from_kind\", \"waiting\"), (\"to_kind\", \"done\")] },
  { seq := 2, kind := \"refusal\", fields := [(\"action\", \"cards.move\"), (\"code\", \"card-move-not-allowed\"), (\"status\", \"409\")] },
  { seq := 3, kind := \"state\", fields := [(\"after\", \"waiting\"), (\"before\", \"waiting\"), (\"subject\", \"card\")] }
]

def traceRequirements : List Requirement := [
  Requirement.refusedWith 2 409 \"card-move-not-allowed\",
  Requirement.stateUnchanged 3 \"card\" \"waiting\"
]

theorem trace_ok : conforms traceRequirements traceEvents = true := by decide
";
    assert!(
        source.ends_with(expected_tail),
        "the trace source format drifted:\n{source}"
    );
    assert_eq!(
        render::model_sha256_for_kind("trace"),
        render::trace_model_sha256(),
        "a trace facts document names the trace model, not the delivery model"
    );
    assert_eq!(
        render::model_sha256_for_kind("slice"),
        render::model_sha256(),
        "every other kind keeps the delivery model digest"
    );

    // Vacuous shapes are refused before rendering: an empty requirement list or an empty event
    // list would make `conforms` trivially true.
    for field in ["requirements", "events"] {
        let mut vacuous = facts.clone();
        vacuous[field] = json!([]);
        let error = render::render(&vacuous, TRACE_THEOREM)
            .expect_err("a vacuous trace facts document is refused");
        assert!(
            matches!(error, render::RenderError::Incomplete(_)),
            "{field}: {error:?}"
        );
        assert!(
            format!("{error:?}").contains(field),
            "the refusal names {field}: {error:?}"
        );
    }

    // Empty string arguments to a requirement are refused too: `zeroEventsRecorded ""` would be
    // true of every trace.
    for requirement in [
        json!({"predicate": "refused_with", "seq": 1, "status": 409, "code": ""}),
        json!({"predicate": "state_unchanged", "seq": 1, "subject": "", "state": "waiting"}),
        json!({"predicate": "state_unchanged", "seq": 1, "subject": "card", "state": ""}),
        json!({"predicate": "event_recorded", "seq": 1, "kind": ""}),
        json!({"predicate": "one_event_recorded", "kind": ""}),
        json!({"predicate": "zero_events_recorded", "kind": ""}),
    ] {
        let mut vacuous = facts.clone();
        vacuous["requirements"] = json!([requirement]);
        let error = render::render(&vacuous, TRACE_THEOREM)
            .expect_err("an empty requirement string argument is refused");
        assert!(
            matches!(error, render::RenderError::Incomplete(_)),
            "empty requirement string: {error:?}"
        );
        assert!(
            format!("{error:?}").contains("is empty"),
            "the refusal names the empty argument: {error:?}"
        );
    }

    // A non-conforming trace still renders: the kernel is what refuses it, not the renderer.
    let mut tampered = facts.clone();
    tampered["events"][1]["fields"]["status"] = json!("200");
    let tampered_source =
        render::render(&tampered, TRACE_THEOREM).expect("a non-conforming trace still renders");
    assert!(
        tampered_source.ends_with("by decide\n"),
        "the per-run theorem is still closed by kernel reduction"
    );
}

/// A created project's board and its template lanes, by kind.
struct Board {
    project_id: String,
    board_id: String,
    lanes: HashMap<String, String>,
}

impl Board {
    fn lane(&self, kind: &str) -> &str {
        self.lanes
            .get(kind)
            .unwrap_or_else(|| panic!("no {kind} lane"))
    }

    fn lane_kind(&self, list_id: &str) -> String {
        self.lanes
            .iter()
            .find(|(_, id)| id.as_str() == list_id)
            .map(|(kind, _)| kind.clone())
            .unwrap_or_else(|| panic!("no lane kind for list {list_id}"))
    }
}

async fn board_fixture(title: &str) -> (support::Pg, support::Running, support::Seeded, Board) {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    conveyor_store::seed::catalogue(&pg.owner)
        .await
        .expect("the catalogue seed");
    matrix::clear_cache_for(seeded.tenant);
    proof::prover().await;
    proof::seal_lean4(&pg, seeded.tenant).await;
    let running = support::Running::start(&pg).await;

    let (status, created) = running
        .invoke(
            "projects.create",
            "dev:alice",
            json!({"title": title, "project_type_code": "delivery"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{created}");
    let project_id = id_of(output(&created), "id");
    let (status, view) = running
        .invoke(
            "projects.get",
            "dev:alice",
            json!({"id": project_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{view}");
    let board_id = id_of(&output(&view)["boards"][0], "id");
    let (status, board) = running
        .invoke(
            "boards.get",
            "dev:alice",
            json!({"id": board_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{board}");
    let mut lanes = HashMap::new();
    for row in output(&board)["lists"].as_array().expect("lists") {
        lanes.insert(
            row["list"]["kind"].as_str().expect("kind").to_owned(),
            id_of(&row["list"], "id"),
        );
    }
    (
        pg,
        running,
        seeded,
        Board {
            project_id,
            board_id,
            lanes,
        },
    )
}

/// @verify=TRACE-GRADE — the pilot trace is emitted from the shipped board path, checked and
/// recorded through the proof actions as `traced`, and refused by an `extracted` gate floor.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn svc_10_2_pilot_trace_is_traced_and_refused_by_an_extracted_floor() {
    let (pg, running, seeded, board) = board_fixture("trace pilot svc-10.2").await;
    let active = board.lane("active").to_owned();
    let waiting = board.lane("waiting").to_owned();
    let done = board.lane("done").to_owned();

    // A feature card on `active`, moved legally to `waiting` (feature.waiting allows active|archive).
    let (status, _, created) = running
        .invoke_full(
            "cards.create",
            "dev:alice",
            json!({
                "board_id": board.board_id,
                "list_id": active,
                "name": "Trace pilot card",
                "card_type_code": "feature",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{created}");
    let card_id = id_of(output(&created), "id");

    let (status, _, moved) = running
        .invoke_full(
            "cards.move",
            "dev:alice",
            json!({"id": card_id, "list_id": waiting}),
            Some("\"1\""),
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{moved}");
    let before_kind = board.lane_kind(&id_of(output(&moved), "list_id"));
    assert_eq!(before_kind, "waiting");

    // The scenario: `waiting -> done` is not in the `feature` matrix, so the move is refused 409.
    let events_before: i64 = sqlx::query_scalar("SELECT count(*) FROM event WHERE tenant_id = $1")
        .bind(seeded.tenant_id)
        .fetch_one(&pg.super_pool)
        .await
        .expect("count events before the refused move");
    let (status, refused) = running
        .invoke(
            "cards.move",
            "dev:alice",
            json!({"id": card_id, "list_id": done}),
            Some("\"2\""),
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{refused}");
    let code = refused["type"]
        .as_str()
        .expect("the refusal slug")
        .to_owned();
    assert_eq!(code, "card-move-not-allowed");
    let events_after: i64 = sqlx::query_scalar("SELECT count(*) FROM event WHERE tenant_id = $1")
        .bind(seeded.tenant_id)
        .fetch_one(&pg.super_pool)
        .await
        .expect("count events after the refused move");
    assert_eq!(
        events_after, events_before,
        "a refused move writes no domain event"
    );

    // The card kept its state: still in the same lane at the same version.
    let (read_status, observed) = running
        .invoke(
            "cards.get",
            "dev:alice",
            json!({"id": card_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(read_status, 200, "{observed}");
    let card = &output(&observed)["card"];
    let after_kind = board.lane_kind(card["list_id"].as_str().expect("the card's list"));
    assert_eq!(after_kind, before_kind, "the card keeps its state");
    assert_eq!(card["version"], 2, "no version bump on a refusal");

    // The trace emitted from the observed response, status and states.
    let to_kind = "done";
    let trace_text = format!(
        "{{\"seq\":1,\"kind\":\"request\",\"fields\":{{\"action\":\"cards.move\",\
         \"from_kind\":\"{before_kind}\",\"to_kind\":\"{to_kind}\"}}}}\n\
         {{\"seq\":2,\"kind\":\"refusal\",\"fields\":{{\"action\":\"cards.move\",\
         \"status\":\"{status}\",\"code\":\"{code}\"}}}}\n\
         {{\"seq\":3,\"kind\":\"state\",\"fields\":{{\"subject\":\"card\",\
         \"before\":\"{before_kind}\",\"after\":\"{after_kind}\"}}}}\n"
    );
    assert_eq!(
        trace_text, PILOT_TRACE,
        "the committed pilot trace is exactly what the shipped board path emitted"
    );

    // Build the facts from the just-observed trace and render through `proofs.render`.
    let facts = trace_facts(parse_jsonl(&trace_text));
    let facts_text = facts.to_string();
    let rendered = conveyor_actions::invoke(
        &pg.runtime,
        conveyor_actions::registry(),
        seeded.tenant,
        proof::request(
            "proofs.render",
            seeded.user_id,
            json!({"facts_canonical": facts_text, "theorem": TRACE_THEOREM}),
            None,
        ),
    )
    .await
    .expect("proofs.render");
    assert_eq!(rendered.status, 200, "{}", rendered.body);
    let rendered = output(&rendered.body);
    assert_eq!(
        rendered["model_sha256"],
        json!(render::trace_model_sha256()),
        "the trace facts render against the trace model"
    );
    let source = rendered["lean_source"]
        .as_str()
        .expect("the rendered source")
        .to_owned();
    assert!(
        source.contains(
            "theorem trace_ok : conforms traceRequirements traceEvents = true := by decide"
        ),
        "{source}"
    );

    // Check through the declared prover action, then record through `proofs.record`.
    let (key, check_input) = proof::check(&pg, &seeded, &source).await;
    let outcome = conveyor_actions::invoke(
        &pg.runtime,
        conveyor_actions::registry(),
        seeded.tenant,
        proof::request(
            "proofs.record",
            seeded.user_id,
            json!({
                "action": "lean4.check",
                "idempotency_key": key,
                "invocation_input": check_input,
                "subject_type": "card",
                "subject_id": card_id,
                "spec_name": "docs/SPEC_V2.md",
                "spec_sha256": facts["spec_sha256"],
                "facts_canonical": facts_text,
                "theorem": TRACE_THEOREM,
                "trust": "kernel",
            }),
            None,
        ),
    )
    .await
    .expect("proofs.record");
    assert_eq!(outcome.status, 201, "{}", outcome.body);
    let stored = output(&outcome.body);
    assert_eq!(stored["link_grade"], "traced", "derived from kind = trace");
    assert_eq!(stored["trust"], "kernel", "closed by `decide`, not native");
    assert_eq!(stored["verdict"], "proven");
    assert_eq!(stored["spec_sha256"], facts["spec_sha256"]);
    let proof_id = id_of(stored, "id");

    // Gate floor: `traced` refuses a policy requiring `extracted`, and satisfies a `traced` floor.
    let gate = |grade: &str| {
        json!({
            "project_id": board.project_id,
            "gate": "release",
            "kind": "programme",
            "description": "the traced link-grade floor",
            "require_evidence": true,
            "evidence": [{"kind": "lean_proof", "id": proof_id}],
            "pinned_spec_sha256": facts["spec_sha256"],
            "required_link_grade": grade,
        })
    };
    let refused = conveyor_actions::invoke(
        &pg.runtime,
        conveyor_actions::registry(),
        seeded.tenant,
        proof::request("approvals.request", seeded.user_id, gate("extracted"), None),
    )
    .await
    .expect_err("a traced certificate cannot pass an extracted floor");
    assert_eq!(refused.status, 422, "{refused:?}");
    assert_eq!(
        refused.code, "gate_evidence_proof_link_grade",
        "{refused:?}"
    );
    assert!(
        refused.detail.contains("traced") && refused.detail.contains("extracted"),
        "the refusal names both grades: {refused:?}"
    );

    let admitted = conveyor_actions::invoke(
        &pg.runtime,
        conveyor_actions::registry(),
        seeded.tenant,
        proof::request("approvals.request", seeded.user_id, gate("traced"), None),
    )
    .await
    .expect("a traced certificate satisfies a traced floor");
    assert_eq!(admitted.status, 200, "{}", admitted.body);

    running.shutdown().await;
}

/// The link grade is derived from the facts `kind`, never from a caller field: a slice facts
/// document that claims `traced` is still recorded as `assumed`.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_traced_claim_cannot_be_supplied_by_the_caller() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    proof::prover().await;
    proof::seal_lean4(&pg, seeded.tenant).await;

    let mut facts = proof::facts("caller-claims-traced");
    facts["link_grade"] = json!("traced");
    let source = proof::source(&facts);
    let (key, input) = proof::check(&pg, &seeded, &source).await;
    let outcome = conveyor_actions::invoke(
        &pg.runtime,
        conveyor_actions::registry(),
        seeded.tenant,
        proof::request(
            "proofs.record",
            seeded.user_id,
            proof::record_input(
                &key,
                &input,
                Uuid::now_v7(),
                &facts,
                proof::THEOREM,
                "kernel",
            ),
            None,
        ),
    )
    .await
    .expect("proofs.record");
    assert_eq!(outcome.status, 201, "{}", outcome.body);
    assert_eq!(
        output(&outcome.body)["link_grade"],
        "assumed",
        "only kind = trace derives traced; a caller's claim is ignored"
    );
}

/// Record a trace facts document through `proofs.record` with a valid prover invocation, so the
/// refusal under test is the renderer's facts check, not a missing invocation.
async fn record_trace_facts(
    pg: &support::Pg,
    seeded: &support::Seeded,
    pilot_source: &str,
    facts: &Value,
) -> Result<conveyor_actions::InvokeOutcome, conveyor_actions::ActionError> {
    let spec_sha256 = facts["spec_sha256"].clone();
    let facts_text = facts.to_string();
    let (key, check_input) = proof::check(pg, seeded, pilot_source).await;
    conveyor_actions::invoke(
        &pg.runtime,
        conveyor_actions::registry(),
        seeded.tenant,
        proof::request(
            "proofs.record",
            seeded.user_id,
            json!({
                "action": "lean4.check",
                "idempotency_key": key,
                "invocation_input": check_input,
                "subject_type": "card",
                "subject_id": Uuid::now_v7().to_string(),
                "spec_name": "docs/SPEC_V2.md",
                "spec_sha256": spec_sha256,
                "facts_canonical": facts_text,
                "theorem": TRACE_THEOREM,
                "trust": "kernel",
            }),
            None,
        ),
    )
    .await
}

/// A caller that skips the producer and sends a trace facts document with an empty `requirements`
/// list, empty `events`, or an empty requirement string argument (`zero_events_recorded kind ""`)
/// straight to `proofs.record` is refused before a certificate is written.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_vacuous_trace_facts_document_is_refused_by_proofs_record() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    proof::prover().await;
    proof::seal_lean4(&pg, seeded.tenant).await;

    let pilot_facts = trace_facts(parse_jsonl(PILOT_TRACE));
    let pilot_source = render::render(&pilot_facts, TRACE_THEOREM).expect("pilot renders");

    for field in ["requirements", "events"] {
        let mut facts = pilot_facts.clone();
        facts[field] = json!([]);
        let error = record_trace_facts(&pg, &seeded, &pilot_source, &facts)
            .await
            .expect_err("a vacuous trace facts document cannot back a traced certificate");
        assert_eq!(error.status, 422, "{field}: {error:?}");
        assert_eq!(error.code, "proof_facts_incomplete", "{field}: {error:?}");
        assert!(
            error.detail.contains(field),
            "the refusal names the empty field: {field}: {error:?}"
        );
    }

    let mut empty_kind = pilot_facts.clone();
    empty_kind["requirements"] = json!([{"predicate": "zero_events_recorded", "kind": ""}]);
    let error = record_trace_facts(&pg, &seeded, &pilot_source, &empty_kind)
        .await
        .expect_err("an empty requirement kind cannot back a traced certificate");
    assert_eq!(error.status, 422, "{error:?}");
    assert_eq!(error.code, "proof_facts_incomplete", "{error:?}");
    assert!(
        error.detail.contains("kind") && error.detail.contains("is empty"),
        "the refusal names the empty kind: {error:?}"
    );
}
