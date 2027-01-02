#![forbid(unsafe_code)]
//! The record worker's real generator (#1212).
//!
//! `store::record::run_forever` owns *when* a snapshot is needed: it claims the tenant's newest
//! durable `record_refresh` row (coalescing older pending bumps, #3009) and hands this module the
//! tenant. This module owns *what* the snapshot says: the live record for that tenant, generated
//! from the store by the same two-step pipeline the public publisher runs.
//!
//! 1. `conveyor snapshot` writes the tenant's data pack from the live store into a private temp
//!    directory.
//! 2. `scripts/publish-record.py` derives and stamps the standards record from that data pack,
//!    and renders every artefact page through `generate-standards.py --html-out` (#1567).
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
use sqlx::PgPool;
use uuid::Uuid;

/// Connections the record worker process opens (#3009). The loop runs one snapshot pass at a
/// time, so a small cap keeps it from holding the shared pgbouncer pool's default ten
/// connections across a multi-minute generation.
pub const POOL_CONNECTIONS: u32 = 4;

/// Open the record worker's bounded pool (#3009).
pub async fn connect_pool(url: &str) -> Result<PgPool, sqlx::Error> {
    conveyor_store::connect_bounded(url, POOL_CONNECTIONS).await
}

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
/// `conveyor snapshot` as its `DATABASE_URL`; `None` falls back to the process environment.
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
    let pages_dir = work.path.join("pages");
    snapshot(root, database_url, slug, &work.path)?;
    publish_record(root, &work.path, &docs_dir, &pages_dir)?;
    let path = work.path.join("record/standards.json");
    let bytes = std::fs::read(&path).map_err(|error| {
        format!(
            "the record at {} could not be read: {error}",
            path.display()
        )
    })?;
    let mut generated = parse_record(&bytes)?;
    // #1567: the record's pages are stored with its version, so the route serves the exact
    // bytes `document.sha256` names. A page that disagrees with its artefact fails the pass;
    // the snapshot (and its pages) are one transaction downstream.
    generated.pages = rendered_pages(&bytes, &pages_dir)?;
    Ok(generated)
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
    run_snapshot(&exe, root, database_url, slug, work)
}

/// Run `conveyor snapshot` from the binary at `exe` and wait for it.
pub fn run_snapshot(
    exe: &Path,
    root: &Path,
    database_url: Option<&str>,
    slug: &str,
    work: &Path,
) -> Result<(), String> {
    run(
        snapshot_command(exe, root, database_url, slug, work),
        "conveyor snapshot",
    )
}

/// The `conveyor snapshot` child of one pass.
///
/// Connection settings go through the child's environment, never through its arguments (#4732).
/// Do not log this command with `{:?}`: that output contains the environment set here.
pub fn snapshot_command(
    exe: &Path,
    root: &Path,
    database_url: Option<&str>,
    slug: &str,
    work: &Path,
) -> Command {
    let mut command = Command::new(exe);
    // `register::read_gaps` reads `docs/evidence/…` relative to the working directory.
    command.current_dir(root);
    command.args(["snapshot", "--tenant", slug, "--out"]);
    command.arg(work.join("data"));
    command.arg("--outputs-dir").arg(work.join("docs"));
    if let Some(url) = database_url {
        command.env("DATABASE_URL", url);
    }
    // The file inputs: the rework register is optional by flag (its absence publishes no rework
    // section), and the snapshot leaves out one of another commit or time. The committed issue registry was retired (conveyor#4369): the snapshot publishes
    // an empty registry unless a pack carries one.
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
    command
}

