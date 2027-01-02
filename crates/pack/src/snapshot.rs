#![forbid(unsafe_code)]
//! `conveyor snapshot` — write the public design-site snapshot for one tenant.
//!
//! The design site (`nonagentic.ai/design`) must render the real platform, not a fixture. This
//! module turns one tenant's rows into a small set of deterministic JSON files plus one
//! `snapshot.js` wrapper the studio can load synchronously:
//!
//! ```text
//! docs/design/data/manifest.json      schema, git sha, migration version, per-file sha256
//! docs/design/data/programme.json     the buildout programme, its projects and issue links
//! docs/design/data/organisation.json  industry → department → job → release → binding
//! docs/design/data/config.json        catalogue, capabilities, agents, procedures, prompts
//! docs/design/data/work.json          boards, lists, cards, runs, approvals, comments, people,
//!                                     and each project's observed activity window
//! docs/design/data/msp.json           benefits, realization, stakeholders, tranches, baselines,
//!                                     cadence, WBS, registers and typed dependencies
//! docs/design/data/artefacts.json     governed assets and document metadata
//! docs/design/data/measure.json       inference aggregates (tokens, cache classes) and the
//!                                     per-project/per-card spend the delivery view reads
//! docs/design/data/delivery.json      each delivery unit's charter, steps, gates and closure,
//!                                     and the programme-health section (#782 P1)
//! docs/design/data/proofs.json        the recorded proof certificates, their grade and link
//!                                     (#2423; digests only, never the Lean source body)
//! docs/design/data/compliance.json    obligations, controls, their mapping, assessments, control
//!                                     tests, findings, CAPA actions and exceptions (#2983)
//! docs/design/data/secrets.json       secret METADATA only — never a value
//! docs/design/data/evidence.json      the evidence/plan documents and their hashes
//! docs/design/data/feedback.json      the external feedback issues
//! docs/design/data/rework.json        the rework register, only with `--conformance`
//! docs/design/data/register.json      the declared-vs-evidenced output register (#756 P2)
//! docs/design/data/register.js        window.CONVEYOR_REGISTER = {…}
//! docs/design/data/snapshot.js        window.CONVEYOR_SNAPSHOT = {…}
//! ```
//!
//! **Determinism.** The same database and the same `--generated-at` produce byte-identical
//! files. Every array is ordered by the store query; every object is built in a fixed order.
//!
//! **Redaction.** The store queries select explicit columns (see `conveyor_store::snapshot`):
//! no secret value, no encryption key id, no email, no OIDC subject, no session or licence
//! token. A redaction test generates a snapshot over a tenant seeded with a known secret and a
//! token-shaped string and asserts neither reaches a file.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::process::Command;

use conveyor_store as store;
use serde::Serialize;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

/// The snapshot format this binary writes.
pub const SCHEMA: &str = "design-snapshot/v1";

/// Connections the snapshot child's own pool opens (#3009): one read-only snapshot pass at a
/// time, bounded away from the shared ten-connection default.
pub const POOL_CONNECTIONS: u32 = 2;

/// The only schema `--conformance` accepts.
pub const REWORK_SCHEMA: &str = "conveyor-rework/v1";

/// The public feedback surface. Overridable per run; the repo may become public, in which case
/// this points at its own Discussions.
pub const DEFAULT_FEEDBACK_URL: &str = "https://github.com/nonagenticai/conveyor/discussions";

/// One `conveyor snapshot` invocation.
#[derive(Debug, Clone)]
pub struct SnapshotArgs {
    /// The tenant slug to snapshot.
    pub tenant: String,
    /// The output directory (`docs/design/data` by default).
    pub out: PathBuf,
    /// When set, also render every published platform output into this directory
    /// (`docs/design/docs`). Absent means the data snapshot only.
    pub outputs_dir: Option<PathBuf>,
    /// A fixed RFC 3339 timestamp, for a byte-identical re-run. Defaults to now.
    pub generated_at: Option<String>,
    /// The optional issue registry input (`issues.json`). Without the file the snapshot carries the
    /// tenant's stored copy of its repository's issue list, when there is one.
    pub issues: PathBuf,
    /// The rework register (`schema: "conveyor-rework/v1"`). Absent, or another snapshot's, means
    /// the pack publishes no `rework` section and writes no `rework.json`.
    pub conformance: Option<PathBuf>,
    /// Linked from every studio page.
    pub feedback_url: String,
    /// The read-only database URL. Absent means `DATABASE_URL`; the admin command does not
    /// need the serving auth configuration.
    pub database_url: Option<String>,
    /// The commit the published pack describes. Absent means `git rev-parse HEAD` in the
    /// working directory; a pod has no checkout, so a publish passes it explicitly.
    pub git_sha: Option<String>,
    /// Rehash an already-written pack directory and rewrite its `manifest.json`; nothing else
    /// is regenerated and no database is read.
    pub manifest_only: bool,
    /// When the image that produced the pack was built (RFC 3339). Absent means `unknown`; the
    /// live page marks its data stale against this stamp (#867 / #782 P3.2).
    pub build_time: Option<String>,
}

/// One written file.
#[derive(Debug, Clone, Serialize)]
pub struct SnapshotFile {
    /// File name inside the output directory.
    pub path: String,
    /// SHA-256 of the written bytes.
    pub sha256: String,
    /// Byte length.
    pub bytes: usize,
    /// Top-level array records (the row count of the file).
    pub records: usize,
}

/// What the command wrote.
#[derive(Debug, Clone)]
pub struct SnapshotReport {
    /// The tenant slug.
    pub tenant: String,
    /// The output directory.
    pub out: PathBuf,
    /// Every file, sorted by name.
    pub files: Vec<SnapshotFile>,
    /// The SHA-256 of the bytes the file hashes were computed over.
    pub generated_at: String,
    /// The `manifest.json` sha256, for the caller's log line.
    pub manifest_sha256: String,
    /// Platform output pages written beside the data, when `outputs_dir` was set.
    pub outputs: usize,
    /// What the projection left out, in numbers. Empty for a run that only rehashes files.
    pub left_out: store::public_report::PublicReport,
}

