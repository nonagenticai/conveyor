//! The per-case session's two contracts (#1735 P2):
//!
//! - `@verify=EXECTOOLS-P2.1` — the session Job is isolated (digest-pinned image, no
//!   service-account token, the grader's caps) and its deterministic `swbs-` name is distinct
//!   from the grader's `swb-` name;
//! - `@verify=EXECTOOLS-P2.2` — exec returns stdout, stderr and the exit status, truncates output
//!   over the cap with a marker, and reports a timeout as data, not an error.
//!
//! The manifest tests need no cluster: the manifest is a pure function of the arguments. The exec
//! tests stand a fake Kubernetes API on a loopback port (`ws://`), so the protocol, the query and
//! the channels are exercised without TLS or a real kubelet.

// The tungstenite handshake callback's `Result` carries a large `ErrorResponse` type that the
// trait, not this code, chooses; tungstenite itself allows the lint for the same reason.
#![allow(clippy::result_large_err)]

use std::sync::{Arc, Mutex};
use std::time::Duration;

use futures_util::{SinkExt, StreamExt};
use serde_json::json;
use tokio_tungstenite::accept_hdr_async;
use tokio_tungstenite::tungstenite::handshake::server::{
    Request as ServerRequest, Response as ServerResponse,
};
use tokio_tungstenite::tungstenite::http::HeaderValue;
use tokio_tungstenite::tungstenite::protocol::Message as WsMessage;
use uuid::Uuid;

use conveyor_runner::session::GIT_APPLY_CMDS;
use conveyor_runner::{
    ClusterConfig, NodeSelector, SESSION_CONTAINER, Session, SessionError, Toleration,
};

fn run_id() -> Uuid {
    Uuid::from_u128(0x019a_0a3f_0000_7000_8000_0000_0000_0001)
}

fn image() -> String {
    format!(
        "ghcr.io/nonagenticai/swebench-astropy@sha256:{}",
        "ab".repeat(32)
    )
}

fn session() -> Session {
    Session::new(ClusterConfig::from_parts(
        "bench-sandbox",
        "https://10.43.0.1:443",
        "token-1",
    ))
    .expect("a session client")
}

fn session_at(api_url: String) -> Session {
    Session::new(ClusterConfig::from_parts(
        "bench-sandbox",
        api_url,
        "token-1",
    ))
    .expect("a session client")
}

fn pod(manifests: &conveyor_runner::SessionManifests) -> &serde_json::Value {
    &manifests.job["spec"]["template"]["spec"]
}

/// @verify=EXECTOOLS-P2.1
/// A mutable tag is refused before anything is created; the isolation contract requires a digest.
#[test]
fn an_unpinned_image_is_refused() {
    let err = session()
        .manifests(run_id(), "django__django-11099", 1, "ubuntu:24.04", "patch")
        .expect_err("an unpinned image must be refused");
    assert!(matches!(err, SessionError::Manifest { .. }), "{err}");
    assert!(err.to_string().contains("not pinned"), "{err}");
}

/// @verify=EXECTOOLS-P2.1
/// The pod can never acquire a cluster credential and its caps are the grader's exact caps.
#[test]
fn the_pod_has_no_service_account_and_the_grader_caps() {
    let manifests = session()
        .manifests(run_id(), "django__django-11099", 1, &image(), "patch")
        .expect("manifests");
    let pod = pod(&manifests);
    assert_eq!(pod["automountServiceAccountToken"], json!(false));
    assert!(
        pod.get("serviceAccountName").is_none(),
        "a session pod must never name a service account: {pod}"
    );
    assert_eq!(pod["enableServiceLinks"], json!(false));
    assert_eq!(
        pod["imagePullSecrets"],
        json!([{ "name": "registry-pull-secret" }])
    );

    let container = &pod["containers"][0];
    assert_eq!(container["name"], json!(SESSION_CONTAINER));
    assert_eq!(container["image"], json!(image()));
    assert_eq!(
        container["resources"]["requests"],
        json!({ "cpu": "1", "memory": "2Gi", "ephemeral-storage": "2Gi" })
    );
    assert_eq!(
        container["resources"]["limits"],
        json!({ "cpu": "2", "memory": "6Gi", "ephemeral-storage": "10Gi" })
    );
    assert_eq!(
        container["securityContext"]["allowPrivilegeEscalation"],
        json!(false)
    );
}

