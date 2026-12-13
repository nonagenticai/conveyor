//! `produce.script` — the shot list and the duration budget it must satisfy.
//!
//! The content service served storyline and script operations over HTTP (see
//! `conveyor-produce`'s captured contract). ADR 0007 makes that capability an action rather than
//! a service, and the action calls a model through the inference router. The model leg is
//! [`compose`]'s transport (shared with `produce.brief` and `produce.storyboard`); the local half —
//! the shot ids and the duration budget — lives in `conveyor-produce::script`, which is
//! transport-free and tested without a model.
//!
//! ## What the model is and is not trusted with
//!
//! The model writes prose. It does not decide which shot is which, how many there are, or how long
//! they run — those come from the brief and the target alone. The request therefore sends the shot
//! ids and asks for one description per id; the answer is bound back by id, and a shot the model
//! did not answer for stays empty rather than inheriting its neighbour's text.

use serde::{Deserialize, Serialize};
use sqlx::PgConnection;
use uuid::Uuid;

use conveyor_produce::script::{BudgetError, MIN_SHOT_MS};

use crate::narration::{self, ScriptPhrase};
use crate::produce::compose;
use crate::{ActionError, FieldError, HandlerCtx};

/// A script is a long completion; the engine's default would cut it off.
const TIMEOUT_MS: u32 = 120_000;
/// A brief shorter than this cannot describe anything.
const MIN_BRIEF_CHARS: usize = 8;
/// The cap on the brief, matching the other text inputs in this crate.
const MAX_BRIEF_CHARS: usize = 8_000;

/// What the caller asks for.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ScriptIn {
    /// What the piece is about, in the caller's words.
    pub brief: String,
    /// The duration the result must fit, in milliseconds. A shot is one second of it.
    pub target_duration_ms: u32,
    /// The model or schema id to route to; the router applies its own policy when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    /// The project whose verbatim narration phrases constrain this script.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub project_id: Option<Uuid>,
    /// The chapter being written; the chapter-scoped phrases for this key are injected.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chapter: Option<String>,
}

/// One shot in the answer.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ShotOut {
    /// Stable across runs for the same brief and position.
    pub id: String,
    pub index: u32,
    pub description: String,
    pub duration_ms: u32,
}

/// The storyline and its shot list.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ScriptOut {
    pub storyline: String,
    pub shots: Vec<ShotOut>,
    pub target_duration_ms: u32,
}

/// What the model is asked to return.
#[derive(Debug, Deserialize)]
struct ModelAnswer {
    #[serde(default)]
    storyline: String,
    #[serde(default)]
    shots: Vec<ModelShot>,
}

#[derive(Debug, Deserialize)]
struct ModelShot {
    id: String,
    #[serde(default)]
    description: String,
}

