//! conveyor#1692 — BPMN 2.0 is the model layer's third language.
//!
//! `@verify=bpmn-store-language` — `models.create` creates a `bpmn`/`2.0` model (201, and the
//! output names the language), and an unknown language is refused by name (422, the profile
//! refusal) rather than reaching the store or failing as a 500.
//!
//! `@verify=bpmn-export` — `models.export_bpmn` writes the OMG `definitions` document, and the
//! document re-parses to the same flow nodes and flows the model holds.
//!
//! `@verify=bpmn-migration-ledger` is held by `scripts/check-migration-ledger.py`, which checks
//! the embedded ledger against `migrations/0153_bpmn_model_language.sql`.
//!
//! The XMI refusal is proved here rather than in the domain test: `conveyor-actions` already
//! depends on `conveyor-render` for the exchange actions, so a minimal BPMN snapshot can be
//! handed to `export_xmi` without adding a dev-dependency cycle to `conveyor-domain`.

use crate::support;

use std::collections::BTreeMap;

use conveyor_domain::model::{ModelSnapshot, SnapshotModel};
use conveyor_render::RenderError;
use conveyor_render::xmi::export_xmi;
use quick_xml::Reader;
use quick_xml::events::{BytesStart, Event};
use serde_json::{Value, json};
use uuid::Uuid;

const TOKEN: &str = "dev:alice";

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

async fn fixture() -> (support::Pg, support::Running) {
    let pg = support::Pg::fresh().await;
    support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;
    (pg, running)
}

