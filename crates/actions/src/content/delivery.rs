#![forbid(unsafe_code)]
//! CONTENT WP4 (conveyor#2944) — the git delivery lane and its governance.
//!
//! Five actions over the existing GitHub transport (`crates/actions/src/integrations/github.rs`)
//! and the document-first delivery record (`document.meta.content_delivery`, schema
//! `content.delivery/1`; no new table is claimed unless measured):
//!
//! * `content.page_commit` — claims the branch first, applies the rendered file plan and any build
//!   outputs, retries a non-fast-forward commit at most twice after re-reading the base and never
//!   forces, and adopts the existing branch for a repeat of the same plan;
//! * `content.page_open_pr` — requires the copy/evidence/figure/SEO/caveats checks ok and a passing
//!   `content.qa_report/1` for the same `page_plan_sha` (plus any configured approval), opens or
//!   adopts exactly one non-draft PR carrying the `Closes` line when configured, the BDD story,
//!   per-scenario DoD evidence and the plan sha, refuses a changed plan and never merges;
//! * `content.page_status` — one bounded read of branch head, PR state and check runs, with no
//!   wait loop;
//! * `content.page_merge` — exists only behind an explicit approved gate with merge-queue
//!   semantics (`enqueuePullRequest`), never automatic, and refuses self-approval;
//! * `content.page_cleanup` — after merge, removes the head branch and records the delivery
//!   closed under the stated retention policy, also behind a distinct approval.

use std::collections::{BTreeMap, BTreeSet};

use base64::Engine as _;
use chrono::{DateTime, Utc};
use conveyor_domain::TenantId;
use conveyor_store as store;
use conveyor_store::document::{DocumentPatch, DocumentRecord, NewDocument};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::integrations::github::{GitHub, GitHubError, RepoRef, TreeChange};
use crate::invoke::{ActionError, Authority, HandlerCtx, InvokeRequest};
use crate::site::page_spec::{ContentSpec, PAGE_SPEC_SCHEMA_V2};

use super::common;
use super::public_links::{
    PublicLinkItem, RepositoryMetadataIn, configured_allowlists_tx, evaluate_links,
    repository_slugs_for,
};
use super::website_adapter::{
    ADAPTER_NAME, ASSET_PATH_ROOT, PAGE_PATH_ROOT, PAGE_PLAN_KEY, PAGE_PLAN_SCHEMA, PagePlan,
    is_protected_path, validate_allowed_repo_path, verify_page_plan_integrity,
};

/// The document metadata key carrying the delivery record.
pub const DELIVERY_KEY: &str = "content_delivery";
/// The delivery-record schema marker.
pub const DELIVERY_SCHEMA: &str = "content.delivery/1";
/// The QA report document schema marker (`content.qa_report/1`).
pub const QA_REPORT_SCHEMA: &str = "content.qa_report/1";
/// The QA report metadata key.
pub const QA_REPORT_KEY: &str = "qa_report";
/// The stated retention policy recorded when a delivery is closed.
pub const DELIVERY_RETENTION_POLICY: &str = "documents and artifacts are retained; the delivery branch is removed after merge; the PR record is retained";
/// The approval gate for opening a PR when approval is configured.
pub const PAGE_OPEN_PR_GATE: &str = "content.page_open_pr";
/// The approval gate for enqueuing a delivery PR on the merge queue.
pub const PAGE_MERGE_GATE: &str = "content.page_merge";
/// The approval gate for cleaning up a merged delivery branch.
pub const PAGE_CLEANUP_GATE: &str = "content.page_cleanup";
/// How many non-fast-forward retries are allowed after re-reading the base.
pub const MAX_COMMIT_RETRIES: u32 = 2;
/// The deterministic content checks a page delivery must pass, by stable check id.
pub const REQUIRED_PAGE_CHECKS: [&str; 5] = ["copy", "evidence", "figure", "seo", "caveats"];

fn invalid(field: &str, code: &str, detail: impl Into<String>) -> ActionError {
    common::invalid(field, code, detail)
}

fn conflict(code: &'static str, detail: impl Into<String>) -> ActionError {
    common::conflict(code, detail)
}

// ── the delivery record ───────────────────────────────────────────────────────────────────

/// The tenant-scoped delivery record stored under `document.meta.content_delivery`.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DeliveryRecord {
    /// The schema marker.
    pub schema: String,
    /// The owning tenant slug.
    pub tenant: String,
    /// The repository row id.
    pub repository_id: String,
    /// The base branch.
    pub base: String,
    /// The deterministic head branch.
    pub branch: String,
    /// The page-plan sha the lane carries.
    pub plan_sha: String,
    /// The content page-plan document id.
    pub plan_document_id: String,
    /// The head commit sha the branch carries.
    pub commit_sha: Option<String>,
    /// The pull request number.
    pub pr_number: Option<u64>,
    /// The pull request browser URL.
    pub pr_url: Option<String>,
    /// The files the branch carries.
    pub files: Vec<String>,
    /// The canonical digest of the build outputs committed on the branch.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub build_outputs_sha256: Option<String>,
    /// `committed | pr_open | merge_queued | closed`.
    pub status: String,
    /// Whether opening the PR requires an approved `content.page_open_pr` gate.
    pub requires_approval: bool,
    /// The approving `content.page_open_pr` gate id, when one authorised the PR.
    pub open_pr_approval_id: Option<String>,
    /// The approving `content.page_merge` gate id, when one enqueued the merge.
    pub merge_approval_id: Option<String>,
    /// The GitHub merge-queue position, when queued.
    pub merge_queue_position: Option<u64>,
    /// The GitHub merge-queue state, when queued.
    pub merge_state: Option<String>,
    /// The merge commit sha once merged.
    pub merge_commit_sha: Option<String>,
    /// The retention policy recorded when the delivery was closed.
    pub retention_policy: Option<String>,
    /// Who created the delivery record.
    pub created_by: Option<String>,
    /// When the delivery record was created.
    pub created_at: String,
}

fn delivery_document_id(tenant: TenantId, repository_id: Uuid, branch: &str) -> Uuid {
    Uuid::new_v5(
        &Uuid::NAMESPACE_URL,
        format!("conveyor:content.page_commit:{tenant}:{repository_id}:{branch}").as_bytes(),
    )
}

fn delivery_body(record: &DeliveryRecord) -> String {
    format!(
        "# Content delivery\n\nRepository: {}\nBranch: {}\nPlan SHA: `{}`\nStatus: {}\n",
        record.repository_id, record.branch, record.plan_sha, record.status
    )
}

/// The integrity digest stored beside the delivery record: recomputed on every read so a
/// tampered or inconsistent delivery document is refused.
fn delivery_integrity_sha(record: &DeliveryRecord) -> Result<String, ActionError> {
    let value = serde_json::to_value(record).map_err(|_| ActionError::internal())?;
    Ok(common::content_hash(&value))
}

/// The approval target binding a delivery gate to the document, plan sha and head commit.
pub fn delivery_gate_target(
    delivery_document_id: &str,
    plan_sha: &str,
    commit_sha: Option<&str>,
) -> String {
    format!(
        "delivery/{delivery_document_id}/{plan_sha}/{}",
        commit_sha.unwrap_or_default()
    )
}

/// The principals a gate must stay distinct from: the delivery record's authors and the page
/// plan document's authors.
async fn delivery_author_ids_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    delivery_document: &DocumentRecord,
    record: &DeliveryRecord,
    action: &'static str,
) -> Result<Vec<Option<Uuid>>, ActionError> {
    let mut authors = vec![delivery_document.created_by, delivery_document.updated_by];
    if let Ok(plan_id) = Uuid::parse_str(&record.plan_document_id)
        && let Some(plan_document) = store::document::get_document_tx(&mut *conn, tenant, plan_id)
            .await
            .map_err(|error| {
                tracing::error!(%error, action, "read the plan document authors");
                ActionError::internal()
            })?
    {
        authors.push(plan_document.created_by);
        authors.push(plan_document.updated_by);
    }
    Ok(authors)
}

async fn store_new_delivery_tx(
    conn: &mut PgConnection,
    ctx: &HandlerCtx,
    id: Uuid,
    record: &DeliveryRecord,
    action: &str,
) -> Result<DocumentRecord, ActionError> {
    let body = delivery_body(record);
    let body_sha = crate::spec::sha256_hex(body.as_bytes());
    let actor = common::recorded_actor(ctx.actor_id);
    let mut meta_map = serde_json::Map::new();
    meta_map.insert("content_type".to_owned(), json!("text/markdown"));
    meta_map.insert("size_bytes".to_owned(), json!(body.len() as i64));
    meta_map.insert("sha256".to_owned(), json!(body_sha));
    meta_map.insert("schema".to_owned(), json!(DELIVERY_SCHEMA));
    meta_map.insert("plan_sha".to_owned(), json!(record.plan_sha));
    meta_map.insert(
        DELIVERY_KEY.to_owned(),
        serde_json::to_value(record).map_err(|_| ActionError::internal())?,
    );
    meta_map.insert(
        "content_delivery_sha256".to_owned(),
        json!(delivery_integrity_sha(record)?),
    );
    let meta = Value::Object(meta_map);
    let document = NewDocument {
        id,
        project_id: None,
        card_id: None,
        parent_document_id: None,
        kind: "document".to_owned(),
        title: format!("Content delivery {}", record.branch),
        status: "active".to_owned(),
        object_key: None,
        content_hash: Some(body_sha),
        body: Some(body),
        external_ref: None,
        meta,
        publishable: false,
        category: Some("content_delivery".to_owned()),
        unit: None,
        created_by: actor,
        updated_by: actor,
    };
    let created = store::document::create_document_tx(&mut *conn, ctx.tenant, &document)
        .await
        .map_err(|error| crate::documents::document_error(error, action))?;
    common::write_revision_tx(&mut *conn, ctx.tenant, &created, "created", actor).await?;
    common::emit_created_tx(&mut *conn, ctx, &created, DELIVERY_SCHEMA).await?;
    Ok(created)
}

async fn update_delivery_tx(
    conn: &mut PgConnection,
    ctx: &HandlerCtx,
    current: &DocumentRecord,
    record: &DeliveryRecord,
    label: &str,
    action: &str,
) -> Result<DocumentRecord, ActionError> {
    let body = delivery_body(record);
    let body_sha = crate::spec::sha256_hex(body.as_bytes());
    let actor = common::recorded_actor(ctx.actor_id);
    let mut meta = match current.meta.clone() {
        Value::Object(map) => map,
        _ => serde_json::Map::new(),
    };
    meta.insert("content_type".to_owned(), json!("text/markdown"));
    meta.insert("size_bytes".to_owned(), json!(body.len() as i64));
    meta.insert("sha256".to_owned(), json!(body_sha));
    meta.insert("schema".to_owned(), json!(DELIVERY_SCHEMA));
    meta.insert("plan_sha".to_owned(), json!(record.plan_sha));
    meta.insert(
        DELIVERY_KEY.to_owned(),
        serde_json::to_value(record).map_err(|_| ActionError::internal())?,
    );
    meta.insert(
        "content_delivery_sha256".to_owned(),
        json!(delivery_integrity_sha(record)?),
    );
    let patch = DocumentPatch {
        meta: Some(Value::Object(meta)),
        body: Some(body),
        content_hash: Some(body_sha),
        updated_by: actor,
        ..DocumentPatch::default()
    };
    let updated = store::document::update_document_revisioned_tx(
        &mut *conn,
        ctx.tenant,
        current.id,
        current.version,
        &patch,
        label,
        actor,
    )
    .await
    .map_err(|error| crate::documents::document_error(error, action))?;
    common::emit_updated_tx(&mut *conn, ctx, &updated, DELIVERY_SCHEMA).await?;
    Ok(updated)
}

