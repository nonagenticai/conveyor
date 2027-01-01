#![forbid(unsafe_code)]
//! `ActionSpec` — the one declaration every surface is projected from (S04 §5.1).
//!
//! A projection that reads a second source is the bug this module exists to prevent. The
//! manifest, the OpenAPI operation, the MCP tool and the invocation route are all derived
//! from the same `ActionSpec` value, and [`spec_hash`] is the same hash of the same
//! canonical projection in each of them. `parity_http_mcp.rs` re-computes it from the
//! `$ref`-resolved operation and from the MCP tool, so the claim is checkable and not a
//! comment.

use std::borrow::Cow;
use std::collections::{BTreeMap, HashMap};
use std::rc::Rc;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use conveyor_auth::{Role, Session};
use conveyor_domain::TenantId;
use conveyor_domain::organisation::SideEffect;

use crate::invoke::{ActionError, HandlerCtx};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use tokio::runtime::{Handle, RuntimeFlavor};

pub use schemars::Schema;

/// A schema projection: `schema_for!` in the `#[action]` expansion, or the stored document an
/// imported action carries.
///
/// The compiled variant stays a function pointer so the 600 compiled actions allocate nothing
/// until a schema is projected; the imported variant is the tenant's approved stored document.
#[derive(Clone)]
pub enum SchemaRef {
    /// A compiled action's `schema_for!` projection.
    Compiled(SchemaFn),
    /// An imported action's stored JSON schema.
    Imported(Arc<Value>),
}

impl SchemaRef {
    /// The schema as JSON, the value every surface embeds.
    pub fn json(&self) -> Value {
        match self {
            Self::Compiled(project) => schema_json(project()),
            Self::Imported(document) => (**document).clone(),
        }
    }
}

impl std::fmt::Debug for SchemaRef {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Compiled(_) => write!(f, "SchemaRef::Compiled"),
            Self::Imported(_) => write!(f, "SchemaRef::Imported"),
        }
    }
}

/// A schema projection: `schema_for!` in the `#[action]` expansion.
pub type SchemaFn = fn() -> Schema;

// The compiled machine-channel defaults and the floor live in `crate::channel` (S06d).

/// CONTRACT §6's closed vocabulary.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ActionKind {
    /// A handler compiled into this binary.
    Internal,
    /// A service operation ingested from its `openapi.json`.
    External,
    /// The S13 workflow engine; declared now, executed later (S4-D7).
    Workflow,
}

impl ActionKind {
    /// The spelling used in the manifest, the OpenAPI extension and `action_registry.kind`.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Internal => "internal",
            Self::External => "external",
            Self::Workflow => "workflow",
        }
    }
}

pub use conveyor_domain::{Effect, Scope, ceiling_permits};

/// Whether a tool effect sits within a release grant's stored `max_side_effect` ceiling.
///
/// The ceiling is a [`SideEffect`] — the coarse stored vocabulary, `read < write < spend <
/// destructive` — while the tool effect is an [`Effect`], which also carries `publish` and
/// `send` between `write` and `spend`. Map the ceiling onto the `Effect` scale and compare like
/// with like, never raw ranks.
pub fn admitted_by(effect: Effect, ceiling: SideEffect) -> bool {
    let ceiling = match ceiling {
        SideEffect::Read => Effect::Read,
        SideEffect::Write => Effect::Write,
        SideEffect::Spend => Effect::Spend,
        SideEffect::Destructive => Effect::Destructive,
    };
    effect.rank() <= ceiling.rank()
}

/// How a channel asks the human before executing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Confirm {
    /// No confirmation.
    None,
    /// A card is posted and the action waits for a decision.
    Card,
    /// A card that requires a typed confirmation phrase.
    CardTyped,
}

impl Confirm {
    /// The spelling used in the manifest.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Card => "card",
            Self::CardTyped => "card-typed",
        }
    }
}

/// The scope a caller's tenant resolution is confined to.
///
/// `Self` is spelled `Self_` because it is a Rust keyword; the spelling on the wire is
/// `self`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tenancy {
    /// Only the caller's own principal.
    Self_,
    /// The caller's tenant.
    Tenant,
    /// One project inside the tenant.
    Project,
    /// Above every tenant.
    Platform,
}

impl Tenancy {
    /// The spelling used in the manifest.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Self_ => "self",
            Self::Tenant => "tenant",
            Self::Project => "project",
            Self::Platform => "platform",
        }
    }
}

/// What a compiled handler returns: its output document plus the success status and any
/// response header the action's contract declares.
///
/// The default is `200` with no header — every S04 action returns `HandlerOutput::ok`, which
/// the `#[action]` macro wraps automatically. An action whose contract says otherwise
/// (`cards.create` is `201 + ETag`, `cards.archive` is `204`) declares it by returning
/// `HandlerOutput<T>` directly; the macro reads the inner `T` as the output schema, so the
/// OpenAPI operation and the MCP tool still describe the action's own document and not this
/// transport envelope.
#[derive(Clone, Debug)]
pub struct HandlerOutput<T = Value> {
    /// The action's output document.
    pub value: T,
    /// The HTTP status a successful invocation returns.
    pub status: u16,
    /// An `ETag` header value, when the contract declares one.
    pub etag: Option<String>,
}

impl<T> HandlerOutput<T> {
    /// `200` with no header — the ordinary success.
    pub fn ok(value: T) -> Self {
        Self {
            value,
            status: 200,
            etag: None,
        }
    }

    /// `201 Created`.
    pub fn created(value: T) -> Self {
        Self {
            value,
            status: 201,
            etag: None,
        }
    }

    /// `204 No Content`. The output document is discarded.
    pub fn no_content(value: T) -> Self {
        Self {
            value,
            status: 204,
            etag: None,
        }
    }

    /// Attach an `ETag` value (the representation's `version`).
    pub fn with_etag(mut self, etag: impl Into<String>) -> Self {
        self.etag = Some(etag.into());
        self
    }
}

/// The handler future a compiled action returns. The transaction is borrowed, so the
/// handler cannot outlive it (a detached write would escape the invocation's rollback).
pub type HandlerFuture<'a> = std::pin::Pin<
    Box<dyn std::future::Future<Output = Result<HandlerOutput, ActionError>> + Send + 'a>,
>;

/// An internal handler: `(transaction, context, validated input) -> output`.
pub type HandlerFn = for<'a> fn(&'a mut sqlx::PgConnection, HandlerCtx, Value) -> HandlerFuture<'a>;

/// A detached handler's future. It borrows **only the pool**, never a transaction: the point of
/// this kind is that no invocation transaction is held while the work runs (#1735 P3).
pub type DetachedFuture<'a> = std::pin::Pin<
    Box<dyn std::future::Future<Output = Result<HandlerOutput, ActionError>> + Send + 'a>,
>;

/// A detached handler: `(pool, context, validated input) -> output`.
///
/// The engine claims the idempotency key in a short transaction, commits it, lets this future run
/// with the pool, then records the invocation and audit in a second short transaction. Reachable
/// only with [`crate::invoke::Authority::Internal`]: the benchmark sandbox tools are agent-loop
/// only, and no HTTP or MCP caller may reach them.
pub type DetachedFn = for<'a> fn(&'a sqlx::PgPool, HandlerCtx, Value) -> DetachedFuture<'a>;

/// Where the work happens.
#[derive(Clone)]
pub enum HandlerRef {
    /// A compiled handler in this binary.
    Internal(HandlerFn),
    /// A service operation. `path` is the operation's path in the service's own document;
    /// the base URL is configuration (`<SERVICE>_URL`), never compiled in.
    External {
        /// The service key (`fixtures`).
        service: Cow<'static, str>,
        /// The HTTP method the operation uses.
        method: Cow<'static, str>,
        /// The operation path.
        path: Cow<'static, str>,
        /// The name of a per-tenant sealed secret whose value is sent as the bearer. `None`
        /// for an unauthenticated service. The engine opens it under the caller's tenant; a
        /// missing secret is a typed `503`, never an unauthenticated call — unless
        /// `auth_optional` is set.
        auth: Option<Cow<'static, str>>,
        /// When true, an absent secret sends **no** bearer instead of refusing with a `503`.
        /// It is for services with a tenant-BYO credential: the tenant may have registered one
        /// (`secrets.create`/`rotate`), and the service itself is the one that decides whether
        /// an anonymous call is acceptable. The engine never substitutes a platform token.
        auth_optional: bool,
        /// When set, the request is `multipart/form-data` carrying one document's bytes instead of
        /// a JSON body. The document is named by an input member, fetched under the caller's
        /// tenant and hash-verified exactly as a documents byte route does — the service never
        /// receives a store credential or a URL.
        upload: Option<Upload>,
    },
    /// No handler yet: S13's engine.
    Workflow,
    /// The tool broker (`tools.call`, SPEC_V2 §11.3; T13). The engine resolves the run's tool
    /// binding and dispatches the pinned tool version through its declared external action. The
    /// resolved tool's effect is **data on the version row**, so this static spec declares the
    /// dispatcher's own effect and the broker enforces the real ceiling and destructive gate.
    Broker,
    /// A registered tool destination (T15, SPEC_V2 §11.3 step 5, §11.5). `tools.dispatch`
    /// resolves the `tool_source` row the broker pinned and calls it — the URL comes from the
    /// reviewed registration, never from the call. Reachable only with
    /// [`crate::invoke::Authority::Internal`]; a direct HTTP/MCP caller is refused.
    ToolDestination,
    /// A handler dispatched on the pool with no invocation transaction held (#1735 P3). The case
    /// sandbox tools run a Kubernetes exec that can outlive a statement timeout, so their work
    /// must not sit inside the mutation's transaction. Reachable only with
    /// [`crate::invoke::Authority::Internal`]; a direct HTTP/MCP caller is refused.
    Detached(DetachedFn),
}

impl std::fmt::Debug for HandlerRef {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Internal(_) => write!(f, "HandlerRef::Internal"),
            Self::External {
                service,
                method,
                path,
                ..
            } => write!(f, "HandlerRef::External({service} {method} {path})"),
            Self::Workflow => write!(f, "HandlerRef::Workflow"),
            Self::Broker => write!(f, "HandlerRef::Broker"),
            Self::ToolDestination => write!(f, "HandlerRef::ToolDestination"),
            Self::Detached(_) => write!(f, "HandlerRef::Detached"),
        }
    }
}

/// A document to upload with an external call, as `multipart/form-data`.
///
/// The service contract decides the field name; the action's input decides which document. Neither
/// is inferred, because a service that silently accepted the wrong part name would answer with a
/// transcript of nothing rather than an error.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Upload {
    /// The input member that names the document (a UUID string).
    pub input: &'static str,
    /// The multipart field name the service expects.
    pub field: &'static str,
}

/// The copilot's tier for an action (S10 §5.2; fr's `PROJECT_AGENT_CORE` / `PROJECT_AGENT_SEARCHABLE`).
///
/// A hint, not a filter: the surface is still the scope-and-kind projection, so an action with no
/// tier is reachable — it is only absent from the model's short list. Tier lists that lived outside
/// `ActionSpec` were a second registry (S10 trap 1), which is why this lives here.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AgentTier {
    /// No copilot hint declared.
    #[default]
    None,
    /// Always offered to the copilot's model.
    Core,
    /// Offered through search rather than in the short list.
    Searchable,
}

