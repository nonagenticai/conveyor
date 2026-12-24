//! #3461 (FOLLOW.2.1 / FOLLOW.2.2) — the internal `erp` toolkit is published and answers one
//! `tools.call` through the served router; the dated serve-route receipt pair is recorded when
//! `CONVEYOR_T14_RECEIPT_DIR` is named (the same pattern `media_production_toolkit.rs` uses,
//! #3286) and is accepted for the published manifest. The T14 draft record and catalogue must
//! agree with the published `erp` manifest.

use crate::support;

use std::path::{Path, PathBuf};

use conveyor_actions::toolkits::manifest::manifests;
use conveyor_store as store;
use serde_json::{Value, json};
use uuid::Uuid;

const DRAFTS: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../docs/evidence/t14/estate-toolkit-drafts.json"
));
const CATALOGUE: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../docs/evidence/t14/toolkit-catalogue.json"
));

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

struct Fixture {
    pg: support::Pg,
    tenant: conveyor_domain::TenantId,
    running: support::Running,
    run_id: Uuid,
}

impl Fixture {
    async fn new() -> Fixture {
        let pg = support::Pg::fresh().await;
        let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
        let running = support::Running::start(&pg).await;

        // The embedded manifests, including the published internal `erp` toolkit.
        let (status, body) = running
            .invoke("toolkits.publish", "dev:alice", json!({}), None, None, None)
            .await;
        assert_eq!(status, 200, "publish: {body}");

        let mut tx = store::begin_scoped(&pg.owner, seeded.tenant)
            .await
            .expect("a scoped write");
        let project_id: Uuid = sqlx::query_scalar(
            "INSERT INTO project (tenant_id, key, name) VALUES ($1, $2, $3) RETURNING id",
        )
        .bind(seeded.tenant_id)
        .bind(format!("ERP-{}", Uuid::now_v7().simple()))
        .bind("ERP toolkit proof")
        .fetch_one(&mut *tx)
        .await
        .expect("insert the project");
        let run_id: Uuid = sqlx::query_scalar(
            "INSERT INTO run (tenant_id, project_id, status) VALUES ($1, $2, 'running') RETURNING id",
        )
        .bind(seeded.tenant_id)
        .bind(project_id)
        .fetch_one(&mut *tx)
        .await
        .expect("insert the run");
        tx.commit().await.expect("commit the run");

        Fixture {
            pg,
            tenant: seeded.tenant,
            running,
            run_id,
        }
    }

    /// Grant the run a read ceiling over the `erp` toolkit.
    async fn bind(&self) -> Value {
        let (status, body) = self
            .running
            .invoke(
                "tool_bindings.create",
                "dev:alice",
                json!({
                    "run_id": self.run_id,
                    "toolkit_key": "erp",
                    "effect_ceiling": "read",
                }),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(status, 200, "bind the erp toolkit: {body}");
        output(&body).clone()
    }

    /// One bound read ERP tool through the broker's `tools.call`.
    async fn call(&self) -> (u16, Value) {
        self.running
            .invoke(
                "tools.call",
                "dev:alice",
                json!({
                    "run_id": self.run_id,
                    "tool": "erp.party_list",
                    "input": {},
                }),
                None,
                None,
                None,
            )
            .await
    }

    /// Every `tool_call` row of the run, with the resolved tool's own key.
    async fn ledger(&self) -> Vec<(Option<Uuid>, String, String, String, String, Option<i32>)> {
        let mut tx = store::begin_scoped(&self.pg.owner, self.tenant)
            .await
            .expect("a scoped read");
        let rows = sqlx::query_as(
            "SELECT c.run_id, c.tool_key, c.toolkit_key, t.key, c.status, c.http_status
               FROM tool_call c JOIN tool t ON t.id = c.tool_id
              WHERE c.tenant_id = $1 AND c.run_id = $2
              ORDER BY c.created_at",
        )
        .bind(self.tenant.as_uuid())
        .bind(self.run_id)
        .fetch_all(&mut *tx)
        .await
        .expect("read the ledger");
        tx.commit().await.expect("commit the read");
        rows
    }
}

/// @verify=FOLLOW.2.1
///
/// The published `erp` toolkit is imported, bound to a run and one read ERP tool answers through
/// the served router, leaving exactly one ledger row. When the evidence run names
/// `CONVEYOR_T14_RECEIPT_DIR`, the served answer is written as the dated T14 receipt.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn published_erp_toolkit_serves_the_tools_call_route() {
    let fixture = Fixture::new().await;

    let embedded = manifests().expect("the embedded toolkit manifests validate");
    let toolkit = embedded
        .iter()
        .find(|manifest| manifest.key == "erp")
        .expect("the seeded erp toolkit is embedded");
    assert_eq!(
        toolkit.status, "published",
        "the governance ERP toolkit is published with its dated serve-route receipt"
    );
    assert_eq!(
        toolkit.destination.as_deref(),
        Some("internal"),
        "the ERP toolkit dispatches compiled in-process handlers"
    );

    let binding = fixture.bind().await;
    assert_eq!(binding["toolkit_key"], json!("erp"), "{binding}");

    let (status, body) = fixture.call().await;
    assert_eq!(status, 200, "tools.call party_list: {body}");
    let out = output(&body);
    assert!(
        out.as_object().is_some_and(|object| !object.is_empty()),
        "the tool answer is a non-empty object: {body}"
    );
    assert!(
        out.get("items").is_some_and(Value::is_array),
        "the compiled erp.party_list action answered: {body}"
    );