async fn load_delivery_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
    action: &str,
) -> Result<(DocumentRecord, DeliveryRecord), ActionError> {
    let current =
        common::load_active_document_tx(&mut *conn, tenant, id, "delivery_document_id", action)
            .await?;
    let raw = current.meta.get(DELIVERY_KEY).cloned().ok_or_else(|| {
        invalid(
            "delivery_document_id",
            "not_a_delivery",
            "the document carries no meta.content_delivery",
        )
    })?;
    let record: DeliveryRecord = serde_json::from_value(raw).map_err(|error| {
        invalid(
            "delivery_document_id",
            "not_a_delivery",
            format!("the stored delivery record is not readable: {error}"),
        )
    })?;
    if record.schema != DELIVERY_SCHEMA {
        return Err(invalid(
            "delivery_document_id",
            "not_a_delivery",
            format!("expected delivery schema {DELIVERY_SCHEMA}"),
        ));
    }
    let stored_digest = current
        .meta
        .get("content_delivery_sha256")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let recomputed = delivery_integrity_sha(&record)?;
    if stored_digest != recomputed {
        return Err(invalid(
            "delivery_document_id",
            "delivery_integrity_failed",
            "the delivery record failed its integrity check; refusal to trust tampered metadata",
        ));
    }
    let repository_id = Uuid::parse_str(&record.repository_id).map_err(|_| {
        invalid(
            "delivery_document_id",
            "delivery_integrity_failed",
            "the delivery record names no repository id",
        )
    })?;
    if delivery_document_id(tenant, repository_id, &record.branch) != current.id {
        return Err(invalid(
            "delivery_document_id",
            "delivery_integrity_failed",
            "the delivery document id does not match its tenant/repository/branch identity",
        ));
    }
    if !record.branch.starts_with("content/")
        || record.branch.len() <= "content/".len()
        || record.branch == record.base
        || is_protected_path(&record.branch)
    {
        return Err(invalid(
            "delivery_document_id",
            "delivery_integrity_failed",
            "the delivery branch is not a safe content delivery branch",
        ));
    }
    if !common::is_sha256(&record.plan_sha) {
        return Err(invalid(
            "delivery_document_id",
            "delivery_integrity_failed",
            "the delivery record carries no valid plan sha256",
        ));
    }
    Ok((current, record))
}

async fn load_plan_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
    action: &str,
) -> Result<(DocumentRecord, PagePlan), ActionError> {
    let document =
        common::load_active_document_tx(&mut *conn, tenant, id, "plan_document_id", action).await?;
    let raw = document.meta.get(PAGE_PLAN_KEY).cloned().ok_or_else(|| {
        invalid(
            "plan_document_id",
            "not_a_plan",
            "the document carries no meta.page_plan",
        )
    })?;
    let plan: PagePlan = serde_json::from_value(raw).map_err(|error| {
        invalid(
            "plan_document_id",
            "not_a_plan",
            format!("the stored page plan is not readable: {error}"),
        )
    })?;
    if plan.schema != PAGE_PLAN_SCHEMA || !common::is_sha256(&plan.page_plan_sha) {
        return Err(invalid(
            "plan_document_id",
            "not_a_plan",
            format!("the page plan must carry schema {PAGE_PLAN_SCHEMA} and a sha256"),
        ));
    }
    verify_page_plan_integrity(&plan)?;
    Ok((document, plan))
}

// ── the distinct human gate ───────────────────────────────────────────────────────────────

#[allow(clippy::too_many_arguments)]
async fn require_human_gate_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    gate: &str,
    target: &str,
    approval_id: Option<Uuid>,
    not_before: DateTime<Utc>,
    not_distinct: &[Option<Uuid>],
    action: &'static str,
) -> Result<Uuid, ActionError> {
    let Some(id) = approval_id else {
        return Err(ActionError::new(
            403,
            "approval_required",
            format!(
                "{action} is human-gated: an approved `{gate}` approval for `{target}` must be named in `approval_id`"
            ),
        ));
    };
    let state =
        store::approval::approved_target_state_tx(&mut *conn, tenant, gate, target, not_before)
            .await
            .map_err(|error| {
                crate::control::approval_error(store::ApprovalStoreError::Database(error), action)
            })?;
    let Some(state) = state else {
        return Err(ActionError::new(
            403,
            "approval_not_approved",
            format!(
                "{action}: approval {id} is not a current approved `{gate}` gate for `{target}` opened at or after the delivery's bound version; a stale, pending or absent gate authorises nothing"
            ),
        ));
    };
    if state.id != id {
        return Err(ActionError::new(
            403,
            "approval_not_current",
            format!(
                "approval {id} is not the current approved `{gate}` gate for `{target}` (current is {})",
                state.id
            ),
        ));
    }
    let approvers = common::human_approvers_tx(&mut *conn, tenant, id, action).await?;
    if approvers.is_empty() {
        return Err(ActionError::new(
            403,
            "approval_not_human",
            format!("approval {id} has no human approving decision; a person must decide {action}"),
        ));
    }
    let self_approved = approvers.iter().any(|approver| {
        Some(*approver) == state.requested_by || not_distinct.contains(&Some(*approver))
    });
    if self_approved {
        return Err(conflict(
            "self_approved",
            format!(
                "{action}: approval {id} was approved by its requester or the content author; a distinct reviewer must decide the gate"
            ),
        ));
    }
    Ok(id)
}

// ── content.page_commit ───────────────────────────────────────────────────────────────────

/// One file change supplied with the commit request (for example a build output).
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ContentFileIn {
    /// Repository-relative path.
    pub repo_path: String,
    /// UTF-8 file content.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub content: Option<String>,
    /// Standard-base64 file content for binary files.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub content_base64: Option<String>,
    /// The media type, when known.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub media_type: Option<String>,
}

impl ContentFileIn {
    fn bytes(&self, field: &str) -> Result<Vec<u8>, ActionError> {
        match (&self.content, &self.content_base64) {
            (Some(text), None) => Ok(text.as_bytes().to_vec()),
            (None, Some(encoded)) => base64::engine::general_purpose::STANDARD
                .decode(encoded.as_bytes())
                .map_err(|error| {
                    invalid(
                        field,
                        "invalid_base64",
                        format!("content_base64 is not standard base64: {error}"),
                    )
                }),
            (Some(_), Some(_)) => Err(invalid(
                field,
                "invalid_value",
                "provide exactly one of content or content_base64",
            )),
            (None, None) => Err(invalid(
                field,
                "required",
                "a file change needs content or content_base64",
            )),
        }
    }
}

/// `content.page_commit` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PageCommitIn {
    /// The target repository row.
    pub repository_id: Uuid,
    /// The base branch (no slashes).
    pub base: String,
    /// The rendered `content.page_plan/1` document from `content.page_render`.
    pub plan_document_id: Uuid,
    /// Build outputs from `content.build_verify` to commit on the same branch.
    #[serde(default)]
    pub build_outputs: Vec<ContentFileIn>,
    /// Whether opening the PR later requires an approved `content.page_open_pr` gate.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub requires_approval: Option<bool>,
    /// Optional custom commit message body.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
}

/// `content.page_commit` output.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct PageCommitOut {
    /// The delivery record document id.
    pub delivery_document_id: String,
    /// The target repository id.
    pub repository_id: String,
    /// The base branch.
    pub base: String,
    /// The deterministic head branch.
    pub branch: String,
    /// The page-plan sha.
    pub plan_sha: String,
    /// The head commit sha.
    pub commit_sha: String,
    /// The files the branch carries.
    pub files: Vec<String>,
    /// Whether an existing branch for this plan was adopted.
    pub adopted: bool,
    /// How many non-fast-forward retries occurred (0..=2).
    pub retries: u32,
    /// Whether the branch was claimed before work.
    pub branch_claimed: bool,
    /// The delivery record status.
    pub delivery_status: String,
}

struct CommitFile {
    repo_path: String,
    bytes: Vec<u8>,
}

/// The only repository roots a `build_outputs` entry may write to.
const BUILD_OUTPUT_ROOTS: [&str; 2] = ["dist/", "build/"];

/// The canonical digest over the sorted `(repo_path, sha256)` pairs of the committed build
/// outputs; the QA report binds this digest so a changed build output cannot enter the PR.
pub fn build_outputs_digest(files: &[(String, String)]) -> String {
    let mut entries: Vec<Value> = files
        .iter()
        .map(|(repo_path, sha256)| json!({"repo_path": repo_path, "sha256": sha256}))
        .collect();
    entries.sort_by(|left, right| {
        left["repo_path"]
            .as_str()
            .unwrap_or("")
            .cmp(right["repo_path"].as_str().unwrap_or(""))
    });
    common::content_hash(&Value::Array(entries))
}

fn validate_commit_path(field: &str, path: &str) -> Result<(), ActionError> {
    if path.is_empty()
        || path.starts_with('/')
        || path.contains('\\')
        || path.chars().any(char::is_control)
        || path
            .split('/')
            .any(|segment| segment.is_empty() || segment == ".." || segment == ".")
    {
        return Err(invalid(
            field,
            "invalid_path",
            "a repository path must be relative without empty, parent or backslash segments",
        ));
    }
    Ok(())
}

/// A rendered plan file is a page or asset only, contained in the adapter-owned `content/` or
/// `assets/` roots and in one of the plan's page path, asset root or index entry: never a source
/// file, manifest, workflow, hosting or cluster configuration path.
fn validate_plan_path(plan: &PagePlan, field: &str, path: &str) -> Result<(), ActionError> {
    validate_allowed_repo_path(field, path, &[PAGE_PATH_ROOT, ASSET_PATH_ROOT])?;
    let owned_by_plan = path == plan.page_path.as_str()
        || plan.index_entry.as_deref() == Some(path)
        || (!plan.asset_root.is_empty()
            && plan.asset_root.starts_with(ASSET_PATH_ROOT)
            && path.starts_with(&plan.asset_root));
    if !owned_by_plan {
        return Err(invalid(
            field,
            "path_not_allowed",
            format!(
                "path {path:?} is outside the plan's page path, asset root and index entry; a content plan emits page and asset files only"
            ),
        ));
    }
    Ok(())
}

