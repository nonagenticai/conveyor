#![forbid(unsafe_code)]
//! CONTENT WP3 (conveyor#2942) — the sandboxed build/verify runner action `content.build_verify`
//! (R10; I9).
//!
//! Only a **repository-admin configured profile** runs: profiles live in tenant settings under
//! `settings.content_build_profiles.<repository id | slug>.<profile>` and carry a closed runner
//! kind, an argv command list (at least a `verify` command), allowed output roots and CPU, memory,
//! wall and output caps. Arbitrary commands supplied by a content spec are refused by name
//! (`arbitrary_command_refused`), an unknown runner kind fails permanently by name
//! (`unknown_runner_kind`), and no repository write token is ever placed in the job: the sandbox
//! runs with `read_only_fetch: true`, `write_token: false`, `egress: false` and `non_root: true`
//! within the profile's caps.
//!
//! Rust repositories use the non-compiling hooks (`cargo fmt`, `cargo metadata`) and the
//! GitHub-hosted `preflight.yml` as the compile verdict; any local compiling Cargo argv
//! (`cargo build/test/check/clippy/run/bench/doc/...`) is refused `local_cargo_compile_refused`.
//!
//! [`complete_build_verify_tx`] turns a completed runner report into the bounded `report.json`
//! document (`status`/`build_verified`, `commands[argv, exit_code, ms, tail]`,
//! `changed_files[path, sha256, document_id]`, `artifacts`) and stores each changed build output
//! as a tenant document under the configured output roots (`dist/`, `build/`); a protected path
//! such as `scripts/` or `.github/` is refused and a non-zero verify exit records a failed
//! `build_verified` status that [`delivery_build_gate`] refuses.

use std::collections::BTreeSet;

use base64::Engine as _;
use conveyor_domain::TenantId;
use conveyor_domain::runner::{JobEnvelope, Limits, Output};
use conveyor_store as store;
use conveyor_store::document::NewDocument;
use conveyor_store::repository::RepositoryRecord;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::integrations::github::RepoRef;
use crate::invoke::{ActionError, HandlerCtx};

use super::common;
use super::delivery::ContentFileIn;

/// The runner kind and action slug.
pub const KIND: &str = "content.build_verify";
/// The build report document schema marker.
pub const REPORT_SCHEMA: &str = "content.build_report/1";
/// The `document.meta` key carrying the build/verify report.
pub const REPORT_KEY: &str = "build_verify";
/// The changed build output document schema marker.
pub const OUTPUT_SCHEMA: &str = "content.build_output/1";
/// The tenant-settings key carrying the repository-admin configured profiles.
pub const SETTINGS_KEY: &str = "content_build_profiles";
/// The fixed report artefact name.
pub const REPORT_NAME: &str = "report.json";
/// The declared changed-outputs archive artefact name.
pub const BUILD_OUTPUTS_ARCHIVE: &str = "build_outputs.zip";
/// The GitHub-hosted preflight workflow that is the Rust compile verdict.
pub const PREFLIGHT_WORKFLOW: &str = "preflight.yml";
/// The compile verdict recorded for a Rust repository profile.
pub const COMPILE_VERDICT_PREFLIGHT: &str = "github_hosted_preflight";
/// The compile verdict recorded for a non-Rust profile.
pub const COMPILE_VERDICT_PROFILE: &str = "profile_commands";
/// The closed set of runner kinds a profile may name.
pub const KNOWN_RUNNER_KINDS: [&str; 5] = ["website_manifest", "node", "python", "rust", "static"];
/// The repository roots a build output may write to.
pub const ALLOWED_OUTPUT_ROOTS: [&str; 2] = ["dist/", "build/"];
/// The largest `report.json` accepted.
pub const MAX_REPORT_BYTES: i64 = 4 * 1024 * 1024;
/// The default CPU cap for a build/verify sandbox, in millicores.
pub const DEFAULT_CPU_MILLIS: u32 = 1000;
/// The default memory cap, in bytes.
pub const DEFAULT_MEMORY_BYTES: i64 = 1024 * 1024 * 1024;
/// The default wall-clock cap, in seconds.
pub const DEFAULT_WALL_SECS: i64 = 600;
/// The default build-output byte cap.
pub const DEFAULT_MAX_OUTPUT_BYTES: i64 = 64 * 1024 * 1024;
/// The lowest CPU cap accepted.
pub const MIN_CPU_MILLIS: u32 = 100;
/// The highest CPU cap accepted.
pub const MAX_CPU_MILLIS: u32 = 4000;
/// The lowest memory cap accepted.
pub const MIN_MEMORY_BYTES: i64 = 64 * 1024 * 1024;
/// The highest memory cap accepted.
pub const MAX_MEMORY_BYTES: i64 = 4 * 1024 * 1024 * 1024;
/// The lowest wall-clock cap accepted, in seconds.
pub const MIN_WALL_SECS: i64 = 10;
/// The highest wall-clock cap accepted, in seconds.
pub const MAX_WALL_SECS: i64 = 1800;
/// The lowest build-output byte cap accepted.
pub const MIN_OUTPUT_BYTES: i64 = 1024;
/// The highest build-output byte cap accepted.
pub const MAX_OUTPUT_BYTES: i64 = 256 * 1024 * 1024;
/// The most commands one profile may declare.
pub const MAX_COMMANDS: usize = 8;
/// The shortest command timeout accepted, in milliseconds.
pub const MIN_COMMAND_TIMEOUT_MS: u64 = 1_000;
/// The longest command timeout accepted, in milliseconds.
pub const MAX_COMMAND_TIMEOUT_MS: u64 = 600_000;
/// The default command timeout, in milliseconds.
pub const DEFAULT_COMMAND_TIMEOUT_MS: u64 = 300_000;

const MAX_ATTEMPTS: i32 = 1;

fn invalid(field: &str, code: &str, detail: impl Into<String>) -> ActionError {
    common::invalid(field, code, detail)
}

// ── profile configuration ────────────────────────────────────────────────────────────────

/// The bounded resource caps of a build/verify sandbox.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct BuildCaps {
    /// CPU cap in millicores.
    pub cpu_millis: u32,
    /// Memory cap in bytes.
    pub memory_bytes: i64,
    /// Wall-clock cap in seconds.
    pub wall_secs: i64,
    /// Build-output byte cap.
    pub max_output_bytes: i64,
}

