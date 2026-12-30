//! S17 step 10 — the sandbox is fail-closed and its manifests carry the isolation contract.
//!
//! No cluster here: a live run needs a designated grading node (SPEC R12), so these tests are
//! the proof the fail-closed path and the pod shape are right before one exists. The driver's
//! tick is proved against a stub Kubernetes API at the bottom of the file.

use std::time::Duration;

use conveyor_domain::benchmark::{APPLY_PATCH_FAIL, APPLY_PATCH_PASS, EVAL_MARKER, TIMEOUT_MARKER};
use conveyor_server::sandbox::{
    CONFIGMAP_LIMIT, DEFAULT_PULL_SECRET, EVAL_TIMEOUT_S, GIT_APPLY_CMDS, GS_RELAY, GS_WRAPPER,
    GS_WRAPPER_DIR, NodeSelector, POD_DEADLINE_S, Sandbox, SandboxConfig, SandboxError, Toleration,
    runner_script,
};
use uuid::Uuid;

/// A real OCI digest: the sandbox refuses any image not pinned this way (P1.1).
const DIGEST: &str = "ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff";

fn pinned_image(id: &str) -> String {
    format!("registry.example.com:5000/swebench/{id}@sha256:{DIGEST}")
}

fn config() -> SandboxConfig {
    SandboxConfig {
        namespace: "swe-bench".to_owned(),
        api_url: "https://kubernetes.default.svc:443".to_owned(),
        token: "test-token".to_owned(),
        ca_pem: None,
        node_selector: None,
        toleration: None,
        pull_secret: DEFAULT_PULL_SECRET.to_owned(),
        timeout: Duration::from_millis(200),
    }
}

#[test]
fn an_unset_namespace_is_not_configured() {
    let err = SandboxConfig::from_lookup(|_| None, |_| None).unwrap_err();
    assert!(
        matches!(err, SandboxError::NotConfigured),
        "expected NotConfigured, got {err:?}"
    );
}

#[test]
fn a_namespace_without_a_credential_fails_closed() {
    let err = SandboxConfig::from_lookup(
        |key| (key == "SANDBOX_NAMESPACE").then(|| "swe-bench".to_owned()),
        |_| None,
    )
    .unwrap_err();
    assert!(
        matches!(err, SandboxError::Credential(_)),
        "expected Credential, got {err:?}"
    );
}

#[test]
fn a_missing_namespace_fails_closed_even_when_every_other_key_is_set() {
    // P1.3: the sandbox client cannot exist without its namespace, so the action layer's 503
    // (`benchmark_sandbox_not_configured`) fires before a Job, a ConfigMap or a case exists.
    let err = SandboxConfig::from_lookup(
        |key| match key {
            "SANDBOX_API_URL" => Some("https://kubernetes.default.svc:443".to_owned()),
            "SANDBOX_TOKEN" => Some("token".to_owned()),
            "SANDBOX_NODE_SELECTOR" => Some("kubernetes.io/hostname=compute-1".to_owned()),
            "SANDBOX_TOLERATION" => Some("ci-runner=true:NoSchedule".to_owned()),
            "SANDBOX_PULL_SECRET" => Some("registry-pull-secret".to_owned()),
            _ => None,
        },
        |_| Some(b"ca".to_vec()),
    )
    .unwrap_err();
    assert!(
        matches!(err, SandboxError::NotConfigured),
        "expected NotConfigured, got {err:?}"
    );
}

#[test]
fn the_node_selector_and_toleration_are_deployment_config() {
    let cfg = SandboxConfig::from_lookup(
        |key| match key {
            "SANDBOX_NAMESPACE" => Some("swe-bench".to_owned()),
            "SANDBOX_API_URL" => Some("https://kubernetes.default.svc:443".to_owned()),
            "SANDBOX_TOKEN" => Some("token".to_owned()),
            "SANDBOX_NODE_SELECTOR" => Some("kubernetes.io/hostname=hp3".to_owned()),
            "SANDBOX_TOLERATION" => Some("ci-runner=true:NoSchedule".to_owned()),
            _ => None,
        },
        |_| None,
    )
    .unwrap();
    assert_eq!(
        cfg.node_selector,
        Some(NodeSelector {
            key: "kubernetes.io/hostname".to_owned(),
            value: "hp3".to_owned(),
        })
    );
    assert_eq!(
        cfg.toleration,
        Some(Toleration {
            key: "ci-runner".to_owned(),
            value: "true".to_owned(),
            effect: "NoSchedule".to_owned(),
        })
    );
}