/// Build outputs may only land under the explicit output roots (`dist/`, `build/`) and never in
/// a workflow, script, deployment, hosting or cluster configuration path.
fn validate_build_output_path(field: &str, path: &str) -> Result<(), ActionError> {
    validate_commit_path(field, path)?;
    let lower = path.to_ascii_lowercase();
    if !BUILD_OUTPUT_ROOTS
        .iter()
        .any(|root| lower.starts_with(root))
    {
        return Err(invalid(
            field,
            "protected_path",
            format!(
                "build output path {path:?} must be under dist/ or build/; other repository paths are protected"
            ),
        ));
    }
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
        return Err(invalid(
            field,
            "protected_path",
            format!(
                "build output path {path:?} targets a protected or hidden configuration path; build outputs never edit workflows, scripts, hosting or cluster configuration"
            ),
        ));
    }
    Ok(())
}

async fn merged_index_blob_sha(
    github: &GitHub,
    repo: &RepoRef,
    base_tree: &str,
    plan: &PagePlan,
    action: &'static str,
) -> Result<Option<(String, String)>, ActionError> {
    let Some(patch) = plan.index_entry_patch.as_ref() else {
        return Ok(None);
    };
    let entries = github
        .tree(repo, base_tree)
        .await
        .map_err(|error| crate::blog::github_failure(action, error))?;
    let existing = if let Some(entry) = entries.iter().find(|entry| entry.path == patch.repo_path) {
        let bytes = github
            .blob(repo, &entry.sha)
            .await
            .map_err(|error| crate::blog::github_failure(action, error))?;
        let value: Value = serde_json::from_slice(&bytes).map_err(|error| {
            invalid(
                "meta.page_spec.target.index_entry",
                "invalid_index_entry",
                format!(
                    "the existing index file {} is not valid JSON: {error}",
                    patch.repo_path
                ),
            )
        })?;
        value.as_array().cloned().ok_or_else(|| {
            invalid(
                "meta.page_spec.target.index_entry",
                "invalid_index_entry",
                format!(
                    "the existing index file {} must be a JSON array",
                    patch.repo_path
                ),
            )
        })?
    } else {
        Vec::new()
    };
    if existing.len() > patch.max_entries {
        return Err(invalid(
            "meta.page_spec.target.index_entry",
            "index_entry_unbounded",
            format!(
                "the existing index file {} carries {} entries; the renderer contract allows {}",
                patch.repo_path,
                existing.len(),
                patch.max_entries
            ),
        ));
    }
    let entry = patch.entry.clone();
    let route = entry
        .get("route")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let locale = entry
        .get("locale")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let mut merged: Vec<Value> = Vec::with_capacity(existing.len() + 1);
    let mut replaced = false;
    for current in existing {
        if !replaced
            && current.get("route").and_then(Value::as_str) == Some(route)
            && current.get("locale").and_then(Value::as_str) == Some(locale)
        {
            merged.push(entry.clone());
            replaced = true;
        } else {
            merged.push(current);
        }
    }
    if !replaced {
        if merged.len() + 1 > patch.max_entries {
            return Err(invalid(
                "meta.page_spec.target.index_entry",
                "index_entry_unbounded",
                format!(
                    "merging the entry would carry {} entries in {}; the renderer contract allows {}",
                    merged.len() + 1,
                    patch.repo_path,
                    patch.max_entries
                ),
            ));
        }
        merged.push(entry);
    }
    let content = serde_json::to_vec_pretty(&merged).map_err(|_| ActionError::internal())?;
    let blob_sha = github
        .create_blob(repo, &content)
        .await
        .map_err(|error| crate::blog::github_failure(action, error))?;
    Ok(Some((patch.repo_path.clone(), blob_sha)))
}

fn is_non_fast_forward(error: &GitHubError) -> bool {
    match error {
        GitHubError::Validation { status, body } => {
            *status == 422
                || *status == 409
                || body.to_ascii_lowercase().contains("fast forward")
                || body.to_ascii_lowercase().contains("fast-forward")
        }
        _ => false,
    }
}

/// Claim the delivery branch and commit the rendered content plan and build outputs.
#[crate::action(
    name = "content.page_commit",
    version = 1,
    kind = "internal",
    scopes = ["projects:write", "documents:write"],
    idempotent = false,
    timeout_ms = 120000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn content_page_commit(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: PageCommitIn,
) -> Result<PageCommitOut, ActionError> {
    let action = "content.page_commit";
    let base = common::clean_required("base", &input.base)?;
    if base.contains('/') {
        return Err(invalid(
            "base",
            "invalid_branch",
            "the base is a branch name",
        ));
    }
    let (_plan_document, plan) =
        load_plan_tx(&mut *tx, ctx.tenant, input.plan_document_id, action).await?;
    let tenant_slug = common::tenant_slug_tx(&mut *tx, ctx.tenant).await?;
    let delivery_id = delivery_document_id(ctx.tenant, input.repository_id, &plan.branch);

    // Adoption: a repeat for the same plan adopts the existing branch; a different plan on the
    // same branch is refused. Neither opens a second branch.
    if let Some(existing) = store::document::get_document_tx(&mut *tx, ctx.tenant, delivery_id)
        .await
        .map_err(|error| crate::documents::document_error(error, action))?
        && existing.status == "active"
        && let Some(raw) = existing.meta.get(DELIVERY_KEY).cloned()
        && let Ok(record) = serde_json::from_value::<DeliveryRecord>(raw)
    {
        if record.plan_sha != plan.page_plan_sha {
            return Err(conflict(
                "adopted_plan_changed",
                format!(
                    "branch {} already carries plan {}; a changed plan is refused",
                    record.branch, record.plan_sha
                ),
            ));
        }
        let commit_sha = record.commit_sha.clone().unwrap_or_default();
        return Ok(PageCommitOut {
            delivery_document_id: existing.id.to_string(),
            repository_id: record.repository_id.clone(),
            base: record.base.clone(),
            branch: record.branch.clone(),
            plan_sha: record.plan_sha.clone(),
            commit_sha,
            files: record.files.clone(),
            adopted: true,
            retries: 0,
            branch_claimed: true,
            delivery_status: record.status.clone(),
        });
    }

    // Decode the rendered file plan and the build outputs.
    let mut files: Vec<CommitFile> = Vec::new();
    let mut seen: std::collections::BTreeSet<String> = std::collections::BTreeSet::new();
    let mut build_output_digests: Vec<(String, String)> = Vec::new();
    for (index, file) in plan.files.iter().enumerate() {
        let field = format!("plan.files[{index}]");
        validate_plan_path(&plan, &field, &file.repo_path)?;
        let bytes = base64::engine::general_purpose::STANDARD
            .decode(file.content.as_bytes())
            .map_err(|_| ActionError::internal())?;
        if crate::spec::sha256_hex(&bytes) != file.sha256 || bytes.len() as u64 != file.bytes {
            return Err(ActionError::internal());
        }
        if !seen.insert(file.repo_path.clone()) {
            return Err(invalid(
                &field,
                "duplicate",
                format!("path {:?} appears twice", file.repo_path),
            ));
        }
        files.push(CommitFile {
            repo_path: file.repo_path.clone(),
            bytes,
        });
    }
    for (index, file) in input.build_outputs.iter().enumerate() {
        let field = format!("build_outputs[{index}]");
        let path = file.repo_path.trim().to_owned();
        validate_build_output_path(&field, &path)?;
        if !seen.insert(path.clone()) {
            return Err(invalid(
                &format!("{field}.repo_path"),
                "duplicate",
                format!("path {path:?} appears twice"),
            ));
        }
        let bytes = file.bytes(&field)?;
        build_output_digests.push((path.clone(), crate::spec::sha256_hex(&bytes)));
        files.push(CommitFile {
            repo_path: path,
            bytes,
        });
    }
    let build_outputs_sha256 = build_outputs_digest(&build_output_digests);
    if files.is_empty() {
        return Err(invalid(
            "plan_document_id",
            "empty_plan",
            "the plan has no files",
        ));
    }

    let (repo, github) = common::open_repository_github_tx(
        &mut *tx,
        ctx.tenant,
        input.repository_id,
        &ctx.sources.github_api_base,
        action,
    )
    .await?;

    // Claim the branch first: read the base head, refuse an unknown pre-existing branch, create
    // the branch ref at base, and only then upload blobs/trees/commits.
    let mut base_head = github
        .branch_head(&repo, &base)
        .await
        .map_err(|error| crate::blog::github_failure(action, error))?;
    match github.branch_head(&repo, &plan.branch).await {
        Ok(_) => {
            return Err(conflict(
                "branch_exists",
                format!(
                    "branch {} already exists without a delivery record; refusing to open a second branch",
                    plan.branch
                ),
            ));
        }
        Err(GitHubError::NotFound { .. }) => {}
        Err(error) => return Err(crate::blog::github_failure(action, error)),
    }
    github
        .create_ref(&repo, &plan.branch, &base_head)
        .await
        .map_err(|error| match error {
            GitHubError::Validation { .. } => conflict(
                "branch_exists",
                format!(
                    "branch {} was claimed concurrently; refusing to open a second branch",
                    plan.branch
                ),
            ),
            other => crate::blog::github_failure(action, other),
        })?;

    // Upload each blob once; a retry rebuilds only the tree/commit over the re-read base. An
    // index-entry file is a patch: its blob is recomputed against the current base index on each
    // attempt so the existing entries are merged, never clobbered.
    let index_patch_path = plan
        .index_entry_patch
        .as_ref()
        .map(|patch| patch.repo_path.clone());
    let mut changes: Vec<TreeChange> = Vec::with_capacity(files.len());
    for file in &files {
        if index_patch_path.as_deref() == Some(file.repo_path.as_str()) {
            continue;
        }
        let blob_sha = github
            .create_blob(&repo, &file.bytes)
            .await
            .map_err(|error| crate::blog::github_failure(action, error))?;
        changes.push(TreeChange {
            path: file.repo_path.clone(),
            sha: Some(blob_sha),
        });
    }
    let (login, id) = github
        .user_identity()
        .await
        .map_err(|error| crate::blog::github_failure(action, error))?;
    let custom_message = input
        .message
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_owned)
        .unwrap_or_else(|| format!("content: {}\n\nplan: {}", plan.title, plan.page_plan_sha));
    let message = format!(
        "{custom_message}\n\nSigned-off-by: {login} <{id}+{login}@users.noreply.github.com>"
    );

    let mut retries: u32 = 0;
    let mut commit_sha = String::new();
    for attempt in 0..=MAX_COMMIT_RETRIES {
        if attempt > 0 {
            base_head = github
                .branch_head(&repo, &base)
                .await
                .map_err(|error| crate::blog::github_failure(action, error))?;
        }
        let base_tree = github
            .commit_tree(&repo, &base_head)
            .await
            .map_err(|error| crate::blog::github_failure(action, error))?;
        let mut attempt_changes = changes.clone();
        if let Some((path, blob_sha)) =
            merged_index_blob_sha(&github, &repo, &base_tree, &plan, action).await?
        {
            attempt_changes.push(TreeChange {
                path,
                sha: Some(blob_sha),
            });
        }
        let tree = github
            .create_tree(&repo, &base_tree, &attempt_changes)
            .await
            .map_err(|error| crate::blog::github_failure(action, error))?;
        let commit = github
            .create_commit(&repo, &message, &tree, std::slice::from_ref(&base_head))
            .await
            .map_err(|error| crate::blog::github_failure(action, error))?;
        match github.update_ref(&repo, &plan.branch, &commit).await {
            Ok(()) => {
                commit_sha = commit;
                break;
            }
            Err(error) if is_non_fast_forward(&error) && attempt < MAX_COMMIT_RETRIES => {
                retries += 1;
                tracing::warn!(
                    action,
                    attempt = attempt + 1,
                    "non-fast-forward commit; re-reading the base and retrying without force"
                );
                continue;
            }
            Err(error) if is_non_fast_forward(&error) => {
                return Err(conflict(
                    "non_fast_forward",
                    format!(
                        "the commit was refused as non-fast-forward after {MAX_COMMIT_RETRIES} retries; the branch is never force-pushed"
                    ),
                ));
            }
            Err(error) => return Err(crate::blog::github_failure(action, error)),
        }
    }
    if commit_sha.is_empty() {
        return Err(ActionError::internal());
    }
    let file_paths: Vec<String> = files.iter().map(|file| file.repo_path.clone()).collect();
    let record = DeliveryRecord {
        schema: DELIVERY_SCHEMA.to_owned(),
        tenant: tenant_slug,
        repository_id: input.repository_id.to_string(),
        base,
        branch: plan.branch.clone(),
        plan_sha: plan.page_plan_sha.clone(),
        plan_document_id: _plan_document.id.to_string(),
        commit_sha: Some(commit_sha.clone()),
        pr_number: None,
        pr_url: None,
        files: file_paths.clone(),
        build_outputs_sha256: Some(build_outputs_sha256),
        status: "committed".to_owned(),
        requires_approval: input.requires_approval.unwrap_or(false),
        open_pr_approval_id: None,
        merge_approval_id: None,
        merge_queue_position: None,
        merge_state: None,
        merge_commit_sha: None,
        retention_policy: None,
        created_by: common::recorded_actor(ctx.actor_id).map(|id| id.to_string()),
        created_at: common::now_rfc3339(),
    };
    let _created = store_new_delivery_tx(&mut *tx, &ctx, delivery_id, &record, action).await?;
    common::append_event_tx(
        &mut *tx,
        ctx.tenant,
        "content_page.committed",
        "content_page",
        delivery_id,
        json!({
            "delivery_document_id": delivery_id,
            "repository_id": record.repository_id,
            "branch": record.branch,
            "plan_sha": record.plan_sha,
            "commit_sha": commit_sha,
            "files": file_paths,
            "retries": retries,
        }),
    )
    .await?;
    Ok(PageCommitOut {
        delivery_document_id: delivery_id.to_string(),
        repository_id: record.repository_id,
        base: record.base,
        branch: record.branch,
        plan_sha: record.plan_sha,
        commit_sha,
        files: record.files,
        adopted: false,
        retries,
        branch_claimed: true,
        delivery_status: record.status,
    })
}