    let rows = fixture.ledger().await;
    assert_eq!(rows.len(), 1, "one call is one ledger row: {rows:?}");
    let (run_id, tool_key, toolkit_key, resolved_key, call_status, http_status) = &rows[0];
    assert_eq!(*run_id, Some(fixture.run_id));
    assert_eq!(tool_key, "erp.party_list");
    assert_eq!(toolkit_key, "erp");
    assert_eq!(resolved_key, "party_list");
    assert_eq!(call_status, "ok");
    assert_eq!(*http_status, Some(200));

    // #3461: an evidence run records the served route's own answer as the T14 receipt for the
    // internal toolkit. A normal test run names no directory and writes nothing.
    if let Some(dir) = std::env::var_os("CONVEYOR_T14_RECEIPT_DIR") {
        record_serve_receipt(Path::new(&dir), fixture.run_id, &body);
    }
}

/// Write the serve route's `tools.call` answer as the T14 receipt for the internal `erp` toolkit.
///
/// The envelope is the served response unchanged (`request_id` and `duration_ms` are the
/// engine's); the route and action name where it came from. The request file is the body the
/// served router received.
fn record_serve_receipt(dir: &Path, run_id: Uuid, body: &Value) {
    std::fs::create_dir_all(dir).expect("create the receipt directory");
    let receipt = json!({
        "route": "serve",
        "action": "tools.call",
        "request_id": body.get("request_id").cloned().unwrap_or(Value::Null),
        "duration_ms": body.get("duration_ms").cloned().unwrap_or(Value::Null),
        "output": body.get("output").cloned().unwrap_or(Value::Null),
    });
    std::fs::write(
        dir.join("14-call-erp.json"),
        format!(
            "{}\n",
            serde_json::to_string_pretty(&receipt).expect("serialize the receipt")
        ),
    )
    .expect("write the receipt");
    let input = json!({
        "input": {
            "run_id": run_id,
            "tool": "erp.party_list",
            "input": {},
        }
    });
    std::fs::write(
        dir.join("14-call-erp-input.json"),
        format!(
            "{}\n",
            serde_json::to_string_pretty(&input).expect("serialize the request")
        ),
    )
    .expect("write the request");
}

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("resolve the repository root")
}

fn load_json(path: &Path) -> Value {
    let raw = std::fs::read_to_string(path)
        .unwrap_or_else(|error| panic!("read {}: {error}", path.display()));
    serde_json::from_str(&raw).unwrap_or_else(|error| panic!("parse {}: {error}", path.display()))
}

#[test]
fn committed_serve_route_receipt_is_accepted_for_the_published_erp_toolkit() {
    let embedded = manifests().expect("the embedded toolkit manifests validate");
    let toolkit = embedded
        .iter()
        .find(|manifest| manifest.key == "erp")
        .expect("the seeded erp toolkit is embedded");
    assert_eq!(toolkit.status, "published");
    assert_eq!(toolkit.destination.as_deref(), Some("internal"));

    let live = repo_root().join("docs/evidence/t14/live");
    let receipt_path = live.join("2026-12-23/14-call-erp.json");
    let input_path = live.join("2026-12-23/14-call-erp-input.json");
    let receipt = load_json(&receipt_path);
    let request = load_json(&input_path);

    assert_eq!(receipt["route"], json!("serve"), "{receipt}");
    assert_eq!(receipt["action"], json!("tools.call"), "{receipt}");
    assert!(
        receipt["request_id"]
            .as_str()
            .is_some_and(|id| !id.is_empty()),
        "engine request id: {receipt}"
    );
    assert!(receipt["duration_ms"].is_u64(), "duration_ms: {receipt}");
    assert!(
        receipt["output"]
            .as_object()
            .is_some_and(|object| !object.is_empty()),
        "non-empty output: {receipt}"
    );

    let tool = request["input"]["tool"]
        .as_str()
        .expect("the request names the tool");
    let run_id = request["input"]["run_id"]
        .as_str()
        .expect("the request names the run");
    assert!(!run_id.is_empty(), "run id: {request}");
    assert!(
        toolkit.tools.iter().any(|candidate| {
            tool == candidate.action.as_str() || tool == format!("erp.{}", candidate.key).as_str()
        }),
        "the receipt's tool {tool:?} is one of the toolkit's tools"
    );
    assert_eq!(tool, "erp.party_list");
}

/// @verify=FOLLOW.2.2
///
/// The T14 draft record and catalogue agree with the published `erp` manifest: `erp` is no
/// longer classified `draft_by_design` and the catalogue carries it `published` with the dated
/// receipt evidence.
#[test]
fn the_draft_record_and_catalogue_agree_with_the_published_erp_manifest() {
    let embedded = manifests().expect("the embedded toolkit manifests validate");
    let toolkit = embedded
        .iter()
        .find(|manifest| manifest.key == "erp")
        .expect("the seeded erp toolkit is embedded");
    assert_eq!(toolkit.status, "published");

    let drafts: Value = serde_json::from_str(DRAFTS).expect("the T14 draft record parses");
    let rows = drafts["drafts"].as_array().expect("the drafts array");
    assert!(
        rows.iter().all(|row| row["toolkit"] != json!("erp")),
        "published erp must not be classified draft_by_design: {drafts}"
    );

    let catalogue: Value = serde_json::from_str(CATALOGUE).expect("the T14 catalogue parses");
    let erp = catalogue["entries"]
        .as_array()
        .expect("the entries array")
        .iter()
        .find(|entry| entry["subject"] == json!("erp"))
        .expect("the erp catalogue entry");
    assert_eq!(erp["status"], json!("published"), "{erp}");
    assert_eq!(erp["toolkit"], json!("erp"), "{erp}");
    assert!(
        erp["evidence"]
            .as_str()
            .is_some_and(|text| text.contains("docs/evidence/t14/live/2026-12-23/14-call-erp.json")),
        "the catalogue names the dated serve-route receipt: {erp}"
    );
}