/// Why a snapshot could not be written.
#[derive(Debug, thiserror::Error)]
pub enum SnapshotError {
    /// No database URL was supplied and `DATABASE_URL` is unset.
    #[error("no database URL: pass --database-url or set DATABASE_URL")]
    MissingDatabaseUrl,
    /// The database refused a read.
    #[error("database: {0}")]
    Database(#[from] sqlx::Error),
    /// The slug names no tenant. Naming it is the point: a typo must not snapshot every tenant.
    #[error("no tenant with slug {0:?}")]
    UnknownTenant(String),
    /// The output directory or a file could not be written.
    #[error("io: {0}")]
    Io(#[from] std::io::Error),
    /// A value could not be serialised.
    #[error("json: {0}")]
    Json(#[from] serde_json::Error),
    /// A public row that the withdrawal check could not name. A view that left it out of the check
    /// would go on showing it, so there is no view.
    #[error("a public row of {0:?} has no readable id or publication instant")]
    UnreadableRow(String),
    /// A published output page or index could not be written.
    #[error(transparent)]
    PublishOutputs(#[from] crate::outputs::PublishOutputsError),
    /// The rework register `--conformance` names is unreadable or is not `conveyor-rework/v1`.
    #[error("rework register {path}: {detail}")]
    Rework {
        /// The path the flag named.
        path: String,
        /// Why it was refused.
        detail: String,
    },
    /// `--manifest-only` names a directory with no readable, snapshot-shaped `manifest.json`.
    #[error("manifest-only {path}: {detail}")]
    ManifestOnly {
        /// The `manifest.json` path that was read.
        path: String,
        /// Why it was refused.
        detail: String,
    },
    /// The issue registry carries no `provenance.tenant`/`provenance.source` block.
    #[error("issue registry {path}: no provenance; a registry must declare its tenant and source")]
    IssuesProvenanceMissing {
        /// The path the snapshot read.
        path: String,
    },
    /// The tenant's repository, whose stored issue list the snapshot carries, could not be told.
    #[error("issue registry: {0}; link one repository as primary, or pass --issues")]
    IssuesRepository(#[source] store::repository::RepositoryStoreError),
    /// The issue registry was fetched for another tenant than the snapshot's.
    #[error(
        "issue registry declares tenant {declared:?}, but this snapshot is for tenant {requested:?}"
    )]
    IssuesTenantMismatch {
        /// The tenant the registry names.
        declared: String,
        /// The tenant the snapshot was asked for.
        requested: String,
    },
}

/// Read one tenant and write every snapshot file.
pub async fn run(args: SnapshotArgs) -> Result<SnapshotReport, SnapshotError> {
    if args.manifest_only {
        return manifest_only(&args);
    }
    let database_url = args
        .database_url
        .clone()
        .or_else(|| std::env::var("DATABASE_URL").ok())
        .filter(|url| !url.trim().is_empty())
        .ok_or(SnapshotError::MissingDatabaseUrl)?;
    // The runtime URL reads through the same role the design site's data will eventually
    // describe; the transaction is READ ONLY, so no statement can write. Bounded so a snapshot
    // child started by the record worker never holds the shared default pool open (#3009).
    let pool = store::connect_bounded(&database_url, POOL_CONNECTIONS).await?;
    run_with_pool(&pool, args).await
}

/// The body of [`run`], against a pool the caller owns (the integration tests use this).
pub async fn run_with_pool(
    pool: &sqlx::PgPool,
    args: SnapshotArgs,
) -> Result<SnapshotReport, SnapshotError> {
    if args.manifest_only {
        return manifest_only(&args);
    }
    let tenant = store::tenants::id_by_slug(pool, &args.tenant)
        .await?
        .ok_or_else(|| SnapshotError::UnknownTenant(args.tenant.clone()))?;

    let git_sha = args.git_sha.clone().unwrap_or_else(git_sha);
    let deployed_at = args.build_time.as_deref().unwrap_or("unknown");
    let migration_version = store::MIGRATOR
        .iter()
        .last()
        .map(|migration| migration.version)
        .unwrap_or(0);
    let migration_description = store::MIGRATOR
        .iter()
        .last()
        .map(|migration| migration.description.to_string())
        .unwrap_or_default();

    let mut tx = store::begin_scoped_read_only(pool, tenant).await?;
    let mut data = store::snapshot::snapshot_tx(&mut tx, tenant).await?;
    let stored_issues = if args.issues.exists() {
        None
    } else {
        stored_issues_tx(&mut tx, tenant, &args.tenant).await?
    };
    tx.rollback().await?;

    // One clock for both producers (v1-pack-2): the live view derives the same value from the
    // same `SnapshotData`, so a download served from memory is the file this run writes.
    let generated_at = args
        .generated_at
        .clone()
        .unwrap_or_else(|| snapshot_generated_at(&data));

    // The register compares the standard's declared kinds with the rows this snapshot publishes.
    // Read them once and reuse them for the pages: one read is what keeps `register.json` and
    // `outputs.js` describing the same published set.
    let outputs_inputs = crate::outputs::read_outputs_inputs(pool, tenant).await?;
    let register = with_header(
        crate::register::build(
            &data.programme,
            &crate::register::from_records(&outputs_inputs.records),
            crate::register::read_gaps(&std::env::current_dir()?).as_ref(),
        ),
        SCHEMA,
        &generated_at,
    );

    let (issues, issues_bytes) = match stored_issues {
        Some(stored) => (issue_registry_hash(stored)?, None),
        None => read_issues(&args.issues, &args.tenant)?,
    };
    let feedback = feedback_issues(&issues);
    // The rework register is a file input like the issue registry, but the flag is explicit:
    // an unreadable register or a wrong schema is refused, never silently omitted.
    // A register of another snapshot is left out: its packages describe other rows.
    let rework = rework_of_snapshot(
        args.conformance.as_deref().map(read_rework).transpose()?,
        &git_sha,
        &generated_at,
    );

    std::fs::create_dir_all(&args.out)?;

    // The wrapper carries the same registry the per-file documents do: insert it before the
    // wrapper is built, or the data panel and feedback list read a programme without it.
    if let Some(object) = data.programme.as_object_mut() {
        object.insert("issue_registry".to_owned(), issues.clone());
        object.insert("feedback".to_owned(), Value::Array(feedback.clone()));
    }

    // Build the combined wrapper before the per-file writes consume `data`'s fields.
    let snapshot_js = snapshot_js(
        &data,
        rework.as_ref(),
        Some(&register),
        SnapshotHeader {
            tenant: &args.tenant,
            feedback_url: &args.feedback_url,
            generated_at: &generated_at,
            git_sha: &git_sha,
            deployed_at,
        },
    )?;

    let mut files = Vec::new();
    let programme = data.programme;
    write_file(
        &args.out,
        "programme.json",
        with_header(programme, SCHEMA, &generated_at),
        &mut files,
    )?;
    write_file(
        &args.out,
        "organisation.json",
        with_header(data.organisation, SCHEMA, &generated_at),
        &mut files,
    )?;
    write_file(
        &args.out,
        "config.json",
        with_header(data.config, SCHEMA, &generated_at),
        &mut files,
    )?;
    write_file(
        &args.out,
        "work.json",
        with_header(data.work, SCHEMA, &generated_at),
        &mut files,
    )?;
    write_file(
        &args.out,
        "msp.json",
        with_header(data.msp, SCHEMA, &generated_at),
        &mut files,
    )?;
    write_file(
        &args.out,
        "artefacts.json",
        with_header(data.artefacts, SCHEMA, &generated_at),
        &mut files,
    )?;
    write_file(
        &args.out,
        "architecture.json",
        with_header(data.architecture, SCHEMA, &generated_at),
        &mut files,
    )?;
    // #2983: the compliance domain's rows, published as their own section so `msp.json` and
    // `architecture.json` keep their existing shapes.
    write_file(
        &args.out,
        "compliance.json",
        with_header(data.compliance, SCHEMA, &generated_at),
        &mut files,
    )?;
    write_file(
        &args.out,
        "ops.json",
        with_header(data.ops, SCHEMA, &generated_at),
        &mut files,
    )?;
    write_file(
        &args.out,
        "measure.json",
        with_header(data.measure, SCHEMA, &generated_at),
        &mut files,
    )?;
    write_file(
        &args.out,
        "delivery.json",
        with_header(data.delivery, SCHEMA, &generated_at),
        &mut files,
    )?;
    // #2423 P1: the recorded proof certificates. A build output like every other section: the
    // store query returns the rows newest first, so two runs over one database are byte-identical.
    write_file(
        &args.out,
        "proofs.json",
        with_header(data.proofs, SCHEMA, &generated_at),
        &mut files,
    )?;
    write_file(
        &args.out,
        "secrets.json",
        with_header(data.secrets, SCHEMA, &generated_at),
        &mut files,
    )?;
    write_file(
        &args.out,
        "evidence.json",
        with_header(evidence_index()?, SCHEMA, &generated_at),
        &mut files,
    )?;
    write_file(
        &args.out,
        "feedback.json",
        with_header(json!({"issues": feedback}), SCHEMA, &generated_at),
        &mut files,
    )?;

    // The register keeps its own `conveyor-rework/v1` schema: it is a self-describing document,
    // and the pack manifest already carries the snapshot's schema and timestamp for the file.
    if let Some(rework) = rework {
        write_file(&args.out, "rework.json", rework, &mut files)?;
    }

    // The declared-vs-evidenced register: a downloadable file and the wrapper the studio loads
    // beside its others. The wrapper is built from the same value the file is, redacted once.
    let mut register = register;
    redact(&mut register);
    write_file(&args.out, "register.json", register.clone(), &mut files)?;
    let register_js = format!(
        "window.CONVEYOR_REGISTER = {};\n",
        serde_json::to_string(&register)?
    );
    write_bytes(&args.out, "register.js", register_js.as_bytes(), &mut files)?;

    // The combined wrapper the studio loads with one <script> tag. It carries the files the
    // pages render; the raw JSON files stay beside it for sharing and diffing.
    write_bytes(&args.out, "snapshot.js", snapshot_js.as_bytes(), &mut files)?;

    // Platform outputs are a separate, published-only projection. They land beside the tracked
    // documents (`docs/design/docs`), not in the data directory, and the pack mirrors both. The
    // rows are the ones the register read, so the two projections cannot disagree.
    let mut outputs = 0usize;
    if let Some(dir) = args.outputs_dir.as_deref() {
        let (index, pages) = crate::outputs::render_outputs(
            &outputs_inputs.records,
            &outputs_inputs.projects,
            &outputs_inputs.attachments,
            &outputs_inputs.names,
            &outputs_inputs.unlisted,
            &generated_at,
            crate::outputs::recorded_commit_of(Some(git_sha.as_str())),
        )?;
        let (count, written) = crate::outputs::write_rendered_with_files(dir, &index, &pages)?;
        outputs = count;
        // ⛔ Every published page is in the manifest (v1-pack-3): the path is relative to the
        // data directory, so `check-data.cjs` hashes a page exactly as it hashes `programme.json`.
        for output in written {
            files.push(SnapshotFile {
                path: relative_manifest_path(&args.out, dir, &output.name),
                sha256: sha256_hex(&output.bytes),
                bytes: output.bytes.len(),
                records: 0,
            });
        }
        tracing::info!(outputs, dir = %dir.display(), "platform outputs written");
    }

    // The issue registry is an input, but it publishes beside the data (`data/issues.json`). Its
    // hash in the manifest is the registry's provenance (v1-pack-3/5): an app publish that carries
    // another image's registry names a hash the target branch does not have, and the public gate
    // rejects it instead of silently relabelling producer B's registry as tenant A's.
    if let Some(bytes) = issues_bytes
        && args.issues.file_name() == Some(std::ffi::OsStr::new("issues.json"))
    {
        files.push(SnapshotFile {
            path: "issues.json".to_owned(),
            sha256: sha256_hex(&bytes),
            bytes: bytes.len(),
            records: issues
                .get("issues")
                .and_then(Value::as_array)
                .map_or(0, Vec::len),
        });
    }

    files.sort_by(|a, b| a.path.cmp(&b.path));

    let manifest = json!({
        "schema": SCHEMA,
        "generated_at": &generated_at,
        "tenant": &args.tenant,
        "git_sha": git_sha,
        "migration": {"version": migration_version, "description": migration_description},
        "feedback_url": args.feedback_url,
        "redaction": "no secret values, no encryption key ids, no emails, no OIDC subjects, \
                      no session or licence tokens",
        "publication_rule": publication_rule(),
        "files": &files,
    });
    let manifest_bytes = to_pretty_bytes(&manifest)?;
    std::fs::write(args.out.join("manifest.json"), &manifest_bytes)?;
    let manifest_sha256 = sha256_hex(&manifest_bytes);

    Ok(SnapshotReport {
        tenant: args.tenant,
        out: args.out,
        files,
        generated_at,
        manifest_sha256,
        outputs,
        left_out: data.report,
    })
}

/// `--manifest-only` (v1-pack-3): rehash every file already in the pack directory and rewrite
/// `manifest.json` from those bytes.
///
/// The snapshot writes its manifest before the publish's later generators (conformance,
/// standards, documents), so those files would publish unhashed. This pass runs after the last
/// generator: it keeps the old manifest's header, takes each file's `records` from the old
/// manifest when it listed that path (never inventing one), and hashes the bytes on disk now.
fn manifest_only(args: &SnapshotArgs) -> Result<SnapshotReport, SnapshotError> {
    let out = &args.out;
    let manifest_path = out.join("manifest.json");
    let path_label = manifest_path.display().to_string();

    let read =
        std::fs::read_to_string(&manifest_path).map_err(|error| SnapshotError::ManifestOnly {
            path: path_label.clone(),
            detail: if error.kind() == std::io::ErrorKind::NotFound {
                "no manifest.json; run a normal snapshot first".to_owned()
            } else {
                error.to_string()
            },
        })?;
    let old: Value = serde_json::from_str(&read).map_err(|error| SnapshotError::ManifestOnly {
        path: path_label.clone(),
        detail: format!("does not parse: {error}"),
    })?;
    if old.get("schema").and_then(Value::as_str) != Some(SCHEMA) {
        return Err(SnapshotError::ManifestOnly {
            path: path_label.clone(),
            detail: format!(
                "schema is {}, expected {SCHEMA:?}",
                old.get("schema")
                    .map_or_else(|| "absent".to_owned(), |schema| schema.to_string())
            ),
        });
    }
    let old_files =
        old.get("files")
            .and_then(Value::as_array)
            .ok_or_else(|| SnapshotError::ManifestOnly {
                path: path_label.clone(),
                detail: "carries no files array".to_owned(),
            })?;

    let mut old_records = std::collections::HashMap::new();
    for file in old_files {
        if let (Some(path), Some(records)) = (
            file.get("path").and_then(Value::as_str),
            file.get("records").and_then(Value::as_u64),
        ) {
            old_records.insert(path.to_owned(), records as usize);
        }
    }

    let mut paths = Vec::new();
    collect_files(out, out, &mut paths)?;
    paths.sort();

    let mut files = Vec::with_capacity(paths.len() + old_files.len());
    let mut walked = std::collections::HashSet::new();
    for path in paths {
        let bytes = std::fs::read(out.join(&path))?;
        walked.insert(path.clone());
        files.push(SnapshotFile {
            path: path.clone(),
            sha256: sha256_hex(&bytes),
            bytes: bytes.len(),
            records: old_records.get(&path).copied().unwrap_or(0),
        });
    }

    // The snapshot's platform pages live outside the data directory (`../docs/…`). They are
    // published pack files too, so keep an old entry whose file still exists; an entry whose
    // file is gone is dropped, because the manifest must name only files that are there.
    for file in old_files {
        let Some(path) = file.get("path").and_then(Value::as_str) else {
            continue;
        };
        if walked.contains(path) || path == "manifest.json" {
            continue;
        }
        if !out.join(path).is_file() {
            continue;
        }
        let bytes = std::fs::read(out.join(path))?;
        files.push(SnapshotFile {
            path: path.to_owned(),
            sha256: sha256_hex(&bytes),
            bytes: bytes.len(),
            records: old_records.get(path).copied().unwrap_or(0),
        });
    }
    files.sort_by(|a, b| a.path.cmp(&b.path));

    let header = |key: &str| old.get(key).cloned().unwrap_or(Value::Null);
    let mut manifest = json!({
        "schema": SCHEMA,
        "generated_at": header("generated_at"),
        "tenant": header("tenant"),
        "git_sha": header("git_sha"),
        "migration": header("migration"),
        "feedback_url": header("feedback_url"),
        "redaction": header("redaction"),
        "files": &files,
    });
    // Rehashing does not apply the rule, so a pack from before the rule stays without the entry.
    if let Some(rule) = old.get("publication_rule") {
        manifest["publication_rule"] = rule.clone();
    }
    let manifest_bytes = to_pretty_bytes(&manifest)?;
    std::fs::write(&manifest_path, &manifest_bytes)?;
    let manifest_sha256 = sha256_hex(&manifest_bytes);

    Ok(SnapshotReport {
        tenant: old
            .get("tenant")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned(),
        out: out.clone(),
        files,
        generated_at: old
            .get("generated_at")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned(),
        manifest_sha256,
        outputs: 0,
        left_out: store::public_report::PublicReport::default(),
    })
}

/// The rule that decides what the pack shows, with its version. It covers the text of cards, the
/// evidence of approvals and replaced rows (#4720). Raise the version when the rule changes.
fn publication_rule() -> Value {
    json!({"id": "card-origin", "version": 1})
}

/// Every file under `dir`, as a forward-slash path relative to `root`, excluding the root
/// `manifest.json` (the file this pass rewrites).
fn collect_files(root: &Path, dir: &Path, out: &mut Vec<String>) -> Result<(), std::io::Error> {
    for entry in std::fs::read_dir(dir)? {
        let path = entry?.path();
        if path.is_dir() {
            collect_files(root, &path, out)?;
            continue;
        }
        let relative = path
            .strip_prefix(root)
            .unwrap_or(&path)
            .to_string_lossy()
            .replace('\\', "/");
        if relative != "manifest.json" {
            out.push(relative);
        }
    }
    Ok(())
}

/// One snapshot section as the standalone JSON file the CLI writes.
///
/// The live `/design/data/programme.json` route serves this from memory, so the download and the
/// file `conveyor snapshot` writes are the same bytes: one header, one redaction pass, one
/// ordering. The section is redacted while it serialises (#4414) — the build does not clone it.
pub(crate) fn section_json(section: &Value, generated_at: &str) -> Result<String, SnapshotError> {
    // Count the exact output size first, then write into a buffer reserved for it: the buffer
    // never reallocates while the published snapshot is live.
    let mut counter = CountWriter(0);
    match section.as_object() {
        Some(map) => {
            let entries = section_entries(map, generated_at);
            serde_json::to_writer_pretty(&mut counter, &entries)?;
            let mut bytes = Vec::with_capacity(counter.0 + 1);
            serde_json::to_writer_pretty(&mut bytes, &entries)?;
            bytes.push(b'\n');
            Ok(String::from_utf8(bytes).expect("serde_json writes UTF-8"))
        }
        None => {
            serde_json::to_writer_pretty(&mut counter, &Redacted(section))?;
            let mut bytes = Vec::with_capacity(counter.0 + 1);
            serde_json::to_writer_pretty(&mut bytes, &Redacted(section))?;
            bytes.push(b'\n');
            Ok(String::from_utf8(bytes).expect("serde_json writes UTF-8"))
        }
    }
}

/// The standalone section's entries: the section's own keys plus the schema and timestamp, in
/// the order the sorted `serde_json::Map` published them.
fn section_entries<'a>(
    map: &'a serde_json::Map<String, Value>,
    generated_at: &'a str,
) -> std::collections::BTreeMap<&'a str, WrapperValue<'a>> {
    let mut entries = std::collections::BTreeMap::new();
    for (key, value) in map {
        entries.insert(key.as_str(), WrapperValue::Section(value));
    }
    entries.insert("schema", WrapperValue::Text(SCHEMA));
    entries.insert("generated_at", WrapperValue::Text(generated_at));
    entries
}

/// The clock the CLI and the live view share: the newest published document in the programme
/// snapshot, or [`crate::live::EMPTY_GENERATED_AT`] when there is none.
///
/// v1-pack-2: both producers compute this from the same `SnapshotData`, so a CLI run without
/// `--generated-at` and the live route cannot disagree about `generated_at` — and therefore about
/// the manifest timestamp or `snapshot.js.payload_sha256`.
pub(crate) fn snapshot_generated_at(data: &store::snapshot::SnapshotData) -> String {
    data.artefacts
        .get("documents")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|document| document.get("updated_at").and_then(Value::as_str))
        .filter_map(|at| chrono::DateTime::parse_from_rfc3339(at).ok())
        .max()
        .map(|at| at.to_rfc3339())
        .unwrap_or_else(|| crate::live::EMPTY_GENERATED_AT.to_owned())
}

/// The manifest path of one file in the outputs directory, relative to the data directory.
///
/// The pack's two writers lay the directories out as siblings (`data/` and `docs/`), so
/// `output-<id>.html` is `../docs/output-<id>.html` in `data/manifest.json` — the form
/// `check-data.cjs` resolves against its data directory.
fn relative_manifest_path(out: &Path, outputs_dir: &Path, name: &str) -> String {
    let mut base = out;
    let mut ups = 0usize;
    loop {
        if let Ok(rest) = outputs_dir.strip_prefix(base) {
            if rest.as_os_str().is_empty() {
                return name.to_owned();
            }
            let mut path = PathBuf::new();
            for _ in 0..ups {
                path.push("..");
            }
            path.push(rest);
            path.push(name);
            return path.to_string_lossy().replace('\\', "/");
        }
        match base.parent() {
            Some(parent) => {
                base = parent;
                ups += 1;
            }
            None => break,
        }
    }
    outputs_dir.join(name).to_string_lossy().replace('\\', "/")
}

/// Add the schema and timestamp so every file is self-describing.
pub(crate) fn with_header(mut value: Value, schema: &str, generated_at: &str) -> Value {
    if let Some(object) = value.as_object_mut() {
        object.insert("schema".to_owned(), Value::String(schema.to_owned()));
        object.insert(
            "generated_at".to_owned(),
            Value::String(generated_at.to_owned()),
        );
    }
    value
}

/// The envelope fields every served snapshot carries, so their set grows in one place.
#[derive(Debug, Clone, Copy)]
pub(crate) struct SnapshotHeader<'a> {
    /// The tenant slug the snapshot is published for.
    pub tenant: &'a str,
    /// Linked from every studio page.
    pub feedback_url: &'a str,
    /// The newest published document's `updated_at`.
    pub generated_at: &'a str,
    /// The commit the serving image was built from.
    pub git_sha: &'a str,
    /// When the serving image was built (RFC 3339), or `unknown`.
    pub deployed_at: &'a str,
}