// ── content.page_open_pr ──────────────────────────────────────────────────────────────────

/// The deterministic check gate for a content page.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ChecksGateIn {
    /// Copy check state (`ok` required).
    pub copy: String,
    /// Evidence check state (`ok` required).
    pub evidence: String,
    /// Figure check state (`ok` required).
    pub figure: String,
    /// SEO/a11y check state (`ok` required).
    pub seo: String,
    /// Required-caveat check state (`ok` required).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caveats: Option<String>,
}

/// The BDD user story carried in the PR body.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct BddStoryIn {
    /// The role.
    pub role: String,
    /// The capability.
    pub capability: String,
    /// The value.
    pub value: String,
}

/// One per-scenario DoD evidence row carried in the PR body.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DodEvidenceIn {
    /// The scenario id.
    pub scenario: String,
    /// The evidence.
    pub evidence: String,
}

/// `content.page_open_pr` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PageOpenPrIn {
    /// The delivery record document id from `content.page_commit`.
    pub delivery_document_id: Uuid,
    /// Optional PR title.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// The issue the PR closes, when configured (renders `Closes #<n>`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub closes_issue: Option<u64>,
    /// The BDD story the PR carries.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub story: Option<BddStoryIn>,
    /// The per-scenario DoD evidence rows.
    #[serde(default)]
    pub dod_evidence: Vec<DodEvidenceIn>,
    /// The copy/evidence/figure/SEO/caveats checks state.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub checks: Option<ChecksGateIn>,
    /// The passing `content.qa_report/1` document for the same plan sha.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub qa_report_document_id: Option<Uuid>,
    /// The approved `content.page_open_pr` gate id, when approval is configured.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub approval_id: Option<Uuid>,
    /// Whether approval is required (overrides/matches the delivery record).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub requires_approval: Option<bool>,
}

/// `content.page_open_pr` output.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct PageOpenPrOut {
    /// The delivery record document id.
    pub delivery_document_id: String,
    /// The PR number.
    pub pr_number: u64,
    /// The PR browser URL.
    pub pr_url: String,
    /// The head branch.
    pub branch: String,
    /// The page-plan sha.
    pub plan_sha: String,
    /// Whether an existing PR for the same plan was adopted.
    pub adopted: bool,
    /// Whether the PR is a draft (always `false`).
    pub draft: bool,
    /// Whether the action merged the PR (always `false`).
    pub merged: bool,
    /// The PR body.
    pub body: String,
    /// The files the PR carries.
    pub files: Vec<String>,
    /// The approving gate id, when approval was required.
    pub approval_id: Option<String>,
    /// The delivery record status.
    pub delivery_status: String,
}

fn body_names_plan(body: Option<&str>, plan_sha: &str) -> bool {
    body.is_some_and(|body| body.contains(&format!("plan: `{plan_sha}`")))
}

fn validate_checks(checks: Option<&ChecksGateIn>) -> Result<(), ActionError> {
    let Some(checks) = checks else {
        return Err(ActionError::new(
            422,
            "checks_not_ok",
            "content.page_open_pr requires the copy, evidence, figure, seo and caveats checks to be ok; no checks were supplied",
        ));
    };
    let pairs = [
        ("copy", Some(checks.copy.as_str())),
        ("evidence", Some(checks.evidence.as_str())),
        ("figure", Some(checks.figure.as_str())),
        ("seo", Some(checks.seo.as_str())),
        ("caveats", checks.caveats.as_deref()),
    ];
    let mut bad: Vec<String> = Vec::new();
    for (name, value) in pairs {
        match value.map(str::trim) {
            Some(state) if state.eq_ignore_ascii_case("ok") => {}
            Some(state) => bad.push(format!("{name}={state}")),
            None => bad.push(format!("{name}=missing")),
        }
    }
    if !bad.is_empty() {
        return Err(ActionError::new(
            422,
            "checks_not_ok",
            format!(
                "content.page_open_pr refuses: copy, evidence, figure, seo and caveats must all be ok ({})",
                bad.join(", ")
            ),
        ));
    }
    Ok(())
}

/// The caller's `checks` strings are only accepted when the server-recorded QA report checks
/// every required id as passing; an unbacked `"ok"` string is refused.
fn validate_checks_against_recorded(
    checks: Option<&ChecksGateIn>,
    recorded: &BTreeMap<String, bool>,
) -> Result<(), ActionError> {
    validate_checks(checks)?;
    let unbacked: Vec<String> = REQUIRED_PAGE_CHECKS
        .iter()
        .filter(|id| recorded.get(**id) != Some(&true))
        .map(|id| format!("{id}=unrecorded"))
        .collect();
    if !unbacked.is_empty() {
        return Err(ActionError::new(
            422,
            "checks_not_ok",
            format!(
                "content.page_open_pr refuses: caller-asserted checks are not backed by the server QA report ({})",
                unbacked.join(", ")
            ),
        ));
    }
    Ok(())
}

/// Parse the recorded check map from the server-produced `content.qa_report/1`: every recorded
/// check must carry a name/id and be passing; a failed or duplicate check is refused.
fn recorded_qa_checks(raw: &Value) -> Result<BTreeMap<String, bool>, ActionError> {
    let checks = raw
        .get("checks")
        .and_then(Value::as_array)
        .filter(|checks| !checks.is_empty())
        .ok_or_else(|| {
            ActionError::new(
                422,
                "qa_report_not_passing",
                "the QA report carries no recorded checks",
            )
        })?;
    let mut recorded: BTreeMap<String, bool> = BTreeMap::new();
    for check in checks {
        let name = check
            .get("name")
            .or_else(|| check.get("id"))
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .ok_or_else(|| {
                ActionError::new(
                    422,
                    "qa_report_not_passing",
                    format!("the QA report check carries no name or id: {check}"),
                )
            })?;
        let passed = check
            .get("ok")
            .and_then(Value::as_bool)
            .or_else(|| {
                check.get("status").and_then(Value::as_str).map(|status| {
                    status.eq_ignore_ascii_case("pass") || status.eq_ignore_ascii_case("ok")
                })
            })
            .unwrap_or(false);
        if !passed {
            return Err(ActionError::new(
                422,
                "qa_report_not_passing",
                format!("the QA report records a failing check: {check}"),
            ));
        }
        let key = name.to_ascii_lowercase();
        if recorded.insert(key, passed).is_some() {
            return Err(ActionError::new(
                422,
                "qa_report_not_passing",
                format!("the QA report records check {name:?} twice"),
            ));
        }
    }
    Ok(recorded)
}

