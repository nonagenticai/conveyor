//! The per-case benchmark session (#1735 P2): the Job the worker reads, edits and execs into.
//!
//! The producer starts one session Job per `(run, case, attempt)` in the benchmark sandbox
//! namespace, then execs commands there through the Kubernetes exec WebSocket protocol. The
//! isolation contract is `apps/server/src/sandbox.rs`'s, reused deliberately:
//!
//! - the case's instance image **by digest** — an unpinned (mutable-tag) image is refused;
//! - no service-account token, no `serviceAccountName`, no service links;
//! - the grader's CPU/memory/ephemeral requests and limits;
//! - `allowPrivilegeEscalation: false`, the configured node selector and toleration;
//! - a bounded Job lifetime (`activeDeadlineSeconds`) and TTL after finish.
//!
//! The name is `swbs-<12 hex of the run>-<case slug>-a<attempt>`: deterministic, so a repeated
//! `ensure` is a reattach (the API's `409 AlreadyExists`), and distinct from the grader's `swb-`
//! name, so neither can ever adopt the other's Job.
//!
//! **The test patch is committed, not left dirty.** `session.sh` applies the case's test patch
//! with swebench's own ladder and commits it, so the producer's later `git diff HEAD` (P4) carries
//! the agent's edits and excludes the test patch. The committed tree is the base the agent edits.
//!
//! **Exec is over the API server's TLS, verified against the cluster CA from
//! [`ClusterConfig::ca_pem`]** — never the public webpki roots: the in-cluster API presents a
//! private CA, and a public root store would both fail and mask a wrong address. The fake-server
//! tests speak plain `ws://` on loopback; production config is always `https://`.

use std::sync::{Arc, Mutex};
use std::time::Duration;

use futures_util::{SinkExt, StreamExt};
use serde_json::{Map, Value, json};
use tokio::io::{AsyncRead, AsyncWrite};
use tokio::net::TcpStream;
use tokio_rustls::TlsConnector;
use tokio_rustls::rustls::pki_types::{CertificateDer, ServerName};
use tokio_rustls::rustls::{ClientConfig, RootCertStore};
use tokio_tungstenite::client_async;
use tokio_tungstenite::tungstenite::protocol::Message;
use tokio_tungstenite::tungstenite::{ClientRequestBuilder, http::Uri};
use uuid::Uuid;

use crate::CONFIGMAP_LIMIT;
use crate::cluster::{Cluster, ClusterConfig, JobState, NodeSelector, RunnerError, Toleration};

/// The container name the exec attaches to. It is a constant, not a parameter of the Job.
pub const SESSION_CONTAINER: &str = "session";
/// The session's wall clock. The session holds an idle shell, so this bounds the case, not a test.
pub const SESSION_DEADLINE_S: u64 = 2400;
/// How long a finished session survives for log reading and reaping.
pub const SESSION_TTL_S: u64 = 600;
/// Printed (then exit 1) when the case test patch cannot be applied by any ladder step.
pub const SESSION_PATCH_FAIL: &str = "CONVEYOR_SESSION_TEST_PATCH_FAIL";
/// Printed once the test patch is committed and the workspace is the base the agent edits.
pub const SESSION_READY: &str = "CONVEYOR_SESSION_READY";
/// The Kubernetes exec WebSocket subprotocol this client speaks.
pub const EXEC_PROTOCOL: &str = "v5.channel.k8s.io";

/// swebench 5.0.2's `GIT_APPLY_CMDS`, identical to `apps/server/src/sandbox.rs`'s ladder.
pub const GIT_APPLY_CMDS: [&str; 4] = [
    "git apply --verbose",
    "git apply --verbose --3way",
    "git apply --verbose --reject",
    "patch --batch --forward --fuzz=5 -p1 -i",
];

/// The label selecting this crate's session Jobs; the `swb-` grader carries a different one.
const SESSION_LABEL: &str = "conveyor-bench-session";
/// The `conveyor/run` label, shared by every object a run creates.
const RUN_LABEL: &str = "conveyor/run";
/// The `conveyor/case` label.
const CASE_LABEL: &str = "conveyor/case";

/// The Kubernetes exec channels (protocol v5).
const CHANNEL_STDIN: u8 = 0;
const CHANNEL_STDOUT: u8 = 1;
const CHANNEL_STDERR: u8 = 2;
const CHANNEL_STATUS: u8 = 3;

/// Dialing the API server is an infrastructure step with its own budget; a command timeout is
/// the caller's argument and is reported through [`ExecOut::timed_out`] instead.
const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);

/// One API connection, plain TCP or TLS — whichever the API URL's scheme asks for.
trait SessionStream: AsyncRead + AsyncWrite + Unpin + Send {}
impl<T: AsyncRead + AsyncWrite + Unpin + Send> SessionStream for T {}
type BoxedStream = Box<dyn SessionStream>;

