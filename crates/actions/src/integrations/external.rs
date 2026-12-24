//! The external dispatches that reach another service (S09 §5.1, completed by #450).
//!
//! Every one of these is a **declared action**, not an HTTP call a handler makes: the spec names the service, the
//! method and the path, and the engine's `invoke_external` owns the timeout, the process-local breaker, the
//! idempotency claim and the audit row. A direct `reqwest::` call anywhere else is therefore a defect, and
//! `externals_declared` asserts there is none outside the engine.
//!
//! The base URL of a deployment-only service (outside the tenant-services catalogue) is
//! `CONVEYOR_EXTERNAL_<SERVICE>_URL`; an unset service is `ActionError::unconfigured` — a visible
//! refusal, never a call to a guessable default. A catalogued tenant service (`llm_small`,
//! `llm_medium`, `llm_large`, `decision_model`, ...) resolves only from the tenant's
//! `tenant_service_endpoint` row: there is no environment or platform-default fallback, and an
//! absent or unusable row is the typed `503 unconfigured` (the two strata services keep their
//! deployment standard dependency).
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
use std::collections::BTreeMap;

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
/// `src/domain.rs` (`JobInput`, `Source`, `NamedSource`, `OutputSpec`, `ParitySpec`, `ReadSpec`,
/// `AnalyzeSpec`, `AnalyzeScope`, `DuplicationOptions`) field for field, including its
/// `deny_unknown_fields` where the destination declares it — change them together, in one pair of
/// PRs.
#[derive(schemars::JsonSchema)]
#[schemars(extend("examples" = [{
    "kind": "check",
    "input": {
        "source": {
            "kind": "git",
            "url": "https://github.com/owner/repo",
            "ref": "main"
        }
    }
}]))]
#[allow(dead_code)]
struct CodingJobCreateIn {
    /// The job kind (the coding service's `JobKind`).
    kind: CodingJobKind,
    /// Where the code comes from and what the job must produce.
    input: CodingJobInput,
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
    /// Execute one bounded, allowlisted argv directly in the Pod (no shell).
    Command,
    /// Rewrite the tree with its formatter and return the changed files (gzip+base64).
    Format,
    /// Re-resolve the lockfile and return the changed files (gzip+base64).
    Lock,
    /// Trial-evaluate proposed edits against a workspace without persisting them.
    Evaluate,
    /// Static-analysis families.
    Analyze,
    /// Dependency and secret scanning.
    Scan,
    /// Software bill of materials over a source tree.
    Sbom,
    /// Vulnerability scan of a container image reference; needs no source tree.
    ImageScan,
    /// A GitHub delivery: push a bounded tree as a branch and a pull request.
    GithubOp,
    /// A bounded GitHub read/comment operation (worker-side, no Pod).
    Github,
    /// Bulk dependency upgrade; with `input.upgrade.apply` it returns the changed files.
    DependencyUpgrade,
    /// `PyPI` package to crate mapping.
    CrateMap,
    /// Create a new GitHub repository in an allowlisted organisation.
    RepoCreate,
    /// Rewrite parity: `OpenAPI` contract diff.
    ParityOpenapi,
    /// Rewrite parity: database schema diff.
    ParitySchema,
    /// Rewrite parity: recorded request/response behaviour diff.
    ParityBehaviour,
    /// Read a branch's pinned tree through the App; no Pod is spawned.
    RepoTree,
    /// Read one file at a full commit through the App; no Pod is spawned.
    RepoFile,
    /// Deterministic multi-language code graph (worker-side, no Pod).
    Graph,
    /// Programmatic UML / architecture diagrams (worker-side, no Pod).
    Diagram,
    /// Architecture artifact bundle (worker-side, no Pod).
    Architecture,
    /// BDD and artifact-anchor traceability (worker-side, no Pod).
    Traceability,
    /// Change impact for changed paths (worker-side, no Pod).
    Impact,
    /// Structural redundancy candidates (`coding.redundancy/1`) over a source tree
    /// (worker-side; no Pod).
    Redundancy,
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
    /// One source: inline files, a git ref, an uploaded archive id or a workspace id.
    #[serde(default)]
    source: Option<CodingSource>,
    /// Several named sources, each under its own profile; mutually exclusive with `source`.
    #[serde(default)]
    sources: Vec<CodingNamedSource>,
    /// The delivery target for `github_op`; no other kind may set it.
    #[serde(default)]
    output: Option<CodingOutputSpec>,
    /// Several delivery targets for `github_op`; mutually exclusive with `output`.
    #[serde(default)]
    outputs: Vec<CodingOutputSpec>,
    /// The GitHub operation for kind `github` (worker-side, no Pod).
    #[serde(default)]
    github: Option<CodingGithubSpec>,
    /// The bounded argv for kind `command` (no shell).
    #[serde(default)]
    command: Option<CodingCommandSpec>,
    /// The analysis family selection, scope and duplication options for kind `analyze`.
    #[serde(default)]
    analyze: Option<CodingAnalyzeSpec>,
    /// The parity contract for `parity_openapi`, `parity_schema` and `parity_behaviour`; no
    /// other kind may set it.
    #[serde(default)]
    parity: Option<CodingParitySpec>,
    /// The repository read for `repo_tree` or `repo_file`; no other kind may set it.
    #[serde(default)]
    read: Option<CodingReadSpec>,
    /// The container image reference for `image_scan`; only that kind may set it.
    #[serde(default)]
    image: Option<String>,
    /// Per-job plan options (`skip_doc_tests`, `test_filter`, `paths`, `result_files`,
    /// `coverage`, `list_tests`, `race`).
    #[serde(default)]
    options: Option<CodingJobOptions>,
    /// The trial edits for `evaluate`; only that kind may set it.
    #[serde(default)]
    evaluate: Option<CodingEvaluateSpec>,
    /// The repository to create for `repo_create`; only that kind may set it.
    #[serde(default)]
    repo_create: Option<CodingRepoCreateSpec>,
    /// The upgrade settings for `dependency_upgrade`; only that kind may set it.
    #[serde(default)]
    upgrade: Option<CodingUpgradeSpec>,
    /// The code-intelligence options for `graph`, `diagram`, `architecture`, `traceability`,
    /// `impact` and `redundancy`; only those worker-side kinds may set it.
    #[serde(default)]
    intelligence: Option<CodingIntelligenceSpec>,
}

/// The coding service's `JobOptions`: per-job plan options, closed to the fields the service
/// accepts so a caller cannot drift to a spelling the runner refuses.
#[derive(schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
#[allow(dead_code)]
struct CodingJobOptions {
    /// Run the Rust check/test plan without the doctest step.
    #[serde(default)]
    skip_doc_tests: Option<bool>,
    /// Restrict a test/check run to matching tests: a nextest filter expression for Rust (`-E`),
    /// a pytest `-k` expression for Python. Doctests are skipped when this is set.
    #[serde(default)]
    test_filter: Option<String>,
    /// Restrict the changed files returned by `format`, `lock` and `dependency_upgrade` apply.
    #[serde(default)]
    paths: Option<CodingPathOptions>,
    /// Where a mutating job returns changed files: `inline` (default) or `artifact`.
    #[serde(default)]
    result_files: Option<CodingResultFiles>,
    /// Measure test coverage and return the normalized report in `result.coverage`; `test` jobs
    /// only, on profiles with a coverage plan. Default false.
    #[serde(default)]
    coverage: Option<bool>,
    /// List the repository's test names into `result.list_tests` instead of running them; `test`
    /// jobs only, exclusive with `coverage`, `race` and `test_filter`. Default false.
    #[serde(default)]
    list_tests: Option<bool>,
    /// Run Go tests with the race detector (`go test -race`); `test` jobs on the `go` profile
    /// only. Default false.
    #[serde(default)]
    race: Option<bool>,
}

/// `JobOptions.paths`: restrict changed files by prefix and globs.
#[derive(schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
#[allow(dead_code)]
struct CodingPathOptions {
    /// Restrict changed files to this relative directory.
    #[serde(default)]
    prefix: Option<String>,
    /// Keep only matching globs (at most 64); empty means every path.
    #[serde(default)]
    include: Option<Vec<String>>,
    /// Skip matching globs (at most 64).
    #[serde(default)]
    exclude: Option<Vec<String>>,
}

/// How a mutating job returns its changed files.
#[derive(schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
#[allow(dead_code)]
enum CodingResultFiles {
    Inline,
    Artifact,
}