#[test]
fn the_manifest_carries_the_isolation_contract() {
    let sandbox = Sandbox::new(config()).unwrap();
    let run = Uuid::now_v7();
    let (configmap, bin_configmap, job) = sandbox
        .manifests(
            run,
            "django__django-16493",
            &pinned_image("x"),
            "#!/bin/bash\necho eval\n",
            "diff --git a/x b/x\n",
        )
        .unwrap();

    let name = Sandbox::job_name(run, "django__django-16493");
    assert_eq!(configmap["metadata"]["name"], name.as_str());
    assert_eq!(
        configmap["data"]["patch.diff"],
        "diff --git a/x b/x\n".to_string()
    );
    assert!(
        configmap["data"]["run.sh"]
            .as_str()
            .unwrap()
            .contains("cd /testbed")
    );

    let pod = &job["spec"]["template"]["spec"];
    assert_eq!(pod["automountServiceAccountToken"], false);
    assert_eq!(pod["enableServiceLinks"], false);
    assert_eq!(pod["imagePullSecrets"][0]["name"], DEFAULT_PULL_SECRET);
    assert_eq!(
        pod["containers"][0]["image"],
        pinned_image("x"),
        "the pod runs the digest-pinned instance image"
    );
    assert_eq!(
        pod["containers"][0]["securityContext"]["allowPrivilegeEscalation"],
        false
    );
    assert_eq!(job["spec"]["backoffLimit"], 0);
    assert_eq!(job["spec"]["activeDeadlineSeconds"], POD_DEADLINE_S);
    assert_eq!(pod["containers"][0]["resources"]["limits"]["cpu"], "2");
    assert_eq!(pod["volumes"][0]["configMap"]["defaultMode"], 0o555);

    // The `gs` relay: the image's Ghostscript 9.55 refuses every `/testbed` read and write
    // (the `--permit-file-*` flags are ineffective in that build and `-dNOSAFER` is ignored),
    // while `/tmp` is allowed. The shim runs the relay, which mirrors the paths it is handed
    // under `/tmp` and copies the results back.
    let bin_name = Sandbox::wrapper_configmap_name(&name);
    assert_eq!(bin_configmap["metadata"]["name"], bin_name.as_str());
    let wrapper = bin_configmap["data"]["gs"]
        .as_str()
        .expect("the gs wrapper is a string");
    assert_eq!(wrapper, GS_WRAPPER, "the ConfigMap ships the shim verbatim");
    assert!(
        wrapper.starts_with("#!/bin/sh\n")
            && wrapper.contains("exec \"$PY\" /bench-bin/gs-relay.py \"$@\""),
        "the shim must exec the relay and pass its arguments through: {wrapper:?}"
    );
    let relay = bin_configmap["data"]["gs-relay.py"]
        .as_str()
        .expect("the gs relay is a string");
    assert_eq!(relay, GS_RELAY, "the ConfigMap ships the relay verbatim");
    assert!(
        relay.contains("GS = \"/usr/bin/gs\"")
            && relay.contains("ROOT = \"/testbed\"")
            && relay.contains("tempfile.mkdtemp")
            && relay.contains("setpagedevice"),
        "the relay must stage /testbed under /tmp around the real Ghostscript: {relay:?}"
    );

    let volumes = pod["volumes"].as_array().expect("volumes");
    let bin_volume = volumes
        .iter()
        .find(|volume| volume["name"] == "bench-bin")
        .expect("the wrapper ConfigMap is a volume");
    assert_eq!(bin_volume["configMap"]["name"], bin_name.as_str());
    assert_eq!(
        bin_volume["configMap"]["defaultMode"], 0o755,
        "the wrapper must be executable inside the pod"
    );

    let mounts = pod["containers"][0]["volumeMounts"]
        .as_array()
        .expect("volume mounts");
    let bin_mount = mounts
        .iter()
        .find(|mount| mount["name"] == "bench-bin")
        .expect("the wrapper volume is mounted");
    assert_eq!(bin_mount["mountPath"], GS_WRAPPER_DIR);
    assert_eq!(bin_mount["readOnly"], true);

    // `$(PATH)` in a pod env value would not expand from the image (kubelet only expands
    // variables it defines), so the runner script applies the ordering at runtime instead.
    let run_script = configmap["data"]["run.sh"]
        .as_str()
        .expect("the runner script is a string");
    let path_line = format!("export PATH=\"{GS_WRAPPER_DIR}:$PATH\"");
    let path_at = run_script
        .find(&path_line)
        .unwrap_or_else(|| panic!("{path_line:?} missing from the runner script"));
    let first_command = run_script
        .find("cp /bench/patch.diff")
        .expect("the runner script copies the patch");
    assert!(
        path_at < first_command,
        "the wrapper directory must be first on PATH before the runner runs any command"
    );

    assert!(
        pod.get("nodeSelector").is_none(),
        "a node selector must not be invented: the grading node is deployment config (SPEC R12)"
    );
}

#[test]
fn an_oversized_input_is_refused_before_create() {
    let sandbox = Sandbox::new(config()).unwrap();
    let err = sandbox
        .manifests(
            Uuid::now_v7(),
            "django__django-16493",
            &pinned_image("x"),
            &"x".repeat(CONFIGMAP_LIMIT),
            "",
        )
        .unwrap_err();
    assert!(
        matches!(err, SandboxError::ConfigMapTooLarge { .. }),
        "expected ConfigMapTooLarge, got {err:?}"
    );
}

#[test]
fn an_unpinned_image_is_refused_before_create() {
    let sandbox = Sandbox::new(config()).unwrap();
    let err = sandbox
        .manifests(
            Uuid::now_v7(),
            "django__django-16493",
            "registry.example.com:5000/swebench/x:latest",
            "#!/bin/bash\necho eval\n",
            "",
        )
        .unwrap_err();
    assert!(
        matches!(err, SandboxError::ImageNotPinned(_)),
        "expected ImageNotPinned, got {err:?}"
    );
}

#[test]
fn a_long_instance_id_keeps_the_job_name_under_63() {
    let run = Uuid::now_v7();
    let long = "a".repeat(120);
    let name = Sandbox::job_name(run, &long);
    assert!(name.len() <= 63, "{name:?} is {} chars", name.len());
    assert_eq!(
        name,
        Sandbox::job_name(run, &long),
        "the name is deterministic"
    );
    assert_ne!(name, Sandbox::job_name(Uuid::now_v7(), &long));
}

#[test]
fn the_runner_script_keeps_swebench_order_and_markers() {
    let script = runner_script();
    let mut previous = 0usize;
    for command in GIT_APPLY_CMDS {
        let needle = format!("\"{command}\"");
        let at = script
            .find(&needle)
            .unwrap_or_else(|| panic!("{needle:?} missing from the runner script"));
        assert!(at > previous, "{needle:?} is out of order");
        previous = at;
    }
    assert!(script.contains(APPLY_PATCH_FAIL));
    assert!(script.contains(APPLY_PATCH_PASS));
    assert!(script.contains(EVAL_MARKER));
    assert!(script.contains(TIMEOUT_MARKER));
    assert!(
        script.contains(&format!(
            "timeout {EVAL_TIMEOUT_S} /bin/bash /bench/eval.sh"
        )),
        "the eval timeout must be swebench's own default"
    );
    assert!(script.contains("git apply --check --reverse /tmp/patch.diff"));
}

