//! conveyor#1692 — BPMN 2.0 is the model layer's third language.
//!
//! `@verify=bpmn-store-language` — `models.create` creates a `bpmn`/`2.0` model (201, and the
//! output names the language), and an unknown language is refused by name (422, the profile
//! refusal) rather than reaching the store or failing as a 500.
//!
//! `@verify=bpmn-migration-ledger` is held by `scripts/check-migration-ledger.py`, which checks
//! the embedded ledger against `migrations/0143_bpmn_model_language.sql`.
//!
//! The XMI refusal is proved here rather than in the domain test: `conveyor-actions` already
//! depends on `conveyor-render` for the exchange actions, so a minimal BPMN snapshot can be
//! handed to `export_xmi` without adding a dev-dependency cycle to `conveyor-domain`.

mod support;

use conveyor_domain::model::{ModelSnapshot, SnapshotModel};
use conveyor_render::RenderError;
use conveyor_render::xmi::export_xmi;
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
