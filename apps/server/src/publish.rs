#![forbid(unsafe_code)]
//! `publish.design` — build the public pack and open a pack PR.
//!
//! **The job stops before its first step (#4737)**: a new pack is compared with the published one
//! and scanned in `docs/design/scripts/push-pack-data.sh`, and this route has no such check. Its
//! result names that step.
//!
//! The job is the console button's worker half. It:
//!
//! 1. reads the target `repository` row and opens its sealed token (never logged);
//! 2. builds the data snapshot and the publishable output pages into a temp directory, using the
//!    same [`crate::snapshot`] and [`crate::publish_outputs`] code as the manual publisher;
//! 3. overlays those files on the pack the deployed image serves (`/srv/site/design`);
//! 4. commits the delta to one `publish/design-*` branch and opens a PR — the pack lands under
//!    `docs/design/` in this repository, the tree the app image serves;
//! 5. records the PR URL on the job row (`payload.result`) and appends `publish.completed`.
//!
//! **It never merges.** The PR is the human gate. **It adopts a PR an earlier attempt opened**:
//! before creating a branch or PR it lists the repository's open pull requests and adopts the one
//! whose body carries this publish's snapshot sha, so the job's retries (#1158) and re-runs never
//! produce a second pack PR.

use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};

use chrono::Utc;
use conveyor_actions::integrations::github::{
    GitHub, GitHubError, PullSummary, RepoRef, TreeChange, TreeEntry, git_blob_sha,
};
use conveyor_actions::sources::IntegrationSources;
use conveyor_store as store;
use conveyor_store::TenantId;
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

use crate::publish_outputs;
use crate::snapshot::{self, SnapshotArgs};
use crate::worker::JobFailure;

/// The job kind the action enqueues (one spelling, shared with the action).
pub const KIND: &str = conveyor_actions::publish::PUBLISH_KIND;

/// Remove the temp tree however the job ends.
struct TempDir(PathBuf);

