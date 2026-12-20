//! #1462 — the BPMN converter records or refuses the constructs it does not step.
//!
//! The reader accepts a BPMN 2.0 diagram and turns its activities and gateways into draft steps.
//! What it cannot carry — a call activity it did not know, a non-start event's semantics, a flow's
//! name or condition, and an unwalkable order — is now **recorded** on the source of record
//! (`governed_asset.meta.converter_notes`) and on the derived draft's `definition_of_ready`, so a
//! published procedure can never silently present a fallback order or a dropped construct.
//!
//! `cargo test -p conveyor-actions --test procedure_bpmn`.

#[path = "support/mod.rs"]
mod support;

use serde_json::{Value, json};
use uuid::Uuid;

const TOKEN: &str = "dev:alice";

async fn fixture() -> (support::Pg, support::Seeded, support::Running) {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    conveyor_store::seed::catalogue(&pg.owner)
        .await
        .expect("the catalogue seed");
    let running = support::Running::start(&pg).await;
    (pg, seeded, running)
}

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

fn field<'a>(body: &'a Value, name: &str) -> &'a str {
    output(body)[name]
        .as_str()
        .unwrap_or_else(|| panic!("{name} is absent from {body}"))
}

/// The derived SOP's acceptance-criteria texts, in order.
async fn criteria_of(pg: &support::Pg, procedure_id: &str) -> Vec<String> {
    let criteria: Value =
        sqlx::query_scalar("SELECT acceptance_criteria FROM procedure WHERE id = $1")
            .bind(Uuid::parse_str(procedure_id).expect("procedure id"))
            .fetch_one(&pg.super_pool)
            .await
            .expect("the derived SOP");
    criteria
        .as_array()
        .unwrap_or_else(|| panic!("criteria is an array: {criteria}"))
        .iter()
        .map(|entry| entry["criterion"].as_str().unwrap_or_default().to_owned())
        .collect()
}

/// The source of record's `(kind, meta)`.
async fn asset_row(pg: &support::Pg, id: &str) -> (String, Value) {
    sqlx::query_as::<_, (String, Value)>("SELECT kind, meta FROM governed_asset WHERE id = $1")
        .bind(Uuid::parse_str(id).expect("asset id"))
        .fetch_one(&pg.super_pool)
        .await
        .expect("the source asset row")
}

async fn ingest(running: &support::Running, key: &str, diagram: &str) -> (u16, Value) {
    running
        .invoke(
            "procedures.ingest_process",
            TOKEN,
            json!({
                "title": "Synthetic receiving process",
                "process_key": key,
                "source_key": format!("{key}-bpmn"),
                "source": {
                    "kind": "bpmn",
                    "media_type": "application/xml",
                    "filename": "process.bpmn",
                    "text": diagram,
                },
            }),
            None,
            None,
            None,
        )
        .await
}

