//! `webdesign.redesign` and `webdesign.refine` — a stored, self-contained HTML page produced
//! through the shared inference transport (#2347).
//!
//! Both actions follow the same pipeline: load the source document's bytes hash-verified through
//! `documents::actions::fetch_bytes`, ask the inference router through `produce::compose`, parse
//! the answer into `conveyor_produce::webdesign::Answer`, validate its floor locally, and store the
//! resulting page as a NEW `text/html` document through `documents::actions::create_from_bytes`.
//! The source document is never modified: a redesign or a refine is a new row, so the original can
//! be compared against its replacement.
//!
//! An unusable answer — malformed JSON, no `<html` element, or a `<script>` — is a
//! `422 html-invalid`, never a 5xx: the workflow tick treats 5xx as retryable and would re-buy the
//! same unusable completion.
//!
//! `fetch_bytes` serves object-backed, active documents only: a text-only row composed with a body
//! has no captured page to redesign and is a 404 here.

use serde::{Deserialize, Serialize};
use sqlx::PgConnection;
use uuid::Uuid;

use conveyor_produce::webdesign as pure;
use conveyor_store as store;

use crate::documents::actions::{NewBytesDocument, create_from_bytes, fetch_bytes};
use crate::documents::document_error;
use crate::produce::compose;
use crate::{ActionError, FieldError, HandlerCtx};

/// A page is a long completion; the engine's default would cut it off.
const TIMEOUT_MS: u32 = 120_000;
/// A brief shorter than this cannot describe a redesign.
const MIN_BRIEF_CHARS: usize = 8;
/// The cap on the brief, matching `produce.redesign`'s brief.
const MAX_BRIEF_CHARS: usize = 8_000;
/// A request with more constraints than this is a specification, not a brief.
const MAX_CONSTRAINTS: usize = 20;
/// Feedback shorter than this cannot direct a refine.
const MIN_FEEDBACK_CHARS: usize = 8;
/// The cap on the feedback.
const MAX_FEEDBACK_CHARS: usize = 2_000;

/// What a redesign asks for.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RedesignIn {
    /// The stored document holding the captured page.
    pub document_id: Uuid,
    /// What the redesign must achieve, in the caller's words.
    pub brief: String,
    /// Constraints the page must respect (brand rules, claims to avoid, tone limits).
    #[serde(default)]
    pub constraints: Vec<String>,
    /// The model or schema id to route to; the router applies its own policy when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
}

/// What a refine asks for.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RefineIn {
    /// The stored document holding the page to refine.
    pub document_id: Uuid,
    /// What must change, in the caller's words.
    pub feedback: String,
    /// The model or schema id to route to; the router applies its own policy when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
}

/// The stored page both actions return.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct WebdesignOut {
    /// The new document's id, as a string.
    pub document_id: String,
    /// The new document's title (a refine defaults it from the source document).
    pub title: String,
    /// What the page does, in one sentence.
    pub summary: String,
    /// The number of HTML bytes stored.
    pub bytes: u64,
}

#[crate::action(
    name = "webdesign.redesign",
    version = 1,
    kind = "internal",
    scopes = ["model:write"],
    idempotent = false,
    timeout_ms = 120_000,
    effect = "spend",
    confirm = "none",
    tenancy = "tenant"
)]
async fn webdesign_redesign(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: RedesignIn,
) -> Result<WebdesignOut, ActionError> {
    check_brief(&input.brief, &input.constraints)?;
    compose_page(
        tx,
        &ctx,
        "webdesign.redesign",
        input.document_id,
        input.brief.trim(),
        &input.constraints,
        input.model.as_deref(),
    )
    .await
}

#[crate::action(
    name = "webdesign.refine",
    version = 1,
    kind = "internal",
    scopes = ["model:write"],
    idempotent = false,
    timeout_ms = 120_000,
    effect = "spend",
    confirm = "none",
    tenancy = "tenant"
)]
async fn webdesign_refine(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: RefineIn,
) -> Result<WebdesignOut, ActionError> {
    check_feedback(&input.feedback)?;
    compose_page(
        tx,
        &ctx,
        "webdesign.refine",
        input.document_id,
        input.feedback.trim(),
        &[],
        input.model.as_deref(),
    )
    .await
}

