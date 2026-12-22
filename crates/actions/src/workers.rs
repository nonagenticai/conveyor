#![forbid(unsafe_code)]
//! `workers.list`, `workers.leases` and `providers.list` — the inventory of the conveyor's own
//! execution plane.
//!
//! V1 read these from a separate `worker-management` service. SPEC_V2 §11.2 rules that service
//! legacy — "the conveyor's own durable queue replaces it, so it is not bound" — and no such
//! workload exists in the estate any more. The capability the console's Workers tab shows is
//! therefore served here, from the two things the conveyor actually owns:
//!
//! - the **durable queue**: `job` rows per kind and status (`crates/store/src/jobs.rs`);
//! - the **host registry**: the bare-metal hosts the conveyor may reach (`host_registry`,
//!   §10.4.1), without their credentials.
//!
//! `workers.leases` is the live view of the queue (#1317): the jobs a worker is holding right
//! now, their deadline, the latest runner attempt and — for a `run.execute` job — the run it
//! drives. It also carries the answering process's build identity, so a lease is read beside the
//! code that serves it.
//!
//! `graphs.list` is not replaced. Nothing in the conveyor models a worker graph; the V1 action
//! described a service that no longer exists, and §11.2 says the queue replaces it.

use chrono::{DateTime, Utc};
use conveyor_store as store;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::build::BuildIdentity;
use crate::invoke::{ActionError, HandlerCtx};
use crate::spec::FieldError;
use crate::views::PageIn;

/// No input: both inventories describe the caller's own tenant.
#[derive(Clone, Debug, Default, Serialize, Deserialize, JsonSchema)]
pub struct InventoryIn {}

/// One `(kind, status)` bucket of the durable queue.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct QueueCountOut {
    /// The job kind.
    pub kind: String,
    /// `pending | running | succeeded | failed | dead`.
    pub status: String,
    /// How many rows are in the bucket.
    pub count: i64,
}

/// One host the conveyor may reach.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct HostOut {
    /// The name an `ops.host_*` action may pass.
    pub name: String,
    /// What the host is for.
    pub role: String,
    /// `launchctl | systemctl`.
    pub mechanism: String,
    /// The units the agent may act on.
    pub units: Vec<String>,
    /// A retired host stays registered and disabled.
    pub enabled: bool,
}

/// The worker inventory: the queue's depth and the hosts it may dispatch to.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct WorkersOut {
    /// One row per kind and status present in the queue.
    pub queue: Vec<QueueCountOut>,
    /// Every registered host, enabled or not.
    pub hosts: Vec<HostOut>,
}

/// The worker inventory, read from the conveyor's own queue and host registry.
#[crate::action(
    name = "workers.list",
    version = 1,
    kind = "internal",
    scopes = ["integrations:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn workers_list(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    _input: InventoryIn,
) -> Result<WorkersOut, ActionError> {
    let queue = store::jobs::counts_tx(&mut *tx, ctx.tenant)
        .await
        .map_err(|error| store_failure(error, ctx.action))?
        .into_iter()
        .map(|row| QueueCountOut {
            kind: row.kind,
            status: row.status,
            count: row.count,
        })
        .collect();
    let hosts = store::host::list_tx(&mut *tx)
        .await
        .map_err(|error| store_failure(error, ctx.action))?
        .into_iter()
        .map(|row| HostOut {
            name: row.name,
            role: row.role,
            mechanism: row.mechanism,
            units: row.units,
            enabled: row.enabled,
        })
        .collect();
    Ok(WorkersOut { queue, hosts })
}

/// `workers.leases` input: the shared page envelope.
#[derive(Clone, Debug, Default, Serialize, Deserialize, JsonSchema)]
pub struct WorkersLeasesIn {
    /// The shared pagination envelope.
    #[serde(flatten)]
    pub page: PageIn,
}

/// The latest runner attempt dispatched for a leased job.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct RunnerAttemptOut {
    /// The attempt number (the job's `attempts` at dispatch time).
    pub attempt: i32,
    /// The image the pod runs.
    pub image: String,
    /// The Kubernetes Job name.
    pub job_name: String,
    /// `dispatched | running | succeeded | failed | lost`.
    pub status: String,
}

/// One job holding a live lease.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct LeaseOut {
    /// The job id.
    pub id: String,
    /// The job kind.
    pub kind: String,
    /// The dedupe key.
    pub dedupe_key: String,
    /// `running` — a live lease is only ever held by a running job.
    pub status: String,
    /// Attempts so far.
    pub attempts: i32,
    /// The attempt ceiling.
    pub max_attempts: i32,
    /// When the worker's claim expires unless it is renewed.
    pub lease_until: DateTime<Utc>,
    /// The latest runner attempt, when the job was dispatched to a pod.
    pub runner: Option<RunnerAttemptOut>,
    /// The run this job drives, when it is a `run.execute` job.
    pub run_id: Option<String>,
}