#[crate::action(
    name = "produce.script",
    version = 1,
    kind = "internal",
    scopes = ["model:write"],
    idempotent = false,
    timeout_ms = 120_000,
    effect = "spend",
    confirm = "none",
    tenancy = "tenant"
)]
async fn produce_script(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ScriptIn,
) -> Result<ScriptOut, ActionError> {
    let brief = input.brief.trim();
    if brief.chars().count() < MIN_BRIEF_CHARS {
        return Err(ActionError::invalid_input(vec![FieldError {
            field: "brief".to_owned(),
            code: "too_short".to_owned(),
            detail: format!("a brief needs at least {MIN_BRIEF_CHARS} characters"),
        }]));
    }
    if brief.chars().count() > MAX_BRIEF_CHARS {
        return Err(ActionError::invalid_input(vec![FieldError {
            field: "brief".to_owned(),
            code: "too_long".to_owned(),
            detail: format!("a brief is capped at {MAX_BRIEF_CHARS} characters"),
        }]));
    }
    if input.target_duration_ms < MIN_SHOT_MS {
        return Err(ActionError::invalid_input(vec![FieldError {
            field: "target_duration_ms".to_owned(),
            code: "too_short".to_owned(),
            detail: format!("a target needs at least {MIN_SHOT_MS}ms — one shot"),
        }]));
    }
    if input.chapter.is_some() && input.project_id.is_none() {
        return Err(ActionError::invalid_input(vec![FieldError {
            field: "chapter".to_owned(),
            code: "invalid_value".to_owned(),
            detail: "a chapter is scoped to a project; name the project_id too".to_owned(),
        }]));
    }

    // The author's verbatim phrases are read before the model is asked anything: a rejected
    // phrase is never injected, and a phrase for another chapter is not this chapter's
    // instruction. The matched phrases are placed only once the answer passes the budget gate.
    let phrases = match input.project_id {
        Some(project_id) => narration::script_phrases_tx(&mut *tx, ctx.tenant, project_id).await?,
        None => Vec::new(),
    };
    let matched = narration::matching_script_phrases(&phrases, input.chapter.as_deref());

    // The identity of every shot is decided here, before the model is asked anything, and it is
    // what the request is built from: the model is given the ids, never asked to invent them.
    let skeleton = conveyor_produce::script::skeleton(brief, input.target_duration_ms);
    let ids: Vec<&str> = skeleton.iter().map(|shot| shot.id.as_str()).collect();
    let system = script_system_prompt(&ids, &matched);

    let answer = ask_the_model(
        &mut *tx,
        &ctx,
        input.model.as_deref(),
        &system,
        brief,
        input.target_duration_ms,
        ids.len(),
    )
    .await?;

    let descriptions: Vec<(String, String)> = answer
        .shots
        .into_iter()
        .filter(|shot| ids.contains(&shot.id.as_str()))
        .map(|shot| (shot.id, shot.description))
        .collect();
    let script = conveyor_produce::script::assemble(
        brief,
        input.target_duration_ms,
        &answer.storyline,
        &descriptions,
    );

    // A model cannot be trusted to respect a budget, so the budget is enforced on the assembled
    // result rather than requested in the prompt. The refusal names the shots to cut.
    conveyor_produce::script::validate(&script).map_err(|error| {
        // The refusal's own words, computed before the match moves the shot ids out of it.
        let text = error.to_string();
        match error {
            BudgetError::Over { offending, .. } => ActionError::invalid_input(vec![FieldError {
                field: "shots".to_owned(),
                code: "over_budget".to_owned(),
                detail: format!("{text} — offending shots: {}", offending.join(", ")),
            }]),
            BudgetError::Under { .. } => ActionError::invalid_input(vec![FieldError {
                field: "shots".to_owned(),
                code: "under_budget".to_owned(),
                detail: text,
            }]),
            BudgetError::Empty => ActionError::invalid_input(vec![FieldError {
                field: "shots".to_owned(),
                code: "empty".to_owned(),
                detail: text,
            }]),
        }
    })?;

    // The budget gate passed, so the phrases the prompt injected were actually used by this
    // script: the script stage places them on the tts track.
    narration::place_script_phrases_tx(&mut *tx, ctx.tenant, &matched).await?;

    Ok(ScriptOut {
        storyline: script.storyline,
        shots: script
            .shots
            .into_iter()
            .map(|shot| ShotOut {
                id: shot.id,
                index: shot.index,
                description: shot.description,
                duration_ms: shot.duration_ms,
            })
            .collect(),
        target_duration_ms: script.target_duration_ms,
    })
}

/// The system prompt: the shot-id contract, plus the author's verbatim phrases when the script
/// stage has any for this chapter.
///
/// The instruction names the phrases' own bytes; it never cites a phrase id. A run with no
/// injectable phrase carries no instruction at all — a "use these verbatim: (none)" line would
/// still be a constraint the author never wrote.
fn script_system_prompt(ids: &[&str], phrases: &[&ScriptPhrase]) -> String {
    let id_list = ids.join(", ");
    let mut system = format!(
        "You write shot lists for short videos. Answer with a single JSON object and nothing \
         else: {{\"storyline\": \"<one paragraph>\", \"shots\": [{{\"id\": \"<id>\", \
         \"description\": \"<what the shot shows>\"}}]}}. The shots array must contain exactly \
         these ids, in this order: {id_list}. Each description is one sentence. Do not add, drop \
         or renumber a shot."
    );
    if !phrases.is_empty() {
        system.push_str(
            "\n\nWhen the storyline or a shot description uses one of the phrases below, use it \
             verbatim — copy it exactly as written, character for character. Do not reword, \
             re-capitalise, punctuate or translate it:\n",
        );
        for phrase in phrases {
            system.push_str("- ");
            system.push_str(&phrase.text);
            system.push('\n');
        }
    }
    system
}