/// A JSON value that redacts its strings as it serialises (#4414).
///
/// The wrapper used to deep-copy every section through `json!`, redact the copy and then hold
/// three full serialisations at once. This adapter walks the borrowed value instead: the hash
/// pass streams through SHA-256 without buffering, and the published pass writes the one
/// wrapper string — the build holds no second copy of its data.
struct Redacted<'a>(&'a Value);

impl Serialize for Redacted<'_> {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self.0 {
            Value::Null => serializer.serialize_unit(),
            Value::Bool(value) => serializer.serialize_bool(*value),
            Value::Number(value) => value.serialize(serializer),
            Value::String(text) => serializer.serialize_str(&redact_string(text)),
            Value::Array(items) => {
                use serde::ser::SerializeSeq;
                let mut seq = serializer.serialize_seq(Some(items.len()))?;
                for item in items {
                    seq.serialize_element(&Redacted(item))?;
                }
                seq.end()
            }
            Value::Object(map) => {
                use serde::ser::SerializeMap;
                let mut entries = serializer.serialize_map(Some(map.len()))?;
                for (key, value) in map {
                    entries.serialize_entry(key, &Redacted(value))?;
                }
                entries.end()
            }
        }
    }
}

/// One entry of the snapshot wrapper: a redacted section or a plain header string.
enum WrapperValue<'a> {
    Section(&'a Value),
    Text(&'a str),
}

impl Serialize for WrapperValue<'_> {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            WrapperValue::Section(value) => Redacted(value).serialize(serializer),
            WrapperValue::Text(text) => serializer.serialize_str(text),
        }
    }
}

