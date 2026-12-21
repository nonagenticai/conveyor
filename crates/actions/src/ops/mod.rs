#![forbid(unsafe_code)]
//! `ops.*` — the cluster operations read family (T7, SPEC_V2 §10.4, SPEC_V2 §10.4.1).
//!
//! Six reads over the estate's own Kubernetes API, so an agent or a procedure can answer
//! "what is running, what changed, why did it fail" without a `kubectl` in the loop:
//!
//! | action | what it reads |
//! |---|---|
//! | `ops.k8s_pods` | pods in one namespace, by label |
//! | `ops.k8s_deployments` | deployments in one namespace, by label |
//! | `ops.k8s_events` | events in one namespace, by label |
//! | `ops.k8s_logs` | one pod's log tail (bounded, default 200 lines) |
//! | `ops.k8s_flux_status` | the Flux `Kustomization` objects — the estate's reconciliation state |
//! | `ops.git_ci_status` | recent GitHub Actions runs for the tenant's bound repository |
//!
//! #172 adds the host family (`host.rs`): `ops.host_status`, `ops.host_logs` and the destructive
//! `ops.host_restart_unit`, which reach a bare-metal host through its own fixed-verb agent rather
//! than the cluster API. The destination comes from `host_registry`, never from the caller.
//!
//! **Every input is closed** (`deny_unknown_fields`): a namespace and a label selector, never a
//! free-form URL — the operation is named, not constructed by the caller. Names are validated
//! here before they are interpolated into an API path.
//!
//! **The credential is the worker's.** `conveyor-worker` is the only pod template that
//! automounts a service-account token (`clusters/strato/services/conveyor/serviceaccount.yaml`
//! states ⛔ that the serve container must not carry one). A process without it answers
//! `503 action-service-unconfigured`, never a guessed default.
//!
//! **The four writes are gated** (#171): `ops.k8s_restart`, `ops.k8s_scale`, `ops.k8s_rollback` and
//! `ops.k8s_flag_flip` carry §6.5's destructive gate and dual control.
//!
//! **The cluster verbs are toolkit operations (T7, #958).** The nine actions that reach the
//! cluster's own API for a namespace — `pods|deployments|events|logs|flux_status` and the four
//! gated writes `restart|scale|rollback|flag_flip` — are published as the internal `ops`
//! toolkit ([`is_cluster_destination`]) and dispatched by the broker, with the namespace taken
//! from the tenant's binding and one `tool_call` row per call. A direct HTTP/MCP caller is
//! refused `403 internal_action`; only the engine's own lanes (the broker, the operator CLI)
//! reach the handlers directly. `ops.git_ci_status` is GitHub and the `ops.host_*` family reaches a
//! bare-metal agent, so neither is a cluster call and both keep their direct lane.

use conveyor_ops::OpsError;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;

use crate::control::invalid;
use crate::invoke::ActionError;

pub mod host;
pub mod incidents;
pub mod metrics;
pub mod reads;
pub mod stack;
pub mod writes;

/// The service key the refusals name.
pub const SERVICE: &str = "ops";

/// The `ops.*` actions that reach the cluster's own API for a named namespace (T7, #958).
///
/// Nine actions: the five reads over the Kubernetes API (`ops.git_ci_status` is GitHub, and the
/// `ops.host_*` family is a bare-metal agent, so none of those belongs here) and the four gated
/// writes. They are the actions the `ops` toolkit publishes (`seed/toolkits/ops.json`), so the
/// broker is allowed to dispatch them as internal destinations — and the broker takes each call's
/// namespace from the tenant's binding, never from the caller. `invoke` refuses every other
/// authority with `403 internal_action`, which is what closes the direct path.
pub fn is_cluster_destination(action: &str) -> bool {
    matches!(
        action,
        "ops.k8s_pods"
            | "ops.k8s_deployments"
            | "ops.k8s_events"
            | "ops.k8s_logs"
            | "ops.k8s_flux_status"
            | "ops.k8s_restart"
            | "ops.k8s_scale"
            | "ops.k8s_rollback"
            | "ops.k8s_flag_flip"
    )
}

