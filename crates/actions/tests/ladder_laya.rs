//! S21 step 10 (#656) — the L1 laya gate's acceptance, over real HTTP, real Postgres and a stub
//! laya.
//!
//! The L1 path is three calls: `ladder.prepare` builds the laya wire document from the effective
//! policy and the authored option set, `laya.classify` performs the engine-owned external call,
//! and `ladder.evaluate` records a decision only from that recorded exchange. A verdict in a
//! request is never evidence; an outage is never a pass; an authored menu is the only menu.
//!
//! `@verify=the_precheck_call_records_the_case` — P1–P3 (the case is the ladder's, the decision
//! cites the call; options are authored, versioned rows; the fail policy is applied and
//! `fire_when` decides whether to ask).
//!
//! `CONVEYOR_EXTERNAL_LAYA_URL` is process-global, so the laya tests hold [`LAYA_ENV`] for their
//! stub's lifetime.

use crate::support;

use serde_json::{Value, json};
use uuid::Uuid;

const TOKEN: &str = "dev:alice";
const KIND: &str = "gate.precheck";
const GATE: &str = "capability_ready";
const OPEN_GATE: &str = "capability_open";
const QUESTION: &str = "Is the capability ready for the gate?";

/// `CONVEYOR_EXTERNAL_LAYA_URL` is process-wide and each test needs its own answer document,
/// so the laya tests hold this lock for their whole body. The refusals that never reach the
/// external call do not take it.
static LAYA_ENV: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

fn facts() -> Value {
    json!({"card": "card-1", "pin": "knowledge@7"})
}