// ── the driver tick against a stub Kubernetes API ───────────────────────────────────────────

use crate::common;

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use axum::Json;
use axum::Router;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::response::IntoResponse;
use axum::routing::{delete, get, post};
use conveyor_domain::TenantId;
use conveyor_server::benchmark_producer::produce;
use conveyor_server::benchmark_worker;
use conveyor_store as store;
use conveyor_store::benchmark::{NewRun, SeedDocument, SeedInstance};
use serde_json::json;

#[derive(Clone, Default)]
struct Stub {
    jobs: Arc<Mutex<Vec<String>>>,
    events: Arc<Mutex<Vec<String>>>,
    log: Arc<Mutex<String>>,
    /// Every created object body, so a test can assert the session Job's P2 manifest (#1735 P4).
    manifests: Arc<Mutex<Vec<serde_json::Value>>>,
    /// Every session exec argv, in order.
    execs: Arc<Mutex<Vec<String>>>,
}

impl Stub {
    fn record(&self, event: String) {
        self.events.lock().expect("events").push(event);
    }

    fn events(&self) -> Vec<String> {
        self.events.lock().expect("events").clone()
    }
}

async fn create_configmap(
    State(stub): State<Stub>,
    Json(body): Json<serde_json::Value>,
) -> impl IntoResponse {
    let name = body["metadata"]["name"]
        .as_str()
        .unwrap_or_default()
        .to_owned();
    stub.record(format!("configmap:create:{name}"));
    stub.manifests.lock().expect("manifests").push(body.clone());
    (StatusCode::CREATED, Json(body))
}

async fn create_job(
    State(stub): State<Stub>,
    Json(body): Json<serde_json::Value>,
) -> impl IntoResponse {
    let name = body["metadata"]["name"]
        .as_str()
        .unwrap_or_default()
        .to_owned();
    stub.jobs.lock().expect("jobs").push(name.clone());
    stub.record(format!("job:create:{name}"));
    stub.manifests.lock().expect("manifests").push(body.clone());
    (StatusCode::CREATED, Json(body))
}

async fn get_job(
    State(stub): State<Stub>,
    Path((_ns, name)): Path<(String, String)>,
) -> impl IntoResponse {
    stub.record(format!("job:get:{name}"));
    // A session Job must stay Running until the ready marker is read; every other Job is the
    // grading Job, and the stub finishes it immediately so the second tick reads it Succeeded.
    if name.starts_with("swbs-") {
        return Json(json!({"status": {"active": 1}}));
    }
    Json(json!({"status": {"succeeded": 1}}))
}

/// The run's session Jobs, found by the `conveyor/run` label the P2 client sends.
///
/// The name is synthesised deterministically for the run, so a test can bind a case to it without
/// creating a Job first (the cancel and reaper paths delete by label, not by stored name).
async fn list_jobs(
    State(stub): State<Stub>,
    Query(query): Query<HashMap<String, String>>,
) -> impl IntoResponse {
    let selector = query.get("labelSelector").cloned().unwrap_or_default();
    stub.record(format!("jobs:list:{selector}"));
    let session = selector
        .split(',')
        .find_map(|pair| pair.strip_prefix("conveyor/run="))
        .and_then(|raw| Uuid::parse_str(raw).ok())
        .map(|run| format!("swbs-{}-case-a1", &run.simple().to_string()[..12]));
    let items: Vec<serde_json::Value> = session
        .into_iter()
        .map(|name| json!({"metadata": {"name": name}}))
        .collect();
    Json(json!({ "items": items }))
}

async fn list_pods(Query(query): Query<HashMap<String, String>>) -> impl IntoResponse {
    let pod = query
        .get("labelSelector")
        .and_then(|selector| selector.strip_prefix("job-name="))
        .map(|name| format!("{name}-pod"))
        .unwrap_or_else(|| "pod".to_owned());
    // `phase` matters: the session exec resolves the *Running* pod by it (#1735 P2).
    Json(json!({"items": [{"metadata": {"name": pod}, "status": {"phase": "Running"}}]}))
}

async fn read_log(
    State(stub): State<Stub>,
    Path((_ns, pod)): Path<(String, String)>,
) -> impl IntoResponse {
    stub.record(format!("pod:log:{pod}"));
    if pod.starts_with("swbs-") {
        // The P2 session script prints this once the test patch is applied and committed.
        return "CONVEYOR_SESSION_READY\n".to_owned();
    }
    stub.log.lock().expect("log").clone()
}

/// The Kubernetes exec WebSocket the P2 client dials (protocol v5).
///
/// It records the argv, then after a brief idle window (the client sends no end-of-stdin marker,
/// #1803) answers with the command's stdout on channel 1 and a `Success` status on channel 3.
/// `git diff HEAD` answers the workspace diff; the other git steps answer nothing.
async fn exec(
    ws: axum::extract::ws::WebSocketUpgrade,
    Query(pairs): Query<Vec<(String, String)>>,
    State(stub): State<Stub>,
) -> axum::response::Response {
    let argv: Vec<String> = pairs
        .iter()
        .filter(|(key, _)| key == "command")
        .map(|(_, value)| value.clone())
        .collect();
    stub.execs.lock().expect("execs").push(argv.join(" "));
    stub.record(format!("exec:{}", argv.join(" ")));
    let is_diff = argv.join(" ") == "git diff HEAD";
    ws.protocols(["v5.channel.k8s.io"])
        .on_upgrade(move |mut socket| async move {
            use axum::extract::ws::Message;
            // The client sends no end-of-stdin marker (#1803 — the v4 `255` binary frame aborts
            // the real v5 stream), so the reply follows a brief idle window rather than a close.
            // Any 255 frame in that window is the forbidden marker and fails the test.
            while let Ok(Some(Ok(message))) =
                tokio::time::timeout(Duration::from_millis(250), socket.recv()).await
            {
                if let Message::Binary(bytes) = message {
                    assert_ne!(
                        bytes.first(),
                        Some(&255u8),
                        "the client must not send the v4 end-of-stdin marker (#1803)"
                    );
                }
            }
            if is_diff {
                let mut frame = vec![1u8];
                frame.extend_from_slice(SESSION_DIFF.as_bytes());
                if socket.send(Message::Binary(frame.into())).await.is_err() {
                    return;
                }
            }
            let status = json!({"status": "Success"}).to_string();
            let mut frame = vec![3u8];
            frame.extend_from_slice(status.as_bytes());
            let _ = socket.send(Message::Binary(frame.into())).await;
        })
}