/// The wrapper's entries in the order the sorted `serde_json::Map` published them.
fn wrapper_entries<'a>(
    data: &'a store::snapshot::SnapshotData,
    rework: Option<&'a Value>,
    register: Option<&'a Value>,
    header: SnapshotHeader<'a>,
    payload_sha256: Option<&'a str>,
) -> std::collections::BTreeMap<&'a str, WrapperValue<'a>> {
    let mut entries = std::collections::BTreeMap::new();
    entries.insert("schema", WrapperValue::Text(SCHEMA));
    entries.insert("tenant", WrapperValue::Text(header.tenant));
    entries.insert("generated_at", WrapperValue::Text(header.generated_at));
    entries.insert("git_sha", WrapperValue::Text(header.git_sha));
    entries.insert("deployed_at", WrapperValue::Text(header.deployed_at));
    entries.insert("feedback_url", WrapperValue::Text(header.feedback_url));
    entries.insert("programme", WrapperValue::Section(&data.programme));
    entries.insert("organisation", WrapperValue::Section(&data.organisation));
    entries.insert("config", WrapperValue::Section(&data.config));
    entries.insert("work", WrapperValue::Section(&data.work));
    entries.insert("msp", WrapperValue::Section(&data.msp));
    entries.insert("artefacts", WrapperValue::Section(&data.artefacts));
    entries.insert("architecture", WrapperValue::Section(&data.architecture));
    entries.insert("compliance", WrapperValue::Section(&data.compliance));
    entries.insert("ops", WrapperValue::Section(&data.ops));
    entries.insert("measure", WrapperValue::Section(&data.measure));
    entries.insert("delivery", WrapperValue::Section(&data.delivery));
    entries.insert("proofs", WrapperValue::Section(&data.proofs));
    entries.insert(
        "programme_health",
        WrapperValue::Section(&data.programme_health),
    );
    // The register is not a store section (`SnapshotData` is owned by `conveyor_store`), so it
    // is attached here, before redaction — present only when the caller supplied one, absent
    // otherwise, so a snapshot without `--conformance` keeps its exact bytes.
    if let Some(rework) = rework {
        entries.insert("rework", WrapperValue::Section(rework));
    }
    // The declared-vs-evidenced register rides with the rows it judges, so the studio reads one
    // global and a reader can diff the section against the standalone `register.json`.
    if let Some(register) = register {
        entries.insert("register", WrapperValue::Section(register));
    }
    if let Some(hash) = payload_sha256 {
        entries.insert("payload_sha256", WrapperValue::Text(hash));
    }
    entries
}