/// The recorded notes on the source asset, as strings.
fn notes_of(meta: &Value) -> Vec<&str> {
    meta["converter_notes"]
        .as_array()
        .unwrap_or_else(|| panic!("converter_notes is an array: {meta}"))
        .iter()
        .map(|note| {
            note.as_str()
                .unwrap_or_else(|| panic!("a note is a string: {note}"))
        })
        .collect()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_call_activity_is_a_step_or_refused() {
    let (pg, _seeded, running) = fixture().await;
    // `callActivity` is in the reader's accepted subset (the bpmn-modeller skill); before this
    // unit it was accepted by the skill and silently dropped by the converter.
    const DIAGRAM: &str = r#"<definitions>
  <process id="calls" name="Call handling">
    <task id="prepare" name="Prepare"/>
    <callActivity id="call_billing" name="Call billing"/>
  </process>
</definitions>"#;
    let (status, body) = ingest(&running, "call-handling", DIAGRAM).await;
    assert_eq!(status, 201, "{body}");
    assert_eq!(output(&body)["steps"], 2, "{body}");
    // The diagram names no executable action, so the SOP is the human contract and no process
    // is derived; the SOP's criteria still name every activity, including the call activity.
    assert!(
        output(&body).get("process_id").is_none(),
        "a human lifecycle derives no process: {body}"
    );
    let procedure_id = field(&body, "procedure_id").to_owned();
    let criteria = criteria_of(&pg, &procedure_id).await;
    assert_eq!(
        criteria.len(),
        2,
        "the SOP names both activities: {criteria:?}"
    );
    assert_eq!(
        criteria[1],
        "step 2 `Call billing` executes and its declared effect holds"
    );

    // The activities here are generic/automatable, not human tasks: the record must not claim a
    // human lifecycle (the independent audit's finding).
    let source_asset_id = field(&body, "source_asset_id").to_owned();
    let (_, meta) = asset_row(&pg, &source_asset_id).await;
    let notes = notes_of(&meta);
    assert!(
        notes.iter().any(|note| note.contains("no executable step")),
        "a non-human diagram gets the neutral record: {meta}"
    );
    assert!(
        !notes.iter().any(|note| note.contains("human lifecycle")),
        "a non-human diagram is not recorded as a human lifecycle: {meta}"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_unwalkable_graph_is_refused_or_recorded() {
    let (pg, _seeded, running) = fixture().await;
    // The walk from `start` never reaches `orphan`, so the steps keep document order. That
    // fallback used to publish silently; it is now recorded, naming the unreached element.
    const DIAGRAM: &str = r#"<definitions>
  <process id="orphaned" name="Orphaned">
    <startEvent id="start"/>
    <task id="orphan" name="Orphan"/>
    <task id="reachable" name="Reachable"/>
    <sequenceFlow id="flow_1" sourceRef="start" targetRef="reachable"/>
  </process>
</definitions>"#;
    let (status, body) = ingest(&running, "orphaned-handling", DIAGRAM).await;
    assert_eq!(status, 201, "the fallback is recorded, not refused: {body}");
    let procedure_id = field(&body, "procedure_id").to_owned();
    let criteria = criteria_of(&pg, &procedure_id).await;
    let names: Vec<&str> = criteria
        .iter()
        .map(|criterion| criterion.split('`').nth(1).unwrap_or_default())
        .collect();
    assert_eq!(names, vec!["Orphan", "Reachable"]);

    let source_asset_id = field(&body, "source_asset_id").to_owned();
    let (kind, meta) = asset_row(&pg, &source_asset_id).await;
    assert_eq!(kind, "sop_source");
    let notes = notes_of(&meta);
    assert!(
        notes
            .iter()
            .any(|note| note.contains("document order") && note.contains("`orphan` (Orphan)")),
        "the unreached element is named on the source of record: {meta}",
    );

    // The derived procedure carries the same caveat: the reviewer reads it on the draft itself.
    let procedure_id = field(&body, "procedure_id").to_owned();
    let (status, view) = running
        .invoke(
            "procedures.get",
            TOKEN,
            json!({"procedure_id": procedure_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{view}");
    let recorded = output(&view)["definition_of_ready"]["converter_notes"]
        .as_array()
        .unwrap_or_else(|| panic!("the draft names its converter notes: {view}"));
    assert!(
        recorded.iter().any(|note| note
            .as_str()
            .is_some_and(|note| note.contains("`orphan` (Orphan)"))),
        "the draft's DoR carries the fallback note: {view}",
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_gateway_flow_names_an_outcome_and_a_step_flow_is_noted() {
    let (pg, _seeded, running) = fixture().await;
    // #1577: a gateway's flow name/condition names the outcome the run routes on; a non-gateway
    // flow's name is still a recorded loss.
    const DIAGRAM: &str = r#"<definitions>
  <process id="conditions" name="Conditional">
    <startEvent id="start"/>
    <exclusiveGateway id="gate_1" name="Stock?"/>
    <task id="yes" name="Reserve"/>
    <task id="no" name="Back-order"/>
    <endEvent id="end" name="Done"/>
    <sequenceFlow id="flow_1" sourceRef="start" targetRef="gate_1"/>
    <sequenceFlow id="flow_2" name="yes" sourceRef="gate_1" targetRef="yes">
      <conditionExpression>stock &gt; 0</conditionExpression>
    </sequenceFlow>
    <sequenceFlow id="flow_3" name="no" sourceRef="gate_1" targetRef="no"/>
    <sequenceFlow id="flow_4" name="finish" sourceRef="yes" targetRef="end"/>
  </process>
</definitions>"#;
    let (status, body) = ingest(&running, "conditional-handling", DIAGRAM).await;
    assert_eq!(status, 201, "{body}");
    // The gateway routing itself is the converter's own contract (`convert::bpmn` tests); a
    // human-only diagram derives no process, so this ingest's record is the SOP and its notes.
    assert!(
        output(&body).get("process_id").is_none(),
        "a human lifecycle derives no process: {body}"
    );
    let procedure_id = field(&body, "procedure_id").to_owned();
    let criteria = criteria_of(&pg, &procedure_id).await;
    let names: Vec<&str> = criteria
        .iter()
        .map(|criterion| criterion.split('`').nth(1).unwrap_or_default())
        .collect();
    assert_eq!(names, vec!["Stock?", "Reserve", "Back-order"]);

    let source_asset_id = field(&body, "source_asset_id").to_owned();
    let (_, meta) = asset_row(&pg, &source_asset_id).await;
    let notes = notes_of(&meta);
    assert!(
        notes
            .iter()
            .any(|note| note.contains("`flow_4`") && note.contains("`finish`")),
        "the step flow's name is recorded: {meta}",
    );
    assert!(
        !notes
            .iter()
            .any(|note| note.contains("`flow_2`") || note.contains("`flow_3`")),
        "the gateway's flows are carried as outcomes, not noted: {meta}",
    );
}