/// One configured command in a profile.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct BuildCommandSpec {
    /// Stable command name (`build`, `verify`, …).
    pub name: String,
    /// The argv array executed directly — never through a shell.
    pub argv: Vec<String>,
    /// The command's own timeout in milliseconds.
    pub timeout_ms: u64,
}

/// One validated repository-admin configured build/verify profile.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct BuildProfile {
    /// The profile name.
    pub name: String,
    /// The runner kind (closed set [`KNOWN_RUNNER_KINDS`]).
    pub kind: String,
    /// The configured argv commands.
    pub commands: Vec<BuildCommandSpec>,
    /// The repository roots build outputs may write to.
    pub allowed_outputs: Vec<String>,
    /// The sandbox resource caps.
    pub caps: BuildCaps,
    /// `github_hosted_preflight` for Rust, else `profile_commands`.
    pub compile_verdict: String,
    /// `preflight.yml` for Rust profiles.
    pub preflight_workflow: Option<String>,
    /// Always false: local compiling Cargo is never permitted.
    pub local_compiling_cargo: bool,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct ProfileCapsIn {
    #[serde(default)]
    cpu_millis: Option<u32>,
    #[serde(default)]
    memory_bytes: Option<i64>,
    #[serde(default)]
    wall_secs: Option<i64>,
    #[serde(default)]
    max_output_bytes: Option<i64>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct ProfileCommandIn {
    name: String,
    argv: Vec<String>,
    #[serde(default)]
    timeout_ms: Option<u64>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct ProfileIn {
    kind: String,
    #[serde(default)]
    commands: Vec<ProfileCommandIn>,
    #[serde(default)]
    allowed_outputs: Option<Vec<String>>,
    #[serde(default)]
    caps: Option<ProfileCapsIn>,
}

fn default_caps() -> BuildCaps {
    BuildCaps {
        cpu_millis: DEFAULT_CPU_MILLIS,
        memory_bytes: DEFAULT_MEMORY_BYTES,
        wall_secs: DEFAULT_WALL_SECS,
        max_output_bytes: DEFAULT_MAX_OUTPUT_BYTES,
    }
}

fn shell_program(program: &str) -> bool {
    let base = program.rsplit('/').next().unwrap_or(program);
    matches!(
        base,
        "sh" | "bash" | "zsh" | "dash" | "fish" | "ksh" | "cmd" | "powershell" | "pwsh"
    )
}

/// The compiling Cargo / rustc subcommand an argv invokes, if any.
fn compiling_cargo_subcommand(argv: &[String]) -> Option<String> {
    let program = argv.first()?;
    let base = program.rsplit('/').next().unwrap_or(program);
    if base == "rustc" {
        return Some("rustc".to_owned());
    }
    if base != "cargo" {
        return None;
    }
    for argument in argv.iter().skip(1) {
        if argument.starts_with('+') || argument.starts_with('-') {
            continue;
        }
        return match argument.as_str() {
            "build" | "test" | "check" | "clippy" | "run" | "bench" | "install" | "doc"
            | "rustc" | "nextest" => Some(argument.clone()),
            _ => None,
        };
    }
    None
}

fn validate_profile(name: &str, raw: ProfileIn) -> Result<BuildProfile, ActionError> {
    let kind = raw.kind.trim().to_ascii_lowercase();
    if !KNOWN_RUNNER_KINDS.contains(&kind.as_str()) {
        let detail = format!(
            "unknown runner kind {:?} for profile {name:?}: it fails permanently by name and is never run",
            raw.kind.trim()
        );
        return Err(common::unprocessable(
            "profile",
            "unknown_runner_kind",
            detail,
        ));
    }
    if raw.commands.is_empty() {
        return Err(invalid(
            "profile.commands",
            "required",
            "a build/verify profile needs at least one command (including verify)",
        ));
    }
    if raw.commands.len() > MAX_COMMANDS {
        return Err(invalid(
            "profile.commands",
            "too_many",
            format!(
                "the profile declares {} commands, over the {MAX_COMMANDS} cap",
                raw.commands.len()
            ),
        ));
    }
    let mut commands = Vec::with_capacity(raw.commands.len());
    let mut names = BTreeSet::new();
    for (index, command) in raw.commands.into_iter().enumerate() {
        let command_name = command.name.trim().to_owned();
        if command_name.is_empty()
            || command_name.len() > 64
            || !command_name
                .chars()
                .all(|ch| ch.is_ascii_lowercase() || ch.is_ascii_digit() || ch == '-' || ch == '_')
        {
            return Err(invalid(
                "profile.commands",
                "invalid_name",
                format!(
                    "command {index} name {command_name:?} must be 1-64 characters of [a-z0-9_-]"
                ),
            ));
        }
        if !names.insert(command_name.clone()) {
            return Err(invalid(
                "profile.commands",
                "duplicate",
                format!("command name {command_name:?} appears twice"),
            ));
        }
        if command.argv.is_empty() || command.argv.len() > 64 {
            return Err(invalid(
                "profile.commands",
                "invalid_argv",
                format!("command {command_name:?} needs an argv array of 1-64 entries"),
            ));
        }
        if command
            .argv
            .iter()
            .any(|argument| argument.is_empty() || argument.contains('\0'))
        {
            return Err(invalid(
                "profile.commands",
                "invalid_argv",
                format!("command {command_name:?} carries an empty or NUL argv entry"),
            ));
        }
        let program = command.argv[0].rsplit('/').next().unwrap_or("");
        if shell_program(program) {
            return Err(common::unprocessable(
                "profile.commands",
                "shell_command_refused",
                format!(
                    "command {command_name:?} uses a shell {program:?}; profile commands are argv arrays, never a shell string"
                ),
            ));
        }
        if let Some(subcommand) = compiling_cargo_subcommand(&command.argv) {
            return Err(common::unprocessable(
                "profile.commands",
                "local_cargo_compile_refused",
                format!(
                    "command {command_name:?} invokes local compiling Cargo ({subcommand}); a Rust repository uses the non-compiling hooks and the GitHub-hosted {PREFLIGHT_WORKFLOW} preflight as the compile verdict, never local compiling Cargo"
                ),
            ));
        }
        let timeout_ms = command.timeout_ms.unwrap_or(DEFAULT_COMMAND_TIMEOUT_MS);
        if !(MIN_COMMAND_TIMEOUT_MS..=MAX_COMMAND_TIMEOUT_MS).contains(&timeout_ms) {
            return Err(invalid(
                "profile.commands",
                "out_of_range",
                format!(
                    "command {command_name:?} timeout_ms must be between {MIN_COMMAND_TIMEOUT_MS} and {MAX_COMMAND_TIMEOUT_MS}"
                ),
            ));
        }
        commands.push(BuildCommandSpec {
            name: command_name,
            argv: command.argv,
            timeout_ms,
        });
    }
    if !commands.iter().any(|command| command.name == "verify") {
        return Err(invalid(
            "profile.commands",
            "missing_verify",
            "a build/verify profile needs a command named verify",
        ));
    }
    let mut allowed_outputs: Vec<String> = raw.allowed_outputs.unwrap_or_else(|| {
        ALLOWED_OUTPUT_ROOTS
            .iter()
            .map(|root| (*root).to_owned())
            .collect()
    });
    if allowed_outputs.is_empty() {
        return Err(invalid(
            "profile.allowed_outputs",
            "required",
            "a build/verify profile needs at least one output root (dist/ or build/)",
        ));
    }
    let mut seen_roots = BTreeSet::new();
    let mut normalised_roots = Vec::new();
    for root in allowed_outputs.drain(..) {
        let root = root.trim().to_owned();
        if !ALLOWED_OUTPUT_ROOTS.contains(&root.as_str()) {
            return Err(common::unprocessable(
                "profile.allowed_outputs",
                "protected_output_root",
                format!(
                    "output root {root:?} is not one of dist/ or build/; build outputs never edit build scripts, hosting or cluster configuration"
                ),
            ));
        }
        if seen_roots.insert(root.clone()) {
            normalised_roots.push(root);
        }
    }
    let caps_in = raw.caps.unwrap_or_default();
    let defaults = default_caps();
    let caps = BuildCaps {
        cpu_millis: caps_in.cpu_millis.unwrap_or(defaults.cpu_millis),
        memory_bytes: caps_in.memory_bytes.unwrap_or(defaults.memory_bytes),
        wall_secs: caps_in.wall_secs.unwrap_or(defaults.wall_secs),
        max_output_bytes: caps_in
            .max_output_bytes
            .unwrap_or(defaults.max_output_bytes),
    };
    if !(MIN_CPU_MILLIS..=MAX_CPU_MILLIS).contains(&caps.cpu_millis) {
        return Err(invalid(
            "profile.caps.cpu_millis",
            "cap_out_of_range",
            format!("cpu_millis must be between {MIN_CPU_MILLIS} and {MAX_CPU_MILLIS}"),
        ));
    }
    if !(MIN_MEMORY_BYTES..=MAX_MEMORY_BYTES).contains(&caps.memory_bytes) {
        return Err(invalid(
            "profile.caps.memory_bytes",
            "cap_out_of_range",
            format!("memory_bytes must be between {MIN_MEMORY_BYTES} and {MAX_MEMORY_BYTES}"),
        ));
    }
    if !(MIN_WALL_SECS..=MAX_WALL_SECS).contains(&caps.wall_secs) {
        return Err(invalid(
            "profile.caps.wall_secs",
            "cap_out_of_range",
            format!("wall_secs must be between {MIN_WALL_SECS} and {MAX_WALL_SECS}"),
        ));
    }
    if !(MIN_OUTPUT_BYTES..=MAX_OUTPUT_BYTES).contains(&caps.max_output_bytes) {
        return Err(invalid(
            "profile.caps.max_output_bytes",
            "cap_out_of_range",
            format!("max_output_bytes must be between {MIN_OUTPUT_BYTES} and {MAX_OUTPUT_BYTES}"),
        ));
    }
    let (compile_verdict, preflight_workflow) = if kind == "rust" {
        (
            COMPILE_VERDICT_PREFLIGHT.to_owned(),
            Some(PREFLIGHT_WORKFLOW.to_owned()),
        )
    } else {
        (COMPILE_VERDICT_PROFILE.to_owned(), None)
    };
    Ok(BuildProfile {
        name: name.to_owned(),
        kind,
        commands,
        allowed_outputs: normalised_roots,
        caps,
        compile_verdict,
        preflight_workflow,
        local_compiling_cargo: false,
    })
}

/// Load one repository-admin configured profile from `tenant.settings.content_build_profiles`.
pub async fn load_profile_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    repository: &RepositoryRecord,
    profile_name: &str,
) -> Result<BuildProfile, ActionError> {
    let tenant_row = store::actions::tenant_get(&mut *conn, tenant)
        .await
        .map_err(|error| {
            tracing::error!(%error, "content.build_verify: read tenant settings");
            ActionError::internal()
        })?
        .ok_or_else(ActionError::internal)?;
    let not_configured =
        |detail: String| common::unprocessable("profile", "profile_not_configured", detail);
    let root = tenant_row
        .settings
        .get(SETTINGS_KEY)
        .and_then(Value::as_object)
        .ok_or_else(|| {
            not_configured(format!(
                "no build/verify profiles are configured by the repository admin (profile {profile_name:?} for repository {})",
                repository.id
            ))
        })?;
    let slug = RepoRef::parse(&repository.url).map(|repo| repo.slug());
    let repo_profiles = root
        .get(&repository.id.to_string())
        .and_then(Value::as_object)
        .or_else(|| {
            slug.as_deref()
                .and_then(|slug| root.get(slug))
                .and_then(Value::as_object)
        })
        .ok_or_else(|| {
            not_configured(format!(
                "no build/verify profiles are configured by the repository admin for repository {} ({})",
                repository.id, repository.url
            ))
        })?;
    let raw = repo_profiles.get(profile_name).cloned().ok_or_else(|| {
        not_configured(format!(
            "build/verify profile {profile_name:?} is not configured by the repository admin for repository {} ({})",
            repository.id, repository.url
        ))
    })?;
    let parsed: ProfileIn = serde_json::from_value(raw).map_err(|error| {
        invalid(
            "profile",
            "profile_invalid",
            format!("profile {profile_name:?} is not a valid configured profile: {error}"),
        )
    })?;
    validate_profile(profile_name, parsed)
}

fn sandbox_spec(caps: &BuildCaps) -> Value {
    json!({
        "read_only_fetch": true,
        "write_token": false,
        "write_credential": Value::Null,
        "egress": false,
        "network": "none",
        "non_root": true,
        "root_filesystem": "read_only",
        "limits": {
            "cpu_millis": caps.cpu_millis,
            "memory_bytes": caps.memory_bytes,
            "wall_secs": caps.wall_secs,
            "max_output_bytes": caps.max_output_bytes,
        },
    })
}

// ── content.build_verify action ──────────────────────────────────────────────────────────

/// `content.build_verify` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct BuildVerifyIn {
    /// The target repository row.
    pub repository_id: Uuid,
    /// The branch or full commit sha to build and verify.
    #[serde(rename = "ref")]
    pub reference: String,
    /// The repository-admin configured profile name.
    pub profile: String,
    /// Optional forbidden field: arbitrary commands supplied by the content spec are refused.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub commands: Option<Value>,
    /// Optional forbidden field: an arbitrary argv supplied by the content spec is refused.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub argv: Option<Value>,
    /// Optional forbidden field: an arbitrary command supplied by the content spec is refused.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub command: Option<Value>,
    /// Optional forbidden field: an arbitrary script supplied by the content spec is refused.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub script: Option<Value>,
    /// Optional forbidden field: an arbitrary shell supplied by the content spec is refused.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shell: Option<Value>,
}