async fn delete_job(
    State(stub): State<Stub>,
    Path((_ns, name)): Path<(String, String)>,
) -> impl IntoResponse {
    stub.record(format!("job:delete:{name}"));
    StatusCode::OK
}

async fn delete_configmap(
    State(stub): State<Stub>,
    Path((_ns, name)): Path<(String, String)>,
) -> impl IntoResponse {
    stub.record(format!("configmap:delete:{name}"));
    StatusCode::OK
}

/// The workspace diff the fake session returns for `git diff HEAD` — source only; the producer
/// resets the test-patch paths before diffing, so a test file never appears here.
const SESSION_DIFF: &str = "diff --git a/django/core.py b/django/core.py\n\
--- a/django/core.py\n\
+++ b/django/core.py\n\
@@ -1 +1 @@\n\
-a\n\
+b\n";

/// The stub Kubernetes API the P2 session client and the S17 driver share.
fn stub_app(stub: Stub) -> Router {
    Router::new()
        .route("/api/v1/namespaces/{ns}/configmaps", post(create_configmap))
        .route(
            "/api/v1/namespaces/{ns}/configmaps/{name}",
            delete(delete_configmap),
        )
        .route(
            "/apis/batch/v1/namespaces/{ns}/jobs",
            get(list_jobs).post(create_job),
        )
        .route(
            "/apis/batch/v1/namespaces/{ns}/jobs/{name}",
            get(get_job).delete(delete_job),
        )
        .route("/api/v1/namespaces/{ns}/pods", get(list_pods))
        .route("/api/v1/namespaces/{ns}/pods/{pod}/log", get(read_log))
        .route("/api/v1/namespaces/{ns}/pods/{pod}/exec", get(exec))
        .with_state(stub)
}

/// Serialises the two tests that configure the process-global session runbook.
static SESSION_SERIAL: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

/// Serve the stub API and return its base URL.
async fn serve(app: Router) -> String {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind the stub");
    let address = listener.local_addr().expect("stub address");
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    format!("http://{address}")
}

/// A minimal inference router: one final answer, no tools.
async fn inference(Json(_body): Json<serde_json::Value>) -> impl IntoResponse {
    Json(json!({
        "id": "chatcmpl-jobs",
        "object": "chat.completion",
        "model": "test-model",
        "choices": [{
            "index": 0,
            "message": {"role": "assistant", "content": "done"},
            "finish_reason": "stop",
        }],
        "usage": {"prompt_tokens": 1, "completion_tokens": 1, "total_tokens": 2},
    }))
}

fn instance(id: &str) -> SeedInstance {
    SeedInstance {
        instance_id: id.to_owned(),
        repo: "django/django".to_owned(),
        base_commit: "0".repeat(40),
        image: pinned_image(id),
        problem_statement: "fix it".to_owned(),
        oracle_files: vec!["django/core.py".to_owned()],
        gold_patch: "diff --git a/x b/x\n--- a/x\n+++ b/x\n@@ -1 +1 @@\n-a\n+b\n".to_owned(),
        test_patch: "diff --git a/t b/t\n".to_owned(),
        fail_to_pass: vec!["tests/test_core.py::test_fix".to_owned()],
        pass_to_pass: vec!["tests/test_core.py::test_keep".to_owned()],
        eval_script: "#!/bin/bash\necho eval\n".to_owned(),
        parser: "parse_log_django".to_owned(),
    }
}