/// Step 2: derive and stamp the record from the fresh rows and the shipped pages
/// (`scripts/publish-record.py`), rendering every artefact page into `pages_dir` (#1567).
fn publish_record(
    root: &Path,
    work: &Path,
    docs_dir: &Path,
    pages_dir: &Path,
) -> Result<(), String> {
    let mut command = Command::new(python());
    command.current_dir(root);
    command.args(publish_record_args(
        root,
        &work.join("data"),
        docs_dir,
        &work.join("record"),
        pages_dir,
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
/// Pure so the split is testable: the row snapshot stays the private temp data pack, the
/// document pages named by `--outputs-dir` are the SHIPPED pack (#1479), and `--html-out` names
/// the private directory the record's own artefact pages are rendered into (#1567).
fn publish_record_args(
    root: &Path,
    snapshot: &Path,
    docs_dir: &Path,
    out: &Path,
    html_out: &Path,
) -> Vec<PathBuf> {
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
        PathBuf::from("--html-out"),
        html_out.to_path_buf(),
    ]
}

/// Read and verify the pages the generator rendered for this record version (#1567).
///
/// Every artefact must carry a page whose bytes hash to the artefact's `document.sha256`: that
/// equality is what makes the served page the artefact the record says it is. The page path
/// must be the route's shape (`docs/standards/<id>.html`, i.e. `/design/docs/standards/…` under
/// the site), or the stored bytes would be unreachable. The index the generator also renders is
/// carried beside the artefacts; no record row names it.
fn rendered_pages(record: &[u8], dir: &Path) -> Result<Vec<record::record_page::NewPage>, String> {
    if !dir.is_dir() {
        return Err(format!(
            "the record's rendered pages are absent at {}; generate-standards must run with \
             --html-out",
            dir.display()
        ));
    }
    let document: Value = serde_json::from_slice(record)
        .map_err(|error| format!("the record's pages cannot be mapped: {error}"))?;
    let artefacts = document
        .get("artefacts")
        .and_then(Value::as_array)
        .ok_or_else(|| "the record carries no artefacts".to_owned())?;
    let mut pages = Vec::with_capacity(artefacts.len() + 1);
    for artefact in artefacts {
        let id = artefact
            .get("id")
            .and_then(Value::as_str)
            .ok_or_else(|| "an artefact carries no id".to_owned())?;
        let page = artefact
            .get("document")
            .and_then(Value::as_object)
            .ok_or_else(|| format!("the artefact {id} names no page"))?;
        let path = page
            .get("path")
            .and_then(Value::as_str)
            .ok_or_else(|| format!("the artefact {id}'s page names no path"))?;
        let expected = page
            .get("sha256")
            .and_then(Value::as_str)
            .ok_or_else(|| format!("the artefact {id}'s page names no sha256"))?;
        let route_path = format!("docs/standards/{id}.html");
        if path != route_path {
            return Err(format!(
                "the artefact {id}'s page path {path} is not the served route shape {route_path}"
            ));
        }
        let file = dir.join(format!("{id}.html"));
        let bytes = std::fs::read(&file).map_err(|error| {
            format!(
                "the rendered page {} could not be read: {error}",
                file.display()
            )
        })?;
        let actual = record::record_page::sha256_hex(&bytes);
        if actual != expected {
            return Err(format!(
                "the rendered page {path} hashes {actual}, not the record's {expected}"
            ));
        }
        pages.push(record::record_page::NewPage {
            path: path.to_owned(),
            bytes,
        });
    }
    let index = dir.join("index.html");
    if index.is_file() {
        let bytes = std::fs::read(&index).map_err(|error| {
            format!(
                "the rendered index {} could not be read: {error}",
                index.display()
            )
        })?;
        pages.push(record::record_page::NewPage {
            path: "docs/standards/index.html".to_owned(),
            bytes,
        });
    }
    Ok(pages)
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
        // Filled by `generate` from the pages the pipeline rendered (#1567); parsing alone
        // never invents pages.
        pages: Vec::new(),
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

    use crate::worker::tick_test_db as common;

    use conveyor_store::record;

    use super::{
        DEFAULT_RECORD_DOCS_DIR, docs_dir_from, parse_record, publish_record_args, rendered_pages,
        snapshot_command, validate_docs_dir,
    };

    /// CHILDENV.1 and the first half of CHILDENV.3 (#4732): the address is in the child's
    /// environment and in no argument; without one the inherited environment is left alone.
    #[test]
    fn the_configured_address_is_in_the_environment_and_in_no_argument() {
        const PASSWORD: &str = "made-up-pass";
        let address = format!("postgres://someone:{PASSWORD}@db.example:5432/records");
        let command = |url| {
            snapshot_command(
                Path::new("/bin/conveyor"),
                Path::new("/repo"),
                url,
                "acme",
                Path::new("/tmp/work"),
            )
        };

        let configured = command(Some(address.as_str()));
        for arg in configured.get_args() {
            let arg = arg.to_string_lossy();
            assert!(!arg.contains(PASSWORD), "an argument holds the password");
            assert!(!arg.contains("db.example"), "an argument holds the address");
        }
        assert!(
            configured
                .get_envs()
                .any(|(name, value)| name == "DATABASE_URL"
                    && value.is_some_and(|value| value == address.as_str())),
            "the child's environment carries the address"
        );

        let inherited = command(None);
        assert_eq!(
            inherited.get_envs().count(),
            0,
            "without a configured address the inherited environment is unchanged"
        );
        assert!(!inherited.get_args().any(|arg| arg == "--database-url"));
    }

    /// The rows come from the private snapshot; the pages from the shipped pack (#1479), and
    /// the record's own artefact pages render into the private `--html-out` dir (#1567).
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
        let pages = Path::new("/tmp/work/pages");
        let args = publish_record_args(root, snapshot, docs, out, pages);
        assert_eq!(args[0], root.join("scripts/publish-record.py"));
        assert_eq!(value(&args, "--root"), root);
        assert_eq!(value(&args, "--snapshot"), snapshot);
        assert_eq!(value(&args, "--outputs-dir"), docs);
        assert_eq!(value(&args, "--out"), out);
        assert_eq!(value(&args, "--html-out"), pages);
        assert_ne!(
            value(&args, "--outputs-dir"),
            Path::new("/tmp/work/docs"),
            "the private temp pages must never be the record's outputs dir"
        );
        assert_ne!(
            value(&args, "--html-out"),
            value(&args, "--outputs-dir"),
            "the record's rendered pages never overwrite the shipped pack"
        );
    }

    /// A temp directory holding the pages one pass rendered.
    fn pages_dir(label: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("{label}-{}", uuid::Uuid::now_v7().simple()));
        std::fs::create_dir_all(&dir).expect("the pages temp dir");
        dir
    }

    /// A record whose one artefact names the page under `dir`.
    fn record_with_page(id: &str, page_bytes: &[u8]) -> Vec<u8> {
        serde_json::json!({
            "schema": "design-standards/v1",
            "generated_at": "2026-12-02T09:30:00Z",
            "git_sha": "4c4e80b1b0b29e8a8f7c0f1b2c3d4e5f60718293",
            "artefacts": [{
                "id": id,
                "document": {
                    "path": format!("docs/standards/{id}.html"),
                    "sha256": record::record_page::sha256_hex(page_bytes),
                },
            }],
        })
        .to_string()
        .into_bytes()
    }

    /// P1.1's writer side: the page is collected at the record's own path and its bytes hash
    /// to `document.sha256`; a page that disagrees fails the pass.
    #[test]
    fn a_rendered_page_is_collected_only_when_it_matches_its_document() {
        let dir = pages_dir("record-worker-pages");
        let bytes = b"<!doctype html><title>std-x</title>";
        std::fs::write(dir.join("std-x.html"), bytes).expect("write the page");
        let record = record_with_page("std-x", bytes);

        let pages = rendered_pages(&record, &dir).expect("the matching page is collected");
        assert_eq!(pages.len(), 1);
        assert_eq!(pages[0].path, "docs/standards/std-x.html");
        assert_eq!(pages[0].bytes, bytes);

        // A page edited after the record was built is corruption, never a served artefact.
        std::fs::write(
            dir.join("std-x.html"),
            b"<!doctype html><title>tampered</title>",
        )
        .expect("rewrite the page");
        let error = rendered_pages(&record, &dir).expect_err("a mismatched page is refused");
        assert!(error.contains("not the record's"), "{error}");

        // A record naming a page the pass did not render is refused too.
        std::fs::remove_file(dir.join("std-x.html")).expect("remove the page");
        let error = rendered_pages(&record, &dir).expect_err("an absent page is refused");
        assert!(error.contains("could not be read"), "{error}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// record-pages-P1.2 (#1567): re-running the worker's page write for a version that is already stored
    /// changes no page row, and the stored hashes stay unchanged.
    #[tokio::test]
    async fn unchanged_version_is_idempotent() {
        use conveyor_store::begin_scoped;

        let db = common::TestDb::fresh().await;
        let tenant: conveyor_domain::TenantId = {
            let id: uuid::Uuid = sqlx::query_scalar(
                "INSERT INTO tenant (slug, name) VALUES ('worker-page', 'Worker page') \
                 RETURNING id",
            )
            .fetch_one(&db.super_pool)
            .await
            .expect("seed a tenant");
            conveyor_domain::TenantId::from_uuid(id).expect("non-nil")
        };
        let dir = pages_dir("record-worker-idempotent");
        let bytes = b"<!doctype html><title>std-idem</title>";
        std::fs::write(dir.join("std-idem.html"), bytes).expect("write the page");
        let record = record_with_page("std-idem", bytes);
        let version = 4;

        let first = rendered_pages(&record, &dir).expect("the first pass renders the page");
        let mut tx = begin_scoped(&db.runtime, tenant)
            .await
            .expect("scope the first write");
        let inserted = record::record_page::insert_pages_tx(&mut tx, tenant, version, &first)
            .await
            .expect("store the first pass");
        tx.commit().await.expect("commit");
        assert_eq!(inserted, 1);

        let before: Vec<(String, String, Vec<u8>, chrono::DateTime<chrono::Utc>)> = sqlx::query_as(
            "SELECT path, sha256, content, created_at FROM record_page \
                 WHERE tenant_id = $1 ORDER BY path",
        )
        .bind(tenant.as_uuid())
        .fetch_all(&db.super_pool)
        .await
        .expect("the stored rows");

        // The worker runs again for the same, unchanged version.
        let second = rendered_pages(&record, &dir).expect("the second pass renders the page");
        let mut tx = begin_scoped(&db.runtime, tenant)
            .await
            .expect("scope the second write");
        let rewritten = record::record_page::insert_pages_tx(&mut tx, tenant, version, &second)
            .await
            .expect("re-run the page write");
        tx.commit().await.expect("commit");
        assert_eq!(rewritten, 0, "an unchanged version rewrites no page row");

        let after: Vec<(String, String, Vec<u8>, chrono::DateTime<chrono::Utc>)> = sqlx::query_as(
            "SELECT path, sha256, content, created_at FROM record_page \
                 WHERE tenant_id = $1 ORDER BY path",
        )
        .bind(tenant.as_uuid())
        .fetch_all(&db.super_pool)
        .await
        .expect("the stored rows");
        assert_eq!(
            after, before,
            "no page row changes and the hashes are unchanged"
        );
        let _ = std::fs::remove_dir_all(&dir);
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