impl AgentTier {
    /// The spelling used in the manifest's `agent` extension.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Core => "core",
            Self::Searchable => "searchable",
        }
    }

    /// Parse the manifest spelling; `None` for anything else.
    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "none" => Some(Self::None),
            "core" => Some(Self::Core),
            "searchable" => Some(Self::Searchable),
            _ => None,
        }
    }
}

/// How the copilot exposes an action (S10-D1: a defaulted `ActionSpec` field, never a second table).
///
/// Deliberately **not** part of [`ActionSpec::canonical`]: the hash is the contract every transport
/// reproduces, and a display hint is not part of the contract. Keeping it out also means the 187
/// existing action hashes do not move when a hint is declared.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AgentHints {
    /// The fr surface tier.
    pub tier: AgentTier,
    /// Whether a copilot tool call must become a proposal even when the effect alone would not
    /// (S10 §5.3). `effect = destructive` and `confirm != none` propose regardless.
    pub proposal_required: bool,
}

/// One external action's response, materialised as a tenant document (S09 §5.2, §11.4).
///
/// The engine owns the external call, so it also owns the artefact that call produced: a handler-side
/// writer would be a second path for the same fact, exactly as with the `inference_call` row. The
/// bytes travel as base64 inside the service's JSON response (CONTRACT §6), and the engine writes
/// them to the object store, inserts the document row and adds a `document` member to the response the
/// caller receives.
///
/// Deliberately **not** part of [`ActionSpec::canonical`]: it describes what the engine does with a
/// response, not the wire contract of the operation itself — the same reasoning as
/// [`ActionSpec::captures_usage`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Artefact {
    /// The dotted path into the response JSON holding the payload, e.g. `"data.0.b64_json"`.
    pub field: &'static str,
    /// How that member carries the bytes.
    pub encoding: ArtefactEncoding,
    /// The MIME type declared on the document. It must be on `documents`' allowlist and must match
    /// the decoded bytes.
    pub content_type: &'static str,
    /// The document title.
    pub title: &'static str,
}

/// How an [`Artefact`]'s bytes travel in the service's JSON response.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ArtefactEncoding {
    /// A base64 string — every binary payload, and the shape CONTRACT §6 names.
    Base64,
    /// A UTF-8 string carried verbatim: a transcript, a script, a rendered document already in text.
    Utf8,
}

/// How a destructive call's approval target is computed from its input (#282, SPEC_V2 §11.4),
/// and the name the action declares for that computation.
///
/// The `#[crate::action]` macro wraps the action's own typed target function, so `compute` is a
/// plain `fn(&Value) -> Result<String, String>` and the invoke boundary can compute the target
/// for any destructive action without knowing its input type. `name` is the `approval_target`
/// attribute's value: the computed target depends on an invocation input, so `actions.describe`
/// — which has no input to compute one from — reports the declared target name instead.
#[derive(Clone, Copy)]
pub struct ApprovalTarget {
    /// The target function's declared name (`approval_target = "<name>"`).
    pub name: &'static str,
    /// Computes the canonical target from an invocation's input.
    pub compute: fn(&serde_json::Value) -> Result<String, String>,
}

impl std::fmt::Debug for ApprovalTarget {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ApprovalTarget")
            .field("name", &self.name)
            .finish_non_exhaustive()
    }
}

/// One invocable operation. Exactly §5.1's fields.
#[derive(Clone, Debug)]
pub struct ActionSpec {
    /// `<plural resource>.<verb>`, exactly one dot (CONTRACT §6). Borrowed for a compiled
    /// action, owned for an imported one.
    pub name: Cow<'static, str>,
    /// The integer version; not part of the name.
    pub version: u32,
    /// Internal, external or workflow.
    pub kind: ActionKind,
    /// The request schema (schemars, or the imported document).
    pub input: SchemaRef,
    /// The response schema (schemars, or the imported document).
    pub output: SchemaRef,
    /// The scopes a caller must hold (all of them). Empty for an imported action: the tenant's
    /// approve gate is its control.
    pub scopes: Cow<'static, [Scope]>,
    /// Whether replaying the same key is safe.
    pub idempotent: bool,
    /// The caller's deadline, in milliseconds.
    pub timeout_ms: u32,
    /// Read, write or destructive.
    pub effect: Effect,
    /// How this action's approval target is computed from its input (#282). `None` means the
    /// action declares no target and is therefore not gated at the invoke boundary; the
    /// burn-down test names every destructive action still in that state.
    pub approval_target: Option<ApprovalTarget>,
    /// Confirmation mode for channels.
    pub confirm: Confirm,
    /// The resolution scope.
    pub tenancy: Tenancy,
    /// The copilot's hints; defaulted, and never part of [`ActionSpec::canonical`].
    pub agent: AgentHints,
    /// Whether `/mcp` may run this action as a task (`tasks/*`, S06c). The action itself is the
    /// task's *start* operation; the task id is the run it created. Defaulted by the derive
    /// (`task = true`); like [`ActionSpec::agent`], it is **not** part of [`ActionSpec::canonical`],
    /// so declaring it does not move an operation's hash.
    pub task_capable: bool,
    /// Whether the engine writes an `inference_call` ledger row for this action's successful
    /// external call (S16). Defaulted by the derive; like [`ActionSpec::agent`] and
    /// [`ActionSpec::task_capable`], it is **not** part of [`ActionSpec::canonical`], so declaring
    /// it does not move an operation's hash.
    pub captures_usage: bool,
    /// The response member the engine materialises as a tenant document, when the action produces
    /// one. Defaulted by the derive to `None`; like [`ActionSpec::captures_usage`], it is **not**
    /// part of [`ActionSpec::canonical`].
    pub artefact: Option<Artefact>,
    /// Where the work happens.
    pub handler: HandlerRef,
}

impl ActionSpec {
    /// The input schema as JSON (the same value the OpenAPI operation and the MCP tool
    /// carry).
    pub fn input_schema(&self) -> Value {
        self.input.json()
    }

    /// The output schema as JSON.
    pub fn output_schema(&self) -> Value {
        self.output.json()
    }

    /// `[<scope>, …]` in declaration order.
    pub fn scope_names(&self) -> Vec<&str> {
        self.scopes.iter().map(|s| s.as_str()).collect()
    }

    /// The name as a `&'static str`: a compiled action borrows it; an imported name is interned
    /// once per distinct value (bounded by the tenant's approved registry).
    pub fn static_name(&self) -> &'static str {
        match &self.name {
            Cow::Borrowed(name) => name,
            Cow::Owned(_) => crate::resolve::intern_name(&self.name),
        }
    }

    /// The MCP tool name: `.` → `_` (CONTRACT §6). Not injective; the registry asserts it.
    pub fn mcp_name(&self) -> String {
        self.name.replace('.', "_")
    }

    /// The one canonical contract projection [`spec_hash`] hashes.
    pub fn canonical(&self) -> Value {
        json!({
            "name": self.name,
            "version": self.version,
            "kind": self.kind.as_str(),
            "scopes": self.scope_names(),
            "idempotent": self.idempotent,
            "timeout_ms": self.timeout_ms,
            "effect": self.effect.as_str(),
            "confirm": self.confirm.as_str(),
            "tenancy": self.tenancy.as_str(),
            "input": self.input_schema(),
            "output": self.output_schema(),
        })
    }

    /// The contract hash: sha256 over [`ActionSpec::canonical`].
    pub fn spec_hash(&self) -> String {
        sha256_hex(&serde_json::to_vec(&self.canonical()).unwrap_or_default())
    }

    /// Whether a caller holding `role` may invoke it (all declared scopes held).
    pub fn permits(&self, role: Role) -> bool {
        self.scopes.iter().all(|scope| scope.granted_to(role))
    }

    /// Whether a role holds every scope, with the tenant's stored overrides applied.
    pub fn permits_with(&self, role: Role, policy: &conveyor_auth::ScopePolicy) -> bool {
        self.scopes
            .iter()
            .all(|scope| policy.allows(scope.as_str(), scope.granted_to(role)))
    }

    /// Whether the caller's **session** holds every scope this action needs.
    ///
    /// The compiled table is the default; a tenant's stored `tenant_role_scope` row overrides it.
    /// This is the predicate HTTP, `/mcp`, the agent surface, the copilot proposal and process
    /// publish should call — `permits(role)` exists for tests and for a caller with no session.
    pub fn permits_session(&self, session: &Session) -> bool {
        self.permits_with(session.role, &session.policy)
    }

    /// Whether a machine connector authority may invoke it (S06d).
    ///
    /// The grant (tenant override or compiled default) **and** the floor must both pass. The
    /// floor is computed from this spec's own declaration, never from the role table, so a
    /// channel's `kata_executor` membership cannot widen a grant.
    pub fn permits_channel(&self, authority: &conveyor_auth::ChannelAuthority) -> bool {
        !self.machine_forbidden() && crate::channel::allows(authority, &self.name)
    }

    /// Whether this action is closed to **every** machine channel, whatever a tenant stores.
    ///
    /// Three independent reasons, all structural rather than name-list-only where possible:
    /// the `evals:approve` scope (a scope a machine holds cannot be a sign-off, CONTRACT §20),
    /// an administrative resource (including `channels`, which would let a grant rewrite
    /// grants), and the explicit held-out reads that declare an ordinary read scope.
    pub fn machine_forbidden(&self) -> bool {
        self.scopes
            .iter()
            .any(|scope| crate::channel::is_denied_scope(scope.as_str()))
            || crate::channel::is_denied_action(&self.name)
            || crate::channel::is_denied_resource(crate::channel::resource_of(&self.name))
    }

    /// The literal route path `POST /api/actions/<name>/invocations`.
    pub fn route_path(&self) -> String {
        format!("/api/actions/{}/invocations", self.name)
    }

    /// The OpenAPI operation id (also the MCP-adjacent identifier).
    pub fn operation_id(&self) -> String {
        format!("{}_invoke", self.name.replace('.', "_"))
    }
}

/// A schemars `Schema` as the JSON value the projections embed.
pub fn schema_json(schema: Schema) -> Value {
    serde_json::to_value(schema).unwrap_or(Value::Null)
}

/// sha256, lowercase hex.
pub fn sha256_hex(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    let mut out = String::with_capacity(64);
    for byte in digest {
        out.push_str(&format!("{byte:02x}"));
    }
    out
}

/// `<plural>.<verb>`, exactly one dot, both halves lower_snake_case (CONTRACT §6).
pub fn validate_name(name: &str) -> Result<(), String> {
    let Some((resource, verb)) = name.split_once('.') else {
        return Err("must be exactly <resource>.<verb>".into());
    };
    if verb.contains('.') {
        return Err("must contain exactly one dot".into());
    }
    let word = |s: &str| {
        !s.is_empty()
            && s.bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
    };
    if !word(resource) {
        return Err(format!("resource {resource:?} is not lower_snake_case"));
    }
    if !word(verb) {
        return Err(format!("verb {verb:?} is not lower_snake_case"));
    }
    Ok(())
}

