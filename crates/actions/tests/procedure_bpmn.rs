//! #1462 — the BPMN converter records or refuses the constructs it does not step.
//!
//! The reader accepts a BPMN 2.0 diagram and turns its activities and gateways into draft steps.
//! What it cannot carry — a call activity it did not know, a non-start event's semantics, a flow's
//! name or condition, and an unwalkable order — is now **recorded** on the source of record
//! (`governed_asset.meta.converter_notes`) and on the derived draft's `definition_of_ready`, so a
//! published procedure can never silently present a fallback order or a dropped construct.
//!
//! `cargo test -p conveyor-actions --test procedure_bpmn`.

use crate::support;

use base64::Engine as _;
use serde_json::{Value, json};
use uuid::Uuid;

const TOKEN: &str = "dev:alice";
const REVIEWER: &str = "dev:reviewer";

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

// ── P1 (T16) — draw.io and Visio conversion on the same ingest path ─────────────────────────

/// A draw.io export: two activities, a routed gateway, and a swimlane container the converter
/// cannot step (recorded in the notes).
const DRAWIO: &str = r#"<mxfile host="app.diagrams.net" version="24.0.0">
  <diagram id="page-1" name="Order handling">
    <mxGraphModel dx="800" dy="600" grid="1">
      <root>
        <mxCell id="0"/>
        <mxCell id="1" parent="0"/>
        <mxCell id="task_a" value="Receive order" style="rounded=1;whiteSpace=wrap;html=1;" vertex="1" parent="1"/>
        <mxCell id="gate_1" value="Stock available?" style="rhombus;whiteSpace=wrap;html=1;" vertex="1" parent="1"/>
        <mxCell id="task_b" value="Back-order item" style="rounded=1;whiteSpace=wrap;html=1;" vertex="1" parent="1"/>
        <mxCell id="task_c" value="Reserve item" style="rounded=1;whiteSpace=wrap;html=1;" vertex="1" parent="1"/>
        <mxCell id="lane" value="Warehouse" style="swimlane;whiteSpace=wrap;html=1;" vertex="1" parent="1"/>
        <mxCell id="edge_1" edge="1" parent="1" source="task_a" target="gate_1"/>
        <mxCell id="edge_2" edge="1" parent="1" source="gate_1" target="task_c" value="yes"/>
        <mxCell id="edge_3" edge="1" parent="1" source="gate_1" target="task_b" value="no"/>
      </root>
    </mxGraphModel>
  </diagram>
</mxfile>"#;

fn b64(bytes: &[u8]) -> String {
    base64::engine::general_purpose::STANDARD.encode(bytes)
}