/// The coding service's `EvaluateSpec`: trial edits applied to an ephemeral copy of the
/// workspace, never persisted.
#[derive(schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
#[allow(dead_code)]
struct CodingEvaluateSpec {
    /// Edit operations to trial (same shape as `coding_workspaces.apply` ops).
    #[serde(default)]
    changes: Vec<CodingEditOp>,
    /// Refuse a stale base with `revision_conflict` when the workspace is not at this revision.
    #[serde(default)]
    expected_revision: Option<i64>,
    /// Toolchain to evaluate under; omitted = detected from the tree (single-source form).
    #[serde(default)]
    profile: Option<CodingProfile>,
    /// Runnable plan to evaluate with: `check` (default), `test`, `lint` or `build`.
    #[serde(default)]
    kind: Option<CodingJobKind>,
    /// Named slice whose workspace receives the trial edits (multi-source form).
    #[serde(default)]
    target: Option<String>,
}

/// The coding service's `RepoCreateSpec`: a new repository in an allowlisted organisation.
#[derive(schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
#[allow(dead_code)]
struct CodingRepoCreateSpec {
    /// `org/name`; the organisation must be listed in the service's create-org allowlist.
    repo: String,
    /// Whether the new repository is private; default true.
    #[serde(default)]
    private: Option<bool>,
    /// Optional GitHub description (at most 350 characters).
    #[serde(default)]
    description: Option<String>,
}

/// The coding service's `UpgradeSpec` for `dependency_upgrade`.
#[derive(schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
#[allow(dead_code)]
struct CodingUpgradeSpec {
    /// Rewrite the lockfile (within the manifest's constraints) and return the changed files.
    #[serde(default)]
    apply: Option<bool>,
    /// Restrict the upgrade to these direct dependency names; empty = every outdated one.
    #[serde(default)]
    packages: Option<Vec<String>>,
}