/// @verify=EXECTOOLS-P2.1
/// A configured placement pin lands on the pod, exactly as the grader dispatch spells it.
#[test]
fn the_configured_placement_pin_lands_on_the_pod() {
    let pinned = session().with_schedule(
        Some(NodeSelector {
            key: "kubernetes.io/hostname".to_owned(),
            value: "node-a".to_owned(),
        }),
        Some(Toleration {
            key: "ci-runner".to_owned(),
            value: "true".to_owned(),
            effect: "NoSchedule".to_owned(),
        }),
    );
    let manifests = pinned
        .manifests(run_id(), "django__django-11099", 1, &image(), "patch")
        .expect("manifests");
    let pod = pod(&manifests);
    assert_eq!(
        pod["nodeSelector"],
        json!({ "kubernetes.io/hostname": "node-a" })
    );
    assert_eq!(
        pod["tolerations"],
        json!([{
            "key": "ci-runner",
            "operator": "Equal",
            "value": "true",
            "effect": "NoSchedule",
        }])
    );
}

/// @verify=EXECTOOLS-P2.1
/// The name is deterministic (a second ensure reattaches) and can never collide with `swb-`.
#[test]
fn the_name_is_deterministic_and_distinct_from_the_grader() {
    let first = Session::job_name(run_id(), "django__django-11099", 1).expect("name");
    let second = Session::job_name(run_id(), "django__django-11099", 1).expect("name");
    assert_eq!(
        first, second,
        "the name must be a pure function of its inputs"
    );
    assert_eq!(first, "swbs-019a0a3f0000-django--django-11099-a1");
    assert!(first.starts_with("swbs-"), "{first}");
    assert!(
        !first.starts_with("swb-"),
        "the session name must be distinct from the grader's swb- name: {first}"
    );
    assert!(first.ends_with("-a1"), "{first}");
    // The attempt is part of the identity: another attempt is another Job.
    let other = Session::job_name(run_id(), "django__django-11099", 2).expect("name");
    assert_ne!(first, other);
}

/// @verify=EXECTOOLS-P2.1
/// The lifetime is bounded and the labels match the run label the reaper selects on.
#[test]
fn the_job_carries_the_deadline_ttl_and_labels() {
    let manifests = session()
        .manifests(run_id(), "django__django-11099", 1, &image(), "patch")
        .expect("manifests");
    let job = &manifests.job;
    assert_eq!(job["spec"]["activeDeadlineSeconds"], json!(2400));
    assert_eq!(job["spec"]["ttlSecondsAfterFinished"], json!(600));
    assert_eq!(job["spec"]["backoffLimit"], json!(0));
    assert_eq!(
        job["metadata"]["labels"],
        json!({
            "app.kubernetes.io/name": "conveyor-bench-session",
            "conveyor/run": run_id().to_string(),
            "conveyor/case": "django__django-11099",
        })
    );
    assert_eq!(
        job["spec"]["template"]["metadata"]["labels"],
        job["metadata"]["labels"]
    );
    assert_eq!(
        job["metadata"]["annotations"]["conveyor/instance-id"],
        json!("django__django-11099")
    );
}

/// @verify=EXECTOOLS-P2.1
/// The ConfigMap carries both inputs, the script applies the ladder, commits, then idles.
#[test]
fn the_configmap_carries_the_script_and_the_test_patch() {
    let test_patch = "diff --git a/tests/test_x.py b/tests/test_x.py\n";
    let manifests = session()
        .manifests(run_id(), "django__django-11099", 1, &image(), test_patch)
        .expect("manifests");
    assert_eq!(
        manifests.config_map["metadata"]["name"],
        json!(format!("{}-cfg", manifests.name))
    );
    assert_eq!(
        manifests.config_map["data"]["test.patch"],
        json!(test_patch)
    );

    let script = manifests.config_map["data"]["session.sh"]
        .as_str()
        .expect("session.sh is a string");
    assert!(script.contains("cd /testbed"), "{script}");
    for cmd in GIT_APPLY_CMDS {
        assert!(
            script.contains(cmd),
            "the script must carry the ladder step {cmd:?}: {script}"
        );
    }
    assert!(
        script.contains("git checkout -- . ; git clean -fd"),
        "the tree must be restored between attempts: {script}"
    );
    assert!(
        script.contains("CONVEYOR_SESSION_TEST_PATCH_FAIL"),
        "a failed apply must be loud: {script}"
    );
    assert!(
        script.contains("exit 1"),
        "a failed apply must exit nonzero: {script}"
    );
    assert!(
        script.contains(
            "git -c user.name=conveyor -c user.email=conveyor@local commit -m 'conveyor: the case test patch' --no-gpg-sign"
        ),
        "the applied test patch must be committed, so `git diff HEAD` excludes it: {script}"
    );
    assert!(script.contains("exec sleep infinity"), "{script}");
}