/// `content.build_verify` output: the enqueued sandbox job and its profile/sandbox declaration.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct BuildVerifyJobOut {
    /// The job row id.
    pub job_id: Uuid,
    /// The runner kind (`content.build_verify`).
    pub kind: String,
    /// The target repository id.
    pub repository_id: String,
    /// The ref the sandbox fetches (read-only).
    #[serde(rename = "ref")]
    pub reference: String,
    /// The profile name.
    pub profile: String,
    /// The profile's runner kind.
    pub runner_kind: String,
    /// The sandbox policy (no write token, no egress, non-root, caps).
    pub sandbox: Value,
    /// `github_hosted_preflight` for Rust, else `profile_commands`.
    pub compile_verdict: String,
    /// `preflight.yml` for Rust profiles.
    pub preflight_workflow: Option<String>,
    /// Always false: local compiling Cargo never runs.
    pub local_compiling_cargo: bool,
    /// The configured commands.
    pub commands: Vec<BuildCommandSpec>,
    /// The configured caps.
    pub caps: BuildCaps,
}

fn validate_ref(value: &str) -> Result<(), ActionError> {
    if value.is_empty()
        || value.len() > 255
        || value
            .chars()
            .any(|ch| ch.is_control() || ch.is_whitespace())
        || value.contains("..")
        || value.starts_with('/')
        || value.ends_with('/')
        || value.starts_with('-')
        || !value
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '/' | '_' | '-' | '.'))
    {
        return Err(invalid(
            "ref",
            "invalid_ref",
            "ref must be a branch or full commit sha: no whitespace, '..', or leading/trailing slash",
        ));
    }
    Ok(())
}