/// The default page for every list read.
pub const DEFAULT_LIMIT: u32 = 100;

/// The largest page a caller may ask for.
pub const MAX_LIMIT: u32 = 500;

/// The default log tail in lines.
pub const DEFAULT_TAIL: u32 = 200;

/// The largest log tail a caller may ask for — a log read is a sample, not a download.
pub const MAX_TAIL: u32 = 2_000;

/// One namespace's list of objects.
#[derive(Clone, Debug, Serialize, JsonSchema)]
pub struct ListOut {
    /// The namespace asked for.
    pub namespace: String,
    /// The Kubernetes resource, e.g. `pods`.
    pub resource: String,
    /// How many objects came back.
    pub count: usize,
    /// The objects, exactly as the API returned them.
    pub items: Vec<Value>,
}

/// `ops.k8s_pods` / `ops.k8s_deployments` / `ops.k8s_events` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ListIn {
    /// The namespace to read.
    pub namespace: String,
    /// A Kubernetes label selector (`app=conveyor,tier!=test`).
    #[serde(default)]
    pub label_selector: Option<String>,
    /// The page size (1..=500, default 100).
    #[serde(default)]
    pub limit: Option<u32>,
}

/// `ops.k8s_flux_status` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct FluxIn {
    /// The namespace holding the Flux objects — `flux-system` when omitted.
    #[serde(default = "flux_namespace")]
    pub namespace: String,
    /// One `Kustomization` by name; every one in the namespace when omitted.
    #[serde(default)]
    pub name: Option<String>,
    /// The page size (1..=500, default 100).
    #[serde(default)]
    pub limit: Option<u32>,
}

fn flux_namespace() -> String {
    "flux-system".to_owned()
}

/// `ops.k8s_logs` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct LogsIn {
    /// The pod's namespace.
    pub namespace: String,
    /// The pod name.
    pub pod: String,
    /// One container; the pod's only container when omitted.
    #[serde(default)]
    pub container: Option<String>,
    /// How many trailing lines (default 200, max 2000).
    #[serde(default)]
    pub tail: Option<u32>,
    /// The previous instance's log (`kubectl logs --previous`).
    #[serde(default)]
    pub previous: Option<bool>,
}

/// `ops.k8s_logs` output.
#[derive(Clone, Debug, Serialize, JsonSchema)]
pub struct LogsOut {
    /// The namespace read.
    pub namespace: String,
    /// The pod read.
    pub pod: String,
    /// The container, when one was named.
    pub container: Option<String>,
    /// The tail that was requested.
    pub tail: u32,
    /// The log text, as the API returned it.
    pub log: String,
}

/// `ops.git_ci_status` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CiIn {
    /// `owner/name` of a repository registered by this tenant; the tenant's bound repository when
    /// omitted. There is no platform default repository.
    #[serde(default)]
    pub repo: Option<String>,
    /// One branch's runs.
    #[serde(default)]
    pub branch: Option<String>,
    /// How many runs, newest first (default 20, max 100).
    #[serde(default)]
    pub limit: Option<u32>,
}

/// `ops.git_ci_status` output.
#[derive(Clone, Debug, Serialize, JsonSchema)]
pub struct CiOut {
    /// The repository read, from the tenant's repository binding.
    pub repo: String,
    /// The sealed credential alias (`secret.name`) the read used.
    pub credential_alias: String,
    /// The branch filter, when one was given.
    pub branch: Option<String>,
    /// How many runs came back.
    pub count: usize,
    /// The run objects, exactly as GitHub returned them.
    pub runs: Vec<Value>,
}

/// `ops.k8s_restart` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RestartIn {
    /// The namespace of the workload.
    pub namespace: String,
    /// The Deployment to restart.
    pub deployment: String,
    /// Return the request that WOULD be made and change nothing.
    #[serde(default)]
    pub dry_run: bool,
}