/// Why a session call did not succeed. Every field is read by the producer's error surface.
#[derive(Debug, thiserror::Error)]
pub enum SessionError {
    /// `RUNNER_NAMESPACE` (or the in-cluster API address) is unset.
    #[error("the session runner is not configured")]
    NotConfigured,
    /// `SANDBOX_NAMESPACE` is unset or empty: the case session has no sandbox namespace.
    ///
    /// The session is a benchmark sandbox object and must live where the worker's `pods/exec`
    /// grant, the sandbox quota and the pull secret are; the runner's own namespace is not it.
    #[error(
        "SANDBOX_NAMESPACE is unset or empty; the case session needs the benchmark sandbox namespace"
    )]
    SandboxNamespace,
    /// The service-account credential, the cluster CA, or the API host was unusable.
    #[error("session credential: {0}")]
    Credential(String),
    /// The API request did not reach the server (TCP, TLS, or WebSocket framing).
    #[error("session transport: {0}")]
    Transport(String),
    /// The API answered a non-success status.
    #[error("kubernetes API returned {status}: {body}")]
    Api { status: u16, body: String },
    /// The named object does not exist.
    #[error("{what} {name:?} does not exist")]
    NotFound { what: &'static str, name: String },
    /// The manifest cannot be built (unpinned image, invalid attempt, unusable selector).
    #[error("{detail}")]
    Manifest { detail: String },
    /// The session inputs are over the shared ConfigMap cap.
    #[error("session inputs are {size} bytes, over the {limit}-byte cap")]
    ConfigMapTooLarge { size: usize, limit: usize },
    /// The peer did not speak protocol v5, or the status channel was not a `metav1.Status`.
    #[error("exec protocol: {0}")]
    Protocol(String),
    /// The connection could not be opened within [`CONNECT_TIMEOUT`].
    #[error("exec timeout: {0}")]
    Timeout(String),
    /// The session never became ready: the test-patch ladder failed, the Job failed, or the
    /// bounded wait expired. The reason is one of those three, never an empty string.
    #[error("the session {name:?} is not ready: {reason}")]
    NotReady { name: String, reason: String },
}

impl From<RunnerError> for SessionError {
    fn from(err: RunnerError) -> Self {
        match err {
            RunnerError::NotConfigured => Self::NotConfigured,
            RunnerError::Credential(detail) => Self::Credential(detail),
            RunnerError::Transport(detail) => Self::Transport(detail),
            RunnerError::Api { status, body } => Self::Api { status, body },
            RunnerError::NotFound { what, name } => Self::NotFound { what, name },
            RunnerError::Manifest { detail } => Self::Manifest { detail },
            RunnerError::ConfigMapTooLarge { size, limit } => {
                Self::ConfigMapTooLarge { size, limit }
            }
        }
    }
}

/// The outcome of one `exec`. `stderr` and `stdout` are truncated independently, each with an
/// explicit marker; a timeout returns the partial output and `timed_out = true`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExecOut {
    pub stdout: String,
    pub stderr: String,
    pub exit_code: i32,
    pub timed_out: bool,
}

/// The two objects one session creates.
#[derive(Clone, Debug)]
pub struct SessionManifests {
    /// The deterministic Job name; the ConfigMap is [`Session::configmap_name`] of it.
    pub name: String,
    pub config_map: Value,
    pub job: Value,
}

/// A configured client for per-case session Jobs.
#[derive(Clone, Debug)]
pub struct Session {
    config: ClusterConfig,
    cluster: Cluster,
    node_selector: Option<NodeSelector>,
    toleration: Option<Toleration>,
}

impl Session {
    /// Build a client from the runner's cluster configuration (the same SA token, CA and API URL
    /// the [`Cluster`] client uses), with no placement pin.
    pub fn new(config: ClusterConfig) -> Result<Self, SessionError> {
        let cluster = Cluster::new(config.clone())?;
        Ok(Self {
            config,
            cluster,
            node_selector: None,
            toleration: None,
        })
    }

    /// Build from the process environment.
    ///
    /// The session is a benchmark sandbox object: its Job, ConfigMap, pod lookup and exec URL
    /// use `SANDBOX_NAMESPACE` — where the worker's `pods/exec` grant, the sandbox quota and the
    /// pull secret are — never the runner's own `RUNNER_NAMESPACE`. A missing or empty
    /// `SANDBOX_NAMESPACE` is a typed refusal, never a silent fallback.
    ///
    /// `SESSION_NODE_SELECTOR` / `SESSION_TOLERATION` name the session's placement explicitly;
    /// when unset they fall back to the grader's `SANDBOX_NODE_SELECTOR` / `SANDBOX_TOLERATION`,
    /// so a session lands beside the grader it belongs to by default.
    pub fn from_env() -> Result<Self, SessionError> {
        Self::from_lookup(
            |key| std::env::var(key).ok(),
            |path| std::fs::read(path).ok(),
        )
    }

    /// Build from a lookup pair, as [`ClusterConfig::from_lookup`] does, and bind the session to
    /// the benchmark sandbox namespace.
    ///
    /// The base client config still needs the runner's service account, API address and pull
    /// secret (`RUNNER_NAMESPACE` et al.); only the namespace is replaced by `SANDBOX_NAMESPACE`,
    /// because that is where the session's RBAC, quota and image pull secret live. The split is
    /// the live defect the first probe measured (#1748): inheriting `conveyor-jobs` put every
    /// exec outside the worker's `pods/exec` grant.
    pub fn from_lookup(
        get: impl Fn(&str) -> Option<String>,
        read: impl Fn(&str) -> Option<Vec<u8>>,
    ) -> Result<Self, SessionError> {
        let namespace = get("SANDBOX_NAMESPACE")
            .map(|value| value.trim().to_owned())
            .filter(|value| !value.is_empty())
            .ok_or(SessionError::SandboxNamespace)?;
        let mut config = ClusterConfig::from_lookup(&get, &read)?;
        config.namespace = namespace;
        let node_selector = get("SESSION_NODE_SELECTOR")
            .or_else(|| get("SANDBOX_NODE_SELECTOR"))
            .map(|value| value.trim().to_owned())
            .filter(|value| !value.is_empty())
            .map(|raw| parse_selector(&raw))
            .transpose()?;
        let toleration = get("SESSION_TOLERATION")
            .or_else(|| get("SANDBOX_TOLERATION"))
            .map(|value| value.trim().to_owned())
            .filter(|value| !value.is_empty())
            .map(|raw| parse_toleration(&raw))
            .transpose()?;
        Ok(Self::new(config)?.with_schedule(node_selector, toleration))
    }