fn validate_profile_name(value: &str) -> Result<(), ActionError> {
    if value.is_empty()
        || value.len() > 64
        || !value
            .chars()
            .all(|ch| ch.is_ascii_lowercase() || ch.is_ascii_digit() || ch == '-' || ch == '_')
    {
        return Err(invalid(
            "profile",
            "invalid_value",
            "profile must be 1-64 lowercase characters of [a-z0-9_-]",
        ));
    }
    Ok(())
}

/// Run a repository-admin configured build/verify profile in the bounded sandbox.
#[crate::action(
    name = "content.build_verify",
    version = 1,
    kind = "internal",
    scopes = ["capabilities:write"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn content_build_verify(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: BuildVerifyIn,
) -> Result<BuildVerifyJobOut, ActionError> {
    let forbidden: [(&'static str, bool); 5] = [
        ("commands", input.commands.is_some()),
        ("argv", input.argv.is_some()),
        ("command", input.command.is_some()),
        ("script", input.script.is_some()),
        ("shell", input.shell.is_some()),
    ];
    if let Some((field, _)) = forbidden.into_iter().find(|(_, present)| *present) {
        return Err(common::unprocessable(
            field,
            "arbitrary_command_refused",
            format!(
                "arbitrary commands from the content spec are refused through {field:?}; only repository-admin configured profiles run"
            ),
        ));
    }
    let reference = common::clean_required("ref", &input.reference)?;
    validate_ref(&reference)?;
    let profile_name = common::clean_required("profile", &input.profile)?;
    validate_profile_name(&profile_name)?;
    let repository =
        store::repository::get_repository_tx(&mut *tx, ctx.tenant, input.repository_id)
            .await
            .map_err(|error| {
                tracing::error!(%error, "content.build_verify: read repository");
                ActionError::internal()
            })?
            .ok_or_else(|| ActionError::resource_not_found("such repository"))?;
    let profile = load_profile_tx(&mut *tx, ctx.tenant, &repository, &profile_name).await?;
    let caps = profile.caps.clone();
    let sandbox = sandbox_spec(&caps);
    let slug = RepoRef::parse(&repository.url).map(|repo| repo.slug());
    let limits = Limits {
        cpu_millis: caps.cpu_millis,
        memory_bytes: caps.memory_bytes,
        wall_secs: caps.wall_secs,
        max_output_bytes: caps.max_output_bytes.saturating_add(MAX_REPORT_BYTES),
    };
    let outputs = vec![
        Output {
            name: REPORT_NAME.to_owned(),
            content_type: "application/json".to_owned(),
            max_bytes: MAX_REPORT_BYTES,
        },
        Output {
            name: BUILD_OUTPUTS_ARCHIVE.to_owned(),
            content_type: "application/zip".to_owned(),
            max_bytes: caps.max_output_bytes,
        },
    ];
    let params = json!({
        "schema": "content.build_verify_request/1",
        "repository": {
            "id": repository.id.to_string(),
            "url": repository.url.clone(),
            "slug": slug,
            "default_branch": repository.default_branch.clone(),
        },
        "ref": reference.clone(),
        "profile": {
            "name": profile.name.clone(),
            "kind": profile.kind.clone(),
            "commands": profile.commands.clone(),
            "allowed_outputs": profile.allowed_outputs.clone(),
            "caps": caps,
        },
        "sandbox": sandbox.clone(),
        "compile_verdict": profile.compile_verdict.clone(),
        "preflight_workflow": profile.preflight_workflow.clone(),
        "local_compiling_cargo": false,
        "allow_network": false,
        "arbitrary_commands": false,
    });
    let payload = serde_json::to_value(JobEnvelope {
        params: Some(params),
        inputs: Vec::new(),
        outputs,
        limits: Some(limits),
        correlation_id: None,
    })
    .map_err(|error| {
        tracing::error!(%error, "content.build_verify: the job payload does not serialise");
        ActionError::internal()
    })?;
    let encoded = serde_json::to_vec(&payload).map_err(|error| {
        tracing::error!(%error, "content.build_verify: the job payload does not serialise");
        ActionError::internal()
    })?;
    let dedupe = crate::spec::sha256_hex(&encoded);
    let enqueued = store::jobs::enqueue_tx(
        &mut *tx,
        ctx.tenant,
        KIND,
        &dedupe,
        payload,
        None,
        MAX_ATTEMPTS,
    )
    .await
    .map_err(|error| {
        tracing::error!(%error, "content.build_verify: enqueue");
        ActionError::internal()
    })?;
    let job_id = match enqueued {
        Some(job_id) => job_id,
        None => store::jobs::by_dedupe(&mut *tx, ctx.tenant, KIND, &dedupe)
            .await
            .map_err(|error| {
                tracing::error!(%error, "content.build_verify: read the live job");
                ActionError::internal()
            })?
            .into_iter()
            .next()
            .map(|job| job.id)
            .ok_or_else(ActionError::internal)?,
    };
    Ok(BuildVerifyJobOut {
        job_id,
        kind: KIND.to_owned(),
        repository_id: repository.id.to_string(),
        reference,
        profile: profile.name.clone(),
        runner_kind: profile.kind.clone(),
        sandbox,
        compile_verdict: profile.compile_verdict.clone(),
        preflight_workflow: profile.preflight_workflow.clone(),
        local_compiling_cargo: false,
        commands: profile.commands,
        caps,
    })
}

// ── completion, report and changed build outputs ─────────────────────────────────────────

/// One completed command in the runner report.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct BuildCommandRun {
    /// Command name (must match a configured profile command).
    pub name: String,
    /// The argv that ran.
    pub argv: Vec<String>,
    /// The exit code.
    pub exit_code: i32,
    /// Duration in milliseconds.
    pub ms: u64,
    /// The tail of the command output.
    #[serde(default)]
    pub tail: String,
}

/// One changed build output reported by the runner.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct BuildChangedFileIn {
    /// Repository-relative path under an allowed output root.
    pub path: String,
    /// The declared sha256, when known.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sha256: Option<String>,
    /// UTF-8 output content.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub content: Option<String>,
    /// Standard-base64 output content for binary files.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub content_base64: Option<String>,
    /// An existing tenant document holding the output bytes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub document_id: Option<Uuid>,
    /// The media type, when known.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub media_type: Option<String>,
}

