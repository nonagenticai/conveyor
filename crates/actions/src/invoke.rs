#![forbid(unsafe_code)]
//! The invocation engine: scope → schema → idempotency claim → deadline → transaction.
//!
//! The order is the contract (S04 §5.3, CONTRACT §6):
//!
//! 1. the action exists and the caller holds every declared scope (`403` otherwise);
//! 2. the input validates against the SAME schema the OpenAPI operation and MCP tool
//!    carry — a refusal is RFC 9457 with a populated `errors[]`, never a 500;
//! 3. an `Idempotency-Key` is claimed in the mutation's own transaction with
//!    `INSERT … ON CONFLICT DO NOTHING`; the loser blocks on the winner's commit and then
//!    replays its status and body;
//! 4. the handler runs inside one transaction with `SET LOCAL statement_timeout`, and
//!    `action_invocation` + `audit_event` are written into that same transaction;
//! 5. a deadline is the caller's: `tokio::time::timeout` wraps the whole transaction, and
//!    an expiry rolls it back and records `outcome='timeout'` in a separate short
//!    transaction (a rolled-back transaction cannot record itself).
//!
//! A `captures_usage` action adds one gate before dispatch: the run it names must have a
//! declared spend budget and must not have exhausted it (`429 tool_budget_exceeded`, #526). It
//! runs before the input is validated and before any handler, so a refused model call is never
//! charged. It is the run-level twin of the broker's spend gate (SPEC_V2 §7.5, §11.3 step 2),
//! which only covers `tools.call`.

use std::collections::HashMap;
use std::collections::VecDeque;
use std::sync::Arc;
use std::sync::LazyLock;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use base64::Engine as _;
use chrono::{Datelike, NaiveDate, NaiveTime, Utc};
use conveyor_auth::{Role, ScopePolicy};
use conveyor_domain::ladder::{FailAction, FailPolicy, Outcome, Rung};
use conveyor_domain::{Id, TenantId};
use conveyor_store as store;
use conveyor_store::audit::{self, AuditEntry};
use conveyor_store::idempotency::{self, Lookup};
use rust_decimal::Decimal;
use serde::Deserialize as _;
use serde_json::Value;
use sqlx::PgPool;
use uuid::Uuid;

use crate::registry::Registry;
use crate::spec::{
    ActionKind, Effect, FieldError, HandlerRef, Tenancy, ceiling_permits, validate_request,
};
use crate::views::InvocationResponse;

/// The invocation depth at which a call chain is refused (S04 trap 6).
pub const MAX_DEPTH: u32 = 8;

/// The caller's tenant on the wire to an external service that declares `Tenancy::Tenant`.
///
/// The coding service resolves a job by this header; without it every job lands in the service's
/// default tenant instead of the caller's.
pub const TENANT_HEADER: &str = "X-Tenant-Id";

/// The acting principal on the wire to a billable model call.
///
/// The inference-router records a cost event's `actor_id` from this header, falling back to its
/// own `SERVICE_ACTOR_ID` when it is absent (#235). Billing's actor axis counts an event as
/// attributed only when the field is non-null, so a caller that omits the human it is acting for
/// bills a model call to no one.
pub const ACTOR_HEADER: &str = "X-Actor-Id";

/// The tenant-level project id on the wire to a billable model call.
///
/// The inference-router stores it as the cost event's `project_id`. Billing's owner ruling
/// (2026-10-07) defines this value for an app with no fr project concept: the tenant uuid with
/// its 32 hex characters reversed. Billing keeps it without an fr ownership lookup, and it is
/// deliberately NOT the tenant id — `project_id == tenant_id` stays a forged-project signal.
pub const PROJECT_HEADER: &str = "X-Project-Id";

/// The project id a project-less app sends for a tenant's own spend (billing owner ruling,
/// 2026-10-07).
///
/// The tenant uuid's 32 lowercase hex characters are reversed and re-formatted `8-4-4-4-12`. An
/// involution — applying it twice returns the input — which is what lets billing map an asserted
/// tenant-level project id back to the one tenant it belongs to without a lookup table.
///
/// Fixed vector, from the billing implementation's docstring (a cross-service contract; the two
/// must agree byte for byte): `0195f48b-d000-7000-8000-000000000100` ->
/// `00100000-0000-0008-0007-000db84f5910`.
pub fn tenant_level_project_id(tenant: TenantId) -> Uuid {
    let hex = tenant.as_uuid().simple().to_string();
    let reversed: String = hex.chars().rev().collect();
    // 32 lowercase hex characters are a valid simple uuid, so this cannot fail for a TenantId.
    Uuid::parse_str(&reversed).expect("32 hex characters form a uuid")
}

/// The circuit breaker's failure count inside its window.
pub const BREAKER_THRESHOLD: usize = 5;

/// The breaker window and the open period.
pub const BREAKER_WINDOW: Duration = Duration::from_secs(30);

/// The statement timeout for the separate bookkeeping transaction. It must be short: the
/// rollback already happened, and a second stuck statement must not become the outage.
pub const BOOKKEEPING_TIMEOUT_MS: u32 = 2_000;

// Compile-time ordering guard (conveyor#3769 P6): every action declares at least a 5 s bound
// (the smallest compiled declaration is 5,000 ms), so the bookkeeping transaction always fits.
const _: () = assert!(
    BOOKKEEPING_TIMEOUT_MS < 5_000,
    "BOOKKEEPING_TIMEOUT_MS must fit inside every action's bound"
);

/// A caller's precondition: `If-Match` over HTTP, `_version` over MCP or a process step.
///
/// Two shapes exist because two shapes are real. Every mutable table carries `version bigint`
/// and CONTRACT §3 addresses it with an integer. A table with **no** `version` column (S07's
/// `outline`/`outline_node` were the only ones) addresses its row with an opaque ETag — the row's
/// `updated_at` rendered as RFC 3339 — and a handler compares that string itself. A tag is never
/// coerced to a number (an integer parse of a timestamp is a `0` or a refusal), and a number is
/// never coerced to a tag.
///
/// ⚠️ 2026-11-08: migration 0011 dropped those two tables, so **no action declares a tag today**.
/// The shape stays because it is the engine's, not the slice's: removing it is a separate,
/// deliberate deletion, and until then a caller's non-numeric `If-Match` is still forwarded
/// verbatim rather than guessed at.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Precondition {
    /// The row's `version`, as CONTRACT §3 defines it.
    Version(i64),
    /// The row's opaque ETag, for a table with no `version` column.
    Tag(String),
}

/// What authorizes this invocation (S06d).
///
/// A required field, not a defaulted one: every construction site must say which lane it is
/// in, so a transport that forgets a channel is a compile error rather than a silent fall back
/// to `kata_executor`'s admin surface.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Authority {
    /// An authenticated session acting through its tenant role (`human` HTTP/copilot).
    Role,
    /// A machine connector acting through the tenant's grant set for its kind.
    Channel(conveyor_auth::ChannelAuthority),
    /// A human session acting through its tenant role on a named surface (the MCP endpoint,
    /// or a connector that maps the sender to a tenant principal). Authorization is the role
    /// lane; the surface rides `HandlerCtx.surface` only so `via.channel` records which
    /// transport the person used (`mcp`, `telegram`, `web`).
    Surface(conveyor_auth::ChannelAuthority),
    /// The engine invoking on a run's behalf (procedure step, workflow node, eval runner).
    /// Never a credential; it carries the run's role and an empty tenant policy.
    Internal,
}

impl Authority {
    /// The authority a resolved session acts with: its channel for a machine credential,
    /// otherwise the role lane. Every transport that has a `Session` uses this one mapping.
    pub fn of(session: &conveyor_auth::Session) -> Self {
        match &session.channel {
            Some(channel) => Authority::Channel(channel.clone()),
            None => Authority::Role,
        }
    }

    /// The authority for the `/mcp` transport: a machine credential keeps its channel grants,
    /// while a human MCP session acts through its tenant role with the surface recorded as
    /// `mcp` (so `approvals.decide`'s `via.channel` names the surface the person used).
    pub fn of_mcp(session: &conveyor_auth::Session) -> Self {
        match &session.channel {
            Some(channel) => Authority::Channel(channel.clone()),
            None => Authority::Surface(conveyor_auth::ChannelAuthority::new(
                conveyor_domain::channel::MCP,
                None,
                std::collections::BTreeMap::new(),
            )),
        }
    }
}

/// Everything one invocation needs that is not the input.
#[derive(Clone, Debug)]
pub struct InvokeRequest {
    /// The action name.
    pub action: String,
    /// The validated-or-not input document.
    pub input: Value,
    /// `If-Match` (HTTP) or `_version` (MCP/step) — the same precondition either way.
    pub precondition: Option<Precondition>,
    /// `Idempotency-Key`, scoped `(tenant, action name, key)` (S4-D5).
    pub idempotency_key: Option<String>,
    /// The approved approval this call names. Required for a destructive action whose spec
    /// declares an approval target (#282, SPEC_V2 §11.4); every other action ignores it.
    /// It is a property of the CALL — the payload's schema stays closed.
    pub approval_id: Option<Uuid>,
    /// The acting user.
    pub actor_id: Uuid,
    /// `user | agent | service`.
    pub actor_kind: String,
    /// The caller's tenant role.
    pub role: Role,
    /// The tenant's stored scope overrides for `role` (empty = compiled defaults). Loaded once by
    /// the transport from the session; a caller with no session passes `ScopePolicy::default()`.
    pub policy: ScopePolicy,
    /// Which authorization lane this call is in. See [`Authority`].
    pub authority: Authority,
    /// The request id the audit row records.
    pub request_id: Option<String>,
    /// The trace id.
    pub trace_id: Option<String>,
    /// How many actions deep this call is (S04 trap 6).
    pub depth: u32,
    /// `APP_KEY` — which application's entitlement `licences.get` reads.
    pub app_key: String,
    /// Who made a model call and what it belongs to (S16). Captured only when the action
    /// declares `captures_usage`; every other action passes `None`.
    pub usage: Option<UsageContext>,
    /// The binding's sealed credential alias, when a broker call supplied one (#526).
    ///
    /// The broker sets this from `tool_binding.credential_alias`; **no transport may** — an
    /// HTTP or MCP caller cannot name a secret the tenant's grant did not bind. When present,
    /// `invoke_external` opens THIS sealed tenant secret and sends it as the bearer instead
    /// of the destination action's own compiled-in `auth` name.
    pub credential_alias: Option<String>,
}

/// Who made a model call and what it belongs to (S16).
///
/// The engine sends `correlation_id` as `X-Correlation-Id` and stores it on the ledger row;
/// the join ids are resolved by the caller that owns them (the step executor, the copilot turn).
#[derive(Clone, Debug)]
pub struct UsageContext {
    /// `copilot | process_step | workflow_step | agent_run | other`.
    pub caller_kind: conveyor_domain::inference::CallerKind,
    /// The run the call executed inside.
    pub run_id: Option<Uuid>,
    /// The `run_step` the call executed for.
    pub run_step_id: Option<Uuid>,
    /// The copilot turn.
    pub conversation_turn_id: Option<Uuid>,
    /// The eval run, when the caller is an eval (`caller_kind = 'eval'`, S19 §9).
    pub eval_run_id: Option<Uuid>,
    /// The prompt family.
    pub prompt_ref: Option<String>,
    /// The prompt's version within its family.
    pub prompt_version: Option<String>,
    /// SHA-256 of the COMPILED prompt text, when the caller has a compiled recipe (S16 W7).
    ///
    /// This is not the hash of the request: the messages array — history, tool schemas and all —
    /// has a different identity, and the two must never share a column. A caller with no compiled
    /// prompt (a process template, an eval rubric) leaves this `None`.
    pub prompt_sha256: Option<String>,
    /// The role the call played (`subject | judge | audit | attempt`), when one applies.
    pub call_role: Option<String>,
    /// The value sent as `X-Correlation-Id`.
    pub correlation_id: Option<String>,
    /// The trusted benchmark case this invocation works inside (#1735 P3), when the caller is the
    /// benchmark pipeline's agent loop. Set server-side by the executor from the producer's
    /// request field; **never** read from a model-supplied tool input, whose schema is closed.
    pub benchmark_case_id: Option<Uuid>,
}

/// The owned capture data one successful external call hands to `record_bookkeeping`.
struct CaptureRow {
    caller_kind: conveyor_domain::inference::CallerKind,
    run_id: Option<Uuid>,
    run_step_id: Option<Uuid>,
    conversation_turn_id: Option<Uuid>,
    eval_run_id: Option<Uuid>,
    prompt_ref: Option<String>,
    prompt_version: Option<String>,
    prompt_sha256: Option<String>,
    call_role: Option<String>,
    correlation_id: Option<String>,
    model: String,
    served_model: Option<String>,
    usage: Option<conveyor_domain::inference::Usage>,
    cache_status: &'static str,
    /// The commercial unit for a non-token surface, and its measured count. Both are `None` for a
    /// token call; a media call with no measurable unit is unpriced, never $0.
    usage_unit: Option<&'static str>,
    usage_units: Option<Decimal>,
    latency_ms: i32,
}

/// The owned identity of one REFUSED external call, handed to `record_failure` (conveyor#1660).
///
/// Mirrors [`CaptureRow`]'s identity fields — the same join keys and prompt identity the caller
/// supplied — plus the classification the refusal arm knows: the upstream provider's status (if
/// any), the cause class derived from it, the invocation outcome and the wall time. Built only
/// for a `captures_usage` action whose caller supplied a [`UsageContext`]; every other failure
/// passes `None` and writes no ledger row.
#[derive(Clone, Debug)]
struct FailureRefusal<'a> {
    caller_kind: conveyor_domain::inference::CallerKind,
    run_id: Option<Uuid>,
    run_step_id: Option<Uuid>,
    conversation_turn_id: Option<Uuid>,
    eval_run_id: Option<Uuid>,
    prompt_ref: Option<&'a str>,
    prompt_version: Option<&'a str>,
    prompt_sha256: Option<&'a str>,
    call_role: Option<&'a str>,
    /// Owned: the success path moves the local `correlation` into its own row, and the failure
    /// arm must not keep that switch alive as a borrow.
    correlation_id: Option<String>,
    model: &'a str,
    /// The UPSTREAM provider's HTTP status; `None` when no status was seen.
    status_code: Option<u16>,
    /// `entitlement | request | configuration | outage`.
    cause: &'static str,
    /// `refused | error | timeout` — never `ok`.
    outcome: &'static str,
    latency_ms: i32,
}

/// What the caller gets back.
#[derive(Clone, Debug)]
pub struct InvokeOutcome {
    /// The HTTP status to return.
    pub status: u16,
    /// The JSON body: the invocation envelope, or an RFC 9457 problem. `Null` for a `204`.
    pub body: Value,
    /// An `ETag` header value, when the action's contract declares one.
    pub etag: Option<String>,
    /// True when an `Idempotency-Key` replay produced it.
    pub replayed: bool,
    /// The `action_invocation` row this call wrote; `None` on a replay (a replay writes no new
    /// row). The copilot's turn record cites it (S10 §5.4 `tool_calls[].invocation_id`).
    pub invocation_id: Option<Uuid>,
}

impl InvokeOutcome {
    /// A successful or refused outcome from a status and body.
    pub fn new(status: u16, body: Value) -> Self {
        Self {
            status,
            body,
            etag: None,
            replayed: false,
            invocation_id: None,
        }
    }
}

/// The context a compiled handler receives. Owned, so the handler future may outlive the
/// request borrow but never the transaction.
#[derive(Clone, Debug)]
pub struct HandlerCtx {
    /// The caller's tenant (the transaction is already scoped to it).
    pub tenant: TenantId,
    /// The acting user.
    pub actor_id: Uuid,
    /// `user | agent | service`.
    pub actor_kind: String,
    /// The caller's role.
    pub role: Role,
    /// The tenant's stored scope overrides for `role` (empty = compiled defaults).
    pub policy: ScopePolicy,
    /// The connector authority when this call came from a machine channel; `None` for a human
    /// session or the engine. Handlers use it for attribution (the `via` document), never for
    /// authorization — [`crate::invoke::invoke`] already decided that. A human session on a
    /// named surface (MCP, Telegram) is NOT a machine channel: its surface is carried in
    /// [`Self::surface`] so machine-only checks never treat a person as a connector.
    pub channel: Option<conveyor_auth::ChannelAuthority>,
    /// The human transport surface this call arrived on (`mcp`, `telegram`, `web`), carried
    /// separately from the machine [`Self::channel`] authority. It is attribution only: the
    /// call is authorized through the caller's role/policy.
    pub surface: Option<conveyor_auth::ChannelAuthority>,
    /// The serving pool, when the invocation came through the engine. A handler that must run
    /// another action through the real engine (a pre-commit side evaluation) uses this seam;
    /// direct/manual handler contexts carry `None`.
    pub pool: Option<sqlx::PgPool>,
    /// The request id.
    pub request_id: Option<String>,
    /// The invocation depth this call arrived at (S04 trap 6). A handler that dispatches another
    /// action through the engine must pass `depth + 1`, never a constant: the recursion ceiling
    /// is only a ceiling if every composed leg counts its caller.
    pub depth: u32,
    /// The precondition (`If-Match` / `_version`) when it named a row `version`.
    pub version: Option<i64>,
    /// The precondition when it named an opaque ETag instead — a table with no `version`
    /// column. Exactly one of this and [`Self::version`] is set. No action declares one today
    /// (see [`Precondition`]).
    pub if_match: Option<String>,
    /// The action name.
    pub action: &'static str,
    /// `APP_KEY`.
    pub app_key: String,
    /// The approved approval this call names (#282). A destructive action whose spec declares
    /// an approval target is refused by [`crate::invoke::invoke`] unless this names an approved
    /// approval for that exact target; every other action ignores it.
    pub approval_id: Option<Uuid>,
    /// The request's model-call attribution, when the caller supplied one (§7.4).
    pub usage: Option<UsageContext>,
    /// The build identity of the process answering (#1317). The image's own stamp — a transport
    /// supplies the `Config` it started with, never a caller. `None` fields mean "not stamped".
    pub build: crate::build::BuildIdentity,
    /// The integration credentials the transport supplied (#1480). The HTTP door takes them from
    /// its `Config`; every other door reads the process environment. An unset token is `None`,
    /// never a guess — an action that needs it refuses rather than calling anonymously.
    pub sources: crate::sources::IntegrationSources,
}

impl HandlerCtx {
    /// Whether this caller's role + tenant policy holds `scope`.
    ///
    /// Used for the eval-signoff check that must match the HTTP/MCP door (S06d W1). A machine
    /// channel never holds `evals:approve`: the writer refuses the decision independently.
    pub fn holds_scope(&self, scope: crate::spec::Scope) -> bool {
        self.policy
            .allows(scope.as_str(), scope.granted_to(self.role))
    }

    /// The attribution an invocation records, without the compiled action name.
    pub fn call(&self) -> CallContext {
        CallContext {
            tenant: self.tenant,
            actor_id: self.actor_id,
            actor_kind: self.actor_kind.clone(),
            request_id: self.request_id.clone(),
        }
    }
}

/// Everything the bookkeeping and the external path need from the caller.
///
/// A compiled action carries this inside its [`HandlerCtx`]; an imported action has no compiled
/// spec to build one from, so the same four fields travel alone. Using this instead of a
/// synthetic [`HandlerCtx`] is what keeps the action name from having to be `&'static`.
#[derive(Clone)]
pub struct CallContext {
    /// The caller's tenant.
    pub tenant: TenantId,
    /// The acting user.
    pub actor_id: Uuid,
    /// `user | agent | service`.
    pub actor_kind: String,
    /// The request id.
    pub request_id: Option<String>,
}

/// The explicit `gate_unavailable` payload an action attaches to its refusal (§7.2, finding
/// v1-w1c-5).
///
/// The handler's transaction rolls back with the error, so the `unavailable` decision cannot be
/// written there. The invocation boundary reads this payload after the rollback and records the
/// policy's outcome in its own short transaction — see [`record_unavailable_decision`].
#[derive(Clone, Debug)]
pub struct GateUnavailable {
    /// `closed | open` — the policy's fail behaviour.
    pub fail_policy: FailPolicy,
    /// The configured below-threshold action the outcome applied.
    pub action: FailAction,
    /// What the outage decided: `refused`, `escalated`, or the annotated `accepted`.
    pub outcome: Outcome,
    /// The note an open `annotate` policy records; `None` for every other shape.
    pub note: Option<String>,
    /// The policy the decision enforced.
    pub policy_id: Uuid,
    /// The policy version it read.
    pub policy_version: Option<i64>,
    /// The refinement applied, if any.
    pub policy_refinement_id: Option<Uuid>,
    /// The refinement version it read.
    pub refinement_version: Option<i64>,
    /// The laya config the policy pinned.
    pub laya_config_id: Option<Uuid>,
    /// The laya config version it read.
    pub laya_config_version: Option<i64>,
    /// The sha256 of the inputs the outage consumed.
    pub input_hash: String,
}

/// A domain failure record the invocation boundary appends in its own short transaction after
/// the handler's transaction rolls back, so a refused call that must leave durable evidence (a
/// harness failure, for example) still leaves its event row.
#[derive(Clone, Debug)]
pub struct FailureEvent {
    /// `<aggregate>:<uuid>` or `<aggregate>`.
    pub topic: String,
    /// `<aggregate>.<past_tense_verb>`.
    pub event_type: String,
    /// The table that owns the emitter.
    pub aggregate_type: String,
    /// The aggregate this event is about.
    pub aggregate_id: Uuid,
    /// The event document, read whole by consumers.
    pub payload: Value,
}

/// A post-rollback effect the invocation boundary performs in its own short transaction: a
/// `gate_unavailable` outcome recorded as a ladder decision, or a domain failure event. Keeping
/// both behind one boxed enum holds `ActionError` at its previous size.
#[derive(Clone, Debug)]
pub enum PostRollback {
    /// The `gate_unavailable` outcome to record as a `decision` row after the rollback.
    GateOutage(Box<GateUnavailable>),
    /// A domain event to append after the rollback.
    FailureEvent(Box<FailureEvent>),
}

/// An invocation failure, rendered as RFC 9457 by both transports.
#[derive(Clone, Debug, thiserror::Error)]
#[error("{code}: {detail}")]
pub struct ActionError {
    /// The HTTP status.
    pub status: u16,
    /// The stable slug (`action-not-found`, `action-timeout`, …).
    pub code: &'static str,
    /// This occurrence's explanation.
    pub detail: String,
    /// Field-level validation failures.
    pub errors: Vec<FieldError>,
    /// The current representation a `412` should carry (CONTRACT §3).
    pub current: Option<Value>,
    /// How many SECONDS the caller should wait before retrying, when the failure is a wait rather
    /// than a refusal. Set on an in-flight idempotency conflict, where the claim names its own
    /// expiry — the caller may then defer for exactly that long instead of spending a retry
    /// against a row that cannot move yet (conveyor#900) — and on an upstream throttled refusal
    /// (`408`/`425`/`429`) when the external service sent a valid, bounded `Retry-After` header.
    ///
    /// Seconds, not a `Duration`, on purpose: this struct is the `Err` of nearly every action
    /// handler, and a 24-byte `Option<Duration>` here trips `clippy::result_large_err` on every
    /// one of them.
    pub retry_after_secs: Option<u16>,
    /// The post-rollback effect (a gate outage or a domain failure event) to record after the
    /// handler transaction rolls back.
    pub post_rollback: Option<Box<PostRollback>>,
}

impl ActionError {
    /// Construct from a status and slug.
    pub fn new(status: u16, code: &'static str, detail: impl Into<String>) -> Self {
        Self {
            status,
            code,
            detail: detail.into(),
            errors: Vec::new(),
            current: None,
            retry_after_secs: None,
            post_rollback: None,
        }
    }

    /// Attach a domain event the invocation boundary appends after the rollback.
    pub fn with_failure_event(mut self, event: FailureEvent) -> Self {
        self.post_rollback = Some(Box::new(PostRollback::FailureEvent(Box::new(event))));
        self
    }

    /// Attach `errors[]`.
    pub fn with_errors(mut self, errors: Vec<FieldError>) -> Self {
        self.errors = errors;
        self
    }

    /// Attach the `gate_unavailable` outcome the invocation boundary records after the rollback.
    pub fn with_gate_outage(mut self, outage: GateUnavailable) -> Self {
        self.post_rollback = Some(Box::new(PostRollback::GateOutage(Box::new(outage))));
        self
    }

    /// `404 action-not-found`.
    pub fn not_found(action: &str) -> Self {
        Self::new(
            404,
            "action-not-found",
            format!("no action {action:?} is registered"),
        )
    }

    /// `404` for a row that does not exist in this tenant (never for a missing action).
    pub fn resource_not_found(what: &str) -> Self {
        Self::new(404, "not_found", format!("no {what} in this tenant"))
    }

    /// `403` when the caller does not hold every declared scope.
    pub fn forbidden(action: &str) -> Self {
        Self::new(
            403,
            "action-forbidden",
            format!("the caller's role does not hold the scopes {action:?} declares"),
        )
    }

    /// `403` when a machine channel's action grant does not include `action` (#3329, CHGRANT.1).
    ///
    /// The detail names the channel kind and the missing action grant so an operator can widen
    /// exactly one grant instead of guessing from the role-scope refusal.
    pub fn channel_action_not_granted(kind: &str, action: &str) -> Self {
        Self::new(
            403,
            "action-forbidden",
            format!("the {kind} channel grant does not include the action grant for {action:?}"),
        )
    }

    /// `403` when a machine channel invokes an action the machine-forbidden floor closes to it
    /// (#3329, CHGRANT.2).
    ///
    /// The detail names the action as a person-only action, not a missing grant: no channel
    /// grant can admit it.
    pub fn machine_channel_person_only(action: &str) -> Self {
        Self::new(
            403,
            "action-forbidden",
            format!("{action:?} is a person-only action closed to machine channels"),
        )
    }

    /// `422` for a schema failure with a populated `errors[]`.
    pub fn invalid_input(errors: Vec<FieldError>) -> Self {
        Self::new(
            422,
            "action-invalid-input",
            "the input does not match the action schema",
        )
        .with_errors(errors)
    }

    /// `422` for a `service_endpoint.*` schema failure: the tenant-services contract codes
    /// (`invalid_field`, `missing_required_field`) at both the `type` and `errors[].code` levels.
    pub fn contract_schema_refusal(errors: Vec<FieldError>) -> Self {
        contract_schema_refusal(errors)
    }

    /// `412` for a stale or required precondition.
    pub fn precondition(detail: impl Into<String>) -> Self {
        Self::new(412, "precondition-failed", detail)
    }

    /// `412` that also carries the current representation.
    ///
    /// CONTRACT §3: a stale `If-Match` answers with the representation the caller should now
    /// be looking at, so a client can retry without a second GET. It rides the problem
    /// document's `current` extension member (RFC 9457 allows extension members).
    pub fn precondition_with(current: Value, detail: impl Into<String>) -> Self {
        let mut error = Self::new(412, "precondition-failed", detail);
        error.current = Some(current);
        error
    }

    /// `412` under a family-specific slug, still carrying the current representation.
    ///
    /// The status and the `current` member are CONTRACT §3's; only the `type` slug is the family's
    /// (a procedure answers `procedure.version_mismatch` where a card answers `precondition-failed`).
    pub fn precondition_slug_with(
        code: &'static str,
        current: Value,
        detail: impl Into<String>,
    ) -> Self {
        let mut error = Self::new(412, code, detail);
        error.current = Some(current);
        error
    }

    /// `409` for an idempotency-key conflict.
    pub fn idempotency(detail: impl Into<String>) -> Self {
        Self::new(409, "idempotency-conflict", detail)
    }

    /// `409` for a key whose first request is **still running**, carrying how long it may yet run.
    ///
    /// This is a wait, not a refusal: the claim names its own expiry, so a caller that can wait
    /// should (conveyor#900 — a producer that wrote this as a terminal `no_attempt` lost three of
    /// twelve cases to a claim leaked by a deploy). [`Self::is_in_flight_conflict`] is the
    /// discriminator; the different-input conflict, [`Self::idempotency`], can never succeed on
    /// retry and stays terminal.
    pub fn idempotency_in_flight(remaining: std::time::Duration) -> Self {
        let mut error = Self::new(
            409,
            "idempotency-conflict",
            "a request with this Idempotency-Key is still running",
        );
        // At least one second: a zero-second hint tells the caller to retry immediately, which is
        // the one thing a held key cannot allow. The cap bounds a job's parked time.
        error.retry_after_secs = Some(
            remaining
                .as_secs()
                .clamp(1, idempotency::MAX_IN_FLIGHT_WAIT_SECS) as u16,
        );
        error
    }

    /// True when this failure is a **wait** — the key is held by a request that has not settled,
    /// and the same call may be retried once [`Self::retry_after_secs`] has passed.
    ///
    /// Deliberately not `code == "idempotency-conflict"`: the same slug covers the different-input
    /// conflict, which no retry can ever satisfy.
    pub fn is_in_flight_conflict(&self) -> bool {
        self.status == 409 && self.code == "idempotency-conflict" && self.retry_after_secs.is_some()
    }

    /// `501` for a `kind: workflow` action (S4-D7).
    pub fn workflow(action: &str) -> Self {
        Self::new(
            501,
            "action-workflow-unavailable",
            format!("{action:?} is a workflow action; the engine arrives with S13"),
        )
    }

    /// `409` when an invocation chain is too deep.
    pub fn recursion(depth: u32) -> Self {
        Self::new(
            409,
            "action-recursion-limit",
            format!("invocation depth {depth} exceeds the hard limit {MAX_DEPTH}"),
        )
    }

    /// `504` when the caller's deadline expired.
    pub fn timeout(action: &str, ms: u32) -> Self {
        Self::new(
            504,
            "action-timeout",
            format!("{action:?} did not finish within {ms} ms; the transaction was rolled back"),
        )
    }

    /// `422` for a 4xx from an external service.
    ///
    /// The upstream's body is deliberately NOT included: it is untrusted text that may echo a
    /// credential, a prompt or an internal hostname, and a problem body is rendered by clients.
    /// The call site logs the (truncated) body for operators instead.
    ///
    /// `cause` is the domain's classification of the upstream status
    /// (`classify_upstream_status(...).as_str()`), so the caller's problem and the refusal
    /// ledger name the same reason for the same answer.
    pub fn external_refused(service: &str, status: u16, cause: &str) -> Self {
        Self::new(
            422,
            "action-external-refused",
            format!("{service} refused the call with {status} ({cause})"),
        )
    }

    /// `403` when an upstream service refused the engine's own call with an **entitlement**
    /// status (401/402/403/407) — a missing or unusable credential, not the caller's input.
    ///
    /// A distinct code from [`Self::external_refused`]: a 401 from a service the engine calls
    /// without a tenant credential (`auth: None`) is a configuration gap the caller cannot fix by
    /// changing its input, so it must not be reported as a 422 schema refusal (#2199). `403`, not
    /// `502`: the upstream is answering, not failing, the API keeps an upstream 4xx a 4xx, and the
    /// claim ledger classes 403 as an access gap rather than a server error. The upstream body is
    /// never echoed — the call site logs the (truncated) body like every other external refusal.
    pub fn upstream_unauthenticated(service: &str, status: u16) -> Self {
        Self::new(
            403,
            "action-upstream-unauthenticated",
            format!(
                "upstream service {service:?} refused the engine's call with {status} \
                 (entitlement); its credential or configuration does not admit this call, not \
                 the caller's input"
            ),
        )
    }