/// The shared pipeline: load, ask, parse, validate, store a NEW page, return it.
#[allow(clippy::too_many_arguments)]
async fn compose_page(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    action: &'static str,
    document_id: Uuid,
    brief: &str,
    constraints: &[String],
    model: Option<&str>,
) -> Result<WebdesignOut, ActionError> {
    let loaded = fetch_bytes(&mut *tx, ctx.tenant, document_id, action).await?;
    let source_html = String::from_utf8_lossy(&loaded.bytes).into_owned();

    // The title a refine defaults to — and a redesign falls back to — when the model omits one.
    // `fetch_bytes` already proved the row exists in this tenant.
    let source_title = store::document::get_document_tx(&mut *tx, ctx.tenant, document_id)
        .await
        .map_err(|error| document_error(error, action))?
        .ok_or_else(|| ActionError::resource_not_found("such document"))?
        .title;

    let user = pure::user_prompt(&source_html, brief, constraints);
    let content = compose::ask(
        &mut *tx,
        ctx,
        compose::Ask {
            action,
            system: pure::system_prompt(),
            user: &user,
            model,
            max_tokens: None,
            timeout_ms: TIMEOUT_MS,
        },
    )
    .await?;

    // Parse failure is also a 422 `html-invalid`, not the transport's 502: a malformed answer will
    // not become well-formed on a retry, so the tick must not re-buy it.
    let answer = pure::parse(&content).map_err(|error| {
        tracing::warn!(%error, action, "the model's content is not the asked-for JSON document");
        ActionError::new(
            422,
            "html-invalid",
            "the model's answer is not the asked-for JSON object",
        )
    })?;
    let answer = pure::validate(answer)
        .map_err(|error| ActionError::new(422, "html-invalid", error.to_string()))?;

    let pure::Answer {
        title,
        summary,
        html,
    } = answer;
    let title = if title.is_empty() {
        source_title
    } else {
        title
    };
    let bytes = html.into_bytes();
    let byte_len = bytes.len() as u64;

    let (document, _version) = create_from_bytes(
        &mut *tx,
        &ctx.call(),
        NewBytesDocument {
            action,
            title: &title,
            content_type: "text/html",
            kind: "document",
            project_id: None,
            card_id: None,
            parent_document_id: None,
            category: None,
            unit: None,
            meta: None,
        },
        bytes,
    )
    .await?;

    Ok(WebdesignOut {
        document_id: document.id,
        title,
        summary,
        bytes: byte_len,
    })
}

/// The brief's own bounds, checked before a document is read or a completion is bought.
fn check_brief(brief: &str, constraints: &[String]) -> Result<(), ActionError> {
    let chars = brief.trim().chars().count();
    if chars < MIN_BRIEF_CHARS {
        return Err(invalid(
            "brief",
            "too_short",
            format!("a brief needs at least {MIN_BRIEF_CHARS} characters"),
        ));
    }
    if chars > MAX_BRIEF_CHARS {
        return Err(invalid(
            "brief",
            "too_long",
            format!("a brief is capped at {MAX_BRIEF_CHARS} characters"),
        ));
    }
    if constraints.len() > MAX_CONSTRAINTS {
        return Err(invalid(
            "constraints",
            "too_many",
            format!("a redesign carries at most {MAX_CONSTRAINTS} constraints"),
        ));
    }
    Ok(())
}

/// The feedback's own bounds, checked before a document is read or a completion is bought.
fn check_feedback(feedback: &str) -> Result<(), ActionError> {
    let chars = feedback.trim().chars().count();
    if chars < MIN_FEEDBACK_CHARS {
        return Err(invalid(
            "feedback",
            "too_short",
            format!("feedback needs at least {MIN_FEEDBACK_CHARS} characters"),
        ));
    }
    if chars > MAX_FEEDBACK_CHARS {
        return Err(invalid(
            "feedback",
            "too_long",
            format!("feedback is capped at {MAX_FEEDBACK_CHARS} characters"),
        ));
    }
    Ok(())
}

/// A 422 with one field error, matching the family's other surfaces.
fn invalid(field: &str, code: &str, detail: impl Into<String>) -> ActionError {
    ActionError::invalid_input(vec![FieldError {
        field: field.to_owned(),
        code: code.to_owned(),
        detail: detail.into(),
    }])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_brief_bounds_are_enforced() {
        assert_eq!(
            check_brief("short", &[]).expect_err("too short").status,
            422
        );
        assert!(
            check_brief("12345678", &[]).is_ok(),
            "the floor is inclusive"
        );
        let long = "x".repeat(MAX_BRIEF_CHARS + 1);
        assert!(check_brief(&long, &[]).is_err(), "the cap is enforced");
        let crowded = vec!["kept".to_owned(); MAX_CONSTRAINTS + 1];
        assert!(
            check_brief("a redesign brief", &crowded).is_err(),
            "the constraint cap is enforced"
        );
    }

    #[test]
    fn the_feedback_bounds_are_enforced() {
        assert_eq!(check_feedback("short").expect_err("too short").status, 422);
        assert!(check_feedback("12345678").is_ok(), "the floor is inclusive");
        let long = "x".repeat(MAX_FEEDBACK_CHARS + 1);
        assert!(check_feedback(&long).is_err(), "the cap is enforced");
    }
}