fn out(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

fn id_of(value: &Value, field: &str) -> String {
    value[field]
        .as_str()
        .unwrap_or_else(|| panic!("{field} is not a string in {value}"))
        .to_owned()
}

/// The RFC 9457 problem `type` a refusal carries.
fn problem(body: &Value) -> &str {
    body["type"].as_str().unwrap_or_default()
}

async fn fixture() -> (support::Pg, support::Running, support::Seeded, String) {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    conveyor_store::seed::catalogue(&pg.owner)
        .await
        .expect("the catalogue seed");
    let running = support::Running::start(&pg).await;
    let (status, body) = running
        .invoke(
            "laya_configs.create",
            TOKEN,
            json!({"model_ref": "jev-latest", "timeout_ms": 2500}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let config = id_of(out(&body), "id");
    (pg, running, seeded, config)
}

async fn seal_laya_token(pg: &support::Pg, seeded: &support::Seeded) {
    let mut tx = conveyor_store::begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope the laya token");
    // The per-tenant bearer for the canonical `decision_model` row lives under the canonical
    // credential name; migration 0267 dropped the legacy `laya.token` alias (#3334).
    conveyor_store::secret::create_secret_tx(
        &mut tx,
        seeded.tenant,
        "decision_model.token",
        b"test-laya-token",
        "tenant",
    )
    .await
    .expect("seal the laya token");
    tx.commit().await.expect("commit the laya token");
}

/// Register the tenant's `decision_model` row at a stub answering `answer` for the ladder's one
/// question (`decision`).
async fn laya_stub(pg: &support::Pg, seeded: &support::Seeded, answer: Value) -> support::LayaStub {
    let stub = support::LayaStub::start(json!({"answers": {"decision": answer}})).await;
    support::register_service_endpoint(pg, seeded.tenant, "decision_model", &stub.base, None).await;
    stub
}

async fn create_policy(
    running: &support::Running,
    gate: &str,
    meta: Value,
    fire_when: Option<Value>,
    fail_policy: &str,
    action: &str,
) -> (String, String) {
    let mut input = json!({
        "kind": KIND,
        "gate": gate,
        "threshold": 0.8,
        "fail_policy": fail_policy,
        "action": action,
        "meta": meta,
    });
    if let Some(fire_when) = fire_when {
        input["fire_when"] = fire_when;
    }
    let (status, headers, body) = running
        .invoke_full("decision_policies.create", TOKEN, input, None, None, None)
        .await;
    assert_eq!(status, 201, "{body}");
    let etag = headers.get("etag").cloned().expect("an ETag on create");
    (id_of(out(&body), "id"), etag)
}

/// Author and publish the tenant's option set for a case; returns the published view.
async fn author_options(running: &support::Running, options: Value) -> Value {
    let (status, created) = running
        .invoke(
            "decision_options.create",
            TOKEN,
            json!({"kind": KIND, "gate": GATE, "options": options}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{created}");
    let id = id_of(out(&created), "id");
    let (status, published) = running
        .invoke(
            "decision_options.publish",
            TOKEN,
            json!({"id": id}),
            Some("1"),
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{published}");
    out(&published).clone()
}

/// `ladder.prepare`: the wire document and its idempotency hash for the case.
async fn prepare(running: &support::Running, gate: &str) -> (u16, Value) {
    running
        .invoke(
            "ladder.prepare",
            TOKEN,
            json!({
                "kind": KIND,
                "gate": gate,
                "question": QUESTION,
                "input": facts(),
            }),
            None,
            None,
            None,
        )
        .await
}

/// `laya.classify` with the cited idempotency key.
async fn classify(running: &support::Running, request: Value, key: &str) -> (u16, Value) {
    running
        .invoke("laya.classify", TOKEN, request, None, Some(key), None)
        .await
}

/// `ladder.evaluate` citing the key its `laya.classify` call used, for the given facts.
async fn evaluate(
    running: &support::Running,
    gate: &str,
    facts: &Value,
    laya_key: &str,
) -> (u16, Value) {
    running
        .invoke(
            "ladder.evaluate",
            TOKEN,
            json!({
                "kind": KIND,
                "gate": gate,
                "question": QUESTION,
                "input": facts,
                "laya_key": laya_key,
            }),
            None,
            None,
            None,
        )
        .await
}

async fn decision_count(pg: &support::Pg, seeded: &support::Seeded) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM decision WHERE tenant_id = $1 AND kind = $2")
        .bind(seeded.tenant.as_uuid())
        .bind(KIND)
        .fetch_one(&pg.super_pool)
        .await
        .expect("count decisions")
}

async fn laya_rows(pg: &support::Pg, seeded: &support::Seeded) -> i64 {
    sqlx::query_scalar(
        "SELECT count(*) FROM decision WHERE tenant_id = $1 AND kind = $2 AND rung = 'laya'",
    )
    .bind(seeded.tenant.as_uuid())
    .bind(KIND)
    .fetch_one(&pg.super_pool)
    .await
    .expect("count laya decisions")
}

// ── P1 — the case is the ladder's, and the decision cites the call ──────────────────────────

/// @verify=the_precheck_call_records_the_case
/// P1.1 — the ladder builds `{model, state, questions}` from the effective policy and the laya
/// config, and the engine records the call under its key with the case's input hash and laya's
/// response.
#[tokio::test(flavor = "multi_thread")]
async fn the_precheck_call_records_the_case() {
    let _guard = LAYA_ENV.lock().await;
    let (pg, running, seeded, _config) = fixture().await;
    seal_laya_token(&pg, &seeded).await;
    create_policy(&running, GATE, json!({}), None, "closed", "handover").await;
    let stub = laya_stub(&pg, &seeded, json!({"score": 0.9})).await;

    let (status, prepared) = prepare(&running, GATE).await;
    assert_eq!(status, 200, "{prepared}");
    let request = out(&prepared)["request"].clone();
    assert_eq!(request["model"], json!("jev-latest"), "{request}");
    let state = request["state"].as_str().expect("state is a string");
    assert!(!state.is_empty(), "{state}");
    assert!(state.contains(QUESTION), "{state}");
    assert!(state.contains("knowledge@7"), "{state}");
    assert_eq!(
        request["questions"]["decision"]["type"],
        json!("score"),
        "{request}"
    );
    assert_eq!(
        request["questions"]["decision"]["criteria"],
        json!(["rejected", "accepted"]),
        "{request}"
    );
    let request_hash = out(&prepared)["request_hash"]
        .as_str()
        .expect("a request hash")
        .to_owned();
    assert!(request_hash.starts_with("fnv1a64:"), "{request_hash}");

    let (status, classified) = classify(&running, request, "key-precheck").await;
    assert_eq!(status, 200, "{classified}");
    assert_eq!(stub.calls(), 1, "the engine made exactly one laya call");
    assert_eq!(
        laya_rows(&pg, &seeded).await,
        0,
        "classify alone records no decision"
    );

    // The engine recorded the call under the key, hashed the case and stored laya's response.
    let stored: Option<(String, Option<i32>, Option<Value>)> = sqlx::query_as(
        "SELECT request_hash, status_code, response
           FROM idempotency_key
          WHERE tenant_id = $1 AND scope = $2 AND key = $3",
    )
    .bind(seeded.tenant.as_uuid())
    .bind("laya.classify")
    .bind("key-precheck")
    .fetch_optional(&pg.super_pool)
    .await
    .expect("read the recorded call");
    let (stored_hash, stored_status, stored_response) = stored.expect("the call under the key");
    assert_eq!(stored_hash, request_hash);
    assert_eq!(stored_status, Some(200));
    let stored_response = stored_response.expect("the stored response");
    assert_eq!(
        stored_response["output"]["answers"]["decision"]["score"],
        json!(0.9),
        "{stored_response}"
    );

    let (action, outcome, input_hash): (String, String, String) = sqlx::query_as(
        "SELECT action, outcome, input_hash
           FROM action_invocation
          WHERE tenant_id = $1 AND idempotency_key = $2
          ORDER BY created_at DESC
          LIMIT 1",
    )
    .bind(seeded.tenant.as_uuid())
    .bind("key-precheck")
    .fetch_one(&pg.super_pool)
    .await
    .expect("read the invocation");
    assert_eq!(action, "laya.classify");
    assert_eq!(outcome, "ok");
    assert_eq!(input_hash, request_hash);
}

/// @verify=the_precheck_call_records_the_case
/// P1.2 — the decision cites the recorded exchange: the answer, confidence and probabilities
/// come from the stored response, the latency is the invocation's measured duration, and the
/// row names the invocation and the case hash.
#[tokio::test(flavor = "multi_thread")]
async fn evaluate_derives_the_verdict_from_the_recording() {
    let _guard = LAYA_ENV.lock().await;
    let (pg, running, seeded, _config) = fixture().await;
    seal_laya_token(&pg, &seeded).await;
    create_policy(&running, GATE, json!({}), None, "closed", "handover").await;
    let answer = json!({
        "score": 0.9,
        "probabilities": {"0": 0.1, "1": 0.9}
    });
    let stub = laya_stub(&pg, &seeded, answer.clone()).await;

    let (status, prepared) = prepare(&running, GATE).await;
    assert_eq!(status, 200, "{prepared}");
    let request = out(&prepared)["request"].clone();
    let request_hash = out(&prepared)["request_hash"]
        .as_str()
        .expect("a request hash")
        .to_owned();
    let (status, classified) = classify(&running, request, "key-recording").await;
    assert_eq!(status, 200, "{classified}");
    let (status, decided) = evaluate(&running, GATE, &facts(), "key-recording").await;
    assert_eq!(status, 201, "{decided}");
    let decision = out(&decided);
    assert_eq!(decision["rung"], "laya", "{decision}");
    assert_eq!(decision["answer"], "0.9", "{decision}");
    assert_eq!(decision["confidence"], 0.9, "{decision}");
    assert_eq!(
        decision["probabilities"],
        json!({"0": 0.1, "1": 0.9}),
        "{decision}"
    );
    assert_eq!(decision["outcome"], "accepted", "{decision}");
    assert_eq!(decision["laya_request_hash"], request_hash, "{decision}");
    let expected_response_hash = conveyor_actions::spec::sha256_hex(
        &serde_json::to_vec(&json!({"answers": {"decision": answer.clone()}}))
            .expect("the answer document"),
    );
    assert_eq!(
        decision["laya_response_hash"], expected_response_hash,
        "{decision}"
    );
    assert!(
        decision["input_hash"]
            .as_str()
            .is_some_and(|hash| hash.len() == 64),
        "the decision carries the case digest: {decision}"
    );

    let invocation_id = decision["laya_invocation_id"]
        .as_str()
        .expect("the invocation id");
    let (action, duration_ms, key): (String, i32, Option<String>) = sqlx::query_as(
        "SELECT action, duration_ms, idempotency_key
           FROM action_invocation
          WHERE id = $1::uuid",
    )
    .bind(invocation_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("read the cited invocation");
    assert_eq!(action, "laya.classify");
    assert_eq!(key.as_deref(), Some("key-recording"));
    assert_eq!(
        decision["latency_ms"].as_i64(),
        Some(i64::from(duration_ms)),
        "{decision}"
    );
    let meta = &decision["meta"];
    assert_eq!(meta["laya_call_key"], json!("key-recording"), "{meta}");
    assert_eq!(meta["laya_invocation_id"], json!(invocation_id), "{meta}");
    assert!(
        meta["case_sha256"]
            .as_str()
            .is_some_and(|hash| hash.len() == 64),
        "the decision cites the case hash: {meta}"
    );
    assert_eq!(stub.calls(), 1);
    assert_eq!(laya_rows(&pg, &seeded).await, 1);
    assert_eq!(decision_count(&pg, &seeded).await, 1);
}

/// @verify=the_precheck_call_records_the_case
/// P1.3 — a caller-supplied answer, confidence, probabilities or latency is refused and writes
/// no decision.
#[tokio::test(flavor = "multi_thread")]
async fn a_caller_supplied_confidence_is_refused() {
    let (pg, running, seeded, _config) = fixture().await;
    create_policy(&running, GATE, json!({}), None, "closed", "handover").await;

    for (field, value) in [
        ("answer", json!("accept")),
        ("confidence", json!(0.99)),
        ("probabilities", json!({"accept": 0.99})),
        ("latency_ms", json!(4)),
    ] {
        let mut input = json!({
            "kind": KIND,
            "gate": GATE,
            "question": QUESTION,
            "input": facts(),
            "laya_key": "never-called",
        });
        input[field] = value;
        let (status, refused) = running
            .invoke("ladder.evaluate", TOKEN, input, None, None, None)
            .await;
        assert_eq!(status, 422, "{field}: {refused}");
        assert_eq!(
            problem(&refused),
            "caller_supplied_verdict",
            "{field}: {refused}"
        );
    }
    assert_eq!(decision_count(&pg, &seeded).await, 0);
}

/// @verify=the_precheck_call_records_the_case
/// P1.4 — a key whose recorded input hash names another case is refused `422 laya_call_unverified`
/// and writes no row.
#[tokio::test(flavor = "multi_thread")]
async fn a_call_for_another_case_is_refused() {
    let _guard = LAYA_ENV.lock().await;
    let (pg, running, seeded, _config) = fixture().await;
    seal_laya_token(&pg, &seeded).await;
    create_policy(&running, GATE, json!({}), None, "closed", "handover").await;
    let stub = laya_stub(&pg, &seeded, json!({"score": 0.9})).await;

    let (status, prepared) = prepare(&running, GATE).await;
    assert_eq!(status, 200, "{prepared}");
    let request = out(&prepared)["request"].clone();
    let (status, classified) = classify(&running, request, "key-case-a").await;
    assert_eq!(status, 200, "{classified}");

    // A different case: its facts are the ones evaluated, the old key is the one cited.
    let other_facts = json!({"card": "card-2", "pin": "knowledge@8"});
    let (status, refused) = evaluate(&running, GATE, &other_facts, "key-case-a").await;
    assert_eq!(status, 422, "{refused}");
    assert_eq!(problem(&refused), "laya_call_unverified", "{refused}");
    assert!(
        refused["detail"]
            .as_str()
            .unwrap_or_default()
            .contains("not this decision's request"),
        "{refused}"
    );
    assert_eq!(decision_count(&pg, &seeded).await, 0, "no decision row");
    assert_eq!(stub.calls(), 1, "the engine did not call laya again");
}

// ── P2 — options are authored, versioned rows ──────────────────────────────────────────────

/// @verify=the_precheck_call_records_the_case
/// P2.1 — the case is a `choice` over the authored keys, and inline options are refused.
#[tokio::test(flavor = "multi_thread")]
async fn the_question_comes_from_the_authored_set() {
    let (_pg, running, _seeded, _config) = fixture().await;
    create_policy(
        &running,
        GATE,
        json!({"question_type": "choice"}),
        None,
        "closed",
        "handover",
    )
    .await;
    let set = author_options(
        &running,
        json!([
            {"key": "accept", "label": "Accept the draft"},
            {"key": "refuse", "label": "Refuse the draft"}
        ]),
    )
    .await;
    assert_eq!(set["version"], json!(2), "{set}");

    let (status, prepared) = prepare(&running, GATE).await;
    assert_eq!(status, 200, "{prepared}");
    let request = out(&prepared)["request"].clone();
    assert_eq!(
        request["questions"]["decision"]["type"],
        json!("choice"),
        "{request}"
    );
    assert_eq!(
        request["questions"]["decision"]["criteria"],
        json!({"accept": "Accept the draft", "refuse": "Refuse the draft"}),
        "the bridge reads a choice's criteria as a map of option -> description: {request}"
    );

    let inline = json!([{"key": "accept", "label": "Accept the draft"}]);
    let (status, refused) = running
        .invoke(
            "ladder.prepare",
            TOKEN,
            json!({
                "kind": KIND,
                "gate": GATE,
                "question": QUESTION,
                "input": facts(),
                "options": inline,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{refused}");
    assert_eq!(problem(&refused), "invalid_input", "{refused}");
    assert_eq!(
        out(&refused)["errors"][0]["code"],
        json!("inline_options"),
        "{refused}"
    );

    let (status, refused) = running
        .invoke(
            "ladder.evaluate",
            TOKEN,
            json!({
                "kind": KIND,
                "gate": GATE,
                "laya_key": "unused",
                "options": inline,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{refused}");
    assert_eq!(problem(&refused), "invalid_input", "{refused}");
    assert_eq!(
        out(&refused)["errors"][0]["code"],
        json!("inline_options"),
        "{refused}"
    );
}

/// @verify=the_precheck_call_records_the_case
/// P2.2 — an answer outside the authored set is refused and writes no decision.
#[tokio::test(flavor = "multi_thread")]
async fn an_answer_outside_the_set_is_refused() {
    let _guard = LAYA_ENV.lock().await;
    let (pg, running, seeded, _config) = fixture().await;
    seal_laya_token(&pg, &seeded).await;
    create_policy(
        &running,
        GATE,
        json!({"question_type": "choice"}),
        None,
        "closed",
        "handover",
    )
    .await;
    author_options(
        &running,
        json!([
            {"key": "accept", "label": "Accept the draft"},
            {"key": "refuse", "label": "Refuse the draft"}
        ]),
    )
    .await;
    let _stub = laya_stub(&pg, &seeded, json!({"choice": "maybe", "confidence": 0.9})).await;

    let (status, prepared) = prepare(&running, GATE).await;
    assert_eq!(status, 200, "{prepared}");
    let request = out(&prepared)["request"].clone();
    let (status, classified) = classify(&running, request, "key-outside").await;
    assert_eq!(status, 200, "{classified}");
    let (status, refused) = evaluate(&running, GATE, &facts(), "key-outside").await;
    assert_eq!(status, 422, "{refused}");
    assert_eq!(problem(&refused), "laya_answer_not_in_options", "{refused}");
    assert_eq!(decision_count(&pg, &seeded).await, 0);
}

/// @verify=the_precheck_call_records_the_case
/// P2.3 — a declared `choice` with no authored set is refused, never answered from free text.
#[tokio::test(flavor = "multi_thread")]
async fn a_case_without_an_authored_set_is_refused() {
    let (_pg, running, _seeded, _config) = fixture().await;
    create_policy(
        &running,
        GATE,
        json!({"question_type": "choice"}),
        None,
        "closed",
        "handover",
    )
    .await;

    let (status, refused) = prepare(&running, GATE).await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(problem(&refused), "option_set_missing", "{refused}");

    let (status, refused) = evaluate(&running, GATE, &facts(), "never-called").await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(problem(&refused), "option_set_missing", "{refused}");
}

/// @verify=the_precheck_call_records_the_case
/// P2.4 — authoring a set increments its version and the next case sees the new options.
#[tokio::test(flavor = "multi_thread")]
async fn the_set_version_increments() {
    let (_pg, running, _seeded, _config) = fixture().await;
    create_policy(
        &running,
        GATE,
        json!({"question_type": "choice"}),
        None,
        "closed",
        "handover",
    )
    .await;

    let (status, created) = running
        .invoke(
            "decision_options.create",
            TOKEN,
            json!({
                "kind": KIND,
                "gate": GATE,
                "options": [
                    {"key": "accept", "label": "Accept the draft"},
                    {"key": "refuse", "label": "Refuse the draft"}
                ]
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{created}");
    let set_id = id_of(out(&created), "id");
    assert_eq!(out(&created)["version"], json!(1), "{created}");

    let (status, published) = running
        .invoke(
            "decision_options.publish",
            TOKEN,
            json!({"id": set_id}),
            Some("1"),
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{published}");
    assert_eq!(out(&published)["version"], json!(2), "{published}");

    let (status, updated) = running
        .invoke(
            "decision_options.update",
            TOKEN,
            json!({
                "id": set_id,
                "options": [
                    {"key": "accept", "label": "Accept the draft"},
                    {"key": "refuse", "label": "Refuse the draft"},
                    {"key": "question", "label": "Ask a question"}
                ]
            }),
            Some("2"),
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{updated}");
    assert_eq!(out(&updated)["version"], json!(3), "{updated}");

    let (status, got) = running
        .invoke(
            "decision_options.get",
            TOKEN,
            json!({"kind": KIND, "gate": GATE}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{got}");
    assert_eq!(out(&got)["version"], json!(3), "{got}");

    let (status, prepared) = prepare(&running, GATE).await;
    assert_eq!(status, 200, "{prepared}");
    assert_eq!(
        out(&prepared)["request"]["questions"]["decision"]["criteria"],
        json!({
            "accept": "Accept the draft",
            "refuse": "Refuse the draft",
            "question": "Ask a question"
        }),
        "the next case reads the versioned set: {prepared}"
    );
}

/// @verify=the_precheck_call_records_the_case
/// P2.5 — a choice decision records the authored set's version and rows, not request text.
#[tokio::test(flavor = "multi_thread")]
async fn a_choice_decision_records_the_authored_set() {
    let _guard = LAYA_ENV.lock().await;
    let (pg, running, seeded, _config) = fixture().await;
    seal_laya_token(&pg, &seeded).await;
    create_policy(
        &running,
        GATE,
        json!({"question_type": "choice"}),
        None,
        "closed",
        "handover",
    )
    .await;
    let set = author_options(
        &running,
        json!([
            {"key": "accept", "label": "Accept the draft"},
            {"key": "refuse", "label": "Refuse the draft"}
        ]),
    )
    .await;
    let set_id = id_of(&set, "id");
    let _stub = laya_stub(
        &pg,
        &seeded,
        json!({
            "choice": "accept",
            "confidence": 0.95,
            "probabilities": {"accept": 0.95, "refuse": 0.05}
        }),
    )
    .await;

    let (status, prepared) = prepare(&running, GATE).await;
    assert_eq!(status, 200, "{prepared}");
    let request = out(&prepared)["request"].clone();
    let (status, classified) = classify(&running, request, "key-choice").await;
    assert_eq!(status, 200, "{classified}");
    let (status, decided) = evaluate(&running, GATE, &facts(), "key-choice").await;
    assert_eq!(status, 201, "{decided}");
    let decision = out(&decided);
    assert_eq!(decision["answer"], "accept", "{decision}");
    assert_eq!(decision["outcome"], "accepted", "{decision}");
    assert_eq!(decision["option_set_id"], set_id, "{decision}");
    assert_eq!(decision["option_set_version"], 2, "{decision}");
    assert!(
        decision["option_set_hash"]
            .as_str()
            .is_some_and(|hash| hash.len() == 64),
        "the decision pins the effective option-set hash: {decision}"
    );

    let options: Vec<(String, String)> = sqlx::query_as(
        "SELECT key, label FROM decision_option WHERE decision_id = $1 ORDER BY key",
    )
    .bind(Uuid::parse_str(&id_of(decision, "id")).expect("a decision id"))
    .fetch_all(&pg.super_pool)
    .await
    .expect("read the recorded options");
    assert_eq!(
        options,
        vec![
            ("accept".to_owned(), "Accept the draft".to_owned()),
            ("refuse".to_owned(), "Refuse the draft".to_owned()),
        ],
        "the decision records the authored rows, not the request"
    );
    assert_eq!(decision_count(&pg, &seeded).await, 1);
}

// ── P3 — the fail policy applies, and `fire_when` decides ──────────────────────────────────

/// @verify=the_precheck_call_records_the_case
/// P3.1 — a *recorded* call that completed without a readable answer is recorded `unavailable`
/// with `meta.gate_unavailable = true` and follows the policy's fail action: closed refuses,
/// open+handover escalates; neither is accepted and no laya row is written.
#[tokio::test(flavor = "multi_thread")]
async fn an_outage_follows_the_fail_policy() {
    let _guard = LAYA_ENV.lock().await;
    let (pg, running, seeded, _config) = fixture().await;
    seal_laya_token(&pg, &seeded).await;
    create_policy(&running, GATE, json!({}), None, "closed", "block").await;
    create_policy(&running, OPEN_GATE, json!({}), None, "open", "handover").await;
    let stub = laya_stub(&pg, &seeded, json!({"error": "unavailable"})).await;

    // closed: the outage is a refusal.
    let (status, prepared) = prepare(&running, GATE).await;
    assert_eq!(status, 200, "{prepared}");
    let request = out(&prepared)["request"].clone();
    let (status, classified) = classify(&running, request, "key-closed-outage").await;
    assert_eq!(status, 200, "{classified}");
    let (status, refused) = evaluate(&running, GATE, &facts(), "key-closed-outage").await;
    assert_eq!(status, 503, "{refused}");
    assert_eq!(problem(&refused), "gate_unavailable", "{refused}");
    assert!(
        out(&refused)["detail"]
            .as_str()
            .unwrap_or_default()
            .contains("fail_policy=closed outcome=refused"),
        "{refused}"
    );

    // open + handover: the same outage escalates instead, and nothing is accepted.
    let (status, prepared) = prepare(&running, OPEN_GATE).await;
    assert_eq!(status, 200, "{prepared}");
    let request = out(&prepared)["request"].clone();
    let (status, classified) = classify(&running, request, "key-open-outage").await;
    assert_eq!(status, 200, "{classified}");
    let (status, open) = evaluate(&running, OPEN_GATE, &facts(), "key-open-outage").await;
    assert_eq!(status, 503, "{open}");
    assert_eq!(problem(&open), "gate_unavailable", "{open}");
    assert!(
        out(&open)["detail"]
            .as_str()
            .unwrap_or_default()
            .contains("fail_policy=open outcome=escalated"),
        "{open}"
    );

    let rows: Vec<(String, String, String, Value)> = sqlx::query_as(
        "SELECT rung, outcome, answer, meta
           FROM decision
          WHERE tenant_id = $1 AND kind = $2",
    )
    .bind(seeded.tenant.as_uuid())
    .bind(KIND)
    .fetch_all(&pg.super_pool)
    .await
    .expect("the outage decisions");
    assert_eq!(rows.len(), 2, "{rows:?}");
    let closed = rows
        .iter()
        .find(|row| row.1 == "refused")
        .expect("the closed policy's refusal row");
    assert_eq!(closed.0, "rule", "the fail policy is the rule that decided");
    assert_eq!(closed.2, "unavailable");
    assert_eq!(closed.3["gate_unavailable"], json!(true), "{:?}", closed.3);
    assert_eq!(closed.3["fail_policy"], json!("closed"), "{:?}", closed.3);
    assert_eq!(closed.3["action"], json!("block"), "{:?}", closed.3);

    let open_row = rows
        .iter()
        .find(|row| row.1 == "escalated")
        .expect("the open handover policy's escalation row");
    assert_eq!(open_row.0, "rule");
    assert_eq!(open_row.2, "unavailable");
    assert_eq!(
        open_row.3["gate_unavailable"],
        json!(true),
        "{:?}",
        open_row.3
    );
    assert_eq!(open_row.3["fail_policy"], json!("open"), "{:?}", open_row.3);
    assert_eq!(open_row.3["action"], json!("handover"), "{:?}", open_row.3);
    assert_eq!(stub.calls(), 2, "one call per case");
    assert_eq!(
        laya_rows(&pg, &seeded).await,
        0,
        "an outage never writes a laya decision"
    );
}

/// @verify=the_precheck_call_records_the_case
/// P3.1b — an outage that leaves no completed recorded exchange writes no decision row: the
/// call key is refused `422 laya_call_unverified` and the caller applies the policy.
#[tokio::test(flavor = "multi_thread")]
async fn an_unrecorded_outage_writes_no_decision() {
    let (pg, running, seeded, _config) = fixture().await;
    // Deliberately no `decision_model.token`: `laya.classify` answers 503 and records no completed call.
    create_policy(&running, GATE, json!({}), None, "closed", "handover").await;

    let (status, prepared) = prepare(&running, GATE).await;
    assert_eq!(status, 200, "{prepared}");
    let request = out(&prepared)["request"].clone();
    let (status, failed) = classify(&running, request, "key-unrecorded").await;
    assert_eq!(status, 503, "{failed}");

    let (status, refused) = evaluate(&running, GATE, &facts(), "key-unrecorded").await;
    assert_eq!(status, 422, "{refused}");
    assert_eq!(problem(&refused), "laya_call_unverified", "{refused}");

    // A key no call ever used is the same caller error, never a fabricated decision.
    let (status, never) = evaluate(&running, GATE, &facts(), "never-called").await;
    assert_eq!(status, 422, "{never}");
    assert_eq!(problem(&never), "laya_call_unverified", "{never}");
    assert_eq!(decision_count(&pg, &seeded).await, 0, "no decision row");
}

/// @verify=the_precheck_call_records_the_case
/// P3.2 — a policy whose `fire_when` does not hold is not asked and records no decision.
#[tokio::test(flavor = "multi_thread")]
async fn a_case_that_does_not_fire_is_not_asked() {
    let _guard = LAYA_ENV.lock().await;
    let (pg, running, seeded, _config) = fixture().await;
    seal_laya_token(&pg, &seeded).await;
    let (policy_id, _etag) = create_policy(
        &running,
        GATE,
        json!({}),
        Some(json!({"all_of": [{"gate": "another_gate"}]})),
        "closed",
        "handover",
    )
    .await;
    let stub = laya_stub(&pg, &seeded, json!({"score": 0.9})).await;

    let (status, refused) = prepare(&running, GATE).await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(problem(&refused), "case_not_fired", "{refused}");
    let (status, refused) = evaluate(&running, GATE, &facts(), "never-asked").await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(problem(&refused), "case_not_fired", "{refused}");
    assert_eq!(stub.calls(), 0, "the case was never asked");
    assert_eq!(decision_count(&pg, &seeded).await, 0);

    // Clearing the expression (an explicit `null` on update) makes the policy fire again.
    let (status, cleared) = running
        .invoke(
            "decision_policies.update",
            TOKEN,
            json!({"id": policy_id, "fire_when": null}),
            Some("1"),
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{cleared}");
    assert!(out(&cleared)["fire_when"].is_null(), "{cleared}");
    let (status, prepared) = prepare(&running, GATE).await;
    assert_eq!(status, 200, "{prepared}");
}