    /// `503` for an external service that answered with a WAIT, not a refusal: 408 (request
    /// timeout), 425 (too early) and 429 (too many requests).
    ///
    /// The ledger classifies these as an `outage`; the run executor retries an error whose status
    /// is `>= 500`, so a 4xx status here would fail a run whose own row says outage (#1697). The
    /// caller sees a 503 — try again later — which is the truth.
    ///
    /// `retry_after_secs` is the upstream's own valid, clamped `Retry-After` hint when it sent
    /// one; `None` when the header is absent or unusable.
    pub fn upstream_throttled(service: &str, status: u16, retry_after_secs: Option<u16>) -> Self {
        let mut error = Self::new(
            503,
            "action-upstream-throttled",
            format!("{service} is throttled with {status}"),
        );
        error.retry_after_secs = retry_after_secs;
        error
    }

    /// `502` for a 5xx from an external service.
    pub fn upstream_failed(service: &str, status: u16) -> Self {
        Self::new(
            502,
            "action-upstream-failed",
            format!("{service} answered {status}"),
        )
    }

    /// `502` for an external service that never answered (connect, reset, TLS). Deliberately a
    /// different code from [`ActionError::upstream_failed`], whose 5xx the service DID answer:
    /// only the latter is safe to replay.
    pub fn upstream_unreachable(service: &str) -> Self {
        Self::new(
            502,
            "action-upstream-unreachable",
            format!("{service} could not be reached"),
        )
    }

    /// `409` when the binding's sealed credential is quarantined after repeated refusals.
    ///
    /// The external-call engine answers this BEFORE any dispatch: a destination that refused the
    /// alias twice inside [`store::credential_health::REFUSAL_WINDOW_SECS`] is not called again
    /// until the quarantine window ends. The alias name is not a secret (it is the sealed value's
    /// name); the credential itself is never echoed.
    pub fn credential_rotation_required(alias: &str, until: &str) -> Self {
        Self::new(
            409,
            "credential_rotation_required",
            format!(
                "the sealed credential {alias:?} is quarantined after repeated upstream refusals; \
                 the call was not dispatched. Rotate or re-seal the credential, or retry after \
                 {until}"
            ),
        )
    }

    /// `503` when the per-action breaker is open.
    pub fn circuit_open(action: &str) -> Self {
        Self::new(
            503,
            "action-circuit-open",
            format!("{action:?} is shedding load after repeated upstream failures"),
        )
    }

    /// `503` when the service's base URL is not configured.
    ///
    /// Deployment-only services outside the tenant-services catalogue keep this pre-contract
    /// code; every catalogued BYO service uses [`Self::tenant_service_unconfigured`] instead.
    pub fn unconfigured(service: &str) -> Self {
        Self::new(
            503,
            "action-service-unconfigured",
            format!("no base URL is configured for service {service:?}"),
        )
    }

    /// `503` contract code `unconfigured`: a catalogued tenant service has no registration.
    ///
    /// The tenant-services contract freezes the invocation code as `unconfigured`, not
    /// `action-service-unconfigured`; every direct and engine transport of a catalogued service
    /// answers this constructor so the refusal is one shape across the surface.
    pub fn tenant_service_unconfigured(service: &str) -> Self {
        Self::new(
            503,
            "unconfigured",
            format!("no tenant service registration exists for {service:?}"),
        )
    }

    /// `503` contract code `unconfigured`: a catalogued service requires a tenant credential
    /// that is not sealed.
    pub fn tenant_credential_unconfigured(service: &str) -> Self {
        Self::new(
            503,
            "unconfigured",
            format!("no tenant credential is sealed for service {service:?}"),
        )
    }

    /// `503` contract code `unconfigured`: a licence-gated catalogued service has a destination
    /// but its tenant has not sealed the credential.
    ///
    /// The detail names the secret, because "no base URL is configured" is untrue here and the
    /// caller's remedy is to seal one.
    pub fn licence_unconfigured(tenant: TenantId) -> Self {
        Self::new(
            503,
            "unconfigured",
            format!(
                "tenant {tenant} has no sealed canonical service credential; the licence-gated \
                 service refuses an unauthenticated call, so nothing was sent; seal the service's \
                 `<service>.token` credential"
            ),
        )
    }

    /// `503` contract code `unconfigured`: a licence-gated catalogued service has a destination
    /// but its tenant has not sealed the credential, naming the app key the token must be minted
    /// for (the engine's external-call path knows its service).
    pub fn licence_unconfigured_for(service: &str, tenant: TenantId) -> Self {
        let needs = licence_app_suffix(service);
        let secret = licence_secret_for_service(service);
        Self::new(
            503,
            "unconfigured",
            format!(
                "tenant {tenant} has no sealed \"{secret}\"{needs}; the licence-gated \
                 service refuses an unauthenticated call, so nothing was sent"
            ),
        )
    }

    /// `503` when the platform's CI credential is not configured.
    ///
    /// The same `action-service-unconfigured` family as an unset base URL — the action is
    /// served, but this deployment carries no `CONVEYOR_CI_TOKEN`, so the GitHub read cannot
    /// run. The detail names the variable: the generic "no base URL" wording is untrue here,
    /// because `ops.ci_status` reads GitHub directly and never opens a service base URL.
    pub fn ci_unconfigured() -> Self {
        Self::new(
            503,
            "action-service-unconfigured",
            "the platform's CONVEYOR_CI_TOKEN is not configured for this deployment; \
             ops.ci_status reads GitHub Actions with it, so nothing was sent",
        )
    }

    /// `403` when a licence-gated destination did not admit the tenant's sealed licence.
    ///
    /// The destinations answer 401 (`token_not_found`), 402 (`license_<state>`) or 503
    /// (`license_unavailable`); the engine classifies all of them as the tenant's licence being
    /// unusable and names the secret and the tenant. The upstream body is never echoed — it is
    /// logged by the call site, like every other external refusal.
    pub fn licence_refused(service: &str, tenant: TenantId, marker: &str) -> Self {
        let needs = licence_app_suffix(service);
        let secret = licence_secret_for_service(service);
        Self::new(
            403,
            "action-licence-refused",
            format!(
                "the licence gate for service {service:?} did not admit tenant {tenant}'s \
                 sealed \"{secret}\" ({marker}); the tenant's licence is not usable for \
                 this call{needs}"
            ),
        )
    }

    /// `500` without a database message in the body.
    pub fn internal() -> Self {
        Self::new(
            500,
            "internal_error",
            "the invocation could not be completed",
        )
    }

    /// An error from a typed deserialization (the validator normally catches it first).
    pub fn from_serde(error: serde_json::Error) -> Self {
        let message = error.to_string();
        let field = message
            .split('`')
            .nth(1)
            .filter(|name| {
                !name.is_empty() && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
            })
            .unwrap_or("body")
            .to_owned();
        Self::invalid_input(vec![FieldError {
            field,
            code: "invalid".into(),
            detail: message,
        }])
    }

    /// A serialization failure of a handler's own output.
    pub fn serialize(error: serde_json::Error) -> Self {
        tracing::error!(error = %error, "action output could not be serialized");
        Self::internal()
    }

    /// The RFC 9457 document both transports return. `instance` is the canonical HTTP
    /// operation path (so the MCP tool's `structuredContent` can carry the same value);
    /// `request_id` is the id of THIS request.
    pub fn problem(&self, instance: Option<&str>, request_id: Option<&str>) -> Value {
        let mut body = serde_json::json!({
            "type": self.code,
            "title": title_for(self.status),
            "status": self.status,
            "detail": self.detail,
            "instance": instance,
            "request_id": request_id,
        });
        if !self.errors.is_empty()
            && let Some(object) = body.as_object_mut()
        {
            object.insert(
                "errors".into(),
                serde_json::to_value(&self.errors).unwrap_or(Value::Null),
            );
        }
        if let Some(current) = &self.current
            && let Some(object) = body.as_object_mut()
        {
            object.insert("current".into(), current.clone());
        }
        body
    }

    /// The `action_invocation.outcome` this error records.
    pub fn outcome(&self) -> &'static str {
        if self.status == 504 {
            "timeout"
        } else if (400..500).contains(&self.status) && self.status != 500 {
            "refused"
        } else {
            "error"
        }
    }

    /// The `audit_event.status` this error records.
    pub fn audit_status(&self) -> &'static str {
        if self.status >= 500 {
            "error"
        } else {
            "refused"
        }
    }
}

fn title_for(status: u16) -> &'static str {
    match status {
        400 => "Bad Request",
        401 => "Unauthorized",
        403 => "Forbidden",
        404 => "Not Found",
        409 => "Conflict",
        412 => "Precondition Failed",
        422 => "Unprocessable Entity",
        500 => "Internal Server Error",
        501 => "Not Implemented",
        502 => "Bad Gateway",
        503 => "Service Unavailable",
        504 => "Gateway Timeout",
        _ => "Error",
    }
}

// ── circuit breaker ─────────────────────────────────────────────────────────────────────

#[derive(Default)]
struct Breaker {
    failures: VecDeque<Instant>,
    open_until: Option<Instant>,
}

/// Keyed by `(tenant, action)`: one tenant's broken upstream must not refuse another tenant's
/// calls. The map is process-global, so the key is the only isolation there is.
static BREAKERS: LazyLock<Mutex<HashMap<(TenantId, String), Breaker>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));

/// A poisoned breaker map is recovered, not panicked on: the guarded value is a small failure
/// window whose worst inconsistent state is one spurious open/closed verdict, while a panic here
/// would take down every later invocation in the process.
fn breakers() -> std::sync::MutexGuard<'static, HashMap<(TenantId, String), Breaker>> {
    BREAKERS.lock().unwrap_or_else(|poison| poison.into_inner())
}

fn breaker_is_open(tenant: TenantId, action: &str, now: Instant) -> bool {
    let mut map = breakers();
    let breaker = map.entry((tenant, action.to_owned())).or_default();
    match breaker.open_until {
        Some(until) if until > now => true,
        Some(_) => {
            breaker.open_until = None;
            breaker.failures.clear();
            false
        }
        None => false,
    }
}

fn breaker_record_failure(tenant: TenantId, action: &str, now: Instant) {
    let mut map = breakers();
    let breaker = map.entry((tenant, action.to_owned())).or_default();
    breaker
        .failures
        .retain(|at| now.duration_since(*at) <= BREAKER_WINDOW);
    breaker.failures.push_back(now);
    if breaker.failures.len() >= BREAKER_THRESHOLD {
        breaker.open_until = Some(now + BREAKER_WINDOW);
    }
}

fn breaker_record_success(tenant: TenantId, action: &str) {
    let mut map = breakers();
    map.remove(&(tenant, action.to_owned()));
}

/// The base URL of an external service, from configuration only. Callers consult
/// [`crate::service_endpoint::service::reads_env`] first so a BYO-only service never falls back
/// to the environment.
pub fn service_url(service: &str) -> Option<String> {
    let key = format!("CONVEYOR_EXTERNAL_{}_URL", service.to_ascii_uppercase());
    std::env::var(key)
        .ok()
        .filter(|value| !value.trim().is_empty())
}

/// The destination a tenant registered for `service`, or `None` when it registered none.
///
/// The tenant's own row wins over the platform environment for **every** service in the
/// vocabulary (conveyor#1725 P6): the credential was already per-tenant while the destination was
/// process-global, and the registry removes that asymmetry. A BYO-only service (`image_gen`) has
/// no environment leg, so its row is the only destination. The legacy `llm` alias normalises to
/// `inference` here, so a row is never looked up under the alias. A store error is logged and
/// treated as "not registered", so a config-read failure cannot take the platform default away
/// with it.
async fn tenant_service_url(pool: &PgPool, tenant: TenantId, service: &str) -> Option<String> {
    let service = crate::service_endpoint::service::normalise(service);
    let mut tx = match store::begin_scoped(pool, tenant).await {
        Ok(tx) => tx,
        Err(error) => {
            tracing::warn!(%error, service, "scope the tenant service endpoint read");
            return None;
        }
    };
    let registered = store::tenant_service_endpoint::destination(&mut tx, tenant, service).await;
    let _ = tx.rollback().await;
    match registered {
        Ok(value) => value,
        Err(error) => {
            tracing::warn!(%error, service, "read the tenant service endpoint");
            None
        }
    }
}

/// The v2 registration's closed settings, with the top-level `model` and `provider` folded in as
/// the pre-v2 settings readers expect. Returns `None` when the row itself is absent or empty so
/// the caller can fall back to its legacy read.
pub(crate) fn registration_settings(
    record: Option<&crate::service_endpoint::registry::EndpointRecord>,
) -> Option<Value> {
    let record = record?;
    let mut map = match record.settings.clone() {
        Some(Value::Object(map)) => map,
        _ => serde_json::Map::new(),
    };
    if !map.contains_key("model")
        && let Some(model) = record.model.as_deref()
    {
        map.insert("model".to_owned(), Value::String(model.to_owned()));
    }
    if !map.contains_key("provider")
        && let Some(provider) = record.provider.as_deref()
    {
        map.insert("provider".to_owned(), Value::String(provider.to_owned()));
    }
    if map.is_empty() {
        None
    } else {
        Some(Value::Object(map))
    }
}

/// The provider settings the tenant registered for `service`, or `None` when it registered none
/// (or the read failed, which is logged and treated as absent like [`tenant_service_url`]).
async fn tenant_service_settings(
    pool: &PgPool,
    tenant: TenantId,
    service: &str,
) -> Option<serde_json::Value> {
    let service = crate::service_endpoint::service::normalise(service);
    let mut tx = match store::begin_scoped(pool, tenant).await {
        Ok(tx) => tx,
        Err(error) => {
            tracing::warn!(%error, service, "scope the tenant service settings read");
            return None;
        }
    };
    let settings = store::tenant_service_endpoint::settings(&mut tx, tenant, service).await;
    let _ = tx.rollback().await;
    match settings {
        Ok(value) => value,
        Err(error) => {
            tracing::warn!(%error, service, "read the tenant service settings");
            None
        }
    }
}

/// The engine refusal for a strata dependency resolution failure, matching the knowledge
/// retrieval mapping so the external `retrieval.query` path keeps the same typed errors.
fn strata_dependency_action_error(
    error: crate::integrations::strata_dependency::StrataDependencyError,
    action: &str,
) -> ActionError {
    use crate::integrations::strata_dependency::StrataDependencyError;
    match &error {
        StrataDependencyError::Unconfigured { .. }
        | StrataDependencyError::InvalidDestination { .. } => {
            ActionError::new(503, "unconfigured", format!("{action}: {error}"))
        }
        StrataDependencyError::InvalidTenantToken { secret, .. }
        | StrataDependencyError::TenantTokenMissing { secret, .. } => ActionError::new(
            422,
            "knowledge_not_configured",
            format!("{action}: {error} ({secret})"),
        ),
        StrataDependencyError::MintFailed { .. } => ActionError::new(
            503,
            "strata_dependency_unavailable",
            format!("{action}: {error}"),
        ),
        StrataDependencyError::Database { .. } => {
            tracing::error!(%error, action, "external call: resolve the strata dependency");
            ActionError::internal()
        }
    }
}

/// The bearer a sealed secret carries.
///
/// A tenant's BYO credential is stored raw; a token written from the licences API is the JSON
/// envelope `{"token": "...", "expires_at": "...", "source": "licences"}`. Both are one value to
/// the service, so the engine accepts either shape and never guesses at a third. `produce.script`
/// shares this unwrap, so the envelope keeps working on its own transport.
pub(crate) fn bearer_from_secret(bytes: Vec<u8>) -> Option<String> {
    bearer_and_source_from_secret(bytes).map(|(token, _source)| token)
}

/// The bearer a sealed secret carries, plus the envelope's `source` member when it has one.
///
/// `source` names the provenance a minted envelope records (`licences`); a raw BYO credential
/// has none. The credential-health path reads it so ONLY a `licences`-sourced alias is re-mint
/// eligible — the engine never mints an arbitrary credential (conveyor#2359 P8).
pub(crate) fn bearer_and_source_from_secret(bytes: Vec<u8>) -> Option<(String, Option<String>)> {
    let text = String::from_utf8(bytes).ok()?;
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return None;
    }
    // A JSON object is the minted envelope; without a `token` member it is malformed, and it is
    // refused rather than sent as a raw bearer (the engine never guesses at a credential).
    if trimmed.starts_with('{') {
        return serde_json::from_str::<Value>(trimmed)
            .ok()
            .and_then(|value| {
                let token = value
                    .get("token")
                    .and_then(Value::as_str)
                    .map(str::to_owned)
                    .filter(|token| conveyor_store::secret::is_raw_bearer(token))?;
                let source = value
                    .get("source")
                    .and_then(Value::as_str)
                    .map(str::to_owned);
                Some((token, source))
            });
    }
    // A PEM key, or a document behind a byte-order mark, is not a raw bearer either.
    conveyor_store::secret::is_raw_bearer(&text).then_some((text, None))
}

/// The licence application key a gated destination expects on the tenant's token.
///
/// The speech host gates on licence app `speech` (its service key is `tts`); the transcription
/// host on `transcription` (service key `asr`); the image host's public `/image-gen/` route on
/// `conveyor` (service key `image_gen`). The refusal names this key so an operator knows which
/// token to provision instead of guessing from a bare 403.
pub(crate) fn licence_app_for_service(service: &str) -> Option<&'static str> {
    if service == crate::integrations::audio::SPEECH_SERVICE || service == "speech" {
        Some("speech")
    } else if service == crate::integrations::audio::TRANSCRIBE_SERVICE
        || service == "transcription"
    {
        Some("transcription")
    } else if service == crate::integrations::imagegen::SERVICE {
        Some("conveyor")
    } else {
        None
    }
}

/// The sealed secret a licence-gated destination's tenant credential lives under: the
/// canonical `<service>.token` (`tts.token`, `asr.token`, `image_gen.token`,
/// `media_discovery.token`); the legacy shared `licence.token` is no longer a fallback.
fn licence_secret_for_service(service: &str) -> String {
    match service {
        crate::integrations::audio::SPEECH_SERVICE | "speech" => {
            crate::integrations::audio::SPEECH_TOKEN_SECRET.to_owned()
        }
        crate::integrations::audio::TRANSCRIBE_SERVICE | "transcription" => {
            crate::integrations::audio::TRANSCRIBE_TOKEN_SECRET.to_owned()
        }
        other => crate::service_endpoint::service::credential_name(other),
    }
}

/// Whether the action's declared credential is a licence-gated destination's bearer.
fn licence_gated_auth(auth: Option<&str>) -> bool {
    matches!(
        auth,
        Some(name)
            if name == crate::integrations::audio::SPEECH_TOKEN_SECRET
                || name == crate::integrations::audio::TRANSCRIBE_TOKEN_SECRET
                || name == crate::integrations::audio::LICENCE_TOKEN_SECRET
                || name == crate::integrations::imagegen::TOKEN_SECRET
                || name == crate::integrations::media_discovery::TOKEN_SECRET
    )
}

/// Map a schema-level `validate_request` refusal onto the tenant-services contract codes:
/// `unknown_field` / `invalid_type` / `invalid_value` become `invalid_field`, schema `required`
/// becomes `missing_required_field`, and the top-level `type` is the contract code.
pub(crate) fn contract_schema_refusal(errors: Vec<FieldError>) -> ActionError {
    let mapped: Vec<FieldError> = errors
        .into_iter()
        .map(|mut error| {
            error.code = match error.code.as_str() {
                "required" => "missing_required_field".to_owned(),
                "unknown_field" | "invalid_type" | "invalid_value" => "invalid_field".to_owned(),
                other => other.to_owned(),
            };
            error
        })
        .collect();
    let type_code: &'static str = match mapped.first().map(|error| error.code.as_str()) {
        Some("missing_required_field") => "missing_required_field",
        _ => "invalid_field",
    };
    ActionError::new(422, type_code, "the input does not match the action schema")
        .with_errors(mapped)
}

/// `; it needs licence app \`speech\`` when the service is a known licence-gated host.
fn licence_app_suffix(service: &str) -> String {
    match licence_app_for_service(service) {
        Some(app) => format!("; it needs licence app `{app}`"),
        None => String::new(),
    }
}

/// The marker naming why a licence-gated destination did not admit the tenant's credential.
///
/// Only an action presenting a licence-gated credential (`licence.token` for the audio hosts, or
/// `image_gen.token` for the image host) may read these statuses as licence refusals: the same
/// 401/402/503 from any other service is its own credential/outage answer and keeps the generic
/// mapping. A 503 carrying no licence marker (a host that has not loaded its model, a restart) is
/// the host's outage, not the tenant's licence.
///
/// The existing state markers keep their spelling; scope/app refusals are classified with the
/// same markers so the error detail can additionally name the required app key.
pub(crate) fn licence_refusal_marker(
    auth: Option<&str>,
    status: u16,
    body: &[u8],
) -> Option<&'static str> {
    if !licence_gated_auth(auth) {
        return None;
    }
    let text = String::from_utf8_lossy(body);
    for marker in [
        "license_unavailable",
        "token_not_found",
        "license_none",
        "license_expired",
        "license_revoked",
        "missing_scope",
        "insufficient_scope",
        "scope_mismatch",
        "license_scope",
    ] {
        if text.contains(marker) {
            return Some(marker);
        }
    }
    match status {
        401 => Some("the destination rejected the credential"),
        402 => Some("the destination requires an active licence"),
        403 => Some("the destination refused the credential"),
        _ => None,
    }
}

/// The typed problem an upstream **entitlement** refusal earns, or `None` for the generic
/// mapping.
///
/// Only an `Entitlement` answer (401/402/403/407) is typed: it is the service refusing the
/// engine's own credential, which the caller's input cannot fix (#2199). Every other status keeps
/// the generic `external_refused` / `upstream_throttled` / `upstream_failed` mapping, so a genuine
/// caller-input refusal still names the caller.
fn upstream_entitlement(service: &str, status: u16) -> Option<ActionError> {
    (conveyor_domain::inference::classify_upstream_status(Some(status))
        == conveyor_domain::inference::RefusalCause::Entitlement)
        .then(|| ActionError::upstream_unauthenticated(service, status))
}

// ── the engine ──────────────────────────────────────────────────────────────────────────

/// The ceiling a job binding declares for itself, if any.
///
/// A binding's `meta` carries `limits.effect_ceiling` (or a top-level `effect_ceiling`). Absent
/// means "no narrower ceiling than the action's own". An **unrecognised** value is an error, not
/// an unlimited ceiling: a typo in a binding must never widen what a job can do.
pub fn binding_ceiling(meta: &Value) -> Result<Option<Effect>, ActionError> {
    let raw = meta
        .get("limits")
        .and_then(|limits| limits.get("effect_ceiling"))
        .or_else(|| meta.get("effect_ceiling"));
    let Some(raw) = raw else {
        return Ok(None);
    };
    let Some(text) = raw.as_str() else {
        return Err(ActionError::new(
            400,
            "bad_binding",
            "a binding's effect_ceiling must be a string",
        ));
    };
    Effect::parse(text).map(Some).ok_or_else(|| {
        ActionError::new(
            400,
            "bad_binding",
            format!("effect_ceiling {text:?} is not read, write or destructive"),
        )
    })
}

/// Resolve one action name for a tenant: the compiled registry first, then the tenant's
/// approved imported row (S04 P1, issue #3).
///
/// One entry for every invocation path — the synchronous call, the async submit and the bound
/// caller — so an imported action cannot be callable on one surface and absent on another.
async fn resolve_action(
    pool: &PgPool,
    registry: &Registry,
    tenant: TenantId,
    name: &str,
) -> Result<crate::resolve::ResolvedAction, ActionError> {
    if let Some(spec) = registry.get(name) {
        return Ok(crate::resolve::ResolvedAction::from_spec(spec));
    }
    crate::resolve::get(pool, tenant, name).await
}

/// Invoke through a job binding: the action's effect may not exceed what the binding allows.
///
/// This is the entry a bound caller (a job, a procedure step, the broker) uses. The check runs
/// before the action's input is validated and before any handler or database work, so a call that
/// the binding does not permit has no backend effect at all — the error is the only trace.
pub async fn invoke_bound(
    pool: &PgPool,
    registry: &Registry,
    tenant: TenantId,
    binding_meta: &Value,
    request: InvokeRequest,
) -> Result<InvokeOutcome, ActionError> {
    let spec = resolve_action(pool, registry, tenant, &request.action).await?;
    if let Some(ceiling) = binding_ceiling(binding_meta)?
        && !ceiling_permits(ceiling, spec.effect)
    {
        return Err(ActionError::new(
            403,
            "effect_ceiling",
            format!(
                "{} is a {} action and this binding allows at most {}",
                spec.name,
                spec.effect.as_str(),
                ceiling.as_str()
            ),
        ));
    }
    invoke(pool, registry, tenant, request).await
}

/// The SPEC's typed budget refusal: nothing was dispatched, so nothing is charged.
fn budget_exceeded(detail: String) -> ActionError {
    ActionError::new(429, "tool_budget_exceeded", detail)
}

/// The WP-CB campaign-programme budget refusal for one assessed budget, when it is crossed.
///
/// A call tied to a campaign run whose read-time spend has reached the effective ceiling is
/// refused before dispatch unless a person-approved increase raised that ceiling; spend at or
/// above the configured approval threshold with no approved increase is likewise refused until
/// a person approves an increase (`campaign.budget_approval_request`). A pending approval is not
/// an approval, and no action self-approves.
pub(crate) fn campaign_budget_refusal(
    assessment: &store::campaign_budget::BudgetAssessment,
) -> Option<ActionError> {
    use store::campaign_budget::BudgetBlock;
    match assessment.block()? {
        BudgetBlock::CeilingExceeded {
            spent_usd,
            effective_ceiling_usd,
        } => Some(ActionError::new(
            429,
            "campaign_budget_exceeded",
            format!(
                "campaign {} has spent {spent_usd} USD of its {effective_ceiling_usd} USD \
                 programme budget; the paid call was refused before dispatch — a person-approved \
                 budget increase (campaign.budget_approval_request) is required to cross the \
                 ceiling",
                assessment.budget.campaign_id
            ),
        )),
        BudgetBlock::ApprovalRequired {
            spent_usd,
            threshold_usd,
        } => Some(ActionError::new(
            429,
            "campaign_budget_approval_required",
            format!(
                "campaign {} has spent {spent_usd} USD, at or above its {threshold_usd} USD \
                 approval threshold; the paid call was refused before dispatch until a person \
                 approves a budget increase (campaign.budget_approval_request)",
                assessment.budget.campaign_id
            ),
        )),
    }
}

/// Enforce any campaign-programme budget tied to `run_id` (WP-CB).
///
/// Reads the budget assessments for the run's campaigns at read time; an empty list (no campaign
/// budget) leaves the existing run-budget behaviour unchanged. A refusal happens before any
/// handler or destination is reached, and a read error fails closed as an internal error.
async fn enforce_campaign_budget(
    pool: &PgPool,
    registry: &Registry,
    tenant: TenantId,
    run_id: Uuid,
) -> Result<(), ActionError> {
    let captured: Vec<String> = registry
        .iter()
        .filter(|spec| spec.captures_usage)
        .map(|spec| spec.name.to_string())
        .collect();
    let mut tx = store::begin_scoped_read_only(pool, tenant)
        .await
        .map_err(|error| {
            tracing::error!(%error, run = %run_id, "scope the campaign budget read");
            ActionError::internal()
        })?;
    let assessments =
        store::campaign_budget::run_campaign_budgets_tx(&mut tx, tenant, run_id, &captured).await;
    let _ = tx.rollback().await;
    let assessments = assessments.map_err(|error| {
        tracing::error!(%error, run = %run_id, "read the run's campaign spend budget");
        ActionError::internal()
    })?;
    for assessment in &assessments {
        if let Some(error) = campaign_budget_refusal(assessment) {
            return Err(error);
        }
    }
    Ok(())
}

/// The SPEC's typed tenant-quota refusal: nothing was dispatched, so nothing is charged.
fn usage_quota_exceeded(detail: String) -> ActionError {
    ActionError::new(429, "usage_quota_exceeded", detail)
}

/// The tenant-wide usage quota (conveyor#2443 P2), beside the run's spend budget.
///
/// A **tool call** (`tools.call`) is metered as `tool_call`; a dispatch attributed to a
/// conversation turn (any other action carrying `usage.conversation_turn_id`) is metered as
/// `turn` — the two kinds P1 writes to `usage_event`. The cap is the tenant's synced licence
/// entitlement: `app_licence.raw.usage_caps.<kind>` for the request's `app_key`. An entitlement
/// that names no cap for the kind is **unlimited** — never a silent zero — and an absent
/// entitlement row is not a zero either (the licence gate owns that refusal).
///
/// The count is the period's `usage_event` rows for the tenant and kind (calendar month, UTC);
/// model units stay in `inference_call` and are never counted. The refusal precedes the handler,
/// any network call and any `usage_event` write, exactly as the spend budget does.
async fn enforce_usage_quota(
    pool: &PgPool,
    tenant: TenantId,
    request: &InvokeRequest,
) -> Result<(), ActionError> {
    let kind = match request.action.as_str() {
        "tools.call" => store::usage::TOOL_CALL,
        _ if request
            .usage
            .as_ref()
            .and_then(|usage| usage.conversation_turn_id)
            .is_some() =>
        {
            store::usage::TURN
        }
        _ => return Ok(()),
    };
    enforce_usage_quota_for(pool, tenant, &request.app_key, kind).await
}

/// The tenant-wide usage quota for one metered kind (conveyor#2443 P2), callable outside
/// [`invoke`].
///
/// The turn route writes the `conversation_turn` row (and its `usage_event`) through
/// `conversation_turn` append, which returns before [`invoke`] ever runs — so a refused turn would
/// still be charged unless the route checks the cap FIRST. Both the sync turn and the
/// `?mode=async` acceptance call this before their append, sharing the exact count below (never a
/// duplicated count).
///
/// The cap is the tenant's synced licence entitlement: `app_licence.raw.usage_caps.<kind>` for
/// `app_key`. An entitlement that names no cap for the kind is **unlimited** — never a silent
/// zero — and an absent entitlement row is not a zero either (the licence gate owns that refusal).
/// The count is the period's `usage_event` rows for the tenant and kind (calendar month, UTC);
/// model units stay in `inference_call` and are never counted. A unit at or over the cap is
/// refused with `429 usage_quota_exceeded` before the caller writes anything.
pub async fn enforce_usage_quota_for(
    pool: &PgPool,
    tenant: TenantId,
    app_key: &str,
    kind: &str,
) -> Result<(), ActionError> {
    let entitlement = store::licence::get(pool, tenant, app_key)
        .await
        .map_err(|error| {
            tracing::error!(%error, "read the tenant's usage entitlement");
            ActionError::internal()
        })?;
    let Some(cap) = entitlement
        .as_ref()
        .and_then(|row| store::licence::usage_cap(row, kind))
    else {
        return Ok(());
    };
    let mut tx = store::begin_scoped_read_only(pool, tenant)
        .await
        .map_err(|error| {
            tracing::error!(%error, "scope the tenant's usage count");
            ActionError::internal()
        })?;
    let used = store::usage::count_period_tx(&mut tx, tenant, kind).await;
    let _ = tx.rollback().await;
    let used = used.map_err(|error| {
        tracing::error!(%error, %kind, "count the tenant's usage");
        ActionError::internal()
    })?;
    if used >= cap {
        return Err(usage_quota_exceeded(format!(
            "the tenant has {used} {kind} events in the calendar month (UTC) against its \
             licence cap of {cap}; the call was refused before dispatch"
        )));
    }
    Ok(())
}

