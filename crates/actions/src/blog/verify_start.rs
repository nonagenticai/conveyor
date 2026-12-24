#![forbid(unsafe_code)]
//! `blog.verify_start` — the entry that reads the publish PR and starts `blog.verify_retrieval`
//! pinned to the merge SHA, once the PR is merged and its checks are finished.
//!
//! The article process ends at publish: the merge itself and the verify start are outside the
//! run (conveyor has no merge-event hook), so a caller invokes this entry after a human merges the
//! PR. The entry reads the PR through the same `blog.pr_status` reader the status action uses:
//!
//! * any check still unfinished ⇒ the verdict is `pending`, never success, and no verify starts;
//! * no merged SHA (or the PR is not merged) ⇒ typed `409 pr_not_merged` refusal, no verify starts;
//! * merged with a merge SHA and checks finished ⇒ starts `blog.verify_retrieval` with that merge
//!   SHA, returning its fire-and-stop result.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::invoke::{ActionError, HandlerCtx};
use crate::spec::HandlerOutput;

use super::pr_status::{BlogPrStatusIn, PrCheckOut, read_pr_status};
use super::verify::{
    ChatCheckIn, VerifyRetrievalIn, VerifyRetrievalOut, preflight_verify_endpoints,
    validate_verify_fields, verify_retrieval_core,
};

/// `blog.verify_start` input: the publish PR plus the retrieval-verification fields forwarded to
/// `blog.verify_retrieval` once the PR is merged and its checks finish.
#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct VerifyStartIn {
    /// The `repository` row the merged PR lives in.
    pub repository_id: Uuid,
    /// The PR number whose merge is verified.
    pub pr_number: u64,
    /// The article slug (the four publish paths derive from it).
    pub slug: String,
    /// The canonical page URL the sitemap must carry and the answer must cite.
    pub page_url: String,
    /// The care-bus knowledge source id (a UUID).
    pub knowledge_source_id: String,
    /// The care-bus tenant the knowledge source lives in (the site's `KNOWLEDGE_TENANT_ID`),
    /// sent as `X-Active-Tenant-Id`; a bare non-nil UUID distinct from conveyor's tenant.
    pub knowledge_tenant_id: String,
    /// The care-bus knowledge service base URL; must be https on the allowed site origin
    /// (`https://cust.nonagentic.ai`).
    pub site_base: String,
    /// The sealed tenant secret (by name) whose value is the care-bus knowledge refresh key
    /// (`Authorization: Bearer`); must name an allowed site secret (`site.token`).
    pub bearer_secret: String,
    /// The site chat check; without it verification records `UNVERIFIED` rather than success.
    #[serde(default)]
    pub chat: Option<ChatCheckIn>,
    /// A resync run id from an earlier fire. Present ⇒ this is the bounded re-query.
    #[serde(default)]
    pub resync_run_id: Option<String>,
}

impl VerifyStartIn {
    fn into_verify(self, merge_sha: String) -> VerifyRetrievalIn {
        VerifyRetrievalIn {
            repository_id: self.repository_id,
            pr_number: self.pr_number,
            slug: self.slug,
            page_url: self.page_url,
            knowledge_source_id: self.knowledge_source_id,
            knowledge_tenant_id: self.knowledge_tenant_id,
            site_base: self.site_base,
            bearer_secret: self.bearer_secret,
            chat: self.chat,
            resync_run_id: self.resync_run_id,
            merge_sha: Some(merge_sha),
        }
    }
}

/// `blog.verify_start` output: the entry verdict and, when started, the verify result.
#[derive(Clone, Debug, Serialize, JsonSchema)]
pub struct VerifyStartOut {
    /// `pending` while a check is unfinished; otherwise the `blog.verify_retrieval` status
    /// (`verified` or `unverified`).
    pub status: String,
    /// Whether the PR is merged.
    pub merged: bool,
    /// The merge commit SHA verification is pinned to; `null` until merged.
    pub merged_sha: Option<String>,
    /// Every check run on the PR head.
    pub checks: Vec<PrCheckOut>,
    /// `true` when any check is unfinished.
    pub pending: bool,
    /// The `blog.verify_retrieval` output, when the verify started; `null` while pending.
    pub verify: Option<VerifyRetrievalOut>,
    /// Why the verdict is not a pass, when it is not.
    pub reason: Option<String>,
}

/// Read the publish PR and start retrieval verification once the merge SHA exists.
#[crate::action(
    name = "blog.verify_start",
    version = 1,
    kind = "internal",
    scopes = ["documents:read"],
    idempotent = false,
    timeout_ms = 120000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn blog_verify_start(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: VerifyStartIn,
) -> Result<HandlerOutput<VerifyStartOut>, ActionError> {
    validate_verify_fields(
        &input.slug,
        &input.knowledge_source_id,
        &input.knowledge_tenant_id,
        &input.page_url,
        &input.bearer_secret,
        ctx.tenant.as_uuid(),
    )?;
    let _ = preflight_verify_endpoints(&input.site_base, input.chat.as_ref()).await?;

    let status = read_pr_status(
        &mut *tx,
        &ctx,
        &BlogPrStatusIn {
            repository_id: input.repository_id,
            pr_number: input.pr_number,
        },
    )
    .await?;

    // Unfinished checks are pending, never success, and the verify never starts.
    if status.pending {
        return Ok(HandlerOutput::ok(VerifyStartOut {
            status: "pending".to_owned(),
            merged: status.merged,
            merged_sha: status.merged_sha,
            checks: status.checks,
            pending: true,
            verify: None,
            reason: Some("checks_pending".to_owned()),
        }));
    }

    // Without a merged SHA there is nothing to pin the verification to: refuse typed.
    let merge_sha = match (status.merged, status.merged_sha) {
        (true, Some(sha)) if !sha.trim().is_empty() => sha,
        _ => {
            return Err(ActionError::new(
                409,
                "pr_not_merged",
                format!(
                    "PR #{} has no merged SHA (merged={}); verify requires a merge SHA and is a \
                     second run after merge",
                    status.number, status.merged
                ),
            ));
        }
    };

    let verify_input = input.into_verify(merge_sha.clone());
    let verified = verify_retrieval_core(&mut *tx, &ctx, verify_input).await?;
    let verify = verified.value;
    Ok(HandlerOutput::ok(VerifyStartOut {
        status: verify.status.clone(),
        merged: true,
        merged_sha: Some(merge_sha),
        checks: status.checks,
        pending: false,
        reason: verify.reason.clone(),
        verify: Some(verify),
    }))
}
