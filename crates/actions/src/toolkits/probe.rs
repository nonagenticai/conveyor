#![forbid(unsafe_code)]
//! `tools.probe` — read-only health for published toolkits (SPEC_V2 §11.9; T14, #83).
//!
//! A probe answers one question per toolkit: does the destination this toolkit declares actually
//! serve? The destination is never invented here — the service alias comes from the toolkit row,
//! its base URL from the same resolution the dispatcher uses (the tenant's
//! `tenant_service_endpoint` row for a catalogued service, or its deployment environment for a
//! non-catalogued one), and the health path from the manifest that published the toolkit. A
//! toolkit whose destination is unset is `unconfigured`: a visible refusal, never a call to a
//! guessable default. A BYO-only catalogued service (e.g. `jeveration`, `image_gen`) never falls
//! back to an environment variable when its tenant row is absent.
//!
//! A failed probe disables the toolkit's bindings, which is what turns `tools.call` into a typed
//! `409 tool_not_ready` before any network call; a later green probe re-enables **only** the
//! bindings a probe disabled (`meta.probe_disabled`), so a binding an operator switched off by
//! hand stays off. In-flight runs are untouched: the broker resolves a binding once, at the call,
//! and a run already past that point finishes.
//!
//! ⚠️ The health call runs inside the action's transaction, which the broker's own path never
//! does. The probe is bounded to `PROBE_TIMEOUT` per toolkit and to `MAX_TARGETS`, so the
//! connection is held for a couple of seconds of waiting with no query in flight and no lock
//! taken; making this a pool-dispatched handler would need a new `HandlerRef` shape for one
//! action, which is a worse trade. `dry_run` exists so an operator can look before unbinding.

use std::time::{Duration, Instant};

use conveyor_store as store;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sqlx::PgConnection;

use crate::invoke::{ActionError, HandlerCtx};

/// The longest a single destination is given to answer its health path.
const PROBE_TIMEOUT: Duration = Duration::from_secs(2);

/// The most toolkits one probe call walks (the action's 60 s deadline bounds the product).
const MAX_TARGETS: usize = 24;

/// What one bounded health request observed on a destination.
#[derive(Clone, Debug)]
pub(crate) struct HealthAnswer {
    /// `live` when the destination answered 2xx, `unreachable` otherwise.
    pub outcome: &'static str,
    /// The destination's HTTP status, when it answered at all (`None` = transport failure).
    pub http_status: Option<i32>,
    /// Wall-clock time the request took.
    pub latency_ms: Option<i64>,
    /// Why the probe is not `live`.
    pub detail: Option<String>,
}

/// The HTTP client every bounded health probe uses (2 s budget per request).
pub(crate) fn probe_client() -> Result<reqwest::Client, ActionError> {
    reqwest::Client::builder()
        .timeout(PROBE_TIMEOUT)
        .redirect(reqwest::redirect::Policy::none())
        .build()
        .map_err(|error| {
            tracing::error!(%error, "probe: build the HTTP client");
            ActionError::internal()
        })
}

/// One bounded GET to `base + path`: the one HTTP leg shared by `tools.probe`,
/// `tools.caller_matrix` and `tools.absence_probe`, so `reqwest::` stays in this allowlisted
/// transport file.
pub(crate) async fn probe_health(
    client: &reqwest::Client,
    base: &str,
    health_path: &str,
) -> HealthAnswer {
    let path = if health_path.starts_with('/') {
        health_path.to_owned()
    } else {
        format!("/{health_path}")
    };
    let url = format!("{}{}", base.trim_end_matches('/'), path);
    let started = Instant::now();
    match client.get(&url).send().await {
        Ok(response) => {
            let status = response.status();
            let latency_ms = Some(i64::try_from(started.elapsed().as_millis()).unwrap_or(i64::MAX));
            if status.is_success() {
                HealthAnswer {
                    outcome: "live",
                    http_status: Some(i32::from(status.as_u16())),
                    latency_ms,
                    detail: None,
                }
            } else {
                HealthAnswer {
                    outcome: "unreachable",
                    http_status: Some(i32::from(status.as_u16())),
                    latency_ms,
                    detail: Some(format!("{url} answered {status}")),
                }
            }
        }
        Err(error) => HealthAnswer {
            outcome: "unreachable",
            http_status: None,
            latency_ms: Some(i64::try_from(started.elapsed().as_millis()).unwrap_or(i64::MAX)),
            detail: Some(format!("{url}: {error}")),
        },
    }
}