/// The run-level inference pre-call gate (#526; SPEC_V2 §7.5, §11.3 step 2).
///
/// A `captures_usage` action dispatches a billable model call. The broker's spend gate covers a
/// `spend`-class tool, but a run also reaches a capturing action directly — a workflow node, a
/// process step, the capped agent loop — so the ceiling is enforced here too, before the handler
/// runs and before any network call.
///
/// The budget is the same resolution the broker uses: [`store::inference::run_budget_tx`] reads
/// the job release's `anatomy.limits.cost_budget_usd`, the binding's `meta.limits` override and a
/// lower `run.inputs.limits`, and derives the recorded spend from the same ledgers (each call
/// counted once). A run with no declared budget is refused, never treated as unlimited (D45: a
/// spend call needs a budget).
///
/// A `run_id` that names no row in this tenant is **not** gated: `usage.run_id` is resolved by
/// the engine (the broker checks the `tools.call` body's run id before copying it here),
/// `inference_call`'s join keys are deliberately not FKs, and a dangling attribution has no run
/// whose ceiling could be read. Refusing there would turn an accounting fixture into a false
/// refusal without closing any caller-controlled path.
async fn enforce_run_budget(
    pool: &PgPool,
    registry: &Registry,
    tenant: TenantId,
    run_id: Uuid,
) -> Result<(), ActionError> {
    let captured: Vec<String> = registry
        .iter()
        .filter(|spec| spec.captures_usage)
        .map(|spec| spec.name.to_string())
        .collect();
    let mut tx = store::begin_scoped_read_only(pool, tenant)
        .await
        .map_err(|error| {
            tracing::error!(%error, run = %run_id, "scope the run's budget read");
            ActionError::internal()
        })?;
    let budget = store::inference::run_budget_tx(&mut tx, tenant, run_id, &captured).await;
    let campaign_budgets =
        store::campaign_budget::run_campaign_budgets_tx(&mut tx, tenant, run_id, &captured).await;
    let _ = tx.rollback().await;
    let budget = match budget {
        Ok(budget) => budget,
        Err(store::inference::InferenceStoreError::Database(sqlx::Error::RowNotFound)) => {
            return Ok(());
        }
        Err(error) => {
            tracing::error!(%error, run = %run_id, "read the run's spend budget");
            return Err(ActionError::internal());
        }
    };
    let campaign_budgets = campaign_budgets.map_err(|error| {
        tracing::error!(%error, run = %run_id, "read the run's campaign spend budget");
        ActionError::internal()
    })?;
    let Some(limit) = budget.limit_usd else {
        return Err(budget_exceeded(format!(
            "run {run_id} has no spend budget: declare `limits.cost_budget_usd` on the job \
             release, the job binding's meta or the run's inputs before a model-calling action \
             may run"
        )));
    };
    if budget.spent_usd >= limit {
        return Err(budget_exceeded(format!(
            "run {run_id} has spent {} of its {limit} USD spend budget; the model call was \
             refused before dispatch",
            budget.spent_usd
        )));
    }
    // WP-CB: a campaign-programme budget tied to this run is enforced beside the run ceiling;
    // no budget row for the run's campaigns leaves the existing behaviour unchanged.
    for assessment in &campaign_budgets {
        if let Some(error) = campaign_budget_refusal(assessment) {
            return Err(error);
        }
    }
    Ok(())
}

/// The ceiling a run declares for itself in `inputs.limits.cost_budget_usd`, if any.
fn input_budget(inputs: &Value) -> Option<Decimal> {
    let raw = inputs.get("limits")?.get("cost_budget_usd")?;
    Decimal::try_from(raw.as_f64()?)
        .ok()
        .filter(|limit| *limit >= Decimal::ZERO)
}

/// Refuse to START a run on an `internal_agent` binding that declares no spend ceiling
/// (#526; SPEC_V2 §4.4, §7.5, D45).
///
/// The call-time gate below stops the first model call, but a run that can never legally spend
/// should not start at all: the refusal belongs at the start, naming the missing declaration and
/// both places it may be made — the binding's `meta.limits` / its release's `anatomy.limits`, or
/// this run's `inputs.limits`. A **procedure** binding is not gated: it may legitimately never
/// call a model, and a declared `cost_budget_usd: 0` is the honest way to say "never spend".
///
/// A binding that does not exist in this tenant is left to the caller's own resolution, which
/// produces the typed not-found before anything is written.
pub(crate) async fn ensure_binding_budget(
    conn: &mut sqlx::PgConnection,
    tenant: TenantId,
    binding_id: Uuid,
    inputs: &Value,
) -> Result<(), ActionError> {
    let binding = store::inference::binding_budget_tx(conn, tenant, binding_id)
        .await
        .map_err(|error| {
            tracing::error!(%error, binding = %binding_id, "read the binding's spend budget");
            ActionError::internal()
        })?;
    let Some(binding) = binding else {
        return Ok(());
    };
    if binding.executor_kind != "internal_agent"
        || binding.limit_usd.is_some()
        || input_budget(inputs).is_some()
    {
        return Ok(());
    }
    Err(ActionError::new(
        422,
        "budget_missing",
        format!(
            "the job binding {binding_id} declares no `limits.cost_budget_usd` and this run \
             declares none; an internal-agent run must declare its spend ceiling before it may \
             start"
        ),
    ))
}

/// Invoke one action.
/// What [`precheck`] resolves: the spec, the input with `_version` folded out, and the
/// precondition the call will use.
pub struct Prechecked {
    /// The registry entry the request names: the compiled spec, or the tenant's approved
    /// imported one.
    pub spec: crate::resolve::ResolvedAction,
    /// The input as the handler will see it.
    pub input: Value,
    /// The precondition from `If-Match` or `_version`, whichever named one.
    pub precondition: Option<Precondition>,
}

/// Everything an invocation must satisfy BEFORE any work starts (#579): the action exists, the
/// caller may call it, and the input satisfies the schema.
///
/// Split out of [`invoke`] so the async submit runs exactly these checks and nothing else. An
/// invalid input or a forbidden caller therefore fails the SUBMIT with the status the
/// synchronous call would have returned — the work is never queued and the caller never has to
/// poll to learn that its request was bad.
///
/// The input is moved out of `request` into the result, because a large one is expensive to hold
/// twice. `request.input` is `null` afterwards.
pub async fn precheck(
    pool: &PgPool,
    registry: &Registry,
    tenant: TenantId,
    request: &mut InvokeRequest,
) -> Result<Prechecked, ActionError> {
    let spec = resolve_action(pool, registry, tenant, &request.action).await?;
    if request.depth > MAX_DEPTH {
        return Err(ActionError::recursion(request.depth));
    }
    // T7 (#958): the nine cluster verbs are the `ops` toolkit's operations. They reach the
    // cluster only through the broker, under a run's binding — the binding supplies the
    // namespace and the broker writes the one `tool_call` ledger row. A direct HTTP/MCP caller,
    // and a copilot proposal executor (which carries the proposer's own authority), is refused
    // here, BEFORE the scope check and with the same typed code the broker's own dispatch action
    // uses, so no transport and no caller-supplied namespace is a second call path — and no
    // caller learns from a scope error that the lane might otherwise be open. Engine lanes
    // construct `Authority::Internal` and keep their authority; they are the broker itself and
    // the operator CLI.
    if crate::ops::is_cluster_destination(spec.name.as_ref())
        && !matches!(request.authority, Authority::Internal)
    {
        return Err(ActionError::new(
            403,
            "internal_action",
            format!(
                "{} is a cluster operation dispatched through tools.call under a run's binding; \
                 it is not directly callable",
                spec.name
            ),
        ));
    }
    // T13 (#3133): the 28 coding_jobs.*, coding_workspaces.* and coding_github.call actions are
    // the broker's declared External destinations. A direct HTTP/MCP caller, or any caller with
    // a run usage context invoking outside `tools.call`, is refused here with the same typed
    // code before any scope check, backend request or ledger row. The broker dispatches them
    // with Authority::Internal under the run's binding and records the one `tool_call` row.
    if crate::integrations::external::is_coding_destination(spec.name.as_ref())
        && !matches!(request.authority, Authority::Internal)
    {
        return Err(ActionError::new(
            403,
            "internal_action",
            format!(
                "{} is a coding destination dispatched through tools.call under a run's binding; \
                 it is not directly callable",
                spec.name
            ),
        ));
    }
    // The authority, not the credential's role, decides what a machine may call (S06d).
    // `actor_kind` is derived by each transport from the authenticated principal's
    // `app_user.kind`, so it cannot be self-asserted by an input document; the role lane
    // additionally refuses any machine principal that reaches it, which is the fail-closed
    // guard for a transport that forgot to attach its channel.
    let permitted = match &request.authority {
        Authority::Channel(authority) => {
            !spec.machine_forbidden() && crate::channel::allows(authority, &spec.name)
        }
        Authority::Role | Authority::Surface(_) => {
            request.actor_kind == "user" && spec.permits_with(request.role, &request.policy)
        }
        Authority::Internal => spec.permits_with(request.role, &request.policy),
    };
    if !permitted {
        // #3329 (ARMP4.2): a machine-channel refusal names the channel kind and the missing
        // action grant, or the person-only floor when `machine_forbidden` closed the action.
        // The refusal still happens here, before any handler runs and writes nothing.
        return Err(match &request.authority {
            Authority::Channel(_) if spec.machine_forbidden() => {
                ActionError::machine_channel_person_only(&spec.name)
            }
            Authority::Channel(authority) => {
                ActionError::channel_action_not_granted(authority.kind(), &spec.name)
            }
            Authority::Role | Authority::Surface(_) | Authority::Internal => {
                ActionError::forbidden(&spec.name)
            }
        });
    }
    if spec.kind == ActionKind::Workflow {
        return Err(ActionError::workflow(&spec.name));
    }

    // T20 U2 (#1136, SPEC_V2 §4.7): the caller's active seat refines the authority the scope
    // check just granted. A position grant may withhold what the meta-role allows; it may never
    // add what the meta-role or the compiled scope withholds — those checks stay the floor. The
    // step runs on every lane: a seat's holder is a principal, human or agent (§4.7), so a
    // channel or run-bound caller that holds a seat is refined by it too. A caller with no active
    // seat takes exactly the existing path (P1.4).
    enforce_seat_authority(pool, tenant, request, &spec).await?;

    // #526: the run-level inference pre-call gate. A capturing action buys a billable model call,
    // so the run it belongs to must admit it before the handler or the destination is reached.
    // It runs before the input is parsed (the broker's order: budget, then validate) and before
    // the broker dispatch, so neither a refused call nor a tool that would reach one is charged.
    // `precheck` owns it because both callers — the sync invoke and the async submit — must refuse
    // a spend before any work starts.
    if spec.captures_usage
        && let Some(run_id) = request.usage.as_ref().and_then(|usage| usage.run_id)
    {
        enforce_run_budget(pool, registry, tenant, run_id).await?;
    }

    // #2443 P2: the tenant-wide usage quota, beside the run's spend budget and before the input is
    // parsed. A tool call or a turn is metered against the tenant's per-kind licence cap for the
    // calendar month (UTC); a unit that would exceed it is refused before the handler, any
    // network call and any `usage_event` write. An entitlement that names no cap is unlimited.
    enforce_usage_quota(pool, tenant, request).await?;

    // #526 (finding v1-w1b-5): the tenant's meta-role authority, resolved through the run's job
    // binding (§6.7). This is the enforcement half of `store::job_authority::enforce_run_tx`: a
    // binding narrows the tenant matrix and can never widen it (§4.4), so a delivery binding
    // calling `coach.remedy` or `projects.baseline` is refused unless the tenant granted it or
    // the binding's own `meta.authority` names the action. It runs before the input is parsed
    // and before any handler transaction opens, so a refusal writes nothing.
    //
    // A `run_id` that names no row in this tenant is **not** gated: the same rule as the budget
    // gate above — the engine's attribution may dangle, and a dangling id has no run (and so no
    // binding meta-role) whose authority could be read.
    if let Some(run_id) = request.usage.as_ref().and_then(|usage| usage.run_id) {
        let mut tx = store::begin_scoped_read_only(pool, tenant)
            .await
            .map_err(|error| {
                tracing::error!(%error, run = %run_id, "scope the run's job authority read");
                ActionError::internal()
            })?;
        // #2377: "above write" is the *capability-governed* above-write cell. An action no
        // capability covers keeps the prior-release fallback; the dial governs capabilities, and
        // flipping the fallback for every spend action would refuse the engine's own
        // `inference.chat` on every run whose capability declares no patterns.
        let governed = match store::capability::resolve_action_tx(&mut tx, tenant, &spec.name).await
        {
            Ok(resolved) => resolved.is_some(),
            Err(error) => {
                tracing::error!(%error, action = %spec.name, "read the action's capability coverage");
                return Err(ActionError::internal());
            }
        };
        let above_write = spec.effect.rank() > crate::spec::Effect::Write.rank() && governed;
        let authority =
            store::job_authority::enforce_run_tx(&mut tx, tenant, run_id, &spec.name, above_write)
                .await;
        let _ = tx.rollback().await;
        match authority {
            Ok(()) | Err(store::job_authority::JobAuthorityError::RunNotFound { .. }) => {}
            Err(store::job_authority::JobAuthorityError::Forbidden { meta_role, action }) => {
                return Err(ActionError::new(
                    403,
                    "job_authority_forbidden",
                    format!(
                        "SPEC_V2 §6.7: the run's job binding resolves meta-role \
                         {meta_role:?}, which the tenant has not granted {action}; the tenant \
                         must grant it before this action may run"
                    ),
                ));
            }
            Err(store::job_authority::JobAuthorityError::Database(error)) => {
                tracing::error!(%error, run = %run_id, "read the run's job authority");
                return Err(ActionError::internal());
            }
        }
    }

    // #2377: the run-capability coverage guard. A run that names a capability may invoke only the
    // actions that capability's `action_patterns` cover. Like the job-authority block above, a
    // `run_id` that names no row is not gated: a dangling attribution has no capability to read.
    // This runs before the input is parsed and before any handler transaction opens, so a refusal
    // writes nothing.
    if let Some(run_id) = request.usage.as_ref().and_then(|usage| usage.run_id) {
        let mut tx = store::begin_scoped_read_only(pool, tenant)
            .await
            .map_err(|error| {
                tracing::error!(%error, run = %run_id, "scope the run's capability coverage read");
                ActionError::internal()
            })?;
        let mut refusal = None;
        match store::run::get_run_context_tx(&mut tx, tenant, run_id).await {
            Ok(Some(context)) => {
                if let Some(capability_id) = context.capability_id {
                    match store::capability::capability_patterns_tx(&mut tx, tenant, capability_id)
                        .await
                    {
                        Ok(patterns) => {
                            // An empty pattern list is an undeclared capability (the legacy
                            // tests and the pre-dial agents): it does not gate its run.
                            if !patterns.is_empty()
                                && store::capability::best_pattern(&patterns, spec.name.as_ref())
                                    .is_none()
                            {
                                refusal = Some(ActionError::new(
                                    403,
                                    "capability_out_of_coverage",
                                    format!(
                                        "capability {capability_id} does not cover {}; the run \
                                         may not invoke an action outside its capability's \
                                         action patterns",
                                        spec.name
                                    ),
                                ));
                            }
                        }
                        Err(error) => {
                            tracing::error!(%error, run = %run_id, capability = %capability_id, "read the capability's action patterns");
                            refusal = Some(ActionError::internal());
                        }
                    }
                }
            }
            Ok(None) => {}
            Err(error) => {
                tracing::error!(%error, run = %run_id, "read the run's capability coverage");
                refusal = Some(ActionError::internal());
            }
        }
        let _ = tx.rollback().await;
        if let Some(error) = refusal {
            return Err(error);
        }
    }

    // #2377 P5b: the tenant halt gate. A halted tenant refuses every effect above `read` before
    // the input is parsed and before any handler transaction opens, so a refusal writes nothing.
    // Reads stay open so the halt can be inspected, and `authority.halt_set` stays open so the
    // halt can be released.
    if spec.effect.rank() > crate::spec::Effect::Read.rank()
        && spec.name.as_str() != "authority.halt_set"
    {
        let mut tx = store::begin_scoped_read_only(pool, tenant)
            .await
            .map_err(|error| {
                tracing::error!(%error, "scope the tenant halt read");
                ActionError::internal()
            })?;
        let halt = store::halt::get_halt_tx(&mut tx, tenant).await;
        let _ = tx.rollback().await;
        match halt {
            Ok(Some(row)) => {
                return Err(ActionError::new(
                    409,
                    "tenant_halted",
                    format!("the tenant is halted: {}", row.reason),
                ));
            }
            Ok(None) => {}
            Err(error) => {
                tracing::error!(%error, "read the tenant halt");
                return Err(ActionError::internal());
            }
        }
    }

    // D91 / S4.2 (conversation surface): the scope autonomy ceiling gate. The strictest of the
    // `capability_autonomy` ceiling and the programme/project `autonomy_ceiling` dials governs
    // side-effecting calls on a run or conversation turn: `off` refuses, `assist | approval`
    // require an approved proposal/approval, `automatic` proceeds. No ceiling set anywhere is the
    // unchanged prior behaviour. It runs before the input is parsed and before any handler
    // transaction opens, so a refusal writes nothing.
    enforce_autonomy_ceiling(pool, tenant, request, &spec).await?;

    // #526: the run-level inference pre-call gate. A capturing action buys a billable model call,
    // so the run it belongs to must admit it before the input is parsed (the broker's order:
    // budget, then validate) and before any handler or destination is reached.
    if spec.captures_usage
        && let Some(run_id) = request.usage.as_ref().and_then(|usage| usage.run_id)
    {
        enforce_run_budget(pool, registry, tenant, run_id).await?;
    }

    // WP-CB: a spend-effect call that does not capture usage still checks any campaign-programme
    // budget tied to its run before dispatch. No campaign budget leaves the existing behaviour.
    if matches!(spec.effect, crate::spec::Effect::Spend)
        && !spec.captures_usage
        && let Some(run_id) = request.usage.as_ref().and_then(|usage| usage.run_id)
    {
        enforce_campaign_budget(pool, registry, tenant, run_id).await?;
    }

    // The reserved `_version` member is stripped BEFORE validation (CONTRACT §6); the
    // header, when present, has already been folded into `precondition` by the route. A
    // JSON number is a row version; a JSON string is an opaque ETag (a table with no
    // `version` column). Anything else is not a precondition at all.
    // `check_usable` first refuses a value that cannot be the type the action declares.
    crate::precondition::check_usable(
        &spec.name,
        &spec.input,
        request.input.get(crate::precondition::MEMBER),
        request.precondition.as_ref(),
    )?;
    let mut input = request.input.take();
    let mut precondition = request.precondition.clone();
    if let Some(object) = input.as_object_mut()
        && let Some(raw) = object.remove("_version")
    {
        let from_body = match raw {
            Value::Number(_) => raw.as_i64().map(Precondition::Version),
            Value::String(text) => Some(Precondition::Tag(text)),
            _ => None,
        };
        if precondition.is_some() && from_body.is_some() && precondition != from_body {
            return Err(ActionError::new(
                400,
                "bad_request",
                "If-Match and _version name different preconditions",
            ));
        }
        precondition = precondition.or(from_body);
    }

    let field_errors = validate_request(tenant, &spec.input, &input)?;
    if !field_errors.is_empty() {
        if spec.name.starts_with("service_endpoint.") {
            return Err(contract_schema_refusal(field_errors));
        }
        return Err(ActionError::invalid_input(field_errors));
    }

    // v1-p6-5: `internal_coach` is the engine's own marker — "this move is made while an
    // interruption that already exists is being handled" — and it suppresses the §6.2 flow
    // observation. A caller may never name it: `Authority::Internal` is constructed only by
    // engine code (`Authority::of` yields Role/Channel for every transport), and the coach's own
    // move calls the handler directly. The member is absent from the served schema.
    if spec.name == "cards.move"
        && !matches!(request.authority, Authority::Internal)
        && input.get("internal_coach").is_some()
    {
        return Err(ActionError::new(
            422,
            "engine_only_input",
            "internal_coach is the engine's marker for a move made while handling an existing \
             interruption; a caller cannot name it",
        ));
    }
    Ok(Prechecked {
        spec,
        input,
        precondition,
    })
}

/// The target scope an action's raw input names, when it names one (T20 U2, #1136).
///
/// The reading is deliberately best-effort: the seat step is a refinement, so an input that
/// names no scope (or a kind outside the position vocabulary) resolves no seat and the call
/// takes the existing path. The precedence follows the narrowest row the action touches.
fn target_scope_of(input: &Value) -> Option<store::positions::ChartScope> {
    let object = input.as_object()?;
    let id_of = |key: &str| {
        object
            .get(key)
            .and_then(Value::as_str)
            .and_then(|text| Uuid::parse_str(text).ok())
    };
    let scope = |kind: &str, id: Uuid| store::positions::ChartScope {
        scope_kind: kind.to_owned(),
        scope_id: Some(id),
    };
    if let Some(id) = id_of("work_package_id").or_else(|| id_of("wbs_node_id")) {
        return Some(scope("work_package", id));
    }
    if let Some(id) = id_of("project_id") {
        return Some(scope("project", id));
    }
    if let Some(id) = id_of("capability_id") {
        return Some(scope("capability", id));
    }
    if let Some(id) = id_of("programme_id") {
        return Some(scope("programme", id));
    }
    if let Some(id) = id_of("department_id") {
        return Some(scope("department", id));
    }
    let kind = object.get("scope_kind").and_then(Value::as_str)?;
    if !matches!(
        kind,
        "department" | "programme" | "project" | "work_package" | "capability"
    ) {
        return None;
    }
    id_of("scope_id").map(|id| scope(kind, id))
}

/// The §4.7 seat step: resolve the caller's active seat, its grant and the seat job's meta-role
/// default.
///
/// The decision class the gate asks for is the action's **declared effect** (`read | write |
/// spend | destructive`): it is intrinsic to the spec, so every action has exactly one. A grant
/// written at a domain class (`approve`) governs that class's escalations, not this gate — the
/// two vocabularies are deliberately separate.
///
/// Refusals: a withheld row (or an action above the grant's `max_effect` ceiling) is
/// `403 authority_withheld`; a vacant seat is `409 position_vacant`; a seat job whose meta-role
/// does not allow the action is `403 job_authority_forbidden`. No active seat means no new
/// refusal at all — the regression pin P1.4 — and the scope check in [`precheck`] stays the
/// floor, so a grant can never add beyond the compiled role. The step runs for every lane: a
/// seat's holder is a principal, human or agent (§4.7), and a machine caller that holds a seat
/// is refined by it as well.
async fn enforce_seat_authority(
    pool: &PgPool,
    tenant: TenantId,
    request: &InvokeRequest,
    spec: &crate::resolve::ResolvedAction,
) -> Result<(), ActionError> {
    let decision_class = spec.effect.as_str();
    let scope = target_scope_of(&request.input);
    let mut tx = store::begin_scoped_read_only(pool, tenant)
        .await
        .map_err(|error| {
            tracing::error!(%error, "scope the caller's seat read");
            ActionError::internal()
        })?;
    let seat = match store::positions::active_seat_tx(
        &mut tx,
        tenant,
        request.actor_id,
        decision_class,
        scope.as_ref(),
    )
    .await
    {
        Ok(Some(seat)) => seat,
        Ok(None) => {
            let _ = tx.rollback().await;
            return Ok(());
        }
        Err(error) => {
            let _ = tx.rollback().await;
            tracing::error!(%error, "resolve the caller's seat");
            return Err(ActionError::internal());
        }
    };
    let grant = store::positions::position_decision_grant_tx(
        &mut tx,
        tenant,
        seat,
        &spec.name,
        decision_class,
    )
    .await;
    let family = store::positions::position_job_family_tx(&mut tx, tenant, seat).await;
    let family = match family {
        Ok(family) => family,
        Err(error) => {
            let _ = tx.rollback().await;
            tracing::error!(%error, seat = %seat, "read the seat's job family");
            return Err(ActionError::internal());
        }
    };
    let meta_default = match family.as_deref() {
        Some(role) => Some(
            store::job_authority::effective(
                &mut tx,
                tenant,
                role,
                &spec.name,
                spec.effect.rank() > crate::spec::Effect::Write.rank(),
            )
            .await,
        ),
        None => None,
    };
    let _ = tx.rollback().await;
    let grant = match grant {
        Ok(grant) => grant,
        Err(store::positions::PositionStoreError::Vacant) => {
            return Err(ActionError::new(
                409,
                "position_vacant",
                format!(
                    "SPEC_V2 §4.7: seat {seat} has no holder and cannot decide {}",
                    spec.name
                ),
            ));
        }
        Err(error) => {
            tracing::error!(%error, seat = %seat, "read the caller's seat decision");
            return Err(ActionError::internal());
        }
    };
    match grant.decision {
        store::positions::PositionDecision::Withheld => {
            return Err(ActionError::new(
                403,
                "authority_withheld",
                format!(
                    "SPEC_V2 §4.7: seat {seat} withholds {} at decision class {decision_class}",
                    spec.name
                ),
            ));
        }
        store::positions::PositionDecision::NoGrant => {}
        store::positions::PositionDecision::Granted { .. } => {
            if let Some(ceiling) = grant.max_effect.as_deref() {
                let ceiling = Effect::parse(ceiling).ok_or_else(|| {
                    tracing::error!(
                        ceiling,
                        seat = %seat,
                        "the grant names an unknown effect ceiling"
                    );
                    ActionError::internal()
                })?;
                if spec.effect.rank() > ceiling.rank() {
                    return Err(ActionError::new(
                        403,
                        "authority_withheld",
                        format!(
                            "SPEC_V2 §4.7: seat {seat}'s grant for {} carries ceiling {}, below \
                             the action's effect {decision_class}",
                            spec.name,
                            ceiling.as_str()
                        ),
                    ));
                }
            }
        }
    }
    if let Some(result) = meta_default {
        match result {
            Ok(true) => {}
            Ok(false) => {
                return Err(ActionError::new(
                    403,
                    "job_authority_forbidden",
                    format!(
                        "SPEC_V2 §6.7: the seat's job meta-role {:?} is not granted {}",
                        family.unwrap_or_default(),
                        spec.name
                    ),
                ));
            }
            Err(error) => {
                tracing::error!(%error, seat = %seat, "read the seat's job meta-role authority");
                return Err(ActionError::internal());
            }
        }
    }
    Ok(())
}

// ── D91 / S4.2: the scope autonomy ceiling gate ─────────────────────────────────────────────

/// The model calls that drive a turn or an agent run. They declare `effect = write` only because
/// they are outbound billable POSTs — they are the loop's own mechanism, not a domain write, so
/// an autonomy ceiling never blocks them (otherwise `off` would silence reads and `assist` would
/// turn the model call itself into a proposal).
const AUTONOMY_EXEMPT_ACTIONS: [&str; 2] = ["completions.create", "inference.chat"];

/// Whether `name` is exempt from the autonomy ceiling at the invocation gate: the model-call
/// loop actions and `authority.halt_set` (halting the tenant must never be blocked by a ceiling).
///
/// The copilot turn loop uses the same predicate so a proposal is never manufactured for an
/// exempt action and the two exemption lists cannot drift.
pub fn autonomy_exempt_action(name: &str) -> bool {
    AUTONOMY_EXEMPT_ACTIONS.contains(&name) || name == "authority.halt_set"
}

/// The scope an invocation belongs to, for the autonomy-ceiling gate.
struct AutonomyScope {
    capability_id: Option<Uuid>,
    programme_id: Option<Uuid>,
    project_id: Option<Uuid>,
}

/// Fill `scope` from one conversation's subject, project and (when bound) seat.
///
/// Every read fails closed: a database error is an internal error, never a silently empty
/// scope (which would read as "no ceiling set" and let the write through). A seat error that
/// is not a database failure (`seat_not_found`, `seat_not_bound`, ...) contributes no seat
/// scope; the conversation's own subject and project still govern.
async fn scope_from_conversation(
    conn: &mut sqlx::PgConnection,
    tenant: TenantId,
    conversation: &store::copilot::Conversation,
    scope: &mut AutonomyScope,
) -> Result<(), ActionError> {
    scope.project_id = conversation.project_id;
    match conversation.subject_kind.as_deref() {
        Some("programme") => {
            scope.programme_id = conversation.subject_id;
        }
        Some("project") => {
            if conversation.subject_id.is_some() {
                scope.project_id = conversation.subject_id;
            }
        }
        Some("card") => {
            if let Some(card_id) = conversation.subject_id {
                let project: Option<Uuid> = sqlx::query_scalar(
                    "SELECT b.project_id FROM card c \
                       JOIN board b ON b.tenant_id = c.tenant_id AND b.id = c.board_id \
                      WHERE c.tenant_id = $1 AND c.id = $2",
                )
                .bind(tenant.as_uuid())
                .bind(card_id)
                .fetch_optional(&mut *conn)
                .await
                .map_err(|error| {
                    tracing::error!(%error, card = %card_id, "read the card's project for the autonomy scope");
                    ActionError::internal()
                })?;
                if project.is_some() {
                    scope.project_id = project;
                }
            }
        }
        Some("project_request") => {
            if let Some(request_id) = conversation.subject_id {
                let row: Option<(Option<String>, Option<Uuid>, Option<Uuid>)> = sqlx::query_as(
                    "SELECT scope_kind, scope_id, project_id FROM project_request \
                      WHERE tenant_id = $1 AND id = $2",
                )
                .bind(tenant.as_uuid())
                .bind(request_id)
                .fetch_optional(&mut *conn)
                .await
                .map_err(|error| {
                    tracing::error!(%error, request = %request_id, "read the project request for the autonomy scope");
                    ActionError::internal()
                })?;
                if let Some((kind, scope_id, project_id)) = row {
                    if project_id.is_some() {
                        scope.project_id = project_id;
                    }
                    match (kind.as_deref(), scope_id) {
                        (Some("programme"), Some(id)) => scope.programme_id = Some(id),
                        (Some("project"), Some(id)) => scope.project_id = Some(id),
                        _ => {}
                    }
                }
            }
        }
        _ => {}
    }
    // A seat conversation carries the seat's capability and scope; only fill what the
    // conversation itself did not already name. Every seat-resolution failure fails closed: a
    // database error is an internal error and an unresolvable seat (unbound, non-conversational,
    // ambiguous) is refused, never read as "no ceiling set".
    if let Some(position_id) = conversation.position_id {
        match store::copilot::resolve_conversation_seat_tx(&mut *conn, tenant, position_id).await {
            Ok(seat) => {
                scope.capability_id = seat.capability_id.or(Some(seat.agent_capability_id));
                match seat.scope.kind.as_str() {
                    "programme" if scope.programme_id.is_none() => {
                        scope.programme_id = seat.scope.id;
                    }
                    "project" if scope.project_id.is_none() => scope.project_id = seat.scope.id,
                    _ => {}
                }
            }
            Err(store::copilot::SeatError::Database(error)) => {
                tracing::error!(%error, position = %position_id, "read the conversation seat for the autonomy scope");
                return Err(ActionError::internal());
            }
            Err(other) => {
                tracing::warn!(error = %other, position = %position_id, "conversation seat did not resolve for the autonomy scope");
                return Err(ActionError::new(
                    403,
                    "seat_unresolved",
                    format!("the conversation seat could not be resolved: {other}"),
                ));
            }
        }
    }
    Ok(())
}