fn seed_doc() -> SeedDocument {
    SeedDocument {
        schema: 1,
        slug: "driver-v1".to_owned(),
        dataset: "SWE-bench/SWE-bench_Verified".to_owned(),
        dataset_revision: "rev".to_owned(),
        swebench_version: "5.0.2".to_owned(),
        parser_version: "swebench-5.0.2".to_owned(),
        image_lock_sha256: "lock".to_owned(),
        seed_sha256: "seed".to_owned(),
        instances: vec![instance("django__django-1"), instance("django__django-2")],
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_driver_starts_grades_and_finishes_a_control_run() {
    let stub = Stub::default();
    *stub.log.lock().expect("log") =
        ">>>>> Applied Patch\n>>>>> conveyor-bench eval\n\n>>>>> End Test Output\n".to_owned();
    let address = serve(stub_app(stub.clone())).await;

    // The in-memory backend is the object store's own implementation (S09's test path); the
    // driver keeps every log as an S09 document, so the test needs a real sink.
    // SAFETY: `benchmark_jobs` is the only test binary that reads these vars, and the value is
    // set before any object store is built. `set_var` is unsafe in the 2024 edition.
    unsafe {
        std::env::set_var("CONVEYOR_S3_BACKEND", "memory");
    }
    let objects =
        conveyor_actions::integrations::objects::Objects::from_env().expect("memory object store");

    let db = common::TestDb::fresh().await;
    let tenant_id: Uuid = sqlx::query_scalar(
        "INSERT INTO tenant (slug, name) VALUES ('bench-driver', 'bench-driver') RETURNING id",
    )
    .fetch_one(&db.super_pool)
    .await
    .expect("tenant");
    let tenant = TenantId::from_uuid(tenant_id).expect("tenant");

    let mut tx = store::begin_scoped(&db.runtime, tenant)
        .await
        .expect("scoped");
    let (suite, created) = store::benchmark::seed_suite_tx(&mut tx, tenant, &seed_doc())
        .await
        .expect("seed");
    assert!(created);
    let ids = vec!["django__django-1".to_owned(), "django__django-2".to_owned()];
    let run = store::benchmark::create_run_tx(
        &mut tx,
        tenant,
        &NewRun {
            suite_id: suite.id,
            arm: "gold",
            subject_kind: "suite",
            capability_agent_id: None,
            process_id: None,
            subject_version: None,
            label: "control-gold",
            options: &json!({"concurrency": 2}),
            instance_ids: &ids,
        },
    )
    .await
    .expect("run");
    tx.commit().await.expect("commit");

    let config = SandboxConfig {
        namespace: "swe-bench".to_owned(),
        api_url: address.clone(),
        token: "test".to_owned(),
        ca_pem: None,
        node_selector: None,
        toleration: None,
        pull_secret: DEFAULT_PULL_SECRET.to_owned(),
        timeout: Duration::from_secs(5),
    };
    let sandbox = Sandbox::new(config).expect("sandbox client");
    let payload = json!({ "run_id": run.id });

    benchmark_worker::poll_with(&db.runtime, tenant, &payload, &sandbox, &objects)
        .await
        .expect("tick one: start");
    assert_eq!(
        stub.jobs.lock().expect("jobs").len(),
        2,
        "one deterministic Job per case"
    );

    benchmark_worker::poll_with(&db.runtime, tenant, &payload, &sandbox, &objects)
        .await
        .expect("tick two: poll and grade");

    // P1.2: each finished Job's log was read and stored before the Job (and, by background
    // propagation, its pod) was deleted. A delete first would lose the evidence the verdict is
    // graded from.
    let events = stub.events();
    let started = stub.jobs.lock().expect("jobs").clone();
    assert_eq!(started.len(), 2);
    for job in &started {
        let read_at = events
            .iter()
            .position(|event| event == &format!("pod:log:{job}-pod"))
            .unwrap_or_else(|| panic!("the log of {job:?} was never read: {events:?}"));
        let deleted_at = events
            .iter()
            .position(|event| event == &format!("job:delete:{job}"))
            .unwrap_or_else(|| panic!("the finished Job {job:?} was never deleted: {events:?}"));
        assert!(
            read_at < deleted_at,
            "the log of {job:?} must be read before its pod is deleted"
        );
        let bin_created_at = events
            .iter()
            .position(|event| event == &format!("configmap:create:{job}-bin"))
            .unwrap_or_else(|| {
                panic!("the wrapper ConfigMap of {job:?} was never created: {events:?}")
            });
        let job_created_at = events
            .iter()
            .position(|event| event == &format!("job:create:{job}"))
            .expect("the Job create was recorded");
        assert!(
            bin_created_at < job_created_at,
            "the wrapper ConfigMap of {job:?} must exist before its Job starts"
        );
        assert!(
            events.contains(&format!("configmap:delete:{job}")),
            "the ConfigMap of {job:?} must be deleted too: {events:?}"
        );
        assert!(
            events.contains(&format!("configmap:delete:{job}-bin")),
            "the wrapper ConfigMap of {job:?} must be deleted too: {events:?}"
        );
    }
    assert_eq!(
        events
            .iter()
            .filter(|event| event.starts_with("job:delete:"))
            .count(),
        2,
        "one delete per finished Job, no more"
    );

    let mut tx = store::begin_scoped(&db.runtime, tenant)
        .await
        .expect("scoped");
    let finished = store::benchmark::get_run_tx(&mut tx, tenant, run.id)
        .await
        .expect("run");
    assert_eq!(finished.status, "succeeded");
    assert_eq!(
        (finished.n, finished.n_graded, finished.n_resolved),
        (2, 2, 0)
    );
    assert_eq!(
        finished.control_ok,
        Some(false),
        "a gold control that missed is recorded false, never hidden"
    );
    let cases = store::benchmark::list_cases_tx(&mut tx, tenant, run.id, None, None, 10)
        .await
        .expect("cases");
    assert_eq!(cases.len(), 2);
    assert!(
        cases
            .iter()
            .all(|case| case.verdict == "unresolved" && case.log_document_id.is_some()),
        "every case carries the grader's verdict and its stored log"
    );
    tx.rollback().await.ok();
}

// ── #1735 P4: the producer's case session against the same stub API ────────────────────────

/// The instance the session tests seed: a real test patch (so the producer derives the path it
/// resets before the workspace diff) and the P1.2 eval-script markers.
fn session_instance(id: &str) -> SeedInstance {
    SeedInstance {
        instance_id: id.to_owned(),
        repo: "django/django".to_owned(),
        base_commit: "0".repeat(40),
        image: pinned_image(id),
        problem_statement: "fix it".to_owned(),
        oracle_files: vec!["django/core.py".to_owned()],
        gold_patch: "GOLD-ANSWER".to_owned(),
        test_patch: concat!(
            "diff --git a/tests/test_core.py b/tests/test_core.py\n",
            "--- a/tests/test_core.py\n",
            "+++ b/tests/test_core.py\n",
            "@@ -1 +1 @@\n",
            "-old\n",
            "+new\n",
        )
        .to_owned(),
        fail_to_pass: vec!["tests/test_core.py::test_fix".to_owned()],
        pass_to_pass: vec!["tests/test_core.py::test_keep".to_owned()],
        eval_script: "#!/bin/bash\n: '>>>>> Start Test Output'\npython -m pytest tests/test_core.py\n: '>>>>> End Test Output'\n"
            .to_owned(),
        parser: "parse_log_django".to_owned(),
    }
}

fn session_seed(instances: Vec<SeedInstance>) -> SeedDocument {
    SeedDocument {
        schema: 1,
        slug: format!("session-{}", Uuid::now_v7()),
        dataset: "SWE-bench/SWE-bench_Verified".to_owned(),
        dataset_revision: "rev".to_owned(),
        swebench_version: "5.0.2".to_owned(),
        parser_version: "swebench-5.0.2".to_owned(),
        image_lock_sha256: "lock".to_owned(),
        seed_sha256: format!("seed-{}", Uuid::now_v7()),
        instances,
    }
}

/// One tenant with one active member (the actor an agent run resolves).
async fn session_tenant(db: &common::TestDb, slug: &str) -> TenantId {
    let tenant_id: Uuid =
        sqlx::query_scalar("INSERT INTO tenant (slug, name) VALUES ($1, $1) RETURNING id")
            .bind(slug)
            .fetch_one(&db.super_pool)
            .await
            .expect("tenant");
    let actor: Uuid = sqlx::query_scalar(
        "INSERT INTO app_user (display_name) VALUES ('session actor') RETURNING id",
    )
    .fetch_one(&db.super_pool)
    .await
    .expect("actor");
    sqlx::query("INSERT INTO membership (tenant_id, user_id, role) VALUES ($1, $2, 'admin')")
        .bind(tenant_id)
        .bind(actor)
        .execute(&db.super_pool)
        .await
        .expect("the tenant's actor");
    TenantId::from_uuid(tenant_id).expect("non-nil tenant")
}

/// Seed one run over `instances` and return its id and the case ids by instance id.
async fn session_run(
    db: &common::TestDb,
    tenant: TenantId,
    arm: &str,
    agent: Option<Uuid>,
    options: &serde_json::Value,
    instances: &[&str],
) -> (Uuid, Vec<(String, Uuid)>) {
    let mut tx = store::begin_scoped(&db.runtime, tenant)
        .await
        .expect("scoped");
    let (suite, _) = store::benchmark::seed_suite_tx(
        &mut tx,
        tenant,
        &session_seed(instances.iter().map(|id| session_instance(id)).collect()),
    )
    .await
    .expect("suite");
    let ids: Vec<String> = instances.iter().map(|id| (*id).to_owned()).collect();
    let run = store::benchmark::create_run_tx(
        &mut tx,
        tenant,
        &NewRun {
            suite_id: suite.id,
            arm,
            subject_kind: if agent.is_some() {
                "capability_agent"
            } else {
                "suite"
            },
            capability_agent_id: agent,
            process_id: None,
            subject_version: agent.map(|_| 1),
            label: "session-proof",
            options,
            instance_ids: &ids,
        },
    )
    .await
    .expect("run");
    let rows: Vec<(String, Uuid)> = sqlx::query_as(
        "SELECT instance_id, id FROM benchmark_case
          WHERE tenant_id = $1 AND benchmark_run_id = $2 ORDER BY instance_id",
    )
    .bind(tenant.as_uuid())
    .bind(run.id)
    .fetch_all(&mut *tx)
    .await
    .expect("cases");
    tx.commit().await.expect("commit");
    (run.id, rows)
}

/// @verify=EXECTOOLS-P4.2 — the producer creates the P2 session Job, waits for the ready marker,
/// extracts the workspace diff with the test-patch paths reset, and deletes the session.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_producer_runs_the_case_session_and_the_workspace_diff_excludes_the_test_patch() {
    let _serial = SESSION_SERIAL.lock().await;
    let stub = Stub::default();
    let api = serve(stub_app(stub.clone())).await;
    let inference_url = serve(Router::new().route("/api/chat/completions", post(inference))).await;
    // SAFETY: the session tests serialise on `SESSION_SERIAL`; the values are set before any
    // session or inference client is built in this test binary. The two namespaces mirror the
    // deployed worker's env: the runner's own Jobs go to `conveyor-jobs`, and the case session
    // binds to `SANDBOX_NAMESPACE` (#1748).
    unsafe {
        std::env::set_var("RUNNER_NAMESPACE", "conveyor-jobs");
        std::env::set_var("SANDBOX_NAMESPACE", "swe-bench");
        std::env::set_var("RUNNER_API_URL", &api);
        std::env::set_var("RUNNER_TOKEN", "test-token");
        std::env::set_var("CONVEYOR_S3_BACKEND", "memory");
    }

    let db = common::TestDb::fresh().await;
    let tenant = session_tenant(&db, "bench-session").await;
    common::register_service_endpoint(&db, tenant.as_uuid(), "llm_medium", &inference_url).await;
    let mut tx = store::begin_scoped(&db.runtime, tenant)
        .await
        .expect("scoped");
    let capability: Uuid = sqlx::query_scalar(
        "INSERT INTO capability (tenant_id, code, label, status)
         VALUES ($1, 'bench', 'Bench', 'active') RETURNING id",
    )
    .bind(tenant.as_uuid())
    .fetch_one(&mut *tx)
    .await
    .expect("capability");
    let agent: Uuid = sqlx::query_scalar(
        "INSERT INTO capability_agent
             (tenant_id, capability_id, key, role, status, model_ref, max_iterations,
              timeout_secs, allowed_actions)
         VALUES ($1, $2, 'session-agent', 'tool_agent', 'active', 'test-model', 8, 300, $3)
         RETURNING id",
    )
    .bind(tenant.as_uuid())
    .bind(capability)
    .bind(
        [
            "benchmark_sandbox.read_file",
            "benchmark_sandbox.edit_file",
            "benchmark_sandbox.run_tests",
        ]
        .map(str::to_owned)
        .to_vec(),
    )
    .fetch_one(&mut *tx)
    .await
    .expect("agent");
    tx.commit().await.expect("commit");
    let options = json!({
        "agent_snapshot": {
            "model_ref": "test-model",
            "prompt_ref": null,
            "allowed_actions": [
                "benchmark_sandbox.read_file",
                "benchmark_sandbox.edit_file",
                "benchmark_sandbox.run_tests"
            ],
            "max_iterations": 8,
            "timeout_secs": 300,
            "version": 1,
        },
        // The spend gate refuses a benchmark run that records no ceiling.
        "limits": {"cost_budget_usd": 5.0}
    });
    let (run_id, cases) = session_run(
        &db,
        tenant,
        "conveyor",
        Some(agent),
        &options,
        &["repo__i-0"],
    )
    .await;
    let payload = json!({"run_id": run_id.to_string(), "instance_id": "repo__i-0"});

    produce(&db.runtime, tenant, "conveyor", &payload)
        .await
        .expect("produce");

    // The session Job is the P2 manifest: deterministic name (with the attempt), no service
    // account token, the `session` container, the grader's caps and a bounded lifetime.
    let manifests = stub.manifests.lock().expect("manifests").clone();
    let job = manifests
        .iter()
        .find(|manifest| {
            manifest["kind"] == json!("Job")
                && manifest["metadata"]["name"]
                    .as_str()
                    .is_some_and(|name| name.starts_with("swbs-"))
        })
        .unwrap_or_else(|| panic!("no session Job was created: {manifests:#?}"));
    let name = job["metadata"]["name"].as_str().expect("job name");
    assert!(
        name.ends_with("-a1"),
        "the session name carries the attempt: {name}"
    );
    assert_eq!(
        job["metadata"]["labels"]["app.kubernetes.io/name"],
        json!("conveyor-bench-session"),
        "the session label is distinct from the grader's"
    );
    assert_eq!(job["spec"]["activeDeadlineSeconds"], json!(2400));
    let pod = &job["spec"]["template"]["spec"];
    assert_eq!(pod["automountServiceAccountToken"], json!(false));
    assert!(
        pod.get("serviceAccountName").is_none(),
        "the session pod names no service account: {pod}"
    );
    assert_eq!(pod["containers"][0]["name"], json!("session"));
    assert_eq!(
        pod["containers"][0]["image"],
        json!(pinned_image("repo__i-0"))
    );
    let configmap_name = format!("{name}-cfg");
    let configmap = manifests
        .iter()
        .find(|manifest| manifest["metadata"]["name"] == json!(configmap_name))
        .unwrap_or_else(|| panic!("no session ConfigMap was created: {manifests:#?}"));
    assert!(
        configmap["data"]["test.patch"]
            .as_str()
            .is_some_and(|patch| patch.contains("tests/test_core.py")),
        "the session ConfigMap carries the case's test patch"
    );

    // The extraction resets the test-patch path to HEAD before diffing: the test file can never
    // appear in the extracted diff.
    let execs = stub.execs.lock().expect("execs").clone();
    assert_eq!(
        execs,
        vec![
            "git checkout HEAD -- tests/test_core.py".to_owned(),
            "git add -N -A".to_owned(),
            "git diff HEAD".to_owned(),
        ],
        "the test-patch path is reset before the workspace diff"
    );

    let (status, patch, session_ref): (String, Option<String>, Option<String>) = sqlx::query_as(
        "SELECT produce_status, patch, session_ref FROM benchmark_case
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(cases[0].1)
    .fetch_one(&db.super_pool)
    .await
    .expect("case row");
    assert_eq!(status, "ok");
    assert_eq!(
        patch.as_deref(),
        Some(SESSION_DIFF),
        "the workspace diff is the patch"
    );
    assert!(
        session_ref.is_none(),
        "the session binding is cleared after the produce: {session_ref:?}"
    );
    let events = stub.events();
    assert!(
        events.contains(&format!("job:delete:{name}")),
        "the session Job is deleted on the success path: {events:?}"
    );
}

/// @verify=EXECTOOLS-P4.2 — a case whose producer holds a session occupies one in-flight slot.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_producing_case_counts_as_an_in_flight_slot() {
    let stub = Stub::default();
    let api = serve(stub_app(stub.clone())).await;
    // SAFETY: set before the object store is built; no other test reads this value concurrently.
    unsafe {
        std::env::set_var("CONVEYOR_S3_BACKEND", "memory");
    }
    let objects =
        conveyor_actions::integrations::objects::Objects::from_env().expect("memory object store");
    let db = common::TestDb::fresh().await;
    let tenant = session_tenant(&db, "bench-slot").await;
    let (run_id, cases) = session_run(
        &db,
        tenant,
        "gold",
        None,
        &json!({"concurrency": 1}),
        &["django__django-1", "django__django-2"],
    )
    .await;
    // The first case is being produced in its session; it is the run's only in-flight slot.
    sqlx::query("UPDATE benchmark_case SET session_ref = 'swbs-slot-a1' WHERE id = $1")
        .bind(cases[0].1)
        .execute(&db.super_pool)
        .await
        .expect("bind the session");

    let mut tx = store::begin_scoped(&db.runtime, tenant)
        .await
        .expect("scoped");
    let running = store::benchmark::running_cases_tx(&mut tx, tenant, run_id)
        .await
        .expect("running cases");
    tx.commit().await.expect("commit");
    assert_eq!(running.len(), 1, "one in-flight case: {running:?}");
    assert_eq!(running[0].session_ref.as_deref(), Some("swbs-slot-a1"));
    assert!(running[0].sandbox_ref.is_none());

    let sandbox = Sandbox::new(SandboxConfig {
        namespace: "swe-bench".to_owned(),
        api_url: api,
        token: "test".to_owned(),
        ca_pem: None,
        node_selector: None,
        toleration: None,
        pull_secret: DEFAULT_PULL_SECRET.to_owned(),
        timeout: Duration::from_secs(5),
    })
    .expect("sandbox");
    let payload = json!({ "run_id": run_id });
    benchmark_worker::poll_with(&db.runtime, tenant, &payload, &sandbox, &objects)
        .await
        .expect("tick with the slot held");
    assert!(
        stub.jobs.lock().expect("jobs").is_empty(),
        "a producing case holds the run's only slot: no grading Job may start"
    );

    // The producer finished and cleared its binding: the freed slot starts exactly one Job.
    sqlx::query("UPDATE benchmark_case SET session_ref = NULL WHERE id = $1")
        .bind(cases[0].1)
        .execute(&db.super_pool)
        .await
        .expect("clear the session");
    benchmark_worker::poll_with(&db.runtime, tenant, &payload, &sandbox, &objects)
        .await
        .expect("tick with the slot freed");
    assert_eq!(
        stub.jobs.lock().expect("jobs").len(),
        1,
        "the freed slot starts one grading Job, never more than the concurrency"
    );
}

/// @verify=EXECTOOLS-P4.2 — cancel and reap delete the run's session Jobs by label and clear the
/// case bindings.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn cancel_and_reap_delete_the_session_and_clear_the_ref() {
    let _serial = SESSION_SERIAL.lock().await;
    let stub = Stub::default();
    let api = serve(stub_app(stub.clone())).await;
    // SAFETY: serialised with the other session test; set before any client is built. Both
    // namespaces mirror the deployed worker's env (#1748).
    unsafe {
        std::env::set_var("RUNNER_NAMESPACE", "conveyor-jobs");
        std::env::set_var("SANDBOX_NAMESPACE", "swe-bench");
        std::env::set_var("RUNNER_API_URL", &api);
        std::env::set_var("RUNNER_TOKEN", "test-token");
        std::env::set_var("CONVEYOR_S3_BACKEND", "memory");
    }
    let objects =
        conveyor_actions::integrations::objects::Objects::from_env().expect("memory object store");
    let db = common::TestDb::fresh().await;
    let tenant = session_tenant(&db, "bench-cancel").await;

    // ── cancel: the run's session is deleted by its label and the binding is cleared ─────
    let (cancel_run, cancel_cases) =
        session_run(&db, tenant, "gold", None, &json!({}), &["django__django-1"]).await;
    let cancel_session = format!("swbs-{}-case-a1", &cancel_run.simple().to_string()[..12]);
    sqlx::query("UPDATE benchmark_case SET session_ref = $3 WHERE id = $1 AND tenant_id = $2")
        .bind(cancel_cases[0].1)
        .bind(tenant.as_uuid())
        .bind(&cancel_session)
        .execute(&db.super_pool)
        .await
        .expect("bind the cancel session");
    sqlx::query(
        "UPDATE benchmark_run SET cancel_requested_at = now() WHERE tenant_id = $1 AND id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(cancel_run)
    .execute(&db.super_pool)
    .await
    .expect("request the cancel");
    let sandbox = Sandbox::new(SandboxConfig {
        namespace: "swe-bench".to_owned(),
        api_url: api.clone(),
        token: "test".to_owned(),
        ca_pem: None,
        node_selector: None,
        toleration: None,
        pull_secret: DEFAULT_PULL_SECRET.to_owned(),
        timeout: Duration::from_secs(5),
    })
    .expect("sandbox");
    benchmark_worker::poll_with(
        &db.runtime,
        tenant,
        &json!({ "run_id": cancel_run }),
        &sandbox,
        &objects,
    )
    .await
    .expect("cancel tick");
    let (status, session_ref): (String, Option<String>) = sqlx::query_as(
        "SELECT r.status, c.session_ref FROM benchmark_run r
           JOIN benchmark_case c ON c.tenant_id = r.tenant_id AND c.benchmark_run_id = r.id
          WHERE r.tenant_id = $1 AND r.id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(cancel_run)
    .fetch_one(&db.super_pool)
    .await
    .expect("cancel state");
    assert_eq!(status, "cancelled");
    assert!(
        session_ref.is_none(),
        "cancel clears the session binding: {session_ref:?}"
    );
    let events = stub.events();
    assert!(
        events.contains(&format!("job:delete:{cancel_session}")),
        "cancel deletes the session Job by the run label: {events:?}"
    );

    // ── reap: a dead driver's run is failed and its session deleted ─────────────────────
    let (reap_run, reap_cases) =
        session_run(&db, tenant, "gold", None, &json!({}), &["django__django-2"]).await;
    let reap_session = format!("swbs-{}-case-a1", &reap_run.simple().to_string()[..12]);
    sqlx::query("UPDATE benchmark_case SET session_ref = $3 WHERE id = $1 AND tenant_id = $2")
        .bind(reap_cases[0].1)
        .bind(tenant.as_uuid())
        .bind(&reap_session)
        .execute(&db.super_pool)
        .await
        .expect("bind the reap session");
    sqlx::query(
        "UPDATE benchmark_run
            SET status = 'running', last_polled_at = now() - interval '10 minutes'
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(reap_run)
    .execute(&db.super_pool)
    .await
    .expect("stale the run");
    benchmark_worker::reap(&db.runtime, tenant)
        .await
        .expect("reap");
    let (status, error, session_ref): (String, Option<String>, Option<String>) = sqlx::query_as(
        "SELECT r.status, r.error, c.session_ref FROM benchmark_run r
           JOIN benchmark_case c ON c.tenant_id = r.tenant_id AND c.benchmark_run_id = r.id
          WHERE r.tenant_id = $1 AND r.id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(reap_run)
    .fetch_one(&db.super_pool)
    .await
    .expect("reap state");
    assert_eq!(status, "failed");
    assert_eq!(error.as_deref(), Some("driver_stalled"));
    assert!(
        session_ref.is_none(),
        "the reaper clears the stale session binding: {session_ref:?}"
    );
    let events = stub.events();
    assert!(
        events.contains(&format!("job:delete:{reap_session}")),
        "the reaper deletes the stale session Job: {events:?}"
    );
}
