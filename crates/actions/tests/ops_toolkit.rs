//! T7 / #958 — the `ops` toolkit: a Kubernetes verb is a tenant-bound toolkit operation.
//!
//! The cluster reads are published as the internal `ops` toolkit (`seed/toolkits/ops.json`) and
//! dispatched by the broker, not by a caller. The destination's namespace is the BINDING's
//! (`tool_binding.meta.namespace`), never the caller's: a call that names another namespace is
//! refused `403 tool_namespace_forbidden` before any destination call and before any ledger row.
//!
//! Scenario names are the issue's `Verify:` targets.

#[path = "support/mod.rs"]
mod support;

use std::sync::{Arc, Mutex};

use conveyor_store as store;
use serde_json::{Value, json};
use uuid::Uuid;

/// The ops client reads `OPS_API_URL` and `OPS_TOKEN` from the process environment, so the one
/// test that sets them serialises against any future test that does too.
static ENV: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

/// A stand-in for the Kubernetes API: it records every path it is asked for and answers an empty
/// pod list.
struct Stub {
    base: String,
    paths: Arc<Mutex<Vec<String>>>,
}

impl Stub {
    async fn start() -> Stub {
        let paths: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
        let recorded = paths.clone();
        let app = axum::Router::new().fallback(move |uri: axum::http::Uri| {
            let recorded = recorded.clone();
            async move {
                recorded
                    .lock()
                    .expect("lock the stub")
                    .push(uri.path().to_owned());
                axum::Json(json!({"kind": "PodList", "items": []}))
            }
        });
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind the API stub");
        let base = format!("http://{}", listener.local_addr().expect("stub addr"));
        tokio::spawn(async move {
            let _ = axum::serve(listener, app).await;
        });
        Stub { base, paths }
    }

    fn paths(&self) -> Vec<String> {
        self.paths.lock().expect("lock the stub").clone()
    }
}