/// One artefact reference in a runner report.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct BuildArtifactRef {
    /// The artefact name.
    pub name: String,
    /// Lowercase hex sha256.
    pub sha256: String,
    /// Byte length.
    pub bytes: i64,
    /// The media type, when known.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub content_type: Option<String>,
}

/// The completed runner report `complete_build_verify_tx` turns into the bounded build report.
#[derive(Clone, Debug, Default, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct BuildVerifyRun {
    /// The commands that ran.
    #[serde(default)]
    pub commands: Vec<BuildCommandRun>,
    /// The changed build outputs.
    #[serde(default)]
    pub changed_files: Vec<BuildChangedFileIn>,
    /// The runner's artefact references.
    #[serde(default)]
    pub artifacts: Vec<BuildArtifactRef>,
}

/// One stored changed build output in the report.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct BuildChangedFileOut {
    /// Repository-relative path.
    pub path: String,
    /// Lowercase hex sha256.
    pub sha256: String,
    /// Byte length.
    pub bytes: i64,
    /// The tenant document holding the bytes.
    pub document_id: String,
}

/// One recorded artefact reference in the final report.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct BuildArtifactOut {
    /// The artefact name.
    pub name: String,
    /// Lowercase hex sha256.
    pub sha256: String,
    /// Byte length.
    pub bytes: i64,
    /// The media type, when known.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub content_type: Option<String>,
}

/// The bounded build/verify report returned by `complete_build_verify_tx`.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct BuildReportOut {
    /// The stored `content.build_report/1` document id.
    pub document_id: String,
    /// The document version.
    pub version: i64,
    /// The report schema marker.
    pub schema: String,
    /// `build_verified` or `failed`.
    pub status: String,
    /// Whether every command exited zero.
    pub build_verified: bool,
    /// Whether a delivery may proceed on this build.
    pub delivery_eligible: bool,
    /// The target repository id.
    pub repository_id: String,
    /// The ref the sandbox fetched.
    #[serde(rename = "ref")]
    pub reference: String,
    /// The profile name.
    pub profile: String,
    /// The profile runner kind.
    pub profile_kind: String,
    /// The commands with argv, exit_code, ms and tail.
    pub commands: Vec<BuildCommandRun>,
    /// The changed build outputs with path, sha256 and document_id.
    pub changed_files: Vec<BuildChangedFileOut>,
    /// The artefact references (including `report.json`).
    pub artifacts: Vec<BuildArtifactOut>,
    /// The sandbox policy.
    pub sandbox: Value,
    /// The compile verdict.
    pub compile_verdict: String,
    /// The preflight workflow for Rust profiles.
    pub preflight_workflow: Option<String>,
    /// Always false: local compiling Cargo never runs.
    pub local_compiling_cargo: bool,
    /// The sha256 of the `report.json` body.
    pub report_json_sha256: String,
    /// Whether this call created the report document.
    pub created: bool,
}

/// One validated changed output waiting to be written as a document after every output checks.
type PendingOutput = (String, Vec<u8>, String, Uuid, Option<String>);