    /// Pin the session's placement. The producer passes the same pin the grader dispatch uses.
    pub fn with_schedule(
        mut self,
        node_selector: Option<NodeSelector>,
        toleration: Option<Toleration>,
    ) -> Self {
        self.node_selector = node_selector;
        self.toleration = toleration;
        self
    }

    /// The deterministic Job name for `(run, case, attempt)`:
    /// `swbs-<12 hex of the run uuid>-<dns-1123 slug of the case>-a<attempt>`.
    ///
    /// The prefix is `swbs-`, never the grader's `swb-`: a session can never reattach to the
    /// grader's Job (or the grader to the session's), and the suffix is bounded to DNS-1123's 63
    /// characters. The slug is deterministic, so a second `ensure` targets the same objects.
    pub fn job_name(run_id: Uuid, instance_id: &str, attempt: i32) -> Result<String, SessionError> {
        if attempt < 0 {
            return Err(SessionError::Manifest {
                detail: format!("the session attempt {attempt} is negative"),
            });
        }
        let run_hex = run_id.simple().to_string();
        let prefix = format!("swbs-{}-", &run_hex[..12]);
        let suffix = format!("-a{attempt}");
        let mut slug: String = instance_id
            .to_lowercase()
            .chars()
            .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
            .collect();
        slug = slug.trim_matches('-').to_owned();
        let room = 63usize.saturating_sub(prefix.len() + suffix.len());
        if slug.len() > room {
            slug.truncate(room);
            slug = slug.trim_end_matches('-').to_owned();
        }
        if slug.is_empty() {
            slug = "case".to_owned();
        }
        Ok(format!("{prefix}{slug}{suffix}"))
    }

    /// The name of the Job's ConfigMap carrying `session.sh` and `test.patch`.
    ///
    /// A ConfigMap name may be up to 253 characters, so appending to the Job's 63-character name
    /// is safe; the Job itself stays under its own cap.
    pub fn configmap_name(job_name: &str) -> String {
        format!("{job_name}-cfg")
    }

    /// The session Job and its ConfigMap for one `(run, case, attempt)`.
    ///
    /// The image must be pinned by digest. The pod carries no service-account token, no
    /// `serviceAccountName` and no service links; its caps are the grader's; it runs the session
    /// script and `exec sleep infinity`, so the pod stays Running while the worker execs into it.
    pub fn manifests(
        &self,
        run_id: Uuid,
        instance_id: &str,
        attempt: i32,
        image: &str,
        test_patch: &str,
    ) -> Result<SessionManifests, SessionError> {
        if !digest_pinned(image) {
            return Err(SessionError::Manifest {
                detail: format!("image {image:?} is not pinned by @sha256:<64 hex>"),
            });
        }
        let name = Self::job_name(run_id, instance_id, attempt)?;
        let configmap_name = Self::configmap_name(&name);
        let script = session_script();
        let size = script.len() + test_patch.len();
        if size > CONFIGMAP_LIMIT {
            return Err(SessionError::ConfigMapTooLarge {
                size,
                limit: CONFIGMAP_LIMIT,
            });
        }
        let labels = json!({
            "app.kubernetes.io/name": SESSION_LABEL,
            (RUN_LABEL): run_id.to_string(),
            (CASE_LABEL): label_value(instance_id),
        });
        let mut pod_spec = json!({
            "restartPolicy": "Never",
            "automountServiceAccountToken": false,
            "enableServiceLinks": false,
            "imagePullSecrets": [{ "name": self.config.pull_secret }],
            "containers": [{
                "name": SESSION_CONTAINER,
                "image": image,
                "command": ["/bin/bash", "/bench/session.sh"],
                "workingDir": "/testbed",
                "resources": {
                    "requests": { "cpu": "1", "memory": "2Gi", "ephemeral-storage": "2Gi" },
                    "limits": { "cpu": "2", "memory": "6Gi", "ephemeral-storage": "10Gi" }
                },
                "securityContext": { "allowPrivilegeEscalation": false },
                "volumeMounts": [
                    { "name": "bench", "mountPath": "/bench", "readOnly": true }
                ]
            }],
            "volumes": [{
                "name": "bench",
                "configMap": { "name": configmap_name, "defaultMode": 0o555 }
            }]
        });
        if let Some(selector) = &self.node_selector {
            let mut node_selector = Map::new();
            node_selector.insert(selector.key.clone(), Value::String(selector.value.clone()));
            pod_spec["nodeSelector"] = Value::Object(node_selector);
        }
        if let Some(toleration) = &self.toleration {
            pod_spec["tolerations"] = json!([{
                "key": toleration.key,
                "operator": "Equal",
                "value": toleration.value,
                "effect": toleration.effect,
            }]);
        }

        let config_map = json!({
            "apiVersion": "v1",
            "kind": "ConfigMap",
            "metadata": {
                "name": configmap_name,
                "namespace": self.config.namespace,
                "labels": labels.clone(),
            },
            "data": { "session.sh": script, "test.patch": test_patch },
        });
        let job = json!({
            "apiVersion": "batch/v1",
            "kind": "Job",
            "metadata": {
                "name": name,
                "namespace": self.config.namespace,
                "labels": labels.clone(),
                "annotations": { "conveyor/instance-id": instance_id },
            },
            "spec": {
                "backoffLimit": 0,
                "activeDeadlineSeconds": SESSION_DEADLINE_S,
                "ttlSecondsAfterFinished": SESSION_TTL_S,
                "template": {
                    "metadata": { "labels": labels },
                    "spec": pod_spec,
                },
            },
        });
        Ok(SessionManifests {
            name,
            config_map,
            job,
        })
    }