/// `@verify=bpmn-store-language`
#[tokio::test]
async fn models_create_accepts_bpmn_and_refuses_an_unknown_language() {
    let (_pg, running) = fixture().await;

    let (status, body) = running
        .invoke(
            "models.create",
            TOKEN,
            json!({
                "title": "A BPMN process",
                "language": "bpmn",
                "language_version": "2.0",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    assert_eq!(output(&body)["language"], "bpmn", "{body}");
    assert_eq!(output(&body)["language_version"], "2.0", "{body}");

    let (status, body) = running
        .invoke(
            "models.create",
            TOKEN,
            json!({
                "title": "A sysml model",
                "language": "sysml",
                "language_version": "1.0",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{body}");
    let refusal = body.to_string();
    assert!(
        refusal.contains("unknown modelling language") && refusal.contains("sysml"),
        "the refusal does not name the language: {refusal}"
    );
}

/// The action refuses XMI for a BPMN model as a typed 422 (`wrong_language`), never a 500.
#[tokio::test]
async fn models_export_xmi_refuses_a_bpmn_model_with_a_typed_422() {
    let (_pg, running) = fixture().await;
    let (status, body) = running
        .invoke(
            "models.create",
            TOKEN,
            json!({
                "title": "A BPMN process",
                "language": "bpmn",
                "language_version": "2.0",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let model_id = output(&body)["id"].as_str().expect("model id").to_owned();

    let (status, body) = running
        .invoke(
            "models.export_xmi",
            TOKEN,
            json!({"model_id": model_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(
        status, 422,
        "XMI has no BPMN representation; the refusal is the caller's 422, not a 500: {body}"
    );
    assert_eq!(body["errors"][0]["field"], "model_id", "{body}");
    assert_eq!(body["errors"][0]["code"], "wrong_language", "{body}");
    let detail = body["errors"][0]["detail"].as_str().unwrap_or_default();
    assert!(
        detail.contains("bpmn") && detail.contains("XMI"),
        "the refusal names the language and the format: {detail}"
    );
}

/// The C-U6 ArchiMate programme-binding report is not applicable to a BPMN model, so
/// `models.traceability` must not report every ArchiMate key as a missing binding.
#[tokio::test]
async fn models_traceability_reports_no_false_bindings_for_a_bpmn_model() {
    let (_pg, running) = fixture().await;
    let (status, body) = running
        .invoke(
            "models.create",
            TOKEN,
            json!({
                "title": "A BPMN process",
                "language": "bpmn",
                "language_version": "2.0",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let model_id = output(&body)["id"].as_str().expect("model id").to_owned();
    let (status, body) = running
        .invoke(
            "model_elements.create",
            TOKEN,
            json!({"model_id": model_id, "kind": "task", "name": "Do the work"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");

    let (status, body) = running
        .invoke(
            "models.traceability",
            TOKEN,
            json!({"model_id": model_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "models.traceability: {body}");
    let trace = output(&body);
    assert_eq!(
        trace["elements"].as_array().map(Vec::len),
        Some(1),
        "{trace}"
    );
    assert_eq!(trace["untraced"], 1, "{trace}");
    let bindings = &trace["bindings"];
    assert_eq!(bindings["complete"], json!(false), "{trace}");
    assert_eq!(
        bindings["element_counts"]["complete"],
        json!(false),
        "the element-count completeness must not claim completeness outside ArchiMate: {trace}"
    );
    assert_eq!(
        bindings["unbound"].as_array().map(Vec::len),
        Some(0),
        "no ArchiMate key is reported missing on a BPMN model: {trace}"
    );
    assert_eq!(
        bindings["duplicates"].as_array().map(Vec::len),
        Some(0),
        "{trace}"
    );
    assert_eq!(
        bindings["element_counts"]["missing_keys"]
            .as_array()
            .map(Vec::len),
        Some(0),
        "{trace}"
    );
    for field in [
        "capability",
        "value_stream",
        "stage",
        "course_of_action",
        "principle",
    ] {
        assert_eq!(
            bindings["element_counts"][field],
            json!(0),
            "{field}: {trace}"
        );
        let expected_field = format!("{field}_expected");
        assert_eq!(
            bindings["element_counts"][expected_field.as_str()],
            json!(0),
            "{expected_field}: {trace}"
        );
    }
}

#[test]
fn a_bpmn_model_is_refused_by_name_as_xmi() {
    let snapshot = ModelSnapshot {
        model: SnapshotModel {
            id: Uuid::now_v7(),
            language: "bpmn".to_owned(),
            language_version: "2.0".to_owned(),
            title: "A BPMN process".to_owned(),
            description: String::new(),
            meta: json!({}),
        },
        elements: Vec::new(),
        relationships: Vec::new(),
        views: Vec::new(),
    };
    let error = export_xmi(&snapshot).expect_err("XMI has no BPMN representation");
    assert!(
        matches!(error, RenderError::XmiLanguage { language } if language == "bpmn"),
        "expected the typed XMI refusal, got {error:?}"
    );
}

/// Record one start/empty tag: its local name, and — for a `sequenceFlow` — its id and ends.
fn scan(
    tag: &BytesStart<'_>,
    counts: &mut BTreeMap<String, i64>,
    flows: &mut BTreeMap<String, (String, String)>,
) {
    let qualified = tag.name().as_ref().to_owned();
    let local = qualified
        .rsplit(':')
        .next()
        .unwrap_or(&qualified)
        .to_owned();
    *counts.entry(local.clone()).or_default() += 1;
    if local != "sequenceFlow" && local != "messageFlow" {
        return;
    }
    let mut id = String::new();
    let mut source = String::new();
    let mut target = String::new();
    for attribute in tag.attributes() {
        let attribute = attribute.expect("the exported attribute is well formed");
        let key = attribute.key.as_ref().to_owned();
        let value = attribute
            .normalized_value(quick_xml::XmlVersion::Implicit1_0)
            .expect("the exported value is well formed")
            .into_owned();
        match key.as_str() {
            "id" => id = value,
            "sourceRef" => source = value,
            "targetRef" => target = value,
            _ => {}
        }
    }
    flows.insert(id, (source, target));
}

/// `@verify=bpmn-export`
#[tokio::test]
async fn models_export_bpmn_writes_a_document_that_reparses_to_the_same_graph() {
    let (_pg, running) = fixture().await;

    let (status, body) = running
        .invoke(
            "models.create",
            TOKEN,
            json!({
                "title": "Order fulfilment",
                "language": "bpmn",
                "language_version": "2.0",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let model_id = output(&body)["id"].as_str().expect("model id").to_owned();

    let mut elements = BTreeMap::new();
    for (kind, name) in [
        ("start_event", "Order received"),
        ("task", "Check stock"),
        ("exclusive_gateway", "In stock?"),
        ("end_event", "Order closed"),
    ] {
        let (status, body) = running
            .invoke(
                "model_elements.create",
                TOKEN,
                json!({"model_id": model_id, "kind": kind, "name": name}),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(status, 201, "{body}");
        let id = output(&body)["id"].as_str().expect("element id").to_owned();
        elements.insert(kind, id);
    }

    let mut modelled_flows = Vec::new();
    for (source, target) in [
        ("start_event", "task"),
        ("task", "exclusive_gateway"),
        ("exclusive_gateway", "end_event"),
    ] {
        let (status, body) = running
            .invoke(
                "model_relationships.create",
                TOKEN,
                json!({
                    "model_id": model_id,
                    "kind": "sequence_flow",
                    "source_id": elements[source],
                    "target_id": elements[target],
                }),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(status, 201, "{body}");
        modelled_flows.push((
            output(&body)["id"]
                .as_str()
                .expect("relationship id")
                .to_owned(),
            elements[source].clone(),
            elements[target].clone(),
        ));
    }

    // A message flow is a `tCollaboration` member, not a process `flowElement`: the export
    // must carry it in a collaboration the official schema accepts (conveyor#1692).
    let mut modelled_messages = Vec::new();
    let (status, body) = running
        .invoke(
            "model_relationships.create",
            TOKEN,
            json!({
                "model_id": model_id,
                "kind": "message_flow",
                "source_id": elements["task"],
                "target_id": elements["end_event"],
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    modelled_messages.push((
        output(&body)["id"]
            .as_str()
            .expect("relationship id")
            .to_owned(),
        elements["task"].clone(),
        elements["end_event"].clone(),
    ));

    let (status, body) = running
        .invoke(
            "models.export_bpmn",
            TOKEN,
            json!({"model_id": model_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let out = output(&body);
    assert_eq!(out["language"], "bpmn", "{body}");
    assert_eq!(
        out["unsupported"].as_array().map(Vec::len),
        Some(0),
        "every in-profile construct is carried: {body}"
    );
    let xml = out["xml"].as_str().expect("xml");
    assert_eq!(
        out["content_sha256"],
        conveyor_render::sha256_hex(xml.as_bytes()),
        "the digest names the document it shipped"
    );
    assert!(xml.contains("<bpmn:definitions"), "{xml}");
    assert!(xml.contains("<bpmn:process"), "{xml}");
    // The message flow is a collaboration member; a process flowElement would be schema-invalid
    // (vendor/bpmn20/xsd/Semantic.xsd: tMessageFlow is not in the flowElement substitution group).
    let message_id = &modelled_messages[0].0;
    let process_block = xml
        .split("<bpmn:process")
        .nth(1)
        .and_then(|rest| rest.split("</bpmn:process>").next())
        .expect("the process block");
    assert!(
        !process_block.contains(&format!("r_{message_id}")),
        "a message flow is never written inside the process: {xml}"
    );
    let collaboration_block = xml
        .split("<bpmn:collaboration")
        .nth(1)
        .and_then(|rest| rest.split("</bpmn:collaboration>").next())
        .expect("a collaboration carries the message flow");
    assert!(
        collaboration_block.contains(&format!("r_{message_id}")),
        "the message flow sits in the collaboration: {xml}"
    );
    for id in elements.values() {
        assert!(
            xml.contains(&format!("e_{id}")),
            "the element {id} is exported: {xml}"
        );
    }

    // Re-parse the document: the flow-node kinds and the flows are the model's own.
    let mut counts: BTreeMap<String, i64> = BTreeMap::new();
    let mut parsed_flows: BTreeMap<String, (String, String)> = BTreeMap::new();
    let mut reader = Reader::from_str(xml);
    loop {
        match reader.read_event() {
            Ok(Event::Start(tag)) => scan(&tag, &mut counts, &mut parsed_flows),
            Ok(Event::Empty(tag)) => scan(&tag, &mut counts, &mut parsed_flows),
            Ok(Event::Eof) => break,
            Ok(_) => {}
            Err(error) => panic!("the exported document is well formed: {error}"),
        }
    }
    for (kind, expected) in [
        ("startEvent", 1),
        ("task", 1),
        ("exclusiveGateway", 1),
        ("endEvent", 1),
        ("sequenceFlow", modelled_flows.len() as i64),
        ("messageFlow", modelled_messages.len() as i64),
    ] {
        assert_eq!(
            counts.get(kind).copied().unwrap_or_default(),
            expected,
            "the document carries {expected} {kind}: {xml}"
        );
    }
    assert_eq!(
        parsed_flows.len(),
        modelled_flows.len() + modelled_messages.len(),
        "the parsed flows are the model's own, sequence and message alike: {xml}"
    );
    for (id, source, target) in modelled_flows.iter().chain(&modelled_messages) {
        assert_eq!(
            parsed_flows.get(&format!("r_{id}")),
            Some(&(format!("e_{source}"), format!("e_{target}"))),
            "the flow mirrors the model's source and target: {xml}"
        );
    }
}