/// A synthetic `.vsdx` package: process shapes, a decision, a terminator and a note master, with
/// glued dynamic connectors carrying the gateway's outcomes.
fn vsdx() -> Vec<u8> {
    const PAGE: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<PageContents xmlns="http://schemas.microsoft.com/office/visio/2012/main">
  <Shapes>
    <Shape ID="1" NameU="Process.1" Name="Process.1" Type="Shape" Master="1">
      <Cell N="PinX" V="2"/>
      <Text>Receive order</Text>
    </Shape>
    <Shape ID="2" NameU="Decision.2" Name="Decision.2" Type="Shape" Master="2">
      <Text>Stock available?</Text>
    </Shape>
    <Shape ID="3" NameU="Process.3" Name="Process.3" Type="Shape" Master="1">
      <Text>Reserve item</Text>
    </Shape>
    <Shape ID="4" NameU="Process.4" Name="Process.4" Type="Shape" Master="1">
      <Text>Back-order item</Text>
    </Shape>
    <Shape ID="5" NameU="Terminator.5" Name="Terminator.5" Type="Shape" Master="4">
      <Text>Done</Text>
    </Shape>
    <Shape ID="6" NameU="Connector.6" Type="Shape" Master="3">
      <Cell N="BeginX" V="1"/><Cell N="EndX" V="2"/>
    </Shape>
    <Shape ID="7" NameU="Connector.7" Type="Shape" Master="3">
      <Cell N="BeginX" V="1"/><Cell N="EndX" V="1"/>
      <Text>yes</Text>
    </Shape>
    <Shape ID="8" NameU="Connector.8" Type="Shape" Master="3">
      <Cell N="BeginX" V="1"/><Cell N="EndX" V="1"/>
      <Text>no</Text>
    </Shape>
    <Shape ID="9" NameU="Connector.9" Type="Shape" Master="3">
      <Cell N="BeginX" V="1"/><Cell N="EndX" V="1"/>
      <Text>finish</Text>
    </Shape>
    <Shape ID="10" NameU="Note.10" Type="Shape" Master="5">
      <Text>Unmodelled annotation</Text>
    </Shape>
  </Shapes>
  <Connects>
    <Connect FromSheet="6" FromCell="BeginX" FromPart="9" ToSheet="1" ToCell="PinX" ToPart="3"/>
    <Connect FromSheet="6" FromCell="EndX" FromPart="12" ToSheet="2" ToCell="PinX" ToPart="3"/>
    <Connect FromSheet="7" FromCell="BeginX" FromPart="9" ToSheet="2" ToCell="PinX" ToPart="3"/>
    <Connect FromSheet="7" FromCell="EndX" FromPart="12" ToSheet="3" ToCell="PinX" ToPart="3"/>
    <Connect FromSheet="8" FromCell="BeginX" FromPart="9" ToSheet="2" ToCell="PinX" ToPart="3"/>
    <Connect FromSheet="8" FromCell="EndX" FromPart="12" ToSheet="4" ToCell="PinX" ToPart="3"/>
    <Connect FromSheet="9" FromCell="BeginX" FromPart="9" ToSheet="3" ToCell="PinX" ToPart="3"/>
    <Connect FromSheet="9" FromCell="EndX" FromPart="12" ToSheet="5" ToCell="PinX" ToPart="3"/>
  </Connects>
</PageContents>"#;
    const MASTERS: &str = r#"<Masters xmlns="http://schemas.microsoft.com/office/visio/2012/main">
  <Master ID="1" NameU="Process" Name="Process"/>
  <Master ID="2" NameU="Decision" Name="Decision"/>
  <Master ID="3" NameU="Dynamic connector" Name="Dynamic connector"/>
  <Master ID="4" NameU="Terminator" Name="Terminator"/>
  <Master ID="5" NameU="Note" Name="Note"/>
</Masters>"#;
    const PAGES: &str = r#"<Pages xmlns="http://schemas.microsoft.com/office/visio/2012/main">
  <Page ID="0" NameU="Order handling" Name="Order handling"/>
</Pages>"#;
    conveyor_zipstore::archive(&[
        ("visio/pages/page1.xml", PAGE.as_bytes()),
        ("visio/pages/pages.xml", PAGES.as_bytes()),
        ("visio/masters/masters.xml", MASTERS.as_bytes()),
    ])
    .expect("the synthetic vsdx archive")
}

/// The source asset's meta by its key, `None` when no row exists.
async fn asset_meta_by_key(pg: &support::Pg, key: &str) -> Option<Value> {
    sqlx::query_scalar("SELECT meta FROM governed_asset WHERE kind = 'sop_source' AND key = $1")
        .bind(key)
        .fetch_optional(&pg.super_pool)
        .await
        .expect("the source asset by key")
}

async fn procedure_count(pg: &support::Pg, key: &str) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM procedure WHERE key = $1")
        .bind(key)
        .fetch_one(&pg.super_pool)
        .await
        .expect("the procedure count")
}

async fn process_count(pg: &support::Pg, key: &str) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM process WHERE key = $1")
        .bind(key)
        .fetch_one(&pg.super_pool)
        .await
        .expect("the process count")
}

async fn review_source(running: &support::Running, asset_id: &str) -> (u16, Value) {
    running
        .invoke(
            "procedures.review_source",
            REVIEWER,
            json!({"asset_id": asset_id, "decision": "approve", "note": "reviewed by a person"}),
            None,
            None,
            None,
        )
        .await
}