/// The MCP tool-name grammar: `^[a-z0-9_]{1,64}$`.
pub fn validate_mcp_name(name: &str) -> Result<(), String> {
    if name.is_empty() || name.len() > 64 {
        return Err(format!(
            "MCP tool name {name:?} must be 1–64 characters, got {}",
            name.len()
        ));
    }
    if !name
        .bytes()
        .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
    {
        return Err(format!(
            "MCP tool name {name:?} is outside ^[a-z0-9_]{{1,64}}$"
        ));
    }
    Ok(())
}

/// A parsed `{"input": …}` invocation body.
pub fn envelope_input(body: &Value) -> Option<&Value> {
    body.get("input")
}

/// Scope → whether the role holds every one. Kept as a free function so the MCP filter and
/// the HTTP check call the same code.
pub fn scopes_permitted(scopes: &[Scope], role: Role) -> bool {
    scopes.iter().all(|scope| scope.granted_to(role))
}

/// A map from MCP tool name → action name, for boot-time collision detection.
pub fn mcp_collisions<'a>(
    names: impl IntoIterator<Item = &'a str>,
) -> BTreeMap<String, Vec<&'a str>> {
    let mut seen: BTreeMap<String, Vec<&'a str>> = BTreeMap::new();
    for name in names {
        seen.entry(name.replace('.', "_")).or_default().push(name);
    }
    seen.retain(|_, actions| actions.len() > 1);
    seen
}

// ── input validation ────────────────────────────────────────────────────────────────────

/// One field-level validation failure (the same type the problem document carries, and the same
/// type `capabilities.get` returns as `blocking[]`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct FieldError {
    /// The input member that failed.
    pub field: String,
    /// A stable slug (`required`, `invalid_type`, `unknown_field`, `invalid_value`).
    pub code: String,
    /// What was wrong.
    pub detail: String,
}

/// Validate `value` against a schemars schema.
///
/// The validator reads the SAME `Schema` value the OpenAPI operation and MCP tool embed,
/// so a refusal here and the published contract cannot disagree. It deliberately covers
/// the JSON-Schema subset schemars emits for our documents: `$ref` into `$defs`,
/// `allOf` (a flattened shared envelope), `anyOf`/`oneOf` (an `Option<T>`, and a closed
/// enum's `oneOf` of `const` branches), `required`, `properties`, `additionalProperties`,
/// `type`, `enum` and `const`. Anything outside that subset is accepted rather than
/// guessed — the typed deserialization after this is the second belt.
///
/// The answer is bounded: at most 32 errors, each with a bounded field name and detail. The check
/// stops at the first error past that number, and the last error listed says that there are more.
///
/// A validation never yields. One that needs more than [`SMALL_WORK`] therefore starts again
/// outside the runtime's workers, so that a process with one worker thread keeps answering, and
/// waits for [`LARGE`].
pub fn validate_input(schema: &Value, value: &Value) -> Vec<FieldError> {
    LARGE.validate_input(schema, value)
}

/// [`validate_input`] for a request of `tenant`. A large validation without a place in [`LARGE`]
/// is refused with a `503` that names when to come back; a small one is always answered.
///
/// The tenant is the one the caller acts in, never one the input names.
pub fn validate_request(
    tenant: TenantId,
    schema: &Value,
    value: &Value,
) -> Result<Vec<FieldError>, ActionError> {
    LARGE.validate_request(tenant, schema, value)
}

/// The large validations of this process.
static LARGE: LargeValidations = LargeValidations::idle();

/// Large validations that take turns. The process has one of these; a test has its own, so that
/// what it holds does not touch the other tests of its process.
#[doc(hidden)]
#[derive(Debug)]
pub struct LargeValidations {
    /// Held by the one that runs. The others wait outside the runtime's workers. A validation
    /// invokes nothing, awaits nothing and takes no other lock, so its holder always ends.
    turn: Mutex<()>,
    /// One place for each one of a request that runs or waits, by the tenant that has it.
    places: Mutex<Vec<TenantId>>,
}

/// No large validation runs while this is held.
#[doc(hidden)]
#[derive(Debug)]
pub struct Turn<'a> {
    _turn: MutexGuard<'a, ()>,
}

/// The place of one large validation. It is free again when this is dropped, however that one ends.
#[doc(hidden)]
#[derive(Debug)]
pub struct Place<'a> {
    of: &'a LargeValidations,
    tenant: TenantId,
}

impl Drop for Place<'_> {
    fn drop(&mut self) {
        let mut places = self.of.places();
        let mine = places.iter().position(|tenant| *tenant == self.tenant);
        if let Some(mine) = mine {
            places.swap_remove(mine);
        }
    }
}

impl LargeValidations {
    /// None runs and every place is free.
    pub const fn idle() -> Self {
        Self {
            turn: Mutex::new(()),
            places: Mutex::new(Vec::new()),
        }
    }

    /// Take the turn, once the validation that has it has ended.
    pub fn hold_turn(&self) -> Turn<'_> {
        Turn {
            _turn: self.turn.lock().unwrap_or_else(PoisonError::into_inner),
        }
    }

    /// Take a place for `tenant`, or `None` when all are taken or the tenant has its share.
    pub fn hold_place(&self, tenant: TenantId) -> Option<Place<'_>> {
        let mut places = self.places();
        let held = places.iter().filter(|holder| **holder == tenant).count();
        if places.len() >= MAX_LARGE || held >= MAX_LARGE_PER_TENANT {
            return None;
        }
        places.push(tenant);
        Some(Place { of: self, tenant })
    }

    /// How many places are taken.
    pub fn places_taken(&self) -> usize {
        self.places().len()
    }

    /// The list is whole between two statements, so a panic elsewhere leaves nothing to repair.
    fn places(&self) -> MutexGuard<'_, Vec<TenantId>> {
        self.places.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// [`validate_input`], taking turns here.
    pub fn validate_input(&self, schema: &Value, value: &Value) -> Vec<FieldError> {
        let small = checked(schema, value, SMALL_WORK);
        if !small.exhausted {
            return small.errors;
        }
        drop(small);
        self.validate_large(schema, value)
    }

    /// [`validate_request`], with a place here.
    pub fn validate_request(
        &self,
        tenant: TenantId,
        schema: &Value,
        value: &Value,
    ) -> Result<Vec<FieldError>, ActionError> {
        let small = checked(schema, value, SMALL_WORK);
        if !small.exhausted {
            return Ok(small.errors);
        }
        drop(small);
        let Some(_place) = self.hold_place(tenant) else {
            let mut error = ActionError::new(
                503,
                "validation_busy",
                "too many large inputs are being checked; try again shortly",
            );
            error.retry_after_secs = Some(5);
            return Err(error);
        };
        Ok(self.validate_large(schema, value))
    }

    /// A validation with the whole budget, outside the runtime's workers, once it is its turn.
    fn validate_large(&self, schema: &Value, value: &Value) -> Vec<FieldError> {
        let large = || {
            let _turn = self.hold_turn();
            validate_now(schema, value)
        };
        // `block_in_place` panics on a runtime that has only the current thread.
        match Handle::try_current() {
            Ok(runtime) if runtime.runtime_flavor() == RuntimeFlavor::MultiThread => {
                tokio::task::block_in_place(large)
            }
            _ => large(),
        }
    }
}

/// [`validate_input`] on this thread, with the whole budget.
fn validate_now(schema: &Value, value: &Value) -> Vec<FieldError> {
    checked(schema, value, MAX_WORK).errors
}

/// The most large validations of requests that run or wait at once. A waiting one holds a thread,
/// and in some callers a database connection, of which a process has
/// `conveyor_store::MAX_CONNECTIONS`.
const MAX_LARGE: usize = 5;

const _: () = assert!(MAX_LARGE * 2 <= conveyor_store::MAX_CONNECTIONS as usize);

/// The most of them one tenant has, so that it leaves places for the others.
const MAX_LARGE_PER_TENANT: usize = 2;

const _: () = assert!(MAX_LARGE_PER_TENANT < MAX_LARGE);

/// The most errors one validation reports.
const MAX_ERRORS: usize = 32;

/// The most bytes of an error's detail, before the mark of a cut.
const MAX_DETAIL_BYTES: usize = 1_000;

/// The most bytes of an error's field name, before the mark of a cut.
const MAX_FIELD_BYTES: usize = 300;

/// The most levels of arrays and objects in an input.
const MAX_LEVELS: usize = 64;

/// The most members and items in an input, at every level together. The largest known input is a
/// workbook of 250,000 cells (`conveyor_sheets::MAX_CELLS`), which is a little over a million
/// when every cell is a detailed one.
const MAX_VALUES: usize = 2_000_000;

/// The most levels of schema one validation descends, branches included. A schema that refers to
/// itself without descending into the value ends here.
const MAX_SCHEMA_LEVELS: usize = 128;

/// The most work one validation does. Checking one value against one schema is one unit, and a
/// value is checked once for each branch it is offered to, so this is a multiple of
/// [`MAX_VALUES`]. Work that grows with the schema or with a text is charged on top.
const MAX_WORK: usize = 10_000_000;

/// The most work of a validation that stays on the thread that asked for it, a fortieth of
/// [`MAX_WORK`]. An ordinary input takes less, also with a few patterns in its schema.
const SMALL_WORK: usize = MAX_WORK / 40;

/// How many entries of a schema's list (`enum`, `required`, `properties`, `type`) are one unit of
/// work.
const ENTRIES_PER_UNIT: usize = 8;

/// How many bytes of a text that is counted or compared, of a name in the schema, or of a `$ref`,
/// are one unit of work.
const BYTES_PER_UNIT: usize = 64;

/// How many segments of a `$ref` are one unit of work. An ordinary reference has two or three.
const SEGMENTS_PER_UNIT: usize = 4;

/// The sizes a `pattern` is compiled at, smallest first, and the work of each attempt. The last
/// is the default limit of `regex`, so every pattern that compiles by default compiles here.
const PATTERN_SIZES: [(usize, usize); 4] = [
    (4 * 1024, PATTERN_WORK / 5),
    (64 * 1024, PATTERN_WORK),
    (1024 * 1024, 2 * PATTERN_WORK),
    (10 * 1024 * 1024, 10 * PATTERN_WORK),
];

/// The work of compiling a `pattern` of an ordinary size.
const PATTERN_WORK: usize = 100_000;

/// The work of parsing one byte of a `pattern`. The size limit applies only after parsing.
const PATTERN_LENGTH_WORK: usize = 200;

/// Matching takes the length of the text times the size of the pattern. For each byte of the text
/// this many bytes of compiled pattern are one unit of work.
const PATTERN_BYTES_PER_UNIT: usize = 4096;

/// The most memory the compiled patterns of one validation keep. One that does not fit in it is
/// compiled each time.
const KEPT_PATTERN_BYTES: usize = 96 * 1024 * 1024;