impl TempDir {
    fn new() -> std::io::Result<Self> {
        let path =
            std::env::temp_dir().join(format!("conveyor-publish-{}", Uuid::now_v7().simple()));
        std::fs::create_dir_all(path.join("data"))?;
        std::fs::create_dir_all(path.join("docs"))?;
        Ok(Self(path))
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Refuse to write a pack that did not pass the check of `push-pack-data.sh`. Retrying cannot help.
fn require_publication_check() -> Result<(), JobFailure> {
    Err(JobFailure::permanent(conveyor_actions::publish::NO_CHECK))
}

/// Run one publish job. `payload.dedupe_key` names the live job row to record the result on.
pub async fn run(pool: &PgPool, tenant: TenantId, payload: &Value) -> Result<(), JobFailure> {
    require_publication_check()?;
    let repository_id = payload
        .get("repository_id")
        .and_then(Value::as_str)
        .and_then(|raw| Uuid::parse_str(raw).ok())
        .ok_or_else(|| JobFailure::permanent("publish.design needs a repository_id"))?;
    let dedupe = payload
        .get("dedupe_key")
        .and_then(Value::as_str)
        .ok_or_else(|| JobFailure::permanent("publish.design needs a dedupe_key"))?;
    let tenant_slug = match payload.get("tenant_slug").and_then(Value::as_str) {
        Some(slug) => slug.to_owned(),
        None => store::tenants::slug_by_id(pool, tenant.as_uuid())
            .await
            .map_err(|error| JobFailure::retryable(format!("database: {error}")))?
            .ok_or_else(|| JobFailure::permanent("the tenant has no slug"))?,
    };

    // Read the target and open its token inside one scoped transaction. The plaintext exists only
    // in this process; it is never logged and never written to the job row.
    let mut tx = store::begin_scoped(pool, tenant)
        .await
        .map_err(|error| JobFailure::retryable(format!("database: {error}")))?;
    let job = store::jobs::by_dedupe(&mut tx, tenant, KIND, dedupe)
        .await
        .map_err(|error| JobFailure::retryable(format!("database: {error}")))?
        .into_iter()
        .next()
        .ok_or_else(|| JobFailure::permanent("publish.design found no live job row"))?;
    let repository = store::repository::get_repository_tx(&mut tx, tenant, repository_id)
        .await
        .map_err(|error| JobFailure::retryable(format!("database: {error}")))?
        .ok_or_else(|| JobFailure::permanent("the publish repository no longer exists"))?;
    let secret_id = repository
        .credential_secret_id
        .ok_or_else(|| JobFailure::permanent("the publish repository has no credential secret"))?;
    let token = store::secret::open_tx(&mut tx, tenant, secret_id)
        .await
        .map_err(|error| {
            JobFailure::permanent(format!("the publish credential cannot be opened: {error}"))
        })?;
    tx.rollback()
        .await
        .map_err(|error| JobFailure::retryable(format!("database: {error}")))?;
    let token = String::from_utf8(token)
        .map_err(|_| JobFailure::permanent("the publish credential is not a UTF-8 token"))?
        .trim()
        .to_owned();
    let repo = RepoRef::parse(&repository.url).ok_or_else(|| {
        JobFailure::permanent("the publish repository URL is not a GitHub repository")
    })?;
    let branch_base = repository.default_branch.clone();

    let temp = TempDir::new()
        .map_err(|error| JobFailure::permanent(format!("could not create a temp dir: {error}")))?;
    let web_root = std::env::var("CONVEYOR_WEB_ROOT")
        .ok()
        .filter(|value| !value.trim().is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("/srv/site"));
    let pack_root = web_root.join("design");
    if !pack_root.is_dir() {
        return Err(JobFailure::permanent(format!(
            "the pack root {} is not present in this image; set CONVEYOR_WEB_ROOT",
            pack_root.display()
        )));
    }
    // The issue registry is optional like the rework register: a pack that carries one
    // re-publishes it, a pack without one publishes an empty registry. The committed
    // committed issue registry was retired in conveyor#4369 (the app reads GitHub live).
    let issues = pack_root.join("data/issues.json");
    // The rework register is optional: the snapshot attaches the image's register only when it is
    // of the same commit and time, and otherwise publishes none. Its absence is honest, never a
    // job failure: the pack build derives the register of the published rows.
    let conformance = pack_root.join("data/rework.json");
    let conformance = conformance.is_file().then_some(conformance);
    // #1158: the pack is deterministic — `generated_at` is the newest published document's
    // `updated_at`, never the wall clock (crates/pack/src/live.rs). The worker used to override
    // it with `now()`, which changed every one of the ~1440 output pages on every publish,
    // forced a full re-upload (10–25 minutes) and made each pack PR a 1440-file diff. The report
    // carries the derived value; it feeds the PR body and the job result.
    let report = snapshot::run_with_pool(
        pool,
        SnapshotArgs {
            tenant: tenant_slug,
            out: temp.0.join("data"),
            outputs_dir: Some(temp.0.join("docs")),
            generated_at: None,
            issues,
            conformance,
            feedback_url: snapshot::DEFAULT_FEEDBACK_URL.to_owned(),
            database_url: None,
            git_sha: std::env::var("CONVEYOR_GIT_SHA").ok(),
            manifest_only: false,
            build_time: std::env::var("CONVEYOR_BUILD_TIME").ok(),
        },
    )
    .await
    .map_err(|error| match error {
        snapshot::SnapshotError::Database(_)
        | snapshot::SnapshotError::PublishOutputs(
            publish_outputs::PublishOutputsError::Database(_),
        ) => JobFailure::retryable(format!("snapshot: {error}")),
        other => JobFailure::permanent(format!("snapshot: {other}")),
    })?;

    let files = collect_pack(&temp.0)
        .map_err(|error| JobFailure::permanent(format!("collecting the pack: {error}")))?;
    let api = IntegrationSources::from_env().github_api_base;
    let github = github_client(&token, &api, &repository).map_err(|error| {
        JobFailure::permanent(format!("the GitHub client is not configured: {error}"))
    })?;
    let outcome = publish(
        &github,
        &repo,
        &branch_base,
        &files,
        &report.generated_at,
        &report.manifest_sha256,
        report.outputs,
    )
    .await
    .map_err(|error| {
        if error.retryable() {
            JobFailure::retryable(format!("GitHub: {error}"))
        } else {
            JobFailure::permanent(format!("GitHub: {error}"))
        }
    })?;

    let result = json!({
        "pr_url": outcome.pr_url,
        "pr_number": outcome.pr_number,
        "branch": outcome.branch,
        "files": outcome.files,
        "generated_at": report.generated_at,
        "snapshot_sha256": report.manifest_sha256,
        "outputs": report.outputs,
    });
    store::jobs::record_result(pool, tenant, job.id, result.clone())
        .await
        .map_err(|error| {
            let url = outcome
                .pr_url
                .as_deref()
                .map(|url| format!(" (the PR is open at {url})"))
                .unwrap_or_default();
            JobFailure::permanent(format!(
                "the publish finished but its result could not be recorded{url}: {error}"
            ))
        })?;
    append_event(
        pool,
        tenant,
        job.id,
        if outcome.pr_url.is_some() {
            "publish.completed"
        } else {
            "publish.unchanged"
        },
        result,
    )
    .await;
    Ok(())
}

/// The publish outcome.
#[derive(Clone, Debug, Default)]
struct Outcome {
    pr_url: Option<String>,
    pr_number: Option<u64>,
    branch: String,
    files: usize,
}

/// The client for the target repository's sealed credential: a raw token, or the JSON App
/// credential checked against the row's `installation_ref`.
fn github_client(
    credential: &str,
    api: &str,
    repository: &store::repository::RepositoryRecord,
) -> Result<GitHub, GitHubError> {
    GitHub::with_credential(credential, api, repository.installation_ref.as_deref())
}

/// The DCO trailer the public repository's `dco` job requires on every non-merge commit. The
/// GitHub commit API attributes the commit to the sealed token's user, so the trailer names the
/// same identity; the noreply address is the one GitHub exposes without a public email.
fn sign_off(login: &str, id: u64) -> String {
    format!("Signed-off-by: {login} <{id}+{login}@users.noreply.github.com>")
}

/// The attempts a retryable GitHub fault is given before the call fails (#1158).
const GITHUB_ATTEMPTS: u32 = 3;

/// Run a GitHub call, retrying a transport or 5xx fault with bounded backoff (#1158).
///
/// The publish makes ~1440 upload calls; one transient 502 in that run used to waste the whole
/// 14-minute upload and dead-letter the job. A permanent fault (401/404/422) is returned at once —
/// retrying it changes nothing.
async fn with_retry<T, F, Fut>(label: &'static str, mut call: F) -> Result<T, GitHubError>
where
    F: FnMut() -> Fut,
    Fut: std::future::Future<Output = Result<T, GitHubError>>,
{
    let mut attempt = 1;
    loop {
        match call().await {
            Ok(value) => return Ok(value),
            Err(error) if error.retryable() && attempt < GITHUB_ATTEMPTS => {
                tracing::warn!(label, attempt, %error, "publish: retrying a GitHub fault");
                tokio::time::sleep(std::time::Duration::from_secs(1u64 << (attempt - 1))).await;
                attempt += 1;
            }
            Err(error) => return Err(error),
        }
    }
}

/// True when a PR body carries this publish's snapshot sha (#1158).
fn names_snapshot(body: Option<&str>, manifest_sha: &str) -> bool {
    body.is_some_and(|body| body.contains(&format!("snapshot payload: `{manifest_sha}`")))
}

/// The open PR an earlier attempt of this publish opened, if any (#1158).
fn adopted(pulls: Vec<PullSummary>, manifest_sha: &str) -> Option<PullSummary> {
    pulls
        .into_iter()
        .find(|pull| names_snapshot(pull.body.as_deref(), manifest_sha))
}

/// Commit the delta and open the PR (or report that the pack is unchanged).
async fn publish(
    github: &GitHub,
    repo: &RepoRef,
    branch_base: &str,
    files: &BTreeMap<String, Vec<u8>>,
    generated_at: &str,
    manifest_sha: &str,
    outputs: usize,
) -> Result<Outcome, GitHubError> {
    // #1158: adopt the PR an earlier attempt opened before uploading the pack again. A job retry
    // (a lease expiry or a GitHub fault) must never produce a second pack PR.
    let open = with_retry("open pulls", || github.list_pulls(repo)).await?;
    if let Some(pull) = adopted(open, manifest_sha) {
        tracing::info!(pr = %pull.html_url, "publish: adopting the pack PR an earlier attempt opened");
        return Ok(Outcome {
            pr_url: Some(pull.html_url),
            pr_number: Some(pull.number),
            branch: pull.head.ref_name,
            files: 0,
        });
    }
    let head = with_retry("branch head", || github.branch_head(repo, branch_base)).await?;
    let base_tree = with_retry("commit tree", || github.commit_tree(repo, &head)).await?;
    let remote = with_retry("tree", || github.tree(repo, &base_tree)).await?;
    let targets = targets(files);

    let remote_by_path: HashMap<&str, &str> = remote
        .iter()
        .map(|entry| (entry.path.as_str(), entry.sha.as_str()))
        .collect();
    let mut blobs: HashMap<String, String> = remote
        .iter()
        .map(|entry| (entry.sha.clone(), entry.sha.clone()))
        .collect();
    let mut changes: Vec<TreeChange> = Vec::new();
    for (path, bytes) in &targets {
        let git_sha = git_blob_sha(bytes);
        if remote_by_path.get(path.as_str()) == Some(&git_sha.as_str()) {
            continue; // already byte-identical on the branch
        }
        let blob_sha = match blobs.get(&git_sha) {
            Some(sha) => sha.clone(),
            None => {
                // #1158: name the file on failure — the repeated 502s died at the same point in
                // the upload and left no record of which blob was in flight.
                let sha = match with_retry("blob", || github.create_blob(repo, bytes)).await {
                    Ok(sha) => sha,
                    Err(error) => {
                        tracing::error!(
                            path = %path,
                            size = bytes.len(),
                            %error,
                            "publish: the blob upload failed"
                        );
                        return Err(error);
                    }
                };
                blobs.insert(git_sha, sha.clone());
                sha
            }
        };
        changes.push(TreeChange {
            path: path.clone(),
            sha: Some(blob_sha),
        });
    }
    changes.extend(deletions(&remote, &targets));
    if changes.is_empty() {
        return Ok(Outcome {
            branch: String::new(),
            files: 0,
            ..Outcome::default()
        });
    }
    let tree = with_retry("tree create", || {
        github.create_tree(repo, &base_tree, &changes)
    })
    .await?;
    // #400: the generated PR is born red without this. The dco job greps every non-merge commit
    // for `^Signed-off-by: .+ <[^<>@ ]+@[^<> ]+>$`; the API-made commit carried none.
    let (login, id) = with_retry("user", || github.user_identity()).await?;
    let message = format!(
        "design: publish the programme snapshot\n\nsnapshot: {manifest_sha}\ngenerated: {generated_at}\noutputs: {outputs}\nfiles: {}\n\n{}",
        changes.len(),
        sign_off(&login, id)
    );
    let commit = with_retry("commit", || {
        github.create_commit(repo, &message, &tree, std::slice::from_ref(&head))
    })
    .await?;
    let branch = format!(
        "publish/design-{}-{}",
        Utc::now().format("%Y%m%d-%H%M%S"),
        &Uuid::now_v7().simple().to_string()[..8]
    );
    with_retry("ref", || github.create_ref(repo, &branch, &commit)).await?;
    let body = format!(
        "Automated publish from the conveyor console.\n\n\
         - snapshot payload: `{manifest_sha}`\n\
         - generated: {generated_at}\n\
         - platform outputs: {outputs}\n\
         - files changed: {}\n\n\
         Merge to deploy the public design site. The pack is generated from the platform's rows; \
         no hand edits.\n",
        changes.len()
    );
    tracing::info!(branch = %branch, files = changes.len(), "publish: opening the pack PR");
    let pull = with_retry("pull", || {
        github.open_pull(
            repo,
            "design: publish the programme snapshot",
            &body,
            &branch,
            branch_base,
        )
    })
    .await?;
    Ok(Outcome {
        pr_url: Some(pull.html_url),
        pr_number: Some(pull.number),
        branch,
        files: changes.len(),
    })
}

/// Every repository path a pack file must occupy.
///
/// The pack lives in this repository under `docs/design/` — the same tree the app image copies
/// and serves at `/design` (data, standards pages and output pages; `crates/api/src/web.rs`).
fn targets(files: &BTreeMap<String, Vec<u8>>) -> BTreeMap<String, Vec<u8>> {
    files
        .iter()
        .map(|(rel, bytes)| (format!("docs/design/{rel}"), bytes.clone()))
        .collect()
}

/// The generated files the publisher owns: the snapshot's data files and the published output
/// pages. Everything else under `docs/design/` is hand-authored (documents, decisions, scripts,
/// the issue registry) and a publish never deletes it.
///
/// `conformance.json` and `conformance.md` are deliberately absent: only
/// `scripts/publish-data.sh` writes them, so the app publisher must never delete them.
const GENERATED_DATA: [&str; 18] = [
    "programme.json",
    "organisation.json",
    "config.json",
    "work.json",
    "msp.json",
    "architecture.json",
    "compliance.json",
    "artefacts.json",
    "ops.json",
    "measure.json",
    "secrets.json",
    "evidence.json",
    "feedback.json",
    "rework.json",
    "register.json",
    "register.js",
    "snapshot.js",
    "manifest.json",
];

/// True when a repository path is a file the publisher generates and may therefore delete when
/// a later pack no longer contains it.
fn is_generated_path(path: &str) -> bool {
    if let Some(rest) = path.strip_prefix("docs/design/data/") {
        return GENERATED_DATA.contains(&rest);
    }
    if let Some(rest) = path.strip_prefix("docs/design/docs/") {
        return rest == "outputs.js" || rest.starts_with("output-");
    }
    false
}

/// Stale generated files under `docs/design/` that the new pack no longer contains.
fn deletions(remote: &[TreeEntry], targets: &BTreeMap<String, Vec<u8>>) -> Vec<TreeChange> {
    remote
        .iter()
        .filter(|entry| is_generated_path(&entry.path) && !targets.contains_key(&entry.path))
        .map(|entry| TreeChange {
            path: entry.path.clone(),
            sha: None,
        })
        .collect()
}

/// The full pack the image serves plus the generated data and output pages.
///
/// The generated files the publisher owns: the snapshot's data files plus the published output
/// pages and index. Everything else under `docs/design/` is hand-authored and comes from the
/// target branch, never from the deployed image: the image can be older than main, and committing
/// its copy silently reverts main (#477 — measured as a 9-line drift in `actions_invoked[*].line`
/// on a publish PR, because the image's data files were older than main's).
fn collect_pack(temp: &Path) -> std::io::Result<BTreeMap<String, Vec<u8>>> {
    let mut files = BTreeMap::new();
    collect_flat(&temp.join("data"), "data", &mut files)?;
    collect_flat(&temp.join("docs"), "docs", &mut files)?;
    Ok(files)
}

fn collect_flat(
    root: &Path,
    prefix: &str,
    out: &mut BTreeMap<String, Vec<u8>>,
) -> std::io::Result<()> {
    for entry in std::fs::read_dir(root)? {
        let entry = entry?;
        let name = entry.file_name().to_string_lossy().into_owned();
        if name.starts_with('.') {
            continue;
        }
        let path = entry.path();
        if path.is_file() {
            out.insert(format!("{prefix}/{name}"), std::fs::read(&path)?);
        }
    }
    Ok(())
}

/// Append one publish event — and, when the publish changed the pack, advance the served record
/// version — in ONE transaction. A failure is logged, never allowed to undo an opened PR.
async fn append_event(
    pool: &PgPool,
    tenant: TenantId,
    job_id: Uuid,
    event_type: &'static str,
    payload: Value,
) {
    let result: Result<(), String> = async {
        let mut tx = store::begin_scoped(pool, tenant)
            .await
            .map_err(|error| error.to_string())?;
        let event = store::NewEvent {
            topic: format!("publish:{job_id}"),
            event_type: event_type.to_owned(),
            aggregate_type: "publish".to_owned(),
            aggregate_id: job_id,
            payload,
            correlation_id: None,
            causation_id: None,
        };
        store::outbox::append(&mut tx, tenant, &event)
            .await
            .map_err(|error| error.to_string())?;
        // #1212: a completed publish wrote a new pack, so the served record's version advances in
        // the same transaction as the completion event. An unchanged pack announced nothing.
        if event_type == "publish.completed" {
            store::record::bump_tx(&mut tx, tenant)
                .await
                .map_err(|error| error.to_string())?;
        }
        tx.commit().await.map_err(|error| error.to_string())
    }
    .await;
    if let Err(error) = result {
        tracing::warn!(%error, job = %job_id, event = event_type, "append publish event");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use conveyor_actions::integrations::github::PullHead;

    fn entry(path: &str) -> TreeEntry {
        TreeEntry {
            path: path.to_owned(),
            sha: "0123456789012345678901234567890123456789".to_owned(),
        }
    }

    /// `@verify=PACKGUARD.11`: the job ends before it opens a database connection, so before it can
    /// open the credential or write to the repository.
    #[tokio::test]
    async fn the_job_writes_nothing_without_the_check() {
        let pool = sqlx::postgres::PgPoolOptions::new()
            .connect_lazy("postgres://nobody@127.0.0.1:1/none")
            .expect("a lazy pool opens no connection");
        let payload = json!({
            "repository_id": Uuid::now_v7(),
            "dedupe_key": "repo:example",
            "tenant_slug": "example",
        });
        let tenant = TenantId::from_uuid(Uuid::now_v7()).expect("a tenant id");
        let failure = run(&pool, tenant, &payload)
            .await
            .expect_err("a publication without the check is refused");
        assert!(
            failure.permanent,
            "a retry cannot help: {}",
            failure.message
        );
        assert!(failure.message.starts_with("Nothing was published."));
        assert!(
            failure
                .message
                .contains("docs/design/scripts/push-pack-data.sh")
        );
        assert_eq!(pool.size(), 0, "the job opened a connection");
    }

    #[test]
    fn pack_files_land_under_docs_design() {
        let mut files = BTreeMap::new();
        files.insert("data/programme.json".to_owned(), b"x".to_vec());
        let targets = targets(&files);
        assert!(targets.contains_key("docs/design/data/programme.json"));
        assert!(
            !targets
                .keys()
                .any(|path| path.starts_with("design/") || path.starts_with("dist/")),
            "the retired repo layout must not be written"
        );
    }

    #[test]
    fn generated_data_includes_the_pack_outputs_but_not_the_script_written_conformance() {
        for name in [
            "architecture.json",
            "compliance.json",
            "ops.json",
            "rework.json",
        ] {
            assert!(
                GENERATED_DATA.contains(&name),
                "{name} is written by the pack and must be deletable when a later pack omits it"
            );
        }
        for name in ["conformance.json", "conformance.md"] {
            assert!(
                !GENERATED_DATA.contains(&name),
                "{name} is written by publish-data.sh alone; the app publisher must never delete it"
            );
        }
    }

    #[test]
    fn stale_generated_pages_are_deleted_and_hand_authored_files_are_not() {
        let mut files = BTreeMap::new();
        files.insert("docs/output-new.html".to_owned(), b"x".to_vec());
        let targets = targets(&files);
        let remote = vec![
            entry("docs/design/docs/output-new.html"),
            entry("docs/design/docs/output-old.html"),
            entry("docs/design/docs/outputs.js"),
            entry("docs/design/data/snapshot.js"),
            entry("docs/design/data/architecture.json"),
            entry("docs/design/data/ops.json"),
            entry("docs/design/data/rework.json"),
            entry("docs/design/data/conformance.json"),
            entry("docs/design/data/conformance.md"),
            entry("docs/design/data/coverage.json"),
            entry("docs/design/docs/documents.js"),
            entry("docs/design/README.md"),
            entry("docs/design/scripts/publish-standards.sh"),
            entry("docs/design/data/actions.json"),
            entry("docs/evidence/keep.md"),
            entry("README.md"),
        ];
        let deletes: Vec<String> = deletions(&remote, &targets)
            .into_iter()
            .map(|change| change.path)
            .collect();
        assert!(!deletes.contains(&"docs/design/docs/output-new.html".to_owned()));
        assert!(deletes.contains(&"docs/design/docs/output-old.html".to_owned()));
        assert!(deletes.contains(&"docs/design/docs/outputs.js".to_owned()));
        assert!(deletes.contains(&"docs/design/data/snapshot.js".to_owned()));
        assert!(deletes.contains(&"docs/design/data/architecture.json".to_owned()));
        assert!(
            deletes.contains(&"docs/design/data/ops.json".to_owned()),
            "ops.json is pack-written and deletable when a later pack omits it"
        );
        assert!(
            deletes.contains(&"docs/design/data/rework.json".to_owned()),
            "a pack without --conformance publishes no rework register, so a stale one is deleted"
        );
        for keep in [
            "docs/design/data/conformance.json",
            "docs/design/data/conformance.md",
            "docs/design/data/coverage.json",
            "docs/design/docs/documents.js",
            "docs/design/README.md",
            "docs/design/scripts/publish-standards.sh",
            "docs/design/data/actions.json",
            "docs/evidence/keep.md",
            "README.md",
        ] {
            assert!(
                !deletes.contains(&keep.to_owned()),
                "{keep} is hand-authored and must not be deleted"
            );
        }
    }

    #[test]
    fn a_publish_commit_is_signed_off_for_the_token_user() {
        let line = sign_off("georgiedekker", 11147883);
        assert_eq!(
            line,
            "Signed-off-by: georgiedekker <11147883+georgiedekker@users.noreply.github.com>"
        );
        // The dco job's shape: `^Signed-off-by: .+ <[^<>@ ]+@[^<> ]+>$`. No spaces in the
        // address, angle brackets exactly around it.
        let address = line
            .strip_prefix("Signed-off-by: ")
            .and_then(|rest| rest.split_once('<'))
            .map(|(_, address)| address)
            .expect("a name and an address");
        assert!(address.ends_with('>'), "{line}");
        assert!(!address.contains(' '), "{line}");
        assert!(address.contains('@'), "{line}");
    }

    #[test]
    fn a_publish_commits_only_the_generated_files() {
        let temp = TempDir::new().expect("temp dir");
        std::fs::create_dir_all(temp.0.join("data")).expect("data dir");
        std::fs::write(temp.0.join("data/snapshot.js"), b"snapshot").expect("write data");
        std::fs::create_dir_all(temp.0.join("docs")).expect("docs dir");
        std::fs::write(temp.0.join("docs/output-1.html"), b"page").expect("write page");

        let files = collect_pack(&temp.0).expect("collect");
        let paths: Vec<&str> = files.keys().map(String::as_str).collect();
        assert_eq!(paths, ["data/snapshot.js", "docs/output-1.html"]);
    }

    fn pull(number: u64, sha: &str) -> PullSummary {
        PullSummary {
            number,
            html_url: format!("https://example.test/{number}"),
            body: Some(format!(
                "Automated publish from the conveyor console.\n\n- snapshot payload: `{sha}`\n"
            )),
            labels: Vec::new(),
            head: PullHead {
                ref_name: format!("publish/design-{number}"),
                sha: format!("{number:040x}"),
                label: String::new(),
            },
            base: PullHead::default(),
        }
    }

    #[test]
    fn the_snapshot_line_matches_only_its_sha() {
        let body = "- snapshot payload: `abc123`\n- generated: 2026-12-01T00:00:00Z";
        assert!(names_snapshot(Some(body), "abc123"));
        assert!(!names_snapshot(Some(body), "def456"));
        assert!(!names_snapshot(None, "abc123"));
    }

    #[test]
    fn the_adoption_picks_the_matching_pull() {
        let found = adopted(vec![pull(1, "aaa"), pull(2, "bbb")], "bbb").expect("the match");
        assert_eq!(found.number, 2);
        assert_eq!(found.head.ref_name, "publish/design-2");
        assert!(adopted(vec![pull(1, "aaa")], "zzz").is_none());
    }

    #[tokio::test]
    async fn a_retryable_fault_is_retried() {
        let mut calls = 0u32;
        let out: Result<u32, GitHubError> = with_retry("test", || {
            let n = calls;
            calls += 1;
            async move {
                if n < 2 {
                    Err(GitHubError::Transport("a transient fault".to_owned()))
                } else {
                    Ok(7)
                }
            }
        })
        .await;
        assert_eq!(out.expect("the third call succeeds"), 7);
        assert_eq!(calls, 3);
    }

    #[tokio::test]
    async fn a_permanent_fault_is_not_retried() {
        let mut calls = 0u32;
        let out: Result<u32, GitHubError> = with_retry("test", || {
            calls += 1;
            async {
                Err(GitHubError::Validation {
                    status: 422,
                    body: "rejected".to_owned(),
                })
            }
        })
        .await;
        assert!(out.is_err());
        assert_eq!(calls, 1);
    }

    /// P3.1/P3.3 (#1158): an attempt that finds its PR already open records it and uploads,
    /// commits and opens nothing — the request log is exactly the one lookup.
    #[tokio::test]
    async fn an_adopted_publish_creates_nothing() {
        use std::sync::{Arc, Mutex};

        let seen = Arc::new(Mutex::new(Vec::<String>::new()));
        let log = Arc::clone(&seen);
        let app = axum::Router::new().fallback(move |request: axum::extract::Request| {
            let log = Arc::clone(&log);
            async move {
                let method = request.method().as_str().to_owned();
                let path = request.uri().path().to_owned();
                log.lock().expect("log").push(format!("{method} {path}"));
                use axum::response::IntoResponse as _;
                if method == "GET" && path == "/repos/o/r/pulls" {
                    axum::Json(serde_json::json!([{
                        "number": 7,
                        "html_url": "https://example.test/pull/7",
                        "body": "- snapshot payload: `abc`",
                        "head": {"ref": "publish/design-7"}
                    }]))
                    .into_response()
                } else {
                    (axum::http::StatusCode::INTERNAL_SERVER_ERROR, "unexpected").into_response()
                }
            }
        });
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind the stub");
        let addr = listener.local_addr().expect("stub address");
        tokio::spawn(async move {
            axum::serve(listener, app).await.expect("serve the stub");
        });

        let github = GitHub::with_api("token", &format!("http://{addr}")).expect("the stub client");
        let repo = RepoRef::parse("https://github.com/o/r").expect("the repo");
        let files = BTreeMap::new();
        let outcome = publish(
            &github,
            &repo,
            "main",
            &files,
            "2026-12-01T00:00:00Z",
            "abc",
            0,
        )
        .await
        .expect("the adopt path");

        assert_eq!(
            outcome.pr_url.as_deref(),
            Some("https://example.test/pull/7")
        );
        assert_eq!(outcome.pr_number, Some(7));
        assert_eq!(outcome.branch, "publish/design-7");
        assert_eq!(outcome.files, 0);
        assert_eq!(
            *seen.lock().expect("the request log"),
            ["GET /repos/o/r/pulls"]
        );
    }

    /// A sealed App credential mints an installation token for the publish; neither the JSON nor
    /// the key reaches the wire, and another installation is refused.
    #[tokio::test]
    async fn an_app_credential_publishes_with_a_minted_token() {
        use std::sync::{Arc, Mutex};

        // An ephemeral key: no key material is committed.
        let generated = std::process::Command::new("openssl")
            .args(["genpkey", "-algorithm", "RSA", "-pkeyopt"])
            .arg("rsa_keygen_bits:2048")
            .stderr(std::process::Stdio::null())
            .output()
            .expect("openssl genpkey");
        assert!(generated.status.success(), "openssl genpkey failed");
        let key = String::from_utf8(generated.stdout).expect("PEM is UTF-8");
        let key_line = key.lines().nth(1).expect("a key body line").to_owned();
        let credential = serde_json::json!({
            "app_id": 1,
            "installation_id": 22,
            "private_key_pem": key,
        })
        .to_string();

        // `(method and path, authorization, every header value plus the body)`.
        let seen = Arc::new(Mutex::new(Vec::<(String, String, String)>::new()));
        let log = Arc::clone(&seen);
        let app = axum::Router::new().fallback(move |request: axum::extract::Request| {
            let log = Arc::clone(&log);
            async move {
                use axum::response::IntoResponse as _;
                let line = format!("{} {}", request.method(), request.uri().path());
                let text = |value: &axum::http::HeaderValue| {
                    String::from_utf8_lossy(value.as_bytes()).into_owned()
                };
                let authorization = request
                    .headers()
                    .get("authorization")
                    .map(text)
                    .unwrap_or_default();
                let mut wire: String = request.headers().values().map(text).collect();
                let body = axum::body::to_bytes(request.into_body(), usize::MAX)
                    .await
                    .unwrap_or_default();
                wire.push_str(&String::from_utf8_lossy(&body));
                log.lock()
                    .expect("log")
                    .push((line.clone(), authorization, wire));
                match line.as_str() {
                    "POST /app/installations/22/access_tokens" => {
                        axum::Json(serde_json::json!({"token": "ghs_minted"})).into_response()
                    }
                    "GET /repos/o/r/pulls" => axum::Json(serde_json::json!([{
                        "number": 7,
                        "html_url": "https://example.test/pull/7",
                        "body": "- snapshot payload: `abc`",
                        "head": {"ref": "publish/design-7"}
                    }]))
                    .into_response(),
                    _ => (axum::http::StatusCode::INTERNAL_SERVER_ERROR, "unexpected")
                        .into_response(),
                }
            }
        });
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind the stub");
        let api = format!("http://{}", listener.local_addr().expect("stub address"));
        tokio::spawn(async move {
            axum::serve(listener, app).await.expect("serve the stub");
        });

        let mut repository = store::repository::RepositoryRecord {
            id: Uuid::now_v7(),
            provider: "github".to_owned(),
            url: "https://github.com/o/r".to_owned(),
            default_branch: "main".to_owned(),
            installation_ref: Some("999".to_owned()),
            credential_secret_id: None,
            version: conveyor_domain::Version::INITIAL,
            created_at: Utc::now(),
            updated_at: Utc::now(),
        };
        let error = github_client(&credential, &api, &repository).expect_err("the mismatch");
        assert!(matches!(error, GitHubError::Credential(_)));
        assert!(!format!("{error} {error:?}").contains(&key_line));

        repository.installation_ref = Some("22".to_owned());
        let github = github_client(&credential, &api, &repository).expect("the App client");
        let repo = RepoRef::parse(&repository.url).expect("the repo");
        let outcome = publish(
            &github,
            &repo,
            "main",
            &BTreeMap::new(),
            "2026-12-01T00:00:00Z",
            "abc",
            0,
        )
        .await
        .expect("the adopt path");
        assert_eq!(outcome.pr_number, Some(7));

        let calls = seen.lock().expect("the request log").clone();
        assert_eq!(calls.len(), 2, "one mint, one read");
        assert_eq!(calls[0].0, "POST /app/installations/22/access_tokens");
        assert_eq!(calls[1].0, "GET /repos/o/r/pulls");
        assert_eq!(calls[1].1, "Bearer ghs_minted");
        for (line, _, wire) in &calls {
            assert!(
                !wire.contains("private_key_pem") && !wire.contains(&key_line),
                "{line} carried the App credential"
            );
        }
    }

    /// P3.2 (#1158): with no open pack PR the publish creates one — and only one.
    #[tokio::test]
    async fn a_publish_with_no_prior_pull_opens_one() {
        use std::sync::{Arc, Mutex};

        let seen = Arc::new(Mutex::new(Vec::<String>::new()));
        let log = Arc::clone(&seen);
        let app = axum::Router::new().fallback(move |request: axum::extract::Request| {
            let log = Arc::clone(&log);
            async move {
                use axum::response::IntoResponse as _;
                let method = request.method().as_str().to_owned();
                let path = request.uri().path().to_owned();
                log.lock().expect("log").push(format!("{method} {path}"));
                let value = match (method.as_str(), path.as_str()) {
                    ("GET", "/repos/o/r/pulls") => serde_json::json!([]),
                    ("GET", "/repos/o/r/git/ref/heads/main") => {
                        serde_json::json!({"object": {"sha": "base"}})
                    }
                    ("GET", "/repos/o/r/git/commits/base") => {
                        serde_json::json!({"tree": {"sha": "base-tree"}})
                    }
                    ("GET", "/repos/o/r/git/trees/base-tree") => serde_json::json!({"tree": []}),
                    ("GET", "/user") => serde_json::json!({"login": "conveyor", "id": 1}),
                    ("POST", "/repos/o/r/git/blobs") => serde_json::json!({"sha": "new-blob"}),
                    ("POST", "/repos/o/r/git/trees") => serde_json::json!({"sha": "new-tree"}),
                    ("POST", "/repos/o/r/git/commits") => serde_json::json!({"sha": "new-commit"}),
                    ("POST", "/repos/o/r/git/refs") => serde_json::json!({"ref": "refs/heads/x"}),
                    ("POST", "/repos/o/r/pulls") => serde_json::json!({
                        "number": 9,
                        "html_url": "https://example.test/pull/9"
                    }),
                    _ => {
                        return (axum::http::StatusCode::INTERNAL_SERVER_ERROR, "unexpected")
                            .into_response();
                    }
                };
                axum::Json(value).into_response()
            }
        });
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind the stub");
        let addr = listener.local_addr().expect("stub address");
        tokio::spawn(async move {
            axum::serve(listener, app).await.expect("serve the stub");
        });

        let github = GitHub::with_api("token", &format!("http://{addr}")).expect("the stub client");
        let repo = RepoRef::parse("https://github.com/o/r").expect("the repo");
        let mut files = BTreeMap::new();
        files.insert("data/snapshot.js".to_owned(), b"snapshot".to_vec());
        let outcome = publish(
            &github,
            &repo,
            "main",
            &files,
            "2026-12-01T00:00:00Z",
            "abc",
            0,
        )
        .await
        .expect("the create path");

        assert_eq!(
            outcome.pr_url.as_deref(),
            Some("https://example.test/pull/9")
        );
        assert_eq!(outcome.pr_number, Some(9));
        assert_eq!(outcome.files, 1);
        let requests = seen.lock().expect("the request log").clone();
        assert_eq!(
            requests
                .iter()
                .filter(|r| r.as_str() == "POST /repos/o/r/pulls")
                .count(),
            1,
            "exactly one PR: {requests:?}"
        );
    }
}
