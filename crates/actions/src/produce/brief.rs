//! `produce.brief` — the production brief a piece of content is made against (#1725 P7).
//!
//! The model writes the brief's prose; the conveyor owns its shape and its floor. The request is
//! sent as JSON so a test stub can answer without parsing prose, and the answer is parsed into
//! `conveyor-produce::brief`'s typed [`Answer`], then assembled and validated locally. A model that
//! omits the title, the objective or every key message is refused (422, not 5xx) so a workflow
//! tick does not re-buy the same unusable completion.

use serde::{Deserialize, Serialize};
use sqlx::PgConnection;

use conveyor_produce::brief as pure;

use crate::produce::compose;
use crate::{ActionError, FieldError, HandlerCtx};

/// A brief is a long completion; the engine's default would cut it off.
const TIMEOUT_MS: u32 = 120_000;
/// A topic shorter than this cannot describe anything.
const MIN_TOPIC_CHARS: usize = 8;
/// The cap on the topic, matching `produce.script`'s brief.
const MAX_TOPIC_CHARS: usize = 8_000;
/// A request with more constraints than this is a specification, not a brief.
const MAX_CONSTRAINTS: usize = 20;

/// What the caller asks for.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct BriefIn {
    /// What the piece is about, in the caller's words.
    pub topic: String,
    /// Who it is for, when the caller knows.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub audience: Option<String>,
    /// How long the finished piece should run, when the caller knows.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target_duration_ms: Option<u32>,
    /// Constraints the brief must respect (claims to avoid, brand rules, tone limits).
    #[serde(default)]
    pub constraints: Vec<String>,
    /// The model or schema id to route to; the router applies its own policy when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
}

/// The validated brief.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct BriefOut {
    /// The working title.
    pub title: String,
    /// What the piece must achieve, in one sentence.
    pub objective: String,
    /// Who it is for.
    pub audience: String,
    /// The points the piece must land, in order.
    pub key_messages: Vec<String>,
    /// The voice the piece is written in.
    pub tone: String,
    /// How the caller can tell the piece did its job.
    pub success_criteria: Vec<String>,
}

#[crate::action(
    name = "produce.brief",
    version = 1,
    kind = "internal",
    scopes = ["model:write"],
    idempotent = false,
    timeout_ms = 120_000,
    effect = "spend",
    confirm = "none",
    tenancy = "tenant"
)]
async fn produce_brief(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: BriefIn,
) -> Result<BriefOut, ActionError> {
    let topic = input.topic.trim();
    let topic_chars = topic.chars().count();
    if topic_chars < MIN_TOPIC_CHARS {
        return Err(ActionError::invalid_input(vec![FieldError {
            field: "topic".to_owned(),
            code: "too_short".to_owned(),
            detail: format!("a topic needs at least {MIN_TOPIC_CHARS} characters"),
        }]));
    }
    if topic_chars > MAX_TOPIC_CHARS {
        return Err(ActionError::invalid_input(vec![FieldError {
            field: "topic".to_owned(),
            code: "too_long".to_owned(),
            detail: format!("a topic is capped at {MAX_TOPIC_CHARS} characters"),
        }]));
    }
    if input.constraints.len() > MAX_CONSTRAINTS {
        return Err(ActionError::invalid_input(vec![FieldError {
            field: "constraints".to_owned(),
            code: "too_many".to_owned(),
            detail: format!("a brief carries at most {MAX_CONSTRAINTS} constraints"),
        }]));
    }

    let system = "You write production briefs for short media pieces. Answer with a single JSON \
                  object and nothing else: {\"title\": \"<working title>\", \"objective\": \"<one \
                  sentence>\", \"audience\": \"<who it is for>\", \"key_messages\": [\"<point>\"], \
                  \"tone\": \"<the voice>\", \"success_criteria\": [\"<how the caller can tell>\"]}. \
                  The title is at most 90 characters. The key_messages array carries 3 to 6 points, \
                  in the order they must land. The success_criteria array carries 1 to 5 checks. Do \
                  not add, drop or rename a key.";
    let user = serde_json::json!({
        "topic": topic,
        "audience": input.audience,
        "target_duration_ms": input.target_duration_ms,
        "constraints": input.constraints,
    })
    .to_string();

    let content = compose::ask(
        tx,
        &ctx,
        compose::Ask {
            action: "produce.brief",
            system,
            user: &user,
            model: input.model.as_deref(),
            max_tokens: None,
            timeout_ms: TIMEOUT_MS,
        },
    )
    .await?;
    let answer: pure::Answer = compose::parse("produce.brief", &content)?;

    let draft = pure::Draft {
        topic,
        audience: input.audience.as_deref(),
        target_duration_ms: input.target_duration_ms,
        constraints: &input.constraints,
    };
    let brief = pure::assemble(&draft, answer).map_err(|error| {
        // 422, not 5xx: the workflow tick treats 5xx as retryable and would re-buy the same
        // unusable completion.
        ActionError::invalid_input(vec![FieldError {
            field: "brief".to_owned(),
            code: "incomplete".to_owned(),
            detail: error.to_string(),
        }])
    })?;

    Ok(BriefOut {
        title: brief.title,
        objective: brief.objective,
        audience: brief.audience,
        key_messages: brief.key_messages,
        tone: brief.tone,
        success_criteria: brief.success_criteria,
    })
}