/// `ops.k8s_scale` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ScaleIn {
    /// The namespace of the workload.
    pub namespace: String,
    /// The Deployment to scale.
    pub deployment: String,
    /// The replica count to set.
    pub replicas: u32,
    /// Return the request that WOULD be made and change nothing.
    #[serde(default)]
    pub dry_run: bool,
}

/// `ops.k8s_rollback` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RollbackIn {
    /// The namespace of the workload.
    pub namespace: String,
    /// The Deployment to roll back.
    pub deployment: String,
    /// The revision to restore; defaults to the revision before the current one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub revision: Option<u32>,
    /// Return the request that WOULD be made and change nothing.
    #[serde(default)]
    pub dry_run: bool,
}

/// `ops.k8s_flag_flip` input — one environment variable on one Deployment's container.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct FlagFlipIn {
    /// The namespace of the workload.
    pub namespace: String,
    /// The Deployment whose container carries the flag.
    pub deployment: String,
    /// The container; the Deployment's first container when omitted.
    #[serde(default)]
    pub container: Option<String>,
    /// The environment variable's name (`[A-Za-z_][A-Za-z0-9_]*`).
    pub flag: String,
    /// The value to set.
    pub value: String,
    /// Return the request that WOULD be made and change nothing.
    #[serde(default)]
    pub dry_run: bool,
}

/// One check in a write's read-back.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct CheckOut {
    /// What was checked.
    pub name: String,
    /// Whether the observed state satisfies it.
    pub ok: bool,
    /// The observation, as text (never a whole object).
    pub detail: String,
}

/// The request a write made (or, on a dry run, would make).
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct RequestOut {
    /// The HTTP method.
    pub method: String,
    /// The API path.
    pub path: String,
    /// The query pairs, `dryRun=All` included when it was a dry run.
    pub query: Vec<String>,
    /// The merge-patch body.
    pub body: Value,
}

/// What a destructive write answers.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct WriteOut {
    /// The namespace written.
    pub namespace: String,
    /// The Deployment written.
    pub deployment: String,
    /// `restart`, `scale` or `rollback`.
    pub operation: String,
    /// The exact thing the approval authorised.
    pub target: String,
    /// The approval that authorised the call.
    pub approval_id: Option<Uuid>,
    /// Whether anything was written.
    pub dry_run: bool,
    /// The request made, or the one a dry run would make.
    pub request: RequestOut,
    /// The read-back observations.
    pub checks: Vec<CheckOut>,
}

/// Clamp a requested page size into the read family's bounds.
pub fn limit_of(requested: Option<u32>) -> u32 {
    requested.unwrap_or(DEFAULT_LIMIT).clamp(1, MAX_LIMIT)
}

/// Clamp a requested log tail; a sample, never a download.
pub fn tail_of(requested: Option<u32>) -> u32 {
    requested.unwrap_or(DEFAULT_TAIL).clamp(1, MAX_TAIL)
}

/// [`name_of`] in the shape a spec-declared approval target needs (#282).
///
/// The invoke boundary computes a destructive action's target **after** the input schema has
/// already accepted the call, so this never refuses anything the schema missed — but it still
/// returns a `Result` rather than `unwrap`-ing, because a target function that panicked would
/// turn a caller's typo into a `500`.
pub fn name_for_target(field: &str, value: &str) -> Result<String, String> {
    name_of(field, value).map_err(|_| format!("{field} must be a lowercase Kubernetes name"))
}