/// Derive the capability/programme/project an attributed invocation belongs to.
///
/// A run-attributed call (`usage.run_id`) carries the run's `capability_id` and `project_id`.
/// A conversation-turn call (`usage.conversation_turn_id`: a copilot seat turn, or a proposal's
/// execution) resolves through the turn's conversation. Anything unresolvable — a dangling
/// run/turn, a direct HTTP/MCP call with no usage — returns an empty scope, which the gate treats
/// as "unset" (today's behaviour unchanged).
async fn resolve_autonomy_scope(
    pool: &PgPool,
    tenant: TenantId,
    usage: Option<&UsageContext>,
) -> Result<AutonomyScope, ActionError> {
    let mut scope = AutonomyScope {
        capability_id: None,
        programme_id: None,
        project_id: None,
    };
    let Some(usage) = usage else {
        return Ok(scope);
    };
    if usage.run_id.is_none() && usage.conversation_turn_id.is_none() {
        return Ok(scope);
    }
    let mut tx = store::begin_scoped_read_only(pool, tenant)
        .await
        .map_err(|error| {
            tracing::error!(%error, "scope the autonomy invocation-scope read");
            ActionError::internal()
        })?;
    if let Some(run_id) = usage.run_id {
        match store::run::get_run_context_tx(&mut tx, tenant, run_id).await {
            Ok(Some(run)) => {
                scope.capability_id = run.capability_id;
                scope.project_id = Some(run.project_id);
            }
            Ok(None) => {}
            Err(error) => {
                let _ = tx.rollback().await;
                tracing::error!(%error, run = %run_id, "read the run's autonomy scope");
                return Err(ActionError::internal());
            }
        }
    } else if let Some(turn_id) = usage.conversation_turn_id {
        let turn = match store::copilot::turn(&mut tx, tenant, turn_id).await {
            Ok(turn) => turn,
            Err(error) => {
                let _ = tx.rollback().await;
                tracing::error!(%error, turn = %turn_id, "read the conversation turn's autonomy scope");
                return Err(ActionError::internal());
            }
        };
        if let Some(turn) = turn {
            let conversation = match store::copilot::conversation(
                &mut tx,
                tenant,
                turn.conversation_id,
            )
            .await
            {
                Ok(conversation) => conversation,
                Err(error) => {
                    let _ = tx.rollback().await;
                    tracing::error!(%error, turn = %turn_id, "read the turn's conversation for the autonomy scope");
                    return Err(ActionError::internal());
                }
            };
            if let Some(conversation) = conversation
                && let Err(error) =
                    scope_from_conversation(&mut tx, tenant, &conversation, &mut scope).await
            {
                let _ = tx.rollback().await;
                return Err(error);
            }
        }
    }
    let _ = tx.rollback().await;
    Ok(scope)
}

/// The effective autonomy ceiling for one invocation attribution (`UsageContext`), when a scope
/// resolves and any ceiling is set. `None` means no ceiling is set anywhere for that scope.
pub async fn effective_ceiling_for_usage(
    pool: &PgPool,
    tenant: TenantId,
    usage: Option<&UsageContext>,
) -> Result<Option<store::autonomy::AutonomyCeiling>, ActionError> {
    let scope = resolve_autonomy_scope(pool, tenant, usage).await?;
    if scope.capability_id.is_none() && scope.programme_id.is_none() && scope.project_id.is_none() {
        return Ok(None);
    }
    let mut tx = store::begin_scoped_read_only(pool, tenant)
        .await
        .map_err(|error| {
            tracing::error!(%error, "scope the autonomy ceiling read");
            ActionError::internal()
        })?;
    let ceiling = store::autonomy::effective_ceiling_tx(
        &mut tx,
        tenant,
        scope.capability_id,
        scope.programme_id,
        scope.project_id,
    )
    .await;
    let _ = tx.rollback().await;
    ceiling.map_err(|error| {
        tracing::error!(%error, "read the effective autonomy ceiling");
        ActionError::internal()
    })
}

/// The effective autonomy ceiling for a conversation's scope (its subject, project and seat),
/// when any ceiling is set. The copilot proposal gate asks the same question as the invoke gate
/// so a write under `assist | approval` becomes a proposal through the existing proposal path.
pub async fn effective_ceiling_for_conversation(
    pool: &PgPool,
    tenant: TenantId,
    conversation_id: Uuid,
) -> Result<Option<store::autonomy::AutonomyCeiling>, ActionError> {
    let mut tx = store::begin_scoped_read_only(pool, tenant)
        .await
        .map_err(|error| {
            tracing::error!(%error, "scope the conversation autonomy read");
            ActionError::internal()
        })?;
    let conversation = match store::copilot::conversation(&mut tx, tenant, conversation_id).await {
        Ok(conversation) => conversation,
        Err(error) => {
            let _ = tx.rollback().await;
            tracing::error!(%error, "read the conversation for its autonomy ceiling");
            return Err(ActionError::internal());
        }
    };
    let Some(conversation) = conversation else {
        let _ = tx.rollback().await;
        return Ok(None);
    };
    let mut scope = AutonomyScope {
        capability_id: None,
        programme_id: None,
        project_id: None,
    };
    if let Err(error) = scope_from_conversation(&mut tx, tenant, &conversation, &mut scope).await {
        let _ = tx.rollback().await;
        return Err(error);
    }
    let ceiling = store::autonomy::effective_ceiling_tx(
        &mut tx,
        tenant,
        scope.capability_id,
        scope.programme_id,
        scope.project_id,
    )
    .await;
    let _ = tx.rollback().await;
    ceiling.map_err(|error| {
        tracing::error!(%error, "read the effective autonomy ceiling");
        ActionError::internal()
    })
}

/// The autonomy-ceiling gate for run- and conversation-attributed invocations (D91, S4.2).
///
/// The effective level is the strictest set ceiling across `capability_autonomy`, the programme
/// and the project (`store::autonomy::effective_ceiling_tx`). `None` — nothing set anywhere — is
/// today's behaviour: no refusal and no new approval requirement. Only side-effecting calls
/// (`effect` above `read`) are gated; the model calls driving a turn/run are exempt. Reads stay
/// open at every level.
async fn enforce_autonomy_ceiling(
    pool: &PgPool,
    tenant: TenantId,
    request: &InvokeRequest,
    spec: &crate::resolve::ResolvedAction,
) -> Result<(), ActionError> {
    // `authority.halt_set` is the tenant's safety stop: like the halt gate, the autonomy
    // ceiling never blocks halting.
    if spec.effect.rank() <= Effect::Read.rank() || autonomy_exempt_action(spec.name.as_str()) {
        return Ok(());
    }
    let Some(level) = effective_ceiling_for_usage(pool, tenant, request.usage.as_ref()).await?
    else {
        // No ceiling set anywhere: unchanged behaviour.
        return Ok(());
    };
    match level {
        store::autonomy::AutonomyCeiling::Automatic => Ok(()),
        store::autonomy::AutonomyCeiling::Off => Err(ActionError::new(
            403,
            "autonomy_ceiling",
            format!(
                "{} is a {} effect; the scope's effective autonomy ceiling is off, so no write \
                 effect is permitted (reads stay open)",
                spec.name,
                spec.effect.as_str()
            ),
        )),
        store::autonomy::AutonomyCeiling::Assist | store::autonomy::AutonomyCeiling::Approval => {
            require_approval_under_ceiling(pool, tenant, request, spec, level).await
        }
    }
}

/// Apply the `assist` and `approval` ceilings: the call must name an approved approval for this
/// action — the existing approval/proposal row (a copilot proposal is `kind = 'copilot.action'`,
/// `gate = <action>`). `assist` accepts any approved approval naming the action; `approval`
/// additionally requires it to meet the tenant policy's quorum floor (dual control), exactly as
/// `require_approval_tx` does, and an action declaring a canonical target binds the approval to
/// that target. An agent role's decision is that approval only while its setting stands.
async fn require_approval_under_ceiling(
    pool: &PgPool,
    tenant: TenantId,
    request: &InvokeRequest,
    spec: &crate::resolve::ResolvedAction,
    level: store::autonomy::AutonomyCeiling,
) -> Result<(), ActionError> {
    let Some(approval_id) = request.approval_id else {
        return Err(ActionError::new(
            403,
            "approval_required",
            format!(
                "{} is a {} effect; the scope's autonomy ceiling is {} — an approved approval \
                 (the proposal path's decided gate) must be named in approval_id",
                spec.name,
                spec.effect.as_str(),
                level.as_str()
            ),
        ));
    };
    let mut tx = store::begin_scoped_read_only(pool, tenant)
        .await
        .map_err(|error| {
            tracing::error!(%error, action = %spec.name, "scope the autonomy approval read");
            ActionError::internal()
        })?;
    let record = match store::approval::get_approval_tx(&mut tx, tenant, approval_id).await {
        Ok(Some(record)) => record,
        Ok(None) => {
            let _ = tx.rollback().await;
            return Err(ActionError::new(
                403,
                "approval_not_found",
                format!("no approval {approval_id} in this tenant"),
            ));
        }
        Err(error) => {
            let _ = tx.rollback().await;
            tracing::error!(%error, action = %spec.name, "read the autonomy approval");
            return Err(ActionError::internal());
        }
    };
    if record.approval.status != conveyor_domain::ApprovalStatus::Approved {
        let _ = tx.rollback().await;
        return Err(ActionError::new(
            403,
            "approval_not_approved",
            format!(
                "approval {approval_id} is {}; only an approved gate authorises {} under the \
                 autonomy ceiling",
                record.approval.status.as_str(),
                spec.name
            ),
        ));
    }
    if record.approval.gate != spec.name {
        let _ = tx.rollback().await;
        return Err(ActionError::new(
            403,
            "approval_wrong_action",
            format!(
                "approval {approval_id} was opened for {:?}, not {}",
                record.approval.gate, spec.name
            ),
        ));
    }
    // An action that declares a canonical approval target binds the approval to that target, as
    // the destructive boundary does: an approval for another object authorises nothing.
    if let Some(compiled) = crate::registry().get(&spec.name)
        && let Some(target) = compiled.approval_target
    {
        let computed = (target.compute)(&request.input).map_err(|detail| {
            ActionError::invalid_input(vec![FieldError {
                field: "input".to_owned(),
                code: "invalid_value".to_owned(),
                detail: format!("this action declares no approval target for this input: {detail}"),
            }])
        })?;
        let stored = record
            .meta
            .get("target")
            .and_then(Value::as_str)
            .unwrap_or_default();
        if stored != computed {
            let _ = tx.rollback().await;
            return Err(ActionError::new(
                403,
                "approval_wrong_target",
                format!("approval {approval_id} authorises {stored:?}, not {computed:?}"),
            ));
        }
    }
    if level == store::autonomy::AutonomyCeiling::Approval {
        let floor = match store::approval_policy::get(&mut tx, tenant, spec.name.as_str()).await {
            Ok(Some(policy)) => policy.required_decisions,
            Ok(None) => 1,
            Err(error) => {
                let _ = tx.rollback().await;
                tracing::error!(%error, action = %spec.name, "read the approval policy floor");
                return Err(ActionError::internal());
            }
        };
        if record.approval.required_decisions < floor {
            let _ = tx.rollback().await;
            return Err(ActionError::new(
                403,
                "approval_below_policy",
                format!(
                    "{} needs an approval with at least {floor} decisions under the tenant \
                     policy; approval {approval_id} has {}",
                    spec.name, record.approval.required_decisions
                ),
            ));
        }
    }
    let standing = crate::control::approvals::require_standing_decisions_tx(
        &mut tx,
        tenant,
        &spec.name,
        approval_id,
    )
    .await;
    let _ = tx.rollback().await;
    standing
}

/// `min(action, override)`: a per-request override can only LOWER an action's own budget.
fn effective_timeout_ms(action: u32, override_ms: Option<u64>) -> u32 {
    match override_ms {
        Some(ms) => u32::try_from(ms).unwrap_or(action).min(action),
        None => action,
    }
}

pub async fn invoke(
    pool: &PgPool,
    registry: &Registry,
    tenant: TenantId,
    request: InvokeRequest,
) -> Result<InvokeOutcome, ActionError> {
    invoke_with_timeout(
        pool,
        registry,
        tenant,
        request,
        None,
        crate::build::BuildIdentity::from_env(),
        crate::sources::IntegrationSources::from_env(),
    )
    .await
}

/// [`invoke`] with the serving process's build identity and integration sources supplied by the
/// transport.
///
/// The HTTP door knows the `Config` it was started with (parsed once from the image
/// environment); a handler that reports the build must answer with THAT value, not re-read a
/// mutable process environment, and a handler that calls GitHub must use THAT read token
/// (#1480). Tests use this seam to pin both without `set_var` (`Running::start_with_config`).
/// Every other transport keeps [`invoke`] and therefore the process environment — the same
/// values in production, where `Config` came from it.
pub async fn invoke_with_build(
    pool: &PgPool,
    registry: &Registry,
    tenant: TenantId,
    request: InvokeRequest,
    build: crate::build::BuildIdentity,
    sources: crate::sources::IntegrationSources,
) -> Result<InvokeOutcome, ActionError> {
    invoke_with_timeout(pool, registry, tenant, request, None, build, sources).await
}

/// [`invoke`] with a per-request ceiling on the action's own timeout.
///
/// The override is a CEILING, never an extension: the effective budget is
/// `min(spec.timeout_ms, override)`, so a caller can be more impatient than the contract but can
/// never make a call outlive the action's declared budget. It is how the ladder passes a tenant's
/// `laya_inference_config.timeout_ms` to `laya.classify` (SPEC_V2 §10.2, finding v1-p102-1).
pub async fn invoke_with_timeout(
    pool: &PgPool,
    registry: &Registry,
    tenant: TenantId,
    mut request: InvokeRequest,
    timeout_ms: Option<u64>,
    build: crate::build::BuildIdentity,
    sources: crate::sources::IntegrationSources,
) -> Result<InvokeOutcome, ActionError> {
    // S04 P1: a name the binary does not compile resolves through the tenant's approved
    // registry rows. The compiled path is untouched, and both transports reach this function,
    // so HTTP and MCP cannot diverge.
    if registry.get(&request.action).is_none() {
        return invoke_imported(pool, tenant, request).await;
    }
    let Prechecked {
        spec,
        input,
        precondition,
    } = precheck(pool, registry, tenant, &mut request).await?;
    request.input = members_of(&input, &RECORDED_MEMBERS);

    // A caller's override may only LOWER the action's declared budget.
    let timeout_ms = effective_timeout_ms(spec.timeout_ms, timeout_ms);

    let input_hash = idempotency::request_hash(&input);
    let (version, if_match) = match precondition {
        Some(Precondition::Version(version)) => (Some(version), None),
        Some(Precondition::Tag(tag)) => (None, Some(tag)),
        None => (None, None),
    };
    let ctx = HandlerCtx {
        tenant,
        actor_id: request.actor_id,
        actor_kind: request.actor_kind.clone(),
        role: request.role,
        policy: request.policy.clone(),
        channel: match &request.authority {
            Authority::Channel(authority) => Some(authority.clone()),
            Authority::Role | Authority::Surface(_) | Authority::Internal => None,
        },
        surface: match &request.authority {
            Authority::Surface(authority) => Some(authority.clone()),
            Authority::Role | Authority::Channel(_) | Authority::Internal => None,
        },
        pool: Some(pool.clone()),
        request_id: request.request_id.clone(),
        depth: request.depth,
        version,
        if_match,
        action: crate::resolve::intern_name(&spec.name),
        app_key: request.app_key.clone(),
        approval_id: request.approval_id,
        usage: request.usage.clone(),
        build,
        sources,
    };

    // T13 (SPEC_V2 §11.3): the tool broker is dispatched here, on the pool, because it must
    // resolve the run's binding in a read-only transaction, call the destination through the
    // declared external action, and write the `tool_call` ledger AFTER that handler transaction
    // rolls back — none of which an internal handler's `&mut tx` can do.
    if matches!(
        &spec.handler,
        crate::resolve::ResolvedHandler::Compiled(HandlerRef::Broker)
    ) {
        let compiled = registry.get(&spec.name).ok_or_else(ActionError::internal)?;
        return crate::broker::invoke_broker(pool, compiled, ctx, input, &request).await;
    }

    // T15 (SPEC_V2 §11.3 step 5): a registered tool destination is the broker's arm. The
    // broker passes `Authority::Internal`; a direct HTTP/MCP caller is refused before the
    // source row is even read, so `tools.dispatch` is never a second call surface.
    if matches!(
        &spec.handler,
        crate::resolve::ResolvedHandler::Compiled(HandlerRef::ToolDestination)
    ) {
        if !matches!(request.authority, Authority::Internal) {
            return Err(ActionError::new(
                403,
                "internal_action",
                format!(
                    "{} is dispatched by the broker and is not directly callable",
                    spec.name
                ),
            ));
        }
        let compiled = registry.get(&spec.name).ok_or_else(ActionError::internal)?;
        return crate::tool_authoring::invoke_destination(pool, compiled, ctx, input, &request)
            .await;
    }

    // #1735 P3: a detached handler is the third engine-dispatched arm. It runs on the pool with
    // no invocation transaction held — the sandbox exec can outlive a statement timeout — and
    // only the engine (the agent loop, which passes `Authority::Internal`) may reach it.
    if let crate::resolve::ResolvedHandler::Compiled(HandlerRef::Detached(handler)) = &spec.handler
    {
        if !matches!(request.authority, Authority::Internal) {
            return Err(ActionError::new(
                403,
                "internal_action",
                format!(
                    "{} runs inside an agent loop and is not directly callable",
                    spec.name
                ),
            ));
        }
        let compiled = registry.get(&spec.name).ok_or_else(ActionError::internal)?;
        return invoke_detached(
            pool, compiled, *handler, ctx, input, input_hash, &request, timeout_ms,
        )
        .await;
    }

    match spec.kind {
        ActionKind::Internal => {
            let compiled = registry.get(&spec.name).ok_or_else(ActionError::internal)?;
            invoke_internal(pool, compiled, ctx, input, input_hash, &request, timeout_ms).await
        }
        ActionKind::External => {
            let compiled = registry.get(&spec.name).ok_or_else(ActionError::internal)?;
            let Some(call) = ExternalCall::from_spec(compiled) else {
                return Err(ActionError::internal());
            };
            let call_ctx = ctx.call();
            invoke_external(
                pool, &call, &call_ctx, input, input_hash, &request, timeout_ms,
            )
            .await
        }
        ActionKind::Workflow => Err(ActionError::workflow(&spec.name)),
    }
}

/// The input members the engine reads after the input went to its handler or destination: the
/// audit row's resource ([`resource_id`]), the refused gate ([`record_failure`]), the requested
/// model and the text a speech call is metered by ([`media_units`]).
const RECORDED_MEMBERS: [&str; 6] = ["id", "user_id", "document_id", "gate", "model", "text"];

/// The input members a recorded gate outage carries ([`PostRollback::GateOutage`]).
const OUTAGE_MEMBERS: [&str; 5] = ["kind", "question", "project_id", "card_id", "meta"];

/// An object with only the named members of `input`, so the whole input need not be copied to
/// keep them.
fn members_of(input: &Value, names: &[&str]) -> Value {
    names
        .iter()
        .filter_map(|name| Some(((*name).to_owned(), input.get(name)?.clone())))
        .collect()
}

/// Invoke an imported action: resolve it through the tenant's approved rows, run the same
/// authorisation the compiled path runs, then the same external machinery.
async fn invoke_imported(
    pool: &PgPool,
    tenant: TenantId,
    mut request: InvokeRequest,
) -> Result<InvokeOutcome, ActionError> {
    let action = crate::resolve::get(pool, tenant, &request.action).await?;
    // T13 (#3133): an imported row may never reopen a direct path to a coding destination; the
    // broker alone reaches them (`Authority::Internal`).
    if crate::integrations::external::is_coding_destination(action.name.as_ref())
        && !matches!(request.authority, Authority::Internal)
    {
        return Err(ActionError::new(
            403,
            "internal_action",
            format!(
                "{} is a coding destination dispatched through tools.call under a run's binding; \
                 it is not directly callable",
                action.name
            ),
        ));
    }
    // #2377: the imported (external) path bypasses `precheck`, so it carries the same two gates:
    // a run that names a capability may invoke only covered actions, and a halted tenant refuses
    // every effect above `read`. Both run before the input is parsed and before the destination.
    if let Some(run_id) = request.usage.as_ref().and_then(|usage| usage.run_id) {
        let mut tx = store::begin_scoped_read_only(pool, tenant)
            .await
            .map_err(|error| {
                tracing::error!(%error, run = %run_id, "scope the run's capability coverage read");
                ActionError::internal()
            })?;
        let mut refusal = None;
        match store::run::get_run_context_tx(&mut tx, tenant, run_id).await {
            Ok(Some(context)) => {
                if let Some(capability_id) = context.capability_id {
                    match store::capability::capability_patterns_tx(&mut tx, tenant, capability_id)
                        .await
                    {
                        Ok(patterns) => {
                            // An undeclared capability (empty patterns) does not gate its run.
                            if !patterns.is_empty()
                                && store::capability::best_pattern(&patterns, action.name.as_str())
                                    .is_none()
                            {
                                refusal = Some(ActionError::new(
                                    403,
                                    "capability_out_of_coverage",
                                    format!(
                                        "capability {capability_id} does not cover {}; the run \
                                         may not invoke an action outside its capability's \
                                         action patterns",
                                        action.name
                                    ),
                                ));
                            }
                        }
                        Err(error) => {
                            tracing::error!(%error, run = %run_id, capability = %capability_id, "read the capability's action patterns");
                            refusal = Some(ActionError::internal());
                        }
                    }
                }
            }
            Ok(None) => {}
            Err(error) => {
                tracing::error!(%error, run = %run_id, "read the run's capability coverage");
                refusal = Some(ActionError::internal());
            }
        }
        let _ = tx.rollback().await;
        if let Some(error) = refusal {
            return Err(error);
        }
    }
    if action.effect.rank() > crate::spec::Effect::Read.rank()
        && action.name.as_str() != "authority.halt_set"
    {
        let mut tx = store::begin_scoped_read_only(pool, tenant)
            .await
            .map_err(|error| {
                tracing::error!(%error, "scope the tenant halt read");
                ActionError::internal()
            })?;
        let halt = store::halt::get_halt_tx(&mut tx, tenant).await;
        let _ = tx.rollback().await;
        match halt {
            Ok(Some(row)) => {
                return Err(ActionError::new(
                    409,
                    "tenant_halted",
                    format!("the tenant is halted: {}", row.reason),
                ));
            }
            Ok(None) => {}
            Err(error) => {
                tracing::error!(%error, "read the tenant halt");
                return Err(ActionError::internal());
            }
        }
    }
    // D91 / S4.2: the imported (external) path bypasses `precheck` and carries the same autonomy
    // ceiling gate (the halt gate above is its twin).
    enforce_autonomy_ceiling(pool, tenant, &request, &action).await?;
    let (input, _precondition) = crate::resolve::precheck(tenant, &action, &mut request)?;
    request.input = members_of(&input, &RECORDED_MEMBERS);
    let crate::resolve::ResolvedHandler::External(external) = &action.handler else {
        return Err(ActionError::workflow(&action.name));
    };
    let call = ExternalCall {
        name: &action.name,
        version: action.version,
        spec_hash: match &action.source {
            crate::resolve::ActionSource::Registry { schema_hash, .. } => schema_hash.clone(),
            crate::resolve::ActionSource::Compiled => String::new(),
        },
        service: &external.service,
        method: &external.method,
        path: &external.path,
        auth: external.auth.as_deref(),
        auth_optional: external.auth_optional,
        upload: None,
        timeout_ms: action.timeout_ms,
        tenancy: action.tenancy,
        captures_usage: false,
        artefact: None,
        bindings: Some(&external.bindings),
    };
    let ctx = CallContext {
        tenant,
        actor_id: request.actor_id,
        actor_kind: request.actor_kind.clone(),
        request_id: request.request_id.clone(),
    };
    let input_hash = idempotency::request_hash(&input);
    invoke_external(
        pool,
        &call,
        &ctx,
        input,
        input_hash,
        &request,
        call.timeout_ms,
    )
    .await
}

/// Dispatch a detached handler: claim, commit, run on the pool, then record in a second short
/// transaction (#1735 P3).
///
/// The shape mirrors [`invoke_external`]'s claim: the idempotency key is claimed and **committed
/// before** the handler runs, so neither the handler's exec nor its own queries can see or hold
/// the claim's transaction. The bookkeeping ([`record_bookkeeping`]) writes `action_invocation`,
/// `audit_event` and the replay response in a short transaction of its own.
#[allow(clippy::too_many_arguments)] // the engine's dispatch inputs, as `run_step` has
async fn invoke_detached(
    pool: &PgPool,
    spec: &crate::spec::ActionSpec,
    handler: crate::spec::DetachedFn,
    ctx: HandlerCtx,
    input: Value,
    input_hash: String,
    request: &InvokeRequest,
    timeout_ms: u32,
) -> Result<InvokeOutcome, ActionError> {
    let name = spec.static_name();
    if let Some(key) = request.idempotency_key.as_deref() {
        let mut tx = store::begin_scoped(pool, ctx.tenant)
            .await
            .map_err(|_| ActionError::internal())?;
        store::actions::set_statement_timeout(&mut tx, BOOKKEEPING_TIMEOUT_MS)
            .await
            .map_err(|_| ActionError::internal())?;
        // The handler's own deadline bounds the claim: a worker killed mid-exec must not block a
        // retry for a day (the external path's #900 lesson).
        let claimed = idempotency::begin(
            &mut tx,
            ctx.tenant,
            name,
            key,
            &input_hash,
            idempotency::in_flight_ttl(spec.timeout_ms),
        )
        .await
        .map_err(|error| {
            tracing::error!(%error, action = name, "claim detached idempotency key");
            ActionError::internal()
        })?;
        if !claimed {
            let found = idempotency::lookup(&mut tx, ctx.tenant, name, key, &input_hash)
                .await
                .map_err(|_| ActionError::internal())?;
            let _ = tx.rollback().await;
            return match found {
                Lookup::Replay {
                    status_code,
                    response,
                } => Ok(InvokeOutcome {
                    status: u16::try_from(status_code).unwrap_or(200),
                    body: response,
                    etag: None,
                    replayed: true,
                    invocation_id: None,
                }),
                Lookup::ConflictHash => Err(ActionError::idempotency(
                    "the same Idempotency-Key names a different input",
                )),
                Lookup::InFlight { expires_at } => Err(ActionError::idempotency_in_flight(
                    claim_wait(Some(expires_at)),
                )),
                Lookup::Miss => Err(ActionError::idempotency_in_flight(claim_wait(None))),
            };
        }
        tx.commit().await.map_err(|_| ActionError::internal())?;
    }
    // A dropped future (caller gone, deploy) must release the committed claim, exactly as the
    // external path does (#577).
    let claim = ClaimRelease::arm(pool, ctx.tenant, name, request.idempotency_key.as_deref());
    let claim_settled = claim.as_ref().map(ClaimRelease::settled_flag);

    let started = Instant::now();
    let work = handler(pool, ctx.clone(), input);
    let outcome = tokio::time::timeout(Duration::from_millis(u64::from(timeout_ms)), work).await;
    let elapsed = started.elapsed().as_millis().min(i32::MAX as u128) as i32;
    let output = match outcome {
        Ok(Ok(output)) => output,
        Ok(Err(error)) => {
            // A refusal is evidence like any other: the caller gets the typed error and the
            // ledger sees the failed invocation (the internal path's rule).
            record_failure(
                pool,
                name,
                spec.version,
                &ctx.call(),
                &input_hash,
                request,
                error.outcome(),
                error.audit_status(),
                elapsed,
                None,
            )
            .await;
            return Err(error);
        }
        Err(_) => {
            record_failure(
                pool,
                name,
                spec.version,
                &ctx.call(),
                &input_hash,
                request,
                "timeout",
                "error",
                elapsed,
                None,
            )
            .await;
            return Err(ActionError::timeout(name, timeout_ms));
        }
    };
    let response = InvocationResponse::new(
        output.value.clone(),
        request.request_id.clone(),
        elapsed as u64,
    );
    let body = if output.status == 204 {
        Value::Null
    } else {
        serde_json::to_value(&response).map_err(ActionError::serialize)?
    };

    let mut tx = store::begin_scoped(pool, ctx.tenant)
        .await
        .map_err(|error| {
            tracing::error!(%error, action = name, "begin detached bookkeeping");
            ActionError::internal()
        })?;
    store::actions::set_statement_timeout(&mut tx, BOOKKEEPING_TIMEOUT_MS)
        .await
        .map_err(|_| ActionError::internal())?;
    let invocation_id = record_bookkeeping(
        &mut tx,
        ctx.tenant,
        name,
        spec.version,
        &spec.spec_hash(),
        &ctx.call(),
        &input_hash,
        request,
        "ok",
        elapsed,
        "ok",
        i32::from(output.status),
        &body,
        None,
    )
    .await?;
    tx.commit().await.map_err(|error| {
        tracing::error!(%error, action = name, "commit detached bookkeeping");
        ActionError::internal()
    })?;
    settle_claim(&claim_settled);
    Ok(InvokeOutcome {
        status: output.status,
        body,
        etag: output.etag,
        replayed: false,
        invocation_id: Some(invocation_id),
    })
}

