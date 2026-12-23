#![forbid(unsafe_code)]
//! The `ops` dependency-health and whole-stack reads (#1444 P2; SPEC_V2 §10, D78).
//!
//! | action | what it reads |
//! |---|---|
//! | `ops.dependency_health` | every enabled `dependency_registry` row, probed |
//! | `ops.stack` | the app, the pods and the dependencies in one read |
//!
//! **Two tiers (D78).** A `platform_admin` — the one global grant (0028) — sees the full estate.
//! Every other caller sees the app and a redacted health summary (up/down/total); the estate's
//! dependency names and addresses never leave the platform tier.
//!
//! **The dependency destination is the registry's.** A caller supplies no endpoint; the probe
//! reads a row. Rows are deployment data (the `host_registry` 0048 rule, no seeded rows) and
//! carry no credential: only an unauthenticated health surface is probed (HTTP GET, or a TCP
//! connect).
//!
//! **The pods section is the cluster lane's.** `ops.k8s_pods` is a cluster-destination action
//! dispatched through `tools.call` under a run's binding (#958); a direct caller is refused
//! `403 internal_action`. This read never opens a second cluster path: it reads pods only when
//! the process itself carries the cluster credential (the platform/operator lane), and otherwise
//! reports a typed `withheld` section — never a fabricated list. The namespace is configured on
//! the process, never supplied by the caller.

use std::time::Duration;

use chrono::Utc;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sqlx::{FromRow, PgConnection};

use conveyor_ops::OpsError;

use crate::invoke::{ActionError, HandlerCtx};
use crate::spec::HandlerOutput;

use super::{items_of, name_of};

/// The probe's wall-clock bound; a dependency that does not answer inside it is `down`, not a
/// stalled read.
const PROBE_TIMEOUT: Duration = Duration::from_secs(2);

/// `ops.dependency_health` takes no input.
#[derive(Clone, Debug, Default, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DependencyHealthIn {}

/// `ops.stack` takes no input.
#[derive(Clone, Debug, Default, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct StackIn {}

/// One probed dependency, as the platform tier sees it.
#[derive(Clone, Debug, Serialize, JsonSchema)]
pub struct DependencyRowOut {
    /// The registry row's name — the dependency's stable key.
    pub key: String,
    /// `http` or `tcp`.
    pub kind: String,
    /// `up` or `down`.
    pub status: String,
    /// When the probe ran (RFC 3339).
    pub checked_at: String,
    /// Why the dependency is down; absent when it is up.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
}

/// The tenant tier's redacted view: counts only, never names or addresses.
#[derive(Clone, Debug, Serialize, JsonSchema)]
pub struct DependencySummaryOut {
    pub up: u32,
    pub down: u32,
    pub total: u32,
}

/// `ops.dependency_health`'s output, and the dependencies section of `ops.stack`.
#[derive(Clone, Debug, Serialize, JsonSchema)]
pub struct DependenciesOut {
    /// `platform` (full rows) or `tenant` (redacted summary).
    pub tier: String,
    /// When the probes ran (RFC 3339).
    pub checked_at: String,
    /// The full rows; empty for the tenant tier. Always serialised: the output schema marks it
    /// required, so omitting it when empty would return a body its own contract calls impossible.
    pub dependencies: Vec<DependencyRowOut>,
    /// The redacted summary; absent for the platform tier.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub summary: Option<DependencySummaryOut>,
}

/// The app: the engine that answered.
#[derive(Clone, Debug, Serialize, JsonSchema)]
pub struct StackAppOut {
    pub name: String,
    pub version: String,
    /// `CONVEYOR_GIT_SHA`; absent on an unstamped process, never a guess.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub git_sha: Option<String>,
    /// `CONVEYOR_BUILD_TIME`; absent on an unstamped process.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub build_time: Option<String>,
    /// `up` — the process answering this read.
    pub status: String,
}

/// The pods section: the platform lane's live list, or a typed statement of why it is not read.
#[derive(Clone, Debug, Serialize, JsonSchema)]
pub struct StackPodsOut {
    /// `ok` (items present), `withheld` (no credential in this process) or `unavailable`.
    pub state: String,
    /// The namespace read; present when `state` is `ok`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub namespace: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub count: Option<usize>,
    /// Why the section is not `ok`; never a fabricated value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    /// The pods read; empty when `state` is not `ok`, and always serialised: the output schema
    /// marks it required, so omitting it when empty would return a body its own contract calls
    /// impossible. `state` and `reason` tell the caller why the list is empty.
    pub items: Vec<Value>,
}