/// One tenant with a published catalogue, one run, and the `ops` grant that binds it to the
/// `conveyor` namespace.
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

        // The embedded manifests, including the internal `ops` toolkit.
        let (status, body) = running
            .invoke("toolkits.publish", "dev:alice", json!({}), None, None, None)
            .await;
        assert_eq!(status, 200, "publish: {body}");

        // A run to bind the grant to. No job binding: the release-grant check is another test's
        // subject, and a run without one has nothing to narrow it.
        let mut tx = store::begin_scoped(&pg.owner, seeded.tenant)
            .await
            .expect("a scoped write");
        let project_id: Uuid = sqlx::query_scalar(
            "INSERT INTO project (tenant_id, key, name) VALUES ($1, $2, $3) RETURNING id",
        )
        .bind(seeded.tenant_id)
        .bind(format!("OPS-{}", Uuid::now_v7().simple()))
        .bind("Ops toolkit proof")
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

    /// Grant the run a read ceiling over the `ops` toolkit, bound to `namespace`.
    async fn bind(&self, namespace: &str) -> Value {
        let (status, body) = self
            .running
            .invoke(
                "tool_bindings.create",
                "dev:alice",
                json!({
                    "run_id": self.run_id,
                    "toolkit_key": "ops",
                    "effect_ceiling": "read",
                    "namespace": namespace,
                }),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(status, 200, "bind the ops toolkit: {body}");
        output(&body).clone()
    }

    async fn call(&self, namespace: &str) -> (u16, Value) {
        self.running
            .invoke(
                "tools.call",
                "dev:alice",
                json!({
                    "run_id": self.run_id,
                    "tool": "ops.pods",
                    "input": {"namespace": namespace, "label_selector": "app=conveyor"},
                }),
                None,
                None,
                None,
            )
            .await
    }

    /// A call that omits the namespace entirely: the binding supplies it (#958).
    async fn call_without_namespace(&self) -> (u16, Value) {
        self.running
            .invoke(
                "tools.call",
                "dev:alice",
                json!({
                    "run_id": self.run_id,
                    "tool": "ops.pods",
                    "input": {"label_selector": "app=conveyor"},
                }),
                None,
                None,
                None,
            )
            .await
    }

    /// Grant a binding that names no namespace.
    async fn bind_without_namespace(&self) -> Value {
        let (status, body) = self
            .running
            .invoke(
                "tool_bindings.create",
                "dev:alice",
                json!({
                    "run_id": self.run_id,
                    "toolkit_key": "ops",
                    "effect_ceiling": "read",
                }),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(
            status, 200,
            "bind the ops toolkit without a namespace: {body}"
        );
        output(&body).clone()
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

/// P1.1 — a bound call reaches the cluster with the binding's namespace, and leaves exactly one
/// ledger row naming the tool version.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_binding_namespace_reaches_the_destination_and_one_ledger_row() {
    let _serial = ENV.lock().await;
    let fixture = Fixture::new().await;
    let stub = Stub::start().await;
    support::set_env("OPS_API_URL", &stub.base);
    support::set_env("OPS_TOKEN", "test-token");
    // Keep the client away from any mounted service-account CA: this is a plain HTTP stub.
    support::set_env("OPS_CA_PATH", "/nonexistent/conveyor-test-ca.pem");
    fixture.bind("conveyor").await;

    // The caller omits the namespace: the binding supplies it, and the injection happens before
    // the schema is validated (deleting the injection turns this into a 422).
    let (status, body) = fixture.call_without_namespace().await;
    assert_eq!(status, 200, "the bound call: {body}");
    let out = output(&body);
    assert_eq!(out["namespace"], json!("conveyor"), "{body}");
    assert_eq!(out["resource"], json!("pods"), "{body}");
    assert_eq!(out["count"], json!(0), "{body}");

    // The destination saw the BINDING's namespace, in the one namespace-scoped API path.
    assert_eq!(
        stub.paths(),
        vec!["/api/v1/namespaces/conveyor/pods".to_owned()],
        "one read, at the bound namespace"
    );

    // One call, one ledger row: the run, the canonical tool name, the toolkit and its own tool
    // key, and the destination's status.
    let rows = fixture.ledger().await;
    assert_eq!(rows.len(), 1, "one call is one ledger row: {rows:?}");
    let (run_id, tool_key, toolkit_key, resolved_key, call_status, http_status) = &rows[0];
    assert_eq!(*run_id, Some(fixture.run_id));
    assert_eq!(tool_key, "ops.pods");
    assert_eq!(toolkit_key, "ops");
    assert_eq!(resolved_key, "pods");
    assert_eq!(call_status, "ok");
    assert_eq!(*http_status, Some(200));

    // conveyor#2312: an evidence run records the served route's own answer as the T14 receipt
    // for the internal toolkit. A normal test run names no directory and writes nothing.
    if let Some(dir) = std::env::var_os("CONVEYOR_T14_RECEIPT_DIR") {
        record_serve_receipt(std::path::Path::new(&dir), fixture.run_id, &body);
    }
}

/// Write the serve route's `tools.call` answer as the T14 receipt for the internal toolkit.
///
/// The envelope is the served response unchanged (`request_id` and `duration_ms` are the
/// engine's); the route and action name where it came from. The request file is the body the
/// served router received. This is the `ops` toolkit's live receipt: the engine itself is an
/// internal toolkit's destination (T7/#958).
fn record_serve_receipt(dir: &std::path::Path, run_id: Uuid, body: &Value) {
    std::fs::create_dir_all(dir).expect("create the receipt directory");
    let receipt = json!({
        "route": "serve",
        "action": "tools.call",
        "request_id": body.get("request_id").cloned().unwrap_or(Value::Null),
        "duration_ms": body.get("duration_ms").cloned().unwrap_or(Value::Null),
        "output": body.get("output").cloned().unwrap_or(Value::Null),
    });
    std::fs::write(
        dir.join("14-call-ops.json"),
        format!(
            "{}\n",
            serde_json::to_string_pretty(&receipt).expect("serialize the receipt")
        ),
    )
    .expect("write the receipt");
    let input = json!({
        "input": {
            "run_id": run_id,
            "tool": "ops.pods",
            "input": {"label_selector": "app=conveyor"},
        }
    });
    std::fs::write(
        dir.join("14-call-ops-input.json"),
        format!(
            "{}\n",
            serde_json::to_string_pretty(&input).expect("serialize the request")
        ),
    )
    .expect("write the request");
}

/// P1.2 — a namespace outside the binding is refused before the destination and before the
/// ledger: no row, no call.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_out_of_binding_namespace_is_refused_before_anything() {
    let _serial = ENV.lock().await;
    let fixture = Fixture::new().await;
    let stub = Stub::start().await;
    support::set_env("OPS_API_URL", &stub.base);
    support::set_env("OPS_TOKEN", "test-token");
    support::set_env("OPS_CA_PATH", "/nonexistent/conveyor-test-ca.pem");
    fixture.bind("conveyor").await;

    // The successful call fixes the baseline: one ledger row, one API read.
    let (status, body) = fixture.call("conveyor").await;
    assert_eq!(status, 200, "the bound call: {body}");
    assert_eq!(fixture.ledger().await.len(), 1);
    assert_eq!(stub.paths().len(), 1);

    // Naming another namespace is refused, and nothing moves.
    let (status, body) = fixture.call("kube-system").await;
    assert_eq!(status, 403, "the out-of-binding call: {body}");
    assert_eq!(body["type"], json!("tool_namespace_forbidden"), "{body}");
    assert_eq!(
        fixture.ledger().await.len(),
        1,
        "a refused namespace writes no ledger row"
    );
    assert_eq!(
        stub.paths().len(),
        1,
        "a refused namespace reaches no destination"
    );
}

/// P1.3 — the binding's namespace carries the same Kubernetes-name shape the actions validate,
/// so it cannot smuggle a path segment into the API path.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_binding_namespace_outside_the_name_shape_is_refused() {
    let fixture = Fixture::new().await;
    let (status, body) = fixture
        .running
        .invoke(
            "tool_bindings.create",
            "dev:alice",
            json!({
                "run_id": fixture.run_id,
                "toolkit_key": "ops",
                "effect_ceiling": "read",
                "namespace": "kube-system/../default",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(body["errors"][0]["field"], json!("namespace"), "{body}");
}

/// P1.4 — a binding that names no namespace cannot dispatch a cluster tool: the refusal is typed,
/// before any destination call and before any ledger row.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_binding_without_a_namespace_is_refused_before_anything() {
    let _serial = ENV.lock().await;
    let fixture = Fixture::new().await;
    let stub = Stub::start().await;
    support::set_env("OPS_API_URL", &stub.base);
    support::set_env("OPS_TOKEN", "test-token");
    support::set_env("OPS_CA_PATH", "/nonexistent/conveyor-test-ca.pem");
    fixture.bind_without_namespace().await;

    let (status, body) = fixture.call_without_namespace().await;
    assert_eq!(status, 409, "an unbound namespace is refused: {body}");
    assert_eq!(body["type"], json!("tool_not_ready"), "{body}");
    assert!(
        fixture.ledger().await.is_empty(),
        "a refused call writes no ledger row"
    );
    assert!(
        stub.paths().is_empty(),
        "a refused call reaches no destination"
    );
}