/// @verify=EXECTOOLS-P2.1
/// The inputs share Kubernetes' ~1 MiB object cap; an oversized case is refused before create.
#[test]
fn an_oversized_session_is_refused() {
    let huge = "x".repeat(1_000_001);
    let err = session()
        .manifests(run_id(), "django__django-11099", 1, &image(), &huge)
        .expect_err("an oversized session must be refused");
    match err {
        SessionError::ConfigMapTooLarge { size, limit } => {
            assert!(size > limit, "{size} <= {limit}");
            assert_eq!(limit, 1_000_000);
        }
        other => panic!("expected ConfigMapTooLarge, got {other}"),
    }
}

/// What the fake API server saw on the wire.
#[derive(Clone, Debug, Default)]
struct Observed {
    method: String,
    path: String,
    query: String,
    protocol: Option<String>,
    authorization: Option<String>,
    stdin: Vec<u8>,
}

fn header(request: &ServerRequest, name: &str) -> Option<String> {
    request
        .headers()
        .get(name)
        .and_then(|value| value.to_str().ok())
        .map(str::to_owned)
}

fn frame(channel: u8, payload: &[u8]) -> Vec<u8> {
    let mut frame = Vec::with_capacity(payload.len() + 1);
    frame.push(channel);
    frame.extend_from_slice(payload);
    frame
}

fn status_frame(code: i32) -> Vec<u8> {
    let status = if code == 0 {
        json!({ "metadata": {}, "status": "Success" })
    } else {
        json!({
            "metadata": {},
            "status": "Failure",
            "reason": "NonZeroExitCode",
            "details": { "causes": [{ "reason": "ExitCode", "message": code.to_string() }] },
        })
    };
    let payload = serde_json::to_vec(&status).expect("status json");
    frame(3, &payload)
}

/// A fake exec endpoint: complete the handshake (echoing the v5 subprotocol), read the stdin
/// frame when the test feeds one, then send the scripted reply. Returns the port and the task's
/// observation.
async fn reply_server(
    stdout: Vec<u8>,
    stderr: Vec<u8>,
    status: Option<i32>,
    stdin_expected: bool,
) -> (u16, tokio::task::JoinHandle<Observed>) {
    let listener = tokio::net::TcpListener::bind(("127.0.0.1", 0))
        .await
        .expect("bind");
    let port = listener.local_addr().expect("local addr").port();
    let task = tokio::spawn(async move {
        let (stream, _peer) = listener.accept().await.expect("accept");
        let recorded = Arc::new(Mutex::new(Observed::default()));
        let recorder = recorded.clone();
        let mut socket = accept_hdr_async(
            stream,
            move |request: &ServerRequest, mut response: ServerResponse| {
                let mut observed = recorder.lock().expect("recorder");
                observed.method = request.method().as_str().to_owned();
                observed.path = request.uri().path().to_owned();
                observed.query = request.uri().query().unwrap_or_default().to_owned();
                observed.protocol = header(request, "Sec-WebSocket-Protocol");
                observed.authorization = header(request, "Authorization");
                drop(observed);
                response.headers_mut().insert(
                    "Sec-WebSocket-Protocol",
                    HeaderValue::from_static("v5.channel.k8s.io"),
                );
                Ok(response)
            },
        )
        .await
        .expect("handshake");

        let mut observed = recorded.lock().expect("recorder").clone();
        // The client sends its stdin frame (when it has any) and then waits for the reply; it
        // must never follow it with the v4 binary `255` marker, which aborts the real v5 server
        // (#1803). So when the test feeds stdin the fake takes the first channel-0 frame, then
        // drains for a brief, bounded idle window in which a re-added marker would arrive and
        // fail the test; with no stdin it drains the same window before replying.
        if stdin_expected {
            loop {
                match socket.next().await {
                    Some(Ok(WsMessage::Binary(bytes))) => {
                        let bytes: &[u8] = &bytes;
                        if bytes.first() == Some(&0) {
                            observed.stdin.extend_from_slice(&bytes[1..]);
                            break;
                        }
                    }
                    Some(Ok(_)) => {}
                    Some(Err(err)) => panic!("the fake server's read failed: {err}"),
                    None => break,
                }
            }
        }
        // Any frame in this window is unexpected; the only frame the client ever sends after its
        // stdin data is the forbidden marker, so seeing one here fails the test.
        while let Ok(Some(Ok(message))) =
            tokio::time::timeout(Duration::from_millis(250), socket.next()).await
        {
            if let WsMessage::Binary(bytes) = message {
                let bytes: &[u8] = &bytes;
                assert_ne!(
                    bytes.first(),
                    Some(&255u8),
                    "the client must not send the v4 end-of-stdin marker (#1803)"
                );
            }
        }
        socket
            .send(WsMessage::binary(frame(1, &stdout)))
            .await
            .expect("send stdout");
        socket
            .send(WsMessage::binary(frame(2, &stderr)))
            .await
            .expect("send stderr");
        if let Some(code) = status {
            socket
                .send(WsMessage::binary(status_frame(code)))
                .await
                .expect("send status");
        }
        observed
    });
    (port, task)
}