async fn validate_qa_report_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    document_id: Option<Uuid>,
    expected_plan_sha: &str,
    expected_build_outputs_sha256: &str,
    action: &str,
) -> Result<(Uuid, BTreeMap<String, bool>), ActionError> {
    let Some(document_id) = document_id else {
        return Err(ActionError::new(
            422,
            "qa_report_required",
            "content.page_open_pr requires a passing content.qa_report/1 document for the same page_plan_sha",
        ));
    };
    let document = common::load_active_document_tx(
        &mut *conn,
        tenant,
        document_id,
        "qa_report_document_id",
        action,
    )
    .await?;
    let raw = document.meta.get(QA_REPORT_KEY).cloned().ok_or_else(|| {
        ActionError::new(
            422,
            "qa_report_not_passing",
            format!("document {document_id} carries no meta.qa_report"),
        )
    })?;
    let schema = raw
        .get("schema")
        .and_then(Value::as_str)
        .unwrap_or_default();
    if schema != QA_REPORT_SCHEMA {
        return Err(ActionError::new(
            422,
            "qa_report_not_passing",
            format!("the QA report schema must be {QA_REPORT_SCHEMA}"),
        ));
    }
    let status = raw
        .get("status")
        .and_then(Value::as_str)
        .unwrap_or_default();
    if status != "pass" {
        return Err(ActionError::new(
            422,
            "qa_report_not_passing",
            format!("the QA report status is {status:?}, not \"pass\""),
        ));
    }
    let plan_sha = raw
        .get("page_plan_sha")
        .and_then(Value::as_str)
        .unwrap_or_default();
    if plan_sha != expected_plan_sha {
        return Err(ActionError::new(
            422,
            "qa_report_not_passing",
            format!(
                "the QA report binds page_plan_sha {plan_sha:?}, not the delivery plan {expected_plan_sha:?}"
            ),
        ));
    }
    let source_commit = raw
        .get("source_commit")
        .and_then(Value::as_str)
        .map(str::trim)
        .unwrap_or_default();
    if source_commit.is_empty() {
        return Err(ActionError::new(
            422,
            "qa_report_not_passing",
            "the QA report binds no source_commit",
        ));
    }
    let build_digest = raw
        .get("build_outputs_sha256")
        .and_then(Value::as_str)
        .map(str::trim)
        .unwrap_or_default();
    if build_digest.is_empty() {
        return Err(ActionError::new(
            422,
            "qa_report_not_passing",
            "the QA report binds no build_outputs_sha256",
        ));
    }
    if build_digest != expected_build_outputs_sha256 {
        return Err(ActionError::new(
            422,
            "qa_report_not_passing",
            format!(
                "the QA report binds build_outputs_sha256 {build_digest:?}, not the committed build outputs digest {expected_build_outputs_sha256:?}"
            ),
        ));
    }
    // The reported status is not trusted on its own: every recorded check must be present and
    // passing, so a report with a failed blocking check cannot claim `status: pass`.
    let recorded = recorded_qa_checks(&raw)?;
    Ok((document.id, recorded))
}

/// Invoke one existing deterministic check action through the engine with `Authority::Internal`
/// so `content.page_open_pr` recomputes the check server-side instead of trusting caller strings.
async fn run_server_check(
    ctx: &HandlerCtx,
    check_action: &'static str,
    input: Value,
    check_id: &str,
) -> Result<(), ActionError> {
    let Some(pool) = ctx.pool.as_ref() else {
        return Err(ActionError::internal());
    };
    let request = InvokeRequest {
        action: check_action.to_owned(),
        input,
        precondition: None,
        idempotency_key: None,
        approval_id: None,
        actor_id: ctx.actor_id,
        actor_kind: ctx.actor_kind.clone(),
        role: ctx.role,
        policy: ctx.policy.clone(),
        authority: Authority::Internal,
        request_id: Some(format!(
            "content.page_open_pr:check:{check_id}:{}",
            ctx.request_id.as_deref().unwrap_or("derive")
        )),
        trace_id: None,
        depth: ctx.depth.saturating_add(1),
        app_key: ctx.app_key.clone(),
        usage: None,
        credential_alias: None,
    };
    let outcome = crate::invoke::invoke(pool, crate::registry::registry(), ctx.tenant, request)
        .await
        .map_err(|error| {
            tracing::warn!(
                check = check_id,
                action = check_action,
                status = error.status,
                code = error.code,
                "content.page_open_pr: server-side check failed to run"
            );
            ActionError::new(
                422,
                "checks_not_ok",
                format!(
                    "content.page_open_pr refuses: server-side {check_id} check could not be verified ({})",
                    error.detail
                ),
            )
        })?;
    let output = outcome.body.get("output").cloned().unwrap_or(Value::Null);
    let ok = output.get("ok").and_then(Value::as_bool).unwrap_or(false);
    if !ok {
        let mut details: Vec<String> = Vec::new();
        if let Some(findings) = output.get("findings").and_then(Value::as_array) {
            for finding in findings {
                if finding.get("severity").and_then(Value::as_str) == Some("error")
                    && let Some(detail) = finding.get("detail").and_then(Value::as_str)
                {
                    details.push(detail.to_owned());
                }
            }
        }
        let detail = if details.is_empty() {
            "check returned ok=false".to_owned()
        } else {
            details.join("; ")
        };
        return Err(ActionError::new(
            422,
            "checks_not_ok",
            format!("content.page_open_pr refuses: server-side {check_id} check failed ({detail})"),
        ));
    }
    Ok(())
}

/// Verify the stored plan still binds the stored spec (schema, channel, target, locale and the
/// recorded spec content hash) and parse the spec the deterministic checks run against.
fn plan_spec_binding(
    plan: &PagePlan,
    spec_document: &DocumentRecord,
) -> Result<ContentSpec, ActionError> {
    let raw = spec_document
        .meta
        .get("page_spec")
        .cloned()
        .ok_or_else(|| {
            invalid(
                "spec_document_id",
                "plan_integrity_failed",
                "the plan's spec document carries no meta.page_spec",
            )
        })?;
    let spec: ContentSpec = serde_json::from_value(raw).map_err(|error| {
        invalid(
            "spec_document_id",
            "plan_integrity_failed",
            format!("the plan's stored page spec is not readable: {error}"),
        )
    })?;
    let fail = |detail: &str| {
        invalid(
            "plan_document_id",
            "plan_integrity_failed",
            format!("the stored page plan does not match its spec document: {detail}"),
        )
    };
    if spec.schema != PAGE_SPEC_SCHEMA_V2 {
        return Err(fail("the spec schema is not site.page_spec/2"));
    }
    if spec.channel != "website" {
        return Err(fail("the spec channel is not website"));
    }
    if spec.target.adapter.trim() != ADAPTER_NAME {
        return Err(fail("the spec target adapter is not homepage_manifest_v1"));
    }
    let spec_value = serde_json::to_value(&spec).map_err(|_| ActionError::internal())?;
    if common::content_hash(&spec_value) != plan.spec_content_hash {
        return Err(fail("spec_content_hash does not match the stored spec"));
    }
    if spec.target.page_path.as_deref().map(str::trim) != Some(plan.page_path.as_str()) {
        return Err(fail("target.page_path differs from the plan page_path"));
    }
    if spec.target.route.as_deref().map(str::trim) != Some(plan.route.as_str()) {
        return Err(fail("target.route differs from the plan route"));
    }
    if spec.locale != plan.locale {
        return Err(fail("locale differs from the plan locale"));
    }
    let mut spec_asset_root = spec
        .target
        .asset_root
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .unwrap_or("assets/pages/")
        .to_owned();
    if !spec_asset_root.ends_with('/') {
        spec_asset_root.push('/');
    }
    if spec_asset_root != plan.asset_root {
        return Err(fail("target.asset_root differs from the plan asset_root"));
    }
    let spec_index_entry = spec
        .target
        .index_entry
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_owned);
    if spec_index_entry != plan.index_entry {
        return Err(fail("target.index_entry differs from the plan index_entry"));
    }
    Ok(spec)
}

/// Recompute the copy, evidence, figure, seo and caveats checks server-side from the stored spec
/// (and the brief's caveats) through the existing deterministic check actions.
async fn recompute_required_checks(
    ctx: &HandlerCtx,
    spec: &ContentSpec,
    caveats: &[String],
) -> Result<(), ActionError> {
    let spec_value = serde_json::to_value(spec).map_err(|_| ActionError::internal())?;
    let ledger_document_id = spec
        .evidence
        .as_ref()
        .and_then(|evidence| evidence.ledger_document_id);
    let route = spec
        .target
        .route
        .as_deref()
        .map(str::trim)
        .unwrap_or_default();
    run_server_check(
        ctx,
        "content.copy_check",
        json!({
            "content_plan": spec_value.clone(),
            "adapter": ADAPTER_NAME,
            "caveats": caveats,
            "ledger_document_id": ledger_document_id,
        }),
        "copy",
    )
    .await?;
    run_server_check(
        ctx,
        "content.evidence_check",
        json!({
            "content_plan": spec_value.clone(),
            "caveats": caveats,
            "ledger_document_id": ledger_document_id,
        }),
        "evidence",
    )
    .await?;
    run_server_check(
        ctx,
        "content.seo_a11y_check",
        json!({
            "content_plan": spec_value,
            "route": route,
            "i18n": spec.i18n.clone(),
        }),
        "seo",
    )
    .await?;
    if let Some(figure_plan_document_id) = spec.figure_plan_document_id {
        run_server_check(
            ctx,
            "content.figure_check",
            json!({"figure_plan_document_id": figure_plan_document_id}),
            "figure",
        )
        .await?;
    } else if spec.blocks.iter().any(|block| {
        matches!(
            block.kind.as_str(),
            "figure" | "image" | "screenshot" | "still"
        )
    }) {
        return Err(ActionError::new(
            422,
            "checks_not_ok",
            "content.page_open_pr refuses: server-side figure check failed (the spec carries a figure block without a figure_plan_document_id)",
        ));
    }
    if caveats.is_empty() {
        return Err(ActionError::new(
            422,
            "checks_not_ok",
            "content.page_open_pr refuses: server-side caveats check failed (the content brief carries no caveats)",
        ));
    }
    Ok(())
}

/// Refuse when the live delivery branch head has moved away from the commit the delivery record
/// (and its approval target) binds. Returns the live head, which equals `record.commit_sha`.
async fn require_live_head_matches_record(
    github: &GitHub,
    repo: &RepoRef,
    record: &DeliveryRecord,
    action: &'static str,
) -> Result<String, ActionError> {
    let Some(expected) = record
        .commit_sha
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return Err(conflict(
            "commit_missing",
            "the delivery record binds no commit sha; branch head cannot be verified",
        ));
    };
    let live = match github.branch_head(repo, &record.branch).await {
        Ok(sha) => sha,
        Err(GitHubError::NotFound { .. }) => {
            return Err(conflict(
                "branch_head_mismatch",
                format!(
                    "the delivery branch {:?} for plan {} no longer exists; expected the approved commit {expected}",
                    record.branch, record.plan_sha
                ),
            ));
        }
        Err(error) => return Err(crate::blog::github_failure(action, error)),
    };
    if live != expected {
        return Err(conflict(
            "branch_head_mismatch",
            format!(
                "the delivery branch {:?} is at {live}, not the approved commit {expected} for plan {}; the branch moved after approval and is refused",
                record.branch, record.plan_sha
            ),
        ));
    }
    Ok(live)
}