/// A sink that feeds the serialised payload straight into SHA-256 and counts its bytes — no
/// buffered copy.
struct HashWriter {
    hasher: Sha256,
    len: usize,
}

impl std::io::Write for HashWriter {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        self.hasher.update(buf);
        self.len += buf.len();
        Ok(buf.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

fn finish_hash(writer: HashWriter) -> (String, usize) {
    let HashWriter { hasher, len } = writer;
    let digest = hasher
        .finalize()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect();
    (digest, len)
}

/// A sink that only measures the bytes a serialiser writes, so the output buffer can be
/// reserved at its exact size.
struct CountWriter(usize);

impl std::io::Write for CountWriter {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        self.0 += buf.len();
        Ok(buf.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

pub(crate) fn snapshot_js(
    data: &store::snapshot::SnapshotData,
    rework: Option<&Value>,
    register: Option<&Value>,
    header: SnapshotHeader<'_>,
) -> Result<String, SnapshotError> {
    // The hash covers the payload BEFORE this field is added; it is what the LIVE ribbon shows
    // and what a reader cites when reporting on a screenshot. Pass 1 streams the payload into
    // the digest and measures it; pass 2 writes the published wrapper once, with the hash field
    // in place, into a buffer reserved for its exact size.
    let mut hasher = HashWriter {
        hasher: Sha256::new(),
        len: 0,
    };
    serde_json::to_writer(
        &mut hasher,
        &wrapper_entries(data, rework, register, header, None),
    )?;
    let (payload_sha256, payload_len) = finish_hash(hasher);
    let entries = wrapper_entries(data, rework, register, header, Some(&payload_sha256));
    // The hash field adds `,"payload_sha256":"<64 hex>"` (84 bytes); the prefix and suffix add
    // 30. A little slack keeps the capacity a single allocation.
    let mut bytes = Vec::with_capacity(payload_len + 160);
    bytes.extend_from_slice(b"window.CONVEYOR_SNAPSHOT = ");
    serde_json::to_writer(&mut bytes, &entries)?;
    bytes.extend_from_slice(b";\n");
    Ok(String::from_utf8(bytes).expect("serde_json writes UTF-8"))
}

fn write_file(
    out: &Path,
    name: &str,
    mut value: Value,
    files: &mut Vec<SnapshotFile>,
) -> Result<(), SnapshotError> {
    redact(&mut value);
    let bytes = to_pretty_bytes(&value)?;
    write_bytes(out, name, &bytes, files)?;
    if let Some(file) = files.last_mut() {
        file.records = records(&value);
    }
    Ok(())
}

fn write_bytes(
    out: &Path,
    name: &str,
    bytes: &[u8],
    files: &mut Vec<SnapshotFile>,
) -> Result<(), SnapshotError> {
    std::fs::write(out.join(name), bytes)?;
    files.push(SnapshotFile {
        path: name.to_owned(),
        sha256: sha256_hex(bytes),
        bytes: bytes.len(),
        records: 0,
    });
    Ok(())
}

fn to_pretty_bytes(value: &Value) -> Result<Vec<u8>, SnapshotError> {
    let mut bytes = serde_json::to_vec_pretty(value)?;
    bytes.push(b'\n');
    Ok(bytes)
}

fn records(value: &Value) -> usize {
    value
        .as_object()
        .map(|object| {
            object
                .values()
                .filter_map(Value::as_array)
                .map(Vec::len)
                .sum()
        })
        .unwrap_or(0)
}

fn sha256_hex(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    digest.iter().map(|byte| format!("{byte:02x}")).collect()
}

/// The safety net for free text. The store queries already exclude every secret column, but a
/// card description or a feedback issue can carry a credential a person pasted into it. A
/// public build must not publish that by accident.
static EMAIL_PATTERN: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| {
    regex::Regex::new(r"[A-Za-z0-9._%+\-]+@[A-Za-z0-9.\-]+\.[A-Za-z]{2,}")
        .expect("the email pattern is a constant")
});
static TOKEN_PATTERN: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| {
    regex::Regex::new(
        r"(?:gh[pousr]_[A-Za-z0-9]{20,}|github_pat_[A-Za-z0-9_]{20,}|sk-[A-Za-z0-9]{20,}|AKIA[0-9A-Z]{16}|xox[baprs]-[A-Za-z0-9\-]{10,}|eyJ[A-Za-z0-9_\-]{20,}\.[A-Za-z0-9_\-]{20,}\.[A-Za-z0-9_\-]{20,})",
    )
    .expect("the token pattern is a constant")
});
static PRIVATE_KEY_PATTERN: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| {
    regex::Regex::new(r"-----BEGIN [A-Z ]*PRIVATE KEY-----")
        .expect("the private-key pattern is a constant")
});
static BEARER_PATTERN: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| {
    regex::Regex::new(r"(?i)\bbearer\s+[A-Za-z0-9._~+/=-]{20,}")
        .expect("the bearer pattern is a constant")
});
static DATABASE_URL_PATTERN: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| {
    regex::Regex::new(r#"(?i)\b(postgres(?:ql)?://)[^\s"']+"#)
        .expect("the database-url pattern is a constant")
});
static IP_PATTERN: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| {
    regex::Regex::new(r"\b(?:\d{1,3}\.){3}\d{1,3}\b").expect("the IP pattern is a constant")
});
static HOME_PATH_PATTERN: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| {
    regex::Regex::new(r#"(?:/Users/[A-Za-z0-9._-]+|/home/[A-Za-z0-9._-]+|~/)[^\s"']*"#)
        .expect("the home-path pattern is a constant")
});
static INTERNAL_HOST_PATTERN: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| {
    regex::Regex::new(r"\.internal([^A-Za-z0-9_-]|$)")
        .expect("the internal-host pattern is a constant")
});
static PRIVATE_REPO_PATTERN: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| {
    regex::Regex::new(r"nonagenticai/gitops-production")
        .expect("the private-repo pattern is a constant")
});
static DEPLOY_KEY_PATTERN: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| {
    regex::Regex::new(r"strato-vps").expect("the deploy-key pattern is a constant")
});
static DEPLOY_HOST_PATTERN: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| {
    regex::Regex::new(r"strato-server").expect("the deploy-host pattern is a constant")
});
static TAILNET_PATTERN: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| {
    regex::Regex::new(r"\bts\.net\b").expect("the tailnet pattern is a constant")
});
static NODE_PATTERN: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| {
    regex::Regex::new(r"\b(hp1|hp2|mf1|worker3|mini1|mini2|pgx)\b")
        .expect("the node-name pattern is a constant")
});