fn truncate_tail(tail: &str) -> String {
    const MAX_TAIL_CHARS: usize = 4000;
    let count = tail.chars().count();
    if count <= MAX_TAIL_CHARS {
        return tail.to_owned();
    }
    tail.chars().skip(count - MAX_TAIL_CHARS).collect()
}

fn validate_output_path(
    path: &str,
    profile: &BuildProfile,
    field: &str,
) -> Result<(), ActionError> {
    if path.is_empty()
        || path.starts_with('/')
        || path.contains('\\')
        || path.chars().any(char::is_control)
        || path
            .split('/')
            .any(|segment| segment.is_empty() || segment == "." || segment == "..")
    {
        return Err(invalid(
            field,
            "invalid_path",
            "a build output path must be relative without empty, parent or backslash segments",
        ));
    }
    let lower = path.to_ascii_lowercase();
    if lower.split('/').any(|segment| {
        matches!(
            segment,
            ".github"
                | ".gitlab"
                | "scripts"
                | "k8s"
                | "kubernetes"
                | "deploy"
                | "hosting"
                | "cluster"
                | "infra"
                | "dockerfile"
                | "makefile"
                | "compose.yaml"
                | "docker-compose.yml"
        )
    }) || path.split('/').any(|segment| segment.starts_with('.'))
    {
        return Err(common::unprocessable(
            field,
            "protected_path",
            format!(
                "build output path {path:?} targets a protected or hidden configuration path; build outputs never edit workflows, scripts, hosting or cluster configuration"
            ),
        ));
    }
    if !profile
        .allowed_outputs
        .iter()
        .any(|root| path.starts_with(root.as_str()))
    {
        return Err(common::unprocessable(
            field,
            "output_path_not_allowed",
            format!(
                "build output path {path:?} must be under one of the configured output roots ({})",
                profile.allowed_outputs.join(", ")
            ),
        ));
    }
    Ok(())
}

