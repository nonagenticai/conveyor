//! conveyor#1921 P3 (`@verify=AGWIRE.3.1`) — the first agent→toolkit grant, proven against the
//! SHIPPED declaration: `seed/agent-grants.json` (agent `sre`, toolkit `ops`, ceiling `read`) and
//! the embedded `ops` manifest, published through `toolkits.publish` so every tool's effect is
//! copied from the live `ActionSpec` exactly as the estate publishes it.
//!
//! `agent_run_resolved.rs` proves the generic projection with a `fixtures` toolkit; this binary
//! proves what the unit actually ships: the declaration's read tools reach the model, the
//! toolkit's write verbs never do, and the call lands on the agent's run with the agent id.
//!
//! A separate binary from `agent_run_resolved` because `CONVEYOR_EXTERNAL_INFERENCE_URL` and
//! `OPS_API_URL` are process-global; the one lock serialises every env-setting test here.

use crate::support;

use std::collections::BTreeSet;
use std::path::Path;
use std::sync::{Arc, Mutex};

use conveyor_store::begin_scoped;
use serde_json::{Value, json};
use uuid::Uuid;

static SERIAL: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

fn id_of(value: &Value, key: &str) -> String {
    value[key]
        .as_str()
        .unwrap_or_else(|| panic!("{key} is missing from {value}"))
        .to_owned()
}

fn seed_json(name: &str) -> Value {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join("seed")
        .join(name);
    let raw = std::fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("read {}: {error}", path.display()));
    serde_json::from_str(&raw).unwrap_or_else(|error| panic!("parse {}: {error}", path.display()))
}

async fn fixture() -> (support::Pg, support::Seeded, support::Running) {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    conveyor_store::seed::catalogue(&pg.owner)
        .await
        .expect("the catalogue seed");
    let running = support::Running::start(&pg).await;
    (pg, seeded, running)
}

/// One active capability and one active executor carrying `tools.call` — the broker gate.
async fn seed_executor_with(
    pg: &support::Pg,
    seeded: &support::Seeded,
    allowed_actions: &[&str],
) -> (Uuid, Uuid) {
    let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope");
    let (capability_id,): (Uuid,) = sqlx::query_as(
        "INSERT INTO capability (tenant_id, code, label, status)
         VALUES ($1, 'cap.agent', 'Agent', 'active') RETURNING id",
    )
    .bind(seeded.tenant.as_uuid())
    .fetch_one(&mut *tx)
    .await
    .expect("insert capability");
    let allowed: Vec<String> = allowed_actions
        .iter()
        .map(|name| (*name).to_owned())
        .collect();
    sqlx::query(
        "INSERT INTO prompt (tenant_id, key, version, status, title)
         VALUES ($1, 'resolved_exec', 1, 'active', 'Resolved executor prompt')",
    )
    .bind(seeded.tenant.as_uuid())
    .execute(&mut *tx)
    .await
    .expect("insert prompt");
    let (prompt_id,): (Uuid,) = sqlx::query_as(
        "SELECT id FROM prompt WHERE tenant_id = $1 AND key = 'resolved_exec' AND version = 1",
    )
    .bind(seeded.tenant.as_uuid())
    .fetch_one(&mut *tx)
    .await
    .expect("prompt id");
    sqlx::query(
        "INSERT INTO prompt_section
             (tenant_id, prompt_id, position, source_kind, required, template)
         VALUES ($1, $2, 1, 'system', true, 'You are a resolved test executor.')",
    )
    .bind(seeded.tenant.as_uuid())
    .bind(prompt_id)
    .execute(&mut *tx)
    .await
    .expect("insert prompt section");
    let (agent_id,): (Uuid,) = sqlx::query_as(
        "INSERT INTO capability_agent
             (tenant_id, capability_id, key, role, status, model_ref, prompt_ref, allowed_actions,
              max_iterations, timeout_secs)
         VALUES ($1, $2, 'agent', 'tool_agent', 'active', 'resolved-model', 'resolved_exec@1', $3, 3, 60)
         RETURNING id",
    )
    .bind(seeded.tenant.as_uuid())
    .bind(capability_id)
    .bind(&allowed)
    .fetch_one(&mut *tx)
    .await
    .expect("insert executor");
    tx.commit().await.expect("commit");
    (capability_id, agent_id)
}