async fn invoke_internal(
    pool: &PgPool,
    spec: &crate::spec::ActionSpec,
    ctx: HandlerCtx,
    input: Value,
    input_hash: String,
    request: &InvokeRequest,
    timeout_ms: u32,
) -> Result<InvokeOutcome, ActionError> {
    let HandlerRef::Internal(handler) = spec.handler else {
        return Err(ActionError::internal());
    };
    let started = Instant::now();
    let mut tx = store::begin_scoped(pool, ctx.tenant)
        .await
        .map_err(|error| {
            tracing::error!(%error, action = %spec.name, "begin invocation transaction");
            ActionError::internal()
        })?;
    store::actions::set_statement_timeout(&mut tx, timeout_ms)
        .await
        .map_err(|error| {
            tracing::error!(%error, action = %spec.name, "set statement_timeout");
            ActionError::internal()
        })?;

    // Claim the key in the SAME transaction as the mutation. `ON CONFLICT DO NOTHING`
    // blocks until a concurrent winner commits, then reports the row as present — the
    // loser never races the mutation.
    // CONTRACT §5: a POST that carries a key is deduped, whatever the action's natural
    // repeatability. `idempotent` is the contract hint MCP publishes, not the replay switch.
    if let Some(key) = request.idempotency_key.as_deref() {
        // An internal claim commits with the mutation and is settled by `save` in the same
        // transaction, so its in-flight window is the contract TTL.
        let claimed = idempotency::begin(
            &mut tx,
            ctx.tenant,
            &spec.name,
            key,
            &input_hash,
            chrono::Duration::hours(idempotency::TTL_HOURS),
        )
        .await
        .map_err(|error| {
            tracing::error!(%error, action = %spec.name, "claim idempotency key");
            ActionError::internal()
        })?;
        if !claimed {
            let found = idempotency::lookup(&mut tx, ctx.tenant, &spec.name, key, &input_hash)
                .await
                .map_err(|_| ActionError::internal())?;
            let _ = tx.rollback().await;
            return match found {
                Lookup::Replay {
                    status_code,
                    response,
                } => Ok(InvokeOutcome {
                    status: u16::try_from(status_code).unwrap_or(200),
                    body: response,
                    etag: None,
                    replayed: true,
                    invocation_id: None,
                }),
                Lookup::ConflictHash => Err(ActionError::idempotency(
                    "the same Idempotency-Key names a different input",
                )),
                Lookup::InFlight { expires_at } => Err(ActionError::idempotency_in_flight(
                    claim_wait(Some(expires_at)),
                )),
                // The row vanished between `begin` and `lookup` (a holder released it): re-running
                // is safe immediately.
                Lookup::Miss => Err(ActionError::idempotency_in_flight(claim_wait(None))),
            };
        }
    }

    // The handler takes the input, so what a gate outage records is kept aside. Only the ladder
    // reports one.
    let outage_input = if spec.name == crate::ladder::EVALUATE {
        members_of(&input, &OUTAGE_MEMBERS)
    } else {
        Value::Null
    };
    let work = async {
        // #282: the destructive gate, once, before any handler runs. It sits inside `work` and
        // not before it because a refusal here is recorded by `record_failure` below — an
        // unapproved destructive call leaves an `action_invocation` and an `audit_event` saying
        // so, which a refusal thrown before the timeout wrapper would not.
        crate::control::approvals::enforce_destructive_gate(&mut tx, &ctx, spec, &input).await?;
        let output = handler(&mut tx, ctx.clone(), input).await?;
        let elapsed = started.elapsed().as_millis().min(i32::MAX as u128) as i32;
        let response = InvocationResponse::new(
            output.value.clone(),
            request.request_id.clone(),
            elapsed as u64,
        );
        // A `204` has no body by definition, and its output document is discarded. Every
        // other status carries the one transport envelope, so HTTP and MCP compare equal.
        let body = if output.status == 204 {
            Value::Null
        } else {
            serde_json::to_value(&response).map_err(ActionError::serialize)?
        };
        let invocation_id = record_bookkeeping(
            &mut tx,
            ctx.tenant,
            spec.name.as_ref(),
            spec.version,
            &spec.spec_hash(),
            &ctx.call(),
            &input_hash,
            request,
            "ok",
            elapsed,
            "ok",
            i32::from(output.status),
            &body,
            None,
        )
        .await?;
        Ok::<_, ActionError>((output, body, invocation_id))
    };

    match tokio::time::timeout(Duration::from_millis(u64::from(timeout_ms)), work).await {
        Ok(Ok((output, body, invocation_id))) => {
            tx.commit().await.map_err(|error| {
                tracing::error!(%error, action = %spec.name, "commit invocation");
                ActionError::internal()
            })?;
            Ok(InvokeOutcome {
                status: output.status,
                body,
                etag: output.etag,
                replayed: false,
                invocation_id: Some(invocation_id),
            })
        }
        Ok(Err(error)) => {
            let _ = tx.rollback().await;
            let elapsed = started.elapsed().as_millis().min(i32::MAX as u128) as i32;
            // §7.2 (v1-w1c-5): the gate outage is an outcome, not merely a failure. The
            // handler's `decision` row rolled back with its transaction, so it is recorded
            // here, in its own transaction, before the invocation failure is ledgered.
            if let Some(effect) = error.post_rollback.as_deref() {
                match effect {
                    PostRollback::GateOutage(outage) => {
                        debug_assert!(
                            spec.name == crate::ladder::EVALUATE,
                            "the input of {} was not kept for its gate outage",
                            spec.name
                        );
                        let kind = outage_input
                            .get("kind")
                            .and_then(Value::as_str)
                            .map(str::trim)
                            .filter(|kind| !kind.is_empty())
                            .unwrap_or(&spec.name);
                        let question = outage_input
                            .get("question")
                            .and_then(Value::as_str)
                            .unwrap_or(kind);
                        let uuid = |field: &str| {
                            outage_input
                                .get(field)
                                .and_then(Value::as_str)
                                .and_then(|raw| Uuid::parse_str(raw).ok())
                        };
                        let mut meta = match outage_input.get("meta").cloned() {
                            Some(Value::Object(meta)) => Value::Object(meta),
                            // Preserve a non-object caller meta rather than dropping it; the
                            // payload keys need an object to carry them.
                            Some(other) => serde_json::json!({ "caller_meta": other }),
                            None => serde_json::json!({}),
                        };
                        if let Value::Object(meta) = &mut meta {
                            meta.insert("decision".to_owned(), serde_json::json!("unavailable"));
                            meta.insert(
                                "fail_policy".to_owned(),
                                serde_json::json!(outage.fail_policy.as_str()),
                            );
                            meta.insert(
                                "action".to_owned(),
                                serde_json::json!(outage.action.as_str()),
                            );
                            if let Some(note) = outage.note.as_ref() {
                                meta.insert("note".to_owned(), serde_json::json!(note));
                            }
                        }
                        record_unavailable_decision(
                            pool,
                            ctx.tenant,
                            outage.as_ref(),
                            kind,
                            question,
                            uuid("project_id"),
                            uuid("card_id"),
                            meta,
                            &ctx.actor_kind,
                            Some(ctx.actor_id),
                        )
                        .await;
                    }
                    PostRollback::FailureEvent(event) => {
                        record_failure_event(pool, ctx.tenant, event.as_ref()).await;
                    }
                }
            }
            record_failure(
                pool,
                spec.name.as_ref(),
                spec.version,
                &ctx.call(),
                &input_hash,
                request,
                error.outcome(),
                error.audit_status(),
                elapsed,
                None,
            )
            .await;
            Err(error)
        }
        Err(_) => {
            // Dropping the transaction rolls it back; the handler's query dies with it.
            drop(tx);
            let elapsed = started.elapsed().as_millis().min(i32::MAX as u128) as i32;
            record_failure(
                pool,
                spec.name.as_ref(),
                spec.version,
                &ctx.call(),
                &input_hash,
                request,
                "timeout",
                "error",
                elapsed,
                None,
            )
            .await;
            Err(ActionError::timeout(&spec.name, timeout_ms))
        }
    }
}

/// The five non-token surfaces, keyed by the handler's service. Any other external (the router)
/// returns `None` and keeps the token identity.
fn media_surface(service: &str) -> Option<(&'static str, &'static str)> {
    match service {
        crate::integrations::imagegen::SERVICE => {
            Some((crate::integrations::imagegen::SERVICE, "image"))
        }
        // One text-to-image render is one image unit on the `jeveration` surface. No
        // `commercial_price` row exists for `jeveration` at this baseline, so the report counts
        // those ledger rows as unpriced, never as $0; adding a rate is a commercial decision.
        crate::integrations::jeveration::SERVICE => {
            Some((crate::integrations::jeveration::SERVICE, "image"))
        }
        // One SVG is one unit, and the unit is the image that was converted: the ledger's CHECK
        // constraint admits `image`, `character` and `second`. The `unlimited_svg` model key is
        // what separates this surface in the ledger — and it is UNPRICED until a
        // `commercial_price` row exists for it, which the report counts as unpriced, never as $0.
        // Adding that row is a commercial decision (a rate), not this unit's.
        crate::integrations::svggen::SERVICE => {
            Some((crate::integrations::svggen::SERVICE, "image"))
        }
        crate::integrations::audio::SPEECH_SERVICE => {
            Some((crate::integrations::audio::SPEECH_SERVICE, "character"))
        }
        crate::integrations::audio::TRANSCRIBE_SERVICE => {
            Some((crate::integrations::audio::TRANSCRIBE_SERVICE, "second"))
        }
        _ => None,
    }
}

/// The unit count a media request and response measure. A unit the surface cannot report is
/// `None`, which the report counts as unpriced rather than $0.
fn media_units(
    surface: &str,
    input: &Value,
    output: &Value,
    upload_seconds: Option<Decimal>,
) -> Option<Decimal> {
    match surface {
        crate::integrations::imagegen::SERVICE => output
            .get("data")
            .and_then(Value::as_array)
            .map(|data| Decimal::from(data.len() as u64)),
        // One render is one unit: the host returns one image for one prompt, whatever its size.
        crate::integrations::jeveration::SERVICE => output.get("image_b64").map(|_| Decimal::ONE),
        crate::integrations::audio::SPEECH_SERVICE => input
            .get("text")
            .and_then(Value::as_str)
            .map(|text| Decimal::from(text.chars().count() as u64)),
        crate::integrations::audio::TRANSCRIBE_SERVICE => upload_seconds,
        // One render is one unit: the host spends the same work whatever the image's size, and
        // the SVG's byte count is an output property, not a commercial quantity.
        crate::integrations::svggen::SERVICE => output.get("svg").map(|_| Decimal::ONE),
        _ => None,
    }
}

/// The longest upstream `Retry-After` conveyor carries to a caller, in whole seconds: the same
/// ten-minute bound as the in-flight idempotency wait, so an absurd header cannot park a retry.
const MAX_UPSTREAM_RETRY_AFTER_SECS: u16 = idempotency::MAX_IN_FLIGHT_WAIT_SECS as u16;

fn http_month(token: &str) -> Option<u32> {
    static MONTHS: [&str; 12] = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    MONTHS
        .iter()
        .position(|name| name.eq_ignore_ascii_case(token))
        .map(|index| index as u32 + 1)
}

fn http_weekday(token: &str, long: bool) -> Option<chrono::Weekday> {
    use chrono::Weekday;
    static SHORT: [(&str, Weekday); 7] = [
        ("Mon", Weekday::Mon),
        ("Tue", Weekday::Tue),
        ("Wed", Weekday::Wed),
        ("Thu", Weekday::Thu),
        ("Fri", Weekday::Fri),
        ("Sat", Weekday::Sat),
        ("Sun", Weekday::Sun),
    ];
    static LONG: [(&str, Weekday); 7] = [
        ("Monday", Weekday::Mon),
        ("Tuesday", Weekday::Tue),
        ("Wednesday", Weekday::Wed),
        ("Thursday", Weekday::Thu),
        ("Friday", Weekday::Fri),
        ("Saturday", Weekday::Sat),
        ("Sunday", Weekday::Sun),
    ];
    let table: &[(&str, Weekday)] = if long { &LONG } else { &SHORT };
    table
        .iter()
        .find(|(name, _)| name.eq_ignore_ascii_case(token))
        .map(|(_, weekday)| *weekday)
}

fn http_digits(token: &str, length: usize) -> Option<u32> {
    if token.len() == length && token.bytes().all(|byte| byte.is_ascii_digit()) {
        token.parse::<u32>().ok()
    } else {
        None
    }
}

fn http_time(token: &str) -> Option<NaiveTime> {
    let mut parts = token.split(':');
    let hour = http_digits(parts.next()?, 2)?;
    let minute = http_digits(parts.next()?, 2)?;
    let second = http_digits(parts.next()?, 2)?;
    if parts.next().is_some() {
        return None;
    }
    NaiveTime::from_hms_opt(hour, minute, second)
}

/// RFC 850's two-digit year: a timestamp more than 50 years in the future (compared as a full
/// instant — year, month, day and time — not by year alone) means the most recent past year
/// with the same last two digits (RFC 9110 §5.6.7).
fn http_two_digit_year(
    yy: u32,
    month: u32,
    day: u32,
    time: NaiveTime,
    now: &chrono::DateTime<Utc>,
) -> i32 {
    let now_naive = now.naive_utc();
    let now_year = now_naive.year();
    let mut year = now_year - now_year.rem_euclid(100) + yy as i32;
    let threshold_year = now_year + 50;
    let more_than_fifty_years_ahead = year > threshold_year
        || (year == threshold_year
            && (month, day, time) > (now_naive.month(), now_naive.day(), now_naive.time()));
    if more_than_fifty_years_ahead {
        year -= 100;
    }
    year
}

/// Remaining whole seconds for an RFC 9110 §5.6.7 HTTP-date: IMF-fixdate, obsolete RFC 850, or
/// asctime. Parsing is strict about the shapes (2-digit day in IMF/RFC 850, 4-digit year in
/// IMF/asctime, 2-digit year in RFC 850, exact `HH:MM:SS`, GMT/UTC zone, and a weekday that
/// matches the date); a past date is zero.
fn http_date_seconds(value: &str) -> Option<u64> {
    let now = Utc::now();
    let tokens: Vec<&str> = value.split_whitespace().collect();
    let (weekday, year, month, day, time) = match tokens.as_slice() {
        [weekday, day, month, year, time, zone] => {
            let weekday = weekday.strip_suffix(',')?;
            if !zone.eq_ignore_ascii_case("GMT") && !zone.eq_ignore_ascii_case("UTC") {
                return None;
            }
            let weekday = http_weekday(weekday, false)?;
            let day = http_digits(day, 2)?;
            let month = http_month(month)?;
            let year = http_digits(year, 4)? as i32;
            (weekday, year, month, day, http_time(time)?)
        }
        [weekday, date, time, zone] => {
            let weekday = weekday.strip_suffix(',')?;
            if !zone.eq_ignore_ascii_case("GMT") && !zone.eq_ignore_ascii_case("UTC") {
                return None;
            }
            let weekday = http_weekday(weekday, true)?;
            let mut parts = date.split('-');
            let day = http_digits(parts.next()?, 2)?;
            let month = http_month(parts.next()?)?;
            let yy = http_digits(parts.next()?, 2)?;
            if parts.next().is_some() {
                return None;
            }
            let time = http_time(time)?;
            let year = http_two_digit_year(yy, month, day, time, &now);
            (weekday, year, month, day, time)
        }
        [weekday, month, day, time, year] => {
            let weekday = http_weekday(weekday, false)?;
            if !(1..=2).contains(&day.len()) {
                return None;
            }
            let day = http_digits(day, day.len())?;
            let month = http_month(month)?;
            let year = http_digits(year, 4)? as i32;
            (weekday, year, month, day, http_time(time)?)
        }
        _ => return None,
    };
    let date = NaiveDate::from_ymd_opt(year, month, day)?;
    if date.weekday() != weekday {
        return None;
    }
    let when = date.and_time(time).and_utc();
    if when <= now {
        Some(0)
    } else {
        Some((when - now).num_seconds().max(0) as u64)
    }
}

/// The upstream's `Retry-After` in whole seconds.
///
/// A `1*DIGIT` delay-seconds value is parsed digit by digit with saturation, so a valid value
/// larger than `u64::MAX` clamps to [`MAX_UPSTREAM_RETRY_AFTER_SECS`] instead of reading as no
/// hint. Otherwise the value is an RFC 9110 §5.6.7 HTTP-date — IMF-fixdate, obsolete RFC 850 or
/// asctime — and the remaining whole seconds are carried; a date in the past is zero. A
/// missing, non-UTF-8 or unparseable value is `None` — no hint, never a guessed wait — and a
/// valid value is clamped to [`MAX_UPSTREAM_RETRY_AFTER_SECS`].
fn upstream_retry_after_secs(headers: &reqwest::header::HeaderMap) -> Option<u16> {
    let value = headers
        .get(reqwest::header::RETRY_AFTER)?
        .to_str()
        .ok()?
        .trim();
    if value.is_empty() {
        return None;
    }
    let seconds = if value.bytes().all(|byte| byte.is_ascii_digit()) {
        let mut seconds: u64 = 0;
        for byte in value.bytes() {
            seconds = seconds
                .saturating_mul(10)
                .saturating_add(u64::from(byte - b'0'));
            if seconds >= u64::from(MAX_UPSTREAM_RETRY_AFTER_SECS) {
                return Some(MAX_UPSTREAM_RETRY_AFTER_SECS);
            }
        }
        seconds
    } else {
        http_date_seconds(value)?
    };
    Some(seconds.min(u64::from(MAX_UPSTREAM_RETRY_AFTER_SECS)) as u16)
}

/// What an external call yields once its body is read: the status, the whole body and the
/// clamped upstream `Retry-After` hint when the response carried a valid one, or the transport
/// error that stopped it.
type ExternalResponse = Result<(reqwest::StatusCode, bytes::Bytes, Option<u16>), reqwest::Error>;

/// How long a metered call may go on after its action has timed out. Its request stays in memory
/// until then, and nothing else ends a call to a service that never answers.
const DRAIN_LIMIT: Duration = Duration::from_secs(10 * 60);

/// Run a metered call in a task of its own, and wait for it at most `timeout`. The task goes on
/// for at most `drain` after that. `Err(())` is the timeout, or a task that died without answering.
async fn detached(
    work: impl Future<Output = ExternalResponse> + Send + 'static,
    timeout: Duration,
    drain: Duration,
) -> Result<ExternalResponse, ()> {
    let (tx, rx) = tokio::sync::oneshot::channel();
    tokio::spawn(async move {
        let limit = timeout.saturating_add(drain);
        match tokio::time::timeout(limit, work).await {
            Ok(out) => {
                let _ = tx.send(out);
            }
            Err(_) => {
                metrics::counter!("conveyor_metered_calls_given_up_total").increment(1);
                tracing::warn!(
                    limit_secs = limit.as_secs(),
                    "a metered call did not end after its action and is given up; its usage may \
                     not be booked"
                );
            }
        }
    });
    match tokio::time::timeout(timeout, rx).await {
        // The receiver is dropped and the task drains; the action still reports its timeout.
        Err(_) | Ok(Err(_)) => Err(()),
        Ok(Ok(out)) => Ok(out),
    }
}

/// Send a METERED request (inference, imagegen, audio) and read its body in a task of its own.
///
/// The provider has already prefilled the prompt when the request is in flight, and the router
/// books a zero cost event for an attempt whose client leaves. Keeping the send and the body read
/// in a detached task means an elapsed action timeout or a dropped caller future (a cancelled
/// run) drains the response to its terminal byte, within [`DRAIN_LIMIT`], so the usage is booked;
/// the caller still gets its timeout ([`detached`]).
async fn send_metered(
    builder: reqwest::RequestBuilder,
    timeout: Duration,
) -> Result<ExternalResponse, ()> {
    let work = async move {
        match builder.send().await {
            Ok(response) => {
                let status = response.status();
                let retry_after_secs = upstream_retry_after_secs(response.headers());
                // The whole body, not just the headers: the router books usage on the terminal
                // chunk, so stopping early would defeat the drain.
                response
                    .bytes()
                    .await
                    .map(|body| (status, body, retry_after_secs))
            }
            Err(error) => Err(error),
        }
    };
    detached(work, timeout, DRAIN_LIMIT).await
}

/// Send a METERED request whose body is an SSE stream, and fold the stream into the response
/// document the caller expects.
///
/// Same detached-drain contract as [`send_metered`]: an elapsed action timeout or a dropped caller
/// future still drains the stream, so the router books the usage of a generation it served. The
/// fold itself is [`read_stream`].
async fn send_metered_stream(
    builder: reqwest::RequestBuilder,
    timeout: Duration,
    progress: Option<crate::progress::ProgressKey>,
) -> Result<ExternalResponse, ()> {
    detached(
        read_stream(builder, timeout, progress),
        timeout,
        DRAIN_LIMIT,
    )
    .await
}

/// Read an SSE body to its terminator — plus one short grace read for a usage chunk a provider
/// may send after it — and return the assembled `chat.completion` document.
///
/// A non-2xx answer is returned as-is: the caller's error mapping needs the upstream body. A
/// stream that closes without `data: [DONE]` is assembled from what arrived, and the call's own
/// deadline ends the fold the same way — a generation already served is never discarded.
async fn read_stream(
    builder: reqwest::RequestBuilder,
    timeout: Duration,
    progress: Option<crate::progress::ProgressKey>,
) -> ExternalResponse {
    let deadline = tokio::time::Instant::now() + timeout;
    let mut response = builder.send().await?;
    let status = response.status();
    let retry_after_secs = upstream_retry_after_secs(response.headers());
    if !status.is_success() {
        return response
            .bytes()
            .await
            .map(|body| (status, body, retry_after_secs));
    }
    // A service that answers the streamed request with an ordinary document (a stub, or a router
    // that honours the body but not the media type) is passed through untouched: the transport
    // streams only what is actually SSE.
    let event_stream = response
        .headers()
        .get(reqwest::header::CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .is_some_and(|value| value.starts_with("text/event-stream"));
    if !event_stream {
        return response
            .bytes()
            .await
            .map(|body| (status, body, retry_after_secs));
    }
    let mut assembler = crate::invoke_stream::CompletionAssembler::default();
    let mut pending: Vec<u8> = Vec::new();
    // `[DONE]` normally ends the stream, but a provider may append the usage chunk AFTER the
    // terminator. One bounded grace read after it keeps that chunk from being dropped (a
    // usage-bearing empty answer would otherwise read as "served nothing" and be re-billed on
    // retry); EOF returns at once, and a silent-but-open stream costs at most this much.
    const POST_DONE_GRACE: Duration = Duration::from_millis(250);
    let mut post_done: Option<tokio::time::Instant> = None;
    loop {
        let now = tokio::time::Instant::now();
        let remaining = deadline.saturating_duration_since(now);
        if remaining.is_zero() {
            break;
        }
        let budget = match post_done {
            Some(at) => remaining.min((at + POST_DONE_GRACE).saturating_duration_since(now)),
            None => remaining,
        };
        if budget.is_zero() {
            break;
        }
        match tokio::time::timeout(budget, response.chunk()).await {
            Err(_) => break,
            // After the terminator the answer is already complete. A transport error on the
            // grace read is an EOF, never a failed call: a provider that resets the connection
            // after `[DONE]` must not turn a served answer into a retry and a second bill.
            Ok(Err(_)) if post_done.is_some() => break,
            Ok(Err(error)) => return Err(error),
            Ok(Ok(None)) => break,
            Ok(Ok(Some(chunk))) => {
                pending.extend_from_slice(&chunk);
                drain_sse_lines(&mut pending, &mut assembler, progress.as_ref());
                if assembler.done() && post_done.is_none() {
                    post_done = Some(tokio::time::Instant::now());
                }
            }
        }
    }
    // A last line the stream did not terminate with a newline still folds.
    if !pending.is_empty() {
        let text = String::from_utf8_lossy(&pending);
        assembler.feed_line(text.as_ref());
        if let (Some(key), Some(value)) = (
            progress.as_ref(),
            crate::invoke_stream::feed_progress_line(text.as_ref()),
        ) {
            crate::progress::record(key, value);
        }
    }
    if assembler.malformed() > 0 {
        tracing::warn!(
            malformed = assembler.malformed(),
            "a streamed model answer carried chunks the fold could not read"
        );
    }
    if let Some(reason) = assembler.failure() {
        // THE FAILED SHAPE IS "NOTHING SERVED" (#1017), not the terminator: the router rewrites a
        // provider EOF before any token into `data: [DONE]`, so a zero-content, zero-usage stream
        // arrives WITH a terminator. Answering as the engine's own 502 makes the call retryable
        // through the existing status mapping, as the pre-streaming client saw the same fault. A
        // stream that served content or usage is never failed here — a retry would double-bill
        // tokens the router already booked.
        tracing::warn!(reason = %reason, "a streamed model answer ended as a failed call");
        let body = serde_json::json!({ "detail": reason }).to_string();
        return Ok((
            reqwest::StatusCode::BAD_GATEWAY,
            bytes::Bytes::from(body),
            None,
        ));
    }
    let document = assembler.finish();
    let body = serde_json::to_vec(&document).unwrap_or_else(|_| b"{}".to_vec());
    Ok((status, bytes::Bytes::from(body), retry_after_secs))
}

/// Feed every complete line in `pending` to the fold, keeping an incomplete tail for the next read.
fn drain_sse_lines(
    pending: &mut Vec<u8>,
    assembler: &mut crate::invoke_stream::CompletionAssembler,
    progress: Option<&crate::progress::ProgressKey>,
) {
    while let Some(position) = pending.iter().position(|byte| *byte == b'\n') {
        let line: Vec<u8> = pending.drain(..=position).collect();
        let text = String::from_utf8_lossy(&line);
        let line = text.trim_end_matches('\n');
        assembler.feed_line(line);
        // A progress frame is a side channel: it never reaches the assembler's state, so the
        // completion it sits beside is exactly what a frame-less stream would have assembled.
        if let (Some(key), Some(value)) = (progress, crate::invoke_stream::feed_progress_line(line))
        {
            crate::progress::record(key, value);
        }
    }
}

/// Send an UNMETERED request under the action timeout. A timeout abandons the call: there is no
/// provider work already paid for, and a background spend is not wanted.
/// Dispatch one prepared external request the way its action declares: metered (detached drain)
/// or plain, streaming or not. Shared by the sync route and the async-job fallback.
async fn send_sync_request(
    builder: reqwest::RequestBuilder,
    captures_usage: bool,
    streams_completion: bool,
    timeout: Duration,
    progress_key: Option<crate::progress::ProgressKey>,
) -> Result<ExternalResponse, ()> {
    if captures_usage {
        if streams_completion {
            send_metered_stream(builder, timeout, progress_key).await
        } else {
            send_metered(builder, timeout).await
        }
    } else {
        send_once(builder, timeout).await
    }
}

async fn send_once(
    builder: reqwest::RequestBuilder,
    timeout: Duration,
) -> Result<ExternalResponse, ()> {
    // The deadline covers the BODY, not just the response headers (S04 P3.2). An upstream that
    // stalls mid-body would otherwise hold the call open past the action's declared timeout.
    let exchange = async {
        let response = builder.send().await?;
        let status = response.status();
        let retry_after_secs = upstream_retry_after_secs(response.headers());
        let body = response.bytes().await?;
        Ok::<_, reqwest::Error>((status, body, retry_after_secs))
    };
    match tokio::time::timeout(timeout, exchange).await {
        Err(_) => Err(()),
        Ok(Err(error)) => Ok(Err(error)),
        Ok(Ok(response)) => Ok(Ok(response)),
    }
}

/// One external call's contract, built from a compiled spec or an approved imported row.
///
/// The external machinery reads this instead of a `&ActionSpec`, so an imported action reaches
/// the same idempotency claim, breaker, credential opening, artefact materialisation and
/// bookkeeping as a compiled one (S04 P1/P3).
struct ExternalCall<'a> {
    name: &'a str,
    version: u32,
    spec_hash: String,
    service: &'a str,
    method: &'a str,
    path: &'a str,
    auth: Option<&'a str>,
    auth_optional: bool,
    upload: Option<crate::spec::Upload>,
    timeout_ms: u32,
    tenancy: crate::spec::Tenancy,
    captures_usage: bool,
    artefact: Option<&'a crate::spec::Artefact>,
    /// How the input maps onto path, query and body. `None` keeps the compiled behaviour: the
    /// whole input is the JSON body and the path is static.
    bindings: Option<&'a crate::resolve::Bindings>,
}

impl<'a> ExternalCall<'a> {
    fn from_spec(spec: &'a crate::spec::ActionSpec) -> Option<Self> {
        let HandlerRef::External {
            service,
            method,
            path,
            auth,
            auth_optional,
            upload,
        } = &spec.handler
        else {
            return None;
        };
        Some(Self {
            name: spec.name.as_ref(),
            version: spec.version,
            spec_hash: spec.spec_hash(),
            service: service.as_ref(),
            method: method.as_ref(),
            path: path.as_ref(),
            auth: auth.as_deref(),
            auth_optional: *auth_optional,
            upload: *upload,
            timeout_ms: spec.timeout_ms,
            tenancy: spec.tenancy,
            captures_usage: spec.captures_usage,
            artefact: spec.artefact.as_ref(),
            bindings: None,
        })
    }
}

/// The upstream URL: the operation path with its `{name}` templates substituted from the input
/// and the query binding appended. Compiled actions declare no bindings and keep the literal
/// join.
fn external_url(
    base: &str,
    call: &ExternalCall<'_>,
    input: &Value,
) -> Result<reqwest::Url, ActionError> {
    let mut path = call.path.to_owned();
    if let Some(bindings) = call.bindings {
        for member in &bindings.path {
            let value = input.get(member).map(scalar_text).unwrap_or_default();
            path = path.replace(&format!("{{{member}}}"), &encode_segment(&value));
        }
    }
    let joined = crate::service_endpoint::gateway::join_endpoint(base, &path);
    let mut url = reqwest::Url::parse(&joined).map_err(|_| {
        if crate::service_endpoint::service::lookup(call.service).is_some() {
            ActionError::new(
                503,
                "unconfigured",
                format!(
                    "the destination for service {:?} could not be joined to the action path",
                    call.service
                ),
            )
        } else {
            ActionError::unconfigured(call.service)
        }
    })?;
    if let Some(bindings) = call.bindings
        && !bindings.query.is_empty()
    {
        let mut pairs = url.query_pairs_mut();
        for member in &bindings.query {
            if let Some(value) = input.get(member) {
                pairs.append_pair(member, &scalar_text(value));
            }
        }
    }
    Ok(url)
}

/// The body an external call sends: the whole input unless the bindings name members.
fn external_body(call: &ExternalCall<'_>, mut input: Value) -> Option<Value> {
    match call.bindings.and_then(|bindings| bindings.body.as_ref()) {
        Some(members) if members.is_empty() => None,
        Some(members) => {
            let mut object = serde_json::Map::new();
            for member in members {
                if let Some(value) = input
                    .as_object_mut()
                    .and_then(|members| members.remove(member))
                {
                    object.insert(member.clone(), value);
                }
            }
            Some(Value::Object(object))
        }
        None => Some(input),
    }
}

/// Load the stored document an external analysis action translates into its provider request.
///
/// The bytes are read under the caller's tenant through the same hash-verified `fetch_bytes` a
/// document download uses; neither the document id nor a store credential reaches the provider.
async fn external_document(
    pool: &PgPool,
    ctx: &CallContext,
    input: &Value,
    action: &str,
) -> Result<crate::documents::actions::LoadedDocument, ActionError> {
    let raw = input
        .get("document_id")
        .and_then(Value::as_str)
        .ok_or_else(|| {
            ActionError::invalid_input(vec![FieldError {
                field: "document_id".to_owned(),
                code: "required".to_owned(),
                detail: "the document to send is required".to_owned(),
            }])
        })?;
    let id: Uuid = raw.parse().map_err(|_| {
        ActionError::invalid_input(vec![FieldError {
            field: "document_id".to_owned(),
            code: "invalid_value".to_owned(),
            detail: "the document to send must be a document id".to_owned(),
        }])
    })?;
    let mut tx = store::begin_scoped(pool, ctx.tenant)
        .await
        .map_err(|_| ActionError::internal())?;
    let loaded = crate::documents::actions::fetch_bytes(&mut tx, ctx.tenant, id, action).await?;
    let _ = tx.rollback().await;
    Ok(loaded)
}