/// The most memory a lazy DFA of a pattern takes. There are two, one for each direction.
const PATTERN_CACHE_BYTES: usize = 512 * 1024;

/// A match whose text and pattern multiply to more than this gets working memory of its own,
/// which ends with the match. The work it is charged pays for building that. For a smaller match
/// this also limits the list of places a match without a DFA still has to try.
const KEPT_MATCH_BYTES: usize = 256 * 1024;

/// What a pattern compiled at `size` is counted at: its automaton in both directions, the sets
/// of states a match without a DFA keeps, both lazy DFAs, and the list of [`KEPT_MATCH_BYTES`],
/// which doubles as it grows.
const fn pattern_bytes(size: usize) -> usize {
    4 * size + 2 * PATTERN_CACHE_BYTES + 2 * KEPT_MATCH_BYTES
}

/// What the last error listed says when there are more.
const MORE_ERRORS: &str = " (more errors were found; only the first ones are listed)";

/// The state of one validation.
struct Check<'a> {
    root: &'a Value,
    errors: Vec<FieldError>,
    /// An error was found past [`MAX_ERRORS`].
    more: bool,
    /// The value is offered to one branch, which only has to accept or refuse it.
    probing: bool,
    /// The branch being probed refused the value.
    refused: bool,
    /// [`MAX_SCHEMA_LEVELS`] or `max_work` was reached.
    exhausted: bool,
    level: usize,
    work: usize,
    max_work: usize,
    /// The schemas with an `allOf`, merged, by where the schema stands. Every schema stands in
    /// `root` or in one of these, and neither moves while the validation runs.
    merged: HashMap<*const Value, Rc<Value>>,
    patterns: HashMap<String, Option<Rc<Pattern>>>,
    /// What `patterns` is counted at.
    pattern_bytes: usize,
}

/// A compiled `pattern`, and the size it was compiled at.
struct Pattern {
    /// A set of one, because a set keeps no capture groups. A table of every group for every
    /// state would grow with the square of the pattern.
    regex: regex::RegexSet,
    size: usize,
}

impl Check<'_> {
    /// Whether looking further cannot change the answer.
    fn done(&self) -> bool {
        self.more || self.refused || self.exhausted
    }

    fn spend(&mut self, work: usize) {
        self.work = self.work.saturating_add(work);
        if self.work > self.max_work {
            self.exhausted = true;
        }
    }

    /// Whether `text` matches `pattern`. A pattern that does not compile matches everything.
    fn matches(&mut self, pattern: &str, text: &str) -> bool {
        self.spend(pattern.len() / BYTES_PER_UNIT);
        let kept = self.patterns.get(pattern).cloned();
        let compiled = match kept {
            Some(compiled) => compiled,
            None => {
                let compiled = self.compile(pattern).map(Rc::new);
                if self.exhausted {
                    return true;
                }
                let size = compiled.as_ref().map_or(0, |compiled| compiled.size);
                let kept = self.pattern_bytes + pattern_bytes(size);
                if kept <= KEPT_PATTERN_BYTES {
                    self.pattern_bytes = kept;
                    self.patterns.insert(pattern.to_owned(), compiled.clone());
                }
                compiled
            }
        };
        let Some(compiled) = compiled else {
            return true;
        };
        // An empty text still walks the start of the whole pattern.
        self.spend(
            text.len()
                .saturating_add(1)
                .saturating_mul(compiled.size / PATTERN_BYTES_PER_UNIT),
        );
        if self.exhausted {
            return true;
        }
        if compiled.size.saturating_mul(text.len().saturating_add(1)) > KEPT_MATCH_BYTES {
            // A clone shares the automaton and has working memory of its own.
            compiled.regex.clone().is_match(text)
        } else {
            compiled.regex.is_match(text)
        }
    }

    /// Compile `pattern` at the smallest size that holds it.
    fn compile(&mut self, pattern: &str) -> Option<Pattern> {
        for (size, work) in PATTERN_SIZES {
            self.spend(work.saturating_add(pattern.len().saturating_mul(PATTERN_LENGTH_WORK)));
            if self.exhausted {
                return None;
            }
            match regex::RegexSetBuilder::new([pattern])
                .size_limit(size)
                .dfa_size_limit(PATTERN_CACHE_BYTES)
                .build()
            {
                Ok(regex) => return Some(Pattern { regex, size }),
                Err(regex::Error::CompiledTooBig(_)) => {}
                Err(_) => return None,
            }
        }
        None
    }

    /// Whether two values are equal, charged by what is compared.
    fn same(&mut self, left: &Value, right: &Value) -> bool {
        match (left, right) {
            (Value::String(left), Value::String(right)) => {
                if left.len() != right.len() {
                    return false;
                }
                self.spend(left.len() / BYTES_PER_UNIT);
                !self.exhausted && left == right
            }
            (Value::Array(left), Value::Array(right)) => {
                left.len() == right.len()
                    && left.iter().zip(right).all(|(left, right)| {
                        self.spend(1);
                        !self.exhausted && self.same(left, right)
                    })
            }
            (Value::Object(left), Value::Object(right)) => {
                left.len() == right.len()
                    && left.iter().all(|(name, left)| {
                        self.spend(1 + name.len() / BYTES_PER_UNIT);
                        !self.exhausted
                            && right.get(name).is_some_and(|right| self.same(left, right))
                    })
            }
            _ => left == right,
        }
    }

    fn fail(&mut self, path: &str, code: &str, detail: std::fmt::Arguments<'_>) {
        if self.probing {
            self.refused = true;
        } else if self.errors.len() >= MAX_ERRORS {
            self.more = true;
        } else {
            self.errors.push(FieldError {
                field: if path.is_empty() {
                    "body".into()
                } else {
                    path.to_owned()
                },
                code: code.to_owned(),
                detail: clipped(MAX_DETAIL_BYTES, detail),
            });
        }
    }
}

fn checked<'a>(schema: &'a Value, value: &Value, max_work: usize) -> Check<'a> {
    let mut check = Check {
        root: schema,
        errors: Vec::new(),
        more: false,
        probing: false,
        refused: false,
        exhausted: false,
        level: 0,
        work: 0,
        max_work,
        merged: HashMap::new(),
        patterns: HashMap::new(),
        pattern_bytes: 0,
    };
    let mut room = MAX_VALUES.min(max_work);
    if !within(value, MAX_LEVELS, &mut room) {
        check.exhausted = true;
        check.fail(
            "",
            "invalid_value",
            format_args!(
                "is nested more than {MAX_LEVELS} levels deep or holds more than {MAX_VALUES} \
                 values"
            ),
        );
        return check;
    }
    validate_at(schema, value, "", &mut check);
    if check.exhausted {
        check.errors.clear();
        check.fail(
            "",
            "invalid_value",
            format_args!("is too large or too deeply nested to check against its schema"),
        );
    } else if check.more
        && let Some(last) = check.errors.last_mut()
    {
        last.detail.push_str(MORE_ERRORS);
    }
    check
}

/// Whether `value` has at most `levels` levels of arrays and objects and at most `room` members
/// and items. It descends no further than that.
fn within(value: &Value, levels: usize, room: &mut usize) -> bool {
    let held = match value {
        Value::Array(items) => items.len(),
        Value::Object(members) => members.len(),
        _ => return true,
    };
    if levels == 0 || held > *room {
        return false;
    }
    *room -= held;
    match value {
        Value::Array(items) => items.iter().all(|item| within(item, levels - 1, room)),
        Value::Object(members) => members
            .values()
            .all(|member| within(member, levels - 1, room)),
        _ => true,
    }
}

/// `text`, formatted no further than `max` bytes. A cut text ends in `…`.
fn clipped(max: usize, text: std::fmt::Arguments<'_>) -> String {
    struct Clip {
        text: String,
        max: usize,
    }
    impl std::fmt::Write for Clip {
        fn write_str(&mut self, part: &str) -> std::fmt::Result {
            let room = self.max - self.text.len();
            if part.len() <= room {
                self.text.push_str(part);
                return Ok(());
            }
            self.text.push_str(&part[..part.floor_char_boundary(room)]);
            Err(std::fmt::Error)
        }
    }
    let mut clip = Clip {
        text: String::new(),
        max,
    };
    if std::fmt::Write::write_fmt(&mut clip, text).is_err() {
        clip.text.push('…');
    }
    clip.text
}

fn resolve<'a>(root: &'a Value, schema: &'a Value) -> &'a Value {
    let Some(reference) = schema.get("$ref").and_then(Value::as_str) else {
        return schema;
    };
    let Some(path) = reference.strip_prefix("#/") else {
        return schema;
    };
    let mut current = root;
    for segment in path.split('/') {
        let segment = segment.replace("~1", "/").replace("~0", "~");
        match current.get(&segment) {
            Some(next) => current = next,
            None => return schema,
        }
    }
    current
}

/// A schema as it is read: where it stands, or with its `allOf` members merged.
enum Read<'s> {
    Standing(&'s Value),
    Merged(Rc<Value>),
}

impl std::ops::Deref for Read<'_> {
    type Target = Value;

    fn deref(&self) -> &Value {
        match self {
            Self::Standing(schema) => schema,
            Self::Merged(schema) => schema,
        }
    }
}

/// `schema` with its `$ref` followed and its `allOf` merged. A schema is merged once, however
/// many values are checked against it.
fn read<'s, 'a: 's>(check: &mut Check<'a>, schema: &'s Value) -> Read<'s> {
    let root: &'s Value = check.root;
    check.spend(reference_work(schema));
    if check.exhausted {
        return Read::Standing(schema);
    }
    let schema = resolve(root, schema);
    let Some(members) = schema.get("allOf").and_then(Value::as_array) else {
        return Read::Standing(schema);
    };
    let place = std::ptr::from_ref(schema);
    if let Some(merged) = check.merged.get(&place) {
        return Read::Merged(Rc::clone(merged));
    }
    check.spend(merge_work(root, schema, members));
    if check.exhausted {
        return Read::Standing(schema);
    }
    let merged = Rc::new(merged(root, schema, members));
    check.merged.insert(place, Rc::clone(&merged));
    Read::Merged(merged)
}

/// The work of following the `$ref` of `schema`, if it has one.
fn reference_work(schema: &Value) -> usize {
    schema
        .get("$ref")
        .and_then(Value::as_str)
        .map_or(0, |reference| {
            reference.len() / BYTES_PER_UNIT + reference.matches('/').count() / SEGMENTS_PER_UNIT
        })
}

/// The work of [`merged`]: about the bytes it copies, and the comparisons of `required` names.
/// Stops counting once it is past [`MAX_WORK`].
fn merge_work(root: &Value, schema: &Value, members: &[Value]) -> usize {
    let required = |schema: &Value| {
        schema
            .get("required")
            .and_then(Value::as_array)
            .map_or(0, Vec::len)
    };
    let mut names = required(schema);
    let mut work = weight(schema);
    for member in members {
        if work > MAX_WORK {
            break;
        }
        work = work.saturating_add(reference_work(member));
        let member = resolve(root, member);
        let more = required(member);
        work = work
            .saturating_add(weight(member))
            .saturating_add(names.saturating_mul(more));
        names = names.saturating_add(more);
    }
    work
}