/// @verify=EXECTOOLS-P2.2
/// @verify=EXECSTDIN.1
/// The full round trip: the path, the query, the v5 subprotocol, the bearer token, stdin on
/// channel 0 with no end-of-stdin marker, then stdout/stderr/status frames become bounded output
/// and an exit.
#[tokio::test]
async fn exec_returns_bounded_output_and_the_exit_status() {
    let (port, task) =
        reply_server(b"hello\n".to_vec(), b"warning\n".to_vec(), Some(3), true).await;
    let argv = vec!["echo".to_owned(), "hello world".to_owned()];
    let out = tokio::time::timeout(
        Duration::from_secs(5),
        session_at(format!("http://127.0.0.1:{port}")).exec(
            "swbs-test-pod",
            SESSION_CONTAINER,
            &argv,
            Some(b"echo hi\n"),
            Duration::from_secs(2),
            4096,
        ),
    )
    .await
    .expect("the exec must not hang")
    .expect("exec");

    assert_eq!(out.stdout, "hello\n");
    assert_eq!(out.stderr, "warning\n");
    assert_eq!(out.exit_code, 3);
    assert!(!out.timed_out);

    let observed = task.await.expect("the fake server task");
    assert_eq!(
        observed.path,
        "/api/v1/namespaces/bench-sandbox/pods/swbs-test-pod/exec"
    );
    let params: Vec<&str> = observed.query.split('&').collect();
    for expected in [
        "container=session",
        "command=echo",
        "command=hello%20world",
        "stdin=true",
        "stdout=true",
        "stderr=true",
        "tty=false",
    ] {
        assert!(
            params.contains(&expected),
            "query {expected:?} in {:?}",
            observed.query
        );
    }
    assert_eq!(observed.protocol.as_deref(), Some("v5.channel.k8s.io"));
    assert_eq!(observed.authorization.as_deref(), Some("Bearer token-1"));
    assert_eq!(observed.stdin, b"echo hi\n".to_vec());
}

/// @verify=EXECVERB.1
/// The exec opening handshake is an RFC 6455 GET upgrade (the only method a strict client may
/// send), and Kubernetes maps the method to the authorizer's verb: GET is `get`, POST is
/// `create`. The sandbox Role grants `pods/exec` `get`, so the case session's upgrade authorizes
/// (#1803; the live GET handshake was a 403 while only `create` was granted).
#[tokio::test]
async fn the_exec_handshake_is_a_get_upgrade() {
    let (port, task) = reply_server(Vec::new(), Vec::new(), Some(0), false).await;
    let out = tokio::time::timeout(
        Duration::from_secs(5),
        session_at(format!("http://127.0.0.1:{port}")).exec(
            "swbs-test-pod",
            SESSION_CONTAINER,
            &["true".to_owned()],
            None,
            Duration::from_secs(2),
            4096,
        ),
    )
    .await
    .expect("the exec must not hang")
    .expect("exec");
    assert_eq!(out.exit_code, 0);

    let observed = task.await.expect("the fake server task");
    assert_eq!(
        observed.method, "GET",
        "the exec opening handshake must be the RFC 6455 GET upgrade the RBAC grants"
    );
    assert_eq!(observed.protocol.as_deref(), Some("v5.channel.k8s.io"));
    assert_eq!(observed.authorization.as_deref(), Some("Bearer token-1"));
    assert!(
        observed.path.ends_with("/exec"),
        "still the exec subresource: {}",
        observed.path
    );
}