async fn require_brief_caveats_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    plan_document_id: Uuid,
    action: &str,
) -> Result<(DocumentRecord, Vec<String>), ActionError> {
    let plan_document = common::load_active_document_tx(
        &mut *conn,
        tenant,
        plan_document_id,
        "plan_document_id",
        action,
    )
    .await?;
    let raw = plan_document
        .meta
        .get(PAGE_PLAN_KEY)
        .cloned()
        .ok_or_else(ActionError::internal)?;
    let plan: PagePlan = serde_json::from_value(raw).map_err(|_| ActionError::internal())?;
    let spec_id = Uuid::parse_str(&plan.spec_document_id).map_err(|_| {
        invalid(
            "spec_document_id",
            "caveats_missing",
            "content.page_open_pr refuses: the plan names no readable spec document",
        )
    })?;
    let spec_document = match common::load_active_document_tx(
        &mut *conn,
        tenant,
        spec_id,
        "spec_document_id",
        action,
    )
    .await
    {
        Ok(document) => document,
        Err(error) if error.status == 404 || error.code == "action-invalid-input" => {
            return Err(invalid(
                "spec_document_id",
                "caveats_missing",
                "content.page_open_pr refuses: the spec document is missing or inactive",
            ));
        }
        Err(error) => return Err(error),
    };
    let Some(brief_id) = spec_document
        .meta
        .get("page_spec")
        .and_then(|spec| spec.pointer("/brief/document_id"))
        .and_then(Value::as_str)
        .and_then(|raw| Uuid::parse_str(raw).ok())
    else {
        return Err(invalid(
            "brief_document_id",
            "caveats_missing",
            "content.page_open_pr refuses: the page spec cites no content brief document",
        ));
    };
    let brief = match common::load_active_document_tx(
        &mut *conn,
        tenant,
        brief_id,
        "brief_document_id",
        action,
    )
    .await
    {
        Ok(document) => document,
        Err(error) if error.status == 404 || error.code == "action-invalid-input" => {
            return Err(invalid(
                "brief_document_id",
                "caveats_missing",
                "content.page_open_pr refuses: the cited content brief is missing or inactive",
            ));
        }
        Err(error) => return Err(error),
    };
    let caveats: Vec<String> = brief
        .meta
        .get("content_brief")
        .and_then(|brief| brief.get("caveats"))
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter_map(|item| item.as_str())
                .map(str::trim)
                .filter(|value| !value.is_empty())
                .map(str::to_owned)
                .collect()
        })
        .unwrap_or_default();
    if caveats.is_empty() {
        Err(ActionError::new(
            422,
            "caveats_missing",
            "content.page_open_pr refuses: the content brief carries no caveats",
        ))
    } else {
        Ok((spec_document, caveats))
    }
}

fn content_link_item(link: &crate::site::page_spec::ContentLink) -> Option<PublicLinkItem> {
    let url = link
        .url
        .as_deref()
        .or(link.href.as_deref())
        .or(link.target.as_deref())
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_owned);
    let label = link
        .label
        .clone()
        .or_else(|| link.text.clone())
        .or_else(|| link.title.clone());
    if url.is_none() && link.repository_id.is_none() {
        return None;
    }
    Some(PublicLinkItem {
        kind: link.kind.clone(),
        label,
        url,
        href: None,
        repository: link.repository_id.clone(),
        chip: None,
    })
}

fn looks_like_repo_slug(value: &str) -> bool {
    let mut parts = value.split('/');
    let (Some(owner), Some(name), None) = (parts.next(), parts.next(), parts.next()) else {
        return false;
    };
    !owner.is_empty()
        && !name.is_empty()
        && !value
            .chars()
            .any(|ch| ch.is_whitespace() || ch.is_control())
}

fn spec_links(spec_document: &DocumentRecord) -> Result<Vec<PublicLinkItem>, ActionError> {
    let raw = spec_document
        .meta
        .get("page_spec")
        .cloned()
        .ok_or_else(|| {
            invalid(
                "spec_document_id",
                "not_a_page_spec",
                "the spec document carries no meta.page_spec",
            )
        })?;
    let spec: ContentSpec = serde_json::from_value(raw).map_err(|error| {
        invalid(
            "spec_document_id",
            "not_a_page_spec",
            format!("the stored page spec is not readable: {error}"),
        )
    })?;
    let mut links: Vec<PublicLinkItem> = Vec::new();
    for link in &spec.links {
        if let Some(item) = content_link_item(link) {
            links.push(item);
        }
    }
    for asset in &spec.assets {
        if let Some(url) = asset
            .url
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
        {
            links.push(PublicLinkItem {
                kind: Some("external".to_owned()),
                label: asset.alt.clone().or_else(|| Some(asset.id.clone())),
                url: Some(url.to_owned()),
                href: None,
                repository: None,
                chip: None,
            });
        }
    }
    for block in &spec.blocks {
        for link in &block.links {
            if let Some(item) = content_link_item(link) {
                links.push(item);
            }
        }
        for url in [
            block.url.as_deref(),
            block.href.as_deref(),
            block.src.as_deref(),
            block.link.as_deref(),
        ]
        .into_iter()
        .flatten()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        {
            links.push(PublicLinkItem {
                kind: None,
                label: block.title.clone().or_else(|| Some(block.id.clone())),
                url: Some(url.to_owned()),
                href: None,
                repository: None,
                chip: None,
            });
        }
        for item in &block.items {
            for url in [
                item.url.as_deref(),
                item.href.as_deref(),
                item.link.as_deref(),
            ]
            .into_iter()
            .flatten()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            {
                links.push(PublicLinkItem {
                    kind: None,
                    label: item.title.clone().or_else(|| item.label.clone()),
                    url: Some(url.to_owned()),
                    href: None,
                    repository: None,
                    chip: None,
                });
            }
        }
        for chip in &block.chips {
            let trimmed = chip.trim();
            if trimmed.is_empty() {
                continue;
            }
            let lower = trimmed.to_ascii_lowercase();
            if trimmed.starts_with('/')
                || lower.starts_with("http://")
                || lower.starts_with("https://")
            {
                links.push(PublicLinkItem {
                    kind: None,
                    label: Some(trimmed.to_owned()),
                    url: Some(trimmed.to_owned()),
                    href: None,
                    repository: None,
                    chip: None,
                });
            } else if looks_like_repo_slug(trimmed) {
                links.push(PublicLinkItem {
                    kind: Some("chip".to_owned()),
                    label: Some(trimmed.to_owned()),
                    url: None,
                    href: None,
                    repository: Some(trimmed.to_owned()),
                    chip: Some(trimmed.to_owned()),
                });
            }
        }
    }
    Ok(links)
}