/// A path/query member's text: strings verbatim, scalars as their JSON text.
fn scalar_text(value: &Value) -> String {
    match value {
        Value::String(text) => text.clone(),
        Value::Null => String::new(),
        other => other.to_string(),
    }
}

/// Percent-encode one path segment, keeping RFC 3986's unreserved set.
fn encode_segment(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for byte in value.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' => {
                out.push(char::from(byte));
            }
            other => out.push_str(&format!("%{other:02X}")),
        }
    }
    out
}

async fn invoke_external(
    pool: &PgPool,
    call: &ExternalCall<'_>,
    ctx: &CallContext,
    input: Value,
    input_hash: String,
    request: &InvokeRequest,
    timeout_ms: u32,
) -> Result<InvokeOutcome, ActionError> {
    let service = call.service;
    let auth = call.auth;
    let auth_optional = call.auth_optional;
    let upload = call.upload;
    let started = Instant::now();

    // An external call carries no mutation of ours, but the KEY is still the caller's
    // dedupe contract (CONTRACT §5): claim it in its own transaction so a concurrent
    // replay blocks and then resolves to the stored response.
    if let Some(key) = request.idempotency_key.as_deref() {
        let mut tx = store::begin_scoped(pool, ctx.tenant)
            .await
            .map_err(|_| ActionError::internal())?;
        store::actions::set_statement_timeout(&mut tx, BOOKKEEPING_TIMEOUT_MS)
            .await
            .map_err(|_| ActionError::internal())?;
        // This claim commits BEFORE the call, so nothing but the call's own deadline bounds how
        // long the row may sit unsettled. A 24-hour in-flight row outlives every legitimate
        // invocation: when a deploy SIGKILLs the worker mid-call the row then blocks every retry
        // for a day (conveyor#900, measured 2026-11-28). `save` still sets the 24-hour replay
        // window once the call settles.
        let claimed = idempotency::begin(
            &mut tx,
            ctx.tenant,
            call.name,
            key,
            &input_hash,
            idempotency::in_flight_ttl(call.timeout_ms),
        )
        .await
        .map_err(|error| {
            tracing::error!(%error, action = call.name, "claim external idempotency key");
            ActionError::internal()
        })?;
        if !claimed {
            let found = idempotency::lookup(&mut tx, ctx.tenant, call.name, key, &input_hash)
                .await
                .map_err(|_| ActionError::internal())?;
            let _ = tx.rollback().await;
            return match found {
                Lookup::Replay {
                    status_code,
                    response,
                } => Ok(InvokeOutcome {
                    status: u16::try_from(status_code).unwrap_or(200),
                    body: response,
                    etag: None,
                    replayed: true,
                    invocation_id: None,
                }),
                Lookup::ConflictHash => Err(ActionError::idempotency(
                    "the same Idempotency-Key names a different input",
                )),
                Lookup::InFlight { expires_at } => Err(ActionError::idempotency_in_flight(
                    claim_wait(Some(expires_at)),
                )),
                // The row vanished between `begin` and `lookup` (a holder released it): re-running
                // is safe immediately.
                Lookup::Miss => Err(ActionError::idempotency_in_flight(claim_wait(None))),
            };
        }
        tx.commit().await.map_err(|_| ActionError::internal())?;
    }
    // The claim is committed, so a caller that disappears is the ONE failure nothing here can
    // record: the future is dropped and `record_failure` never runs. The guard releases the row
    // instead (#577). Measured 2026-11-22: a proxy-cut render left its key answering `409 … still
    // running` for hours after the caller was gone.
    let claim = ClaimRelease::arm(
        pool,
        ctx.tenant,
        call.name,
        request.idempotency_key.as_deref(),
    );
    let claim_settled = claim.as_ref().map(ClaimRelease::settled_flag);

    if breaker_is_open(ctx.tenant, call.name, Instant::now()) {
        let elapsed = started.elapsed().as_millis() as i32;
        record_failure(
            pool,
            call.name,
            call.version,
            ctx,
            &input_hash,
            request,
            "refused",
            "refused",
            elapsed,
            // No call was made, so there is no refusal to classify.
            None,
        )
        .await;
        settle_claim(&claim_settled);
        return Err(ActionError::circuit_open(call.name));
    }

    // A credential alias the destination refused twice inside the window is quarantined: answer
    // `409 credential_rotation_required` BEFORE any dispatch (conveyor#2359 P8). A failed health
    // read fails OPEN — a quarantine-table outage must not brick every credentialed call — while
    // a recorded quarantine is enforced.
    if let Some(alias) = request.credential_alias.as_deref() {
        match store::credential_health::quarantined_until(pool, ctx.tenant, alias).await {
            Ok(Some(until)) => {
                let elapsed = started.elapsed().as_millis() as i32;
                record_failure(
                    pool,
                    call.name,
                    call.version,
                    ctx,
                    &input_hash,
                    request,
                    "refused",
                    "refused",
                    elapsed,
                    // No call was made, so there is no refusal to classify.
                    None,
                )
                .await;
                settle_claim(&claim_settled);
                return Err(ActionError::credential_rotation_required(
                    alias,
                    &until.to_rfc3339(),
                ));
            }
            Ok(None) => {}
            Err(error) => {
                tracing::warn!(%error, action = call.name, alias, "read the credential quarantine");
            }
        }
    }

    let canonical_service = crate::service_endpoint::service::normalise(service).to_owned();
    let catalogued = crate::service_endpoint::service::lookup(canonical_service.as_str()).is_some();
    let is_model_service = matches!(
        canonical_service.as_str(),
        "llm_small" | "llm_medium" | "llm_large" | "decision_model"
    );
    let mut endpoint_record = None;
    let mut strata_dependency = None;
    let strata_target = match canonical_service.as_str() {
        "strata_rag" => Some(crate::integrations::strata_dependency::StrataService::Rag),
        "strata_ingest" => Some(crate::integrations::strata_dependency::StrataService::Ingest),
        _ => None,
    };
    let resolved_base: Result<Option<String>, ActionError> = if let Some(strata_target) =
        strata_target
    {
        // The external `retrieval.query` (strata_rag) and any catalogued external `strata_ingest`
        // action resolve through the one uniform strata dependency rule (conveyor#3209 P2,
        // conveyor#3533 P3): tenant override URL or the deployment standard dependency, the
        // tenant `<service>.token` or the cached minted licence bundle token (deployment URL
        // only), and the subject actor. The token is resolved here, never opened as a generic
        // secret candidate below.
        match store::begin_scoped(pool, ctx.tenant).await {
            Ok(mut tx) => {
                let resolved = crate::integrations::strata_dependency::resolve_strata_dependency(
                    &mut tx,
                    ctx.tenant,
                    strata_target,
                    Some(ctx.actor_id),
                )
                .await;
                let _ = tx.rollback().await;
                match resolved {
                    Ok(dependency) => {
                        let base = dependency.base_url.clone();
                        strata_dependency = Some(dependency);
                        Ok(Some(base))
                    }
                    Err(error) => Err(strata_dependency_action_error(error, call.name)),
                }
            }
            Err(error) => {
                tracing::error!(
                    %error,
                    action = call.name,
                    service = strata_target.key(),
                    "scope the strata dependency read"
                );
                Err(ActionError::internal())
            }
        }
    } else if catalogued {
        let loaded = crate::service_endpoint::registry::load_for_tenant(
            pool,
            ctx.tenant,
            &canonical_service,
        )
        .await;
        let row = match loaded {
            Ok(row) => row,
            Err(error) => {
                tracing::warn!(%error, service = %canonical_service, "read the tenant service endpoint");
                None
            }
        };
        let row_url = row.as_ref().and_then(|row| row.destination_url.clone());
        endpoint_record = row;
        Ok(row_url)
    } else {
        let tenant_url = tenant_service_url(pool, ctx.tenant, service).await;
        Ok(match tenant_url {
            Some(url) => Some(url),
            None if !crate::service_endpoint::service::reads_env(service) => None,
            None => service_url(service),
        })
    };
    let base = match resolved_base {
        Ok(base) => base,
        Err(error) => {
            let elapsed = started.elapsed().as_millis() as i32;
            record_failure(
                pool,
                call.name,
                call.version,
                ctx,
                &input_hash,
                request,
                "error",
                "error",
                elapsed,
                // No call was made: there is no upstream answer to classify.
                None,
            )
            .await;
            settle_claim(&claim_settled);
            return Err(error);
        }
    };
    let Some(mut base) = base else {
        let elapsed = started.elapsed().as_millis() as i32;
        record_failure(
            pool,
            call.name,
            call.version,
            ctx,
            &input_hash,
            request,
            "error",
            "error",
            elapsed,
            // No call was made: there is no upstream answer to classify.
            None,
        )
        .await;
        settle_claim(&claim_settled);
        return Err(if catalogued {
            ActionError::tenant_service_unconfigured(&canonical_service)
        } else {
            ActionError::unconfigured(service)
        });
    };
    let mut gateway_prepared = None;
    if is_model_service {
        let Some(record) = endpoint_record.as_ref() else {
            let elapsed = started.elapsed().as_millis() as i32;
            record_failure(
                pool,
                call.name,
                call.version,
                ctx,
                &input_hash,
                request,
                "error",
                "error",
                elapsed,
                None,
            )
            .await;
            settle_claim(&claim_settled);
            return Err(ActionError::tenant_service_unconfigured(&canonical_service));
        };
        let found = crate::service_endpoint::service::lookup(&canonical_service)
            .expect("a model service is catalogued");
        // The catalogue makes `api_format` a required field for every model service: never
        // silently default a missing registration to `inference_router` (conveyor#3533 P4).
        let format = match crate::service_endpoint::resolve_registered_api_format(
            found,
            record.api_format.as_deref(),
        ) {
            Ok(format) => format,
            Err(error) => {
                let elapsed = started.elapsed().as_millis() as i32;
                record_failure(
                    pool,
                    call.name,
                    call.version,
                    ctx,
                    &input_hash,
                    request,
                    "error",
                    "error",
                    elapsed,
                    None,
                )
                .await;
                settle_claim(&claim_settled);
                return Err(error);
            }
        };
        let model = record.model.clone().or_else(|| {
            if format == "systemone_jev" {
                found.default_model.map(str::to_owned)
            } else {
                None
            }
        });
        // conveyor#3769 P5/P10: an estate `inference_router` destination is called at the
        // operator's in-cluster router URL when one is configured; a tenant BYO destination
        // keeps its stored URL and receives no attribution headers.
        if let Some(internal) =
            crate::service_endpoint::attribution::internal_router_base(&base, &format)
        {
            base = internal;
        }
        let registration = crate::service_endpoint::gateway::ModelRegistration {
            service: canonical_service.clone(),
            destination_url: base.clone(),
            provider: record.provider.clone(),
            api_format: format,
            model,
            settings: record
                .settings
                .clone()
                .unwrap_or_else(|| Value::Object(serde_json::Map::new())),
        };
        match crate::service_endpoint::gateway::prepare(&registration, &input) {
            Ok(prepared) => gateway_prepared = Some(prepared),
            Err(error) => {
                let elapsed = started.elapsed().as_millis() as i32;
                record_failure(
                    pool,
                    call.name,
                    call.version,
                    ctx,
                    &input_hash,
                    request,
                    "error",
                    "error",
                    elapsed,
                    None,
                )
                .await;
                settle_claim(&claim_settled);
                return Err(error.into_action_error(&canonical_service));
            }
        }
    }
    let url = match &gateway_prepared {
        Some(prepared) => {
            let joined = crate::service_endpoint::gateway::join_endpoint(&base, &prepared.path);
            reqwest::Url::parse(&joined).map_err(|_| {
                ActionError::new(
                    503,
                    "unconfigured",
                    format!(
                        "the destination for service {canonical_service:?} could not be joined to \
                         the prepared path"
                    ),
                )
            })?
        }
        None => external_url(&base, call, &input)?,
    };
    let method: &str = match &gateway_prepared {
        Some(prepared) => prepared.method,
        None => call.method,
    };

    // Credential precedence (M5T spec §2): the run's `credential_alias` (the broker's grant),
    // then the tenant's sealed `<canonical>.token`, then the action's declared `auth` secret
    // mapped to its canonical name (a legacy alias name is never read — migration 0267 drops
    // the `inference.token` / `llm.token` / `laya.token` rows). All are opened under the
    // caller's tenant, never compiled in and never read from the environment; the first one that
    // exists and carries a bearer wins. A licence JSON envelope is unwrapped by
    // `bearer_from_secret`, so only the token goes on the wire. A missing required `auth` is a
    // typed 503 (the caller treats an unreachable/unconfigured destination as an outage, never
    // as a decision).
    let mut bearer: Option<String> = None;
    // The envelope provenance of the credential the ALIAS resolved to (conveyor#2359 P8). Only a
    // `licences`-sourced alias is ever re-mint eligible; a fallback to another secret must not
    // lend its provenance to the alias.
    let mut alias_source: Option<String> = None;
    // Whether the requested alias is the candidate that actually supplied the bearer. A refusal
    // of a fallback credential must not be counted against the alias the caller asked for.
    let mut alias_supplied = false;
    if let Some(dependency) = &strata_dependency {
        bearer = Some(dependency.token.clone());
    } else {
        let canonical_auth = auth.map(crate::service_endpoint::service::canonical_secret_name);
        let tenant_secret = crate::service_endpoint::service::credential_name(&canonical_service);
        let mut candidates: Vec<&str> = Vec::new();
        if let Some(alias) = request.credential_alias.as_deref() {
            candidates.push(alias);
        }
        candidates.push(&tenant_secret);
        if let Some(name) = canonical_auth.as_deref()
            && !candidates.contains(&name)
        {
            candidates.push(name);
        }
        for name in candidates {
            let mut tx = store::begin_scoped(pool, ctx.tenant)
                .await
                .map_err(|_| ActionError::internal())?;
            let opened = store::secret::open_named_tx(&mut tx, ctx.tenant, name).await;
            let _ = tx.rollback().await;
            match opened {
                Ok(bytes) => {
                    if let Some((token, source)) = bearer_and_source_from_secret(bytes) {
                        // A minted `source: "licences"` envelope is valid only for the
                        // deployment standard-dependency URL; a tenant-chosen destination
                        // requires a raw tenant bearer, so the minted token is never sent there.
                        if source.as_deref() == Some("licences")
                            && !crate::service_endpoint::service::is_deployment_standard_destination(
                                &canonical_service,
                                &base,
                            )
                        {
                            tracing::warn!(
                                action = call.name,
                                service = %canonical_service,
                                secret = name,
                                "refusing a minted licence envelope for a tenant-chosen destination"
                            );
                            continue;
                        }
                        alias_supplied = Some(name) == request.credential_alias.as_deref();
                        if alias_supplied {
                            alias_source = source;
                        }
                        bearer = Some(token);
                        break;
                    }
                }
                Err(store::secret::SecretError::NotFound) => {}
                Err(error) => {
                    tracing::warn!(%error, action = call.name, secret = name, "open the action's secret");
                }
            }
        }
    }
    if bearer.is_none() && auth.is_some() && !auth_optional {
        let elapsed = started.elapsed().as_millis() as i32;
        record_failure(
            pool,
            call.name,
            call.version,
            ctx,
            &input_hash,
            request,
            "error",
            "error",
            elapsed,
            // A missing credential refuses before the call: nothing to classify.
            None,
        )
        .await;
        settle_claim(&claim_settled);
        // A licence-gated action names the secret the tenant must seal; every other
        // authenticated action keeps the generic base-URL refusal.
        let error = if licence_gated_auth(auth) {
            ActionError::licence_unconfigured_for(service, ctx.tenant)
        } else if catalogued {
            ActionError::tenant_credential_unconfigured(&canonical_service)
        } else {
            ActionError::unconfigured(service)
        };
        return Err(error);
    }
    let client = if is_model_service
        && crate::service_endpoint::attribution::estate_router_destination(&base)
    {
        crate::service_endpoint::attribution::internal_router_client(None).map_err(|error| {
            tracing::error!(%error, "build the internal router client");
            ActionError::internal()
        })?
    } else if is_model_service || catalogued {
        match crate::service_endpoint::probe::guarded_client(&base, None).await {
            Ok(client) => client,
            Err(crate::service_endpoint::probe::ClientError::Refused(refusal)) => {
                let elapsed = started.elapsed().as_millis() as i32;
                record_failure(
                    pool,
                    call.name,
                    call.version,
                    ctx,
                    &input_hash,
                    request,
                    "refused",
                    "refused",
                    elapsed,
                    None,
                )
                .await;
                settle_claim(&claim_settled);
                return Err(ActionError::new(
                    422,
                    "destination_not_allowed",
                    format!("{}: {}", refusal.reason_code, refusal.detail),
                ));
            }
            Err(crate::service_endpoint::probe::ClientError::Unreachable(detail)) => {
                tracing::warn!(action = call.name, service = canonical_service, %detail, "model destination unreachable");
                let elapsed = started.elapsed().as_millis() as i32;
                record_failure(
                    pool,
                    call.name,
                    call.version,
                    ctx,
                    &input_hash,
                    request,
                    "error",
                    "error",
                    elapsed,
                    None,
                )
                .await;
                settle_claim(&claim_settled);
                return Err(ActionError::upstream_unreachable(service));
            }
        }
    } else {
        // conveyor#3769 P7: a tenant/BYO destination client never follows a redirect, so a 3xx
        // to another host can never forward the attribution headers or a bearer.
        reqwest::Client::builder()
            .redirect(reqwest::redirect::Policy::none())
            .build()
            .map_err(|error| {
                tracing::error!(%error, "build the external client");
                ActionError::internal()
            })?
    };
    let correlation = request
        .usage
        .as_ref()
        .and_then(|usage| usage.correlation_id.clone());
    // The transcription host answers only text, so the uploaded WAV's own duration is the only
    // length the ledger can price. Measured before the bytes are moved into the multipart part.
    let mut upload_units: Option<Decimal> = None;
    // A streamed model completion: the inference service's only declared action family. The body
    // asks for SSE and the response is folded back into the non-streamed document (#972).
    let streams_completion = match &gateway_prepared {
        Some(prepared) => call.captures_usage && call.method == "POST" && prepared.stream,
        None => {
            call.service == crate::integrations::inference::SERVICE
                && call.method == "POST"
                && call.captures_usage
        }
    };
    // Async job dialect for the long media calls: the model hosts answer them through
    // POST/GET /v1/jobs with the sync body as `input`. A destination without the job surface
    // (404/405/501, or 503 jobs_not_configured — a BYO vendor) takes the sync route below,
    // whose request is built either way.
    let job_kind: Option<&'static str> = match call.name {
        "analyse.ocr" => Some("ocr"),
        "media.generate_image" => Some("image"),
        "produce.speech" => Some("speech"),
        "media.transcribe" => Some("transcription"),
        _ => None,
    };
    let mut job_input: Option<Value> = None;
    let mut builder = match upload {
        Some(upload) => {
            // One document's bytes, fetched under the caller's tenant and hash-verified by the
            // same `fetch_bytes` a documents byte route uses. The document id never reaches the
            // service and no store credential leaves this process.
            let loaded = {
                let member = input
                    .get(upload.input)
                    .and_then(Value::as_str)
                    .ok_or_else(|| {
                        ActionError::invalid_input(vec![FieldError {
                            field: upload.input.to_owned(),
                            code: "required".to_owned(),
                            detail: "the document to upload is required".to_owned(),
                        }])
                    })?;
                let id: Uuid = member.parse().map_err(|_| {
                    ActionError::invalid_input(vec![FieldError {
                        field: upload.input.to_owned(),
                        code: "invalid_value".to_owned(),
                        detail: "the document to upload must be a document id".to_owned(),
                    }])
                })?;
                let mut tx = store::begin_scoped(pool, ctx.tenant)
                    .await
                    .map_err(|_| ActionError::internal())?;
                let loaded =
                    crate::documents::actions::fetch_bytes(&mut tx, ctx.tenant, id, call.name)
                        .await?;
                let _ = tx.rollback().await;
                loaded
            };
            upload_units = crate::integrations::audio::wav_duration_secs(&loaded.bytes);
            if job_kind == Some("transcription") {
                job_input = Some(serde_json::json!({
                    "audio_base64": crate::integrations::jobs::encode_base64(&loaded.bytes),
                    "filename": crate::integrations::jobs::upload_filename(&loaded.content_type),
                    "word_timestamps": false,
                }));
            }
            let part = reqwest::multipart::Part::bytes(loaded.bytes)
                .file_name("upload")
                .mime_str(&loaded.content_type)
                .map_err(|_| ActionError::internal())?;
            let mut form = reqwest::multipart::Form::new().part(upload.field.to_owned(), part);
            if canonical_service == crate::integrations::audio::TRANSCRIBE_SERVICE
                && let Some(model) = endpoint_record
                    .as_ref()
                    .and_then(|record| record.model.as_deref())
                    .map(str::trim)
                    .filter(|model| !model.is_empty())
            {
                form = form.text("model", model.to_owned());
            }
            client.post(url.as_str()).multipart(form)
        }
        None => {
            let mut body = if let Some(prepared) = &gateway_prepared {
                Some(prepared.body.clone())
            } else if call.name == "produce.speech" {
                match crate::integrations::audio::SpeechIn::deserialize(&input) {
                    Ok(speech) => {
                        let settings = match registration_settings(endpoint_record.as_ref()) {
                            Some(settings) => Some(settings),
                            None => tenant_service_settings(pool, ctx.tenant, service).await,
                        };
                        Some(crate::integrations::audio::speech_body_from_settings(
                            &speech,
                            settings.as_ref(),
                        )?)
                    }
                    Err(_) => external_body(call, input),
                }
            } else if call.name == "media.generate_image" {
                match crate::integrations::imagegen::GenerateImageIn::deserialize(&input) {
                    Ok(image) => {
                        let settings = match registration_settings(endpoint_record.as_ref()) {
                            Some(settings) => Some(settings),
                            None => tenant_service_settings(pool, ctx.tenant, service).await,
                        };
                        Some(crate::integrations::imagegen::request_body(
                            &image,
                            settings.as_ref(),
                        )?)
                    }
                    Err(_) => external_body(call, input),
                }
            } else if call.name == "analyse.vision" || call.name == "analyse.ocr" {
                let loaded = external_document(pool, ctx, &input, call.name).await?;
                let settings = match registration_settings(endpoint_record.as_ref()) {
                    Some(settings) => Some(settings),
                    None => tenant_service_settings(pool, ctx.tenant, service).await,
                };
                Some(if call.name == "analyse.vision" {
                    let prompt = input.get("prompt").and_then(Value::as_str).ok_or_else(|| {
                        ActionError::invalid_input(vec![FieldError {
                            field: "prompt".to_owned(),
                            code: "required".to_owned(),
                            detail: "the prompt is required".to_owned(),
                        }])
                    })?;
                    crate::analysis::vision::request_body(
                        prompt,
                        &loaded.content_type,
                        &loaded.bytes,
                        settings.as_ref(),
                    )?
                } else {
                    crate::analysis::ocr::request_body(
                        &loaded.content_type,
                        &loaded.bytes,
                        settings.as_ref(),
                    )?
                })
            } else {
                external_body(call, input)
            };
            if streams_completion {
                // A model call asks for SSE: the public path's CDN answers 524 to an origin that
                // stays silent for ~100 s, and the largest generations take longer (#972). The
                // fold in `invoke_stream` returns the same non-streamed document.
                if let Some(object) = body.as_mut().and_then(Value::as_object_mut) {
                    object.insert("stream".to_owned(), Value::Bool(true));
                }
            }
            if job_kind.is_some() {
                job_input = body.clone();
            }
            match (method, body) {
                ("POST", Some(body)) => client.post(url.as_str()).json(&body),
                ("POST", None) => client.post(url.as_str()),
                ("PUT", Some(body)) => client.put(url.as_str()).json(&body),
                ("PUT", None) => client.put(url.as_str()),
                ("PATCH", Some(body)) => client.patch(url.as_str()).json(&body),
                ("PATCH", None) => client.patch(url.as_str()),
                ("DELETE", Some(body)) => client.delete(url.as_str()).json(&body),
                ("DELETE", None) => client.delete(url.as_str()),
                _ => client.get(url.as_str()),
            }
        }
    };
    // The headers the sync request carries, collected once so the async job legs (submit, poll,
    // cancel) present the exact same credential and identity.
    let mut headers: Vec<(String, String)> = Vec::new();
    if let Some(correlation) = &correlation {
        headers.push(("X-Correlation-Id".to_owned(), correlation.clone()));
    }
    if let Some(prepared) = &gateway_prepared {
        for (name, value) in &prepared.headers {
            headers.push(((*name).to_owned(), (*value).to_owned()));
        }
    }
    // The caller's tenant, for the external actions that scope themselves to it (every current
    // one). `ctx` is Copy and is not consumed until the failure recorder below.
    // A catalogued `strata_ingest` dependency is Bearer only (conveyor#3533 P3): it never
    // carries `X-Tenant-Id`, `X-App-Id` or `X-Actor-Id`.
    let strata_ingest_dependency = matches!(
        &strata_dependency,
        Some(dependency)
            if dependency.service
                == crate::integrations::strata_dependency::StrataService::Ingest
    );
    if call.tenancy == Tenancy::Tenant && !strata_ingest_dependency {
        let tenant_header = match (&bearer, auth) {
            (Some(token), Some(_)) if licence_gated_auth(auth) => format!("Bearer {token}"),
            _ => ctx.tenant.to_string(),
        };
        if is_model_service {
            // conveyor#3769 P5: the model-attribution trio (`X-Tenant-Id`, `X-Actor-Id`,
            // `X-Project-Id`) reaches only the exact estate inference-router host; a tenant BYO
            // `service_endpoint` destination receives none of them, including the tenant id.
            for (name, value) in crate::service_endpoint::attribution::attribution_headers(
                url.as_str(),
                ctx.tenant,
                Some(ctx.actor_id),
                tenant_level_project_id(ctx.tenant),
            ) {
                headers.push((name.to_owned(), value));
            }
        } else {
            // Every other tenant call keeps the generic tenant-scoping contract (media/model
            // hosts such as jeveration scope by it, and a licence-gated host reads its Bearer
            // credential from it, #410); its actor/project attribution still reaches only the
            // exact estate router.
            headers.push((TENANT_HEADER.to_owned(), tenant_header));
            if call.captures_usage {
                for (name, value) in crate::service_endpoint::attribution::attribution_headers(
                    url.as_str(),
                    ctx.tenant,
                    Some(ctx.actor_id),
                    tenant_level_project_id(ctx.tenant),
                ) {
                    if name != TENANT_HEADER {
                        headers.push((name.to_owned(), value));
                    }
                }
            }
        }
    }
    // The strata_rag dependency rule sends the same identity headers as the `Strata` client:
    // `X-App-Id: conveyor` and the resolved subject/service actor as `X-Actor-Id`. The
    // `strata_ingest` dependency is Bearer only (conveyor#3533 P3).
    if let Some(dependency) = &strata_dependency
        && dependency.service == crate::integrations::strata_dependency::StrataService::Rag
    {
        headers.push((
            "X-App-Id".to_owned(),
            crate::integrations::strata_dependency::APP_ID.to_owned(),
        ));
        if let Some(actor) = dependency.actor
            && !call.captures_usage
        {
            headers.push((ACTOR_HEADER.to_owned(), actor.to_string()));
        }
    }
    // The caller's Idempotency-Key is the mutation's dedupe contract (CONTRACT §5). A declared
    // destination that implements the same contract (the coding service) refuses a call without
    // the header, so the engine forwards the key it already claimed.
    if let Some(key) = request.idempotency_key.as_deref() {
        headers.push(("Idempotency-Key".to_owned(), key.to_owned()));
    }
    if let Some(token) = &bearer {
        match gateway_prepared
            .as_ref()
            .map(|prepared| prepared.auth)
            .unwrap_or(crate::service_endpoint::gateway::AuthHeader::Bearer)
        {
            crate::service_endpoint::gateway::AuthHeader::Bearer => {
                headers.push(("Authorization".to_owned(), format!("Bearer {token}")));
            }
            crate::service_endpoint::gateway::AuthHeader::XApiKey => {
                headers.push(("x-api-key".to_owned(), token.clone()));
            }
            crate::service_endpoint::gateway::AuthHeader::XGoogApiKey => {
                headers.push(("x-goog-api-key".to_owned(), token.clone()));
            }
        }
    }
    // A declared artefact carries its payload inside the JSON response (CONTRACT §6), so ask for
    // JSON explicitly instead of relying on the service's default. It matters: the narration
    // contract answers raw `audio/wav` unless `Accept` names JSON.
    if call.artefact.is_some() {
        headers.push(("Accept".to_owned(), "application/json".to_owned()));
    }
    for (name, value) in &headers {
        builder = builder.header(name.as_str(), value.as_str());
    }

    // A METERED call (inference, imagegen, audio) is already prefilled by the provider when it is
    // in flight, and the router books a ZERO cost event for an attempt whose client leaves — so a
    // timeout or a cancelled run that drops this future loses tokens somebody served to nobody's
    // bill. Measured 2026-11-19 on tenant `nonagentic-conveyor`: two cancelled `inference.chat`
    // calls left ~62k vLLM prompt tokens with no billing row and put
    // `LocalLlmMeteringCoverageLow` at 0.75. Unmetered actions keep the old behaviour.
    let timeout = Duration::from_millis(u64::from(timeout_ms));
    // conveyor#2359 P9: a broker-dispatched call has registered a progress sink under
    // `(tenant, request_id)`. The metered stream forwards `data: {"progress": …}` frames into it;
    // a direct call (no broker) has no sink and records nothing.
    let progress_key = crate::progress::lookup(ctx.tenant, request.request_id.as_deref());
    let mut job_unreachable = false;
    let result = if let (Some(kind), Some(job_body)) = (job_kind, job_input.as_ref()) {
        match crate::integrations::jobs::run(crate::integrations::jobs::JobCall {
            client: &client,
            base: &base,
            headers: &headers,
            kind,
            input: job_body,
            timeout_ms,
            poll_interval: None,
            service,
            action: call.name,
        })
        .await
        {
            crate::integrations::jobs::JobAttempt::Answer {
                status,
                body,
                retry_after,
            } => {
                // `media.transcribe` speaks the OpenAI transcription dialect, whose default
                // answer is `{text, usage}`; the ASR job stores the richer TranscriptionResponse,
                // so project a successful job answer to the shape the sync route answers.
                let body = if call.name == "media.transcribe" && status.is_success() {
                    crate::integrations::jobs::openai_transcription_body(&body).unwrap_or(body)
                } else {
                    body
                };
                Ok(Ok((status, bytes::Bytes::from(body), retry_after)))
            }
            crate::integrations::jobs::JobAttempt::Timeout => Err(()),
            crate::integrations::jobs::JobAttempt::Unsupported => {
                send_sync_request(
                    builder,
                    call.captures_usage,
                    streams_completion,
                    timeout,
                    progress_key,
                )
                .await
            }
            crate::integrations::jobs::JobAttempt::Unreachable => {
                job_unreachable = true;
                Err(())
            }
        }
    } else {
        send_sync_request(
            builder,
            call.captures_usage,
            streams_completion,
            timeout,
            progress_key,
        )
        .await
    };

    let elapsed = started.elapsed().as_millis().min(i32::MAX as u128) as i32;
    let requested_model = gateway_prepared
        .as_ref()
        .and_then(|prepared| prepared.requested_model.clone())
        .or_else(|| {
            request
                .input
                .get("model")
                .and_then(Value::as_str)
                .filter(|model| !model.is_empty())
                .map(str::to_owned)
        });
    // Clones, because the closure below captures them and the success path still needs
    // the originals.
    let failure_ctx = (*ctx).clone();
    let failure_hash = input_hash.clone();
    let failure_settled = claim_settled.clone();
    // The refusal row's identity (conveyor#1660). Built only for a metered call whose caller
    // supplied a usage context: a pre-send refusal records nothing because no call was made, and
    // a non-model external action has no ledger to write. Each arm fills the status, the cause
    // and the invocation outcome.
    let refusal_base = (call.captures_usage && request.usage.is_some()).then(|| {
        let usage = request.usage.as_ref().expect("checked in the condition");
        FailureRefusal {
            caller_kind: usage.caller_kind,
            run_id: usage.run_id,
            run_step_id: usage.run_step_id,
            conversation_turn_id: usage.conversation_turn_id,
            eval_run_id: usage.eval_run_id,
            prompt_ref: usage.prompt_ref.as_deref(),
            prompt_version: usage.prompt_version.as_deref(),
            prompt_sha256: usage.prompt_sha256.as_deref(),
            call_role: usage.call_role.as_deref(),
            correlation_id: correlation.clone(),
            model: requested_model.as_deref().unwrap_or("unrouted"),
            status_code: None,
            cause: conveyor_domain::inference::RefusalCause::Outage.as_str(),
            outcome: "error",
            latency_ms: elapsed,
        }
    });
    let failure =
        |error: ActionError, breaker: bool, refusal: Option<(Option<u16>, &'static str)>| {
            let failure_ctx = failure_ctx.clone();
            let failure_hash = failure_hash.clone();
            let settled = failure_settled.clone();
            // The row this arm wrote, when the call was metered and carried a usage context. A
            // refusal tuple with no base (a non-metered action) writes nothing.
            let refusal_row = match (refusal_base.as_ref(), refusal) {
                (Some(base), Some((status_code, cause))) => Some(FailureRefusal {
                    status_code,
                    cause,
                    outcome: error.outcome(),
                    ..base.clone()
                }),
                _ => None,
            };
            async move {
                if breaker {
                    breaker_record_failure(ctx.tenant, call.name, Instant::now());
                }
                record_failure(
                    pool,
                    call.name,
                    call.version,
                    &failure_ctx,
                    &failure_hash,
                    request,
                    error.outcome(),
                    error.audit_status(),
                    elapsed,
                    refusal_row.as_ref(),
                )
                .await;
                // AFTER the recorder: `record_failure` releases the claim itself, so disarming first
                // would leave the row behind if this future is dropped mid-recorder. A late duplicate
                // delete is the harmless side, and this ordering has none.
                settle_claim(&settled);
                Err(error)
            }
        };

    let (status, body, retry_after_secs) = match result {
        Err(_) => {
            if job_unreachable {
                // The async job leg could not reach the destination: the same transport
                // failure the sync send reports (breaker counts it, no status to classify).
                return failure(
                    ActionError::upstream_unreachable(service),
                    true,
                    Some((
                        None,
                        conveyor_domain::inference::RefusalCause::Outage.as_str(),
                    )),
                )
                .await;
            }
            return failure(
                ActionError::timeout(call.name, timeout_ms),
                false,
                // No status: the provider never answered, which the rule classes as an outage.
                Some((
                    None,
                    conveyor_domain::inference::RefusalCause::Outage.as_str(),
                )),
            )
            .await;
        }
        Ok(Err(error)) => {
            // Debug, not Display: reqwest's Display is the generic "error sending request for
            // url (...)"; the Debug form carries the source chain (connect vs send vs reset),
            // which is the only evidence that tells a refused connection from a lost one (gh #476).
            tracing::warn!(error = ?error, action = call.name, "external call failed");
            // Distinct from `upstream_failed`: the service never ANSWERED, so a caller cannot
            // tell a refused connection from a reset after delivery. It must not retry this the
            // way it retries a 5xx (the request may already have been served and billed).
            return failure(
                ActionError::upstream_unreachable(service),
                true,
                // Transport failure, no status: the provider's side of the contract.
                Some((
                    None,
                    conveyor_domain::inference::RefusalCause::Outage.as_str(),
                )),
            )
            .await;
        }
        Ok(Ok(response)) => response,
    };
    // A licence-gated host answers its refusal with the same 401/402/503 a genuine credential or
    // outage uses. When this action presents the tenant's licence, that answer is classified as
    // the tenant's licence being unusable before the generic mapping would call it an upstream
    // fault. The upstream body is logged, never echoed.
    let marker = licence_refusal_marker(auth, status.as_u16(), &body);
    if let Some(marker) = marker {
        let detail = String::from_utf8_lossy(&body).to_string();
        tracing::warn!(
            action = call.name,
            service,
            status = status.as_u16(),
            marker,
            upstream = %truncate(&detail),
            "the licence gate did not admit the tenant's credential"
        );
        // Never trip the breaker: the host is answering, the credential is what is wrong, and an
        // open breaker would keep refusing the call after the tenant seals a valid licence.
        let cause = conveyor_domain::inference::classify_upstream_status(Some(status.as_u16()));
        return failure(
            ActionError::licence_refused(service, ctx.tenant, marker),
            false,
            Some((Some(status.as_u16()), cause.as_str())),
        )
        .await;
    }
    // An upstream 401/402/403/407 is the service refusing the ENGINE's own call — a missing or
    // unusable credential on the service side — not the caller's input. Classify it here, before
    // the generic client-error arm would hide the cause behind `action-external-refused` 422
    // (#2199). The body is logged, never echoed.
    if let Some(error) = upstream_entitlement(service, status.as_u16()) {
        let detail = String::from_utf8_lossy(&body).to_string();
        tracing::warn!(
            action = call.name,
            service,
            status = status.as_u16(),
            upstream = %truncate(&detail),
            "the upstream refused the engine's credential"
        );
        // Only a 401/403 refusal of a binding-supplied alias is counted (conveyor#2359 P8): the
        // second refusal inside the window quarantines the alias. A refusal of a FALLBACK bearer
        // (the alias was absent, so `<service>.token` or the declared secret supplied it) says
        // nothing about the alias and must not quarantine it. The envelope's provenance is
        // recorded with the refusal; only a `licences`-sourced alias becomes re-mint eligible.
        if matches!(status.as_u16(), 401 | 403)
            && alias_supplied
            && let Some(alias) = request.credential_alias.as_deref()
        {
            match store::credential_health::record_refusal(
                pool,
                ctx.tenant,
                alias,
                alias_source.as_deref(),
            )
            .await
            {
                Ok(state) => {
                    if let Some(until) = state.quarantined_until {
                        tracing::warn!(
                            action = call.name,
                            alias,
                            refusals = state.refusal_count,
                            quarantined_until = %until,
                            re_mint = state.re_mint,
                            "quarantined the repeatedly refused credential"
                        );
                    }
                }
                Err(error) => {
                    tracing::warn!(%error, action = call.name, alias, "record the credential refusal");
                }
            }
        }
        // Never trip the breaker: the host is answering; the credential/config is what is wrong,
        // and an open breaker would keep refusing the call after the service is fixed.
        return failure(
            error,
            false,
            Some((
                Some(status.as_u16()),
                conveyor_domain::inference::RefusalCause::Entitlement.as_str(),
            )),
        )
        .await;
    }
    if status.is_redirection() {
        return failure(
            ActionError::new(
                422,
                "destination_not_allowed",
                "redirect_not_allowed: the destination answered a 3xx; redirects are not followed",
            ),
            false,
            Some((
                Some(status.as_u16()),
                conveyor_domain::inference::RefusalCause::Outage.as_str(),
            )),
        )
        .await;
    }
    if status.is_client_error() {
        let detail = String::from_utf8_lossy(&body).to_string();
        // The upstream's body is logged, never echoed: an inference or ingest service can put a
        // prompt, a credential or an internal URL in its error text, and the problem body is
        // served to the caller.
        tracing::warn!(
            action = call.name,
            service,
            status = status.as_u16(),
            upstream = %truncate(&detail),
            "external service refused the call"
        );
        let cause = conveyor_domain::inference::classify_upstream_status(Some(status.as_u16()));
        // 408/425/429 ask the caller to WAIT; every other 4xx is a refusal. The ledger classes
        // them all as an outage, and the run executor retries `>= 500`, so a transient status
        // must leave the arm as a retryable 5xx or a run fails while its row says outage (#1697).
        if matches!(status.as_u16(), 408 | 425 | 429) {
            return failure(
                ActionError::upstream_throttled(service, status.as_u16(), retry_after_secs),
                false,
                Some((Some(status.as_u16()), cause.as_str())),
            )
            .await;
        }
        return failure(
            ActionError::external_refused(service, status.as_u16(), cause.as_str()),
            false,
            Some((Some(status.as_u16()), cause.as_str())),
        )
        .await;
    }
    if status.is_server_error() {
        return failure(
            ActionError::upstream_failed(service, status.as_u16()),
            true,
            Some((
                Some(status.as_u16()),
                conveyor_domain::inference::RefusalCause::Outage.as_str(),
            )),
        )
        .await;
    }
    let output: Value = match serde_json::from_slice(&body) {
        Ok(value) => value,
        Err(error) => {
            tracing::warn!(%error, action = call.name, "external response was not JSON");
            // A 2xx the engine cannot read is the provider failing its own contract.
            return failure(
                ActionError::upstream_failed(service, status.as_u16()),
                true,
                Some((
                    Some(status.as_u16()),
                    conveyor_domain::inference::RefusalCause::Outage.as_str(),
                )),
            )
            .await;
        }
    };
    let output = if let Some(prepared) = &gateway_prepared {
        match crate::service_endpoint::gateway::finalize(prepared, &output) {
            Ok(normalized) => normalized,
            Err(error) => {
                tracing::warn!(
                    action = call.name,
                    service,
                    %error,
                    "the model provider answered a body the adapter could not read"
                );
                return failure(
                    ActionError::upstream_failed(service, status.as_u16()),
                    true,
                    Some((
                        Some(status.as_u16()),
                        conveyor_domain::inference::RefusalCause::Outage.as_str(),
                    )),
                )
                .await;
            }
        }
    } else {
        output
    };
    breaker_record_success(ctx.tenant, call.name);

    // A successful call after the window clears the alias's refusals: the credential works again
    // (re-sealed, rotated, or the destination recovered). Best effort — the call already
    // succeeded, so a reset failure is logged, never turned into an action failure.
    if let Some(alias) = request.credential_alias.as_deref()
        && let Err(error) = store::credential_health::record_success(pool, ctx.tenant, alias).await
    {
        tracing::warn!(%error, action = call.name, alias, "reset the credential refusal count");
    }

    // S09 §5.2: a declared artefact is written HERE, in the engine, not by a handler — the same rule
    // the ledger row follows one block below. The external call already happened, so the fact it
    // produced is committed in its own transaction; a failure is a real failure of the action's
    // contract (it promised a document) and is recorded as such.
    let output = match call.artefact {
        Some(artefact) => materialise_artefact(pool, call.name, ctx, *artefact, output).await?,
        None => output,
    };

    // S16: one ledger row for a successful model call. The engine owns the response and this
    // transaction; a handler-side writer would be a second path for the same fact.
    let media = media_surface(service);
    let capture = request
        .usage
        .as_ref()
        .filter(|_| call.captures_usage)
        .map(|usage| {
            let captured = conveyor_domain::inference::capture(
                requested_model.as_deref(),
                &output,
                media.map(|(surface, _)| surface),
            );
            CaptureRow {
                caller_kind: usage.caller_kind,
                run_id: usage.run_id,
                run_step_id: usage.run_step_id,
                conversation_turn_id: usage.conversation_turn_id,
                eval_run_id: usage.eval_run_id,
                prompt_ref: usage.prompt_ref.clone(),
                prompt_version: usage.prompt_version.clone(),
                // The compiler's own hash, carried intact. The messages array is the full
                // request, not the prompt; its identity stays on the invocation's input hash.
                prompt_sha256: usage.prompt_sha256.clone(),
                call_role: usage.call_role.clone(),
                correlation_id: correlation,
                model: captured.model,
                served_model: captured.served_model,
                usage: captured.usage,
                cache_status: captured.cache_status.as_str(),
                usage_unit: media.map(|(_, unit)| unit),
                usage_units: media.and_then(|(surface, _)| {
                    media_units(surface, &request.input, &output, upload_units)
                }),
                latency_ms: elapsed,
            }
        });
    // conveyor#2591 §5.3: a coding job dispatched inside a run is recorded on that run's
    // `external_ref`. Capture the id before the envelope moves `output`; only a non-empty string
    // id from a successful coding_jobs.create with a run-scoped usage context qualifies.
    let coding_job_ref = if call.name == "coding_jobs.create" {
        request
            .usage
            .as_ref()
            .and_then(|usage| usage.run_id)
            .and_then(|run_id| {
                output
                    .get("id")
                    .and_then(Value::as_str)
                    .filter(|id| !id.is_empty())
                    .map(|id| (run_id, id.to_owned()))
            })
    } else {
        None
    };
    let response = InvocationResponse::new(output, request.request_id.clone(), elapsed as u64);
    let body = serde_json::to_value(&response).map_err(ActionError::serialize)?;
    let mut tx = store::begin_scoped(pool, ctx.tenant)
        .await
        .map_err(|_| ActionError::internal())?;
    store::actions::set_statement_timeout(&mut tx, BOOKKEEPING_TIMEOUT_MS)
        .await
        .map_err(|_| ActionError::internal())?;
    let invocation_id = match record_bookkeeping(
        &mut tx,
        ctx.tenant,
        call.name,
        call.version,
        &call.spec_hash,
        ctx,
        &input_hash,
        request,
        "ok",
        elapsed,
        "ok",
        200,
        &body,
        capture.as_ref(),
    )
    .await
    {
        Ok(id) => id,
        Err(error) => {
            let _ = tx.rollback().await;
            return Err(error);
        }
    };
    if let Some((run_id, id)) = &coding_job_ref {
        match store::run::set_external_ref_tx(&mut tx, ctx.tenant, *run_id, id).await {
            Ok(true) => {}
            Ok(false) => {
                tracing::warn!(
                    action = call.name,
                    run = %run_id,
                    "the usage context names no run in this tenant; coding job id not recorded"
                );
            }
            Err(error) => {
                tracing::error!(
                    %error,
                    action = call.name,
                    run = %run_id,
                    "record the coding job id on the run"
                );
                let _ = tx.rollback().await;
                return Err(ActionError::internal());
            }
        }
    }
    tx.commit().await.map_err(|_| ActionError::internal())?;
    // The response is saved: the row is now a replay, not a claim.
    if let Some(settled) = &claim_settled {
        settled.store(true, Ordering::SeqCst);
    }
    Ok(InvokeOutcome {
        status: 200,
        body,
        etag: None,
        replayed: false,
        invocation_id: Some(invocation_id),
    })
}