/// A published one-node workflow whose only input is the user message.
async fn published_agent_workflow(running: &support::Running) -> String {
    let (status, created) = running
        .invoke(
            "workflows.create",
            "dev:alice",
            json!({
                "key": "cap.ops_grant",
                "title": "Ops-granted capability agent",
                "definition": {
                    "schema": 1,
                    "nodes": [{
                        "id": "think",
                        "kind": "action",
                        "action": "agent.run",
                        "input_template": {"messages": [{"role": "user", "content": "check the pods"}]}
                    }],
                    "edges": []
                }
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{created}");
    let workflow_id = id_of(output(&created), "workflow_id");
    let (status, published) = running
        .invoke(
            "workflows.publish",
            "dev:alice",
            json!({"workflow_id": workflow_id}),
            Some("1"),
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{published}");
    workflow_id
}

async fn project(running: &support::Running) -> String {
    let (status, created) = running
        .invoke(
            "projects.create",
            "dev:alice",
            json!({"title": format!("Ops grant {}", Uuid::now_v7().simple())}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{created}");
    id_of(output(&created), "id")
}

async fn start_workflow_run(
    running: &support::Running,
    project_id: &str,
    workflow_id: &str,
    agent: Uuid,
) -> String {
    // The model-calling run must declare its spend ceiling (#526 / D45).
    let (status, body) = running
        .invoke(
            "workflow_runs.start",
            "dev:alice",
            json!({
                "workflow_id": workflow_id,
                "project_id": project_id,
                "capability_agent_id": agent,
                "inputs": {"limits": {"cost_budget_usd": 5.0}}
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    id_of(output(&body), "id")
}

/// Two ticks: the executor writes the node's outcome first and settles the run on the next plan.
async fn drive(pg: &support::Pg, seeded: &support::Seeded, run: &str) {
    for pass in 1..=2 {
        conveyor_actions::workflow::node::execute_node(
            &pg.runtime,
            seeded.tenant,
            "dev",
            Uuid::parse_str(run).expect("run id"),
        )
        .await
        .unwrap_or_else(|failure| panic!("tick {pass}: {}", failure.message));
    }
}

async fn run_status(pg: &support::Pg, seeded: &support::Seeded, run: &str) -> String {
    sqlx::query_scalar("SELECT status FROM run WHERE tenant_id = $1 AND id = $2")
        .bind(seeded.tenant_id)
        .bind(Uuid::parse_str(run).expect("run id"))
        .fetch_one(&pg.super_pool)
        .await
        .expect("the run row")
}

/// A stand-in for the Kubernetes API: it records every path and answers an empty pod list.
struct KubeStub {
    base: String,
    paths: Arc<Mutex<Vec<String>>>,
}

impl KubeStub {
    async fn start() -> KubeStub {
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
        KubeStub { paths, base }
    }

    fn paths(&self) -> Vec<String> {
        self.paths.lock().expect("lock the stub").clone()
    }
}

/// A router that asks for `ops_pods` once (its read grant), then answers text.
async fn stub_router_with_a_read_call() -> (String, Arc<Mutex<Vec<Value>>>) {
    let bodies: Arc<Mutex<Vec<Value>>> = Arc::new(Mutex::new(Vec::new()));
    let captured = bodies.clone();
    let calls = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let app = axum::Router::new().route(
        "/api/chat/completions",
        axum::routing::post(move |axum::Json(body): axum::Json<Value>| {
            let captured = captured.clone();
            let calls = calls.clone();
            async move {
                captured.lock().expect("bodies").push(body);
                let first = calls.fetch_add(1, std::sync::atomic::Ordering::SeqCst) == 0;
                let message = if first {
                    json!({
                        "role": "assistant",
                        "content": null,
                        "tool_calls": [{
                            "id": "call-1",
                            "type": "function",
                            "function": {
                                "name": "ops_pods",
                                "arguments": "{\"label_selector\":\"app=conveyor\"}"
                            }
                        }]
                    })
                } else {
                    json!({"role": "assistant", "content": "checked"})
                };
                axum::Json(json!({
                    "id": "chatcmpl-ops-grant",
                    "choices": [{
                        "index": 0,
                        "message": message,
                        "finish_reason": if first { "tool_calls" } else { "stop" }
                    }],
                    "usage": {"total_tokens": 9}
                }))
            }
        }),
    );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind stub");
    let base = format!("http://{}", listener.local_addr().expect("addr"));
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    (base, bodies)
}

/// The declaration under test: the sre grant's toolkit, ceiling and expected read set.
fn declared_grant() -> Value {
    let declaration = seed_json("agent-grants.json");
    let grant = declaration["grants"]
        .as_array()
        .and_then(|rows| rows.iter().find(|row| row["agent_key"] == "sre"))
        .unwrap_or_else(|| panic!("seed/agent-grants.json carries no sre grant: {declaration}"))
        .clone();
    assert_eq!(grant["toolkit_key"], "ops", "{grant}");
    assert_eq!(grant["effect_ceiling"], "read", "{grant}");
    grant
}

/// The embedded ops manifest's tool keys — the surface the ceiling narrows.
fn ops_tool_keys() -> Vec<String> {
    let manifest = seed_json("toolkits/ops.json");
    assert_eq!(manifest["status"], "published", "{manifest}");
    manifest["tools"]
        .as_array()
        .expect("ops tools")
        .iter()
        .map(|row| {
            row["key"]
                .as_str()
                .unwrap_or_else(|| panic!("tool key: {row}"))
                .to_owned()
        })
        .collect()
}

/// @verify=AGWIRE.3.1
///
/// The shipped declaration reaches the model: the sre agent's agent-targeted `ops` binding at
/// ceiling `read` projects exactly the declaration's five read tools, never the toolkit's write
/// verbs, and the broker ledgers the call on the agent's own run.
#[tokio::test]
async fn the_shipped_sre_grant_projects_its_reads_and_not_its_writes() {
    let _serial = SERIAL.lock().await;
    let (pg, seeded, running) = fixture().await;

    // The estate's own publish path: the embedded manifests, with each tool's effect copied from
    // the live ActionSpec (not a hand-written fixture effect).
    let (status, body) = running
        .invoke("toolkits.publish", "dev:alice", json!({}), None, None, None)
        .await;
    assert_eq!(status, 200, "publish the embedded toolkits: {body}");

    let kube = KubeStub::start().await;
    support::set_env("OPS_API_URL", &kube.base);
    support::set_env("OPS_TOKEN", "test-token");
    support::set_env("OPS_CA_PATH", "/nonexistent/conveyor-test-ca.pem");
    let (base, bodies) = stub_router_with_a_read_call().await;
    support::register_service_endpoint(&pg, seeded.tenant, "llm_medium", &base, None).await;

    let (_capability, agent) = seed_executor_with(&pg, &seeded, &["tools.call"]).await;
    let workflow = published_agent_workflow(&running).await;
    let project = project(&running).await;
    let run = start_workflow_run(&running, &project, &workflow, agent).await;

    // The live action the drill uses — the agent is the binding's target, the namespace is the
    // binding's (the ops destination never takes it from the caller).
    let (status, binding) = running
        .invoke(
            "tool_bindings.create",
            "dev:alice",
            json!({
                "capability_agent_id": agent,
                "toolkit_key": "ops",
                "effect_ceiling": "read",
                "namespace": "conveyor",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "bind the ops toolkit to the agent: {binding}");

    drive(&pg, &seeded, &run).await;
    assert_eq!(run_status(&pg, &seeded, &run).await, "succeeded");

    let grant = declared_grant();
    let expected: BTreeSet<String> = grant["expected_tools"]
        .as_array()
        .expect("expected_tools")
        .iter()
        .map(|tool| {
            tool.as_str()
                .unwrap_or_else(|| panic!("expected tool: {tool}"))
                .to_owned()
        })
        .collect();
    assert_eq!(
        expected,
        BTreeSet::from([
            "pods".to_owned(),
            "deployments".to_owned(),
            "events".to_owned(),
            "logs".to_owned(),
            "flux_status".to_owned(),
        ]),
        "the declaration names the five ops reads"
    );
    let manifest = ops_tool_keys();
    for tool in &expected {
        assert!(
            manifest.contains(tool),
            "{tool} is not in the ops manifest: {manifest:?}"
        );
    }

    {
        let bodies = bodies.lock().expect("bodies");
        assert_eq!(bodies.len(), 2, "one tool turn, then the answer");
        let tools = bodies[0]["tools"]
            .as_array()
            .unwrap_or_else(|| panic!("the granted surface is sent: {}", bodies[0]));
        let names: BTreeSet<String> = tools
            .iter()
            .map(|tool| {
                tool["function"]["name"]
                    .as_str()
                    .unwrap_or_default()
                    .to_owned()
            })
            .collect();
        let wanted: BTreeSet<String> = expected.iter().map(|tool| format!("ops_{tool}")).collect();
        assert_eq!(
            names, wanted,
            "the model's surface is exactly the declaration's reads: {tools:?}"
        );
        for verb in ["restart", "scale", "rollback", "flag_flip"] {
            assert!(
                !names.contains(&format!("ops_{verb}")),
                "a write verb above the read ceiling is never projected: {names:?}"
            );
        }
    }

    assert_eq!(
        kube.paths(),
        vec!["/api/v1/namespaces/conveyor/pods".to_owned()],
        "one read, at the binding's namespace"
    );

    let mut tx = begin_scoped(&pg.owner, seeded.tenant).await.expect("scope");
    let rows: Vec<(String, String, String, Option<Uuid>)> = sqlx::query_as(
        "SELECT c.tool_key, c.toolkit_key, c.status, r.capability_agent_id
           FROM tool_call c JOIN run r ON r.id = c.run_id
          WHERE c.tenant_id = $1 AND c.run_id = $2",
    )
    .bind(seeded.tenant.as_uuid())
    .bind(Uuid::parse_str(&run).expect("run uuid"))
    .fetch_all(&mut *tx)
    .await
    .expect("read the ledger");
    tx.commit().await.expect("commit");
    assert_eq!(rows.len(), 1, "one call is one ledger row: {rows:?}");
    assert_eq!(rows[0].0, "ops.pods");
    assert_eq!(rows[0].1, "ops");
    assert_eq!(rows[0].2, "ok");
    assert_eq!(
        rows[0].3,
        Some(agent),
        "the run the call lands on carries the agent id"
    );
}

/// @verify=DI-1.3
///
/// The seeded media/production toolkit and its agent grant cover every in-process production
/// action across `media.*`, `decks.*`, `produce.*`, `analyse.*` and `studio.*`, and the manifest
/// validates against the live action registry. The toolkit is `published` with its dated
/// serve-route receipt (#3286) and the grant is armed with no `pending_live` (#3436), so the
/// declaration matches `role-text.json`.
#[test]
fn media_production_toolkit_and_grants_cover_production_actions() {
    use conveyor_actions::registry::registry;
    use conveyor_actions::spec::{Effect, HandlerRef};
    use conveyor_actions::toolkits::manifest::{self, manifests};
    use conveyor_actions::toolkits::publish;

    const PRODUCTION_PREFIXES: [&str; 5] = ["media.", "decks.", "produce.", "analyse.", "studio."];
    let actions = registry();

    let manifests = manifests().expect("the embedded toolkit manifests validate");
    let toolkit = manifests
        .iter()
        .find(|manifest| manifest.key == "media_production")
        .expect("the seeded media_production toolkit is embedded");
    assert_eq!(
        toolkit.destination.as_deref(),
        Some("internal"),
        "the production toolkit dispatches compiled in-process handlers"
    );
    assert_eq!(
        toolkit.status, "published",
        "published with its dated serve-route receipt (docs/evidence/t14/live/2026-12-21)"
    );
    manifest::validate(toolkit)
        .expect("the seeded media production toolkit validates against the action registry");
    publish::check_contract(toolkit)
        .expect("every write tool declares idempotency required and a read-back sibling");

    let mut tool_keys: BTreeSet<String> = BTreeSet::new();
    let mut covered_actions: BTreeSet<String> = BTreeSet::new();
    for tool in &toolkit.tools {
        assert!(
            tool_keys.insert(tool.key.clone()),
            "duplicate tool key {}",
            tool.key
        );
        let spec = actions
            .get(tool.action.as_str())
            .unwrap_or_else(|| panic!("{} is not a registered action: {tool:?}", tool.action));
        assert!(
            matches!(
                spec.handler,
                HandlerRef::Internal(_) | HandlerRef::Detached(_)
            ),
            "{} must be an in-process handler for the internal toolkit: {:?}",
            tool.action,
            spec.handler
        );
        covered_actions.insert(tool.action.clone());
        if matches!(spec.effect, Effect::Write | Effect::Destructive) {
            assert_eq!(
                tool.idempotency.as_deref(),
                Some("required"),
                "{} is a write and declares idempotency required",
                tool.key
            );
            assert!(
                tool.verification.is_some() || tool.verify.is_some(),
                "{} is a write and declares a verification path",
                tool.key
            );
        }
    }

    // Every write's declared read-back is a read action in this same toolkit.
    for tool in &toolkit.tools {
        let read_backs: Vec<&str> = tool
            .verification
            .as_deref()
            .into_iter()
            .chain(
                tool.verify
                    .as_ref()
                    .and_then(|verify| verify.read_back.as_deref()),
            )
            .collect();
        for read_back in read_backs {
            let sibling = toolkit
                .tools
                .iter()
                .find(|candidate| candidate.key == read_back)
                .unwrap_or_else(|| {
                    panic!(
                        "{} verifies through unknown sibling {read_back:?}",
                        tool.key
                    )
                });
            let sibling_spec = actions
                .get(sibling.action.as_str())
                .unwrap_or_else(|| panic!("{} is not a registered action", sibling.action));
            assert_eq!(
                sibling_spec.effect,
                Effect::Read,
                "{} verifies through {read_back}, which is not a read",
                tool.key
            );
        }
    }

    // The coverage set: every registered in-process action in the five production namespaces.
    let expected: BTreeSet<String> = actions
        .iter()
        .filter(|spec| {
            PRODUCTION_PREFIXES
                .iter()
                .any(|prefix| spec.name.as_ref().starts_with(*prefix))
        })
        .filter(|spec| {
            matches!(
                spec.handler,
                HandlerRef::Internal(_) | HandlerRef::Detached(_)
            )
        })
        .map(|spec| spec.name.to_string())
        .collect();
    assert!(
        !expected.is_empty(),
        "the production action set must not be empty"
    );
    for action in &expected {
        assert!(
            covered_actions.contains(action),
            "the media_production toolkit does not cover in-process production action {action}"
        );
    }
    for prefix in PRODUCTION_PREFIXES {
        assert!(
            expected.iter().any(|action| action.starts_with(prefix)),
            "no registered in-process production action starts with {prefix}"
        );
        assert!(
            covered_actions
                .iter()
                .any(|action| action.starts_with(prefix)),
            "the toolkit covers no action starting with {prefix}"
        );
    }

    // The seeded grants: every granted tool exists in the toolkit and its action is within the
    // ceiling; together they name every in-process production action across all five namespaces.
    let declaration = seed_json("agent-grants.json");
    let grants: Vec<&Value> = declaration["grants"]
        .as_array()
        .expect("grants array")
        .iter()
        .filter(|grant| grant["toolkit_key"] == "media_production")
        .collect();
    assert!(
        !grants.is_empty(),
        "seed/agent-grants.json declares no media_production grant"
    );
    let mut granted_tools: BTreeSet<String> = BTreeSet::new();
    let mut granted_actions: BTreeSet<String> = BTreeSet::new();
    for grant in grants {
        assert_ne!(
            grant["pending_live"].as_bool(),
            Some(true),
            "the grant is armed with no pending_live once its live binding is recorded (#3436): {grant}"
        );
        let ceiling_text = grant["effect_ceiling"]
            .as_str()
            .expect("the grant names an effect ceiling");
        let ceiling = Effect::parse(ceiling_text)
            .unwrap_or_else(|| panic!("{ceiling_text:?} is not a known effect ceiling"));
        for expected_tool in grant["expected_tools"]
            .as_array()
            .expect("expected_tools array")
        {
            let key = expected_tool
                .as_str()
                .unwrap_or_else(|| panic!("tool key: {expected_tool}"));
            let tool = toolkit
                .tools
                .iter()
                .find(|tool| tool.key == key)
                .unwrap_or_else(|| {
                    panic!("grant expects {key}, which is absent from the media_production toolkit")
                });
            let spec = actions
                .get(tool.action.as_str())
                .unwrap_or_else(|| panic!("{} is not a registered action", tool.action));
            assert!(
                spec.effect.rank() <= ceiling.rank(),
                "{} is {} above the grant ceiling {ceiling_text}",
                tool.action,
                spec.effect.as_str()
            );
            granted_tools.insert(key.to_owned());
            granted_actions.insert(tool.action.clone());
        }
    }
    assert_eq!(
        granted_tools, tool_keys,
        "the grant expects exactly the toolkit's tools"
    );
    for prefix in PRODUCTION_PREFIXES {
        assert!(
            granted_actions
                .iter()
                .any(|action| action.starts_with(prefix)),
            "the grant names no production action starting with {prefix}"
        );
    }
    for action in &expected {
        assert!(
            granted_actions.contains(action),
            "the grant does not name production action {action}"
        );
    }

    // The role agent declares tools.call and names the production actions across every family;
    // its role text is present for the wiring drill.
    let roles = seed_json("role-agents.json");
    let agent = roles["agents"]
        .as_array()
        .expect("agents array")
        .iter()
        .find(|agent| agent["key"] == "media_producer")
        .expect("seed/role-agents.json declares the media_producer agent");
    let allowed: BTreeSet<String> = agent["allowed_actions"]
        .as_array()
        .expect("allowed_actions array")
        .iter()
        .map(|action| {
            action
                .as_str()
                .unwrap_or_else(|| panic!("allowed action: {action}"))
                .to_owned()
        })
        .collect();
    assert!(
        allowed.contains("tools.call"),
        "media_producer must declare tools.call to reach the toolkit: {allowed:?}"
    );
    for prefix in PRODUCTION_PREFIXES {
        assert!(
            allowed.iter().any(|action| action.starts_with(prefix)),
            "media_producer names no action starting with {prefix}: {allowed:?}"
        );
    }
    assert!(
        roles["role_text"]["media_producer"]
            .as_str()
            .is_some_and(|text| !text.trim().is_empty()),
        "media_producer carries its role text"
    );
}

/// @verify=DFGRANT-1.1
///
/// The `media_producer` grant declares no `pending_live`, its expected tool set is the 93-tool
/// `media_production` manifest (91 at the live v3 deploy plus `media_render_mermaid` added by
/// #3435 and `media_qa_page` added by #2942), and the committed live wiring evidence
/// (`docs/evidence/agent-wiring/role-text.json`) records an enabled agent-targeted binding pinned
/// to the published v3 toolkit version resolving the deployed 91-tool set (#3436).
#[test]
fn media_producer_live_binding_evidence_matches_the_grant() {
    let declaration = seed_json("agent-grants.json");
    let grant = declaration["grants"]
        .as_array()
        .expect("grants array")
        .iter()
        .find(|row| row["agent_key"] == "media_producer")
        .unwrap_or_else(|| {
            panic!("seed/agent-grants.json carries no media_producer grant: {declaration}")
        })
        .clone();
    assert_eq!(grant["toolkit_key"], "media_production", "{grant}");
    assert_eq!(grant["effect_ceiling"], "spend", "{grant}");
    assert_ne!(
        grant["pending_live"].as_bool(),
        Some(true),
        "the media_producer grant declares no pending_live: {grant}"
    );
    let expected: BTreeSet<String> = grant["expected_tools"]
        .as_array()
        .expect("expected_tools array")
        .iter()
        .map(|tool| {
            tool.as_str()
                .unwrap_or_else(|| panic!("expected tool: {tool}"))
                .to_owned()
        })
        .collect();
    assert_eq!(
        expected.len(),
        93,
        "the declaration names the published manifest plus the two post-v3 tools"
    );
    let added_in_3435: BTreeSet<String> = ["media_render_mermaid".to_owned()].into_iter().collect();
    assert!(
        added_in_3435.is_subset(&expected),
        "the declaration names media_render_mermaid added by #3435: {expected:?}"
    );
    let added_in_2942: BTreeSet<String> = ["media_qa_page".to_owned()].into_iter().collect();
    assert!(
        added_in_2942.is_subset(&expected),
        "the declaration names media_qa_page added by #2942: {expected:?}"
    );

    let manifest = seed_json("toolkits/media_production.json");
    assert_eq!(manifest["status"], "published", "{manifest}");
    let manifest_tools: BTreeSet<String> = manifest["tools"]
        .as_array()
        .expect("manifest tools")
        .iter()
        .map(|tool| {
            tool["key"]
                .as_str()
                .unwrap_or_else(|| panic!("manifest tool: {tool}"))
                .to_owned()
        })
        .collect();
    assert_eq!(
        manifest_tools, expected,
        "the grant expects exactly the manifest's 93 tools"
    );

    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let evidence_path = root.join("docs/evidence/agent-wiring/role-text.json");
    let raw = std::fs::read_to_string(&evidence_path)
        .unwrap_or_else(|error| panic!("read {}: {error}", evidence_path.display()));
    let evidence: Value = serde_json::from_str(&raw)
        .unwrap_or_else(|error| panic!("parse {}: {error}", evidence_path.display()));
    let media_agent = evidence["agents"]
        .as_array()
        .expect("evidence agents")
        .iter()
        .find(|row| row["agent_key"] == "media_producer")
        .unwrap_or_else(|| panic!("role-text.json records no media_producer agent: {evidence}"));
    let role_agent_id = media_agent["agent_id"]
        .as_str()
        .expect("media_producer agent id");
    assert!(
        Uuid::parse_str(role_agent_id).is_ok(),
        "media_producer agent id: {media_agent}"
    );

    let evidence_grant = evidence["grants"]
        .as_array()
        .expect("evidence grants")
        .iter()
        .find(|row| {
            row["agent_key"] == "media_producer" && row["toolkit_key"] == "media_production"
        })
        .unwrap_or_else(|| panic!("role-text.json records no media_producer grant: {evidence}"));
    assert_ne!(
        evidence_grant["pending_live"].as_bool(),
        Some(true),
        "the live wiring records the grant as applied, not pending: {evidence_grant}"
    );
    assert_eq!(
        evidence_grant["agent_id"], role_agent_id,
        "the binding targets the media_producer agent"
    );
    assert_eq!(
        evidence_grant["enabled"],
        json!(true),
        "the live binding is enabled: {evidence_grant}"
    );
    assert_eq!(
        evidence_grant["effect_ceiling"], "spend",
        "{evidence_grant}"
    );
    assert!(
        evidence_grant["binding_id"]
            .as_str()
            .is_some_and(|id| Uuid::parse_str(id).is_ok()),
        "the live binding carries its id: {evidence_grant}"
    );
    let resolved: BTreeSet<String> = evidence_grant["resolved_tools"]
        .as_array()
        .unwrap_or_else(|| panic!("resolved_tools array: {evidence_grant}"))
        .iter()
        .map(|tool| {
            tool.as_str()
                .unwrap_or_else(|| panic!("resolved tool: {tool}"))
                .to_owned()
        })
        .collect();
    let live_v3: BTreeSet<String> = expected
        .difference(&added_in_3435)
        .filter(|tool| !added_in_2942.contains(*tool))
        .cloned()
        .collect();
    assert_eq!(
        resolved, live_v3,
        "the enabled live binding resolves the deployed v3 91-tool set"
    );
    let declared_expected: BTreeSet<String> = evidence_grant["expected_tools"]
        .as_array()
        .expect("evidence expected_tools")
        .iter()
        .map(|tool| {
            tool.as_str()
                .unwrap_or_else(|| panic!("evidence expected tool: {tool}"))
                .to_owned()
        })
        .collect();
    assert_eq!(
        declared_expected, expected,
        "the evidence expected_tools match the declaration"
    );
    let allowed = evidence_grant["allowed_actions"]
        .as_array()
        .expect("evidence allowed_actions");
    assert!(
        allowed
            .iter()
            .any(|action| action.as_str() == Some("tools.call")),
        "media_producer carries tools.call: {evidence_grant}"
    );

    // The pinned version is the one the dated publish wave reports for media_production.
    let published_version = evidence_grant["toolkit_version"]
        .as_i64()
        .expect("evidence toolkit_version");
    assert!(
        published_version > 0,
        "pinned toolkit version: {evidence_grant}"
    );
    let publish_path = root.join("docs/evidence/t14/live/2026-12-23/00-publish.json");
    let publish_raw = std::fs::read_to_string(&publish_path)
        .unwrap_or_else(|error| panic!("read {}: {error}", publish_path.display()));
    let publish: Value = serde_json::from_str(&publish_raw).expect("parse publish evidence");
    let published = publish["toolkits"]
        .as_array()
        .expect("publish toolkits")
        .iter()
        .find(|row| row["key"] == "media_production")
        .unwrap_or_else(|| panic!("publish evidence names no media_production row: {publish}"));
    assert_eq!(published["status"], "published", "{published}");
    assert_eq!(
        published["toolkit_version"].as_i64(),
        Some(published_version),
        "the live binding is pinned to the published media_production version: \
         {evidence_grant} vs {published}"
    );
}
