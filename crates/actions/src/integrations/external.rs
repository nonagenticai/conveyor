//! The external dispatches that reach another service (S09 §5.1, completed by #450).
//!
//! Every one of these is a **declared action**, not an HTTP call a handler makes: the spec names the service, the
//! method and the path, and the engine's `invoke_external` owns the timeout, the process-local breaker, the
//! idempotency claim and the audit row. A direct `reqwest::` call anywhere else is therefore a defect, and
//! `externals_declared` asserts there is none outside the engine.
//!
//! The base URL is per service: `CONVEYOR_EXTERNAL_<SERVICE>_URL`. An unset service is `ActionError::unconfigured`
//! — a visible refusal, never a call to a guessable default.
//!
//! Every destination left here is a Rust service: the coding fleet, the billing shim, a mac-mini
//! model server (speech, transcription, images, model calls), the strata retriever, the third-party
//! laya judge, and the local fixtures transport. The five V1 displays that named a Python
//! destination or a service that no longer exists were moved onto conveyor state in #450 — see the
//! note above `coding_jobs.create`.
//!
//! ⚠️ **`HandlerRef` has no path templating**: the path is static and a `GET` carries no body. So `coding_jobs.get`
//! is a POST with the id in the body against `/api/jobs/status`, and the coding gateway must serve that route.
//! That contract is written here because it is the one thing about these actions a reader cannot infer from the
//! external service's own OpenAPI.

use crate::ActionRegistration;
use crate::spec::{
    ActionKind, ActionSpec, AgentHints, AgentTier, Confirm, Effect, HandlerRef, Schema, SchemaRef,
    Scope, Tenancy,
};
use std::borrow::Cow;

/// The scope every external read carries.
const READ: &[Scope] = &[Scope::IntegrationsRead];
/// The scope the one external write carries.
const WRITE: &[Scope] = &[Scope::IntegrationsWrite];

/// The input of a display: there is none, and the engine's GET sends no body anyway.
fn empty_input() -> Schema {
    schemars::schema_for!(crate::views::EmptyIn)
}

/// An external service's answer, passed through unchanged.
///
/// The conveyor does not re-model another service's document: it validates nothing, rewrites nothing and
/// stores nothing. A typed copy would drift the day the service adds a field.
fn passthrough_output() -> Schema {
    schemars::json_schema!({
        "type": "object",
        "description": "The upstream service's document, passed through unchanged.",
        "additionalProperties": true
    })
}

/// The body `coding_jobs.create` sends to the coding service.
///
/// The engine passes an external action's input through **verbatim**, so this is the coding
/// service's own create document, not a conveyor model. It exists so the OpenAPI operation and the
/// MCP tool name the fields a flow or an agent must send; the service validates them again.
///
/// `input` is typed (#2334). It was `serde_json::Value`, which served an untyped schema: the
/// broker had no shape to validate, an agent sent `input` as a quoted JSON string, and the coding
/// service answered 422 `expected struct JobInput`. The types below mirror the coding service's
/// `src/domain.rs` (`JobInput`, `Source`, `NamedSource`, `OutputSpec`, `ParitySpec`, `ReadSpec`)
/// field for field, including its `deny_unknown_fields` where the destination declares it —
/// change them together, in one pair of PRs.
#[derive(schemars::JsonSchema)]
#[allow(dead_code)]
struct CodingJobCreateIn {
    /// The job kind (the coding service's `JobKind`).
    kind: CodingJobKind,
    /// Where the code comes from and what the job must produce.
    input: CodingJobInput,
    /// Run against an existing workspace instead of naming one.
    #[serde(default)]
    workspace_id: Option<String>,
    /// A one-shot workspace named by its repository.
    #[serde(default)]
    workspace: Option<CodingWorkspaceIn>,
    /// Caller-supplied dedupe key, unique per tenant; a replay returns the original job.
    #[serde(default)]
    idempotency_key: Option<String>,
    /// How long the job may run inside its Pod, in seconds (1..=86400; the service defaults to 900).
    #[serde(default)]
    timeout_seconds: Option<u32>,
}

/// The coding service's `JobKind` (`coding/src/domain.rs`), so the model sees the valid set
/// instead of guessing a string.
#[derive(schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
#[allow(dead_code)]
enum CodingJobKind {
    /// Run the repository's test suite.
    Test,
    /// Run the repository's linters and formatters.
    Lint,
    /// Compile the repository.
    Build,
    /// The pre-commit gate: format, clippy and the test suite in one Pod.
    Check,
    /// Static-analysis families.
    Analyze,
    /// Dependency and secret scanning.
    Scan,
    /// A GitHub delivery: push a bounded tree as a branch and a pull request.
    GithubOp,
    /// Bulk dependency upgrade.
    DependencyUpgrade,
    /// `PyPI` package to crate mapping.
    CrateMap,
    /// Rewrite parity: `OpenAPI` contract diff.
    ParityOpenapi,
    /// Rewrite parity: database schema diff.
    ParitySchema,
    /// Rewrite parity: recorded behaviour diff.
    ParityBehaviour,
    /// Rewrite parity: latency and throughput.
    ParityPerf,
    /// Read a branch's pinned tree through the App; no Pod is spawned.
    RepoTree,
    /// Read one file at a full commit through the App; no Pod is spawned.
    RepoFile,
}