/// About how many bytes a copy of `value` takes.
fn weight(value: &Value) -> usize {
    let held: usize = match value {
        Value::String(text) => text.len(),
        Value::Array(items) => items.iter().map(weight).sum(),
        Value::Object(members) => members
            .iter()
            .map(|(name, member)| name.len() + weight(member))
            .sum(),
        _ => 0,
    };
    held + 64
}

/// Merge `allOf` members into one object view (the flattened-envelope case).
fn merged(root: &Value, schema: &Value, members: &[Value]) -> Value {
    let mut out = schema.clone();
    let Some(target) = out.as_object_mut() else {
        return out;
    };
    target.remove("allOf");
    for member in members {
        let member = resolve(root, member);
        if let Some(object) = member.as_object() {
            for (key, value) in object {
                match key.as_str() {
                    "required" => {
                        if let (Some(existing), Some(extra)) = (
                            target.get_mut("required").and_then(Value::as_array_mut),
                            value.as_array(),
                        ) {
                            for item in extra {
                                if !existing.contains(item) {
                                    existing.push(item.clone());
                                }
                            }
                        } else {
                            target.insert("required".into(), value.clone());
                        }
                    }
                    "properties" => {
                        if let (Some(existing), Some(extra)) = (
                            target.get_mut("properties").and_then(Value::as_object_mut),
                            value.as_object(),
                        ) {
                            for (name, schema) in extra {
                                existing
                                    .entry(name.clone())
                                    .or_insert_with(|| schema.clone());
                            }
                        } else {
                            target.insert("properties".into(), value.clone());
                        }
                    }
                    _ => {
                        target.entry(key.clone()).or_insert_with(|| value.clone());
                    }
                }
            }
        }
    }
    out
}

fn join(prefix: &str, name: &str) -> String {
    if prefix.is_empty() {
        clipped(MAX_FIELD_BYTES, format_args!("{name}"))
    } else {
        clipped(MAX_FIELD_BYTES, format_args!("{prefix}.{name}"))
    }
}

fn validate_at(schema: &Value, value: &Value, path: &str, check: &mut Check<'_>) {
    if check.done() {
        return;
    }
    check.spend(1);
    if check.exhausted || check.level >= MAX_SCHEMA_LEVELS {
        check.exhausted = true;
        return;
    }
    check.level += 1;
    validate_members(schema, value, path, check);
    check.level -= 1;
}

fn validate_members(schema: &Value, value: &Value, path: &str, check: &mut Check<'_>) {
    let schema = read(check, schema);
    let listed = |key: &str| match schema.get(key) {
        Some(Value::Array(list)) => list.len(),
        Some(Value::Object(members)) => members.len(),
        _ => 0,
    };
    let mut entries = listed("enum") + listed("type");
    if value.is_object() {
        entries += listed("required") + listed("properties");
    }
    check.spend(entries / ENTRIES_PER_UNIT);
    if check.exhausted {
        return;
    }
    let name_bytes = |key: &str| -> usize {
        match schema.get(key) {
            Some(Value::String(name)) => name.len(),
            Some(Value::Array(list)) => list.iter().filter_map(Value::as_str).map(str::len).sum(),
            Some(Value::Object(members)) => members.keys().map(String::len).sum(),
            _ => 0,
        }
    };
    let mut bytes = name_bytes("type");
    if value.is_object() {
        bytes += name_bytes("required") + name_bytes("properties");
    }
    check.spend(bytes / BYTES_PER_UNIT);
    if check.exhausted {
        return;
    }

    // `anyOf` / `oneOf`: accept when one branch accepts (an Option<T> is the common case).
    for keyword in ["anyOf", "oneOf"] {
        if let Some(branches) = schema.get(keyword).and_then(Value::as_array) {
            let mut any_ok = false;
            for branch in branches {
                let probing = std::mem::replace(&mut check.probing, true);
                validate_at(branch, value, path, check);
                check.probing = probing;
                let refused = std::mem::take(&mut check.refused);
                if check.exhausted {
                    return;
                }
                if !refused {
                    any_ok = true;
                    break;
                }
            }
            if !any_ok && check.probing {
                check.refused = true;
            } else if !any_ok {
                // Name the fields each accepted shape requires, so a refusal at the root still
                // tells the caller which selector or vocabulary member was expected.
                let mut named: Vec<String> = Vec::new();
                let mut bytes = 0;
                'branches: for branch in branches {
                    let branch = read(check, branch);
                    if let Some(required) = branch.get("required").and_then(Value::as_array) {
                        // The whole list is read, its entries that are not names included.
                        check.spend(required.len() / ENTRIES_PER_UNIT);
                        if check.exhausted {
                            return;
                        }
                        for field in required.iter().filter_map(Value::as_str) {
                            check.spend(1);
                            if check.exhausted {
                                return;
                            }
                            if bytes > MAX_DETAIL_BYTES {
                                break 'branches;
                            }
                            let field = clipped(MAX_DETAIL_BYTES, format_args!("{field}"));
                            if !named.contains(&field) {
                                bytes += field.len();
                                named.push(field);
                            }
                        }
                    }
                }
                if named.is_empty() {
                    check.fail(
                        path,
                        "invalid_value",
                        format_args!("does not match any accepted shape"),
                    );
                } else {
                    check.fail(
                        path,
                        "invalid_value",
                        format_args!(
                            "does not match any accepted shape (expected one of: {})",
                            named.join(", ")
                        ),
                    );
                }
            }
            return;
        }
    }

    if let Some(types) = schema.get("type") {
        let allowed: Vec<&str> = match types {
            Value::String(single) => vec![single.as_str()],
            Value::Array(items) => items.iter().filter_map(Value::as_str).collect(),
            _ => Vec::new(),
        };
        if !allowed.is_empty() && !allowed.iter().any(|allowed| type_matches(allowed, value)) {
            check.fail(
                path,
                "invalid_type",
                format_args!(
                    "expected {}, got {}",
                    allowed.join(" or "),
                    type_name(value)
                ),
            );
            return;
        }
    }

    if let Some(choices) = schema.get("enum").and_then(Value::as_array)
        && !choices.iter().any(|choice| check.same(choice, value))
    {
        if check.exhausted {
            return;
        }
        check.fail(
            path,
            "invalid_value",
            format_args!("must be one of {choices:?}"),
        );
        return;
    }

    // `const`: schemars renders an enum of unit variants as a `oneOf` of `const` branches, so a
    // validator that ignored `const` accepted any string for a closed enum's field.
    if let Some(expected) = schema.get("const")
        && !check.same(expected, value)
    {
        if check.exhausted {
            return;
        }
        check.fail(path, "invalid_value", format_args!("must be {expected}"));
        return;
    }

    // `pattern`, the numeric bounds and the length/item bounds: the closed-schema keywords a
    // published tool version relies on (§11.3 step 3, T13 P4). Checked here — on the same
    // validator the actions' own contracts use — so a schema-invalid tool input is refused
    // before the broker makes any network call. An unparseable `pattern` is accepted rather
    // than guessed at: publication reviews the schema, and a validator that crashed on a typo
    // would turn a data mistake into an outage.
    if let Some(text) = value.as_str() {
        if let Some(pattern) = schema.get("pattern").and_then(Value::as_str)
            && !check.matches(pattern, text)
        {
            check.fail(
                path,
                "invalid_value",
                format_args!("must match the pattern {pattern:?}"),
            );
        }
        let min = schema.get("minLength").and_then(Value::as_u64);
        let max = schema.get("maxLength").and_then(Value::as_u64);
        let mut length = 0;
        if min.is_some() || max.is_some() {
            check.spend(text.len() / BYTES_PER_UNIT);
            if check.exhausted {
                return;
            }
            length = text.chars().count() as u64;
        }
        if let Some(min) = min
            && length < min
        {
            check.fail(
                path,
                "invalid_value",
                format_args!("must be at least {min} characters"),
            );
        }
        if let Some(max) = max
            && length > max
        {
            check.fail(
                path,
                "invalid_value",
                format_args!("must be at most {max} characters"),
            );
        }
    }

    if let Some(number) = value.as_f64() {
        let bound = |key: &str| schema.get(key).and_then(Value::as_f64);
        if let Some(min) = bound("minimum")
            && number < min
        {
            check.fail(
                path,
                "invalid_value",
                format_args!("must be at least {min}"),
            );
        }
        if let Some(max) = bound("maximum")
            && number > max
        {
            check.fail(path, "invalid_value", format_args!("must be at most {max}"));
        }
        if let Some(min) = bound("exclusiveMinimum")
            && number <= min
        {
            check.fail(
                path,
                "invalid_value",
                format_args!("must be greater than {min}"),
            );
        }
        if let Some(max) = bound("exclusiveMaximum")
            && number >= max
        {
            check.fail(
                path,
                "invalid_value",
                format_args!("must be less than {max}"),
            );
        }
    }

    if let Some(array) = value.as_array() {
        if let Some(min) = schema.get("minItems").and_then(Value::as_u64)
            && (array.len() as u64) < min
        {
            check.fail(
                path,
                "invalid_value",
                format_args!("must have at least {min} items"),
            );
        }
        if let Some(max) = schema.get("maxItems").and_then(Value::as_u64)
            && (array.len() as u64) > max
        {
            check.fail(
                path,
                "invalid_value",
                format_args!("must have at most {max} items"),
            );
        }
    }

    if let Some(object) = value.as_object() {
        if let Some(required) = schema.get("required").and_then(Value::as_array) {
            for name in required.iter().filter_map(Value::as_str) {
                if check.done() {
                    return;
                }
                if !object.contains_key(name) {
                    check.fail(&join(path, name), "required", format_args!("is required"));
                }
            }
        }
        if let Some(properties) = schema.get("properties").and_then(Value::as_object) {
            for (name, member_schema) in properties {
                if check.done() {
                    return;
                }
                if let Some(member) = object.get(name) {
                    validate_at(member_schema, member, &join(path, name), check);
                }
            }
        }
        // A closed object refuses every member it does not declare, whether or not it declares
        // any. This check used to sit inside the `properties` branch, so a closed schema with no
        // `properties` map accepted every field; `tools.call` must refuse an undeclared field
        // (SPEC_V2 §11.3 step 3) regardless of how the pinned schema spells its object.
        if schema
            .get("additionalProperties")
            .and_then(Value::as_bool)
            .is_some_and(|allowed| !allowed)
        {
            let declared = schema.get("properties").and_then(Value::as_object);
            for name in object.keys() {
                if check.done() {
                    return;
                }
                if !declared.is_some_and(|properties| properties.contains_key(name)) {
                    check.fail(
                        &join(path, name),
                        "unknown_field",
                        format_args!("is not a member of this action's input"),
                    );
                }
            }
        }
    }

    if let (Some(items), Some(array)) = (schema.get("items"), value.as_array()) {
        for (index, item) in array.iter().enumerate() {
            if check.done() {
                return;
            }
            validate_at(items, item, &join(path, &index.to_string()), check);
        }
    }
}