/// `tools.probe`'s input.
#[derive(Clone, Debug, Deserialize, schemars::JsonSchema)]
pub struct ToolsProbeIn {
    /// Probe one toolkit by key; every published toolkit when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub toolkit: Option<String>,
    /// Report only — never disable or re-enable a binding.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dry_run: Option<bool>,
}

/// One toolkit's probe result.
#[derive(Clone, Debug, Serialize, schemars::JsonSchema)]
pub struct ToolkitProbe {
    /// The toolkit key.
    pub key: String,
    /// The version that was probed.
    pub toolkit_version: i64,
    /// The destination service alias.
    pub service: String,
    /// `live | unreachable | unconfigured`.
    pub probe: String,
    /// The destination's HTTP status, when it answered.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub http_status: Option<i32>,
    /// Wall-clock time the destination took to answer.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub latency_ms: Option<i64>,
    /// Bindings this probe disabled.
    pub bindings_disabled: u64,
    /// Bindings this probe restored.
    pub bindings_restored: u64,
    /// Why the probe is not `live`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
}

/// The probe's answer: one row per toolkit.
#[derive(Clone, Debug, Serialize, schemars::JsonSchema)]
pub struct ToolsProbeOut {
    /// Whether the run was report-only.
    pub dry_run: bool,
    /// Every toolkit the probe walked.
    pub toolkits: Vec<ToolkitProbe>,
}

#[crate::action(
    name = "tools.probe",
    version = 1,
    kind = "internal",
    scopes = ["tools:write"],
    idempotent = true,
    timeout_ms = 60000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn tools_probe(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ToolsProbeIn,
) -> Result<ToolsProbeOut, ActionError> {
    let dry_run = input.dry_run.unwrap_or(false);
    let targets = match input.toolkit.as_deref() {
        Some(key) => match store::tool::latest_toolkit(&mut *tx, ctx.tenant, key).await {
            Ok(Some(row)) if row.status != "retired" => vec![row],
            Ok(Some(_)) | Ok(None) => {
                return Err(ActionError::invalid_input(vec![crate::spec::FieldError {
                    field: "toolkit".to_owned(),
                    code: "unknown".to_owned(),
                    detail: format!("no toolkit {key:?} is published to this tenant"),
                }]));
            }
            Err(error) => {
                tracing::error!(%error, "probe: read the named toolkit");
                return Err(ActionError::internal());
            }
        },
        None => store::tool::published_toolkits(&mut *tx, ctx.tenant)
            .await
            .map_err(|error| {
                tracing::error!(%error, "probe: read the published toolkits");
                ActionError::internal()
            })?,
    };
    if targets.len() > MAX_TARGETS {
        return Err(ActionError::invalid_input(vec![crate::spec::FieldError {
            field: "toolkit".to_owned(),
            code: "too_many".to_owned(),
            detail: format!(
                "{} published toolkits exceeds the {MAX_TARGETS} one probe walks; probe by key",
                targets.len()
            ),
        }]));
    }

    let client = probe_client()?;

    let mut out = Vec::with_capacity(targets.len());
    for target in &targets {
        let row = probe_one(&mut *tx, ctx.clone(), &client, target, dry_run).await?;
        if !dry_run {
            // M7 (#2634): a real probe leaves its durable result for the signed drop register to
            // rest on; a report-only probe (`dry_run`) writes nothing.
            store::tool_retirement::record_probe(
                &mut *tx,
                ctx.tenant,
                &store::tool_retirement::NewToolkitProbe {
                    toolkit_id: target.id,
                    toolkit_key: &target.key,
                    toolkit_version: target.toolkit_version,
                    probe: &row.probe,
                    http_status: row.http_status,
                    latency_ms: row.latency_ms,
                    detail: row.detail.as_deref(),
                },
            )
            .await
            .map_err(|error| {
                tracing::error!(%error, toolkit = %target.key, "probe: record the probe result");
                ActionError::internal()
            })?;
        }
        out.push(row);
    }
    Ok(ToolsProbeOut {
        dry_run,
        toolkits: out,
    })
}