/// The coding service's `JobInput`, restricted to the fields a request may set. The server-filled
/// source members (`token`, an upload's `url`/`sha256`) are deliberately absent, so no caller can
/// attempt to supply a credential or a fetch address.
#[derive(schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
#[allow(dead_code)]
struct CodingJobInput {
    /// The toolchain family; omitted means rust. Must be omitted with `sources`.
    #[serde(default)]
    profile: CodingProfile,
    /// One source: inline files, a git ref, or an uploaded archive id.
    #[serde(default)]
    source: Option<CodingSource>,
    /// Several named sources, each under its own profile; mutually exclusive with `source`.
    #[serde(default)]
    sources: Vec<CodingNamedSource>,
    /// The delivery target for `github_op`; no other kind may set it.
    #[serde(default)]
    output: Option<CodingOutputSpec>,
    /// The parity contract for `parity_openapi`; no other kind may set it.
    #[serde(default)]
    parity: Option<CodingParitySpec>,
    /// The repository read for `repo_tree` or `repo_file`; no other kind may set it.
    #[serde(default)]
    read: Option<CodingReadSpec>,
}

/// The coding service's `ReadSpec` (`coding/src/domain.rs:ReadSpec`): what a `repo_tree` or
/// `repo_file` job reads. Closed and deny-unknown in the destination, so a caller cannot smuggle
/// a field the contract does not name into the stored document.
#[derive(schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
#[allow(dead_code)]
struct CodingReadSpec {
    /// The repository to read, `owner/name` on github.com.
    repo: String,
    /// The ref to read: a branch or tag for `repo_tree`, a full 40-hex commit for `repo_file`.
    #[serde(rename = "ref")]
    git_ref: String,
    /// The file path for `repo_file`; relative to the repository root.
    #[serde(default)]
    path: Option<String>,
    /// Restrict a `repo_tree` to the entries under this relative path.
    #[serde(default)]
    prefix: Option<String>,
    /// The most tree entries to return; the service defaults to 5,000 and refuses above 20,000.
    #[serde(default)]
    limit: Option<u32>,
}

/// The coding service's `Profile`.
#[derive(Default, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
#[allow(dead_code)]
enum CodingProfile {
    /// Cargo: fmt, clippy, build, test.
    #[default]
    Rust,
    /// uv: lock/sync, ruff, ty, pytest.
    Python,
}

/// The coding service's `Source`, tagged by `kind`.
#[derive(schemars::JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case")]
#[allow(dead_code)]
enum CodingSource {
    /// Files carried inline with the request; the runner writes them before the plan runs.
    Inline { files: Vec<CodingInlineFile> },
    /// A bounded clone of a git repository at one ref.
    Git {
        url: String,
        #[serde(rename = "ref", default = "default_git_ref")]
        git_ref: String,
        #[serde(default = "default_depth")]
        depth: u32,
    },
    /// An archive uploaded to the coding service's `POST /api/sources`; name only its id.
    Upload { id: String },
}

/// One file of an inline source.
#[derive(schemars::JsonSchema)]
#[allow(dead_code)]
struct CodingInlineFile {
    /// A path relative to the source root.
    path: String,
    /// The file's text.
    text: String,
}

/// One source of a multi-source job: the name it is materialised under and its profile.
#[derive(schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
#[allow(dead_code)]
struct CodingNamedSource {
    /// The directory name: `/tmp/sources/<name>`.
    name: String,
    profile: CodingProfile,
    source: CodingSource,
}

/// The delivery target for a `github_op` job.
#[derive(schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
#[allow(dead_code)]
struct CodingOutputSpec {
    /// The target repository, `owner/name` on github.com.
    repo: String,
    /// The branch the pull request is based on; default `main`.
    #[serde(default = "default_output_base")]
    base: String,
    /// The created branch is `<prefix>/<job id>`; default `coding/deliver`.
    #[serde(default = "default_branch_prefix")]
    branch_prefix: String,
    /// The pull-request title, required and bounded by the service.
    title: String,
    /// The pull-request body; default empty, bounded by the service.
    #[serde(default)]
    body: String,
}