/// `ops.stack`'s output.
#[derive(Clone, Debug, Serialize, JsonSchema)]
pub struct StackOut {
    /// `platform` or `tenant`.
    pub tier: String,
    /// When the read ran (RFC 3339).
    pub checked_at: String,
    pub app: StackAppOut,
    pub pods: StackPodsOut,
    pub dependencies: DependenciesOut,
}

/// Every enabled dependency in the estate, probed. Platform tier only.
#[crate::action(
    name = "ops.dependency_health",
    version = 1,
    kind = "internal",
    scopes = ["ops:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant",
    agent_tier = "searchable"
)]
async fn ops_dependency_health(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    _input: DependencyHealthIn,
) -> Result<HandlerOutput<DependenciesOut>, ActionError> {
    let platform = platform_admin(tx, &ctx).await?;
    Ok(HandlerOutput::ok(dependencies(tx, platform).await?))
}

/// The app, the pods and the dependencies as one read, at the caller's tier.
#[crate::action(
    name = "ops.stack",
    version = 1,
    kind = "internal",
    scopes = ["ops:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant",
    agent_tier = "searchable"
)]
async fn ops_stack(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    _input: StackIn,
) -> Result<HandlerOutput<StackOut>, ActionError> {
    let platform = platform_admin(tx, &ctx).await?;
    let dependencies = dependencies(tx, platform).await?;
    let checked_at = dependencies.checked_at.clone();
    let build = crate::build::BuildIdentity::from_env();
    let app = StackAppOut {
        name: "conveyor".to_owned(),
        version: env!("CARGO_PKG_VERSION").to_owned(),
        git_sha: build.git_sha,
        build_time: build.build_time,
        status: "up".to_owned(),
    };
    let pods = if platform {
        pods_section().await
    } else {
        withheld(
            "the tenant tier reads the redacted dependency summary; the pod list is a cluster \
             operation dispatched through tools.call under a run's binding (#958)",
        )
    };
    Ok(HandlerOutput::ok(StackOut {
        tier: if platform { "platform" } else { "tenant" }.to_owned(),
        checked_at,
        app,
        pods,
        dependencies,
    }))
}

/// The caller's tier: the `platform_admin` global grant (0028), read on the invocation's own
/// connection.
async fn platform_admin(tx: &mut PgConnection, ctx: &HandlerCtx) -> Result<bool, ActionError> {
    conveyor_store::rbac::is_platform_admin_tx(&mut *tx, ctx.actor_id)
        .await
        .map_err(|_| ActionError::internal())
}

/// One `dependency_registry` row, before the probe.
#[derive(FromRow)]
struct DependencyRow {
    name: String,
    kind: String,
    endpoint: String,
    health_path: Option<String>,
}

async fn load_rows(tx: &mut PgConnection) -> Result<Vec<DependencyRow>, ActionError> {
    sqlx::query_as::<_, DependencyRow>(
        "SELECT name, kind, endpoint, health_path FROM dependency_registry \
         WHERE enabled ORDER BY name",
    )
    .fetch_all(&mut *tx)
    .await
    .map_err(|_| ActionError::internal())
}

/// Probe every enabled row and shape the caller's tier.
async fn dependencies(
    tx: &mut PgConnection,
    platform: bool,
) -> Result<DependenciesOut, ActionError> {
    let rows = load_rows(tx).await?;
    let checked_at = Utc::now().to_rfc3339();
    let mut probed = Vec::with_capacity(rows.len());
    for row in &rows {
        let outcome = probe(row).await;
        probed.push(DependencyRowOut {
            key: row.name.clone(),
            kind: row.kind.clone(),
            status: if outcome.is_ok() { "up" } else { "down" }.to_owned(),
            checked_at: checked_at.clone(),
            reason: outcome.err(),
        });
    }
    if platform {
        Ok(DependenciesOut {
            tier: "platform".to_owned(),
            checked_at,
            dependencies: probed,
            summary: None,
        })
    } else {
        let total = probed.len() as u32;
        let up = probed.iter().filter(|row| row.status == "up").count() as u32;
        Ok(DependenciesOut {
            tier: "tenant".to_owned(),
            checked_at,
            dependencies: Vec::new(),
            summary: Some(DependencySummaryOut {
                up,
                down: total - up,
                total,
            }),
        })
    }
}

