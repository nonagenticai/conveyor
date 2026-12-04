#![forbid(unsafe_code)]
//! The record worker's real generator (#1212).
//!
//! `store::record::run_forever` owns *when* a snapshot is needed: it claims the tenant's oldest
//! durable `record_refresh` row and hands this module the tenant. This module owns *what* the
//! snapshot says: the live record for that tenant, generated from the store by the same two-step
//! pipeline the public publisher runs.
//!
//! 1. `conveyor snapshot` writes the tenant's data pack from the live store into a private temp
//!    directory.
//! 2. `scripts/publish-record.py` derives and stamps the standards record from that data pack.
//!
//! The record's rows come from the fresh data pack, but its document citations are resolved
//! against the SHIPPED page pack the image serves (`/srv/site/design/docs`, or
//! `CONVEYOR_RECORD_DOCS_DIR`): a record generated against the private temp pages could cite an
//! `output-<id>.html` the site does not carry (#1479, the nine `std-pmp-closure-review-*` dead
//! citations). The shipped pack is validated before either step runs and the pass fails closed
//! when it is absent, exactly like the repository inputs.
//!
//! The generator is synchronous by design: both steps are subprocesses, and the only caller is
//! the worker's own process, so a pass blocks nothing that serves requests. It is a closure over
//! the repository root because `generate-standards.py` reads `seed/` and the conformance gap
//! register from that tree; the Deployment mounts a checkout for it.
//!
//! No new dependency: `std::process::Command` is the whole interface to the pipeline.

use std::path::{Path, PathBuf};
use std::process::Command;

use chrono::{DateTime, Utc};
use conveyor_domain::TenantId;
use conveyor_store::record;
use serde_json::Value;
use uuid::Uuid;

/// The command that runs the Python pipeline (`python3` unless `CONVEYOR_PYTHON` names one).
fn python() -> String {
    std::env::var("CONVEYOR_PYTHON")
        .ok()
        .filter(|value| !value.trim().is_empty())
        .unwrap_or_else(|| "python3".to_owned())
}

/// The page pack the deployed image ships (the Dockerfile copies the design pack here).
const DEFAULT_RECORD_DOCS_DIR: &str = "/srv/site/design/docs";

/// The configured shipped pack, or the image's default; a blank variable names the default.
fn docs_dir_from(value: Option<&str>) -> PathBuf {
    value
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(DEFAULT_RECORD_DOCS_DIR))
}

/// Resolve and validate the shipped page pack before the pass starts.
fn record_docs_dir() -> Result<PathBuf, String> {
    let configured = std::env::var("CONVEYOR_RECORD_DOCS_DIR").ok();
    validate_docs_dir(&docs_dir_from(configured.as_deref()))
}

/// Fail closed on an absent pack: the record would otherwise cite pages the site never serves.
fn validate_docs_dir(dir: &Path) -> Result<PathBuf, String> {
    if !dir.is_dir() {
        return Err(format!(
            "the shipped standards pack is absent at {}; mount it or set CONVEYOR_RECORD_DOCS_DIR",
            dir.display()
        ));
    }
    Ok(dir.to_path_buf())
}

/// Build the generator `store::record::run_forever` calls.
///
/// `root` must be a checkout of this repository: `scripts/publish-record.py`,
/// `scripts/generate-standards.py`, `seed/output-standard.json` and
/// `docs/evidence/conformance-gap-register.json` are read from it. `database_url` is passed to
/// `conveyor snapshot` as `--database-url`; `None` falls back to the process environment.
pub fn generator(
    root: PathBuf,
    database_url: Option<String>,
) -> impl Fn(TenantId, &str) -> Result<record::Generated, String> {
    move |_tenant: TenantId, slug: &str| generate(&root, database_url.as_deref(), slug)
}

/// Run the pipeline for one tenant and parse the record it produced.
fn generate(
    root: &Path,
    database_url: Option<&str>,
    slug: &str,
) -> Result<record::Generated, String> {
    // The shipped page pack is a required input of the pass (#1479): validate it before spending
    // the snapshot, and never publish a record that cites a pack the site does not serve.
    let docs_dir = record_docs_dir()?;
    let work = WorkDir::new()?;
    snapshot(root, database_url, slug, &work.path)?;
    publish_record(root, &work.path, &docs_dir)?;
    let path = work.path.join("record/standards.json");
    let bytes = std::fs::read(&path).map_err(|error| {
        format!(
            "the record at {} could not be read: {error}",
            path.display()
        )
    })?;
    parse_record(&bytes)
}