/// The parity contract for a `parity_openapi` job.
#[derive(schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
#[allow(dead_code)]
struct CodingParitySpec {
    /// The named source that carries the rewrite's contract; default `target`.
    #[serde(default = "default_parity_target")]
    target: String,
    /// The routes the slice names; empty means every origin's document.
    #[serde(default)]
    routes: Vec<CodingParityRoute>,
}

/// One route a parity slice names.
#[derive(schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
#[allow(dead_code)]
struct CodingParityRoute {
    method: CodingParityMethod,
    path: String,
}

/// The HTTP methods an `OpenAPI` path item declares.
#[derive(schemars::JsonSchema)]
#[serde(rename_all = "UPPERCASE")]
#[allow(dead_code)]
enum CodingParityMethod {
    Get,
    Post,
    Put,
    Patch,
    Delete,
    Head,
    Options,
}

fn default_git_ref() -> String {
    "main".to_owned()
}

fn default_depth() -> u32 {
    1
}

fn default_output_base() -> String {
    "main".to_owned()
}

fn default_branch_prefix() -> String {
    "coding/deliver".to_owned()
}

fn default_parity_target() -> String {
    "target".to_owned()
}

/// The one-shot workspace inside a coding create body.
#[derive(schemars::JsonSchema)]
#[allow(dead_code)]
struct CodingWorkspaceIn {
    repo_url: String,
    /// The ref to check out; the coding service defaults it to `main`.
    #[serde(default)]
    git_ref: Option<String>,
    #[serde(default)]
    toolchain: Option<String>,
}

/// The body `coding_jobs.get` sends: the job id, carried in the body because the engine has no
/// path templating and a GET carries no body.
#[derive(schemars::JsonSchema)]
#[allow(dead_code)]
struct CodingJobGetIn {
    /// The job id returned by `coding_jobs.create`.
    id: String,
}

fn coding_job_create_input() -> Schema {
    schemars::schema_for!(CodingJobCreateIn)
}

fn coding_job_get_input() -> Schema {
    schemars::schema_for!(CodingJobGetIn)
}

/// The body `billing.rollup` sends to the billing shim (SPEC §12 T11).
///
/// The engine passes an external action's input through **verbatim**, so this is the shim's own
/// roll-up request document: the window and, optionally, the dimensions to group by.
#[derive(schemars::JsonSchema)]
#[allow(dead_code)]
struct BillingRollupIn {
    /// First day of the window (inclusive).
    since: chrono::NaiveDate,
    /// Last day of the window (inclusive).
    until: chrono::NaiveDate,
    /// The fields the shim groups the rows by; absent means the shim's default.
    #[serde(default)]
    group_by: Option<Vec<String>>,
}

fn billing_rollup_input() -> Schema {
    schemars::schema_for!(BillingRollupIn)
}

/// One external target: where the call goes and what it is allowed to do.
///
/// Bundled into a struct rather than passed as eight positional arguments — `name, service, method, path` reads
/// the same in every call, and a struct makes the two that differ (the scope and the timeout) impossible to swap.
struct Target {
    name: &'static str,
    service: &'static str,
    method: &'static str,
    path: &'static str,
    scopes: &'static [Scope],
    timeout_ms: u32,
    effect: Effect,
    idempotent: bool,
}

/// Build one external spec.
const fn spec(target: Target) -> ActionSpec {
    let Target {
        name,
        service,
        method,
        path,
        scopes,
        timeout_ms,
        effect,
        idempotent,
    } = target;
    ActionSpec {
        name: Cow::Borrowed(name),
        version: 1,
        kind: ActionKind::External,
        input: SchemaRef::Compiled(empty_input),
        output: SchemaRef::Compiled(passthrough_output),
        scopes: Cow::Borrowed(scopes),
        idempotent,
        timeout_ms,
        effect,
        confirm: Confirm::None,
        tenancy: Tenancy::Tenant,
        agent: AgentHints {
            tier: AgentTier::None,
            proposal_required: false,
        },
        task_capable: false,
        captures_usage: false,
        artefact: None,
        approval_target: None,
        handler: HandlerRef::External {
            service: Cow::Borrowed(service),
            method: Cow::Borrowed(method),
            path: Cow::Borrowed(path),
            auth: None,
            auth_optional: false,
            upload: None,
        },
    }
}

// The V1 displays that named a Python destination — `workers.list`, `providers.list`,
// `graphs.list`, `artifacts.list`, `billing.summary` — are no longer externals (issue #450):
// the worker inventory is `crate::workers` over the durable queue and the host registry
// (§11.2), the artifact catalogue is `documents::artifacts` over the document store (§11.3,
// D57), and the billing figure is `metrics::billing_summary` over the ledger (#46).