/// The tenant's live leases and the build of the process answering.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct WorkersLeasesOut {
    /// One row per job holding a live lease, nearest deadline first.
    pub items: Vec<LeaseOut>,
    /// The cursor for the next page, if there is one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub next_cursor: Option<String>,
    /// The sha and build time of THIS process (`CONVEYOR_GIT_SHA`/`CONVEYOR_BUILD_TIME`);
    /// `null` fields mean the image was not stamped.
    pub build: BuildIdentity,
}

/// The jobs a worker is holding right now, with their deadline, attempt and driving run.
#[crate::action(
    name = "workers.leases",
    version = 1,
    kind = "internal",
    scopes = ["integrations:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn workers_leases(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: WorkersLeasesIn,
) -> Result<WorkersLeasesOut, ActionError> {
    let limit = store::actions::clamp_limit(input.page.limit);
    let cursor = match input.page.cursor.as_deref() {
        None => None,
        Some(raw) => Some(
            store::actions::decode_time_cursor(raw)
                .ok_or_else(|| cursor_error("not a cursor this service issued"))?,
        ),
    };
    let mut rows = store::jobs::live_leases_tx(&mut *tx, ctx.tenant, cursor, limit + 1)
        .await
        .map_err(|error| store_failure(error, ctx.action))?;
    let next_cursor = if rows.len() as i64 > limit {
        rows.pop();
        rows.last()
            .map(|row| store::actions::encode_time_cursor(row.lease_until, row.id))
    } else {
        None
    };
    Ok(WorkersLeasesOut {
        items: rows.into_iter().map(lease_out).collect(),
        next_cursor,
        build: ctx.build,
    })
}

/// One lease row in the wire shape: the token is not in the store row, and it is not here.
fn lease_out(row: store::jobs::LiveLease) -> LeaseOut {
    let run_id = (row.kind == store::run::RUN_EXECUTE_KIND)
        .then(|| row.dedupe_key.strip_prefix("run:"))
        .flatten()
        .and_then(|raw| Uuid::parse_str(raw).ok())
        .map(|id| id.to_string());
    let runner = row.runner_attempt.map(|attempt| RunnerAttemptOut {
        attempt,
        image: row.runner_image.unwrap_or_default(),
        job_name: row.runner_job_name.unwrap_or_default(),
        status: row.runner_status.unwrap_or_default(),
    });
    LeaseOut {
        id: row.id.to_string(),
        kind: row.kind,
        dedupe_key: row.dedupe_key,
        status: row.status,
        attempts: row.attempts,
        max_attempts: row.max_attempts,
        lease_until: row.lease_until,
        runner,
        run_id,
    }
}

/// One provider surface the tenant has configured.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ProviderOut {
    /// The surface (`inference`).
    pub key: String,
    /// Its destination when the tenant has registered one; `null` means "the platform default".
    pub destination: Option<String>,
}

/// The providers this tenant may call.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ProvidersOut {
    /// One row per configured surface.
    pub providers: Vec<ProviderOut>,
}

/// The tenant's provider inventory.
///
/// The conveyor owns exactly one provider fact — the tenant's inference destination
/// (`tenant_service_endpoint` row `llm_medium`, the canonical key for the legacy `inference`
/// alias, #1725) — so that is what this reports. A model catalogue would be a second owner of
/// inference routing, which §11.2 rules out.
#[crate::action(
    name = "providers.list",
    version = 1,
    kind = "internal",
    scopes = ["integrations:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn providers_list(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    _input: InventoryIn,
) -> Result<ProvidersOut, ActionError> {
    // #3334: the legacy `inference` alias row is dropped by migration 0267; read the canonical
    // `llm_medium` row the engine resolves the service to.
    let service =
        crate::service_endpoint::service::normalise(crate::integrations::inference::SERVICE);
    let destination = store::tenant_service_endpoint::destination(&mut *tx, ctx.tenant, service)
        .await
        .map_err(|error| store_failure(error, ctx.action))?;
    Ok(ProvidersOut {
        providers: vec![ProviderOut {
            key: "inference".to_owned(),
            destination,
        }],
    })
}

/// A store failure is a `500` with a logged cause — an inventory read has no caller-fixable shape.
fn store_failure(error: impl std::fmt::Display, action: &str) -> ActionError {
    tracing::error!(%error, action, "the inventory read failed");
    ActionError::internal()
}

/// A cursor the service never issued is the caller's field error, never an empty page.
fn cursor_error(detail: &str) -> ActionError {
    ActionError::invalid_input(vec![FieldError {
        field: "cursor".into(),
        code: "invalid_cursor".into(),
        detail: detail.to_owned(),
    }])
}