/// Open or adopt exactly one non-draft PR for a committed delivery branch. Never merges.
#[crate::action(
    name = "content.page_open_pr",
    version = 1,
    kind = "internal",
    scopes = ["projects:write", "documents:write"],
    idempotent = false,
    timeout_ms = 120000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn content_page_open_pr(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: PageOpenPrIn,
) -> Result<PageOpenPrOut, ActionError> {
    let action = "content.page_open_pr";
    let (delivery_document, mut record) =
        load_delivery_tx(&mut *tx, ctx.tenant, input.delivery_document_id, action).await?;
    if record.status == "closed" {
        return Err(conflict(
            "delivery_closed",
            "the delivery record is closed; a new delivery requires a new commit",
        ));
    }
    let plan_document_id =
        Uuid::parse_str(&record.plan_document_id).map_err(|_| ActionError::internal())?;
    let (plan_document, plan) =
        load_plan_tx(&mut *tx, ctx.tenant, plan_document_id, action).await?;
    if plan.page_plan_sha != record.plan_sha {
        return Err(conflict(
            "adopted_plan_changed",
            format!(
                "the delivery branch carries plan {}, but the plan document is {}; a changed plan is refused",
                record.plan_sha, plan.page_plan_sha
            ),
        ));
    }
    validate_checks(input.checks.as_ref())?;
    let (spec_document, caveats) =
        require_brief_caveats_tx(&mut *tx, ctx.tenant, plan_document.id, action).await?;
    let spec = plan_spec_binding(&plan, &spec_document)?;
    let spec_link_items = spec_links(&spec_document)?;
    let expected_build_outputs_sha256 = record.build_outputs_sha256.clone().ok_or_else(|| {
        conflict(
            "delivery_integrity_failed",
            "the delivery record carries no committed build outputs digest; refusing to open a PR",
        )
    })?;
    let (qa_report_id, recorded_checks) = validate_qa_report_tx(
        &mut *tx,
        ctx.tenant,
        input.qa_report_document_id,
        &record.plan_sha,
        &expected_build_outputs_sha256,
        action,
    )
    .await?;
    validate_checks_against_recorded(input.checks.as_ref(), &recorded_checks)?;
    recompute_required_checks(&ctx, &spec, &caveats).await?;

    let story = input.story.as_ref().ok_or_else(|| {
        ActionError::new(
            422,
            "story_required",
            "content.page_open_pr requires the BDD story (As a / I want / so that)",
        )
    })?;
    if story.role.trim().is_empty()
        || story.capability.trim().is_empty()
        || story.value.trim().is_empty()
    {
        return Err(invalid(
            "story",
            "required",
            "the BDD story needs role, capability and value",
        ));
    }
    if input.dod_evidence.is_empty() {
        return Err(ActionError::new(
            422,
            "dod_evidence_required",
            "content.page_open_pr requires per-scenario DoD evidence",
        ));
    }
    if input
        .dod_evidence
        .iter()
        .any(|row| row.scenario.trim().is_empty() || row.evidence.trim().is_empty())
    {
        return Err(invalid(
            "dod_evidence",
            "required",
            "every DoD evidence row needs a scenario and evidence",
        ));
    }

    let requires_approval = record.requires_approval || input.requires_approval.unwrap_or(false);
    let approval_id = if requires_approval || input.approval_id.is_some() {
        let target = delivery_gate_target(
            &delivery_document.id.to_string(),
            &record.plan_sha,
            record.commit_sha.as_deref(),
        );
        // The gate target binds the immutable plan sha and commit sha. The delivery record's
        // `updated_at` moves on `pr_opened`/`pr_adopted` bookkeeping writes performed under this
        // very approval, so freshness binds to the record's content commit instead; otherwise an
        // idempotent repeat adopt with the same approval would always be rejected as stale.
        let gate_id = require_human_gate_tx(
            &mut *tx,
            ctx.tenant,
            PAGE_OPEN_PR_GATE,
            &target,
            input.approval_id,
            delivery_document.created_at,
            &[
                plan_document.created_by,
                plan_document.updated_by,
                delivery_document.created_by,
                delivery_document.updated_by,
            ],
            action,
        )
        .await?;
        Some(gate_id.to_string())
    } else {
        None
    };

    let mut body = String::new();
    body.push_str(&format!(
        "## User story\n\nAs a {}, I want {}, so that {}.\n\n",
        story.role.trim(),
        story.capability.trim(),
        story.value.trim()
    ));
    body.push_str("## Definition of done\n\n| Scenario | Evidence |\n|---|---|\n");
    for row in &input.dod_evidence {
        body.push_str(&format!(
            "| `{}` | {} |\n",
            row.scenario.trim(),
            row.evidence.trim().replace('|', "\\|")
        ));
    }
    body.push_str(&format!("\nplan: `{}`\n", record.plan_sha));
    if let Some(issue) = input.closes_issue {
        body.push_str(&format!("\nCloses #{issue}\n"));
    }
    body.push_str(
        "\nThis PR is the human gate. Conveyor never merges it; merge and cleanup are separately \
         approved human-gated actions.\n",
    );
    let title = input
        .title
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_owned)
        .unwrap_or_else(|| format!("content: {}", plan.title));

    let repository_id =
        Uuid::parse_str(&record.repository_id).map_err(|_| ActionError::internal())?;
    let (repo, github) = common::open_repository_github_tx(
        &mut *tx,
        ctx.tenant,
        repository_id,
        &ctx.sources.github_api_base,
        action,
    )
    .await?;
    // The approval and delivery record bind `record.commit_sha`; refuse before opening or
    // adopting a PR when the live branch head moved after approval.
    require_live_head_matches_record(&github, &repo, &record, action).await?;

    // Governance: full public-link policy (host, visibility, fork, licence) runs before a PR
    // opens, reading GitHub metadata for every repository the spec links to.
    let (allowed_hosts, allowed_licenses) = configured_allowlists_tx(&mut *tx, ctx.tenant).await?;
    let mut link_metadata: BTreeMap<String, RepositoryMetadataIn> = BTreeMap::new();
    let mut link_not_found: BTreeSet<String> = BTreeSet::new();
    for slug in repository_slugs_for(&spec_link_items) {
        let Some(repo_ref) = RepoRef::parse_slug(&slug) else {
            continue;
        };
        match github.repository_metadata(&repo_ref).await {
            Ok(remote) => {
                link_metadata.insert(
                    slug.clone(),
                    RepositoryMetadataIn {
                        repository: Some(slug.clone()),
                        private: remote.private,
                        fork: remote.fork,
                        license: remote.license,
                        default_branch: Some(remote.default_branch),
                        html_url: Some(remote.html_url),
                    },
                );
            }
            Err(GitHubError::NotFound { .. }) => {
                link_not_found.insert(slug.clone());
            }
            Err(error) => return Err(crate::blog::github_failure(action, error)),
        }
    }
    let link_findings = evaluate_links(
        &spec_link_items,
        &link_metadata,
        &link_not_found,
        &allowed_hosts,
        &allowed_licenses,
    );
    if !link_findings.is_empty() {
        let names: Vec<String> = link_findings
            .iter()
            .map(|finding| format!("{}:{}", finding.code, finding.subject))
            .collect();
        return Err(ActionError::new(
            422,
            "public_link_check_failed",
            format!(
                "content.page_open_pr refuses: public link check failed ({})",
                names.join(", ")
            ),
        ));
    }

    // Adoption: an open PR whose head is the same repository and branch, targeted at the same
    // base, and carrying the same plan is adopted; a different plan is refused. No second PR is
    // ever opened, and a fork PR with the same branch name is never adopted.
    let open = github
        .list_pulls_for_branch(&repo, &record.branch)
        .await
        .map_err(|error| crate::blog::github_failure(action, error))?;
    let same_repo_pull = open.iter().find(|pull| {
        let label_ok = pull
            .head
            .label
            .split_once(':')
            .is_some_and(|(owner, branch)| {
                owner.eq_ignore_ascii_case(&repo.owner) && branch == record.branch
            });
        let base_label_ok = pull.base.label.is_empty()
            || pull
                .base
                .label
                .split_once(':')
                .is_some_and(|(owner, _)| owner.eq_ignore_ascii_case(&repo.owner));
        pull.head.ref_name == record.branch
            && label_ok
            && base_label_ok
            && (pull.base.ref_name.is_empty() || pull.base.ref_name == record.base)
    });
    if let Some(pull) = same_repo_pull {
        if !body_names_plan(pull.body.as_deref(), &record.plan_sha) {
            return Err(conflict(
                "adopted_plan_changed",
                format!(
                    "PR #{} already covers {} with a different plan; a changed plan on an open branch is refused",
                    pull.number, record.branch
                ),
            ));
        }
        let expected_head = record.commit_sha.as_deref().unwrap_or_default();
        if !pull.head.sha.is_empty() && pull.head.sha != expected_head {
            return Err(conflict(
                "branch_head_mismatch",
                format!(
                    "PR #{} head is {}, not the approved commit {expected_head} for plan {}; refusing to adopt a moved branch",
                    pull.number, pull.head.sha, record.plan_sha
                ),
            ));
        }
        let changed = record.status != "pr_open"
            || record.pr_number != Some(pull.number)
            || record.pr_url.as_deref() != Some(pull.html_url.as_str())
            || record.open_pr_approval_id != approval_id;
        if changed {
            record.status = "pr_open".to_owned();
            record.pr_number = Some(pull.number);
            record.pr_url = Some(pull.html_url.clone());
            record.open_pr_approval_id = approval_id.clone();
            update_delivery_tx(
                &mut *tx,
                &ctx,
                &delivery_document,
                &record,
                "pr_adopted",
                action,
            )
            .await?;
        }
        return Ok(PageOpenPrOut {
            delivery_document_id: delivery_document.id.to_string(),
            pr_number: pull.number,
            pr_url: pull.html_url.clone(),
            branch: record.branch.clone(),
            plan_sha: record.plan_sha.clone(),
            adopted: true,
            draft: false,
            merged: false,
            body: pull.body.clone().unwrap_or_default(),
            files: record.files.clone(),
            approval_id,
            delivery_status: record.status.clone(),
        });
    }

    let pull = github
        .open_pull(&repo, &title, &body, &record.branch, &record.base)
        .await
        .map_err(|error| crate::blog::github_failure(action, error))?;
    record.status = "pr_open".to_owned();
    record.pr_number = Some(pull.number);
    record.pr_url = Some(pull.html_url.clone());
    record.open_pr_approval_id = approval_id.clone();
    update_delivery_tx(
        &mut *tx,
        &ctx,
        &delivery_document,
        &record,
        "pr_opened",
        action,
    )
    .await?;
    common::append_event_tx(
        &mut *tx,
        ctx.tenant,
        "content_page.pr_opened",
        "content_page",
        delivery_document.id,
        json!({
            "delivery_document_id": delivery_document.id,
            "plan_sha": record.plan_sha,
            "branch": record.branch,
            "pr_number": pull.number,
            "pr_url": pull.html_url,
            "draft": false,
            "qa_report_document_id": qa_report_id,
            "closes_issue": input.closes_issue,
        }),
    )
    .await?;
    Ok(PageOpenPrOut {
        delivery_document_id: delivery_document.id.to_string(),
        pr_number: pull.number,
        pr_url: pull.html_url,
        branch: record.branch,
        plan_sha: record.plan_sha,
        adopted: false,
        draft: false,
        merged: false,
        body,
        files: record.files,
        approval_id,
        delivery_status: record.status,
    })
}

// ── content.page_status ───────────────────────────────────────────────────────────────────

/// `content.page_status` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PageStatusIn {
    /// The delivery record document id.
    pub delivery_document_id: Uuid,
}

/// One check run in the status read.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct CheckRunOut {
    /// The check name.
    pub name: String,
    /// `queued | in_progress | completed | …`.
    pub status: String,
    /// `success | failure | …` when completed.
    pub conclusion: Option<String>,
}

/// `content.page_status` output: one bounded read, no wait loop.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct PageStatusOut {
    /// The delivery record document id.
    pub delivery_document_id: String,
    /// The delivery record status.
    pub delivery_status: String,
    /// The head branch.
    pub branch: String,
    /// The branch head sha, when readable.
    pub head_sha: Option<String>,
    /// The PR number, when opened.
    pub pr_number: Option<u64>,
    /// The PR state (`open`, `closed`), when opened.
    pub pr_state: Option<String>,
    /// Whether the PR is merged.
    pub merged: bool,
    /// The merge commit sha, when merged.
    pub merge_commit_sha: Option<String>,
    /// The check runs on the head commit.
    pub check_runs: Vec<CheckRunOut>,
    /// Whether every observed check run completed successfully.
    pub checks_ok: bool,
    /// How many check runs were pending or in progress.
    pub pending_checks: usize,
    /// Always `true`: exactly one bounded read, no wait loop.
    pub bounded: bool,
    /// The number of GitHub reads the single bounded status read made.
    pub reads: u32,
    /// The page-plan sha.
    pub plan_sha: String,
}

/// Read branch head, PR state and check runs once — no wait loop.
#[crate::action(
    name = "content.page_status",
    version = 1,
    kind = "internal",
    scopes = ["documents:read", "integrations:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn content_page_status(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: PageStatusIn,
) -> Result<PageStatusOut, ActionError> {
    let action = "content.page_status";
    let (_delivery_document, record) =
        load_delivery_tx(&mut *tx, ctx.tenant, input.delivery_document_id, action).await?;
    let repository_id =
        Uuid::parse_str(&record.repository_id).map_err(|_| ActionError::internal())?;
    let repository = store::repository::get_repository_tx(&mut *tx, ctx.tenant, repository_id)
        .await
        .map_err(|error| {
            tracing::error!(%error, action, "read repository");
            ActionError::internal()
        })?
        .ok_or_else(|| ActionError::resource_not_found("such repository"))?;
    let repo = RepoRef::parse(&repository.url).ok_or_else(|| {
        ActionError::new(
            422,
            "publish_not_configured",
            "the delivery target must be a GitHub repository URL",
        )
    })?;
    // A read action must never open the repository's sealed write credential; it reads through
    // the tenant's read-only `github.token` secret and writes nothing (no outbox event).
    let github =
        common::tenant_github_read_tx(&mut *tx, ctx.tenant, &ctx.sources.github_api_base, action)
            .await?;
    let mut reads: u32 = 0;
    let head_sha = match github.branch_head(&repo, &record.branch).await {
        Ok(sha) => Some(sha),
        Err(GitHubError::NotFound { .. }) => None,
        Err(error) => return Err(crate::blog::github_failure(action, error)),
    };
    reads += 1;
    let mut pr_state = None;
    let mut merged = record.status == "closed";
    let mut merge_commit_sha = record.merge_commit_sha.clone();
    let mut checked_sha = head_sha.clone().or_else(|| record.commit_sha.clone());
    if let Some(number) = record.pr_number {
        let pull = github
            .get_pull(&repo, number)
            .await
            .map_err(|error| crate::blog::github_failure(action, error))?;
        reads += 1;
        pr_state = Some(pull.state.clone());
        merged = pull.merged;
        if pull.merge_commit_sha.is_some() {
            merge_commit_sha = pull.merge_commit_sha.clone();
        }
        if !pull.head.sha.is_empty() {
            checked_sha = Some(pull.head.sha.clone());
        }
    }
    let check_runs = if let Some(sha) = checked_sha.as_deref() {
        let runs = github
            .check_runs(&repo, sha)
            .await
            .map_err(|error| crate::blog::github_failure(action, error))?;
        reads += 1;
        runs.into_iter()
            .map(|run| CheckRunOut {
                name: run.name,
                status: run.status,
                conclusion: run.conclusion,
            })
            .collect::<Vec<CheckRunOut>>()
    } else {
        Vec::new()
    };
    let pending_checks = check_runs
        .iter()
        .filter(|run| run.status != "completed")
        .count();
    let checks_ok = !check_runs.is_empty()
        && check_runs
            .iter()
            .all(|run| run.status == "completed" && run.conclusion.as_deref() == Some("success"));
    Ok(PageStatusOut {
        delivery_document_id: input.delivery_document_id.to_string(),
        delivery_status: record.status,
        branch: record.branch,
        head_sha,
        pr_number: record.pr_number,
        pr_state,
        merged,
        merge_commit_sha,
        check_runs,
        checks_ok,
        pending_checks,
        bounded: true,
        reads,
        plan_sha: record.plan_sha,
    })
}