async fn probe_one(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    client: &reqwest::Client,
    target: &store::tool::ToolkitRow,
    dry_run: bool,
) -> Result<ToolkitProbe, ActionError> {
    let health_path = target
        .meta
        .get("health_path")
        .and_then(Value::as_str)
        .unwrap_or("/health")
        .to_owned();
    let mut row = ToolkitProbe {
        key: target.key.clone(),
        toolkit_version: target.toolkit_version,
        service: target.service.clone(),
        probe: "unconfigured".to_owned(),
        http_status: None,
        latency_ms: None,
        bindings_disabled: 0,
        bindings_restored: 0,
        detail: None,
    };

    // T7 (#958): an internal toolkit has no HTTP destination. Its tools are the engine's own
    // cluster actions, so the engine is the destination and there is nothing to reach or to
    // unbind — the probe reports `live` without a call. The old rows (published before the
    // destination member existed) carry no member and stay on the HTTP path.
    if target.meta.get("destination").and_then(Value::as_str) == Some("internal") {
        row.probe = "live".to_owned();
        row.detail = Some(
            "internal toolkit: the engine dispatches it, so there is no destination to probe"
                .to_owned(),
        );
        return Ok(row);
    }

    let (destination, unconfigured_detail) =
        toolkit_destination(&mut *tx, ctx.tenant, &target.service).await;
    match destination {
        None => {
            row.detail = unconfigured_detail;
            if !dry_run {
                row.bindings_disabled =
                    store::tool::disable_bindings(&mut *tx, ctx.tenant, target.id)
                        .await
                        .map_err(|error| {
                            tracing::error!(%error, toolkit = %target.key, "probe: unbind");
                            ActionError::internal()
                        })?;
            }
        }
        Some(base) => {
            let answer = probe_health(client, &base, &health_path).await;
            row.latency_ms = answer.latency_ms;
            row.http_status = answer.http_status;
            if answer.outcome == "live" {
                row.probe = "live".to_owned();
                if !dry_run {
                    row.bindings_restored =
                        store::tool::reenable_probe_disabled(&mut *tx, ctx.tenant, target.id)
                            .await
                            .map_err(|error| {
                                tracing::error!(%error, toolkit = %target.key, "probe: rebind");
                                ActionError::internal()
                            })?;
                }
            } else {
                row.probe = "unreachable".to_owned();
                row.detail = answer.detail;
                if !dry_run {
                    row.bindings_disabled =
                        store::tool::disable_bindings(&mut *tx, ctx.tenant, target.id)
                            .await
                            .map_err(|error| {
                                tracing::error!(%error, toolkit = %target.key, "probe: unbind");
                                ActionError::internal()
                            })?;
                }
            }
        }
    }
    Ok(row)
}

/// Resolve a toolkit service's destination base URL the way `invoke_external` does.
///
/// A catalogued service is BYO: the tenant's `tenant_service_endpoint` row is the destination,
/// and only a catalogue entry that keeps a deployment default (`reads_env`, currently the strata
/// pair) may fall back to its environment variable. A service outside the catalogue keeps its
/// `CONVEYOR_EXTERNAL_<SERVICE>_URL` deployment configuration. Returns the base URL, or the detail
/// explaining the `unconfigured` answer.
async fn toolkit_destination(
    tx: &mut PgConnection,
    tenant: conveyor_domain::TenantId,
    service: &str,
) -> (Option<String>, Option<String>) {
    let canonical = crate::service_endpoint::service::normalise(service);
    if crate::service_endpoint::service::lookup(canonical).is_none() {
        return match crate::invoke::service_url(service) {
            Some(base) => (Some(base), None),
            None => (
                None,
                Some(format!(
                    "CONVEYOR_EXTERNAL_{}_URL is not set",
                    service.to_ascii_uppercase()
                )),
            ),
        };
    }
    let row = match crate::service_endpoint::registry::read_row(&mut *tx, tenant, canonical).await {
        Ok(row) => row,
        Err(error) => {
            tracing::warn!(
                %error,
                service = canonical,
                "probe: read the tenant service endpoint"
            );
            None
        }
    };
    if let Some(base) = row
        .as_ref()
        .and_then(|row| row.destination_url.as_deref())
        .map(str::trim)
        .filter(|value| !value.is_empty())
    {
        return (Some(base.to_owned()), None);
    }
    if crate::service_endpoint::service::reads_env(canonical)
        && let Some(base) = crate::service_endpoint::service::env_fallback_url(canonical)
    {
        return (Some(base), None);
    }
    (
        None,
        Some(format!("no tenant registration exists for {:?}", canonical)),
    )
}
