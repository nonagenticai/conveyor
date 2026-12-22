//! #3286 (DFLIVE-1.1 / DFLIVE-1.3) — the internal `media_production` toolkit is published and
//! answers one `tools.call` through the served router; the dated serve-route receipt pair is
//! recorded when `CONVEYOR_T14_RECEIPT_DIR` is named (the same pattern `ops_toolkit.rs` uses for
//! the internal `ops` toolkit, #2312) and is accepted for the published manifest.

use crate::support;

use std::path::{Path, PathBuf};

use conveyor_actions::toolkits::manifest::manifests;
use conveyor_store as store;
use serde_json::{Value, json};
use uuid::Uuid;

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

        // The embedded manifests, including the published internal `media_production` toolkit.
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
        .bind(format!("MEDIA-{}", Uuid::now_v7().simple()))
        .bind("Media production toolkit proof")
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

    /// Grant the run a read ceiling over the `media_production` toolkit.
    async fn bind(&self) -> Value {
        let (status, body) = self
            .running
            .invoke(
                "tool_bindings.create",
                "dev:alice",
                json!({
                    "run_id": self.run_id,
                    "toolkit_key": "media_production",
                    "effect_ceiling": "read",
                }),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(status, 200, "bind the media_production toolkit: {body}");
        output(&body).clone()
    }

    /// One bound read production tool through the broker's `tools.call`.
    async fn call(&self) -> (u16, Value) {
        self.running
            .invoke(
                "tools.call",
                "dev:alice",
                json!({
                    "run_id": self.run_id,
                    "tool": "media_production.media_capabilities",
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

/// @verify=DFLIVE-1.1
///
/// The published `media_production` toolkit is imported, bound to a run and one read production
/// tool answers through the served router, leaving exactly one ledger row. When the evidence
/// run names `CONVEYOR_T14_RECEIPT_DIR`, the served answer is written as the dated T14 receipt.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn published_media_production_toolkit_serves_the_tools_call_route() {
    let fixture = Fixture::new().await;

    let embedded = manifests().expect("the embedded toolkit manifests validate");
    let toolkit = embedded
        .iter()
        .find(|manifest| manifest.key == "media_production")
        .expect("the seeded media_production toolkit is embedded");
    assert_eq!(
        toolkit.status, "published",
        "the production toolkit is published with its dated serve-route receipt"
    );
    assert_eq!(
        toolkit.destination.as_deref(),
        Some("internal"),
        "the production toolkit dispatches compiled in-process handlers"
    );

    let binding = fixture.bind().await;
    assert_eq!(
        binding["toolkit_key"],
        json!("media_production"),
        "{binding}"
    );

    let (status, body) = fixture.call().await;
    assert_eq!(status, 200, "tools.call media_capabilities: {body}");
    let out = output(&body);
    assert!(
        out.as_object().is_some_and(|object| !object.is_empty()),
        "the tool answer is a non-empty object: {body}"
    );

    let rows = fixture.ledger().await;
    assert_eq!(rows.len(), 1, "one call is one ledger row: {rows:?}");
    let (run_id, tool_key, toolkit_key, resolved_key, call_status, http_status) = &rows[0];
    assert_eq!(*run_id, Some(fixture.run_id));
    assert_eq!(tool_key, "media_production.media_capabilities");
    assert_eq!(toolkit_key, "media_production");
    assert_eq!(resolved_key, "media_capabilities");
    assert_eq!(call_status, "ok");
    assert_eq!(*http_status, Some(200));

    // #3286: an evidence run records the served route's own answer as the T14 receipt for the
    // internal toolkit. A normal test run names no directory and writes nothing.
    if let Some(dir) = std::env::var_os("CONVEYOR_T14_RECEIPT_DIR") {
        record_serve_receipt(Path::new(&dir), fixture.run_id, &body);
    }
}

/// Write the serve route's `tools.call` answer as the T14 receipt for the internal
/// `media_production` toolkit.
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
        dir.join("14-call-media_production.json"),
        format!(
            "{}\n",
            serde_json::to_string_pretty(&receipt).expect("serialize the receipt")
        ),
    )
    .expect("write the receipt");
    let input = json!({
        "input": {
            "run_id": run_id,
            "tool": "media_production.media_capabilities",
            "input": {},
        }
    });
    std::fs::write(
        dir.join("14-call-media_production-input.json"),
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

/// @verify=DFLIVE-1.3
///
/// The committed dated serve-route receipt pair under `docs/evidence/t14/live/` is the shape the
/// T14 gate accepts for the published internal `media_production` toolkit: route serve, action
/// `tools.call`, the engine's request id and duration, a non-empty output, and the request names
/// a tool of the toolkit and a run id.
#[test]
fn committed_serve_route_receipt_is_accepted_for_the_published_toolkit() {
    let embedded = manifests().expect("the embedded toolkit manifests validate");
    let toolkit = embedded
        .iter()
        .find(|manifest| manifest.key == "media_production")
        .expect("the seeded media_production toolkit is embedded");
    assert_eq!(toolkit.status, "published");
    assert_eq!(toolkit.destination.as_deref(), Some("internal"));

    let live = repo_root().join("docs/evidence/t14/live");
    let receipt_path = live.join("2026-12-21/14-call-media_production.json");
    let input_path = live.join("2026-12-21/14-call-media_production-input.json");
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
            tool == candidate.action.as_str()
                || tool == format!("media_production.{}", candidate.key).as_str()
        }),
        "the receipt's tool {tool:?} is one of the toolkit's tools"
    );
    assert_eq!(tool, "media_production.media_capabilities");
}