/// `coding_jobs.create` — dispatch a coding task; the run keeps the returned ref (§5.3).
fn coding_jobs_create() -> ActionSpec {
    let mut action = spec(Target {
        name: "coding_jobs.create",
        service: "coding",
        method: "POST",
        path: "/api/jobs",
        scopes: WRITE,
        timeout_ms: 30_000,
        effect: Effect::Write,
        idempotent: false,
    });
    // The only two externals that are a *job submission* rather than a display: their bodies are
    // the coding service's own documents, so the manifest names the fields instead of saying
    // nothing.
    action.input = SchemaRef::Compiled(coding_job_create_input);
    action
}
inventory::submit! { ActionRegistration::new(coding_jobs_create) }

/// `coding_jobs.get` — poll a dispatched job.
///
/// A POST, not a GET, because the engine has no path templating and a GET carries no body.
fn coding_jobs_get() -> ActionSpec {
    let mut action = spec(Target {
        name: "coding_jobs.get",
        service: "coding",
        method: "POST",
        path: "/api/jobs/status",
        scopes: READ,
        timeout_ms: 5_000,
        effect: Effect::Read,
        idempotent: true,
    });
    action.input = SchemaRef::Compiled(coding_job_get_input);
    action
}
inventory::submit! { ActionRegistration::new(coding_jobs_get) }

/// The body `retrieval.query` sends to `strata_rag`.
///
/// The engine passes an external action's input through verbatim, so this is the retriever's own
/// `QueryRequest` reduced to the two fields a conveyor caller sets. `query` has no default in the
/// service, so a body without it is refused — the tool was published with an empty schema and
/// could not carry a query at all until this pair existed (v1-w3c-2 / T14's live gate).
#[derive(schemars::JsonSchema)]
#[allow(dead_code)]
struct RetrievalQueryIn {
    /// The text to retrieve for.
    query: String,
    /// How many hits to return; absent means the retriever's own default.
    #[serde(default)]
    top_k: Option<u32>,
}

fn retrieval_query_input() -> Schema {
    schemars::schema_for!(RetrievalQueryIn)
}

/// `retrieval.query` — a ranked retrieval over `strata_rag` (never a local index).
fn retrieval_query() -> ActionSpec {
    let mut action = spec(Target {
        name: "retrieval.query",
        service: "strata_rag",
        method: "POST",
        // `/api/query`, not `/query`: the base URL (`CONVEYOR_EXTERNAL_STRATA_RAG_URL`) names the
        // service ROOT, and `strata_rag` mounts its router under `/api` (src/api/mod.rs:71). The
        // sibling services below declare their prefix the same way; only `worker_management` is
        // bare. A base without the prefix produced a 404 the stub-backed tests could not see.
        path: "/api/query",
        scopes: READ,
        timeout_ms: 5_000,
        effect: Effect::Read,
        idempotent: true,
    });
    action.input = SchemaRef::Compiled(retrieval_query_input);
    action
}
inventory::submit! { ActionRegistration::new(retrieval_query) }

/// `billing.rollup` — the billing shim's usage roll-up for one period (SPEC §12 T11).
///
/// A read, and a passthrough: `metrics.reconcile` sums the returned `rows[].cost_usd`; the
/// conveyor does not re-model the shim's document.
fn billing_rollup() -> ActionSpec {
    let mut action = spec(Target {
        name: "billing.rollup",
        service: "billing_shim",
        method: "POST",
        path: "/api/usage/rollup",
        scopes: READ,
        timeout_ms: 5_000,
        effect: Effect::Read,
        idempotent: true,
    });
    action.input = SchemaRef::Compiled(billing_rollup_input);
    action
}
inventory::submit! { ActionRegistration::new(billing_rollup) }

#[cfg(test)]
mod tests {
    use crate::registry::registry;

    /// The live retrieval call cannot carry a query unless the published tool's schema requires
    /// one: `strata_rag`'s `QueryRequest.query` has no default, so an empty body is a 422.
    #[test]
    fn retrieval_query_requires_the_query_string() {
        let spec = registry()
            .get("retrieval.query")
            .expect("retrieval.query is registered");
        let schema = spec.input_schema();
        let required = schema
            .get("required")
            .and_then(serde_json::Value::as_array)
            .cloned()
            .unwrap_or_default();
        assert!(
            required.iter().any(|field| field == "query"),
            "retrieval.query must require `query`; strata_rag refuses a body without it: {schema}"
        );
        let properties = schema
            .get("properties")
            .and_then(serde_json::Value::as_object)
            .unwrap_or_else(|| panic!("retrieval.query has no properties: {schema}"));
        assert!(properties.contains_key("query"), "{schema}");
        assert!(properties.contains_key("top_k"), "{schema}");
    }
}