/// Write an external action's declared artefact as a tenant document (S09 §5.2).
///
/// The bytes travel base64 inside the service's JSON response (CONTRACT §6). This decodes the
/// declared member, stores it through the ONE document writer — the same validation, ordering and
/// caps `documents.create` uses — and adds a `document` member to the response the caller receives,
/// so the artefact is addressable without a second lookup.
///
/// A response that does not carry the declared member is a `502`: the service answered, but not with
/// what the action's contract says it produces.
async fn materialise_artefact(
    pool: &PgPool,
    action: &str,
    ctx: &CallContext,
    artefact: crate::spec::Artefact,
    mut output: Value,
) -> Result<Value, ActionError> {
    let pointer: String = artefact
        .field
        .split('.')
        .map(|segment| format!("/{segment}"))
        .collect();
    let encoded = output
        .pointer(&pointer)
        .and_then(Value::as_str)
        .ok_or_else(|| {
            ActionError::new(
                502,
                "artefact_missing",
                format!("the response carried no {} member", artefact.field),
            )
        })?;
    let bytes = match artefact.encoding {
        crate::spec::ArtefactEncoding::Base64 => base64::engine::general_purpose::STANDARD
            .decode(encoded.trim())
            .map_err(|_| {
                ActionError::new(
                    502,
                    "artefact_invalid",
                    format!("the {} member is not base64", artefact.field),
                )
            })?,
        crate::spec::ArtefactEncoding::Utf8 => encoded.as_bytes().to_vec(),
    };

    let mut tx = store::begin_scoped(pool, ctx.tenant)
        .await
        .map_err(|_| ActionError::internal())?;
    store::actions::set_statement_timeout(&mut tx, BOOKKEEPING_TIMEOUT_MS)
        .await
        .map_err(|_| ActionError::internal())?;
    let (document, _version) = crate::documents::actions::create_from_bytes(
        &mut tx,
        ctx,
        crate::documents::actions::NewBytesDocument {
            action,
            title: artefact.title,
            content_type: artefact.content_type,
            kind: "document",
            project_id: None,
            card_id: None,
            parent_document_id: None,
            category: None,
            unit: None,
            meta: None,
        },
        bytes,
    )
    .await?;
    tx.commit().await.map_err(|_| ActionError::internal())?;

    if let Value::Object(map) = &mut output {
        map.insert(
            "document".to_owned(),
            serde_json::to_value(&document).map_err(ActionError::serialize)?,
        );
    }
    Ok(output)
}

/// Write `action_invocation`, `audit_event` and the idempotency response in the caller's
/// transaction.
///
/// `status` is the status the caller will actually receive and the one the idempotency row
/// replays. It is a parameter, never a literal at the save site: S05's `cards.create`
/// answers `201` and must replay as `201`, not as this slice's `200`.
///
/// `body` is the document the caller actually received. It is saved for replay verbatim —
/// NOT re-derived from `response` — because a `204` has no body (its `response` envelope is
/// discarded, `body` is `null`) and a replay that returned the envelope would differ from
/// the original call. CONTRACT §5: a replay returns the original status AND body.
#[allow(clippy::too_many_arguments)]
async fn record_bookkeeping(
    conn: &mut sqlx::PgConnection,
    tenant: TenantId,
    action: &str,
    version: u32,
    spec_hash: &str,
    ctx: &CallContext,
    input_hash: &str,
    request: &InvokeRequest,
    outcome: &'static str,
    duration_ms: i32,
    audit_status: &str,
    status: i32,
    body: &Value,
    capture: Option<&CaptureRow>,
) -> Result<Uuid, ActionError> {
    let record = store::actions::InvocationRecord {
        actor_id: Some(ctx.actor_id),
        action,
        action_version: version as i32,
        input_hash,
        idempotency_key: request.idempotency_key.as_deref(),
        outcome,
        duration_ms,
        trace_id: request.trace_id.as_deref(),
    };
    let invocation_id = store::actions::record_invocation(&mut *conn, tenant, &record)
        .await
        .map_err(|error| {
            tracing::error!(%error, action = action, "record action_invocation");
            ActionError::internal()
        })?;

    let mut entry = AuditEntry::service(action, audit_status);
    entry.actor_id = Some(ctx.actor_id);
    entry.actor_kind = sanitize_actor_kind(&ctx.actor_kind);
    entry.request_id = ctx.request_id.clone();
    entry.resource_type = Some(resource_type(action));
    entry.resource_id = resource_id(&request.input);
    entry.details = serde_json::json!({
        "outcome": outcome,
        "duration_ms": duration_ms,
        "spec_hash": spec_hash,
    });
    audit::record(&mut *conn, tenant, &entry)
        .await
        .map_err(|error| {
            tracing::error!(%error, action = action, "record audit_event");
            ActionError::internal()
        })?;

    if let Some(key) = request.idempotency_key.as_deref() {
        idempotency::save(&mut *conn, tenant, action, key, input_hash, status, body)
            .await
            .map_err(|error| {
                tracing::error!(%error, action = action, "save idempotency response");
                ActionError::internal()
            })?;
    }
    if let Some(capture) = capture {
        let call = store::inference::NewInferenceCall {
            action_invocation_id: Some(invocation_id),
            trace_id: request.trace_id.as_deref(),
            correlation_id: capture.correlation_id.as_deref(),
            caller_kind: capture.caller_kind.as_str(),
            run_id: capture.run_id,
            run_step_id: capture.run_step_id,
            conversation_turn_id: capture.conversation_turn_id,
            eval_run_id: capture.eval_run_id,
            prompt_ref: capture.prompt_ref.as_deref(),
            prompt_version: capture.prompt_version.as_deref(),
            prompt_sha256: capture.prompt_sha256.as_deref(),
            call_role: capture.call_role.as_deref(),
            model: &capture.model,
            served_model: capture.served_model.as_deref(),
            usage: capture.usage,
            cache_status: capture.cache_status,
            usage_unit: capture.usage_unit,
            usage_units: capture.usage_units,
            latency_ms: capture.latency_ms,
            outcome: "ok",
        };
        // Never `?`: the capture runs under its own savepoints, and a bookkeeping failure must
        // not fail a model call that already succeeded (S16 trap 2).
        let capture_outcome =
            store::inference::capture_and_maybe_audit_tx(&mut *conn, tenant, &call).await;
        if !capture_outcome.recorded {
            tracing::warn!(
                action = action,
                error = ?capture_outcome.error,
                "inference ledger capture failed; the call is unaffected"
            );
        }
    }
    Ok(invocation_id)
}

/// Disarm a claim guard on a path where the engine itself has released the row.
fn settle_claim(settled: &Option<Arc<AtomicBool>>) {
    if let Some(flag) = settled {
        flag.store(true, Ordering::SeqCst);
    }
}

/// How long a caller should wait before re-offering a request whose key is in flight.
///
/// The row's own expiry is the answer when there is one. Two cases collapse to a one-second hint:
/// a row that vanished between `begin` and `lookup` (the holder released it — re-run immediately)
/// and a clock that has already passed the expiry.
fn claim_wait(expires_at: Option<chrono::DateTime<chrono::Utc>>) -> Duration {
    expires_at
        .and_then(|at| (at - chrono::Utc::now()).to_std().ok())
        .unwrap_or_else(|| Duration::from_secs(1))
        .max(Duration::from_secs(1))
}

/// Releases an un-settled idempotency claim when the invocation future is dropped (#577).
///
/// An external claim is committed BEFORE the call, so a concurrent replay sees it — and that is
/// the problem: every later failure is recorded by [`record_failure`], which also releases, but a
/// future that is dropped records nothing at all. A caller that disconnects, a proxy that gives up
/// and a cancelled run all drop this future, and the row they leave behind answers
/// `409 … still running` to every retry until its 24 h TTL expires.
///
/// `settled` is the discriminator. Every path the engine *observes* — a saved response, or a
/// failure that `record_failure` releases — sets it before returning, so `Drop` acts only on the
/// cancellation path, where the row is provably still ours. Without it a slow release could race a
/// retry that had already re-claimed the key and delete a live claim.
struct ClaimRelease {
    pool: PgPool,
    tenant: TenantId,
    scope: String,
    key: Option<String>,
    settled: Arc<AtomicBool>,
}

impl ClaimRelease {
    /// Arm for one claimed key; `None` when the call carried no idempotency key.
    fn arm(pool: &PgPool, tenant: TenantId, scope: &str, key: Option<&str>) -> Option<Self> {
        key.map(|key| Self {
            pool: pool.clone(),
            tenant,
            scope: scope.to_owned(),
            key: Some(key.to_owned()),
            settled: Arc::new(AtomicBool::new(false)),
        })
    }

    /// The handle a settled path flips so `Drop` leaves the row alone.
    fn settled_flag(&self) -> Arc<AtomicBool> {
        self.settled.clone()
    }
}

impl Drop for ClaimRelease {
    fn drop(&mut self) {
        let Some(key) = self.key.take() else { return };
        if self.settled.load(Ordering::SeqCst) {
            return;
        }
        // A drop can happen while the runtime is shutting down; there is nothing to wait for and
        // the row's TTL is the backstop.
        let Ok(handle) = tokio::runtime::Handle::try_current() else {
            return;
        };
        let pool = self.pool.clone();
        let tenant = self.tenant;
        let scope = self.scope.clone();
        let under_way = ReleaseUnderWay::begin();
        handle.spawn(async move {
            let _under_way = under_way;
            if let Err(error) = release_claim(&pool, tenant, &scope, &key).await {
                tracing::warn!(%error, action = scope, "release an abandoned idempotency claim");
            }
        });
    }
}

/// How many abandoned claims this process is still releasing.
static CLAIMS_BEING_RELEASED: LazyLock<tokio::sync::watch::Sender<usize>> =
    LazyLock::new(|| tokio::sync::watch::Sender::new(0));

/// One release under way, counted from the drop of its [`ClaimRelease`] until the row is gone (or
/// the attempt has failed and was logged).
struct ReleaseUnderWay;

impl ReleaseUnderWay {
    fn begin() -> Self {
        CLAIMS_BEING_RELEASED.send_modify(|count| *count += 1);
        Self
    }
}

impl Drop for ReleaseUnderWay {
    fn drop(&mut self) {
        CLAIMS_BEING_RELEASED.send_modify(|count| *count -= 1);
    }
}

/// Resolve when no abandoned idempotency claim is still being released by this process.
///
/// A worker that cuts a handler off and hands its job back waits for this first. The next worker
/// calls the action under the same key at once, and a claim that is still there would answer it
/// `409 … still running`, which a process step records as a failure.
pub async fn abandoned_claims_released() {
    let mut count = CLAIMS_BEING_RELEASED.subscribe();
    let _ = count.wait_for(|count| *count == 0).await;
}

/// Delete one in-flight claim, in its own scoped transaction. Best effort by design.
async fn release_claim(
    pool: &PgPool,
    tenant: TenantId,
    scope: &str,
    key: &str,
) -> Result<(), sqlx::Error> {
    let mut tx = store::begin_scoped(pool, tenant).await?;
    store::actions::set_statement_timeout(&mut tx, BOOKKEEPING_TIMEOUT_MS).await?;
    store::actions::release_idempotency(&mut tx, tenant, scope, key).await?;
    tx.commit().await?;
    Ok(())
}

/// Record a `gate_unavailable` outcome as its own `decision` row (§7.2, finding v1-w1c-5).
///
/// The handler's transaction rolls back with the refusal, so the outage decision is written
/// afterwards in a fresh short scoped transaction — the same shape as [`record_failure`], and
/// best effort for the same reason: the caller already holds the typed `503`, and a store fault
/// must never rewrite the policy's answer into a different one.
///
/// An outage has no verified laya answer, so it cannot name a `laya_invocation_id`, which the
/// `decision_laya_provenance_complete` CHECK requires of the laya rung. The row is therefore the
/// rule rung: the fail policy is the rule that decided, and the row still pins the policy,
/// refinement and laya-config versions it read.
#[allow(clippy::too_many_arguments)]
pub(crate) async fn record_unavailable_decision(
    pool: &PgPool,
    tenant: TenantId,
    outage: &GateUnavailable,
    kind: &str,
    question: &str,
    project_id: Option<Uuid>,
    card_id: Option<Uuid>,
    meta: Value,
    actor_kind: &str,
    actor_id: Option<Uuid>,
) {
    // The outage decision always names the unavailable gate explicitly (§7.2, v1-w1c-5), so a
    // reader can tell it apart from an ordinary rule refusal.
    let mut meta = meta;
    if let Value::Object(object) = &mut meta {
        object.insert("gate_unavailable".to_owned(), serde_json::json!(true));
    }
    let decision = store::ladder::NewDecision {
        kind: kind.to_owned(),
        rung: Rung::Rule,
        project_id,
        card_id,
        question: question.to_owned(),
        answer: "unavailable".to_owned(),
        option_set_id: None,
        option_set_version: None,
        option_set_hash: None,
        option_refinement_hashes: Vec::new(),
        probabilities: serde_json::json!({}),
        confidence: None,
        input_hash: Some(outage.input_hash.clone()),
        policy_id: Some(outage.policy_id),
        policy_version: outage.policy_version,
        policy_refinement_id: outage.policy_refinement_id,
        refinement_version: outage.refinement_version,
        laya_config_id: outage.laya_config_id,
        laya_config_version: outage.laya_config_version,
        laya_invocation_id: None,
        laya_request_hash: None,
        laya_response_hash: None,
        actor_kind: sanitize_actor_kind(actor_kind).to_owned(),
        actor_id,
        approval_id: None,
        latency_ms: None,
        outcome: outage.outcome,
        decided_at: if matches!(outage.outcome, Outcome::Escalated) {
            None
        } else {
            Some(chrono::Utc::now())
        },
        meta,
        options: Vec::new(),
    };
    let short = async {
        let mut tx = store::begin_scoped(pool, tenant).await?;
        store::actions::set_statement_timeout(&mut tx, BOOKKEEPING_TIMEOUT_MS).await?;
        store::ladder::record_decision_tx(&mut tx, tenant, &decision)
            .await
            .map_err(|error| sqlx::Error::Decode(Box::new(error)))?;
        tx.commit().await?;
        Ok::<_, sqlx::Error>(())
    };
    match tokio::time::timeout(
        Duration::from_millis(u64::from(BOOKKEEPING_TIMEOUT_MS)),
        short,
    )
    .await
    {
        Ok(Ok(())) => {}
        Ok(Err(error)) => {
            tracing::error!(%error, action = kind, "record the unavailable decision")
        }
        Err(_) => tracing::error!(
            action = kind,
            "recording the unavailable decision timed out"
        ),
    }
}