/// Mask one free-text string with the shared safety net, borrowing it unchanged when it carries
/// nothing private. The serialising wrapper calls this per string so a build redacts without
/// copying the section it serialises (#4414).
fn redact_string(text: &str) -> std::borrow::Cow<'_, str> {
    let masked = DATABASE_URL_PATTERN.replace_all(text, "$1[redacted]");
    let masked = BEARER_PATTERN.replace_all(&masked, "Bearer [redacted-token]");
    let masked = EMAIL_PATTERN.replace_all(&masked, "***@redacted");
    let masked = TOKEN_PATTERN.replace_all(&masked, "[redacted-token]");
    let masked = PRIVATE_KEY_PATTERN.replace_all(&masked, "[redacted-key]");
    let masked = IP_PATTERN.replace_all(&masked, "[redacted-ip]");
    let masked = HOME_PATH_PATTERN.replace_all(&masked, "[redacted-path]");
    let masked = INTERNAL_HOST_PATTERN.replace_all(&masked, ".example.com${1}");
    let masked = PRIVATE_REPO_PATTERN.replace_all(&masked, "gitops-production");
    let masked = DEPLOY_KEY_PATTERN.replace_all(&masked, "deploy-key");
    let masked = DEPLOY_HOST_PATTERN.replace_all(&masked, "deploy-host");
    let masked = TAILNET_PATTERN.replace_all(&masked, "tailnet");
    let masked = NODE_PATTERN.replace_all(&masked, |caps: &regex::Captures<'_>| {
        match &caps[1] {
            "hp1" => "compute-1",
            "hp2" => "ci-1",
            "mf1" => "storage-1",
            "worker3" => "registry-1",
            "mini1" => "media-1",
            "mini2" => "media-2",
            "pgx" => "gpu-1",
            _ => "",
        }
        .to_owned()
    });
    if masked.as_ref() == text {
        std::borrow::Cow::Borrowed(text)
    } else {
        std::borrow::Cow::Owned(masked.into_owned())
    }
}

/// Mask emails, credential-shaped strings, IPs and home paths anywhere in a value.
///
/// The structural queries already exclude every free-text field that is likely to carry
/// private material (card descriptions, comments, run payloads, notes). This pass is the
/// safety net for the fields that remain public (titles, charters, configuration text).
pub(crate) fn redact(value: &mut Value) {
    match value {
        Value::String(text) => match redact_string(text) {
            std::borrow::Cow::Borrowed(_) => {}
            std::borrow::Cow::Owned(masked) => *text = masked,
        },
        Value::Array(items) => items.iter_mut().for_each(redact),
        Value::Object(map) => map.values_mut().for_each(redact),
        _ => {}
    }
}

/// Redact one free-text value (the same safety net the snapshot applies to its JSON).
pub fn redact_text(text: &str) -> String {
    let mut value = Value::String(text.to_owned());
    redact(&mut value);
    match value {
        Value::String(redacted) => redacted,
        _ => String::new(),
    }
}

/// The bytes come back so the manifest can name the registry it published — its provenance.
///
/// The registry is optional: an absent path, when no list is stored either (`stored_issues_tx`),
/// publishes an empty registry with no bytes (the committed `issues.json` was retired in
/// conveyor#4369).
/// A registry that exists must name the tenant it was fetched for. The publisher runs in a
/// multi-tenant estate: an image built for one tenant must never inject its registry into
/// another tenant's programme, so a missing or foreign `provenance.tenant` is refused, never
/// published. The accepted registry is stamped with the SHA-256 of its issues array.
fn read_issues(path: &Path, tenant: &str) -> Result<(Value, Option<Vec<u8>>), SnapshotError> {
    if !path.exists() {
        tracing::warn!(path = %path.display(), "issue registry absent; publishing no issue links");
        return Ok((json!({"issues": []}), None));
    }
    let text = std::fs::read_to_string(path)?;
    let bytes = text.clone().into_bytes();
    let value: Value = serde_json::from_str(&text)?;
    let value = if value.get("issues").is_some() {
        value
    } else {
        json!({"issues": value})
    };
    let provenance =
        value
            .get("provenance")
            .ok_or_else(|| SnapshotError::IssuesProvenanceMissing {
                path: path.display().to_string(),
            })?;
    let declared = provenance
        .get("tenant")
        .and_then(Value::as_str)
        .ok_or_else(|| SnapshotError::IssuesProvenanceMissing {
            path: path.display().to_string(),
        })?;
    provenance
        .get("source")
        .and_then(Value::as_str)
        .ok_or_else(|| SnapshotError::IssuesProvenanceMissing {
            path: path.display().to_string(),
        })?;
    if declared != tenant {
        return Err(SnapshotError::IssuesTenantMismatch {
            declared: declared.to_owned(),
            requested: tenant.to_owned(),
        });
    }
    Ok((issue_registry_hash(value)?, Some(bytes)))
}

/// The registry of the tenant's repository as the service last stored it (#4779), or `None` when the
/// tenant has no repository or no list was stored yet.
///
/// `provenance.generated_at` is the moment the list was loaded from GitHub, so a reader can see its
/// age. The rows have no `verdict` (`{ready, gaps}`), which the retired `issues.json` had: the
/// service does not store it, and no reader of the pack uses it.
async fn stored_issues_tx(
    conn: &mut sqlx::PgConnection,
    tenant: store::TenantId,
    slug: &str,
) -> Result<Option<Value>, SnapshotError> {
    use store::repository::RepositoryStoreError;

    let repository = match store::repository::resolve_repository_binding_tx(
        &mut *conn, tenant, None, None,
    )
    .await
    {
        Ok(Some(binding)) => binding.repository,
        Ok(None) => return Ok(None),
        Err(RepositoryStoreError::Database(error)) => return Err(error.into()),
        Err(error) => return Err(SnapshotError::IssuesRepository(error)),
    };
    let Some(row) = store::issue_registry::load_tx(&mut *conn, tenant, repository.id).await? else {
        return Ok(None);
    };
    let mut issues: Vec<Value> = serde_json::from_str(&row.issues)?;
    issues.iter_mut().for_each(with_registry_states);
    let source = repository
        .github_slug()
        .map_or(repository.url, |name| format!("github:{name}"));
    Ok(Some(json!({
        "schema": "issue-registry/v1",
        "provenance": {
            "tenant": slug,
            "source": source,
            "generated_at": row.loaded_at.to_rfc3339(),
        },
        "issues": issues,
    })))
}