    /// Create the ConfigMap and the Job, returning the Job name.
    ///
    /// A `409 AlreadyExists` on either object is a **reattach**: the names are deterministic, so
    /// a repeated `ensure` for the same `(run, case, attempt)` finds what it already started.
    pub async fn ensure(
        &self,
        run_id: Uuid,
        instance_id: &str,
        attempt: i32,
        image: &str,
        test_patch: &str,
    ) -> Result<String, SessionError> {
        let manifests = self.manifests(run_id, instance_id, attempt, image, test_patch)?;
        self.cluster
            .create_config_map(&manifests.config_map, &manifests.name)
            .await?;
        self.cluster
            .create_job(&manifests.job, &manifests.name)
            .await?;
        Ok(manifests.name)
    }

    /// Read one session Job's state.
    pub async fn state(&self, name: &str) -> Result<JobState, SessionError> {
        self.cluster.job_state(name).await.map_err(Into::into)
    }

    /// The name of the Job's **running** pod, found by the Job controller's `job-name` label.
    ///
    /// A pod that is still `Pending` cannot be exec'd into, so this returns
    /// [`SessionError::NotFound`] until one is `Running`.
    pub async fn pod_name(&self, job: &str) -> Result<String, SessionError> {
        let selector = format!("job-name={job}");
        let path = format!(
            "/api/v1/namespaces/{}/pods?labelSelector={selector}",
            self.config.namespace
        );
        let body = self.cluster.get(&path, "pod list", job).await?;
        body["items"]
            .as_array()
            .and_then(|items| items.iter().find(|pod| pod["status"]["phase"] == "Running"))
            .and_then(|pod| pod["metadata"]["name"].as_str())
            .map(str::to_owned)
            .ok_or_else(|| SessionError::NotFound {
                what: "running pod",
                name: job.to_owned(),
            })
    }

    /// The pod logs of a session Job.
    ///
    /// The session's readiness marker ([`SESSION_READY`]) and its loud failure marker
    /// ([`SESSION_PATCH_FAIL`]) are read from here; the Job runs `backoffLimit: 0` with exactly
    /// one pod, so the Job name is unambiguous.
    pub async fn logs(&self, job: &str) -> Result<String, SessionError> {
        self.cluster.pod_logs(job).await.map_err(Into::into)
    }

    /// Wait, bounded by `timeout`, until the session pod has applied the case's test patch and
    /// committed it.
    ///
    /// Readiness is **[`SESSION_READY`] in the pod log**, not the Job state: the pod runs
    /// `exec sleep infinity` after the marker, so it is Running before (while the sweep's
    /// apply ladder is still running) and after. Three failures are typed here, never a silent
    /// empty result: the ladder exhausted ([`SESSION_PATCH_FAIL`]), the Job itself failed, or the
    /// wait expired. A pod that has not started yet is a poll, not an error.
    pub async fn wait_ready(&self, job: &str, timeout: Duration) -> Result<(), SessionError> {
        let started = tokio::time::Instant::now();
        let mut last = String::from("the session pod has not started");
        loop {
            match self.state(job).await {
                Ok(JobState::Failed { reason }) => {
                    return Err(SessionError::NotReady {
                        name: job.to_owned(),
                        reason: format!("the session Job failed: {reason}"),
                    });
                }
                Ok(JobState::Succeeded) => {
                    return Err(SessionError::NotReady {
                        name: job.to_owned(),
                        reason: "the session Job ended before it became ready".to_owned(),
                    });
                }
                Ok(JobState::Running) => {}
                Err(SessionError::NotFound { .. }) => {}
                Err(error) => return Err(error),
            }
            match self.logs(job).await {
                Ok(log) => {
                    if log.contains(SESSION_PATCH_FAIL) {
                        return Err(SessionError::NotReady {
                            name: job.to_owned(),
                            reason: format!(
                                "the case test patch could not be applied ({SESSION_PATCH_FAIL})"
                            ),
                        });
                    }
                    if log.contains(SESSION_READY) {
                        return Ok(());
                    }
                    last = "the pod log does not carry the ready marker yet".to_owned();
                }
                // The pod exists only after the kubelet started it; a 400 from the API's log
                // endpoint (container not started) is the same "not yet" as no pod at all.
                Err(SessionError::NotFound { .. } | SessionError::Api { status: 400, .. }) => {}
                Err(error) => return Err(error),
            }
            if started.elapsed() >= timeout {
                return Err(SessionError::NotReady {
                    name: job.to_owned(),
                    reason: format!(
                        "the session did not become ready within {}s ({last})",
                        timeout.as_secs()
                    ),
                });
            }
            tokio::time::sleep(Duration::from_secs(2)).await;
        }
    }