/// @verify=EXECTOOLS-P2.2
/// Output over the cap is truncated at the cap with an explicit marker; a clean exit status is 0.
#[tokio::test]
async fn exec_truncates_output_over_the_cap() {
    let (port, task) = reply_server(vec![b'y'; 100], Vec::new(), Some(0), false).await;
    let argv = vec!["yes".to_owned()];
    let out = session_at(format!("http://127.0.0.1:{port}"))
        .exec(
            "swbs-test-pod",
            SESSION_CONTAINER,
            &argv,
            None,
            Duration::from_secs(2),
            32,
        )
        .await
        .expect("exec");
    task.await.expect("the fake server task");

    assert_eq!(out.exit_code, 0);
    assert!(!out.timed_out);
    assert!(out.stdout.starts_with(&"y".repeat(32)), "{:?}", out.stdout);
    assert!(
        out.stdout.contains("[output truncated at 32 bytes]"),
        "the truncation must be explicit: {:?}",
        out.stdout
    );
    assert!(out.stdout.len() > 32, "{:?}", out.stdout);
}

/// @verify=EXECTOOLS-P2.2
/// A timeout is data: the partial output and `timed_out`, not a transport error.
#[tokio::test]
async fn exec_times_out_with_the_partial_output() {
    let listener = tokio::net::TcpListener::bind(("127.0.0.1", 0))
        .await
        .expect("bind");
    let port = listener.local_addr().expect("local addr").port();
    let server = tokio::spawn(async move {
        let (stream, _peer) = listener.accept().await.expect("accept");
        let mut socket = accept_hdr_async(
            stream,
            |_request: &ServerRequest, mut response: ServerResponse| {
                response.headers_mut().insert(
                    "Sec-WebSocket-Protocol",
                    HeaderValue::from_static("v5.channel.k8s.io"),
                );
                Ok(response)
            },
        )
        .await
        .expect("handshake");
        socket
            .send(WsMessage::binary(frame(1, b"partial output\n")))
            .await
            .expect("send stdout");
        tokio::time::sleep(Duration::from_secs(30)).await;
    });

    let argv = vec!["long-running".to_owned()];
    let out = session_at(format!("http://127.0.0.1:{port}"))
        .exec(
            "swbs-test-pod",
            SESSION_CONTAINER,
            &argv,
            None,
            Duration::from_millis(300),
            4096,
        )
        .await
        .expect("a timeout is not an error");
    server.abort();

    assert!(out.timed_out, "{out:?}");
    assert_eq!(out.exit_code, -1);
    assert!(
        out.stdout.contains("partial output"),
        "the partial output must survive the timeout: {out:?}"
    );
}

/// @verify=SANDBOXNS.1
/// The live defect (#1748): the session inherited the runner's `conveyor-jobs` namespace, where
/// the worker has no `pods/exec` grant, so every sandbox tool call was a 403.
#[test]
fn the_session_binds_to_the_sandbox_namespace_not_the_runner_namespace() {
    let session = Session::from_lookup(
        |key| match key {
            "RUNNER_NAMESPACE" => Some("conveyor-jobs".to_owned()),
            "SANDBOX_NAMESPACE" => Some("swe-bench".to_owned()),
            "RUNNER_API_URL" => Some("https://10.43.0.1:443".to_owned()),
            _ => None,
        },
        |path| {
            if path.ends_with("/token") {
                Some(b"token-1".to_vec())
            } else {
                None
            }
        },
    )
    .expect("a sandbox-bound session");
    let manifests = session
        .manifests(run_id(), "django__django-11099", 1, &image(), "patch")
        .expect("manifests");
    assert_eq!(manifests.job["metadata"]["namespace"], json!("swe-bench"));
    assert_eq!(
        manifests.config_map["metadata"]["namespace"],
        json!("swe-bench")
    );
}

#[test]
fn a_missing_sandbox_namespace_is_a_typed_refusal() {
    let error = Session::from_lookup(
        |key| match key {
            "RUNNER_NAMESPACE" => Some("conveyor-jobs".to_owned()),
            "RUNNER_API_URL" => Some("https://10.43.0.1:443".to_owned()),
            _ => None,
        },
        |path| {
            if path.ends_with("/token") {
                Some(b"token-1".to_vec())
            } else {
                None
            }
        },
    )
    .expect_err("no sandbox namespace");
    assert!(matches!(error, SessionError::SandboxNamespace), "{error}");
}