/// Give one stored row the state names of the published registry.
///
/// The service stores GitHub's REST names (`open`, `closed`). Every reader of the pack compares with
/// `OPEN`, `CLOSED` and, for a pull request, `MERGED`: with the stored names each project would
/// publish zero open units.
fn with_registry_states(issue: &mut Value) {
    let upper = |row: &mut Value| {
        if let Some(state) = row.get("state").and_then(Value::as_str) {
            row["state"] = Value::String(state.to_uppercase());
        }
    };
    upper(issue);
    for pull in issue
        .get_mut("prs")
        .and_then(Value::as_array_mut)
        .into_iter()
        .flatten()
    {
        upper(pull);
        if pull.get("merged").and_then(Value::as_bool) == Some(true) {
            pull["state"] = Value::String("MERGED".to_owned());
        }
    }
}

/// The registry's `provenance`, with the SHA-256 of its serialized `issues` array added, so the
/// published programme names the tenant, source and exact content it was built from.
///
/// The live view stamps the same registry the same way, which keeps its wrapper and the CLI's
/// byte-identical. A registry with no `provenance` object is returned unchanged: the hash
/// describes a provenance block, and the live fallback (an image carrying no registry) has none.
pub(crate) fn issue_registry_hash(mut registry: Value) -> Result<Value, SnapshotError> {
    if !registry.get("provenance").is_some_and(Value::is_object) {
        return Ok(registry);
    }
    // Hash the issues array in place while it serialises: no clone and no buffered copy.
    let digest = match registry.get("issues") {
        Some(issues) => {
            let mut hasher = HashWriter {
                hasher: Sha256::new(),
                len: 0,
            };
            serde_json::to_writer(&mut hasher, issues)?;
            finish_hash(hasher).0
        }
        None => sha256_hex(b"[]"),
    };
    if let Some(provenance) = registry
        .get_mut("provenance")
        .and_then(Value::as_object_mut)
    {
        provenance.insert("sha256".to_owned(), Value::String(digest));
    }
    Ok(registry)
}

/// The rework register `--conformance` names.
///
/// Unlike the issue registry, absence here is a failure: the flag is an explicit request to
/// publish a register, and claiming success while publishing none would misreport the pack.
fn read_rework(path: &Path) -> Result<Value, SnapshotError> {
    let read = std::fs::read_to_string(path).map_err(|error| SnapshotError::Rework {
        path: path.display().to_string(),
        detail: error.to_string(),
    })?;
    let value: Value = serde_json::from_str(&read).map_err(|error| SnapshotError::Rework {
        path: path.display().to_string(),
        detail: error.to_string(),
    })?;
    let schema = value.get("schema").and_then(Value::as_str);
    if schema != Some(REWORK_SCHEMA) {
        return Err(SnapshotError::Rework {
            path: path.display().to_string(),
            detail: format!(
                "expected schema {REWORK_SCHEMA:?}, found {}",
                schema.map_or_else(|| "no schema".to_owned(), |found| format!("{found:?}"))
            ),
        });
    }
    Ok(value)
}

/// The register, when it belongs to the snapshot being written: same commit, same time.
///
/// The image ships the register of the pack it was built from, while its publishers read fresh
/// rows. Attaching that register would publish another snapshot's packages as this one's, so it
/// is left out and the pack build derives this snapshot's own
/// (`scripts/derive_rework_register.py --ensure`). Every producer uses this one check.
pub(crate) fn rework_of_snapshot(
    rework: Option<Value>,
    git_sha: &str,
    generated_at: &str,
) -> Option<Value> {
    rework.filter(|register| {
        let field = |name: &str| register.get(name).and_then(Value::as_str);
        let same = field("git_sha") == Some(git_sha) && field("generated_at") == Some(generated_at);
        if !same {
            tracing::warn!(
                register_git_sha = field("git_sha").unwrap_or("none"),
                register_generated_at = field("generated_at").unwrap_or("none"),
                snapshot_git_sha = git_sha,
                snapshot_generated_at = generated_at,
                "the rework register is another snapshot's; it is left out"
            );
        }
        same
    })
}

pub(crate) fn feedback_issues(issues: &Value) -> Vec<Value> {
    issues
        .get("issues")
        .and_then(Value::as_array)
        .map(|rows| {
            rows.iter()
                .filter(|row| {
                    row.get("labels")
                        .and_then(Value::as_array)
                        .map(|labels| {
                            labels.iter().any(|label| {
                                label.get("name").and_then(Value::as_str) == Some("feedback")
                            })
                        })
                        .unwrap_or(false)
                })
                .cloned()
                .collect()
        })
        .unwrap_or_default()
}

/// The evidence and plan documents, by path and hash, so a design page can cite what it shows.
fn evidence_index() -> Result<Value, SnapshotError> {
    let root = std::env::current_dir()?;
    let mut paths = Vec::new();
    for dir in [
        "docs/evidence",
        "docs/plans",
        "docs/decisions",
        "docs/design",
    ] {
        collect_markdown(&root.join(dir), &mut paths)?;
    }
    for file in [
        "docs/SPEC.md",
        "docs/SPEC_V2.md",
        "docs/KNOWLEDGE-MEMORY.md",
    ] {
        let path = root.join(file);
        if path.is_file() {
            paths.push(path);
        }
    }
    paths.sort();
    paths.dedup();
    let mut rows = Vec::with_capacity(paths.len());
    for path in paths {
        let bytes = std::fs::read(&path)?;
        let relative = path
            .strip_prefix(&root)
            .unwrap_or(&path)
            .to_string_lossy()
            .replace('\\', "/");
        rows.push(json!({
            "path": relative,
            "sha256": sha256_hex(&bytes),
            "bytes": bytes.len(),
        }));
    }
    Ok(json!({"files": rows}))
}

fn collect_markdown(dir: &Path, out: &mut Vec<PathBuf>) -> Result<(), std::io::Error> {
    if !dir.is_dir() {
        return Ok(());
    }
    for entry in std::fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        if path.is_dir() {
            collect_markdown(&path, out)?;
        } else if path.extension().and_then(|ext| ext.to_str()) == Some("md") {
            out.push(path);
        }
    }
    Ok(())
}

fn git_sha() -> String {
    Command::new("git")
        .args(["rev-parse", "HEAD"])
        .output()
        .ok()
        .filter(|output| output.status.success())
        .and_then(|output| String::from_utf8(output.stdout).ok())
        .map(|sha| sha.trim().to_owned())
        .filter(|sha| !sha.is_empty())
        .unwrap_or_else(|| "unknown".to_owned())
}

/// One line for the CLI log.
impl SnapshotReport {
    /// `tenant · N files · manifest <sha>`.
    pub fn summary(&self) -> String {
        let mut line = String::new();
        let _ = write!(
            line,
            "tenant={} files={} manifest_sha256={}",
            self.tenant,
            self.files.len(),
            self.manifest_sha256
        );
        line
    }
}

#[cfg(test)]
mod private_ref_tests {
    use super::redact_text;
    use serde_json::Value;