    /// Delete the session Job (background propagation) and its ConfigMap. A `404` is fine: the
    /// Job's TTL cleanup may have run first.
    pub async fn delete(&self, name: &str) -> Result<(), SessionError> {
        let job = format!(
            "/apis/batch/v1/namespaces/{}/jobs/{name}?propagationPolicy=Background",
            self.config.namespace
        );
        self.delete_path(&job).await?;
        let config_map = format!(
            "/api/v1/namespaces/{}/configmaps/{}",
            self.config.namespace,
            Self::configmap_name(name)
        );
        self.delete_path(&config_map).await
    }

    /// Delete every session Job of a run, found by the `conveyor/run` label. Returns how many
    /// Jobs were listed (a `404` on an individual delete is not an error).
    pub async fn delete_for_run(&self, run_id: Uuid) -> Result<usize, SessionError> {
        let selector = percent_encode(&format!("{RUN_LABEL}={run_id}"));
        let path = format!(
            "/apis/batch/v1/namespaces/{}/jobs?labelSelector={selector}",
            self.config.namespace
        );
        let body = self
            .cluster
            .get(&path, "job list", &run_id.to_string())
            .await?;
        let names: Vec<String> = body["items"]
            .as_array()
            .map(|items| {
                items
                    .iter()
                    .filter_map(|item| item["metadata"]["name"].as_str().map(str::to_owned))
                    .collect()
            })
            .unwrap_or_default();
        let count = names.len();
        for name in names {
            self.delete(&name).await?;
        }
        Ok(count)
    }

    /// Exec `argv` in `container` of `pod` and return the bounded output and exit status.
    ///
    /// The Kubernetes exec protocol v5: stdin on channel 0, stdout on 1, stderr on 2, and a
    /// `metav1.Status` on 3 whose `details.causes` carries the exit code. A clean close is exit 0.
    /// `stdin` is written and the channel closed even when it is `None`, so the command sees EOF.
    /// Output is truncated per stream at `output_cap`; a `timeout` returns the partial output with
    /// [`ExecOut::timed_out`] rather than an error.
    pub async fn exec(
        &self,
        pod: &str,
        container: &str,
        argv: &[String],
        stdin: Option<&[u8]>,
        timeout: Duration,
        output_cap: usize,
    ) -> Result<ExecOut, SessionError> {
        let captured = Arc::new(Mutex::new(Captured {
            stdout: CappedOutput::new(output_cap),
            stderr: CappedOutput::new(output_cap),
            exit_code: None,
        }));
        let attempt = self.exec_stream(pod, container, argv, stdin, &captured);
        match tokio::time::timeout(timeout, attempt).await {
            Ok(result) => {
                result?;
                let captured = lock(&captured);
                Ok(ExecOut {
                    stdout: captured.stdout.finish(),
                    stderr: captured.stderr.finish(),
                    exit_code: captured.exit_code.unwrap_or(0),
                    timed_out: false,
                })
            }
            Err(_) => {
                let captured = lock(&captured);
                Ok(ExecOut {
                    stdout: captured.stdout.finish(),
                    stderr: captured.stderr.finish(),
                    exit_code: captured.exit_code.unwrap_or(-1),
                    timed_out: true,
                })
            }
        }
    }

    async fn exec_stream(
        &self,
        pod: &str,
        container: &str,
        argv: &[String],
        stdin: Option<&[u8]>,
        captured: &Mutex<Captured>,
    ) -> Result<(), SessionError> {
        let (tls, host, port) = parse_api_url(&self.config.api_url)?;
        let uri_string = self.exec_url(pod, container, argv, tls, &host, port);
        let uri: Uri = uri_string
            .parse()
            .map_err(|err| SessionError::Protocol(format!("exec URL {uri_string:?}: {err}")))?;
        let request = ClientRequestBuilder::new(uri)
            .with_header("Authorization", format!("Bearer {}", self.config.token))
            .with_sub_protocol(EXEC_PROTOCOL);
        let socket = tokio::time::timeout(CONNECT_TIMEOUT, self.open_socket(&host, port, tls))
            .await
            .map_err(|_| {
                SessionError::Timeout(format!(
                    "the exec connection to {host}:{port} did not open within {}s",
                    CONNECT_TIMEOUT.as_secs()
                ))
            })??;
        ws_roundtrip(request, socket, stdin, captured).await
    }

    fn exec_url(
        &self,
        pod: &str,
        container: &str,
        argv: &[String],
        tls: bool,
        host: &str,
        port: u16,
    ) -> String {
        let mut query = vec![format!("container={}", percent_encode(container))];
        query.extend(
            argv.iter()
                .map(|arg| format!("command={}", percent_encode(arg))),
        );
        query.push("stdin=true".to_owned());
        query.push("stdout=true".to_owned());
        query.push("stderr=true".to_owned());
        query.push("tty=false".to_owned());
        format!(
            "{}://{host}:{port}/api/v1/namespaces/{}/pods/{}/exec?{}",
            if tls { "wss" } else { "ws" },
            percent_encode(&self.config.namespace),
            percent_encode(pod),
            query.join("&"),
        )
    }

