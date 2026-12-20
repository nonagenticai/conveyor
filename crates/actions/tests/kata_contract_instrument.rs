//! v1-p119-1 (#976): the contract-test instrument class and the schema-drift kata.
//!
//! A published tool records its destination action's declared output schema — the **contract**.
//! `tools.contract_check` feeds a destination's answer back through that contract; a document
//! that no longer matches is refused `422 contract_drift` with a signature, and that signature
//! opens a kata whose instrument is the tool and whose threshold is the sentence
//! "drift detected and refused with a typed error; contract test green".

#[path = "support/mod.rs"]
mod support;

use conveyor_store::begin_scoped;
use serde_json::{Value, json};
use uuid::Uuid;

const TOKEN: &str = "dev:alice";

const THRESHOLD: &str = "drift detected and refused with a typed error; contract test green";

/// One published toolkit and one published tool carrying `output_schema` as its contract.
async fn contract_tool(pg: &support::Pg, seeded: &support::Seeded, output_schema: &Value) -> Uuid {
    let mut tx = begin_scoped(&pg.owner, seeded.tenant)
        .await
        .expect("a scoped write");
    let toolkit_id: Uuid = sqlx::query_scalar(
        "INSERT INTO toolkit (tenant_id, key, toolkit_version, title, service, auth_adapter,
                              owner, status)
         VALUES ($1, 'coding', 1, 'coding toolkit', 'coding', 'none', 'platform', 'published')
         RETURNING id",
    )
    .bind(seeded.tenant.as_uuid())
    .fetch_one(&mut *tx)
    .await
    .expect("insert the toolkit");
    let tool_id: Uuid = sqlx::query_scalar(
        "INSERT INTO tool (tenant_id, toolkit_id, key, input_schema, output_schema, effect,
                           timeout_secs, handler_action, status)
         VALUES ($1, $2, 'jobs.create', '{\"type\":\"object\"}'::jsonb, $3, 'read', 30,
                 'tools.dispatch', 'published')
         RETURNING id",
    )
    .bind(seeded.tenant.as_uuid())
    .bind(toolkit_id)
    .bind(output_schema)
    .fetch_one(&mut *tx)
    .await
    .expect("insert the tool");
    tx.commit().await.expect("commit the tool fixture");
    tool_id
}

/// The recorded contract every test checks against: a document with a `jobs` array.
fn contract() -> Value {
    json!({
        "type": "object",
        "required": ["jobs"],
        "properties": { "jobs": { "type": "array" } }
    })
}

#[tokio::test]
async fn a_contract_instrument_kata_records_its_threshold() {
    let pg = support::Pg::fresh().await;
    let anchor = support::kata::kata_tenant(&pg).await;
    let running = support::Running::start(&pg).await;
    let tool_id = contract_tool(&pg, &anchor.seeded, &contract()).await;

    let (status, body) = running
        .invoke(
            "kata.open",
            anchor.token,
            json!({
                "job_binding_id": anchor.binding_id,
                "target_tenant_id": anchor.target_tenant_id,
                "signature": "contract:coding.jobs.create:jobs",
                "title": "The jobs contract drifted",
                "target_surface": "tool",
                "target_ref": "coding.jobs.create",
                "instrument_kind": "contract",
                "instrument_id": tool_id,
                "threshold_text": THRESHOLD,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    assert_eq!(body["output"]["instrument_kind"], "contract");
    assert_eq!(body["output"]["instrument_id"], tool_id.to_string());
    assert_eq!(body["output"]["threshold_text"], THRESHOLD);
    assert!(
        body["output"]["threshold"].is_null(),
        "a contract kata carries no numeric threshold"
    );

    // The row reads back unchanged through the one read.
    let kata_id = body["output"]["id"].as_str().expect("kata id").to_owned();
    let (status, body) = running
        .invoke(
            "kata.get",
            anchor.token,
            json!({"id": kata_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["output"]["instrument_kind"], "contract");
    assert_eq!(body["output"]["threshold_text"], THRESHOLD);
}

#[tokio::test]
async fn a_schema_drift_is_refused_with_a_typed_signature() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;
    contract_tool(&pg, &seeded, &contract()).await;

    // The destination answered a document with no `jobs` array: the contract drifted.
    let (status, body) = running
        .invoke(
            "tools.contract_check",
            TOKEN,
            json!({ "tool": "coding.jobs.create", "observed": { "not_jobs": 1 } }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(body["type"], "contract_drift");
    let signature = body["current"]["signature"]
        .as_str()
        .expect("the drift signature");
    assert!(
        signature.starts_with("contract:coding.jobs.create:"),
        "the signature names the contract and the drifted field: {signature}"
    );
    assert_eq!(body["current"]["contract"], "coding.jobs.create");
    assert_eq!(body["current"]["threshold"], THRESHOLD);
    assert!(
        body["errors"]
            .as_array()
            .is_some_and(|errors| !errors.is_empty()),
        "the refusal carries the field errors: {body}"
    );

    // A conforming answer passes the same check.
    let (status, body) = running
        .invoke(
            "tools.contract_check",
            TOKEN,
            json!({ "tool": "coding.jobs.create", "observed": { "jobs": [] } }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["output"]["ok"], true);
}

#[tokio::test]
async fn a_schema_drift_opens_a_kata_with_a_contract_instrument() {
    let pg = support::Pg::fresh().await;
    let anchor = support::kata::kata_tenant(&pg).await;
    let running = support::Running::start(&pg).await;
    let tool_id = contract_tool(&pg, &anchor.seeded, &contract()).await;

    // The drift.
    let (status, body) = running
        .invoke(
            "tools.contract_check",
            anchor.token,
            json!({ "tool": "coding.jobs.create", "observed": "not even an object" }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{body}");
    let signature = body["current"]["signature"]
        .as_str()
        .expect("the drift signature")
        .to_owned();
    let threshold = body["current"]["threshold"]
        .as_str()
        .expect("the threshold the drift records")
        .to_owned();
    assert_eq!(threshold, THRESHOLD);

    // The signature opens the kata: the drift becomes a tracked improvement.
    let (status, body) = running
        .invoke(
            "kata.open",
            anchor.token,
            json!({
                "job_binding_id": anchor.binding_id,
                "target_tenant_id": anchor.target_tenant_id,
                "signature": signature,
                "title": "The coding jobs contract drifted",
                "target_surface": "tool",
                "target_ref": "coding.jobs.create",
                "instrument_kind": "contract",
                "instrument_id": tool_id,
                "threshold_text": threshold,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    assert_eq!(body["output"]["signature"], signature);
    assert_eq!(body["output"]["instrument_kind"], "contract");
    assert_eq!(body["output"]["threshold_text"], THRESHOLD);
    assert_eq!(body["output"]["target_surface"], "tool");
}
