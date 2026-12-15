//! `produce.redesign` — a typed redesign of a captured site through the shared inference transport
//! (#1725 S11).
//!
//! The captured document is stored bytes (a capture action or `documents.create`), so it is loaded
//! hash-verified through `documents::actions::fetch_bytes` and decoded as lossy UTF-8. The model
//! leg is `produce::compose`, exactly like `produce.brief`: the request is JSON so a test stub can
//! answer without parsing prose, the answer parses into `conveyor_produce::redesign::Answer`, and
//! the conveyor validates it locally. An unusable answer is a `422 redesign-invalid`, not a 5xx,
//! so a workflow tick does not re-buy the same completion.
//!
//! `fetch_bytes` serves object-backed, active documents only: a text-only row composed with a
//! body has no captured site to redesign and is a 404 here.

use serde::{Deserialize, Serialize};
use sqlx::PgConnection;
use uuid::Uuid;

use conveyor_produce::redesign as pure;

use crate::documents::actions::fetch_bytes;
use crate::produce::compose;
use crate::{ActionError, FieldError, HandlerCtx};

/// A redesign is a long completion; the engine's default would cut it off.
const TIMEOUT_MS: u32 = 120_000;
/// A brief shorter than this cannot describe a redesign.
const MIN_BRIEF_CHARS: usize = 8;
/// The cap on the brief, matching `produce.brief`'s topic.
const MAX_BRIEF_CHARS: usize = 8_000;
/// A request with more constraints than this is a specification, not a brief.
const MAX_CONSTRAINTS: usize = 20;

/// What the caller asks for.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RedesignIn {
    /// The stored document holding the captured site.
    pub document_id: Uuid,
    /// What the redesign must achieve, in the caller's words.
    pub brief: String,
    /// Constraints the redesign must respect (brand rules, claims to avoid, tone limits).
    #[serde(default)]
    pub constraints: Vec<String>,
    /// The model or schema id to route to; the router applies its own policy when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
}

/// The validated redesign, mirrored from the pure answer for this action's wire schema.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RedesignOut {
    /// The redesign's working title.
    pub title: String,
    /// What changes and why, in one paragraph.
    pub summary: String,
    /// The proposed changes, in application order.
    pub changes: Vec<RedesignChangeOut>,
}

/// One proposed change.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RedesignChangeOut {
    /// The stable, unique id of the change.
    pub id: String,
    /// The section of the captured document the change rewrites.
    pub section: String,
    /// What to change, in the imperative.
    pub instruction: String,
    /// Why the change serves the brief.
    pub rationale: String,
}

impl From<pure::Change> for RedesignChangeOut {
    fn from(change: pure::Change) -> Self {
        Self {
            id: change.id,
            section: change.section,
            instruction: change.instruction,
            rationale: change.rationale,
        }
    }
}

impl From<pure::Answer> for RedesignOut {
    fn from(answer: pure::Answer) -> Self {
        Self {
            title: answer.title,
            summary: answer.summary,
            changes: answer.changes.into_iter().map(Into::into).collect(),
        }
    }
}

#[crate::action(
    name = "produce.redesign",
    version = 1,
    kind = "internal",
    scopes = ["model:write"],
    idempotent = false,
    timeout_ms = 120_000,
    effect = "spend",
    confirm = "none",
    tenancy = "tenant"
)]
async fn produce_redesign(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: RedesignIn,
) -> Result<RedesignOut, ActionError> {
    check_input(&input)?;

    let loaded = fetch_bytes(&mut *tx, ctx.tenant, input.document_id, "produce.redesign").await?;
    let document_text = String::from_utf8_lossy(&loaded.bytes).into_owned();

    let user = pure::user_prompt(&document_text, input.brief.trim(), &input.constraints);
    let content = compose::ask(
        tx,
        &ctx,
        compose::Ask {
            action: "produce.redesign",
            system: pure::system_prompt(),
            user: &user,
            model: input.model.as_deref(),
            max_tokens: None,
            timeout_ms: TIMEOUT_MS,
        },
    )
    .await?;
    let answer: pure::Answer = compose::parse("produce.redesign", &content)?;

    let answer = pure::validate(answer).map_err(|error| {
        // 422, not 5xx: the workflow tick treats 5xx as retryable and would re-buy the same
        // unusable completion.
        ActionError::new(422, "redesign-invalid", error.to_string())
    })?;
    Ok(answer.into())
}

/// The request's own bounds, checked before a document is read or a completion is bought.
fn check_input(input: &RedesignIn) -> Result<(), ActionError> {
    let brief_chars = input.brief.trim().chars().count();
    if brief_chars < MIN_BRIEF_CHARS {
        return Err(invalid(
            "brief",
            "too_short",
            format!("a brief needs at least {MIN_BRIEF_CHARS} characters"),
        ));
    }
    if brief_chars > MAX_BRIEF_CHARS {
        return Err(invalid(
            "brief",
            "too_long",
            format!("a brief is capped at {MAX_BRIEF_CHARS} characters"),
        ));
    }
    if input.constraints.len() > MAX_CONSTRAINTS {
        return Err(invalid(
            "constraints",
            "too_many",
            format!("a redesign carries at most {MAX_CONSTRAINTS} constraints"),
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

    fn input(brief: &str) -> RedesignIn {
        RedesignIn {
            document_id: Uuid::nil(),
            brief: brief.to_owned(),
            constraints: Vec::new(),
            model: None,
        }
    }

    #[test]
    fn the_input_bounds_are_enforced() {
        let short = check_input(&input("short")).expect_err("five characters is too short");
        assert_eq!(short.status, 422);

        assert!(
            check_input(&input("12345678")).is_ok(),
            "the floor is inclusive"
        );

        let long = "x".repeat(MAX_BRIEF_CHARS + 1);
        assert!(check_input(&input(&long)).is_err(), "the cap is enforced");

        let mut crowded = input("a redesign brief");
        crowded.constraints = vec!["kept".to_owned(); MAX_CONSTRAINTS + 1];
        assert!(
            check_input(&crowded).is_err(),
            "the constraint cap is enforced"
        );
    }
}