/// Complete a sandboxed build/verify run: validate the reported commands and outputs against the
/// repository-admin profile, store changed outputs as documents, write the bounded report and
/// return it. A non-zero verify exit records `status: "failed"` / `build_verified: false`.
#[allow(clippy::too_many_arguments)]
pub async fn complete_build_verify_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    actor: Option<Uuid>,
    repository_id: Uuid,
    ref_name: &str,
    profile_name: &str,
    run: &BuildVerifyRun,
) -> Result<BuildReportOut, ActionError> {
    validate_ref(ref_name)?;
    validate_profile_name(profile_name)?;
    let repository = store::repository::get_repository_tx(&mut *conn, tenant, repository_id)
        .await
        .map_err(|error| {
            tracing::error!(%error, "content.build_verify: read repository");
            ActionError::internal()
        })?
        .ok_or_else(|| ActionError::resource_not_found("such repository"))?;
    let profile = load_profile_tx(&mut *conn, tenant, &repository, profile_name).await?;

    // The reported commands must be exactly configured profile commands: a content spec or a
    // runner cannot invent an argv that the repository admin never configured.
    let mut commands: Vec<BuildCommandRun> = Vec::with_capacity(run.commands.len());
    let mut saw_verify = false;
    for (index, command) in run.commands.iter().enumerate() {
        let field = format!("commands[{index}]");
        let name = command.name.trim();
        let configured = profile
            .commands
            .iter()
            .find(|spec| spec.name == name)
            .ok_or_else(|| {
                common::unprocessable(
                    field.as_str(),
                    "unexpected_command",
                    format!("the reported command {name:?} is not a configured profile command"),
                )
            })?;
        if configured.argv.as_slice() != command.argv.as_slice() {
            return Err(common::unprocessable(
                field.as_str(),
                "unexpected_command",
                format!(
                    "the reported argv for {name:?} does not match the configured profile command"
                ),
            ));
        }
        if command.argv.is_empty()
            || command
                .argv
                .iter()
                .any(|argument| argument.is_empty() || argument.contains('\0'))
        {
            return Err(invalid(
                field.as_str(),
                "invalid_argv",
                "a reported command argv must be non-empty entries",
            ));
        }
        if name == "verify" {
            saw_verify = true;
        }
        commands.push(BuildCommandRun {
            name: name.to_owned(),
            argv: command.argv.clone(),
            exit_code: command.exit_code,
            ms: command.ms,
            tail: truncate_tail(&command.tail),
        });
    }
    if !saw_verify {
        return Err(invalid(
            "commands",
            "missing_verify",
            "the build run reports no verify command",
        ));
    }
    let failed = commands.iter().any(|command| command.exit_code != 0);
    let status = if failed { "failed" } else { "build_verified" };
    let build_verified = !failed;
    let delivery_eligible = build_verified;

    // Changed build outputs: path validation, content resolution, hash check and the output cap
    // first; documents are written only after every output validates.
    let mut pending: Vec<PendingOutput> = Vec::new();
    let mut seen_paths: BTreeSet<String> = BTreeSet::new();
    let mut total_bytes: i64 = 0;
    for (index, file) in run.changed_files.iter().enumerate() {
        let field = format!("changed_files[{index}]");
        let path = file.path.trim().to_owned();
        validate_output_path(&path, &profile, &field)?;
        if !seen_paths.insert(path.clone()) {
            return Err(invalid(
                &field,
                "duplicate",
                format!("path {path:?} appears twice"),
            ));
        }
        let bytes: Vec<u8> = match (&file.content, &file.content_base64, file.document_id) {
            (Some(text), None, _) => text.as_bytes().to_vec(),
            (None, Some(encoded), _) => base64::engine::general_purpose::STANDARD
                .decode(encoded.as_bytes())
                .map_err(|error| {
                    invalid(
                        &field,
                        "invalid_base64",
                        format!("content_base64 is not standard base64: {error}"),
                    )
                })?,
            (Some(_), Some(_), _) => {
                return Err(invalid(
                    &field,
                    "invalid_value",
                    "provide exactly one of content or content_base64",
                ));
            }
            (None, None, Some(document_id)) => {
                let (_, loaded) =
                    common::document_bytes_tx(&mut *conn, tenant, document_id, KIND).await?;
                loaded
            }
            (None, None, None) => {
                return Err(invalid(
                    &field,
                    "required",
                    "a changed output needs content, content_base64 or document_id",
                ));
            }
        };
        let actual_sha = crate::spec::sha256_hex(&bytes);
        if let Some(expected) = &file.sha256
            && expected.trim() != actual_sha
        {
            return Err(invalid(
                &field,
                "output_hash_mismatch",
                format!(
                    "declared sha256 {expected:?} does not match the output bytes ({actual_sha})"
                ),
            ));
        }
        total_bytes = total_bytes.saturating_add(bytes.len() as i64);
        if total_bytes > profile.caps.max_output_bytes {
            return Err(common::unprocessable(
                field.as_str(),
                "output_cap_exceeded",
                format!(
                    "changed build outputs total {total_bytes} bytes, over the {}-byte output cap",
                    profile.caps.max_output_bytes
                ),
            ));
        }
        let document_id = file.document_id.unwrap_or_else(|| {
            Uuid::new_v5(
                &Uuid::NAMESPACE_URL,
                format!(
                    "conveyor:content.build_verify.output:{}:{}:{}:{}:{}:{}",
                    tenant, repository_id, ref_name, profile_name, path, actual_sha
                )
                .as_bytes(),
            )
        });
        pending.push((
            path,
            bytes,
            actual_sha,
            document_id,
            file.media_type.clone(),
        ));
    }

    let mut changed_files: Vec<BuildChangedFileOut> = Vec::with_capacity(pending.len());
    for (path, bytes, sha, document_id, media_type) in pending {
        let document_id = if let Some(existing) =
            store::document::get_document_tx(&mut *conn, tenant, document_id)
                .await
                .map_err(|error| crate::documents::document_error(error, KIND))?
        {
            if existing.status != "active" {
                return Err(common::conflict(
                    "build_output_conflict",
                    format!(
                        "build output document {document_id} exists with status {}",
                        existing.status
                    ),
                ));
            }
            if existing.content_hash.as_deref() != Some(sha.as_str()) {
                return Err(common::conflict(
                    "build_output_conflict",
                    format!("build output document {document_id} carries a different sha256"),
                ));
            }
            existing.id
        } else {
            let text = std::str::from_utf8(&bytes).ok().map(str::to_owned);
            let (body, encoding) = match &text {
                Some(text) => (text.clone(), "utf8"),
                None => (
                    base64::engine::general_purpose::STANDARD.encode(&bytes),
                    "base64",
                ),
            };
            let mut meta = serde_json::Map::new();
            meta.insert(
                "content_type".to_owned(),
                json!(
                    media_type
                        .clone()
                        .unwrap_or_else(|| "application/octet-stream".to_owned())
                ),
            );
            meta.insert("size_bytes".to_owned(), json!(bytes.len() as i64));
            meta.insert("sha256".to_owned(), json!(sha));
            meta.insert("encoding".to_owned(), json!(encoding));
            meta.insert("schema".to_owned(), json!(OUTPUT_SCHEMA));
            meta.insert(
                "build_output".to_owned(),
                json!({
                    "repository_id": repository.id.to_string(),
                    "ref": ref_name,
                    "profile": profile.name,
                    "path": path,
                    "sha256": sha,
                    "bytes": bytes.len(),
                }),
            );
            let document = NewDocument {
                id: document_id,
                project_id: None,
                card_id: None,
                parent_document_id: None,
                kind: "document".to_owned(),
                title: format!("Build output {path}"),
                status: "active".to_owned(),
                object_key: None,
                content_hash: Some(sha.clone()),
                body: Some(body),
                external_ref: None,
                meta: Value::Object(meta),
                publishable: false,
                category: Some("content_build_output".to_owned()),
                unit: None,
                created_by: actor,
                updated_by: actor,
            };
            let record = store::document::create_document_tx(&mut *conn, tenant, &document)
                .await
                .map_err(|error| crate::documents::document_error(error, KIND))?;
            common::write_revision_tx(&mut *conn, tenant, &record, "created", actor).await?;
            record.id
        };
        changed_files.push(BuildChangedFileOut {
            path: path.clone(),
            sha256: sha.clone(),
            bytes: bytes.len() as i64,
            document_id: document_id.to_string(),
        });
    }
    changed_files.sort_by(|left, right| left.path.cmp(&right.path));

    let mut provided_artifacts: Vec<BuildArtifactOut> = Vec::new();
    let mut artifact_names = BTreeSet::new();
    for (index, artifact) in run.artifacts.iter().enumerate() {
        let field = format!("artifacts[{index}]");
        let name = artifact.name.trim();
        if name.is_empty() || !conveyor_domain::runner::artefact_name_is_well_formed(name) {
            return Err(invalid(
                &field,
                "invalid_name",
                format!("artifact name {name:?} is not well formed"),
            ));
        }
        if name == REPORT_NAME {
            return Err(common::unprocessable(
                field.as_str(),
                "reserved_artifact",
                "report.json is produced by content.build_verify and cannot be supplied as a runner artifact",
            ));
        }
        if !artifact_names.insert(name.to_owned()) {
            return Err(invalid(
                &field,
                "duplicate",
                format!("artifact {name:?} appears twice"),
            ));
        }
        if !common::is_sha256(artifact.sha256.trim()) {
            return Err(invalid(
                &field,
                "invalid_sha256",
                "artifact sha256 must be a lowercase 64-hex sha256",
            ));
        }
        if artifact.bytes < 0 {
            return Err(invalid(
                &field,
                "invalid_bytes",
                "artifact bytes must be non-negative",
            ));
        }
        provided_artifacts.push(BuildArtifactOut {
            name: name.to_owned(),
            sha256: artifact.sha256.trim().to_owned(),
            bytes: artifact.bytes,
            content_type: artifact.content_type.clone(),
        });
    }
    provided_artifacts.sort_by(|left, right| left.name.cmp(&right.name));

    let sandbox = sandbox_spec(&profile.caps);
    let base_report = json!({
        "schema": REPORT_SCHEMA,
        "status": status,
        "build_verified": build_verified,
        "delivery_eligible": delivery_eligible,
        "repository_id": repository.id.to_string(),
        "ref": ref_name,
        "profile": {
            "name": profile.name,
            "kind": profile.kind,
            "allowed_outputs": profile.allowed_outputs,
            "caps": profile.caps,
            "compile_verdict": profile.compile_verdict,
            "preflight_workflow": profile.preflight_workflow,
            "local_compiling_cargo": profile.local_compiling_cargo,
        },
        "sandbox": sandbox.clone(),
        "commands": commands.clone(),
        "changed_files": changed_files.clone(),
        "artifacts": provided_artifacts.clone(),
    });
    let report_bytes = serde_json::to_vec(&base_report).map_err(|error| {
        tracing::error!(%error, "content.build_verify: serialise the report");
        ActionError::internal()
    })?;
    if report_bytes.len() as i64 > MAX_REPORT_BYTES {
        return Err(common::unprocessable(
            "report",
            "output_cap_exceeded",
            format!(
                "the build report is {} bytes, over the {MAX_REPORT_BYTES}-byte cap",
                report_bytes.len()
            ),
        ));
    }
    let report_sha = crate::spec::sha256_hex(&report_bytes);
    let mut final_artifacts = provided_artifacts;
    final_artifacts.push(BuildArtifactOut {
        name: REPORT_NAME.to_owned(),
        sha256: report_sha.clone(),
        bytes: report_bytes.len() as i64,
        content_type: Some("application/json".to_owned()),
    });
    final_artifacts.sort_by(|left, right| left.name.cmp(&right.name));

    let report_doc_id = Uuid::new_v5(
        &Uuid::NAMESPACE_URL,
        format!(
            "conveyor:content.build_verify.report:{}:{}:{}:{}:{}",
            tenant, repository.id, ref_name, profile.name, report_sha
        )
        .as_bytes(),
    );
    let (created, version) = if let Some(existing) =
        store::document::get_document_tx(&mut *conn, tenant, report_doc_id)
            .await
            .map_err(|error| crate::documents::document_error(error, KIND))?
    {
        if existing.status != "active" {
            return Err(common::conflict(
                "build_report_conflict",
                format!(
                    "build report document {report_doc_id} exists with status {}",
                    existing.status
                ),
            ));
        }
        (false, common::version_i64(existing.version))
    } else {
        let body = String::from_utf8(report_bytes.clone()).map_err(|_| ActionError::internal())?;
        let mut meta = serde_json::Map::new();
        meta.insert("content_type".to_owned(), json!("application/json"));
        meta.insert("size_bytes".to_owned(), json!(report_bytes.len() as i64));
        meta.insert("sha256".to_owned(), json!(report_sha));
        meta.insert("schema".to_owned(), json!(REPORT_SCHEMA));
        meta.insert("status".to_owned(), json!(status));
        meta.insert("build_verified".to_owned(), json!(build_verified));
        meta.insert("repository_id".to_owned(), json!(repository.id.to_string()));
        meta.insert("ref".to_owned(), json!(ref_name));
        meta.insert("profile".to_owned(), json!(profile.name));
        meta.insert(REPORT_KEY.to_owned(), base_report);
        meta.insert(
            "artifacts".to_owned(),
            serde_json::to_value(&final_artifacts).map_err(|_| ActionError::internal())?,
        );
        let document = NewDocument {
            id: report_doc_id,
            project_id: None,
            card_id: None,
            parent_document_id: None,
            kind: "report".to_owned(),
            title: format!("Build verify report {}", profile.name),
            status: "active".to_owned(),
            object_key: None,
            content_hash: Some(report_sha.clone()),
            body: Some(body),
            external_ref: None,
            meta: Value::Object(meta),
            publishable: false,
            category: Some("content_build_report".to_owned()),
            unit: None,
            created_by: actor,
            updated_by: actor,
        };
        let record = store::document::create_document_tx(&mut *conn, tenant, &document)
            .await
            .map_err(|error| crate::documents::document_error(error, KIND))?;
        common::write_revision_tx(&mut *conn, tenant, &record, "created", actor).await?;
        (true, common::version_i64(record.version))
    };

    Ok(BuildReportOut {
        document_id: report_doc_id.to_string(),
        version,
        schema: REPORT_SCHEMA.to_owned(),
        status: status.to_owned(),
        build_verified,
        delivery_eligible,
        repository_id: repository.id.to_string(),
        reference: ref_name.to_owned(),
        profile: profile.name,
        profile_kind: profile.kind,
        commands,
        changed_files,
        artifacts: final_artifacts,
        sandbox,
        compile_verdict: profile.compile_verdict,
        preflight_workflow: profile.preflight_workflow,
        local_compiling_cargo: profile.local_compiling_cargo,
        report_json_sha256: report_sha,
        created,
    })
}