/// Ask the model for a storyline and one description per shot id.
///
/// The transport — the destination, the tenant credential, the timeout and the truncation check —
/// is [`compose`]'s. This function owns only the request's words and the answer's shape.
async fn ask_the_model(
    conn: &mut PgConnection,
    ctx: &HandlerCtx,
    model: Option<&str>,
    system: &str,
    brief: &str,
    target_duration_ms: u32,
    shot_count: usize,
) -> Result<ModelAnswer, ActionError> {
    let user = format!(
        "Brief: {brief}\nTarget duration: {target_duration_ms}ms across {shot_count} shots."
    );

    let content = compose::ask(
        conn,
        ctx,
        compose::Ask {
            action: "produce.script",
            system,
            user: &user,
            model,
            max_tokens: None,
            timeout_ms: TIMEOUT_MS,
        },
    )
    .await?;
    compose::parse("produce.script", &content)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::narration::{NarrationScope, PhraseStatus, ScriptPhrase};

    fn phrase(
        scope: NarrationScope,
        scope_key: &str,
        text: &str,
        status: PhraseStatus,
    ) -> ScriptPhrase {
        ScriptPhrase {
            id: Uuid::now_v7(),
            scope,
            scope_key: scope_key.to_owned(),
            text: text.to_owned(),
            status,
        }
    }

    fn prompt_for(phrases: &[ScriptPhrase], chapter: Option<&str>) -> (String, Vec<String>) {
        let brief = "a two-second teaser";
        let skeleton = conveyor_produce::script::skeleton(brief, 2_000);
        let ids: Vec<&str> = skeleton.iter().map(|shot| shot.id.as_str()).collect();
        let matched = crate::narration::matching_script_phrases(phrases, chapter);
        (
            script_system_prompt(&ids, &matched),
            ids.iter().map(|id| (*id).to_owned()).collect(),
        )
    }

    /// @verify=NAR.P2.1 — the prompt carries the phrase and its verbatim instruction, and the
    /// assembled script keeps the phrase byte-identical.
    #[test]
    fn prompt_carries_verbatim_phrases() {
        let text = "read 1.0 as one point oh — “Kokoro”, exactly.";
        let phrases = vec![phrase(
            NarrationScope::Chapter,
            "chapter-1",
            text,
            PhraseStatus::Placed,
        )];
        let (prompt, ids) = prompt_for(&phrases, Some("chapter-1"));
        assert!(
            prompt.contains(text),
            "the phrase reaches the prompt byte-identically: {prompt}"
        );
        assert!(
            prompt.to_lowercase().contains("verbatim"),
            "the prompt carries the verbatim instruction: {prompt}"
        );

        let script = conveyor_produce::script::assemble(
            "a two-second teaser",
            2_000,
            "a storyline",
            &[(ids[0].clone(), text.to_owned())],
        );
        assert_eq!(
            script.shots[0].description, text,
            "the output keeps the phrase byte-identical"
        );
    }

    /// @verify=NAR.P2.2 — a rejected phrase never reaches the prompt, and neither does the
    /// instruction that would have carried it.
    #[test]
    fn rejected_phrase_is_not_injected() {
        let text = "read 1.0 as one point oh";
        let phrases = vec![phrase(
            NarrationScope::Chapter,
            "chapter-1",
            text,
            PhraseStatus::Rejected,
        )];
        let (prompt, _) = prompt_for(&phrases, Some("chapter-1"));
        assert!(
            !prompt.contains(text),
            "a rejected phrase is absent: {prompt}"
        );
        assert!(
            !prompt.to_lowercase().contains("verbatim"),
            "no verbatim instruction when nothing is injectable: {prompt}"
        );
    }

    /// @verify=NAR.P2.3 — another chapter's phrase is not this chapter's instruction.
    #[test]
    fn other_scope_phrase_is_not_injected() {
        let text = "the other chapter's line";
        let phrases = vec![phrase(
            NarrationScope::Chapter,
            "chapter-2",
            text,
            PhraseStatus::Placed,
        )];
        let (prompt, _) = prompt_for(&phrases, Some("chapter-1"));
        assert!(
            !prompt.contains(text),
            "another chapter's phrase is absent: {prompt}"
        );
    }
}