/// Step 1: the tenant's pack from the live store (`conveyor snapshot`).
fn snapshot(
    root: &Path,
    database_url: Option<&str>,
    slug: &str,
    work: &Path,
) -> Result<(), String> {
    let exe = std::env::current_exe()
        .map_err(|error| format!("the conveyor binary cannot be located: {error}"))?;
    let mut command = Command::new(exe);
    // `register::read_gaps` reads `docs/evidence/…` relative to the working directory.
    command.current_dir(root);
    command.args(["snapshot", "--tenant", slug, "--out"]);
    command.arg(work.join("data"));
    command.arg("--outputs-dir").arg(work.join("docs"));
    if let Some(url) = database_url {
        command.arg("--database-url").arg(url);
    }
    // The file inputs: the issue registry tolerates absence, the rework register is optional by
    // flag (its absence publishes no rework section). Both come from the checkout.
    command
        .arg("--issues")
        .arg(root.join("docs/design/data/issues.json"));
    let conformance = root.join("docs/design/data/rework.json");
    if conformance.is_file() {
        command.arg("--conformance").arg(conformance);
    }
    if let Some(sha) = image_sha() {
        command.arg("--git-sha").arg(sha);
    }
    if let Ok(build_time) = std::env::var("CONVEYOR_BUILD_TIME")
        && !build_time.trim().is_empty()
        && build_time != "unknown"
    {
        command.arg("--build-time").arg(build_time);
    }
    run(command, "conveyor snapshot")
}

/// Step 2: derive and stamp the record from the fresh rows and the shipped pages
/// (`scripts/publish-record.py`).
fn publish_record(root: &Path, work: &Path, docs_dir: &Path) -> Result<(), String> {
    let mut command = Command::new(python());
    command.current_dir(root);
    command.args(publish_record_args(
        root,
        &work.join("data"),
        docs_dir,
        &work.join("record"),
    ));
    // The record names the commit that produced it. A pod has no checkout for the script's
    // `git rev-parse HEAD` fallback, so the deployed image's commit is passed when the caller
    // did not already name one.
    if std::env::var_os("GITHUB_SHA").is_none()
        && let Some(sha) = image_sha()
    {
        command.env("GITHUB_SHA", sha);
    }
    run(command, "scripts/publish-record.py")
}

/// The `publish-record.py` arguments for one pass.
///
/// Pure so the split is testable: the row snapshot stays the private temp data pack, while the
/// document pages named by `--outputs-dir` are the SHIPPED pack (#1479).
fn publish_record_args(root: &Path, snapshot: &Path, docs_dir: &Path, out: &Path) -> Vec<PathBuf> {
    vec![
        root.join("scripts/publish-record.py"),
        PathBuf::from("--root"),
        root.to_path_buf(),
        PathBuf::from("--snapshot"),
        snapshot.to_path_buf(),
        PathBuf::from("--outputs-dir"),
        docs_dir.to_path_buf(),
        PathBuf::from("--out"),
        out.to_path_buf(),
    ]
}

/// `CONVEYOR_GIT_SHA` when it names a real commit (the local build default is `unknown`).
fn image_sha() -> Option<String> {
    std::env::var("CONVEYOR_GIT_SHA")
        .ok()
        .map(|sha| sha.trim().to_owned())
        .filter(|sha| !sha.is_empty() && sha != "unknown")
}

/// Run one pipeline step; a failure carries the child's stderr and never a partial record.
fn run(mut command: Command, label: &str) -> Result<(), String> {
    let output = command
        .output()
        .map_err(|error| format!("{label} could not start: {error}"))?;
    if output.status.success() {
        return Ok(());
    }
    let stderr = String::from_utf8_lossy(&output.stderr);
    let detail: String = stderr.trim().chars().take(2000).collect();
    Err(format!("{label} exited {}: {detail}", output.status))
}

/// Parse the generated record into the worker's [`record::Generated`].
///
/// The checks mirror `scripts/publish-record.py`: a record without artefacts is unusable, and
/// the provenance the snapshot row carries must be present. Kept separate from the pipeline so
/// the parsing is testable without a live binary, a database or Python.
fn parse_record(bytes: &[u8]) -> Result<record::Generated, String> {
    let json = std::str::from_utf8(bytes)
        .map_err(|error| format!("the record is not UTF-8: {error}"))?
        .to_owned();
    let document: Value =
        serde_json::from_str(&json).map_err(|error| format!("the record is not JSON: {error}"))?;
    if !document
        .get("artefacts")
        .and_then(Value::as_array)
        .is_some_and(|artefacts| !artefacts.is_empty())
    {
        return Err("the record carries no artefacts".to_owned());
    }
    let source_sha = document
        .get("git_sha")
        .and_then(Value::as_str)
        .filter(|sha| !sha.is_empty())
        .ok_or_else(|| "the record carries no git_sha".to_owned())?
        .to_owned();
    let generated_at = document
        .get("generated_at")
        .and_then(Value::as_str)
        .ok_or_else(|| "the record carries no generated_at".to_owned())?
        .parse::<DateTime<Utc>>()
        .map_err(|error| format!("the record's generated_at is not RFC 3339: {error}"))?;
    Ok(record::Generated {
        json,
        source_sha,
        generated_at,
    })
}

/// The private temp tree one pass writes; removed however the pass ends.
struct WorkDir {
    path: PathBuf,
}