/// One probe of one row: an HTTP GET (2xx is up) or a TCP connect. `Err` carries the reason the
/// row is down — the read surfaces it, it never invents a value.
async fn probe(row: &DependencyRow) -> Result<(), String> {
    match row.kind.as_str() {
        "http" => {
            let url = match row.health_path.as_deref() {
                Some(path) => format!("{}{}", row.endpoint.trim_end_matches('/'), path),
                None => row.endpoint.clone(),
            };
            let client = reqwest::Client::builder()
                .timeout(PROBE_TIMEOUT)
                .build()
                .map_err(|error| error.to_string())?;
            let response = client
                .get(url.as_str())
                .send()
                .await
                .map_err(|error| error.to_string())?;
            if response.status().is_success() {
                Ok(())
            } else {
                Err(format!("answered HTTP {}", response.status().as_u16()))
            }
        }
        "tcp" => match tokio::time::timeout(
            PROBE_TIMEOUT,
            tokio::net::TcpStream::connect(row.endpoint.as_str()),
        )
        .await
        {
            Ok(Ok(_)) => Ok(()),
            Ok(Err(error)) => Err(error.to_string()),
            Err(_) => Err("the connect timed out".to_owned()),
        },
        other => Err(format!("unknown probe kind {other:?}")),
    }
}

fn withheld(reason: &str) -> StackPodsOut {
    StackPodsOut {
        state: "withheld".to_owned(),
        namespace: None,
        count: None,
        reason: Some(reason.to_owned()),
        items: Vec::new(),
    }
}

fn unavailable(reason: String) -> StackPodsOut {
    StackPodsOut {
        state: "unavailable".to_owned(),
        namespace: None,
        count: None,
        reason: Some(reason),
        items: Vec::new(),
    }
}

/// The platform lane's pod list. Reads only when this process carries the cluster credential
/// (`OPS_API_URL`/`OPS_TOKEN`, or the mounted service-account token); an unconfigured process
/// reports why instead of opening a second cluster path (#958). The namespace is the process's
/// own configuration, never the caller's input.
async fn pods_section() -> StackPodsOut {
    let namespace = std::env::var("CONVEYOR_OPS_NAMESPACE")
        .ok()
        .filter(|value| !value.trim().is_empty())
        .unwrap_or_else(|| "conveyor".to_owned());
    let namespace = match name_of("namespace", namespace.trim()) {
        Ok(namespace) => namespace,
        Err(error) => {
            return unavailable(format!(
                "CONVEYOR_OPS_NAMESPACE is not a namespace name: {}",
                error.detail
            ));
        }
    };
    let client = match conveyor_ops::Client::from_env() {
        Ok(client) => client,
        Err(OpsError::Unconfigured) => {
            return withheld(
                "no cluster credential in this process; ops.k8s_pods is dispatched through \
                 tools.call under a run's binding (#958)",
            );
        }
        Err(error) => return unavailable(error.to_string()),
    };
    match client
        .get_json(&format!("/api/v1/namespaces/{namespace}/pods"), &[])
        .await
    {
        Ok(document) => {
            let items = items_of(document);
            StackPodsOut {
                state: "ok".to_owned(),
                namespace: Some(namespace),
                count: Some(items.len()),
                reason: None,
                items,
            }
        }
        Err(OpsError::Api { status, body }) => {
            unavailable(format!("the cluster answered {status}: {body}"))
        }
        Err(error) => unavailable(error.to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    /// SCH.1: the tenant tier's empty list is still serialised. The output schema marks
    /// `dependencies` required, so omitting it when the list is empty would ship a 2xx body its
    /// own contract calls impossible.
    #[test]
    fn an_empty_dependencies_list_is_always_serialised() {
        let out = DependenciesOut {
            tier: "tenant".to_owned(),
            checked_at: "2026-12-10T00:00:00+00:00".to_owned(),
            dependencies: Vec::new(),
            summary: Some(DependencySummaryOut {
                up: 0,
                down: 0,
                total: 0,
            }),
        };
        let body = serde_json::to_value(&out).expect("DependenciesOut serialises");
        assert_eq!(
            body.get("dependencies"),
            Some(&json!([])),
            "an empty list must still be present: the output schema requires it"
        );
    }

    /// PODS.1: the withheld constructor's empty list is still serialised. The output schema
    /// marks `items` required, so the tenant tier's 200 body must carry `items: []` alongside
    /// the `state` and `reason` that explain the withholding.
    #[test]
    fn a_withheld_pods_section_always_serialises_items() {
        let out = withheld("no cluster credential in this process");
        let body = serde_json::to_value(&out).expect("StackPodsOut serialises");
        assert_eq!(body.get("state"), Some(&json!("withheld")));
        assert_eq!(
            body.get("items"),
            Some(&json!([])),
            "a withheld section must still carry items: the output schema requires it"
        );
    }
}