/// The delivery gate over a build/verify report: a non-zero verify exit (`status: failed`,
/// `build_verified: false`) refuses delivery with `build_verify_failed`.
pub fn delivery_build_gate(report: &BuildReportOut) -> Result<(), ActionError> {
    if !report.build_verified || report.status != "build_verified" || !report.delivery_eligible {
        return Err(ActionError::new(
            422,
            "build_verify_failed",
            format!(
                "delivery refuses: content.build_verify status {:?} (build_verified: {}); a non-zero verify exit fails delivery and is recorded as a failed build_verified status",
                report.status, report.build_verified
            ),
        ));
    }
    Ok(())
}

/// Read the stored changed build outputs as `content.page_commit` file changes (the delivery
/// lane hand-off). Refuses a report that is not `build_verified`.
pub async fn build_output_files_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    report: &BuildReportOut,
) -> Result<Vec<ContentFileIn>, ActionError> {
    if !report.build_verified || report.status != "build_verified" {
        return Err(ActionError::new(
            422,
            "build_verify_failed",
            "delivery refuses: the build/verify report is not build_verified",
        ));
    }
    let mut files = Vec::with_capacity(report.changed_files.len());
    for file in &report.changed_files {
        let id = Uuid::parse_str(&file.document_id).map_err(|_| ActionError::internal())?;
        let (record, bytes) = common::document_bytes_tx(&mut *conn, tenant, id, KIND).await?;
        let original = if record.meta.get("encoding").and_then(Value::as_str) == Some("base64") {
            base64::engine::general_purpose::STANDARD
                .decode(bytes)
                .map_err(|_| ActionError::internal())?
        } else {
            bytes
        };
        files.push(ContentFileIn {
            repo_path: file.path.clone(),
            content: None,
            content_base64: Some(base64::engine::general_purpose::STANDARD.encode(&original)),
            media_type: Some("application/octet-stream".to_owned()),
        });
    }
    Ok(files)
}