    async fn open_socket(
        &self,
        host: &str,
        port: u16,
        tls: bool,
    ) -> Result<BoxedStream, SessionError> {
        let tcp = TcpStream::connect((host, port))
            .await
            .map_err(|err| SessionError::Transport(format!("connect {host}:{port}: {err}")))?;
        if !tls {
            return Ok(Box::new(tcp));
        }
        let config = tls_config(self.config.ca_pem.as_deref())?;
        let name = ServerName::try_from(host.to_owned()).map_err(|err| {
            SessionError::Credential(format!("API host {host:?} is not a TLS server name: {err}"))
        })?;
        let stream = TlsConnector::from(config)
            .connect(name, tcp)
            .await
            .map_err(|err| SessionError::Transport(format!("TLS to {host}:{port}: {err}")))?;
        Ok(Box::new(stream))
    }

    /// A `404` is success here: the reaper may run after the Job's TTL cleanup.
    async fn delete_path(&self, path: &str) -> Result<(), SessionError> {
        match self.cluster.delete(path, "object", path).await {
            Ok(()) | Err(RunnerError::NotFound { .. }) => Ok(()),
            Err(err) => Err(err.into()),
        }
    }
}

/// The runner script: apply the case test patch with swebench's ladder, commit it, then idle.
///
/// A failed apply is loud: [`SESSION_PATCH_FAIL`] is printed and the script exits 1, so the Job
/// fails instead of handing the agent a workspace that is not the case. A successful apply is
/// committed (not left dirty), which is what makes the producer's later `git diff HEAD` exclude
/// the test patch. `exec sleep infinity` keeps the container Running for exec.
pub fn session_script() -> String {
    let cmds = GIT_APPLY_CMDS
        .iter()
        .map(|cmd| format!("\"{cmd}\""))
        .collect::<Vec<_>>()
        .join(" ");
    format!(
        r#"#!/bin/bash
set -uo pipefail
cd /testbed
cp /bench/test.patch /tmp/test.patch
applied=0
attempt=0
for cmd in {cmds}; do
  if [ "$attempt" -gt 0 ]; then git checkout -- . ; git clean -fd; fi
  attempt=$((attempt + 1))
  if $cmd /tmp/test.patch; then applied=1; break; fi
  echo "the session could not apply the case test patch: $cmd"
done
if [ "$applied" -eq 0 ] && git apply --check --reverse /tmp/test.patch; then applied=1; fi
if [ "$applied" -eq 0 ]; then
  echo "{patch_fail}"
  exit 1
fi
git add -A
if ! git diff --cached --quiet; then
  git -c user.name=conveyor -c user.email=conveyor@local commit -m 'conveyor: the case test patch' --no-gpg-sign
fi
echo "{ready}"
exec sleep infinity
"#,
        cmds = cmds,
        patch_fail = SESSION_PATCH_FAIL,
        ready = SESSION_READY,
    )
}

/// Everything the exec loop has seen so far; shared with the timed-out branch of [`Session::exec`]
/// so a timeout still returns the partial output.
struct Captured {
    stdout: CappedOutput,
    stderr: CappedOutput,
    exit_code: Option<i32>,
}

fn lock(captured: &Mutex<Captured>) -> std::sync::MutexGuard<'_, Captured> {
    captured.lock().unwrap_or_else(|poison| poison.into_inner())
}

/// A byte sink over the WebSocket channel, truncated at `cap` with a marker in [`Self::finish`].
struct CappedOutput {
    buffer: Vec<u8>,
    cap: usize,
    truncated: bool,
}

impl CappedOutput {
    fn new(cap: usize) -> Self {
        Self {
            buffer: Vec::new(),
            cap,
            truncated: false,
        }
    }

    fn push(&mut self, chunk: &[u8]) {
        if chunk.is_empty() {
            return;
        }
        let room = self.cap.saturating_sub(self.buffer.len());
        if chunk.len() > room {
            self.truncated = true;
        }
        self.buffer
            .extend_from_slice(&chunk[..chunk.len().min(room)]);
    }

    fn finish(&self) -> String {
        let mut text = String::from_utf8_lossy(&self.buffer).into_owned();
        if self.truncated {
            text.push_str(&format!("\n[output truncated at {} bytes]", self.cap));
        }
        text
    }
}