/// One edit operation of `coding_workspaces.apply` or `evaluate.changes`, tagged by `op`.
#[derive(schemars::JsonSchema)]
#[serde(tag = "op", rename_all = "snake_case")]
#[allow(dead_code)]
enum CodingEditOp {
    /// Create or replace a file. Supply exactly one of `text` or `base64`.
    Write {
        path: String,
        #[serde(default)]
        text: Option<String>,
        #[serde(default)]
        base64: Option<String>,
        /// How `base64` is encoded: `base64` (default, raw bytes) or `gzip+base64` (matching a
        /// job result's `files[].data`).
        #[serde(default)]
        encoding: Option<CodingWriteEncoding>,
        #[serde(default)]
        executable: Option<bool>,
    },
    /// Replace an exact anchor; must match exactly once unless `replace_all` is set.
    Edit {
        path: String,
        old_text: String,
        new_text: String,
        #[serde(default)]
        replace_all: Option<bool>,
    },
    /// Apply a strict unified diff to an existing text file (no fuzz).
    Patch { path: String, diff: String },
    /// Delete a file.
    Delete { path: String },
    /// Rename a file; the destination must not already exist.
    Move { from: String, to: String },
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

/// How a workspace `write` op's `base64` payload is encoded.
#[derive(schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
#[allow(dead_code)]
enum CodingWriteEncoding {
    /// Raw bytes, standard padded base64.
    Base64,
    /// gzip-compressed bytes, standard padded base64 (a job result's `files[].data`).
    #[serde(rename = "gzip+base64")]
    GzipBase64,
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
    /// JavaScript/TypeScript: lockfile-selected bun, npm or pnpm scripts.
    Js,
    /// Go: gofmt, go vet, go build, go test.
    Go,
    /// C/C++: clang-format with cmake/ctest or make.
    C,
    /// Java: Maven or Gradle with google-java-format.
    Java,
    /// C#: dotnet build, test and format.
    #[serde(rename = "csharp")]
    CSharp,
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
    /// A durable workspace created through `coding_workspaces.create`; name only its id,
    /// optionally pinned to a revision.
    Workspace {
        id: String,
        #[serde(default)]
        revision: Option<i64>,
    },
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
    /// Optional subdirectory inside the materialised tree where this slice's plan runs.
    #[serde(default)]
    root: Option<String>,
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
    /// An explicit branch name (create or update); must start with `<branch_prefix>/`. Keeps one
    /// branch and one pull request across iterative deliveries.
    #[serde(default)]
    branch: Option<String>,
    /// The commit message; default `title\n\nbody`.
    #[serde(default)]
    commit_message: Option<String>,
    /// Open the pull request as a draft.
    #[serde(default)]
    draft: Option<bool>,
    /// Deliver only paths matching these globs.
    #[serde(default)]
    include: Option<Vec<String>>,
    /// Skip paths matching these globs.
    #[serde(default)]
    exclude: Option<Vec<String>>,
    /// Workspace subtree whose contents become the repository root; omitted = workspace root.
    #[serde(default)]
    root: Option<String>,
    /// Delete paths imported from this repository base and absent from the delivered subtree.
    #[serde(default)]
    prune: Option<bool>,
    /// Mark a draft pull request ready for review after delivery.
    #[serde(default)]
    mark_ready: Option<bool>,
}

/// The parity contract shared by `parity_openapi`, `parity_schema` and `parity_behaviour`.
#[derive(schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
#[allow(dead_code)]
struct CodingParitySpec {
    /// The named source that carries the rewrite's contract; default `target`.
    #[serde(default = "default_parity_target")]
    target: String,
    /// The routes the slice names; empty means every origin's document. Only `parity_openapi`
    /// uses this field.
    #[serde(default)]
    routes: Vec<CodingParityRoute>,
    /// The `parity_schema` contract: per-source mapping and ignore lists.
    #[serde(default)]
    schema: Option<CodingParitySchemaSpec>,
    /// The `parity_behaviour` contract: ordered replay cases and per-source side configs.
    #[serde(default)]
    behaviour: Option<CodingParityBehaviourSpec>,
}

/// The `parity_schema` contract: optional per-source normalization applied to each snapshot.
#[derive(schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
#[allow(dead_code)]
struct CodingParitySchemaSpec {
    /// Per-source renames, keyed by a named source in `input.sources`.
    #[serde(default)]
    mapping: BTreeMap<String, CodingParitySchemaMapping>,
    /// Per-source excluded object names, keyed by a named source in `input.sources`.
    #[serde(default)]
    ignore: BTreeMap<String, Vec<String>>,
}

/// One source's name normalization for `parity_schema`.
#[derive(schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
#[allow(dead_code)]
struct CodingParitySchemaMapping {
    /// The schema in this source whose objects are normalized to `public`.
    #[serde(default)]
    schema: Option<String>,
    /// A table-name prefix stripped from this source's tables, sequences and references.
    #[serde(default)]
    table_prefix: Option<String>,
}

/// The `parity_behaviour` contract: an ordered, bounded replay against every side.
#[derive(schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
#[allow(dead_code)]
struct CodingParityBehaviourSpec {
    /// Ordered cases replayed against every side (1..=100).
    cases: Vec<CodingParityBehaviourCase>,
    /// JSON Pointer paths ignored when comparing JSON bodies (at most 64).
    #[serde(default)]
    ignore_paths: Vec<String>,
    /// Whether CLI sides compare stderr in addition to exit code and stdout.
    #[serde(default)]
    compare_stderr: Option<bool>,
    /// Per-source side configuration, keyed by every named source in `input.sources`.
    sides: BTreeMap<String, CodingParityBehaviourSide>,
}

/// How one `parity_behaviour` side is driven.
#[derive(schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
#[allow(dead_code)]
enum CodingParitySideKind {
    /// Run `side.start` plus case `args` as a bounded child process.
    Cli,
    /// Start `side.start` as an HTTP service and replay case requests against it.
    Http,
}

/// One `parity_behaviour` side: how to run or start one named source.
#[derive(schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
#[allow(dead_code)]
struct CodingParityBehaviourSide {
    /// Whether this side is a CLI invocation or an HTTP service.
    kind: CodingParitySideKind,
    /// Relative working directory inside the source tree; default the source root.
    #[serde(default)]
    workdir: Option<String>,
    /// Compiled-in allowlisted argv: the CLI program or the HTTP service start command.
    start: Vec<String>,
    /// Optional allowlisted migration argv run against a fresh throwaway database first.
    #[serde(default)]
    migrate: Option<Vec<String>>,
    /// HTTP health path polled after start; default `/health`.
    #[serde(default)]
    health: Option<String>,
    /// Environment variables added to the side processes (at most 32).
    #[serde(default)]
    env: BTreeMap<String, String>,
    /// Headers sent on health checks and every HTTP request (at most 32).
    #[serde(default)]
    headers: BTreeMap<String, String>,
}

/// One ordered `parity_behaviour` case.
#[derive(schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
#[allow(dead_code)]
struct CodingParityBehaviourCase {
    /// Unique case name carried in the report.
    name: String,
    /// CLI sides: argv elements appended to `side.start`.
    #[serde(default)]
    args: Vec<String>,
    /// HTTP sides: the request replayed in order.
    #[serde(default)]
    request: Option<CodingParityBehaviourRequest>,
    /// CLI sides: expected exit code.
    #[serde(default)]
    expected_exit: Option<i32>,
    /// HTTP sides: expected status code.
    #[serde(default)]
    expected_status: Option<u16>,
    /// HTTP sides: expected response header subset.
    #[serde(default)]
    expected_headers: BTreeMap<String, String>,
    /// CLI sides: expected stdout, verbatim, bounded to 1 MiB.
    #[serde(default)]
    expected_stdout: Option<String>,
    /// CLI sides: expected stderr when `compare_stderr` is true.
    #[serde(default)]
    expected_stderr: Option<String>,
    /// HTTP sides: expected JSON body (ignored paths removed before comparison).
    #[serde(default)]
    expected_body: Option<serde_json::Value>,
    /// Relative path to a bounded JSON recording supplying expected fields.
    #[serde(default)]
    recording: Option<String>,
}

/// One HTTP request replayed by a `parity_behaviour` case.
#[derive(schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
#[allow(dead_code)]
struct CodingParityBehaviourRequest {
    /// HTTP method; default `GET`.
    #[serde(default = "default_parity_method")]
    method: String,
    /// Request path beginning with `/`.
    path: String,
    /// Request headers; case headers override side headers with the same name.
    #[serde(default)]
    headers: BTreeMap<String, String>,
    /// Optional JSON request body.
    #[serde(default)]
    body: Option<serde_json::Value>,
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

fn default_parity_method() -> String {
    "GET".to_owned()
}

/// One diagram request for a `diagram` job or `coding_workspaces.diagrams`: kind and optional
/// output formats (default `conveyor_uml` and `mermaid`).
#[derive(schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
#[allow(dead_code)]
struct CodingIntelligenceDiagram {
    /// Diagram family: `class`, `package`, `component`, `sequence`, `er` or `use_case`.
    kind: String,
    /// Output formats: `conveyor_uml`, `mermaid`, `plantuml` or `dot`; empty means the default pair.
    #[serde(default)]
    formats: Vec<String>,
}

/// One caller-supplied high-level artifact anchor for `traceability`.
#[derive(schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
#[allow(dead_code)]
struct CodingAnchorInput {
    /// The anchor id carried in the report.
    id: String,
    /// Optional artifact kind.
    #[serde(default)]
    kind: Option<String>,
    /// Repository paths selecting code anchors.
    #[serde(default)]
    paths: Vec<String>,
    /// Symbol names selecting code anchors.
    #[serde(default)]
    symbols: Vec<String>,
    /// Route literals selecting code anchors.
    #[serde(default)]
    routes: Vec<String>,
    /// Test names selecting code anchors.
    #[serde(default)]
    tests: Vec<String>,
    /// BDD `@verify` ids selecting code anchors.
    #[serde(default)]
    verify: Vec<String>,
}

/// The code-intelligence options for the batch kinds `graph`, `diagram`, `architecture`,
/// `traceability`, `impact` and `redundancy`. Closed and `deny_unknown_fields`: scope fields apply
/// to all six and each kind-specific field is refused for the other kinds.
#[derive(schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
#[allow(dead_code)]
struct CodingIntelligenceSpec {
    /// Restrict analysis to files under this relative directory.
    #[serde(default)]
    path_prefix: Option<String>,
    /// Keep only paths matching these globs (at most 64).
    #[serde(default)]
    include: Vec<String>,
    /// Skip paths matching these globs (at most 64).
    #[serde(default)]
    exclude: Vec<String>,
    /// Restrict analysis to these language names.
    #[serde(default)]
    languages: Vec<String>,
    /// For `graph`: analyses to run (`cycles`, `coupling`, `routes`, `dead_code`, `boundaries`);
    /// empty means the graph alone.
    #[serde(default)]
    analyses: Vec<String>,
    /// For `diagram`: the diagrams to generate; required non-empty for `diagram`.
    #[serde(default)]
    diagrams: Vec<CodingIntelligenceDiagram>,
    /// For `traceability`: caller-supplied artifact anchors.
    #[serde(default)]
    anchors: Vec<CodingAnchorInput>,
    /// For `impact`: changed paths relative to the tree root.
    #[serde(default)]
    paths: Vec<String>,
    /// For `impact`: include the workspace diff when the source is a workspace (default true).
    #[serde(default)]
    include_workspace_diff: Option<bool>,
}

/// The closed set of `github` job operations (worker-side read or comment).
#[derive(schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
#[allow(dead_code)]
enum CodingGithubOperation {
    PrState,
    PrChecks,
    PrFiles,
    PrComments,
    Issue,
    IssueComments,
    Branch,
    Compare,
    PrComment,
    IssueComment,
}

/// The `github` job input: one bounded GitHub read or comment.
#[derive(schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
#[allow(dead_code)]
struct CodingGithubSpec {
    operation: CodingGithubOperation,
    /// `owner/name` on github.com.
    repo: String,
    /// PR or issue number for the numbered operations.
    #[serde(default)]
    number: Option<u64>,
    /// Branch/ref for `branch` and `compare` (the head ref).
    #[serde(rename = "ref", default)]
    git_ref: Option<String>,
    /// Base ref for `compare`.
    #[serde(default)]
    base: Option<String>,
    /// Comment body for `pr_comment`/`issue_comment` (at most 65,536 bytes).
    #[serde(default)]
    body: Option<String>,
    /// List page (default 1) for paged read operations.
    #[serde(default)]
    page: Option<u32>,
    /// Items per page (default 100, at most 100).
    #[serde(default)]
    per_page: Option<u32>,
}

/// Which throwaway services a `command` starts in the Pod before running.
#[derive(schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
#[allow(dead_code)]
struct CodingCommandServices {
    #[serde(default)]
    postgres: Option<bool>,
    #[serde(default)]
    redis: Option<bool>,
}

/// The bounded allowlisted argv for kind `command` (no shell).
#[derive(schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
#[allow(dead_code)]
struct CodingCommandSpec {
    /// Program and arguments, executed directly (never through a shell).
    argv: Vec<String>,
    /// Relative directory inside the source tree to run in.
    #[serde(default)]
    cwd: Option<String>,
    /// Snapshot before/after and return changed files.
    #[serde(default)]
    mutates: Option<bool>,
    /// Throwaway services started lazily before the command.
    #[serde(default)]
    services: Option<CodingCommandServices>,
    /// Maximum seconds for this command; omitted uses the job deadline.
    #[serde(default)]
    timeout: Option<u64>,
}

/// The static-analysis families an `analyze` job runs.
#[derive(schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
#[allow(dead_code)]
enum CodingAnalyzeFamily {
    Structure,
    Complexity,
    Duplication,
    Dependency,
    Quality,
    Hunts,
}

/// The path and language scope an analyze request applies to `structure`, `complexity` and
/// `duplication`; omitted/empty means no scope restriction.
#[derive(schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
#[allow(dead_code)]
struct CodingAnalyzeScope {
    /// Restrict analysis to files under this relative directory.
    #[serde(default)]
    path_prefix: Option<String>,
    /// Keep only paths matching these globs (at most 64).
    #[serde(default)]
    include: Vec<String>,
    /// Skip paths matching these globs (at most 64).
    #[serde(default)]
    exclude: Vec<String>,
    /// Restrict analysis to these language names (at most 32).
    #[serde(default)]
    languages: Vec<String>,
}

/// Where the duplication family reads its options: explicit request fields and defaults only,
/// or additionally the source tree's `.jscpd.json` (bounded declarative subset).
#[derive(Default, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
#[allow(dead_code)]
enum CodingDuplicationConfig {
    #[default]
    Off,
    Repo,
}

/// How the complete duplication report is delivered: bounded inline items, plus a full report
/// artifact uploaded to the job artifact transport.
#[derive(Default, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
#[allow(dead_code)]
enum CodingDuplicationReport {
    #[default]
    Inline,
    Artifact,
}

/// How much of the eligible unit universe the duplication engine discovers (`coding.duplication/6`):
/// `bounded` keeps the exact `/5` behavior and caps (the default); `exhaustive` discovers every
/// eligible unit and pair with no bounded caps and reports stage counters.
#[derive(Default, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
#[allow(dead_code)]
enum CodingDuplicationMode {
    // snake_case wire values: bounded / exhaustive.
    #[default]
    Bounded,
    Exhaustive,
}

/// Phase budget for exhaustive duplication discovery. Only verification is budgeted: when
/// `max_pairs_verified` pairs have been verified the engine returns a deterministic partial
/// result with `discovery.complete: false`, `discovery.budget_exhausted: true` and
/// `discovery.cursor` for the next pair ordinal. Valid only with `mode: "exhaustive"`.
#[derive(schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
#[allow(dead_code)]
struct CodingDuplicationBudget {
    /// Maximum verification pairs to check before returning a resumable partial result (min 1).
    #[schemars(range(min = 1))]
    max_pairs_verified: u64,
}

/// Unit granularity the duplication family extracts from the tree.
#[derive(Default, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
#[allow(dead_code)]
enum CodingDuplicationGranularity {
    #[default]
    Symbol,
    Block,
    Both,
}

/// One duplication clone kind selected for clustering.
#[derive(schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
#[allow(dead_code)]
enum CodingDuplicationKind {
    Exact,
    Normalized,
    Near,
}

/// Request overrides for the duplication family; request values win over repo config over
/// defaults, and the report records the provenance of each option.
#[derive(schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
#[allow(dead_code)]
struct CodingDuplicationSpec {
    /// Whether a tree-root `.jscpd.json` is read (default `off`).
    #[serde(default)]
    config: CodingDuplicationConfig,
    /// Discovery mode: `bounded` (default, exact `/5` behavior) or `exhaustive` (complete
    /// discovery, contract `coding.duplication/6`). Omitted/default is `bounded`.
    #[serde(default)]
    mode: CodingDuplicationMode,
    /// Optional verification-pair budget for `mode: "exhaustive"` only; refused in `bounded`.
    #[serde(default)]
    budget: Option<CodingDuplicationBudget>,
    /// Optional opaque resumable cursor from `discovery.cursor` (`pairs:<ordinal>`), valid only
    /// with `mode: "exhaustive"`; a malformed cursor or one sent with `bounded` is refused.
    #[serde(default)]
    cursor: Option<String>,
    /// Minimum normalised token count for a unit (1..=100000; default 10).
    #[serde(default)]
    #[schemars(range(min = 1, max = 100_000))]
    min_tokens: Option<u32>,
    /// Minimum line count for a unit (1..=10000; default 1).
    #[serde(default)]
    #[schemars(range(min = 1, max = 10_000))]
    min_lines: Option<u32>,
    /// Minimum token-set Jaccard similarity in basis points for `near` clusters (0..=10000;
    /// default 6500).
    #[serde(default)]
    #[schemars(range(min = 0, max = 10_000))]
    min_similarity_bp: Option<u16>,
    /// Selected clone kinds; empty means all three.
    #[serde(default)]
    kinds: Vec<CodingDuplicationKind>,
    /// Optional duplication-ratio threshold in basis points (0..=10000); when set the report
    /// carries a `gate` verdict while the job still succeeds when the family ran.
    #[serde(default)]
    #[schemars(range(min = 0, max = 10_000))]
    threshold_bp: Option<u32>,
    /// Inline top-N report (default) or complete report artifact.
    #[serde(default)]
    report: CodingDuplicationReport,
    /// Unit granularity (default `symbol`; `block`/`both` add AST statement-block units).
    #[serde(default)]
    granularity: CodingDuplicationGranularity,
    /// Minimum normalized token count for a block unit (1..=10000; default 30).
    #[serde(default)]
    #[schemars(range(min = 1, max = 10_000))]
    block_min_tokens: Option<u32>,
    /// Minimum line span for a block unit (1..=1000; default 3).
    #[serde(default)]
    #[schemars(range(min = 1, max = 1_000))]
    block_min_lines: Option<u32>,
    /// Apply the built-in generated/snapshot/locale/minified exclusions; when unset defaults
    /// apply for `config: "off"` and are disabled when a `.jscpd.json` is read.
    #[serde(default)]
    use_default_excludes: Option<bool>,
}

/// The `analyze` family selection, scope and duplication options; empty/omitted families means
/// all applicable families.
#[derive(schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
#[allow(dead_code)]
struct CodingAnalyzeSpec {
    #[serde(default)]
    families: Vec<CodingAnalyzeFamily>,
    /// Path and language scope for `structure`, `complexity` and `duplication`.
    #[serde(default)]
    scope: Option<CodingAnalyzeScope>,
    /// Duplication-family options; valid only when `families` is empty or includes `duplication`.
    #[serde(default)]
    duplication: Option<CodingDuplicationSpec>,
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

/// `coding_jobs.list` input: tenant-scoped cursor with optional kind/status filters.
#[derive(schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
#[allow(dead_code)]
struct CodingJobListIn {
    /// Maximum jobs to return; default 50, at most 200.
    #[serde(default)]
    limit: Option<u32>,
    /// Id cursor from the previous page's `next`.
    #[serde(default)]
    after: Option<String>,
    /// Only jobs of this kind.
    #[serde(default)]
    kind: Option<CodingJobKind>,
    /// Only jobs in this status.
    #[serde(default)]
    status: Option<CodingJobStatus>,
}

/// The coding service's job lifecycle status.
#[derive(schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
#[allow(dead_code)]
enum CodingJobStatus {
    Queued,
    Running,
    Succeeded,
    Failed,
    Cancelled,
    Unsupported,
    TimedOut,
}

/// `coding_jobs.files` input: page through a job's stored artifact changed files.
#[derive(schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
#[allow(dead_code)]
struct CodingJobFilesIn {
    id: String,
    /// Return files after this ordinal (exclusive).
    #[serde(default)]
    after: Option<i64>,
    /// Maximum files to return; default 100, at most 500.
    #[serde(default)]
    limit: Option<u32>,
}

/// The artifact kinds the coding service's job artifact transport stores.
#[derive(schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
#[allow(dead_code)]
enum CodingArtifactKind {
    /// The complete duplication analyze report (`coding.duplication/6` or `/5`, or a legacy `/2`–`/4`).
    DuplicationReport,
}

/// `coding_jobs.artifacts` input: fetch one stored complete report artifact as the exact
/// uncompressed JSON bytes the runner uploaded. Mirrors the coding service's closed
/// `JobArtifactRequest` (`coding/src/routes/artifacts.rs`).
#[derive(schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
#[allow(dead_code)]
struct CodingJobArtifactsIn {
    /// The job id returned by `coding_jobs.create`.
    #[schemars(length(min = 1))]
    id: String,
    /// Artifact kind; `duplication_report` is the stored complete duplication report.
    kind: CodingArtifactKind,
    /// Named source for a multi-source job; absent for a single-source job.
    #[serde(default)]
    source: Option<String>,
}

/// `coding_workspaces.blob` input: read a byte range of one workspace file as base64.
#[derive(schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
#[allow(dead_code)]
struct CodingWorkspaceBlobIn {
    id: String,
    path: String,
    /// Byte offset to start from; default 0.
    #[serde(default)]
    offset: Option<u64>,
    /// Bytes to return; default 512 KiB, at most the 8 MiB file cap.
    #[serde(default)]
    length: Option<u64>,
}

/// `coding_workspaces.revisions` input: page through immutable workspace history.
#[derive(schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
#[allow(dead_code)]
struct CodingWorkspaceRevisionsIn {
    id: String,
    /// Maximum revisions to return; default 50, at most 200.
    #[serde(default)]
    limit: Option<u32>,
    /// Return revisions strictly greater than this cursor.
    #[serde(default)]
    after: Option<i64>,
}

/// `coding_workspaces.checkpoint` input: label a recorded revision without moving it.
#[derive(schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
#[allow(dead_code)]
struct CodingWorkspaceCheckpointIn {
    id: String,
    /// Revision to label; omitted labels the current revision.
    #[serde(default)]
    revision: Option<i64>,
    /// Label to attach; `name` is accepted as an alias by the service.
    #[serde(default)]
    label: Option<String>,
}

fn coding_job_list_input() -> Schema {
    schemars::schema_for!(CodingJobListIn)
}
fn coding_job_files_input() -> Schema {
    schemars::schema_for!(CodingJobFilesIn)
}
fn coding_job_artifacts_input() -> Schema {
    schemars::schema_for!(CodingJobArtifactsIn)
}
fn coding_workspace_blob_input() -> Schema {
    schemars::schema_for!(CodingWorkspaceBlobIn)
}
fn coding_workspace_revisions_input() -> Schema {
    schemars::schema_for!(CodingWorkspaceRevisionsIn)
}
fn coding_workspace_checkpoint_input() -> Schema {
    schemars::schema_for!(CodingWorkspaceCheckpointIn)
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

/// The coding externals that are reachable only through the `tools.call` broker (SPEC_V2 §11.3,
/// §12 T13; #3133): all 28 `coding_jobs.*`, `coding_workspaces.*` and `coding_github.call`
/// actions. They stay declared `ActionKind::External` destinations so the broker can dispatch
/// them under a run's binding (one `tool_call` row per call), while a direct HTTP/MCP caller, an
/// engine lane outside the broker, or a caller carrying a run usage context is refused
/// `403 internal_action` before any backend request or ledger row. `coding_capabilities.get` is
/// the read-only static capability document and stays directly callable (out of this rule's
/// scope, issue #3133 open question 3).
pub fn is_coding_destination(action: &str) -> bool {
    action.starts_with("coding_jobs.")
        || action.starts_with("coding_workspaces.")
        || action == "coding_github.call"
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

/// Where a new workspace's initial tree comes from.
#[derive(schemars::JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
#[allow(dead_code)]
enum CodingWorkspaceFrom {
    /// An empty tree.
    Empty,
    /// A tree uploaded earlier to the coding service's `POST /api/sources`.
    Upload { id: String },
    /// A GitHub repository at a ref, imported through the App installation.
    Git {
        repo: String,
        #[serde(rename = "ref", default = "default_git_ref")]
        git_ref: String,
    },
}

/// `coding_workspaces.create` — create an empty, uploaded or git-backed workspace.
#[derive(schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
#[allow(dead_code)]
struct CodingWorkspaceCreateIn {
    /// Optional workspace name.
    #[serde(default)]
    name: Option<String>,
    /// The source tree to seed the workspace with.
    #[serde(rename = "from")]
    from: CodingWorkspaceFrom,
    /// Mark the workspace's whole-tree root `""` read-only: mutations under it are refused
    /// `path_protected`.
    #[serde(default)]
    read_only: Option<bool>,
}

/// A request naming one workspace by id.
#[derive(schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
#[allow(dead_code)]
struct CodingWorkspaceIdIn {
    /// The workspace id returned by `coding_workspaces.create`.
    id: String,
}

/// `coding_workspaces.tree` — list the workspace's files, paged by path.
#[derive(schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
#[allow(dead_code)]
struct CodingWorkspaceTreeIn {
    id: String,
    #[serde(default)]
    prefix: Option<String>,
    #[serde(default)]
    include: Option<Vec<String>>,
    #[serde(default)]
    exclude: Option<Vec<String>>,
    /// Return entries with a path strictly greater than this cursor.
    #[serde(default)]
    after: Option<String>,
    /// Maximum entries to return; default 1000, at most 20000.
    #[serde(default)]
    limit: Option<u32>,
}

/// `coding_workspaces.read` — read one file (with an optional line range) or up to 16 files.
#[derive(schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
#[allow(dead_code)]
struct CodingWorkspaceReadIn {
    id: String,
    /// One file to read.
    #[serde(default)]
    path: Option<String>,
    /// Several files to read in one response (at most 16); mutually exclusive with `path`.
    #[serde(default)]
    paths: Option<Vec<String>>,
    /// First line to return, 1-based (single-file form only).
    #[serde(default)]
    start_line: Option<u64>,
    /// Last line to return, 1-based inclusive (single-file form only).
    #[serde(default)]
    end_line: Option<u64>,
}

/// `coding_workspaces.search` — literal or regex search across the workspace.
#[derive(schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
#[allow(dead_code)]
struct CodingWorkspaceSearchIn {
    id: String,
    /// Literal text to find, or a regular expression when `regex` is true.
    pattern: String,
    #[serde(default)]
    regex: Option<bool>,
    /// Default true.
    #[serde(default)]
    case_sensitive: Option<bool>,
    #[serde(default)]
    path_prefix: Option<String>,
    #[serde(default)]
    include: Option<Vec<String>>,
    #[serde(default)]
    exclude: Option<Vec<String>>,
    #[serde(default)]
    context_lines: Option<usize>,
    #[serde(default)]
    max_results: Option<usize>,
}

/// `coding_workspaces.apply` — apply an atomic batch of edit operations.
#[derive(schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
#[allow(dead_code)]
struct CodingWorkspaceApplyIn {
    id: String,
    /// When supplied, the apply only succeeds if the workspace is still at this revision.
    #[serde(default)]
    expected_revision: Option<i64>,
    ops: Vec<CodingEditOp>,
}

/// Where an imported tree comes from.
#[derive(schemars::JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
#[allow(dead_code)]
enum CodingImportSource {
    /// A tree uploaded earlier to the coding service's `POST /api/sources`.
    Upload { id: String },
    /// A GitHub repository at a ref, imported through the App installation.
    Git {
        repo: String,
        #[serde(rename = "ref", default = "default_git_ref")]
        git_ref: String,
    },
}

/// `coding_workspaces.import` — merge a second source into an existing workspace.
#[derive(schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
#[allow(dead_code)]
struct CodingWorkspaceImportIn {
    id: String,
    #[serde(rename = "from")]
    from: CodingImportSource,
    /// Destination directory for the imported files (e.g. `sources/billing`); omitted = root.
    #[serde(default)]
    prefix: Option<String>,
    /// Import only source paths matching these globs.
    #[serde(default)]
    include: Option<Vec<String>>,
    /// Skip source paths matching these globs.
    #[serde(default)]
    exclude: Option<Vec<String>>,
    /// Overwrite existing files at colliding paths instead of skipping them.
    #[serde(default)]
    replace: Option<bool>,
    /// When supplied, the import only succeeds if the workspace is still at this revision.
    #[serde(default)]
    expected_revision: Option<i64>,
    /// Mark the imported root read-only: mutations and later imports under it are refused
    /// `path_protected`.
    #[serde(default)]
    read_only: Option<bool>,
}

/// `coding_workspaces.diff` — unified diff against the workspace's base snapshot.
#[derive(schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
#[allow(dead_code)]
struct CodingWorkspaceDiffIn {
    id: String,
    /// Restrict the diff to these exact paths.
    #[serde(default)]
    paths: Option<Vec<String>>,
}

/// `coding_workspaces.symbols` — tree-sitter outline of Rust and Python workspace files.
#[derive(schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
#[allow(dead_code)]
struct CodingWorkspaceSymbolsIn {
    id: String,
    /// One file to outline.
    #[serde(default)]
    path: Option<String>,
    /// Several files to outline; mutually exclusive with `path`.
    #[serde(default)]
    paths: Option<Vec<String>>,
    #[serde(default)]
    path_prefix: Option<String>,
    #[serde(default)]
    include: Option<Vec<String>>,
    #[serde(default)]
    exclude: Option<Vec<String>>,
}

/// `coding_workspaces.graph` — deterministic code graph and optional graph analyses.
#[derive(schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
#[allow(dead_code)]
struct CodingWorkspaceGraphIn {
    /// Workspace id.
    id: String,
    /// Restrict analysis to files under this relative directory.
    #[serde(default)]
    path_prefix: Option<String>,
    /// Keep only paths matching these globs (at most 64).
    #[serde(default)]
    include: Vec<String>,
    /// Skip paths matching these globs (at most 64).
    #[serde(default)]
    exclude: Vec<String>,
    /// Restrict analysis to these language names.
    #[serde(default)]
    languages: Vec<String>,
    /// Analyses to run (`cycles`, `coupling`, `routes`, `dead_code`, `boundaries`).
    #[serde(default)]
    analyses: Vec<String>,
}

/// `coding_workspaces.architecture` — low-level architecture artifact bundle.
#[derive(schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
#[allow(dead_code)]
struct CodingWorkspaceArchitectureIn {
    /// Workspace id.
    id: String,
    /// Restrict analysis to files under this relative directory.
    #[serde(default)]
    path_prefix: Option<String>,
    /// Keep only paths matching these globs (at most 64).
    #[serde(default)]
    include: Vec<String>,
    /// Skip paths matching these globs (at most 64).
    #[serde(default)]
    exclude: Vec<String>,
    /// Restrict analysis to these language names.
    #[serde(default)]
    languages: Vec<String>,
}

/// `coding_workspaces.diagrams` — programmatic UML / architecture diagrams.
#[derive(schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
#[allow(dead_code)]
struct CodingWorkspaceDiagramsIn {
    /// Workspace id.
    id: String,
    /// Restrict analysis to files under this relative directory.
    #[serde(default)]
    path_prefix: Option<String>,
    /// Keep only paths matching these globs (at most 64).
    #[serde(default)]
    include: Vec<String>,
    /// Skip paths matching these globs (at most 64).
    #[serde(default)]
    exclude: Vec<String>,
    /// Restrict analysis to these language names.
    #[serde(default)]
    languages: Vec<String>,
    /// The diagrams to generate; at least one is required.
    diagrams: Vec<CodingIntelligenceDiagram>,
}

/// `coding_workspaces.traceability` — BDD and artifact-anchor traceability.
#[derive(schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
#[allow(dead_code)]
struct CodingWorkspaceTraceabilityIn {
    /// Workspace id.
    id: String,
    /// Restrict analysis to files under this relative directory.
    #[serde(default)]
    path_prefix: Option<String>,
    /// Keep only paths matching these globs (at most 64).
    #[serde(default)]
    include: Vec<String>,
    /// Skip paths matching these globs (at most 64).
    #[serde(default)]
    exclude: Vec<String>,
    /// Restrict analysis to these language names.
    #[serde(default)]
    languages: Vec<String>,
    /// Caller-supplied artifact anchors.
    #[serde(default)]
    anchors: Vec<CodingAnchorInput>,
}

/// `coding_workspaces.impact` — change impact for changed paths.
#[derive(schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
#[allow(dead_code)]
struct CodingWorkspaceImpactIn {
    /// Workspace id.
    id: String,
    /// Changed paths relative to the workspace root.
    #[serde(default)]
    paths: Vec<String>,
    /// Include the workspace diff when true (default true).
    #[serde(default)]
    include_workspace_diff: Option<bool>,
    /// Restrict analysis to files under this relative directory.
    #[serde(default)]
    path_prefix: Option<String>,
    /// Keep only paths matching these globs (at most 64).
    #[serde(default)]
    include: Vec<String>,
    /// Skip paths matching these globs (at most 64).
    #[serde(default)]
    exclude: Vec<String>,
    /// Restrict analysis to these language names.
    #[serde(default)]
    languages: Vec<String>,
}

/// The closed set of `POST /api/github` operations (mirrors `coding/src/github_gateway.rs`).
#[derive(schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
#[allow(dead_code)]
enum CodingGithubOp {
    /// Create an issue.
    IssuesCreate,
    /// Read one issue.
    IssuesGet,
    /// List issues (excluding pull requests).
    IssuesList,
    /// Update an issue.
    IssuesUpdate,
    /// Comment on an issue or pull request.
    IssuesComment,
    /// Close an issue.
    IssuesClose,
    /// Add labels to an issue.
    IssuesLabelsAdd,
    /// Remove labels from an issue.
    IssuesLabelsRemove,
    /// Add assignees to an issue.
    IssuesAssigneesAdd,
    /// Remove assignees from an issue.
    IssuesAssigneesRemove,
    /// List milestones.
    IssuesMilestonesList,
    /// Create a milestone.
    IssuesMilestonesCreate,
    /// Read one allowlisted repository.
    ReposGet,
    /// List an allowlisted organisation's repositories (filtered to the source allowlist).
    ReposList,
    /// List branches.
    BranchesList,
    /// Read one branch.
    BranchesGet,
    /// Create a branch.
    BranchesCreate,
    /// Delete a non-default branch.
    BranchesDelete,
    /// Read one commit.
    CommitsGet,
    /// List the files changed by a commit with bounded patches.
    CommitsFiles,
    /// Compare two refs or commits with a bounded commit and file/patch list.
    CommitsCompare,
    /// Create or update files in one commit on a non-default branch.
    CommitsCreateFileChanges,
    /// Open a pull request.
    PullsCreate,
    /// Read one pull request.
    PullsGet,
    /// List the changed files of a pull request with bounded patches.
    PullsFiles,
    /// List pull requests.
    PullsList,
    /// List the files changed by a pull request (raw GitHub page).
    PullsListFiles,
    /// List the commits in a pull request, paged and bounded.
    PullsCommitsList,
    /// Update a pull request.
    PullsUpdate,
    /// Submit a review.
    PullsReview,
    /// Comment on a pull request.
    PullsComment,
    /// Read checks and combined status with a three-valued verdict.
    PullsChecks,
    /// Merge a pull request.
    PullsMerge,
    /// List Actions workflow runs.
    ActionsRunsList,
    /// Read one Actions run with its jobs.
    ActionsRunsGet,
    /// Read an Actions run's log archive.
    ActionsRunsLogs,
    /// Re-run a workflow run.
    ActionsRunsRerun,
    /// Cancel a workflow run.
    ActionsRunsCancel,
    /// List Actions workflows.
    WorkflowsList,
    /// Dispatch a workflow on a ref.
    WorkflowsDispatch,
    /// Enable a workflow.
    WorkflowsEnable,
    /// Disable a workflow.
    WorkflowsDisable,
}

/// Issue/PR/milestone state filter.
#[derive(schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
#[allow(dead_code)]
enum CodingGithubState {
    /// Open items.
    Open,
    /// Closed items.
    Closed,
    /// All items.
    All,
}

/// Review action submitted by `pulls_review`.
#[derive(schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
#[allow(dead_code)]
enum CodingReviewEvent {
    /// Approve.
    Approve,
    /// Request changes.
    RequestChanges,
    /// Comment only.
    Comment,
}

/// Merge method for `pulls_merge`.
#[derive(schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
#[allow(dead_code)]
enum CodingMergeMethod {
    /// Merge commit.
    Merge,
    /// Squash.
    Squash,
    /// Rebase.
    Rebase,
}

/// Encoding of one file change's content.
#[derive(schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
#[allow(dead_code)]
enum CodingFileEncoding {
    /// UTF-8 text.
    Utf8,
    /// Base64 bytes.
    Base64,
}

/// One file change in `commits_create_file_changes`.
#[derive(schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
#[allow(dead_code)]
struct CodingFileChangeIn {
    /// Repository-relative path.
    path: String,
    /// Content (empty for a deletion).
    #[serde(default)]
    content: Option<String>,
    /// Content encoding.
    #[serde(default)]
    encoding: Option<CodingFileEncoding>,
    /// Delete the path instead of writing it.
    #[serde(default)]
    delete: Option<bool>,
}

/// `coding_github.call` — the typed `POST /api/github` gateway request (mirrors coding
/// `GithubRequest`; coding validates the fields and enforces its repository allowlists).
#[derive(schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
#[allow(dead_code)]
struct CodingGithubCallIn {
    /// Which closed GitHub operation to run.
    op: CodingGithubOp,
    /// Target repository, `owner/name`. Empty only for `repos_list`, which addresses an
    /// organisation through `owner`.
    #[serde(default)]
    repo: String,
    /// GitHub organisation for `repos_list`; other operations take their owner from `repo`.
    #[serde(default)]
    owner: Option<String>,
    /// Issue number.
    #[serde(default)]
    issue_number: Option<u32>,
    /// Pull request number.
    #[serde(default)]
    pull_number: Option<u32>,
    /// Milestone number.
    #[serde(default)]
    milestone_number: Option<u32>,
    /// Actions run id.
    #[serde(default)]
    run_id: Option<u64>,
    /// Actions workflow id or filename.
    #[serde(default)]
    workflow_id: Option<String>,
    /// Title for an issue, pull request or milestone.
    #[serde(default)]
    title: Option<String>,
    /// Body text for a comment, issue, pull request or review.
    #[serde(default)]
    body: Option<String>,
    /// Milestone description.
    #[serde(default)]
    description: Option<String>,
    /// Milestone due date.
    #[serde(default)]
    due_on: Option<String>,
    /// Commit message for `commits_create_file_changes`.
    #[serde(default)]
    message: Option<String>,
    /// Merge commit title.
    #[serde(default)]
    commit_title: Option<String>,
    /// Merge commit message.
    #[serde(default)]
    commit_message: Option<String>,
    /// State filter or new state.
    #[serde(default)]
    state: Option<CodingGithubState>,
    /// Label names.
    #[serde(default)]
    labels: Option<Vec<String>>,
    /// Assignee logins.
    #[serde(default)]
    assignees: Option<Vec<String>>,
    /// Single assignee filter for `issues_list`.
    #[serde(default)]
    assignee: Option<String>,
    /// Clear the issue milestone.
    #[serde(default)]
    clear_milestone: Option<bool>,
    /// Branch name.
    #[serde(default)]
    branch: Option<String>,
    /// Base ref.
    #[serde(default)]
    base: Option<String>,
    /// Head ref.
    #[serde(default)]
    head: Option<String>,
    /// Commit sha or ref.
    #[serde(default)]
    sha: Option<String>,
    /// Ref for workflow dispatch.
    #[serde(default, rename = "ref")]
    git_ref: Option<String>,
    /// Commit sha filter for `actions_runs_list`.
    #[serde(default)]
    head_sha: Option<String>,
    /// One-based page number.
    #[serde(default)]
    page: Option<u32>,
    /// Page size (1..=100).
    #[serde(default)]
    per_page: Option<u32>,
    /// Actions run status filter.
    #[serde(default)]
    status: Option<String>,
    /// Actions run event filter.
    #[serde(default)]
    event: Option<String>,
    /// Open a draft pull request.
    #[serde(default)]
    draft: Option<bool>,
    /// Review action for `pulls_review`.
    #[serde(default)]
    review_event: Option<CodingReviewEvent>,
    /// Merge method for `pulls_merge`.
    #[serde(default)]
    merge_method: Option<CodingMergeMethod>,
    /// Minimum successful check count for `pulls_checks`.
    #[serde(default)]
    expected_checks: Option<u32>,
    /// Check names that must each succeed for `pulls_checks`.
    #[serde(default)]
    required_checks: Option<Vec<String>>,
    /// File changes for `commits_create_file_changes`.
    #[serde(default)]
    changes: Option<Vec<CodingFileChangeIn>>,
    /// Workflow dispatch inputs.
    #[serde(default)]
    inputs: Option<std::collections::BTreeMap<String, String>>,
    /// Enable debug logging on a workflow rerun.
    #[serde(default)]
    enable_debug_logging: Option<bool>,
}

fn coding_workspace_create_input() -> Schema {
    schemars::schema_for!(CodingWorkspaceCreateIn)
}
fn coding_workspace_id_input() -> Schema {
    schemars::schema_for!(CodingWorkspaceIdIn)
}
fn coding_workspace_tree_input() -> Schema {
    schemars::schema_for!(CodingWorkspaceTreeIn)
}
fn coding_workspace_read_input() -> Schema {
    schemars::schema_for!(CodingWorkspaceReadIn)
}
fn coding_workspace_search_input() -> Schema {
    schemars::schema_for!(CodingWorkspaceSearchIn)
}
fn coding_workspace_apply_input() -> Schema {
    schemars::schema_for!(CodingWorkspaceApplyIn)
}
fn coding_workspace_import_input() -> Schema {
    schemars::schema_for!(CodingWorkspaceImportIn)
}
fn coding_workspace_diff_input() -> Schema {
    schemars::schema_for!(CodingWorkspaceDiffIn)
}
fn coding_workspace_symbols_input() -> Schema {
    schemars::schema_for!(CodingWorkspaceSymbolsIn)
}
fn coding_workspace_graph_input() -> Schema {
    schemars::schema_for!(CodingWorkspaceGraphIn)
}
fn coding_workspace_architecture_input() -> Schema {
    schemars::schema_for!(CodingWorkspaceArchitectureIn)
}
fn coding_workspace_diagrams_input() -> Schema {
    schemars::schema_for!(CodingWorkspaceDiagramsIn)
}
fn coding_workspace_traceability_input() -> Schema {
    schemars::schema_for!(CodingWorkspaceTraceabilityIn)
}
fn coding_workspace_impact_input() -> Schema {
    schemars::schema_for!(CodingWorkspaceImpactIn)
}
fn coding_github_call_input() -> Schema {
    schemars::schema_for!(CodingGithubCallIn)
}

fn coding_workspaces_create() -> ActionSpec {
    let mut action = spec(Target {
        name: "coding_workspaces.create",
        service: "coding",
        method: "POST",
        path: "/api/workspaces",
        scopes: WRITE,
        timeout_ms: 30_000,
        effect: Effect::Write,
        idempotent: false,
    });
    action.input = SchemaRef::Compiled(coding_workspace_create_input);
    action
}
inventory::submit! { ActionRegistration::new(coding_workspaces_create) }

fn coding_workspaces_status() -> ActionSpec {
    let mut action = spec(Target {
        name: "coding_workspaces.status",
        service: "coding",
        method: "POST",
        path: "/api/workspaces/status",
        scopes: READ,
        timeout_ms: 30_000,
        effect: Effect::Read,
        idempotent: true,
    });
    action.input = SchemaRef::Compiled(coding_workspace_id_input);
    action
}
inventory::submit! { ActionRegistration::new(coding_workspaces_status) }

fn coding_workspaces_tree() -> ActionSpec {
    let mut action = spec(Target {
        name: "coding_workspaces.tree",
        service: "coding",
        method: "POST",
        path: "/api/workspaces/tree",
        scopes: READ,
        timeout_ms: 30_000,
        effect: Effect::Read,
        idempotent: true,
    });
    action.input = SchemaRef::Compiled(coding_workspace_tree_input);
    action
}
inventory::submit! { ActionRegistration::new(coding_workspaces_tree) }

fn coding_workspaces_read() -> ActionSpec {
    let mut action = spec(Target {
        name: "coding_workspaces.read",
        service: "coding",
        method: "POST",
        path: "/api/workspaces/read",
        scopes: READ,
        timeout_ms: 30_000,
        effect: Effect::Read,
        idempotent: true,
    });
    action.input = SchemaRef::Compiled(coding_workspace_read_input);
    action
}
inventory::submit! { ActionRegistration::new(coding_workspaces_read) }

fn coding_workspaces_search() -> ActionSpec {
    let mut action = spec(Target {
        name: "coding_workspaces.search",
        service: "coding",
        method: "POST",
        path: "/api/workspaces/search",
        scopes: READ,
        timeout_ms: 30_000,
        effect: Effect::Read,
        idempotent: true,
    });
    action.input = SchemaRef::Compiled(coding_workspace_search_input);
    action
}
inventory::submit! { ActionRegistration::new(coding_workspaces_search) }

fn coding_workspaces_apply() -> ActionSpec {
    let mut action = spec(Target {
        name: "coding_workspaces.apply",
        service: "coding",
        method: "POST",
        path: "/api/workspaces/apply",
        scopes: WRITE,
        timeout_ms: 30_000,
        effect: Effect::Write,
        idempotent: false,
    });
    action.input = SchemaRef::Compiled(coding_workspace_apply_input);
    action
}
inventory::submit! { ActionRegistration::new(coding_workspaces_apply) }

fn coding_workspaces_import() -> ActionSpec {
    let mut action = spec(Target {
        name: "coding_workspaces.import",
        service: "coding",
        method: "POST",
        path: "/api/workspaces/import",
        scopes: WRITE,
        timeout_ms: 30_000,
        effect: Effect::Write,
        idempotent: false,
    });
    action.input = SchemaRef::Compiled(coding_workspace_import_input);
    action
}
inventory::submit! { ActionRegistration::new(coding_workspaces_import) }

fn coding_workspaces_diff() -> ActionSpec {
    let mut action = spec(Target {
        name: "coding_workspaces.diff",
        service: "coding",
        method: "POST",
        path: "/api/workspaces/diff",
        scopes: READ,
        timeout_ms: 30_000,
        effect: Effect::Read,
        idempotent: true,
    });
    action.input = SchemaRef::Compiled(coding_workspace_diff_input);
    action
}
inventory::submit! { ActionRegistration::new(coding_workspaces_diff) }

fn coding_workspaces_symbols() -> ActionSpec {
    let mut action = spec(Target {
        name: "coding_workspaces.symbols",
        service: "coding",
        method: "POST",
        path: "/api/workspaces/symbols",
        scopes: READ,
        timeout_ms: 30_000,
        effect: Effect::Read,
        idempotent: true,
    });
    action.input = SchemaRef::Compiled(coding_workspace_symbols_input);
    action
}
inventory::submit! { ActionRegistration::new(coding_workspaces_symbols) }

/// `coding_workspaces.graph` — build the deterministic code graph and optional analyses.
fn coding_workspaces_graph() -> ActionSpec {
    let mut action = spec(Target {
        name: "coding_workspaces.graph",
        service: "coding",
        method: "POST",
        path: "/api/workspaces/graph",
        scopes: READ,
        timeout_ms: 60_000,
        effect: Effect::Read,
        idempotent: true,
    });
    action.input = SchemaRef::Compiled(coding_workspace_graph_input);
    action
}
inventory::submit! { ActionRegistration::new(coding_workspaces_graph) }

/// `coding_workspaces.architecture` — low-level architecture artifact bundle.
fn coding_workspaces_architecture() -> ActionSpec {
    let mut action = spec(Target {
        name: "coding_workspaces.architecture",
        service: "coding",
        method: "POST",
        path: "/api/workspaces/architecture",
        scopes: READ,
        timeout_ms: 60_000,
        effect: Effect::Read,
        idempotent: true,
    });
    action.input = SchemaRef::Compiled(coding_workspace_architecture_input);
    action
}
inventory::submit! { ActionRegistration::new(coding_workspaces_architecture) }

/// `coding_workspaces.diagrams` — programmatic UML / architecture diagrams.
fn coding_workspaces_diagrams() -> ActionSpec {
    let mut action = spec(Target {
        name: "coding_workspaces.diagrams",
        service: "coding",
        method: "POST",
        path: "/api/workspaces/diagrams",
        scopes: READ,
        timeout_ms: 60_000,
        effect: Effect::Read,
        idempotent: true,
    });
    action.input = SchemaRef::Compiled(coding_workspace_diagrams_input);
    action
}
inventory::submit! { ActionRegistration::new(coding_workspaces_diagrams) }

/// `coding_workspaces.traceability` — BDD and artifact-anchor traceability.
fn coding_workspaces_traceability() -> ActionSpec {
    let mut action = spec(Target {
        name: "coding_workspaces.traceability",
        service: "coding",
        method: "POST",
        path: "/api/workspaces/traceability",
        scopes: READ,
        timeout_ms: 60_000,
        effect: Effect::Read,
        idempotent: true,
    });
    action.input = SchemaRef::Compiled(coding_workspace_traceability_input);
    action
}
inventory::submit! { ActionRegistration::new(coding_workspaces_traceability) }

/// `coding_workspaces.impact` — change impact for changed workspace paths.
fn coding_workspaces_impact() -> ActionSpec {
    let mut action = spec(Target {
        name: "coding_workspaces.impact",
        service: "coding",
        method: "POST",
        path: "/api/workspaces/impact",
        scopes: READ,
        timeout_ms: 60_000,
        effect: Effect::Read,
        idempotent: true,
    });
    action.input = SchemaRef::Compiled(coding_workspace_impact_input);
    action
}
inventory::submit! { ActionRegistration::new(coding_workspaces_impact) }

/// `coding_workspaces.list` — list the tenant's workspaces.
#[derive(schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
#[allow(dead_code)]
struct CodingWorkspaceListIn {
    /// Maximum workspaces to return; default 50, at most 200.
    #[serde(default)]
    limit: Option<u32>,
    /// Id cursor from the previous page's `next`.
    #[serde(default)]
    after: Option<String>,
}

/// `coding_workspaces.restore` — restore workspace paths from the creation snapshot.
#[derive(schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
#[allow(dead_code)]
struct CodingWorkspaceRestoreIn {
    id: String,
    /// Exact paths to restore; omitted or empty restores the whole tree.
    #[serde(default)]
    paths: Option<Vec<String>>,
    #[serde(default)]
    expected_revision: Option<i64>,
    /// Revision to restore to; omitted restores the creation/base snapshot (revision 0).
    #[serde(default)]
    revision: Option<i64>,
}

/// `coding_jobs.events` — read a job's event log by id in a body.
#[derive(schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
#[allow(dead_code)]
struct CodingJobEventsIn {
    id: String,
    #[serde(default)]
    after: Option<i64>,
    #[serde(default)]
    limit: Option<u32>,
}

fn coding_workspace_list_input() -> Schema {
    schemars::schema_for!(CodingWorkspaceListIn)
}
fn coding_workspace_restore_input() -> Schema {
    schemars::schema_for!(CodingWorkspaceRestoreIn)
}
fn coding_job_events_input() -> Schema {
    schemars::schema_for!(CodingJobEventsIn)
}

fn coding_workspaces_list() -> ActionSpec {
    let mut action = spec(Target {
        name: "coding_workspaces.list",
        service: "coding",
        method: "POST",
        path: "/api/workspaces/list",
        scopes: READ,
        timeout_ms: 30_000,
        effect: Effect::Read,
        idempotent: true,
    });
    action.input = SchemaRef::Compiled(coding_workspace_list_input);
    action
}
inventory::submit! { ActionRegistration::new(coding_workspaces_list) }

fn coding_workspaces_delete() -> ActionSpec {
    let mut action = spec(Target {
        name: "coding_workspaces.delete",
        service: "coding",
        method: "POST",
        path: "/api/workspaces/delete",
        scopes: WRITE,
        timeout_ms: 30_000,
        effect: Effect::Write,
        idempotent: false,
    });
    action.input = SchemaRef::Compiled(coding_workspace_id_input);
    action
}
inventory::submit! { ActionRegistration::new(coding_workspaces_delete) }

fn coding_workspaces_restore() -> ActionSpec {
    let mut action = spec(Target {
        name: "coding_workspaces.restore",
        service: "coding",
        method: "POST",
        path: "/api/workspaces/restore",
        scopes: WRITE,
        timeout_ms: 30_000,
        effect: Effect::Write,
        idempotent: false,
    });
    action.input = SchemaRef::Compiled(coding_workspace_restore_input);
    action
}
inventory::submit! { ActionRegistration::new(coding_workspaces_restore) }

fn coding_jobs_cancel() -> ActionSpec {
    let mut action = spec(Target {
        name: "coding_jobs.cancel",
        service: "coding",
        method: "POST",
        path: "/api/jobs/cancel",
        scopes: WRITE,
        timeout_ms: 5_000,
        effect: Effect::Write,
        idempotent: true,
    });
    action.input = SchemaRef::Compiled(coding_job_get_input);
    action
}
inventory::submit! { ActionRegistration::new(coding_jobs_cancel) }

fn coding_jobs_events() -> ActionSpec {
    let mut action = spec(Target {
        name: "coding_jobs.events",
        service: "coding",
        method: "POST",
        path: "/api/jobs/events",
        scopes: READ,
        timeout_ms: 5_000,
        effect: Effect::Read,
        idempotent: true,
    });
    action.input = SchemaRef::Compiled(coding_job_events_input);
    action
}
inventory::submit! { ActionRegistration::new(coding_jobs_events) }

/// `coding_jobs.list` — list tenant jobs with cursor and kind/status filters.
fn coding_jobs_list() -> ActionSpec {
    let mut action = spec(Target {
        name: "coding_jobs.list",
        service: "coding",
        method: "POST",
        path: "/api/jobs/list",
        scopes: READ,
        timeout_ms: 5_000,
        effect: Effect::Read,
        idempotent: true,
    });
    action.input = SchemaRef::Compiled(coding_job_list_input);
    action
}
inventory::submit! { ActionRegistration::new(coding_jobs_list) }

/// `coding_jobs.files` — page a job's stored artifact changed files.
fn coding_jobs_files() -> ActionSpec {
    let mut action = spec(Target {
        name: "coding_jobs.files",
        service: "coding",
        method: "POST",
        path: "/api/jobs/files",
        scopes: READ,
        timeout_ms: 10_000,
        effect: Effect::Read,
        idempotent: true,
    });
    action.input = SchemaRef::Compiled(coding_job_files_input);
    action
}
inventory::submit! { ActionRegistration::new(coding_jobs_files) }

/// `coding_jobs.artifacts` — fetch one stored complete report artifact as the exact
/// uncompressed JSON bytes the runner uploaded, so `sha256(body)` equals the job result's
/// `artifact.sha256`.
///
/// A POST, not a GET, for the same reason as `coding_jobs.get`: the engine has no path
/// templating and a GET carries no body. The body is the coding service's closed
/// `JobArtifactRequest` (`{id, kind, source?}`).
fn coding_jobs_artifacts() -> ActionSpec {
    let mut action = spec(Target {
        name: "coding_jobs.artifacts",
        service: "coding",
        method: "POST",
        path: "/api/jobs/artifacts",
        scopes: READ,
        timeout_ms: 30_000,
        effect: Effect::Read,
        idempotent: true,
    });
    action.input = SchemaRef::Compiled(coding_job_artifacts_input);
    action
}
inventory::submit! { ActionRegistration::new(coding_jobs_artifacts) }

/// `coding_workspaces.blob` — read a base64 byte range of a workspace file.
fn coding_workspaces_blob() -> ActionSpec {
    let mut action = spec(Target {
        name: "coding_workspaces.blob",
        service: "coding",
        method: "POST",
        path: "/api/workspaces/blob",
        scopes: READ,
        timeout_ms: 30_000,
        effect: Effect::Read,
        idempotent: true,
    });
    action.input = SchemaRef::Compiled(coding_workspace_blob_input);
    action
}
inventory::submit! { ActionRegistration::new(coding_workspaces_blob) }

/// `coding_workspaces.revisions` — list immutable workspace revision history.
fn coding_workspaces_revisions() -> ActionSpec {
    let mut action = spec(Target {
        name: "coding_workspaces.revisions",
        service: "coding",
        method: "POST",
        path: "/api/workspaces/revisions",
        scopes: READ,
        timeout_ms: 30_000,
        effect: Effect::Read,
        idempotent: true,
    });
    action.input = SchemaRef::Compiled(coding_workspace_revisions_input);
    action
}
inventory::submit! { ActionRegistration::new(coding_workspaces_revisions) }

/// `coding_workspaces.checkpoint` — label a workspace revision without moving it.
fn coding_workspaces_checkpoint() -> ActionSpec {
    let mut action = spec(Target {
        name: "coding_workspaces.checkpoint",
        service: "coding",
        method: "POST",
        path: "/api/workspaces/checkpoint",
        scopes: WRITE,
        timeout_ms: 30_000,
        effect: Effect::Write,
        idempotent: false,
    });
    action.input = SchemaRef::Compiled(coding_workspace_checkpoint_input);
    action
}
inventory::submit! { ActionRegistration::new(coding_workspaces_checkpoint) }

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

/// `coding_capabilities.get` — the coding service's static capability document (profiles,
/// accepted/refused job kinds, runner flags and code-intelligence schema versions).
fn coding_capabilities_get() -> ActionSpec {
    spec(Target {
        name: "coding_capabilities.get",
        service: "coding",
        method: "GET",
        path: "/api/capabilities",
        scopes: READ,
        timeout_ms: 10_000,
        effect: Effect::Read,
        idempotent: true,
    })
}
inventory::submit! { ActionRegistration::new(coding_capabilities_get) }

/// `coding_github.call` — one typed `POST /api/github` operation; the path and method come from
/// the proof-core coding surface table (#2780).
fn coding_github_call() -> ActionSpec {
    let route = conveyor_proof_core::CodingAction::GithubCall;
    let mut action = spec(Target {
        name: "coding_github.call",
        service: "coding",
        method: route.method(),
        path: route.path(),
        scopes: WRITE,
        timeout_ms: 60_000,
        effect: Effect::Write,
        idempotent: false,
    });
    action.input = SchemaRef::Compiled(coding_github_call_input);
    action
}
inventory::submit! { ActionRegistration::new(coding_github_call) }