    #[test]
    fn redact_matches_the_shared_private_refs_fixture() {
        let cases: Vec<Value> =
            serde_json::from_str(include_str!("../../../scripts/fixtures/private-refs.json"))
                .expect("the shared private-refs fixture is valid JSON");
        for case in cases {
            let input = case["input"].as_str().expect("input");
            let expected = case["rust"].as_str().expect("rust expectation");
            assert_eq!(redact_text(input), expected, "input: {input}");
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    /// @verify=RWR.6 — only the snapshot's own register is attached.
    #[test]
    fn a_register_of_another_snapshot_is_left_out() {
        let register = |sha: &str, time: &str| {
            let mut own = json!({"schema": REWORK_SCHEMA, "packages": []});
            own["git_sha"] = json!(sha);
            own["generated_at"] = json!(time);
            own
        };
        let (sha, time) = ("abc123", "2026-12-30T00:00:00+00:00");
        let own = register(sha, time);
        assert_eq!(
            rework_of_snapshot(Some(own.clone()), sha, time),
            Some(own),
            "the snapshot's own register is kept unchanged"
        );
        for foreign in [
            register("def456", time),
            register(sha, "2026-12-29T00:00:00+00:00"),
            json!({"schema": REWORK_SCHEMA, "packages": []}),
        ] {
            assert_eq!(rework_of_snapshot(Some(foreign), sha, time), None);
        }
        assert_eq!(rework_of_snapshot(None, sha, time), None);
    }

    fn empty_data() -> store::snapshot::SnapshotData {
        let empty = serde_json::json!({});
        store::snapshot::SnapshotData {
            programme: empty.clone(),
            organisation: empty.clone(),
            config: empty.clone(),
            work: empty.clone(),
            msp: empty.clone(),
            artefacts: empty.clone(),
            architecture: empty.clone(),
            compliance: empty.clone(),
            ops: empty.clone(),
            measure: empty.clone(),
            delivery: empty.clone(),
            proofs: empty.clone(),
            programme_health: empty.clone(),
            secrets: empty.clone(),
            report: store::public_report::PublicReport::default(),
        }
    }

    /// #867 / #782 P3.2: the served snapshot names the build that produced it; a build with no
    /// stamp says `unknown`, which the page reads as "make no staleness claim".
    #[test]
    fn the_header_carries_the_deployed_build() {
        let data = empty_data();
        let header = SnapshotHeader {
            tenant: "tenant",
            feedback_url: "https://example.test/feedback",
            generated_at: "2026-11-27T00:00:00Z",
            git_sha: "abc123",
            deployed_at: "2026-11-27T06:00:00Z",
        };
        let js = snapshot_js(&data, None, None, header).expect("the snapshot");
        assert!(
            js.contains("\"deployed_at\":\"2026-11-27T06:00:00Z\""),
            "{js}"
        );
        assert!(js.contains("\"git_sha\":\"abc123\""), "{js}");

        let unknown = snapshot_js(
            &data,
            None,
            None,
            SnapshotHeader {
                deployed_at: "unknown",
                ..header
            },
        )
        .expect("the snapshot");
        assert!(unknown.contains("\"deployed_at\":\"unknown\""), "{unknown}");
    }

    /// #2983: the compliance section travels in the wrapper beside its own `compliance.json`.
    #[test]
    fn the_wrapper_carries_the_compliance_section() {
        let mut data = empty_data();
        data.compliance = json!({
            "obligations": [],
            "controls": [],
            "control_obligations": [],
            "assessments": [],
            "control_tests": [],
            "findings": [],
            "capa_actions": [],
            "exceptions": []
        });
        let js = snapshot_js(
            &data,
            None,
            None,
            SnapshotHeader {
                tenant: "tenant",
                feedback_url: "https://example.test/feedback",
                generated_at: "2026-12-17T00:00:00Z",
                git_sha: "abc123",
                deployed_at: "2026-12-17T06:00:00Z",
            },
        )
        .expect("the snapshot");
        assert!(js.contains("\"compliance\":{"), "{js}");
        assert!(js.contains("\"control_obligations\":[]"), "{js}");
    }

    /// @verify=APIMEM.2 — the wrapper the streaming build writes equals the wrapper built from
    /// a redacted deep copy, including the payload hash, while carrying no private text.
    #[test]
    fn the_wrapper_equals_a_redacted_copy() {
        // The shared private-refs fixture carries the private-looking text, so this source file
        // keeps no literal reference of its own.
        let fixtures: Vec<Value> =
            serde_json::from_str(include_str!("../../../scripts/fixtures/private-refs.json"))
                .expect("the shared private-refs fixture is valid JSON");
        // A fixture case whose redacted form equals its input is a look-alike that must stay
        // readable (e.g. `foo.internalish and foo.internal_bar stay readable`); only the cases
        // the redactor changes are private text the wrapper must not carry verbatim.
        let private: Vec<String> = fixtures
            .iter()
            .filter(|case| case["rust"].as_str() != case["input"].as_str())
            .map(|case| case["input"].as_str().expect("input").to_owned())
            .collect();
        let email = "alice@example.com".to_owned();
        let token = format!("ghp_{}", "C".repeat(30));

        let mut data = empty_data();
        data.programme = json!({
            "projects": [{
                "key": "DEMO",
                "name": format!("Contact {email}"),
                "note": format!("token {token}"),
                "cases": private,
            }],
            "issue_registry": {
                "schema": "issue-registry/v1",
                "provenance": {"tenant": "tenant", "source": "github:nonagenticai/conveyor", "sha256": "abc"},
                "issues": [
                    {"number": 1, "title": "fix the deploy", "state": "OPEN", "labels": [], "url": "https://example.test/issues/1"},
                    {"number": 2, "title": format!("email {email}"), "state": "CLOSED", "labels": [{"name": "feedback"}], "url": "https://example.test/issues/2"}
                ]
            }
        });
        data.work = json!({
            "cards": [{"name": format!("Bearer {token}"), "body": format!("see {email}")}]
        });
        data.artefacts = json!({
            "documents": [{"title": format!("Use {token}"), "updated_at": "2026-12-29T00:00:00Z"}]
        });
        let rework = json!({"schema": "conveyor-rework/v1", "note": format!("owner said {token}")});
        let register =
            json!({"schema": "output-register/v1", "gaps": [{"title": format!("ping {email}")}]});
        let header = SnapshotHeader {
            tenant: "tenant",
            feedback_url: "https://example.test/feedback",
            generated_at: "2026-12-29T00:00:00Z",
            git_sha: "abc123",
            deployed_at: "2026-12-29T06:00:00Z",
        };

        let js = snapshot_js(&data, Some(&rework), Some(&register), header).expect("the wrapper");

        // The reference: the redacted deep copy the previous implementation built.
        let mut copy = json!({
            "schema": SCHEMA,
            "tenant": header.tenant,
            "generated_at": header.generated_at,
            "git_sha": header.git_sha,
            "deployed_at": header.deployed_at,
            "feedback_url": header.feedback_url,
            "programme": data.programme,
            "organisation": data.organisation,
            "config": data.config,
            "work": data.work,
            "msp": data.msp,
            "artefacts": data.artefacts,
            "architecture": data.architecture,
            "compliance": data.compliance,
            "ops": data.ops,
            "measure": data.measure,
            "delivery": data.delivery,
            "proofs": data.proofs,
            "programme_health": data.programme_health,
        });
        copy["rework"] = rework.clone();
        copy["register"] = register.clone();
        redact(&mut copy);
        let payload = serde_json::to_string(&copy).expect("payload json");
        let expected_hash = sha256_hex(payload.as_bytes());
        copy["payload_sha256"] = json!(expected_hash);
        let expected = format!(
            "window.CONVEYOR_SNAPSHOT = {};\n",
            serde_json::to_string(&copy).expect("wrapper json")
        );

        assert_eq!(
            js, expected,
            "the streaming wrapper equals the redacted-copy wrapper"
        );
        let published: Value = serde_json::from_str(
            js.strip_prefix("window.CONVEYOR_SNAPSHOT = ")
                .and_then(|rest| rest.strip_suffix(";\n"))
                .expect("the wrapper's exact shape"),
        )
        .expect("the wrapper is JSON");
        assert_eq!(
            published["payload_sha256"].as_str(),
            Some(expected_hash.as_str()),
            "the payload hash is the redacted payload's hash"
        );
        assert!(!js.contains(&email), "the wrapper leaks the email");
        assert!(!js.contains(&token), "the wrapper leaks the token");
        for case in &private {
            assert!(!js.contains(case), "the wrapper leaks {case}");
        }
        assert!(js.contains("***@redacted"), "the email is visibly masked");
        assert!(
            js.contains("[redacted-token]"),
            "the token is visibly masked"
        );
    }
}