async fn gate_for(running: &support::Running, gate: &str, target: &str) -> Uuid {
    let (status, requested) = running
        .invoke(
            "approvals.request",
            TOKEN,
            json!({
                "gate": gate,
                "kind": "publication",
                "target": target,
                "description": "Release the converted procedure",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{requested}");
    let approval_id = field(&requested, "id").to_owned();
    let (status, decided) = running
        .invoke(
            "approvals.decide",
            REVIEWER,
            json!({"approval_id": approval_id, "decision": "approve"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{decided}");
    Uuid::parse_str(&approval_id).expect("approval id")
}

/// @verify=T16P1.1 — a draw.io export becomes a procedure draft on the ingest path.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_drawio_export_becomes_a_procedure_draft() {
    let (pg, _seeded, running) = fixture().await;

    // The converter itself: activities are computed steps, the rhombus is a gate with an
    // outcome→target map, and the container is recorded rather than silently dropped.
    let parsed = conveyor_actions::procedure::convert::drawio::parse(DRAWIO.as_bytes())
        .expect("the draw.io export converts");
    assert_eq!(parsed.process_name, "Order handling");
    assert_eq!(parsed.steps.len(), 4, "{parsed:?}");
    assert_eq!(parsed.steps[0].name, "Receive order");
    assert_eq!(parsed.steps[0].kind, "computed");
    assert_eq!(parsed.steps[1].name, "Stock available?");
    assert_eq!(parsed.steps[1].kind, "gate");
    let routes = &parsed.steps[1].routing.routes;
    assert_eq!(routes.len(), 2, "{routes:?}");
    assert_eq!(routes[0].outcome, "approved");
    assert_eq!(
        routes[0].target,
        conveyor_actions::procedure::convert::RouteTarget::Step("task_c".to_owned())
    );
    assert_eq!(routes[1].outcome, "rejected");
    assert_eq!(
        routes[1].target,
        conveyor_actions::procedure::convert::RouteTarget::Step("task_b".to_owned())
    );
    assert!(
        parsed.notes.iter().any(|note| note.contains("`lane`")
            && note.contains("Warehouse")
            && note.contains("not a step")),
        "the container is recorded in the notes: {:?}",
        parsed.notes,
    );

    let (status, body) = running
        .invoke(
            "procedures.ingest_process",
            TOKEN,
            json!({
                "title": "Synthetic draw.io process",
                "process_key": "drawio-receiving",
                "source_key": "drawio-receiving-source",
                "source": {
                    "kind": "drawio",
                    "media_type": "application/xml",
                    "filename": "process.drawio",
                    "text": DRAWIO,
                },
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    assert_eq!(output(&body)["steps"], 4, "{body}");
    assert_eq!(output(&body)["converter_version"], "drawio@1", "{body}");
    let procedure_id = field(&body, "procedure_id").to_owned();
    let criteria = criteria_of(&pg, &procedure_id).await;
    assert_eq!(
        criteria,
        vec![
            "step 1 `Receive order` executes and its declared effect holds",
            "step 2 `Stock available?` executes and its declared effect holds",
            "step 3 `Reserve item` executes and its declared effect holds",
            "step 4 `Back-order item` executes and its declared effect holds",
        ]
    );

    let source_asset_id = field(&body, "source_asset_id").to_owned();
    let (kind, meta) = asset_row(&pg, &source_asset_id).await;
    assert_eq!(kind, "sop_source");
    assert_eq!(meta["source_kind"], "drawio", "{meta}");
    assert_eq!(meta["converter_version"], "drawio@1", "{meta}");
    assert!(
        meta["sha256"]
            .as_str()
            .is_some_and(|digest| digest.len() == 64),
        "the source records its content digest: {meta}"
    );
    let notes = notes_of(&meta);
    assert!(
        notes
            .iter()
            .any(|note| note.contains("`lane`") && note.contains("container")),
        "the source records the unconvertible element: {meta}",
    );

    // The converter notes travel with the draft, so the reviewer reads the caveat there too.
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
    assert!(
        output(&view)["definition_of_ready"]["converter_notes"]
            .as_array()
            .is_some_and(|notes| notes
                .iter()
                .any(|note| note.as_str().is_some_and(|note| note.contains("`lane`")))),
        "the draft's DoR carries the converter note: {view}",
    );
}

/// @verify=T16P1.2 — a Visio (.vsdx) export becomes a procedure draft; a refusal records the
/// governed source with no draft.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_visio_export_becomes_a_procedure_draft() {
    let (pg, _seeded, running) = fixture().await;
    let package = vsdx();

    let parsed = conveyor_actions::procedure::convert::visio::parse(&package)
        .expect("the Visio package converts");
    assert_eq!(parsed.process_name, "Order handling");
    assert_eq!(parsed.steps.len(), 4, "{parsed:?}");
    assert_eq!(parsed.steps[0].name, "Receive order");
    assert_eq!(parsed.steps[0].kind, "computed");
    assert_eq!(parsed.steps[1].name, "Stock available?");
    assert_eq!(parsed.steps[1].kind, "gate");
    let routes = &parsed.steps[1].routing.routes;
    assert_eq!(routes.len(), 2, "{routes:?}");
    assert_eq!(routes[0].outcome, "approved");
    assert_eq!(
        routes[0].target,
        conveyor_actions::procedure::convert::RouteTarget::Step("3".to_owned())
    );
    assert_eq!(routes[1].outcome, "rejected");
    assert_eq!(
        routes[1].target,
        conveyor_actions::procedure::convert::RouteTarget::Step("4".to_owned())
    );
    assert!(
        parsed
            .ends
            .iter()
            .any(|end| end.id == "5" && end.name == "Done"),
        "the terminator is carried as an end event: {:?}",
        parsed.ends,
    );
    assert!(
        parsed.notes.iter().any(|note| note.contains("`10`")
            && note.contains("Unmodelled annotation")
            && note.contains("annotation")),
        "the annotation shape is recorded in the notes: {:?}",
        parsed.notes,
    );

    let (status, body) = running
        .invoke(
            "procedures.ingest_process",
            TOKEN,
            json!({
                "title": "Synthetic Visio process",
                "process_key": "visio-receiving",
                "source_key": "visio-receiving-source",
                "source": {
                    "kind": "vsdx",
                    "filename": "process.vsdx",
                    "content_base64": b64(&package),
                },
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    assert_eq!(output(&body)["steps"], 4, "{body}");
    assert_eq!(output(&body)["converter_version"], "visio@1", "{body}");
    let procedure_id = field(&body, "procedure_id").to_owned();
    let criteria = criteria_of(&pg, &procedure_id).await;
    assert_eq!(
        criteria,
        vec![
            "step 1 `Receive order` executes and its declared effect holds",
            "step 2 `Stock available?` executes and its declared effect holds",
            "step 3 `Reserve item` executes and its declared effect holds",
            "step 4 `Back-order item` executes and its declared effect holds",
        ]
    );
    let source_asset_id = field(&body, "source_asset_id").to_owned();
    let (kind, meta) = asset_row(&pg, &source_asset_id).await;
    assert_eq!(kind, "sop_source");
    assert_eq!(meta["source_kind"], "vsdx", "{meta}");
    assert_eq!(
        meta["media_type"], "application/vnd.ms-visio.drawing",
        "{meta}"
    );
    assert_eq!(meta["converter_version"], "visio@1", "{meta}");
    assert!(
        notes_of(&meta)
            .iter()
            .any(|note| note.contains("`10`") && note.contains("annotation")),
        "the source records the unconvertible element: {meta}",
    );

    // A corrupt Visio source is refused BEFORE any draft exists, and the governed source was
    // recorded with provenance before the conversion ran.
    let (status, body) = running
        .invoke(
            "procedures.ingest_process",
            TOKEN,
            json!({
                "title": "Corrupt Visio process",
                "process_key": "visio-corrupt",
                "source_key": "visio-corrupt-source",
                "source": {
                    "kind": "vsdx",
                    "filename": "broken.vsdx",
                    "content_base64": b64(b"this is not a ZIP package"),
                },
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(
        body["type"].as_str().unwrap_or_default(),
        "converter.invalid",
        "{body}"
    );
    let meta = asset_meta_by_key(&pg, "visio-corrupt-source")
        .await
        .expect("the refused source is recorded before conversion");
    assert_eq!(meta["source_kind"], "vsdx", "{meta}");
    assert_eq!(meta["converter_version"], "visio@1", "{meta}");
    assert!(
        meta["sha256"]
            .as_str()
            .is_some_and(|digest| digest.len() == 64),
        "the refused source keeps its provenance digest: {meta}"
    );
    assert_eq!(procedure_count(&pg, "visio-corrupt").await, 0);
    assert_eq!(process_count(&pg, "visio-corrupt").await, 0);
}

/// @verify=T16P1.3 — a malformed or unsupported diagram is refused with no draft, and every
/// converted draft stays behind the source review and human publication gates.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_malformed_diagram_is_refused_and_the_converted_draft_stays_gated() {
    let (pg, _seeded, running) = fixture().await;

    // Corrupt draw.io source: 422 converter.invalid, source recorded, no draft row.
    let (status, body) = running
        .invoke(
            "procedures.ingest_process",
            TOKEN,
            json!({
                "title": "Corrupt draw.io process",
                "process_key": "drawio-corrupt",
                "source_key": "drawio-corrupt-source",
                "source": {
                    "kind": "drawio",
                    "filename": "broken.drawio",
                    "text": "<mxfile><diagram></mxfile>",
                },
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(
        body["type"].as_str().unwrap_or_default(),
        "converter.invalid",
        "{body}"
    );
    let meta = asset_meta_by_key(&pg, "drawio-corrupt-source")
        .await
        .expect("the corrupt draw.io source is recorded before conversion");
    assert_eq!(meta["source_kind"], "drawio", "{meta}");
    assert_eq!(meta["converter_version"], "drawio@1", "{meta}");
    assert_eq!(procedure_count(&pg, "drawio-corrupt").await, 0);
    assert_eq!(process_count(&pg, "drawio-corrupt").await, 0);

    // Unsupported source kind: 422 converter.invalid, source recorded, no draft row.
    let (status, body) = running
        .invoke(
            "procedures.ingest_process",
            TOKEN,
            json!({
                "title": "Unsupported diagram format",
                "process_key": "diagram-unsupported",
                "source_key": "diagram-unsupported-source",
                "source": {"kind": "svg", "text": "<svg/>"},
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(
        body["type"].as_str().unwrap_or_default(),
        "converter.invalid",
        "{body}"
    );
    assert!(
        asset_meta_by_key(&pg, "diagram-unsupported-source")
            .await
            .is_some(),
        "the unsupported source is still recorded"
    );
    assert_eq!(procedure_count(&pg, "diagram-unsupported").await, 0);
    assert_eq!(process_count(&pg, "diagram-unsupported").await, 0);

    // A converted draw.io draft lands unpublished.
    let (status, body) = running
        .invoke(
            "procedures.ingest_process",
            TOKEN,
            json!({
                "title": "Gated draw.io process",
                "process_key": "drawio-gated",
                "source_key": "drawio-gated-source",
                "source": {"kind": "drawio", "text": DRAWIO},
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let procedure_id = field(&body, "procedure_id").to_owned();
    let source_id = field(&body, "source_asset_id").to_owned();
    let (procedure_status,): (String,) =
        sqlx::query_as("SELECT status FROM procedure WHERE id = $1")
            .bind(Uuid::parse_str(&procedure_id).expect("procedure id"))
            .fetch_one(&pg.super_pool)
            .await
            .expect("the converted procedure row");
    assert_eq!(procedure_status, "draft");
    let (asset_status,): (String,) =
        sqlx::query_as("SELECT status FROM governed_asset WHERE id = $1")
            .bind(Uuid::parse_str(&source_id).expect("source asset id"))
            .fetch_one(&pg.super_pool)
            .await
            .expect("the converted source row");
    assert_eq!(asset_status, "draft");

    // An unreviewed source cannot publish; the draft stays a draft.
    let (status, body) = running
        .invoke(
            "procedures.publish",
            TOKEN,
            json!({"procedure_id": procedure_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(
        body["type"].as_str().unwrap_or_default(),
        "source.unapproved",
        "{body}"
    );

    // Source review alone is not publication: the human procedures.publish gate still decides.
    let (status, body) = review_source(&running, &source_id).await;
    assert_eq!(status, 200, "{body}");
    let (status, body) = running
        .invoke(
            "procedures.publish",
            TOKEN,
            json!({"procedure_id": procedure_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 403, "{body}");
    assert_eq!(
        body["type"].as_str().unwrap_or_default(),
        "approval_required",
        "{body}"
    );
    let (procedure_status,): (String,) =
        sqlx::query_as("SELECT status FROM procedure WHERE id = $1")
            .bind(Uuid::parse_str(&procedure_id).expect("procedure id"))
            .fetch_one(&pg.super_pool)
            .await
            .expect("the converted procedure row");
    assert_eq!(procedure_status, "draft");

    // A distinct human approves the gate; then, and only then, the draft publishes.
    let approval = gate_for(&running, "procedures.publish", &procedure_id).await;
    let (status, body) = running
        .invoke_approved(
            "procedures.publish",
            TOKEN,
            json!({"procedure_id": procedure_id}),
            None,
            approval,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let (procedure_status,): (String,) =
        sqlx::query_as("SELECT status FROM procedure WHERE id = $1")
            .bind(Uuid::parse_str(&procedure_id).expect("procedure id"))
            .fetch_one(&pg.super_pool)
            .await
            .expect("the converted procedure row");
    assert_eq!(procedure_status, "published");

    // A process derived from a converted source is likewise unpublishable and unbindable until
    // its source is reviewed and a human approves processes.publish.
    let (status, body) = running
        .invoke(
            "procedures.ingest_process",
            TOKEN,
            json!({
                "title": "Gated derived process source",
                "process_key": "drawio-derived-source",
                "source_key": "drawio-derived-source",
                "source": {"kind": "drawio", "text": DRAWIO},
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let derived_source_id = field(&body, "source_asset_id").to_owned();
    let sop = support::publish_sop(&running, "t16-p1-3-sop").await;
    let (status, created) = running
        .invoke(
            "processes.create",
            TOKEN,
            json!({
                "key": "drawio-derived-process",
                "title": "Derived from a converted diagram",
                "steps": [{
                    "action": "cards.get",
                    "procedure_id": sop,
                    "input_template": {"id": "{{card.id}}"},
                    "action_text": "read the card",
                    "pddl_preconditions": [],
                    "pddl_effects": {"add": [], "delete": []}
                }],
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{created}");
    let process_id = field(&created, "id").to_owned();
    sqlx::query("UPDATE process SET source_asset_id = $1 WHERE id = $2")
        .bind(Uuid::parse_str(&derived_source_id).expect("source id"))
        .bind(Uuid::parse_str(&process_id).expect("process id"))
        .execute(&pg.super_pool)
        .await
        .expect("the process names its converted source");

    let (status, body) = running
        .invoke(
            "processes.publish",
            TOKEN,
            json!({"process_id": process_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(
        body["type"].as_str().unwrap_or_default(),
        "source.unapproved",
        "{body}"
    );
    let (status, body) = running
        .invoke(
            "job_bindings.create",
            TOKEN,
            json!({
                "job_id": "0199c3c6-0000-7000-8000-000000000002",
                "release_id": "0199c3c6-0000-7000-8000-000000000003",
                "executor_kind": "procedure",
                "process_id": process_id,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(
        body["type"].as_str().unwrap_or_default(),
        "process.not_published",
        "{body}"
    );

    let (status, body) = review_source(&running, &derived_source_id).await;
    assert_eq!(status, 200, "{body}");
    let (status, body) = running
        .invoke(
            "processes.publish",
            TOKEN,
            json!({"process_id": process_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 403, "{body}");
    assert_eq!(
        body["type"].as_str().unwrap_or_default(),
        "approval_required",
        "{body}"
    );
    let approval = gate_for(&running, "processes.publish", &process_id).await;
    let (status, body) = running
        .invoke_approved(
            "processes.publish",
            TOKEN,
            json!({"process_id": process_id}),
            None,
            approval,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let (process_status,): (String,) = sqlx::query_as("SELECT status FROM process WHERE id = $1")
        .bind(Uuid::parse_str(&process_id).expect("process id"))
        .fetch_one(&pg.super_pool)
        .await
        .expect("the derived process row");
    assert_eq!(process_status, "published");
}