/// Record a refused/error/timeout invocation in its own short transaction.
///
/// When the failed call was a metered model call, `refusal` carries the identity and the
/// classification of the upstream answer and one `inference_call` row is written beside the
/// invocation and audit rows (conveyor#1660). That write runs under its own savepoint and never
/// propagates: a ledger fault must not roll back the failure record, and bookkeeping never
/// changes the call's outcome.
#[allow(clippy::too_many_arguments)]
async fn record_failure(
    pool: &PgPool,
    action: &str,
    version: u32,
    ctx: &CallContext,
    input_hash: &str,
    request: &InvokeRequest,
    outcome: &'static str,
    audit_status: &'static str,
    duration_ms: i32,
    refusal: Option<&FailureRefusal<'_>>,
) {
    let tenant = ctx.tenant;
    let short = async {
        let mut tx = store::begin_scoped(pool, tenant).await?;
        store::actions::set_statement_timeout(&mut tx, BOOKKEEPING_TIMEOUT_MS).await?;
        let record = store::actions::InvocationRecord {
            actor_id: Some(ctx.actor_id),
            action,
            action_version: version as i32,
            input_hash,
            idempotency_key: request.idempotency_key.as_deref(),
            outcome,
            duration_ms,
            trace_id: request.trace_id.as_deref(),
        };
        let invocation_id = store::actions::record_invocation(&mut tx, tenant, &record).await?;
        let mut entry = AuditEntry::service(action, audit_status);
        entry.actor_id = Some(ctx.actor_id);
        entry.actor_kind = sanitize_actor_kind(&ctx.actor_kind);
        entry.request_id = ctx.request_id.clone();
        entry.details = serde_json::json!({"outcome": outcome, "duration_ms": duration_ms});
        audit::record(&mut tx, tenant, &entry)
            .await
            .map_err(|error| sqlx::Error::Decode(Box::new(error)))?;
        // S16 (conveyor#1660): a refused model call leaves a classified ledger row, the same
        // row shape a successful call writes. It runs under its own savepoint so a ledger fault
        // rolls back only its own row — the invocation and audit records above stand, and the
        // caller's outcome is already decided.
        if let Some(refusal) = refusal {
            let call = store::inference::NewRefusalCall {
                action_invocation_id: Some(invocation_id),
                trace_id: request.trace_id.as_deref(),
                correlation_id: refusal.correlation_id.as_deref(),
                caller_kind: refusal.caller_kind.as_str(),
                run_id: refusal.run_id,
                run_step_id: refusal.run_step_id,
                conversation_turn_id: refusal.conversation_turn_id,
                eval_run_id: refusal.eval_run_id,
                prompt_ref: refusal.prompt_ref,
                prompt_version: refusal.prompt_version,
                prompt_sha256: refusal.prompt_sha256,
                call_role: refusal.call_role,
                model: refusal.model,
                latency_ms: refusal.latency_ms,
                outcome: refusal.outcome,
                status_code: refusal.status_code.map(i32::from),
                cause: refusal.cause,
            };
            match sqlx::query("SAVEPOINT s16_refusal").execute(&mut *tx).await {
                Ok(_) => match store::inference::insert_refusal_tx(&mut tx, tenant, &call).await {
                    Ok(_) => {
                        let _ = sqlx::query("RELEASE SAVEPOINT s16_refusal")
                            .execute(&mut *tx)
                            .await;
                    }
                    Err(error) => {
                        let _ = sqlx::query("ROLLBACK TO SAVEPOINT s16_refusal")
                            .execute(&mut *tx)
                            .await;
                        tracing::warn!(
                            %error,
                            action = action,
                            "inference refusal ledger write failed; the failure record stands"
                        );
                    }
                },
                Err(error) => tracing::warn!(
                    %error,
                    action = action,
                    "inference refusal ledger savepoint failed; the failure record stands"
                ),
            }
        }
        // v1-w4b-5: a refusal is the gate saying no, and the handler's own transaction rolled
        // back, so the durable record belongs here with the invocation and the audit event.
        // The gate is the input's `gate` when it names one; otherwise the action itself is the
        // gate a destructive call was refused by.
        if outcome == "refused" {
            let gate = request
                .input
                .get("gate")
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|gate| !gate.is_empty())
                .unwrap_or(action);
            store::metrics::record_gate_refusal_tx(&mut tx, tenant, gate, action, audit_status)
                .await
                .map_err(|error| sqlx::Error::Decode(Box::new(error)))?;
        }
        // A failure produced no response: release the in-flight claim so the caller can
        // retry (internal claims already rolled back; this is the external path).
        if let Some(key) = request.idempotency_key.as_deref() {
            store::actions::release_idempotency(&mut tx, tenant, action, key).await?;
        }
        // Commit: dropping the transaction would roll the recorded failure back, and the
        // row this function exists to write would silently never exist.
        tx.commit().await?;
        Ok::<_, sqlx::Error>(())
    };
    match tokio::time::timeout(
        Duration::from_millis(u64::from(BOOKKEEPING_TIMEOUT_MS)),
        short,
    )
    .await
    {
        Ok(Ok(())) => {}
        Ok(Err(error)) => {
            tracing::error!(%error, action = action, "record failed invocation")
        }
        Err(_) => tracing::error!(action = action, "recording the failure timed out"),
    }
}

/// Append a handler's declared failure event in its own short scoped transaction after the
/// invocation transaction rolled back. Best effort: the caller already has the typed refusal,
/// and a bookkeeping fault must never rewrite that answer.
async fn record_failure_event(pool: &PgPool, tenant: TenantId, event: &FailureEvent) {
    let short = async {
        let mut tx = store::begin_scoped(pool, tenant).await?;
        store::actions::set_statement_timeout(&mut tx, BOOKKEEPING_TIMEOUT_MS).await?;
        let row = store::NewEvent {
            topic: event.topic.clone(),
            event_type: event.event_type.clone(),
            aggregate_type: event.aggregate_type.clone(),
            aggregate_id: event.aggregate_id,
            payload: event.payload.clone(),
            correlation_id: None,
            causation_id: None,
        };
        store::outbox::append_occurrence(&mut tx, tenant, &row)
            .await
            .map_err(|error| sqlx::Error::Decode(Box::new(error)))?;
        tx.commit().await?;
        Ok::<_, sqlx::Error>(())
    };
    match tokio::time::timeout(
        Duration::from_millis(u64::from(BOOKKEEPING_TIMEOUT_MS)),
        short,
    )
    .await
    {
        Ok(Ok(())) => {}
        Ok(Err(error)) => {
            tracing::error!(%error, event = %event.event_type, "record failure event")
        }
        Err(_) => tracing::error!("recording the failure event timed out"),
    }
}

fn sanitize_actor_kind(kind: &str) -> String {
    match kind {
        "agent" | "service" | "user" => kind.to_owned(),
        _ => "user".to_owned(),
    }
}

fn resource_type(action: &str) -> String {
    action.split('.').next().unwrap_or("action").to_owned()
}

fn resource_id(input: &Value) -> Option<Uuid> {
    // `document_id` is the studio's target reference: `studio.presence_report`'s heartbeat is
    // read back by `studio.presence_list` from this column (M5V §9.3), and every other studio
    // action's audit row then names the document it touched.
    for key in ["id", "user_id", "document_id"] {
        if let Some(raw) = input.get(key).and_then(Value::as_str)
            && let Ok(id) = Id::parse(raw)
        {
            return Some(id.as_uuid());
        }
    }
    None
}

fn truncate(text: &str) -> String {
    text.chars().take(400).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A fresh tenant id for a breaker test; nil is refused by the domain type.
    fn a_tenant() -> TenantId {
        TenantId::from_uuid(Uuid::now_v7()).expect("non-nil")
    }

    /// Format one instant as the three RFC 9110 HTTP-date forms (UTC, correct weekday).
    fn http_date_samples(t: chrono::DateTime<Utc>) -> (String, String, String) {
        let weekday_short = t.format("%a").to_string();
        let weekday_long = t.format("%A").to_string();
        let month = t.format("%b").to_string();
        let time = t.format("%H:%M:%S").to_string();
        let day = chrono::Datelike::day(&t);
        let year = chrono::Datelike::year(&t);
        let imf = format!("{weekday_short}, {day:02} {month} {year} {time} GMT");
        let rfc850 = format!(
            "{weekday_long}, {day:02}-{month}-{:02} {time} GMT",
            year.rem_euclid(100)
        );
        let asctime = format!("{weekday_short} {month} {day:2} {time} {year}");
        (imf, rfc850, asctime)
    }

    #[test]
    fn a_valid_upstream_retry_after_is_parsed_and_bounded() {
        let mut headers = reqwest::header::HeaderMap::new();
        assert_eq!(upstream_retry_after_secs(&headers), None, "missing header");
        let mut set = |raw: &str| {
            headers.insert(
                reqwest::header::RETRY_AFTER,
                raw.parse::<reqwest::header::HeaderValue>().unwrap(),
            );
            upstream_retry_after_secs(&headers)
        };
        assert_eq!(set("5"), Some(5));
        assert_eq!(set("999999"), Some(MAX_UPSTREAM_RETRY_AFTER_SECS));
        assert_eq!(
            set("18446744073709551616"),
            Some(MAX_UPSTREAM_RETRY_AFTER_SECS),
            "a 1*DIGIT value beyond u64::MAX still clamps rather than reading as no hint"
        );
        assert_eq!(set("not-a-number"), None, "an invalid value is no hint");
        assert_eq!(set("+5"), None, "a leading plus is not 1*DIGIT");
        assert_eq!(set("5.5"), None, "a fractional delta is not 1*DIGIT");
        assert_eq!(set(""), None, "an empty value is no hint");
        assert_eq!(
            set("Wed, 21 Oct 2015 07:28:00 GMT"),
            Some(0),
            "a fixed past IMF-fixdate is zero"
        );
        assert_eq!(
            set("Wed, 21 Oct 2015 07:28:00 UTC"),
            Some(0),
            "UTC is accepted for the HTTP-date zone"
        );
        assert_eq!(
            set("Mon, 21 Oct 2099 07:28:00 GMT"),
            None,
            "a wrong weekday is invalid (21 Oct 2099 is Wednesday)"
        );
        assert_eq!(
            set("Wed, 21 Oct 99 07:28:00 GMT"),
            None,
            "IMF-fixdate requires a four-digit year"
        );
        assert_eq!(
            set("Wed, 30 Feb 2099 07:28:00 GMT"),
            None,
            "an impossible calendar date is invalid"
        );
        assert_eq!(
            set("Tuesday, 06-Nov-30 08:49:37 GMT"),
            None,
            "an RFC 850 wrong weekday is invalid"
        );
        assert_eq!(
            set("Wednesday, 06-Nov-2030 08:49:37 GMT"),
            None,
            "RFC 850 requires a two-digit year"
        );
        assert_eq!(
            set("Mon Oct 21 07:28:00 2099"),
            None,
            "an asctime wrong weekday is invalid"
        );

        // Past/future HTTP-date assertions are built from the current instant so they cannot rot.
        let now = Utc::now();
        let past = now - chrono::Duration::seconds(120);
        let (imf, rfc850, asctime) = http_date_samples(past);
        for (label, raw) in [("IMF", imf), ("RFC 850", rfc850), ("asctime", asctime)] {
            assert_eq!(set(&raw), Some(0), "{label} past date is zero: {raw}");
        }
        let future = now + chrono::Duration::seconds(120);
        let (imf, rfc850, asctime) = http_date_samples(future);
        for (label, raw) in [("IMF", imf), ("RFC 850", rfc850), ("asctime", asctime)] {
            let seconds = set(&raw).unwrap_or_else(|| panic!("{label} future date parses: {raw}"));
            assert!(
                (1..=180).contains(&seconds),
                "{label} future delta {seconds} for {raw}"
            );
        }
        let far_future = now + chrono::Duration::days(400);
        let (imf, rfc850, asctime) = http_date_samples(far_future);
        for (label, raw) in [("IMF", imf), ("RFC 850", rfc850), ("asctime", asctime)] {
            assert_eq!(
                set(&raw),
                Some(MAX_UPSTREAM_RETRY_AFTER_SECS),
                "{label} far-future date is clamped: {raw}"
            );
        }
    }

    #[test]
    fn the_rfc850_fifty_year_rule_compares_the_full_instant() {
        let now = NaiveDate::from_ymd_opt(2026, 12, 23)
            .unwrap()
            .and_hms_opt(12, 0, 0)
            .unwrap()
            .and_utc();
        let at = |hour, minute, second| NaiveTime::from_hms_opt(hour, minute, second).unwrap();
        assert_eq!(
            http_two_digit_year(76, 12, 23, at(12, 0, 0), &now),
            2076,
            "exactly 50 years ahead stays in the current century"
        );
        assert_eq!(
            http_two_digit_year(76, 12, 23, at(11, 59, 59), &now),
            2076,
            "one second less than 50 years ahead stays"
        );
        assert_eq!(
            http_two_digit_year(76, 12, 23, at(12, 0, 1), &now),
            1976,
            "one second beyond 50 years in the future maps to the past century"
        );
        assert_eq!(
            http_two_digit_year(76, 12, 24, at(0, 0, 0), &now),
            1976,
            "a later day in the threshold year maps to the past century"
        );
        assert_eq!(
            http_two_digit_year(77, 1, 1, at(0, 0, 0), &now),
            1977,
            "a later year maps to the past century"
        );
        assert_eq!(
            http_two_digit_year(75, 12, 23, at(12, 0, 0), &now),
            2075,
            "an earlier year in the current century stays"
        );
    }

    #[test]
    fn the_tenant_level_project_id_matches_the_billing_contract_and_is_an_involution() {
        let tenant = TenantId::parse("0195f48b-d000-7000-8000-000000000100").expect("uuid");
        let project = tenant_level_project_id(tenant);
        assert_eq!(
            project.to_string(),
            "00100000-0000-0008-0007-000db84f5910",
            "the billing owner ruling's fixed vector"
        );
        assert_eq!(
            tenant_level_project_id(TenantId::from_uuid(project).expect("non-nil")),
            tenant.as_uuid(),
            "the transform is an involution, so billing can map it back without a lookup"
        );
        assert_ne!(
            project,
            tenant.as_uuid(),
            "the tenant-level project must never equal the tenant id"
        );
    }

    #[test]
    fn a_sealed_secret_gives_the_bearer_in_either_shape() {
        assert_eq!(
            bearer_from_secret(b"raw-token".to_vec()).as_deref(),
            Some("raw-token")
        );
        assert_eq!(
            bearer_from_secret(br#"{"token":"minted","expires_at":"later"}"#.to_vec()).as_deref(),
            Some("minted")
        );
        assert_eq!(bearer_from_secret(Vec::new()), None);
        assert_eq!(bearer_from_secret(b"   ".to_vec()), None);
        assert_eq!(
            bearer_from_secret(br#"{"expires_at":"later"}"#.to_vec()),
            None,
            "a malformed envelope is never sent as a raw bearer"
        );
        assert_eq!(bearer_from_secret(br#"{"token":""}"#.to_vec()), None);
    }

    #[test]
    fn the_breaker_opens_after_five_failures_and_closes_after_the_window() {
        let action = "test.breaker";
        let tenant = a_tenant();
        let now = Instant::now();
        for _ in 0..BREAKER_THRESHOLD {
            assert!(!breaker_is_open(tenant, action, now));
            breaker_record_failure(tenant, action, now);
        }
        assert!(breaker_is_open(tenant, action, now));
        assert!(breaker_is_open(
            tenant,
            action,
            now + Duration::from_secs(29)
        ));
        assert!(!breaker_is_open(
            tenant,
            action,
            now + Duration::from_secs(31)
        ));
    }

    #[test]
    fn a_success_resets_the_breaker() {
        let action = "test.breaker.reset";
        let tenant = a_tenant();
        let now = Instant::now();
        breaker_record_failure(tenant, action, now);
        breaker_record_success(tenant, action);
        for _ in 0..BREAKER_THRESHOLD - 1 {
            breaker_record_failure(tenant, action, now);
        }
        assert!(!breaker_is_open(tenant, action, now));
    }

    #[test]
    fn one_tenants_open_breaker_does_not_refuse_another_tenant() {
        let action = "test.breaker.tenant";
        let now = Instant::now();
        let (a, b) = (a_tenant(), a_tenant());
        for _ in 0..BREAKER_THRESHOLD {
            breaker_record_failure(a, action, now);
        }
        assert!(breaker_is_open(a, action, now), "A's own breaker is open");
        assert!(
            !breaker_is_open(b, action, now),
            "tenant B must not inherit tenant A's open breaker"
        );
    }

    #[test]
    fn the_error_vocabulary_maps_to_outcomes() {
        assert_eq!(ActionError::not_found("x").outcome(), "refused");
        assert_eq!(ActionError::internal().outcome(), "error");
        assert_eq!(ActionError::timeout("x", 1).outcome(), "timeout");
        assert_eq!(ActionError::internal().audit_status(), "error");
        assert_eq!(ActionError::not_found("x").audit_status(), "refused");
    }

    #[test]
    fn the_problem_document_is_rfc_9457() {
        let error = ActionError::invalid_input(vec![FieldError {
            field: "user_id".into(),
            code: "required".into(),
            detail: "is required".into(),
        }]);
        let body = error.problem(Some("/api/actions/members.set_role/invocations"), None);
        assert_eq!(body["type"], "action-invalid-input");
        assert_eq!(body["status"], 422);
        assert_eq!(body["errors"][0]["field"], "user_id");
        assert_eq!(
            body["instance"],
            "/api/actions/members.set_role/invocations"
        );
    }

    /// What a fake upstream's body recorded about its own life (#412).
    #[derive(Default)]
    struct Tail {
        finished: std::sync::atomic::AtomicBool,
        dropped: std::sync::atomic::AtomicBool,
        /// Chunks the fake upstream has produced into the body channel (buffered, capacity 8) —
        /// a test that must abort MID-BODY waits for the first one, so a slow scheduler cannot
        /// let the body finish first; `!finished` with 20 chunks then proves the abort was mid-body
        /// (#1008).
        sent: std::sync::atomic::AtomicUsize,
    }

    /// A fake upstream whose body arrives one chunk per `gap`, recording whether the last chunk
    /// was written (the reader stayed to the end) or the body was dropped first (the reader left).
    async fn slow_upstream(gap: Duration, chunks: usize) -> (String, std::sync::Arc<Tail>) {
        use std::sync::atomic::Ordering;
        let tail = std::sync::Arc::new(Tail::default());
        let state = tail.clone();
        let app = axum::Router::new().route(
            "/slow",
            axum::routing::get(move || {
                let seen = state.clone();
                async move {
                    let (tx, rx) =
                        tokio::sync::mpsc::channel::<Result<bytes::Bytes, std::io::Error>>(8);
                    tokio::spawn(async move {
                        for i in 0..chunks {
                            tokio::time::sleep(gap).await;
                            // A closed receiver is the reader leaving: the body was dropped
                            // before its end, which is exactly what the drain must prevent.
                            if tx.send(Ok(bytes::Bytes::from_static(b"{}"))).await.is_err() {
                                seen.dropped.store(true, Ordering::SeqCst);
                                return;
                            }
                            seen.sent.fetch_add(1, Ordering::SeqCst);
                            if i + 1 == chunks {
                                seen.finished.store(true, Ordering::SeqCst);
                            }
                        }
                    });
                    (
                        [(axum::http::header::CONTENT_TYPE, "application/json")],
                        axum::body::Body::from_stream(tokio_stream::wrappers::ReceiverStream::new(
                            rx,
                        )),
                    )
                }
            }),
        );
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        tokio::spawn(async move {
            let _ = axum::serve(listener, app).await;
        });
        (format!("http://{addr}"), tail)
    }

    /// #412 P1.1 — the timeout is the caller's; the request is not torn down with it.
    #[tokio::test]
    async fn a_metered_call_drains_its_body_after_the_action_timeout() {
        use std::sync::atomic::Ordering;
        let (base, tail) = slow_upstream(Duration::from_millis(60), 5).await;
        let builder = reqwest::Client::new().get(format!("{base}/slow"));
        let out = send_metered(builder, Duration::from_millis(50)).await;
        assert!(out.is_err(), "the caller still reports its timeout");
        tokio::time::sleep(Duration::from_millis(600)).await;
        assert!(
            tail.finished.load(Ordering::SeqCst),
            "the body must be read to its last chunk after the timeout"
        );
        assert!(
            !tail.dropped.load(Ordering::SeqCst),
            "the body must not be dropped"
        );
    }

    #[tokio::test]
    async fn a_metered_call_that_never_ends_is_given_up() {
        let metrics = conveyor_api::Metrics::install();
        let counted = "conveyor_metered_calls_given_up_total 1";
        assert!(!metrics.render().contains(counted));
        let (held, released) = tokio::sync::oneshot::channel::<()>();
        let work = async move {
            let _held = held;
            std::future::pending::<ExternalResponse>().await
        };
        let started = std::time::Instant::now();
        let out = detached(work, Duration::from_millis(50), Duration::from_millis(300)).await;
        assert!(out.is_err(), "the caller has its timeout");
        let ended = tokio::time::timeout(Duration::from_secs(30), released).await;
        assert!(matches!(ended, Ok(Err(_))), "the call is dropped");
        assert!(
            started.elapsed() >= Duration::from_millis(350),
            "not before its limit"
        );
        assert!(metrics.render().contains(counted), "the call is counted");
    }

    /// #412 P1.3 — an unmetered call is abandoned when its caller leaves (no background spend).
    #[tokio::test]
    async fn an_unmetered_call_is_abandoned_when_its_caller_leaves() {
        use std::sync::atomic::Ordering;
        // A LONG body (20 chunks) so the abort below is always mid-body on a loaded runner, and
        // the abort waits for the first chunk to have been produced (#1008: a fixed 90 ms sleep
        // could expire before the request even started).
        let (base, tail) = slow_upstream(Duration::from_millis(60), 20).await;
        let builder = reqwest::Client::new().get(format!("{base}/slow"));
        let handle = tokio::spawn(send_once(builder, Duration::from_secs(30)));
        let first_chunk_deadline = std::time::Instant::now() + Duration::from_secs(5);
        while tail.sent.load(Ordering::SeqCst) == 0
            && std::time::Instant::now() < first_chunk_deadline
        {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        assert!(
            tail.sent.load(Ordering::SeqCst) > 0,
            "the upstream must have produced its first chunk before the caller leaves"
        );
        handle.abort();
        // Poll to a deadline instead of a fixed sleep: the abort's teardown is scheduled by the
        // runtime and a loaded runner can take far longer than 500 ms to drop the body (#1008) —
        // the property is WHETHER it is abandoned, never how fast.
        let deadline = std::time::Instant::now() + Duration::from_secs(5);
        while !tail.dropped.load(Ordering::SeqCst) && std::time::Instant::now() < deadline {
            tokio::time::sleep(Duration::from_millis(25)).await;
        }
        assert!(
            tail.dropped.load(Ordering::SeqCst),
            "the body must be abandoned within 5 s of its caller leaving"
        );
        assert!(!tail.finished.load(Ordering::SeqCst));
    }

    /// An upstream that answers one SSE stream and closes the connection.
    async fn sse_upstream(frames: Vec<&'static str>) -> String {
        sse_upstream_body(frames, false).await
    }

    /// The same fake upstream, but its body FAILS after the frames — a connection reset, the
    /// shape a provider can produce after `[DONE]`.
    async fn sse_upstream_then_reset(frames: Vec<&'static str>) -> String {
        sse_upstream_body(frames, true).await
    }

    async fn sse_upstream_body(frames: Vec<&'static str>, reset_after: bool) -> String {
        let app = axum::Router::new().route(
            "/sse",
            axum::routing::get(move || {
                let frames = frames.clone();
                async move {
                    let (tx, rx) =
                        tokio::sync::mpsc::channel::<Result<bytes::Bytes, std::io::Error>>(8);
                    tokio::spawn(async move {
                        for frame in frames {
                            if tx.send(Ok(bytes::Bytes::from(frame))).await.is_err() {
                                return;
                            }
                            if reset_after {
                                // Let hyper flush this frame as its own HTTP chunk BEFORE the
                                // error exists: a body stream that errors immediately can be
                                // aborted before anything is written, which is not the shape a
                                // real provider produces after `[DONE]`. 100 ms is a 5x flush
                                // margin that still lands well inside the 250 ms grace read.
                                tokio::time::sleep(Duration::from_millis(100)).await;
                            }
                        }
                        if reset_after {
                            let _ = tx
                                .send(Err(std::io::Error::new(
                                    std::io::ErrorKind::ConnectionReset,
                                    "the provider reset the connection",
                                )))
                                .await;
                        }
                    });
                    (
                        [(axum::http::header::CONTENT_TYPE, "text/event-stream")],
                        axum::body::Body::from_stream(tokio_stream::wrappers::ReceiverStream::new(
                            rx,
                        )),
                    )
                }
            }),
        );
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        tokio::spawn(async move {
            let _ = axum::serve(listener, app).await;
        });
        format!("http://{addr}")
    }

    /// #1017 — the router's mid-stream failure shape (an abrupt close with no [DONE]) must be a
    /// retryable 502, never an empty answer the producer records as a terminal no_attempt.
    #[tokio::test]
    async fn an_abrupt_stream_close_is_a_retryable_502() {
        let base = sse_upstream(vec![": keepalive\n\n", ": keepalive\n\n"]).await;
        let builder = reqwest::Client::new().get(format!("{base}/sse"));
        let (status, body, _) = read_stream(builder, Duration::from_secs(5), None)
            .await
            .expect("the transport answered");
        assert_eq!(status, reqwest::StatusCode::BAD_GATEWAY);
        assert!(
            String::from_utf8_lossy(&body).contains("no content"),
            "the body must name the failure: {:?}",
            String::from_utf8_lossy(&body)
        );
    }

    /// #1017 — an open-failure error frame is a 502 that names the upstream's message.
    #[tokio::test]
    async fn an_error_frame_is_a_502_naming_it() {
        let base = sse_upstream(vec![
            "data: {\"error\":{\"message\":\"upstream_error\",\"type\":\"upstream_error\",\"code\":503}}\n\n",
            "data: [DONE]\n\n",
        ])
        .await;
        let builder = reqwest::Client::new().get(format!("{base}/sse"));
        let (status, body, _) = read_stream(builder, Duration::from_secs(5), None)
            .await
            .expect("the transport answered");
        assert_eq!(status, reqwest::StatusCode::BAD_GATEWAY);
        assert!(
            String::from_utf8_lossy(&body).contains("upstream_error"),
            "the body must carry the upstream's message: {:?}",
            String::from_utf8_lossy(&body)
        );
    }

    /// #1017 — a `[DONE]` with NO content and NO usage is the measured failure's exact shape (the
    /// router synthesises the terminator over a provider EOF) and must be a retryable 502.
    #[tokio::test]
    async fn a_done_with_nothing_served_is_a_502() {
        let base = sse_upstream(vec!["data: [DONE]\n\n"]).await;
        let builder = reqwest::Client::new().get(format!("{base}/sse"));
        let (status, body, _) = read_stream(builder, Duration::from_secs(5), None)
            .await
            .expect("the transport answered");
        assert_eq!(status, reqwest::StatusCode::BAD_GATEWAY);
        assert!(
            String::from_utf8_lossy(&body).contains("no content"),
            "the body must name the failure: {:?}",
            String::from_utf8_lossy(&body)
        );
    }

    /// #1017 — an empty answer WITH usage is SERVED (the provider ran and billed): still a 200.
    #[tokio::test]
    async fn an_empty_answer_with_usage_stays_a_200() {
        let base = sse_upstream(vec![
            "data: {\"choices\":[{\"index\":0,\"delta\":{},\"finish_reason\":\"stop\"}],\"usage\":{\"prompt_tokens\":12,\"completion_tokens\":0,\"total_tokens\":12}}\n\n",
            "data: [DONE]\n\n",
        ])
        .await;
        let builder = reqwest::Client::new().get(format!("{base}/sse"));
        let (status, body, _) = read_stream(builder, Duration::from_secs(5), None)
            .await
            .expect("the transport answered");
        assert_eq!(status, reqwest::StatusCode::OK);
        let document: serde_json::Value =
            serde_json::from_slice(&body).expect("a document, not an error body");
        assert_eq!(document["object"], "chat.completion");
        assert_eq!(document["usage"]["prompt_tokens"], 12);
    }

    /// #1017 — content that closes WITHOUT a terminator is still served: a 200, never a retry
    /// that would double-bill tokens the router already booked.
    #[tokio::test]
    async fn content_then_an_abrupt_close_stays_a_200() {
        let base = sse_upstream(vec![
            "data: {\"choices\":[{\"index\":0,\"delta\":{\"content\":\"par\"},\"finish_reason\":null}]}\n\n",
        ])
        .await;
        let builder = reqwest::Client::new().get(format!("{base}/sse"));
        let (status, body, _) = read_stream(builder, Duration::from_secs(5), None)
            .await
            .expect("the transport answered");
        assert_eq!(status, reqwest::StatusCode::OK);
        let document: serde_json::Value =
            serde_json::from_slice(&body).expect("a document, not an error body");
        assert_eq!(document["choices"][0]["message"]["content"], "par");
    }

    /// #1017 audit finding — the measured router puts usage BEFORE `[DONE]`, but a provider that
    /// appends the usage chunk after it must not have that chunk dropped: the answer ran and
    /// billed, and reading it as "served nothing" would retry and double-bill.
    #[tokio::test]
    async fn a_usage_chunk_after_done_is_not_dropped() {
        let base = sse_upstream(vec![
            "data: [DONE]\n\n",
            "data: {\"choices\":[],\"usage\":{\"prompt_tokens\":7,\"completion_tokens\":0,\"total_tokens\":7}}\n\n",
        ])
        .await;
        let builder = reqwest::Client::new().get(format!("{base}/sse"));
        let (status, body, _) = read_stream(builder, Duration::from_secs(5), None)
            .await
            .expect("the transport answered");
        assert_eq!(status, reqwest::StatusCode::OK);
        let document: serde_json::Value =
            serde_json::from_slice(&body).expect("a document, not an error body");
        assert_eq!(
            document["usage"]["total_tokens"], 7,
            "usage sent after [DONE] is kept"
        );
    }

    /// #1017 audit finding — a provider that resets the connection AFTER `[DONE]` must not turn
    /// a served answer into an error: the grace read treats a post-terminator transport error as
    /// EOF, or a retry would bill the same tokens twice.
    #[tokio::test]
    async fn a_reset_after_done_keeps_the_served_answer() {
        let base = sse_upstream_then_reset(vec![
            "data: {\"choices\":[{\"index\":0,\"delta\":{\"content\":\"par\"},\"finish_reason\":null}]}\n\n",
            "data: [DONE]\n\n",
        ])
        .await;
        let builder = reqwest::Client::new().get(format!("{base}/sse"));
        let (status, body, _) = read_stream(builder, Duration::from_secs(5), None)
            .await
            .expect("a served answer survives a reset after [DONE]");
        assert_eq!(status, reqwest::StatusCode::OK);
        let document: serde_json::Value =
            serde_json::from_slice(&body).expect("a document, not an error body");
        assert_eq!(document["choices"][0]["message"]["content"], "par");
    }

    /// #2199: an upstream entitlement refusal (401/402/403/407) is a typed 403 that names the
    /// service's credential, never the caller; a caller-input 4xx keeps the generic 422.
    #[test]
    fn an_entitlement_refusal_is_typed_and_a_caller_input_refusal_is_not() {
        for status in [401_u16, 402, 403, 407] {
            let error =
                upstream_entitlement("svc", status).expect("an entitlement answer is typed");
            assert_eq!(error.status, 403, "{status}");
            assert_eq!(error.code, "action-upstream-unauthenticated", "{status}");
            assert!(
                error.detail.contains("not the caller's input"),
                "{status}: {}",
                error.detail
            );
        }
        for status in [
            400_u16, 404, 405, 409, 410, 415, 422, 408, 425, 429, 500, 503,
        ] {
            assert!(
                upstream_entitlement("svc", status).is_none(),
                "{status} must keep the generic mapping"
            );
        }
    }
}