// ── content.page_merge and content.page_cleanup ───────────────────────────────────────────

/// `content.page_merge` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PageMergeIn {
    /// The delivery record document id.
    pub delivery_document_id: Uuid,
    /// The approved `content.page_merge` gate id (explicitly required; never automatic).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub approval_id: Option<Uuid>,
}

/// `content.page_merge` output.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct PageMergeOut {
    /// The delivery record document id.
    pub delivery_document_id: String,
    /// The PR number.
    pub pr_number: u64,
    /// The head branch.
    pub branch: String,
    /// Whether the PR was enqueued on the merge queue.
    pub queued: bool,
    /// The merge-queue state GitHub returned.
    pub state: String,
    /// The merge-queue position, when reported.
    pub position: Option<u64>,
    /// The approving gate id.
    pub approval_id: String,
    /// Always `true`: merge-queue semantics, not a direct merge commit.
    pub merge_queue: bool,
    /// Always `false`: never automatic.
    pub automatic: bool,
    /// The delivery record status.
    pub delivery_status: String,
}

/// Enqueue a delivery PR on GitHub's merge queue behind an explicit approved human gate.
#[crate::action(
    name = "content.page_merge",
    version = 1,
    kind = "internal",
    scopes = ["projects:write", "documents:write"],
    idempotent = false,
    timeout_ms = 60000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn content_page_merge(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: PageMergeIn,
) -> Result<PageMergeOut, ActionError> {
    let action = "content.page_merge";
    let (delivery_document, mut record) =
        load_delivery_tx(&mut *tx, ctx.tenant, input.delivery_document_id, action).await?;
    if record.status == "closed" {
        return Err(conflict(
            "delivery_closed",
            "the delivery is already closed",
        ));
    }
    let Some(pr_number) = record.pr_number else {
        return Err(conflict(
            "pr_missing",
            "content.page_merge needs an open delivery PR; run content.page_open_pr first",
        ));
    };
    let target = delivery_gate_target(
        &delivery_document.id.to_string(),
        &record.plan_sha,
        record.commit_sha.as_deref(),
    );
    let authors =
        delivery_author_ids_tx(&mut *tx, ctx.tenant, &delivery_document, &record, action).await?;
    let gate_id = require_human_gate_tx(
        &mut *tx,
        ctx.tenant,
        PAGE_MERGE_GATE,
        &target,
        input.approval_id,
        delivery_document.updated_at,
        &authors,
        action,
    )
    .await?;
    let repository_id =
        Uuid::parse_str(&record.repository_id).map_err(|_| ActionError::internal())?;
    let (repo, github) = common::open_repository_github_tx(
        &mut *tx,
        ctx.tenant,
        repository_id,
        &ctx.sources.github_api_base,
        action,
    )
    .await?;
    // The merge approval binds `record.commit_sha`; read the live branch head and refuse when it
    // moved, and pass the approved commit (not an arbitrary live sha) as the expected PR head.
    require_live_head_matches_record(&github, &repo, &record, action).await?;
    let expected_head = record
        .commit_sha
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .ok_or_else(|| {
            conflict(
                "commit_missing",
                "the delivery record binds no commit sha; refusing to enqueue the merge",
            )
        })?;
    let mut excluded: Vec<Uuid> = authors.into_iter().flatten().collect();
    excluded.push(ctx.actor_id);
    crate::protected_merge::require(
        &mut *tx,
        ctx.tenant,
        &ctx.sources,
        crate::protected_merge::Merge {
            repo: &repo.slug(),
            number: pr_number,
            head: Some(expected_head),
        },
        &excluded,
    )
    .await?;
    let entry = github
        .enqueue_pull(&repo, pr_number, expected_head)
        .await
        .map_err(|error| match error {
            GitHubError::Validation { status, body } => conflict(
                "merge_queue_refused",
                format!("GitHub refused the merge-queue entry ({status}): {body}"),
            ),
            other => crate::blog::github_failure(action, other),
        })?;
    record.status = "merge_queued".to_owned();
    record.merge_approval_id = Some(gate_id.to_string());
    record.merge_queue_position = entry.position;
    record.merge_state = Some(entry.state.clone());
    update_delivery_tx(
        &mut *tx,
        &ctx,
        &delivery_document,
        &record,
        "merge_queued",
        action,
    )
    .await?;
    common::append_event_tx(
        &mut *tx,
        ctx.tenant,
        "content_page.merge_queued",
        "content_page",
        delivery_document.id,
        json!({
            "delivery_document_id": delivery_document.id,
            "pr_number": pr_number,
            "approval_id": gate_id,
            "state": entry.state,
            "position": entry.position,
            "automatic": false,
        }),
    )
    .await?;
    Ok(PageMergeOut {
        delivery_document_id: delivery_document.id.to_string(),
        pr_number,
        branch: record.branch,
        queued: true,
        state: entry.state,
        position: entry.position,
        approval_id: gate_id.to_string(),
        merge_queue: true,
        automatic: false,
        delivery_status: record.status,
    })
}

/// `content.page_cleanup` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PageCleanupIn {
    /// The delivery record document id.
    pub delivery_document_id: Uuid,
    /// The approved `content.page_cleanup` gate id (human-gated, distinct reviewer).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub approval_id: Option<Uuid>,
}

/// `content.page_cleanup` output.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct PageCleanupOut {
    /// The delivery record document id.
    pub delivery_document_id: String,
    /// The head branch removed.
    pub branch: String,
    /// Whether the branch ref was actually deleted.
    pub removed: bool,
    /// The PR number.
    pub pr_number: u64,
    /// Whether the PR is merged (must be true).
    pub merged: bool,
    /// The merge commit sha.
    pub merge_commit_sha: Option<String>,
    /// The delivery status (always `closed`).
    pub status: String,
    /// The stated retention policy.
    pub retention_policy: String,
}

/// After merge, remove the head branch and record the delivery closed under the retention policy.
#[crate::action(
    name = "content.page_cleanup",
    version = 1,
    kind = "internal",
    scopes = ["projects:write", "documents:write"],
    idempotent = false,
    timeout_ms = 60000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn content_page_cleanup(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: PageCleanupIn,
) -> Result<PageCleanupOut, ActionError> {
    let action = "content.page_cleanup";
    let (delivery_document, mut record) =
        load_delivery_tx(&mut *tx, ctx.tenant, input.delivery_document_id, action).await?;
    let Some(pr_number) = record.pr_number else {
        return Err(conflict(
            "pr_missing",
            "content.page_cleanup needs a merged delivery PR",
        ));
    };
    let target = delivery_gate_target(
        &delivery_document.id.to_string(),
        &record.plan_sha,
        record.commit_sha.as_deref(),
    );
    let authors =
        delivery_author_ids_tx(&mut *tx, ctx.tenant, &delivery_document, &record, action).await?;
    require_human_gate_tx(
        &mut *tx,
        ctx.tenant,
        PAGE_CLEANUP_GATE,
        &target,
        input.approval_id,
        delivery_document.updated_at,
        &authors,
        action,
    )
    .await?;
    if !record.branch.starts_with("content/")
        || record.branch.len() <= "content/".len()
        || record.branch == record.base
        || is_protected_path(&record.branch)
    {
        return Err(conflict(
            "unsafe_branch",
            "the delivery record's branch is not a removable content delivery branch",
        ));
    }
    let repository_id =
        Uuid::parse_str(&record.repository_id).map_err(|_| ActionError::internal())?;
    let (repo, github) = common::open_repository_github_tx(
        &mut *tx,
        ctx.tenant,
        repository_id,
        &ctx.sources.github_api_base,
        action,
    )
    .await?;
    let pull = github
        .get_pull(&repo, pr_number)
        .await
        .map_err(|error| crate::blog::github_failure(action, error))?;
    if !pull.merged {
        return Err(conflict(
            "not_merged",
            format!("PR #{pr_number} is not merged; cleanup only runs after merge"),
        ));
    }
    if !pull.head.ref_name.is_empty() && pull.head.ref_name != record.branch {
        return Err(conflict(
            "pr_branch_mismatch",
            format!(
                "PR #{pr_number} has head {:?}, not the delivery branch {:?}; refusing cleanup",
                pull.head.ref_name, record.branch
            ),
        ));
    }
    if !pull.base.ref_name.is_empty() && pull.base.ref_name != record.base {
        return Err(conflict(
            "pr_base_mismatch",
            format!(
                "PR #{pr_number} targets {:?}, not the delivery base {:?}; refusing cleanup",
                pull.base.ref_name, record.base
            ),
        ));
    }
    let removed = match github.delete_ref(&repo, &record.branch).await {
        Ok(()) => true,
        Err(GitHubError::NotFound { .. }) => false,
        Err(error) => return Err(crate::blog::github_failure(action, error)),
    };
    record.status = "closed".to_owned();
    record.merge_commit_sha = pull
        .merge_commit_sha
        .clone()
        .or_else(|| record.merge_commit_sha.clone());
    record.retention_policy = Some(DELIVERY_RETENTION_POLICY.to_owned());
    update_delivery_tx(
        &mut *tx,
        &ctx,
        &delivery_document,
        &record,
        "delivery_closed",
        action,
    )
    .await?;
    common::append_event_tx(
        &mut *tx,
        ctx.tenant,
        "content_page.closed",
        "content_page",
        delivery_document.id,
        json!({
            "delivery_document_id": delivery_document.id,
            "branch": record.branch,
            "removed": removed,
            "pr_number": pr_number,
            "merged": pull.merged,
            "merge_commit_sha": record.merge_commit_sha,
            "retention_policy": record.retention_policy,
        }),
    )
    .await?;
    Ok(PageCleanupOut {
        delivery_document_id: delivery_document.id.to_string(),
        branch: record.branch,
        removed,
        pr_number,
        merged: true,
        merge_commit_sha: record.merge_commit_sha,
        status: "closed".to_owned(),
        retention_policy: DELIVERY_RETENTION_POLICY.to_owned(),
    })
}