/// The WebSocket half of the exec: handshake, the stdin/EOF frames, then the channel pump.
async fn ws_roundtrip<S>(
    request: ClientRequestBuilder,
    stream: S,
    stdin: Option<&[u8]>,
    captured: &Mutex<Captured>,
) -> Result<(), SessionError>
where
    S: AsyncRead + AsyncWrite + Unpin,
{
    let (mut socket, response) = client_async(request, stream)
        .await
        .map_err(|err| SessionError::Transport(format!("the exec handshake failed: {err}")))?;
    match response.headers().get("Sec-WebSocket-Protocol") {
        Some(value) if value.as_bytes() == EXEC_PROTOCOL.as_bytes() => {}
        Some(value) => {
            return Err(SessionError::Protocol(format!(
                "the API selected subprotocol {:?}, not {EXEC_PROTOCOL:?}",
                String::from_utf8_lossy(value.as_bytes())
            )));
        }
        None => {
            return Err(SessionError::Protocol(format!(
                "the API did not select subprotocol {EXEC_PROTOCOL:?}"
            )));
        }
    }

    if let Some(bytes) = stdin
        && !bytes.is_empty()
    {
        socket
            .send(Message::binary(channel_frame(CHANNEL_STDIN, bytes)))
            .await
            .map_err(send_error)?;
    }
    // No stdin-close frame is sent. Kubernetes closes a channel with a WebSocket CLOSE frame
    // whose first payload byte is the channel; the v4 protocol's binary `255` marker is not
    // understood by the v5 WebSocket server and aborts the stream (measured live: the same
    // command with the marker returned no output, without it returned the full reply — #1803).
    // Every caller's command must therefore finish without reading stdin to EOF.

    loop {
        match socket.next().await {
            Some(Ok(message)) => match message {
                Message::Binary(frame) => {
                    let frame: &[u8] = &frame;
                    let Some(channel) = frame.first().copied() else {
                        continue;
                    };
                    let payload = &frame[1..];
                    match channel {
                        CHANNEL_STDOUT => lock(captured).stdout.push(payload),
                        CHANNEL_STDERR => lock(captured).stderr.push(payload),
                        CHANNEL_STATUS => {
                            let exit_code = parse_status(payload)?;
                            lock(captured).exit_code = Some(exit_code);
                            return Ok(());
                        }
                        _ => {}
                    }
                }
                Message::Text(text) => lock(captured).stdout.push(text.as_str().as_bytes()),
                Message::Ping(payload) => {
                    socket
                        .send(Message::Pong(payload))
                        .await
                        .map_err(send_error)?;
                }
                Message::Close(_) => return Ok(()),
                _ => {}
            },
            Some(Err(err)) => {
                return Err(SessionError::Transport(format!("websocket read: {err}")));
            }
            None => {
                return Err(SessionError::Transport(
                    "the exec stream ended without a close frame or a status".into(),
                ));
            }
        }
    }
}

fn send_error(err: tokio_tungstenite::tungstenite::Error) -> SessionError {
    SessionError::Transport(format!("websocket write: {err}"))
}

fn channel_frame(channel: u8, payload: &[u8]) -> Vec<u8> {
    let mut frame = Vec::with_capacity(payload.len() + 1);
    frame.push(channel);
    frame.extend_from_slice(payload);
    frame
}

/// A channel-3 `metav1.Status` → exit code. The API reports a non-zero exit as
/// `details.causes[].reason == "ExitCode"`; a `Success` (or a status with no code) is 0.
fn parse_status(payload: &[u8]) -> Result<i32, SessionError> {
    let status: Value = serde_json::from_slice(payload).map_err(|err| {
        SessionError::Protocol(format!("the status channel carried non-JSON: {err}"))
    })?;
    if status["status"] == "Success" {
        return Ok(0);
    }
    let code = status["details"]["causes"]
        .as_array()
        .and_then(|causes| causes.iter().find(|cause| cause["reason"] == "ExitCode"))
        .and_then(|cause| cause["message"].as_str())
        .and_then(|message| message.trim().parse::<i32>().ok());
    Ok(code.unwrap_or(if status["status"] == "Failure" { 1 } else { 0 }))
}

/// `https://host:port` → `(tls, host, port)`; an omitted port is 443/80. The in-cluster API URL is
/// a DNS name or IPv4 literal; an IPv6 literal is not a shape this estate serves.
fn parse_api_url(api_url: &str) -> Result<(bool, String, u16), SessionError> {
    let trimmed = api_url.trim().trim_end_matches('/');
    let (scheme, authority) = trimmed
        .split_once("://")
        .ok_or_else(|| SessionError::Credential(format!("API URL {api_url:?} has no scheme")))?;
    let tls = match scheme {
        "https" => true,
        "http" => false,
        other => {
            return Err(SessionError::Credential(format!(
                "API URL scheme {other:?} is not http or https"
            )));
        }
    };
    let (host, port) = match authority.rsplit_once(':') {
        Some((host, port)) if !host.contains(':') => {
            let port = port.parse::<u16>().map_err(|_| {
                SessionError::Credential(format!("API URL port {port:?} is not a number"))
            })?;
            (host.to_owned(), port)
        }
        _ => (authority.to_owned(), if tls { 443 } else { 80 }),
    };
    if host.is_empty() {
        return Err(SessionError::Credential(format!(
            "API URL {api_url:?} has no host"
        )));
    }
    Ok((tls, host, port))
}

/// The client TLS configuration: the cluster CA from [`ClusterConfig::ca_pem`] as the only root
/// store, with the provider named explicitly (the workspace already builds `aws-lc-rs`).
fn tls_config(ca_pem: Option<&[u8]>) -> Result<Arc<ClientConfig>, SessionError> {
    let pem = ca_pem.ok_or_else(|| {
        SessionError::Credential(
            "the exec transport needs the cluster CA (ClusterConfig.ca_pem); webpki roots are \
             deliberately not used"
                .to_owned(),
        )
    })?;
    let mut roots = RootCertStore::empty();
    for certificate in pem_certificates(pem)? {
        roots.add(certificate).map_err(|err| {
            SessionError::Credential(format!("the cluster CA certificate is unusable: {err}"))
        })?;
    }
    if roots.is_empty() {
        return Err(SessionError::Credential(
            "the cluster CA bundle holds no certificates".to_owned(),
        ));
    }
    let provider = Arc::new(tokio_rustls::rustls::crypto::aws_lc_rs::default_provider());
    let config = ClientConfig::builder_with_provider(provider)
        .with_safe_default_protocol_versions()
        .map_err(|err| SessionError::Credential(format!("TLS protocol versions: {err}")))?
        .with_root_certificates(roots)
        .with_no_client_auth();
    Ok(Arc::new(config))
}