/// Validate a Kubernetes object name before it is interpolated into an API path.
///
/// DNS-label shape: lower case alphanumerics, `-` and `.`, no leading or trailing separator.
/// This is what keeps a caller from turning a "namespace" into an arbitrary path.
pub fn name_of(field: &str, value: &str) -> Result<String, ActionError> {
    let value = value.trim();
    let ok = !value.is_empty()
        && value.len() <= 253
        && value.chars().all(|character| {
            character.is_ascii_lowercase()
                || character.is_ascii_digit()
                || character == '-'
                || character == '.'
        })
        && !value.starts_with(['-', '.'])
        && !value.ends_with(['-', '.']);
    if !ok {
        return Err(invalid(
            field,
            "invalid_value",
            "must be a lowercase Kubernetes name (a-z, 0-9, '-', '.')",
        ));
    }
    Ok(value.to_owned())
}

/// A label selector is passed through as a query parameter and bounded in length.
pub fn selector_of(value: Option<&str>) -> Result<Option<String>, ActionError> {
    match value.map(str::trim).filter(|text| !text.is_empty()) {
        None => Ok(None),
        Some(selector) if selector.len() > 512 => Err(invalid(
            "label_selector",
            "invalid_value",
            "a label selector is at most 512 bytes",
        )),
        Some(selector) => Ok(Some(selector.to_owned())),
    }
}

/// The `items` array of a Kubernetes List, with the objects untouched.
pub fn items_of(document: Value) -> Vec<Value> {
    document
        .get("items")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default()
}

/// Build the read client from the process environment, refusing visibly when it is unconfigured.
pub fn client() -> Result<conveyor_ops::Client, ActionError> {
    conveyor_ops::Client::from_env().map_err(refusal)
}

/// The named `ci-unconfigured` refusal for a tenant without a usable repository binding.
///
/// `ops.git_ci_status` never falls back to a platform repository or token: a missing binding, an
/// unregistered explicit repository, an ambiguous set or an unsealed credential all refuse
/// visibly before any request is sent.
pub fn ci_unconfigured(tenant: conveyor_domain::TenantId, reason: &str) -> ActionError {
    ActionError::new(
        503,
        "ci-unconfigured",
        format!(
            "tenant {tenant} has no usable CI repository binding: {reason}; \
             ops.git_ci_status does not fall back to a default repository, so nothing was sent"
        ),
    )
}

/// Map a `ops.git_ci_status` store failure onto the action surface.
///
/// A missing repository or sealed credential is the named `ci-unconfigured` refusal; a database
/// failure is the scrubbed internal error; anything else keeps the ops family's mapping.
pub fn ci_store_refusal(
    error: conveyor_store::repository::RepositoryStoreError,
    tenant: conveyor_domain::TenantId,
) -> ActionError {
    use conveyor_store::repository::RepositoryStoreError as E;
    match error {
        E::NotFound => ci_unconfigured(tenant, "no repository is registered"),
        E::NotRegistered { reference } => ci_unconfigured(
            tenant,
            &format!("repository {reference:?} is not registered by this tenant"),
        ),
        E::Ambiguous { count } => ci_unconfigured(
            tenant,
            &format!(
                "{count} repositories are registered; name the repository explicitly or link one as primary"
            ),
        ),
        E::CredentialMissing { url } => ci_unconfigured(
            tenant,
            &format!("the registered repository {url:?} has no sealed credential"),
        ),
        E::CredentialUnavailable { alias, reason } => ci_unconfigured(
            tenant,
            &format!("the sealed credential {alias:?} could not be opened: {reason}"),
        ),
        E::Database(error) => {
            tracing::error!(%error, "ops.git_ci_status: repository binding read failed");
            ActionError::internal()
        }
        other => {
            tracing::error!(%other, "ops.git_ci_status: repository binding refused");
            ci_unconfigured(tenant, &other.to_string())
        }
    }
}

/// Map a client failure onto the action surface: `503` unconfigured, the API's own status when it
/// answered, `502` for a transport failure.
pub fn refusal(error: OpsError) -> ActionError {
    match error {
        OpsError::Unconfigured => ActionError::unconfigured(SERVICE),
        OpsError::Api { status, body } => ActionError::new(status, "ops-api", body),
        other => ActionError::new(502, "ops-unavailable", other.to_string()),
    }
}