impl WorkDir {
    fn new() -> Result<Self, String> {
        let path =
            std::env::temp_dir().join(format!("conveyor-record-{}", Uuid::now_v7().simple()));
        std::fs::create_dir_all(path.join("record"))
            .map_err(|error| format!("the record work dir could not be created: {error}"))?;
        Ok(Self { path })
    }
}

impl Drop for WorkDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.path);
    }
}

#[cfg(test)]
mod tests {
    use std::path::{Path, PathBuf};

    use super::{
        DEFAULT_RECORD_DOCS_DIR, docs_dir_from, parse_record, publish_record_args,
        validate_docs_dir,
    };

    /// The rows come from the private snapshot; the pages from the shipped pack (#1479).
    #[test]
    fn the_shipped_pack_is_the_outputs_dir() {
        fn value<'a>(args: &'a [PathBuf], flag: &str) -> &'a Path {
            let index = args
                .iter()
                .position(|arg| arg.as_os_str() == flag)
                .unwrap_or_else(|| panic!("{flag} is absent from {args:?}"));
            args[index + 1].as_path()
        }

        let root = Path::new("/repo");
        let snapshot = Path::new("/tmp/work/data");
        let docs = Path::new("/srv/site/design/docs");
        let out = Path::new("/tmp/work/record");
        let args = publish_record_args(root, snapshot, docs, out);
        assert_eq!(args[0], root.join("scripts/publish-record.py"));
        assert_eq!(value(&args, "--root"), root);
        assert_eq!(value(&args, "--snapshot"), snapshot);
        assert_eq!(value(&args, "--outputs-dir"), docs);
        assert_eq!(value(&args, "--out"), out);
        assert_ne!(
            value(&args, "--outputs-dir"),
            Path::new("/tmp/work/docs"),
            "the private temp pages must never be the record's outputs dir"
        );
    }

    #[test]
    fn the_docs_dir_is_the_environment_or_the_image_default() {
        assert_eq!(docs_dir_from(None), PathBuf::from(DEFAULT_RECORD_DOCS_DIR));
        assert_eq!(
            docs_dir_from(Some("   ")),
            PathBuf::from(DEFAULT_RECORD_DOCS_DIR),
            "a blank variable names the default"
        );
        assert_eq!(
            docs_dir_from(Some("/opt/pack/docs")),
            PathBuf::from("/opt/pack/docs")
        );
    }

    /// An absent shipped pack fails the pass closed, and the error names the path.
    #[test]
    fn an_absent_shipped_pack_is_refused() {
        let missing = std::env::temp_dir().join("conveyor-record-docs-1479-absent");
        let error = validate_docs_dir(&missing).expect_err("an absent pack must be refused");
        assert!(error.contains(&missing.display().to_string()), "{error}");
        let present = std::env::temp_dir().join(format!(
            "conveyor-record-docs-1479-{}",
            uuid::Uuid::now_v7().simple()
        ));
        std::fs::create_dir_all(&present).expect("temp dir");
        assert_eq!(
            validate_docs_dir(&present).expect("a present pack is accepted"),
            present
        );
        let _ = std::fs::remove_dir_all(&present);
    }

    const RECORD: &str = r#"{
        "schema": "design-standards/v1",
        "generated_at": "2026-12-02T09:30:00.123456+00:00",
        "git_sha": "4c4e80b1b0b29e8a8f7c0f1b2c3d4e5f60718293",
        "artefacts": [{"id": "a-1", "status": "evidenced"}]
    }"#;

    /// The generator's parser carries the served body and its provenance, and refuses a record
    /// the route could not serve. No binary, database or Python is involved.
    #[test]
    fn the_record_body_and_its_provenance_are_parsed() {
        let generated = parse_record(RECORD.as_bytes()).expect("a complete record parses");
        assert_eq!(generated.json, RECORD);
        assert_eq!(
            generated.source_sha,
            "4c4e80b1b0b29e8a8f7c0f1b2c3d4e5f60718293"
        );
        assert_eq!(
            generated.generated_at.to_rfc3339(),
            "2026-12-02T09:30:00.123456+00:00"
        );
    }

    #[test]
    fn an_unusable_record_is_refused() {
        for (label, body) in [
            (
                "no artefacts",
                r#"{"generated_at":"2026-12-02T00:00:00Z","git_sha":"abc","artefacts":[]}"#,
            ),
            (
                "no sha",
                r#"{"generated_at":"2026-12-02T00:00:00Z","artefacts":[{}]}"#,
            ),
            ("no stamp", r#"{"git_sha":"abc","artefacts":[{}]}"#),
            (
                "bad stamp",
                r#"{"generated_at":"yesterday","git_sha":"abc","artefacts":[{}]}"#,
            ),
            ("not json", "not a record"),
        ] {
            assert!(
                parse_record(body.as_bytes()).is_err(),
                "{label} must be refused"
            );
        }
    }
}