/// The `CERTIFICATE` blocks of a PEM bundle as DER. The in-cluster `ca.crt` is a bundle (one or
/// more certificates); anything that is not a certificate block is ignored.
fn pem_certificates(pem: &[u8]) -> Result<Vec<CertificateDer<'static>>, SessionError> {
    use base64::prelude::{BASE64_STANDARD, Engine as _};

    let text = std::str::from_utf8(pem).map_err(|err| {
        SessionError::Credential(format!("the cluster CA is not UTF-8 PEM: {err}"))
    })?;
    let mut certificates = Vec::new();
    let mut body = String::new();
    let mut inside = false;
    for line in text.lines() {
        let line = line.trim();
        if line == "-----BEGIN CERTIFICATE-----" {
            inside = true;
            body.clear();
        } else if line == "-----END CERTIFICATE-----" {
            if inside {
                let der = BASE64_STANDARD.decode(body.as_bytes()).map_err(|err| {
                    SessionError::Credential(format!("the cluster CA PEM is malformed: {err}"))
                })?;
                certificates.push(CertificateDer::from(der));
            }
            inside = false;
        } else if inside {
            body.push_str(line);
        }
    }
    Ok(certificates)
}

/// `@sha256:` followed by exactly 64 hex digits — the OCI digest form, never a mutable tag.
fn digest_pinned(image: &str) -> bool {
    image
        .rsplit_once("@sha256:")
        .map(|(_, digest)| digest.len() == 64 && digest.chars().all(|c| c.is_ascii_hexdigit()))
        .unwrap_or(false)
}

/// A label value: DNS-ish charset, at most 63 characters, non-empty. The annotation keeps the
/// exact instance id, so a truncated label never loses identity.
fn label_value(raw: &str) -> String {
    let mut value: String = raw
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' || c == '.' {
                c.to_ascii_lowercase()
            } else {
                '-'
            }
        })
        .collect();
    value.truncate(63);
    while value.ends_with(|c: char| !c.is_ascii_alphanumeric()) {
        value.pop();
    }
    if value.is_empty() {
        "case".to_owned()
    } else {
        value
    }
}

/// Percent-encode everything outside RFC 3986's unreserved set (query values in the exec URL).
fn percent_encode(value: &str) -> String {
    let mut encoded = String::with_capacity(value.len());
    for byte in value.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' => {
                encoded.push(byte as char);
            }
            _ => encoded.push_str(&format!("%{byte:02X}")),
        }
    }
    encoded
}

fn parse_selector(raw: &str) -> Result<NodeSelector, SessionError> {
    let (key, value) = raw.split_once('=').ok_or_else(|| SessionError::Manifest {
        detail: format!("the session node selector {raw:?} is not key=value"),
    })?;
    Ok(NodeSelector {
        key: key.trim().to_owned(),
        value: value.trim().to_owned(),
    })
}

fn parse_toleration(raw: &str) -> Result<Toleration, SessionError> {
    let (pair, effect) = raw.split_once(':').ok_or_else(|| SessionError::Manifest {
        detail: format!("the session toleration {raw:?} is not key=value:Effect"),
    })?;
    let (key, value) = pair.split_once('=').ok_or_else(|| SessionError::Manifest {
        detail: format!("the session toleration {raw:?} is not key=value:Effect"),
    })?;
    Ok(Toleration {
        key: key.trim().to_owned(),
        value: value.trim().to_owned(),
        effect: effect.trim().to_owned(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_https_url_splits_into_a_tls_target() {
        assert_eq!(
            parse_api_url("https://10.43.0.1:443/").expect("url"),
            (true, "10.43.0.1".to_owned(), 443)
        );
        assert_eq!(
            parse_api_url("http://127.0.0.1:8080").expect("url"),
            (false, "127.0.0.1".to_owned(), 8080)
        );
        assert!(parse_api_url("ftp://host").is_err());
    }

    #[test]
    fn a_pem_bundle_yields_each_certificate() {
        // One minimal DER body, twice: the parser's job is the block walk, not X.509 validity.
        let der = [0x30u8, 0x03, 0x02, 0x01, 0x00];
        use base64::prelude::{BASE64_STANDARD, Engine as _};
        let body = BASE64_STANDARD.encode(der);
        let pem = format!(
            "-----BEGIN CERTIFICATE-----\n{body}\n-----END CERTIFICATE-----\n\
             -----BEGIN CERTIFICATE-----\n{body}\n-----END CERTIFICATE-----\n"
        );
        let certificates = pem_certificates(pem.as_bytes()).expect("pem");
        assert_eq!(certificates.len(), 2);
        assert_eq!(certificates[0].as_ref(), der.as_slice());
    }

    #[test]
    fn the_status_channel_carries_a_nonzero_exit() {
        let failed = json!({
            "status": "Failure",
            "reason": "NonZeroExitCode",
            "details": {"causes": [{"reason": "ExitCode", "message": "3"}]}
        });
        assert_eq!(
            parse_status(failed.to_string().as_bytes()).expect("status"),
            3
        );
        let success = json!({"status": "Success"});
        assert_eq!(
            parse_status(success.to_string().as_bytes()).expect("status"),
            0
        );
        assert!(parse_status(b"not json").is_err());
    }
}