fn type_matches(expected: &str, value: &Value) -> bool {
    match expected {
        "null" => value.is_null(),
        "boolean" => value.is_boolean(),
        "integer" => value.as_i64().is_some() || value.as_u64().is_some(),
        "number" => value.is_number(),
        "string" => value.is_string(),
        "array" => value.is_array(),
        "object" => value.is_object(),
        _ => true,
    }
}

fn type_name(value: &Value) -> &'static str {
    match value {
        Value::Null => "null",
        Value::Bool(_) => "boolean",
        Value::Number(_) => "number",
        Value::String(_) => "string",
        Value::Array(_) => "array",
        Value::Object(_) => "object",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A validation with the whole budget.
    fn full<'a>(schema: &'a Value, value: &Value) -> Check<'a> {
        checked(schema, value, MAX_WORK)
    }

    /// The errors stop at their limit, the loop over the items stops with them, and the last one
    /// says that there are more.
    #[test]
    fn a_validation_stops_at_its_error_limit() {
        let schema = json!({
            "type": "array",
            "maxItems": 2,
            "items": {"type": "object", "required": ["a", "b", "c"]},
        });
        let check = full(&schema, &json!(vec![json!({}); 5_000]));
        assert_eq!(check.errors.len(), MAX_ERRORS);
        assert_eq!(check.errors[0].detail, "must have at most 2 items");
        assert_eq!(check.errors[1].field, "0.a");
        assert_eq!(check.errors[1].detail, "is required");
        let last = &check.errors[MAX_ERRORS - 1];
        assert_eq!(last.code, "required");
        assert_eq!(last.detail, format!("is required{MORE_ERRORS}"));
        assert!(check.work <= MAX_ERRORS, "{} units", check.work);
    }

    /// Exactly as many errors as the limit are all listed, without the remark.
    #[test]
    fn a_full_list_without_more_errors_has_no_remark() {
        let schema = json!({"type": "array", "items": {"type": "integer"}});
        let mut items = vec![json!("x"); MAX_ERRORS];
        items.extend(vec![json!(1); 100]);
        let errors = validate_input(&schema, &Value::Array(items));
        assert_eq!(errors.len(), MAX_ERRORS);
        assert_eq!(
            errors[MAX_ERRORS - 1].detail,
            "expected integer, got string"
        );
    }

    /// A long vocabulary, constant, pattern, list of shapes or member name is cut.
    #[test]
    fn an_error_text_is_bounded() {
        let long = "é".repeat(5_000);
        let choices: Vec<String> = (0..5_000).map(|index| format!("choice-{index}")).collect();
        let shapes: Vec<Value> = (0..5_000)
            .map(|index| json!({"type": "object", "required": [format!("member-{index}")]}))
            .collect();
        let schema = json!({
            "type": "object",
            "additionalProperties": false,
            "required": [long],
            "properties": {
                "choice": {"enum": choices},
                "constant": {"const": long},
                "pattern": {"type": "string", "pattern": format!("^{long}$")},
                "shape": {"anyOf": shapes},
            },
        });
        let mut input = json!({"choice": "x", "constant": "x", "pattern": "x", "shape": {}});
        input[format!("n{long}")] = json!(1);
        let errors = validate_input(&schema, &input);
        assert_eq!(errors.len(), 6, "{errors:?}");
        for error in &errors {
            assert!(error.field.len() <= MAX_FIELD_BYTES + '…'.len_utf8());
            assert!(error.detail.len() <= MAX_DETAIL_BYTES + '…'.len_utf8());
        }
        let choice = errors.iter().find(|error| error.field == "choice");
        assert!(choice.is_some_and(|error| {
            error
                .detail
                .starts_with("must be one of [String(\"choice-0\")")
                && error.detail.ends_with('…')
        }));
    }

    #[test]
    fn a_text_is_cut_at_a_character() {
        let (start, end, accent) = ("ab", "cde", "é");
        assert_eq!(clipped(5, format_args!("{start}{end}")), "abcde");
        assert_eq!(clipped(4, format_args!("{start}{end}")), "abcd…");
        assert_eq!(clipped(3, format_args!("{start}{accent}")), "ab…");
    }

    /// The size and nesting of an input are read before its schema.
    #[test]
    fn a_deeply_nested_input_is_refused_before_its_schema_is_read() {
        let nested = |levels: usize| (0..levels).fold(json!(1), |inner, _| json!([inner]));
        let any = json!({});
        assert!(validate_input(&any, &nested(MAX_LEVELS)).is_empty());

        let check = full(&any, &nested(MAX_LEVELS + 1));
        assert_eq!(check.work, 0);
        assert_eq!(check.errors.len(), 1);
        assert_eq!(check.errors[0].field, "body");
        assert_eq!(check.errors[0].code, "invalid_value");

        let mut room = 5;
        assert!(within(&json!([1, {"a": 2, "b": 3}, 4]), 2, &mut room));
        assert_eq!(room, 0);
        assert!(!within(&json!([1, {"a": 2, "b": 3}, 4]), 2, &mut 4));
        assert!(!within(&json!([1, {"a": 2, "b": 3}, 4]), 1, &mut 5));
    }

    /// A workbook with as many detailed cells as a package may carry still validates.
    #[test]
    fn the_largest_workbook_still_validates() {
        let spec = crate::registry::registry()
            .get("sheets.export")
            .expect("the export action is registered");
        let schema = spec.input_schema();
        let cell = json!({"v": true, "f": "A1=B1", "fmt": "general"});
        let row = Value::Array(vec![cell; 100]);
        let mut input = json!({"workbook": {"sheets": [{"name": "Data", "rows": []}]}});
        input["workbook"]["sheets"][0]["rows"] = Value::Array(vec![row; 2_500]);
        let check = full(&schema, &input);
        assert!(check.errors.is_empty(), "{:?}", check.errors);
        assert!(check.work < MAX_WORK / 2, "{} units", check.work);
    }

    /// A branch that refuses leaves the errors of the whole alone, and the members after it are
    /// still checked.
    #[test]
    fn a_refused_branch_leaves_the_other_errors_in_place() {
        let schema = json!({
            "type": "object",
            "required": ["a", "z"],
            "properties": {
                "b": {"anyOf": [{"type": "integer"}, {"type": "null"}]},
                "c": {"anyOf": [
                    {"anyOf": [{"type": "integer"}, {"type": "null"}]},
                    {"type": "string"},
                ]},
                "d": {"type": "integer"},
            },
        });
        let errors = validate_input(&schema, &json!({"b": "x", "c": "x", "d": "x"}));
        let fields: Vec<&str> = errors.iter().map(|error| error.field.as_str()).collect();
        assert_eq!(fields, ["a", "z", "b", "d"], "{errors:?}");
    }

    /// A schema that refers to itself without descending into the value ends in one refusal.
    #[test]
    fn a_schema_that_does_not_descend_is_refused() {
        let schema = json!({
            "$defs": {"node": {"anyOf": [{"$ref": "#/$defs/node"}, {"$ref": "#/$defs/node"}]}},
            "$ref": "#/$defs/node",
        });
        let check = full(&schema, &json!({}));
        assert_eq!(check.errors.len(), 1, "{:?}", check.errors);
        assert_eq!(check.errors[0].field, "body");
        assert!(check.work <= MAX_SCHEMA_LEVELS + 1, "{} units", check.work);
    }

    /// A long vocabulary is charged for each value, so a valid list still passes up to the last
    /// item, and one that takes too much work ends in one refusal.
    #[test]
    fn a_long_vocabulary_is_charged_for_each_value() {
        let schema = |choices: usize| {
            let choices: Vec<String> = (0..choices).map(|index| format!("c-{index}")).collect();
            json!({"type": "array", "items": {"enum": choices}})
        };
        let mut items = vec![json!("c-0"); 1_000];
        items.push(json!("other"));
        let errors = validate_input(&schema(10_000), &Value::Array(items));
        assert_eq!(errors.len(), 1, "{} errors", errors.len());
        assert_eq!(errors[0].field, "1000");

        let long = schema(100_000);
        let check = full(&long, &json!(vec!["c-0"; 2_000]));
        assert!(check.exhausted);
        assert_eq!(check.errors.len(), 1, "{:?}", check.errors);
        assert_eq!(check.errors[0].field, "body");
        assert_eq!(check.errors[0].code, "invalid_value");
    }

    #[test]
    fn a_repeated_pattern_is_compiled_once() {
        let schema = json!({"type": "array", "items": {"type": "string", "pattern": "^a+$"}});
        let mut items = vec![json!("aa"); 1_000];
        items.push(json!("b"));
        let items = Value::Array(items);
        let check = full(&schema, &items);
        assert_eq!(check.errors.len(), 1, "{:?}", check.errors);
        assert_eq!(check.errors[0].field, "1000");
        assert_eq!(check.patterns.len(), 1);
        assert!(check.work < 2 * PATTERN_WORK, "{} units", check.work);
    }

    #[test]
    fn a_repeated_all_of_is_merged_once() {
        let schema = json!({
            "$defs": {"b": {"required": ["b"], "properties": {"b": {"type": "integer"}}}},
            "type": "array",
            "items": {
                "type": "object",
                "required": ["a"],
                "allOf": [{"$ref": "#/$defs/b"}],
            },
        });
        let mut items = vec![json!({"a": 1, "b": 2}); 1_000];
        items.push(json!({"b": "x"}));
        let items = Value::Array(items);
        let check = full(&schema, &items);
        let fields: Vec<&str> = check
            .errors
            .iter()
            .map(|error| error.field.as_str())
            .collect();
        assert_eq!(fields, ["1000.a", "1000.b"]);
        assert_eq!(check.merged.len(), 1);
        assert!(check.work < 10_000, "{} units", check.work);
    }

    /// The validation ran out of work, and says so in one refusal of the whole input.
    fn assert_out_of_work(schema: &Value, value: &Value) {
        let check = full(schema, value);
        assert!(check.exhausted, "{} units", check.work);
        assert_eq!(check.errors.len(), 1, "{:?}", check.errors);
        assert_eq!(check.errors[0].field, "body");
        assert_eq!(check.errors[0].code, "invalid_value");
    }

    #[test]
    fn a_long_const_is_charged_for_each_branch() {
        let text = "a".repeat(1_000_000);
        let schema = json!({
            "$defs": {"c": {"const": format!("{text}b")}},
            "anyOf": vec![json!({"$ref": "#/$defs/c"}); 1_000],
        });
        assert_out_of_work(&schema, &json!(format!("{text}c")));
        assert_eq!(validate_input(&schema, &json!("short")).len(), 1);
        assert!(validate_input(&schema, &json!(format!("{text}b"))).is_empty());
    }

    #[test]
    fn an_all_of_with_many_references_is_charged_before_it_is_merged() {
        let properties: serde_json::Map<String, Value> = (0..1_000)
            .map(|index| (format!("p-{index}"), json!({"type": "string"})))
            .collect();
        let schema = json!({
            "$defs": {"d": {"properties": properties}},
            "allOf": vec![json!({"$ref": "#/$defs/d"}); 1_000],
        });
        assert_out_of_work(&schema, &json!({}));
        // Counting stops at the budget; it does not add up all the members first.
        let members = schema["allOf"].as_array().unwrap();
        assert!(merge_work(&schema, &schema, members) < 2 * MAX_WORK);
    }

    #[test]
    fn naming_the_accepted_shapes_is_charged_for_each_name() {
        let schema = json!({
            "$defs": {"s": {"type": "object", "required": vec!["a"; 20_000]}},
            "oneOf": vec![json!({"$ref": "#/$defs/s"}); 1_000],
        });
        assert_out_of_work(&schema, &json!(1));
    }

    #[test]
    fn a_required_list_without_names_is_charged_for_each_branch() {
        let schema = json!({
            "$defs": {"s": {"type": "object", "required": vec![1; 20_000]}},
            "oneOf": vec![json!({"$ref": "#/$defs/s"}); 5_000],
        });
        assert_out_of_work(&schema, &json!(1));
    }

    #[test]
    fn a_long_pattern_is_charged_before_it_is_parsed() {
        assert_out_of_work(&json!({"pattern": r"\w".repeat(30_000)}), &json!("a"));
    }

    #[test]
    fn an_empty_text_is_charged_by_the_size_of_the_pattern() {
        let schema = json!({"items": {"pattern": "^(?:a?){20000}$"}});
        let work = |items: usize| full(&schema, &json!(vec![""; items])).work;
        assert!(work(101) - work(1) >= 100 * 2_560);
    }

    /// Texts that `^[ab]*a[ab]{31}$` accepts. They differ, so matching them keeps finding new
    /// states: which of the last 32 characters were an `a`.
    fn many_states() -> Value {
        let mut random: u64 = 0x9e37_79b9_7f4a_7c15;
        let texts = (0..10_000).map(|_| {
            let mut text: String = (0..1_000)
                .map(|_| {
                    random ^= random << 13;
                    random ^= random >> 7;
                    random ^= random << 17;
                    if random & (1 << 40) == 0 { 'a' } else { 'b' }
                })
                .collect();
            text.push('a');
            text.push_str(&"b".repeat(31));
            Value::String(text)
        });
        Value::Array(texts.collect())
    }

    /// A schema and a value that take more than [`SMALL_WORK`] and give one error.
    fn large_input() -> (Value, Value) {
        let mut items = vec![json!("a"); SMALL_WORK];
        items.push(json!(1));
        (json!({"items": {"type": "string"}}), Value::Array(items))
    }

    #[test]
    fn a_large_validation_answers_without_a_runtime() {
        let (schema, value) = large_input();
        assert!(checked(&schema, &value, SMALL_WORK).exhausted);
        let errors = validate_input(&schema, &value);
        assert_eq!(errors.len(), 1, "{errors:?}");
        assert_eq!(errors[0].field, SMALL_WORK.to_string());
    }

    #[tokio::test]
    async fn a_large_validation_answers_on_a_runtime_with_one_thread() {
        let (schema, value) = large_input();
        assert_eq!(validate_input(&schema, &value).len(), 1);
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 1)]
    async fn a_large_validation_answers_on_a_worker() {
        let (schema, value) = large_input();
        let errors = tokio::spawn(async move { validate_input(&schema, &value) });
        assert_eq!(errors.await.unwrap().len(), 1);
    }

    #[test]
    fn a_small_validation_does_not_wait_for_a_large_one() {
        let turn = LARGE.hold_turn();
        assert_eq!(
            validate_input(&json!({"type": "string"}), &json!(1)).len(),
            1
        );
        let (schema, value) = large_input();
        let large = std::thread::spawn(move || validate_input(&schema, &value));
        std::thread::sleep(std::time::Duration::from_millis(200));
        assert!(!large.is_finished());
        drop(turn);
        assert_eq!(large.join().unwrap().len(), 1);
    }

    /// The set of one answers as a single pattern does, with capture groups and without them.
    #[test]
    fn a_pattern_with_groups_matches_as_before() {
        let schema = json!({"pattern": "^(a)(?P<rest>b+)$|c(d)?$"});
        for (text, errors) in [("abb", 0), ("xc", 0), ("xcd", 0), ("ab ", 1), ("", 1)] {
            assert_eq!(
                validate_input(&schema, &json!(text)).len(),
                errors,
                "{text}"
            );
        }
        let long = format!("a{}", "b".repeat(100_000));
        assert!(validate_input(&schema, &json!(long)).is_empty());
    }

    #[test]
    fn the_kept_patterns_stay_within_their_memory() {
        let patterns = |pattern: &dyn Fn(usize) -> String| {
            let members: serde_json::Map<String, Value> = (0..100)
                .map(|index| (format!("p-{index}"), json!({"pattern": pattern(index)})))
                .collect();
            let value: serde_json::Map<String, Value> = members
                .keys()
                .map(|name| (name.clone(), json!("a")))
                .collect();
            let schema = json!({"properties": members});
            let check = full(&schema, &Value::Object(value));
            assert!(check.pattern_bytes <= KEPT_PATTERN_BYTES);
            (check.patterns.len(), check.errors.len())
        };
        assert_eq!(patterns(&|index| format!("^a|x{index}$")), (63, 0));
        let (kept, errors) = patterns(&|index| format!("^a{{0,{}}}$", 9_000 + index));
        assert!((1..63).contains(&kept), "{kept}");
        assert_eq!(errors, 1, "the budget ends first");
    }

    /// Prints how long a validation that uses the whole budget takes, for each kind of work that
    /// is charged. Matching small patterns is measured with a tenth of the budget, because it is by
    /// far the slowest without optimisation. The limit of 120 seconds only ends a validation that hangs. It says nothing
    /// about speed: this usually runs without optimisation, on a shared machine.
    #[test]
    fn a_validation_that_uses_the_whole_budget_ends_in_time() {
        let text = "a".repeat(1_000_000);
        let names: Vec<String> = (0..100_000).map(|index| format!("c-{index}")).collect();
        // The last branch accepts, so the values give no errors that would end the validation.
        let mut branches = vec![json!({"type": "string"}); 1_000];
        branches.push(json!({"type": "integer"}));
        let cases = [
            (
                "comparing texts",
                json!({
                    "$defs": {"c": {"const": format!("{text}b")}},
                    "anyOf": vec![json!({"$ref": "#/$defs/c"}); 1_000],
                }),
                json!(format!("{text}c")),
            ),
            (
                "reading a vocabulary",
                json!({"items": {"enum": names}}),
                json!(vec!["c-99999"; 2_000]),
            ),
            (
                "matching small patterns",
                json!({"items": {"pattern": "^[ab]*a[ab]{31}$"}}),
                many_states(),
            ),
            (
                "matching a large pattern",
                json!({"items": {"pattern": "^(?:a?){20000}$"}}),
                json!(vec!["a"; 10_000]),
            ),
            (
                "compiling patterns",
                json!({
                    "allOf": (0..2_000)
                        .map(|index| json!({
                            "properties": {
                                format!("p-{index}"): {"pattern": format!("^a{{0,{}}}$", 9_000 + index)},
                            },
                        }))
                        .collect::<Vec<Value>>(),
                }),
                Value::Object(
                    (0..2_000)
                        .map(|index| (format!("p-{index}"), json!("a")))
                        .collect(),
                ),
            ),
            (
                "offering values to branches",
                json!({"items": {"anyOf": branches}}),
                json!(vec![1; 100_000]),
            ),
        ];
        for (kind, schema, value) in cases {
            let (budget, part) = if kind == "matching small patterns" {
                (MAX_WORK / 10, "a tenth of the budget")
            } else {
                (MAX_WORK, "the whole budget")
            };
            let started = std::time::Instant::now();
            let check = checked(&schema, &value, budget);
            let took = started.elapsed();
            println!(
                "{kind}, {part}: {} units, {} errors, {took:?}",
                check.work,
                check.errors.len()
            );
            assert!(check.exhausted, "{kind}");
            assert!(
                took < std::time::Duration::from_secs(120),
                "{kind}: {took:?}"
            );
        }
    }

    #[test]
    fn a_large_pattern_is_charged_by_its_size() {
        let schema = json!({"pattern": "^[a-z]{10000}$"});
        assert!(validate_input(&schema, &json!("a".repeat(10_000))).is_empty());
        assert_eq!(validate_input(&schema, &json!("a")).len(), 1);
        assert_out_of_work(&schema, &json!("a".repeat(100_000)));
    }

    #[test]
    fn a_closed_object_stops_at_the_error_limit() {
        let schema = json!({"type": "object", "additionalProperties": false});
        let members: serde_json::Map<String, Value> = (0..5_000)
            .map(|index| (format!("m-{index}"), Value::Null))
            .collect();
        let errors = validate_input(&schema, &Value::Object(members));
        assert_eq!(errors.len(), MAX_ERRORS);
        assert!(errors.iter().all(|error| error.code == "unknown_field"));
        assert!(errors[MAX_ERRORS - 1].detail.ends_with(MORE_ERRORS));
    }

    /// `oneOf` accepts the first branch that accepts; it does not ask for exactly one.
    #[test]
    fn a_value_that_matches_two_branches_is_accepted() {
        let schema =
            json!({"oneOf": [{"type": "string"}, {"type": "integer"}, {"type": "number"}]});
        assert!(validate_input(&schema, &json!(1)).is_empty());
        assert_eq!(validate_input(&schema, &json!(true)).len(), 1);
    }

    /// A `serde_json::Value` field is ANY JSON: an object, an array, a scalar. The served
    /// schema must admit all of them — a typeless schema with only a `default` must not be
    /// read as "object or nothing" (v1-value-1: `architecture.reviews_record` refused a
    /// findings array, the designed payload shape).
    #[test]
    fn a_value_typed_field_accepts_any_json() {
        let spec = crate::registry::registry()
            .get("architecture.reviews_record")
            .expect("the review action is registered");
        let schema = spec.input_schema();
        let base = serde_json::json!({
            "project_id": "01a1d039-0d37-730f-8f8a-2f50e5a0933d",
            "contract_id": "01a20271-2a37-7329-b159-28031ddcb966",
            "level": "compliant",
            "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        });
        for findings in [
            serde_json::json!([]),
            serde_json::json!([{"finding": "a", "evidence": ["x"]}]),
            serde_json::json!({"a": 1}),
            serde_json::json!("a string"),
        ] {
            let mut input = base.clone();
            input["findings"] = findings.clone();
            let errors = validate_input(&schema, &input);
            assert!(
                errors.is_empty(),
                "findings {findings} must validate: {errors:?}"
            );
        }
    }

    #[test]
    fn vocabularies_are_the_contract_spelling() {
        assert_eq!(ActionKind::External.as_str(), "external");
        assert_eq!(Effect::Destructive.as_str(), "destructive");
        assert_eq!(Confirm::CardTyped.as_str(), "card-typed");
        assert_eq!(Tenancy::Self_.as_str(), "self");
        assert_eq!(Scope::MembersWrite.as_str(), "members:write");
        assert_eq!(Scope::CardsWrite.as_str(), "cards:write");
        assert_eq!(Scope::RunsRead.as_str(), "runs:read");
        assert_eq!(Scope::RunsWrite.as_str(), "runs:write");
        assert_eq!(Scope::ApprovalsRead.as_str(), "approvals:read");
        assert_eq!(Scope::ApprovalsWrite.as_str(), "approvals:write");
        assert_eq!(Scope::AndonRead.as_str(), "andon:read");
        assert_eq!(Scope::AndonWrite.as_str(), "andon:write");
        assert_eq!(Scope::MessagesWrite.as_str(), "messages:write");
        assert_eq!(Scope::NotificationsRead.as_str(), "notifications:read");
        assert_eq!(Scope::NotificationsWrite.as_str(), "notifications:write");
        assert_eq!(Scope::ChannelsWrite.as_str(), "channels:write");
        assert_eq!(Scope::GovernanceRead.as_str(), "governance:read");
        assert_eq!(Scope::GovernanceWrite.as_str(), "governance:write");
        assert_eq!(Scope::CataloguesRead.as_str(), "catalogues:read");
        assert_eq!(Scope::CataloguesWrite.as_str(), "catalogues:write");
        assert_eq!(Scope::RequestsRead.as_str(), "requests:read");
        assert_eq!(Scope::RequestsWrite.as_str(), "requests:write");
        assert_eq!(Scope::SearchRead.as_str(), "search:read");
        assert_eq!(Scope::PortfolioRead.as_str(), "portfolio:read");
        assert_eq!(Scope::PortfolioWrite.as_str(), "portfolio:write");
        assert_eq!(Scope::ModelRead.as_str(), "model:read");
        assert_eq!(Scope::ModelWrite.as_str(), "model:write");
        assert_eq!(Scope::DocumentsRead.as_str(), "documents:read");
        assert_eq!(Scope::DocumentsWrite.as_str(), "documents:write");
        assert_eq!(Scope::SecretsRead.as_str(), "secrets:read");
        assert_eq!(Scope::SecretsWrite.as_str(), "secrets:write");
        // 24 from S02–S05, S06's nine control-plane scopes, S07's seven, S08 Part A's two,
        // S08 Part B's two, S09's six, S11's two, S16's two, S19's three and S13's two.
        assert_eq!(Scope::IntegrationsRead.as_str(), "integrations:read");
        assert_eq!(Scope::IntegrationsWrite.as_str(), "integrations:write");
        assert_eq!(Scope::ProcessesRead.as_str(), "processes:read");
        assert_eq!(Scope::ProcessesWrite.as_str(), "processes:write");
        assert_eq!(Scope::InferenceRead.as_str(), "inference:read");
        assert_eq!(Scope::InferenceWrite.as_str(), "inference:write");
        assert_eq!(Scope::EvalsRead.as_str(), "evals:read");
        assert_eq!(Scope::EvalsWrite.as_str(), "evals:write");
        assert_eq!(Scope::EvalsApprove.as_str(), "evals:approve");
        assert_eq!(Scope::WorkflowsRead.as_str(), "workflows:read");
        assert_eq!(Scope::WorkflowsWrite.as_str(), "workflows:write");
        assert_eq!(Scope::CapabilitiesRead.as_str(), "capabilities:read");
        assert_eq!(Scope::CapabilitiesWrite.as_str(), "capabilities:write");
        assert_eq!(Scope::OrganisationRead.as_str(), "organisation:read");
        assert_eq!(Scope::OrganisationWrite.as_str(), "organisation:write");
        assert_eq!(Scope::KataRead.as_str(), "kata:read");
        assert_eq!(Scope::KataWrite.as_str(), "kata:write");
        assert_eq!(Scope::CoachRead.as_str(), "coach:read");
        assert_eq!(Scope::LessonsRead.as_str(), "lessons:read");
        assert_eq!(Scope::LessonsWrite.as_str(), "lessons:write");
        assert_eq!(Scope::LessonsReview.as_str(), "lessons:review");
        assert_eq!(Scope::OpsWrite.as_str(), "ops:write");
        assert_eq!(Scope::FeedbackRead.as_str(), "feedback:read");
        assert_eq!(Scope::FeedbackWrite.as_str(), "feedback:write");
        assert_eq!(Scope::StudioRead.as_str(), "studio:read");
        assert_eq!(Scope::StudioWrite.as_str(), "studio:write");
        assert_eq!(Scope::StudioPropose.as_str(), "studio:propose");
        // S1 1.4 adds `conversations:read` (the conversation surface's live stream).
        assert_eq!(Scope::ConversationsRead.as_str(), "conversations:read");
        // R2 of the research capability adds `research:read|write`.
        assert_eq!(Scope::ResearchRead.as_str(), "research:read");
        assert_eq!(Scope::ResearchWrite.as_str(), "research:write");
        assert_eq!(Scope::ALL.len(), 87);
    }

    #[test]
    fn name_grammar_is_one_dot() {
        for ok in ["actions.list", "members.set_role", "departments.create"] {
            assert!(validate_name(ok).is_ok(), "{ok}");
        }
        for bad in [
            "actions",
            "Actions.list",
            "actions.List",
            "actions.list.now",
            "",
            ".list",
            "actions.",
            "actions list",
        ] {
            assert!(validate_name(bad).is_err(), "{bad:?}");
        }
    }

    #[test]
    fn the_mcp_grammar_is_narrower_and_the_collision_is_detectable() {
        assert!(validate_mcp_name("members_set_role").is_ok());
        assert!(validate_mcp_name("cards.move").is_err());
        assert!(validate_mcp_name(&"a".repeat(65)).is_err());
        let collisions = mcp_collisions(["cards.move", "cards_move", "me.get"]);
        assert_eq!(
            collisions.get("cards_move"),
            Some(&vec!["cards.move", "cards_move"])
        );
        assert!(!collisions.contains_key("me_get"));
    }

    #[test]
    fn a_role_holds_reads_but_only_admins_hold_writes() {
        assert!(Scope::AuditRead.granted_to(Role::Viewer));
        assert!(!Scope::MembersWrite.granted_to(Role::Member));
        assert!(Scope::MembersWrite.granted_to(Role::Admin));
    }

    /// S11's authoring policy (George 2026-11-09, amended): super-admin, tenant-admin,
    /// tenant-member and the `kata_executor` synthetic tenant-admin. The last is a machine
    /// principal that holds every tenant scope an `admin` does (it creates and runs shared
    /// assets and can start projects); a viewer may read but never author.
    #[test]
    fn processes_write_is_held_by_the_human_roles_and_the_synthetic_admin() {
        for role in [Role::Admin, Role::Member, Role::KataExecutor] {
            assert!(Scope::ProcessesWrite.granted_to(role), "{role:?}");
        }
        assert!(!Scope::ProcessesWrite.granted_to(Role::Viewer));
        assert!(Scope::ProcessesRead.granted_to(Role::Viewer));
        assert!(Scope::ProcessesRead.granted_to(Role::KataExecutor));
    }

    /// The ruling that `kata_executor` is a synthetic *tenant-admin*, not a narrow executor:
    /// it must reach the same tenant-level writes an admin reaches — projects, boards, cards,
    /// governance — because its job is to create/update shared assets and run project work.
    #[test]
    fn kata_executor_holds_the_admin_scopes_and_is_not_ambient_for_a_viewer() {
        for scope in [
            Scope::ProjectsWrite,
            Scope::BoardsWrite,
            Scope::ListsWrite,
            Scope::CardsWrite,
            Scope::GovernanceWrite,
            Scope::MembersWrite,
            Scope::AuditRead,
        ] {
            assert!(scope.granted_to(Role::KataExecutor), "{scope:?}");
        }
        assert!(!Scope::CardsWrite.granted_to(Role::Viewer));
        assert!(!Scope::MembersWrite.granted_to(Role::Member));
    }

    #[test]
    fn a_member_holds_work_writes_but_not_channel_administration() {
        for scope in [
            Scope::RunsWrite,
            Scope::ApprovalsWrite,
            Scope::AndonWrite,
            Scope::MessagesWrite,
            Scope::NotificationsWrite,
        ] {
            assert!(scope.granted_to(Role::Member), "{scope:?}");
            assert!(scope.granted_to(Role::Admin), "{scope:?}");
            assert!(!scope.granted_to(Role::Viewer), "{scope:?}");
        }
        for scope in [
            Scope::RunsRead,
            Scope::ApprovalsRead,
            Scope::NotificationsRead,
        ] {
            assert!(scope.granted_to(Role::Viewer), "{scope:?}");
            assert!(scope.granted_to(Role::Member), "{scope:?}");
        }
        assert!(!Scope::ChannelsWrite.granted_to(Role::Member));
        assert!(!Scope::ChannelsWrite.granted_to(Role::Viewer));
        assert!(Scope::ChannelsWrite.granted_to(Role::Admin));
    }

    #[test]
    fn s07_reads_are_open_and_only_platform_admins_hold_the_catalogue_write() {
        for scope in [
            Scope::GovernanceRead,
            Scope::CataloguesRead,
            Scope::RequestsRead,
            Scope::SearchRead,
        ] {
            for role in Role::ALL {
                assert!(
                    scope.granted_to(role),
                    "{scope:?} must be readable by {role:?}"
                );
            }
        }
        for scope in [Scope::GovernanceWrite, Scope::RequestsWrite] {
            assert!(scope.granted_to(Role::Member), "{scope:?}");
            assert!(scope.granted_to(Role::Admin), "{scope:?}");
            assert!(!scope.granted_to(Role::Viewer), "{scope:?}");
        }
        // An agent or service principal carries member-level access: it reads the catalogue
        // vocabulary but never imports it — that is platform administration.
        assert!(!Scope::CataloguesWrite.granted_to(Role::Member));
        assert!(!Scope::CataloguesWrite.granted_to(Role::Viewer));
        assert!(Scope::CataloguesWrite.granted_to(Role::Admin));
    }

    /// S19 trap 1: `evals:approve` must never be reachable through the `admin` predicate,
    /// because that predicate includes `Role::KataExecutor` — a role held only by a machine
    /// principal. A scope a machine holds cannot be a sign-off (CONTRACT §20).
    #[test]
    fn evals_approve_is_held_by_people_only_never_by_the_machine_admin() {
        assert!(Scope::EvalsApprove.granted_to(Role::Admin));
        assert!(
            !Scope::EvalsApprove.granted_to(Role::KataExecutor),
            "kata_executor is a machine role; a machine cannot sign off"
        );
        assert!(!Scope::EvalsApprove.granted_to(Role::Member));
        assert!(!Scope::EvalsApprove.granted_to(Role::Viewer));

        // The build scopes are the member predicate, the synthetic admin included: building
        // is not signing.
        for role in [Role::Admin, Role::Member, Role::KataExecutor] {
            assert!(Scope::EvalsRead.granted_to(role), "{role:?}");
            assert!(Scope::EvalsWrite.granted_to(role), "{role:?}");
        }
        assert!(!Scope::EvalsRead.granted_to(Role::Viewer));
        assert!(!Scope::EvalsWrite.granted_to(Role::Viewer));
    }
}
