#![forbid(unsafe_code)]
//! Ask a person which type an idea has, and continue with the answer (conveyor#4714).
//!
//! The question is an approval ([`store::type_question`]), decided by `approvals.decide` like
//! every other. This module chooses the two to four choices, words them, reads the answer back
//! and applies it in the decision's own transaction. The wording is `type_question/wording.json`.
//!
//! Lock order: the subject, then its question. Whoever opens, answers or withdraws a question locks
//! the project or request first ([`lock_subject_tx`]), so a question cannot be opened between a
//! withdrawal and the change it belongs to, and the three cannot wait for each other in a circle.

use std::sync::LazyLock;

use conveyor_store as store;
use conveyor_store::type_question::{Subject, TypeQuestion};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::board::events::{RawEvent, append_raw_event};
use crate::board::projects::{
    START_CARD_TYPE_CODE, START_META_ASKED, asked_by_person, record_pending_start, start_advice_tx,
};
use crate::control::views::ApprovalQuestionOut;
use crate::invoke::{ActionError, HandlerCtx};

/// The pending-start reason of a project that waits for its type.
pub(crate) const TYPE_REQUIRED: &str = "project_type_required";
/// What a project without a type says when no start was ever tried for it.
pub(crate) const NO_TYPE: &str =
    "This project has no type yet. Choose its type before it is started.";
/// The most choices one question shows.
const MAX_CHOICES: usize = 4;
/// How much of the idea the question repeats; the project or request keeps all of it.
const QUOTED_CHARS: usize = 400;

#[derive(Deserialize)]
struct Wording {
    project_type: Kind,
    request_type: Kind,
}

#[derive(Deserialize)]
struct Kind {
    question: String,
    /// The choice every question offers: the commonest answer.
    always: String,
    choices: Vec<Choice>,
}

/// One answer a person can pick.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
struct Choice {
    key: String,
    title: String,
    explain: String,
}

static WORDING: LazyLock<Wording> = LazyLock::new(|| {
    serde_json::from_str(include_str!("type_question/wording.json"))
        .expect("type_question/wording.json is checked by this module's tests")
});

/// Whether a project still waits for its type.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Asked {
    /// It waits; the plain sentence says what somebody has to do.
    Waiting(String),
    /// The project has a type.
    Known,
}

/// What somebody has to do for a project without a type. Only an active project whose start a
/// person asked for continues by itself, or one whose question is answered; a draft or paused one
/// starts when somebody activates it. An active one that nobody asked to start is completed by
/// [`waiting_tx`] with what starts it.
fn waiting(open: bool, active: bool, asked: bool) -> &'static str {
    match (open, active) {
        (true, true) => {
            "Conveyor is not sure what kind of project this is. Answer the question under \
             Approvals and the project continues by itself."
        }
        (true, false) => {
            "Conveyor is not sure what kind of project this is. Answer the question under \
             Approvals, then activate the project to start it."
        }
        (false, true) if !asked => "This project has no type yet. Choose its type.",
        (false, true) => {
            "This project has no type yet. Choose its type and the project continues by \
             itself."
        }
        (false, false) => {
            "This project has no type yet. Choose its type, then activate the project to \
             start it."
        }
    }
}

/// What [`waiting`] says, with what starts an active project that nobody asked to start.
async fn waiting_tx(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    project: &conveyor_domain::Project,
    open: bool,
    asked: bool,
) -> Result<String, ActionError> {
    let active = project.status == "active";
    let needs = waiting(open, active, asked);
    if open || asked || !active {
        return Ok(needs.to_owned());
    }
    let advice = start_advice_tx(tx, ctx.tenant, project.id).await?;
    Ok(format!("{needs} {advice}"))
}

/// Whether a decision is an unsure answer, which a person can settle. An outage is not one: the
/// model said nothing.
pub(crate) fn is_unsure(decision: &crate::decision_case::CaseDecision) -> bool {
    decision.outcome == "escalated"
        && decision.confidence.is_some()
        && decision.answer != "unavailable"
}

/// The refusal of an idea while the decision model does not answer: what a person has to know, and
/// the fail policy that refused, as every refused decision names it (RULESP4.2).
pub(crate) fn outage(decision: &crate::decision_case::CaseDecision) -> ActionError {
    ActionError::new(
        503,
        "gate_unavailable",
        format!(
            "The service that recognises the kind of project is not answering right now. Nothing \
             was created. Try again in a few minutes. (fail_policy={})",
            decision.fail_policy
        ),
    )
}

/// Open the question about a project without a type, unless one is open already.
///
/// `may_open` is false when no person is in front of the call (the worker, the tranche driver or an
/// agent starts the project): many old projects have no type, and one pass over them must not put a
/// question about each before a person. Such a project says on its own page that it needs a type.
pub(crate) async fn ask_project_tx(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    project_id: Uuid,
    decision_id: Option<Uuid>,
    may_open: bool,
) -> Result<Asked, ActionError> {
    lock_subject_tx(&mut *tx, ctx, Subject::Project(project_id)).await?;
    let project = read_project_tx(&mut *tx, ctx, project_id).await?;
    if project.project_type_code.is_some() {
        return Ok(Asked::Known);
    }
    let words = project.meta["intent"]
        .as_str()
        .or(Some(project.description.as_str()))
        .filter(|text| !text.trim().is_empty())
        .unwrap_or(&project.name)
        .to_owned();
    let choices = if may_open {
        project_choices_tx(&mut *tx, ctx, decision_id).await?
    } else {
        Vec::new()
    };
    // A machine that sends the same idea again never repeats a question a person declined.
    let after_decline = asked_by_person(ctx);
    let open = ask_tx(
        &mut *tx,
        ctx,
        Subject::Project(project_id),
        &words,
        choices,
        after_decline,
    )
    .await?;
    let asked = asked_by_person(ctx) || project.meta[START_META_ASKED] == true;
    let detail = waiting_tx(&mut *tx, ctx, &project, open, asked).await?;
    Ok(Asked::Waiting(detail))
}

/// Open the question about a request's kind, unless one is open or was declined.
pub(crate) async fn ask_request_tx(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    record: &store::project_request::ProjectRequestRecord,
    decision_id: Option<Uuid>,
) -> Result<(), ActionError> {
    let words = [
        record.objective.as_deref(),
        record.payload["intent"].as_str(),
        record.payload["description"].as_str(),
        record.payload["title"].as_str(),
    ]
    .into_iter()
    .flatten()
    .find(|text| !text.trim().is_empty())
    .unwrap_or(&record.external_ref)
    .to_owned();
    let choices = request_choices_tx(&mut *tx, ctx, decision_id).await?;
    // A re-post usually comes from a machine that retries, so a declined question stays declined.
    ask_tx(
        &mut *tx,
        ctx,
        Subject::Request(record.id),
        &words,
        choices,
        false,
    )
    .await?;
    Ok(())
}

/// `true` when a question is open afterwards.
async fn ask_tx(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    subject: Subject,
    words: &str,
    choices: Vec<Choice>,
    after_decline: bool,
) -> Result<bool, ActionError> {
    let latest = store::type_question::latest_tx(&mut *tx, ctx.tenant, subject)
        .await
        .map_err(|error| failed(&error))?;
    match latest.as_ref().map(|question| question.status.as_str()) {
        Some("pending") => return Ok(true),
        Some("rejected") if !after_decline => return Ok(false),
        _ => {}
    }
    if choices.len() < 2 {
        return Ok(false);
    }
    // The person whose idea this is knows best what they meant, so they may answer. A machine
    // that sent the idea is the question's requester, and a requester never decides. This belongs
    // to the rule in `store::type_question::may_answer_tx`: whoever changes that one (conveyor#4717)
    // decides here too.
    let requester = store::approval::app_user_principal_tx(&mut *tx, ctx.actor_id)
        .await
        .map_err(|error| failed(&error))?
        .filter(|principal| principal.kind != "human")
        .map(|_| ctx.actor_id);
    let parts = parts(subject, words);
    let approval_id = store::type_question::open_tx(
        &mut *tx,
        ctx.tenant,
        subject,
        requester,
        &text(&parts, &choices),
        &parts,
        &json!(choices),
    )
    .await
    .map_err(|error| failed(&error))?;
    let (topic, aggregate_type, event_type) = match subject {
        Subject::Project(id) => (format!("project:{id}"), "project", "project.updated"),
        Subject::Request(id) => (
            format!("project_request:{id}"),
            "project_request",
            "project_request.clarify_requested",
        ),
    };
    event(
        &mut *tx,
        ctx,
        topic,
        aggregate_type,
        subject.id(),
        event_type,
        json!({"id": subject.id(), "approval_id": approval_id, "changed": ["type_question"]}),
    )
    .await?;
    // The announcement every opened gate makes, so whoever follows approvals sees this one too.
    let mut announced = json!({"approval_id": approval_id, "gate": subject.gate()});
    if let Subject::Project(id) = subject {
        announced["project_id"] = json!(id);
    }
    event(
        &mut *tx,
        ctx,
        format!("approval:{approval_id}"),
        "approval",
        approval_id,
        "approval.requested",
        announced,
    )
    .await?;
    Ok(true)
}

/// Apply the answer of an approved type question, inside the decision's transaction. A refusal
/// rolls the decision back, so the question stays open.
pub(crate) async fn apply_answer_tx(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    subject: Subject,
    approval_id: Uuid,
    note: &str,
) -> Result<(), ActionError> {
    let question = store::type_question::latest_tx(&mut *tx, ctx.tenant, subject)
        .await
        .map_err(|error| failed(&error))?
        .filter(|question| question.id == approval_id)
        .ok_or_else(|| over("This question was replaced by a newer one."))?;
    let (choice, title) = choose(&question, note)?;
    // The question may be old: a type that was switched off since then is no answer any more.
    let offered = match subject {
        Subject::Project(_) => offered_projects_tx(&mut *tx, ctx).await?,
        Subject::Request(_) => offered_requests_tx(&mut *tx, ctx).await?,
    };
    if !codes(&offered).contains(&choice.as_str()) {
        return Err(ActionError::new(
            409,
            "conflict",
            format!(
                "“{title}” was switched off after this question was asked, so it cannot be chosen \
                 any more. Nothing was changed and the question is still open: choose another \
                 answer, or reject the question."
            ),
        ));
    }
    store::type_question::record_answer_tx(&mut *tx, ctx.tenant, approval_id, &choice)
        .await
        .map_err(|error| failed(&error))?;
    match subject {
        Subject::Project(id) => apply_project_tx(tx, ctx, id, &choice).await,
        Subject::Request(id) => {
            let set = store::type_question::set_request_type_tx(&mut *tx, ctx.tenant, id, &choice)
                .await
                .map_err(|error| failed(&error))?;
            if !set {
                return Err(over("This request is no longer a draft."));
            }
            event(
                &mut *tx,
                ctx,
                format!("project_request:{id}"),
                "project_request",
                id,
                "project_request.updated",
                json!({"id": id, "classification": choice}),
            )
            .await
        }
    }
}

async fn apply_project_tx(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    project_id: Uuid,
    code: &str,
) -> Result<(), ActionError> {
    let set = store::type_question::set_project_type_tx(&mut *tx, ctx.tenant, project_id, code)
        .await
        .map_err(|error| failed(&error))?;
    if !set {
        return Err(over("This project already has a type, or it is closed."));
    }
    let project = read_project_tx(&mut *tx, ctx, project_id).await?;
    store::architecture::materialise_adm_phases_for_project_tx(
        &mut *tx,
        ctx.tenant,
        project_id,
        Some(code),
        &project.meta,
    )
    .await
    .map_err(|error| failed(&error))?;
    event(
        &mut *tx,
        ctx,
        format!("project:{project_id}"),
        "project",
        project_id,
        "project.updated",
        json!({"id": project_id, "changed": ["project_type_code"]}),
    )
    .await?;
    continue_tx(tx, ctx, project_id).await
}

/// Go on with a project that waited for its type and now has one: an active project starts, a
/// draft says that it has to be activated.
///
/// A start that is refused for another reason must not lose the type: the reason is kept on the
/// project and the worker tries again.
pub(crate) async fn continue_tx(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    project_id: Uuid,
) -> Result<(), ActionError> {
    let mut start_ctx = ctx.clone();
    start_ctx.version = None;
    start_ctx.if_match = None;
    start_ctx.approval_id = None;
    let mut attempt = sqlx::Connection::begin(&mut *tx)
        .await
        .map_err(|error| failed(&error))?;
    let started =
        crate::board::projects::start_project_for_handoff_tx(&mut attempt, start_ctx, project_id)
            .await;
    match started {
        Ok(_) => attempt.commit().await.map_err(|error| failed(&error)),
        Err(error) if error.status < 500 => {
            attempt.rollback().await.map_err(|error| failed(&error))?;
            record_pending_start(
                tx,
                ctx.tenant,
                project_id,
                error.code,
                &error.detail,
                asked_by_person(ctx),
                ctx.action,
            )
            .await
        }
        Err(error) => Err(error),
    }
}

/// The question was declined, the task cancelled or the project paused: whoever did that withdrew the
/// start that was asked for, so a type starts nothing until a person starts the project again. The
/// project says what it needs now.
pub(crate) async fn withdraw_start_tx(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    project_id: Uuid,
) -> Result<(), ActionError> {
    if !ctx.action.is_empty() {
        return Ok(());
    }
    let project = read_project_tx(&mut *tx, ctx, project_id).await?;
    if project.project_type_code.is_some() {
        return Ok(());
    }
    store::project::forget_start_request_tx(&mut *tx, ctx.tenant, project_id)
        .await
        .map_err(|error| failed(&error))?;
    // One that waits for something else first keeps saying so.
    if project.meta["start_reason"] != TYPE_REQUIRED {
        return Ok(());
    }
    let open = store::type_question::latest_tx(&mut *tx, ctx.tenant, Subject::Project(project_id))
        .await
        .map_err(|error| failed(&error))?
        .is_some_and(|question| question.status == "pending");
    let detail = waiting_tx(&mut *tx, ctx, &project, open, false).await?;
    record_pending_start(
        tx,
        ctx.tenant,
        project_id,
        TYPE_REQUIRED,
        &detail,
        false,
        ctx.action,
    )
    .await
}

/// Lock the subject of a question before its question is read or changed.
pub(crate) async fn lock_subject_tx(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    subject: Subject,
) -> Result<(), ActionError> {
    store::type_question::lock_subject_tx(&mut *tx, ctx.tenant, subject)
        .await
        .map_err(|error| failed(&error))
}

/// Lock a subject and withdraw its question, which no longer needs an answer.
pub(crate) async fn withdraw_tx(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    subject: Subject,
) -> Result<(), ActionError> {
    lock_subject_tx(&mut *tx, ctx, subject).await?;
    let voided = store::type_question::void_pending_tx(&mut *tx, ctx.tenant, subject)
        .await
        .map_err(|error| failed(&error))?;
    for approval_id in voided {
        event(
            &mut *tx,
            ctx,
            format!("approval:{approval_id}"),
            "approval",
            approval_id,
            "approval.voided",
            json!({"approval_id": approval_id}),
        )
        .await?;
    }
    Ok(())
}

async fn read_project_tx(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    project_id: Uuid,
) -> Result<conveyor_domain::Project, ActionError> {
    store::project::get_project_tx(&mut *tx, ctx.tenant, project_id)
        .await
        .map_err(|error| failed(&error))?
        .ok_or_else(|| ActionError::resource_not_found("project"))
}

/// The project types one question shows.
async fn project_choices_tx(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    decision_id: Option<Uuid>,
) -> Result<Vec<Choice>, ActionError> {
    let offered = offered_projects_tx(&mut *tx, ctx).await?;
    let odds = odds_tx(&mut *tx, ctx, decision_id).await?;
    Ok(pick(offered, &WORDING.project_type.always, &odds))
}

/// The project types a person can be offered now: only types whose projects can start, worded here
/// or described by the tenant's own option set.
async fn offered_projects_tx(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
) -> Result<Vec<Choice>, ActionError> {
    let entries =
        store::catalogue::list_entries_tx(&mut *tx, ctx.tenant, Some("project_type"), false, 500)
            .await
            .map_err(|error| failed(&error))?;
    let startable = |code: &str| {
        entries.iter().any(|entry| {
            entry.code.as_str() == code && entry.meta["matrix"][START_CARD_TYPE_CODE].is_object()
        })
    };
    let options = options_tx(&mut *tx, ctx, "project.type").await?;
    let mut offered = offer(&WORDING.project_type, &options, true);
    offered.retain(|choice| startable(&choice.key));
    Ok(offered)
}

/// The request kinds one question shows.
async fn request_choices_tx(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    decision_id: Option<Uuid>,
) -> Result<Vec<Choice>, ActionError> {
    let offered = offered_requests_tx(&mut *tx, ctx).await?;
    let odds = odds_tx(&mut *tx, ctx, decision_id).await?;
    Ok(pick(offered, &WORDING.request_type.always, &odds))
}

/// The request kinds a person can be offered now: exactly the tenant's option set.
async fn offered_requests_tx(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
) -> Result<Vec<Choice>, ActionError> {
    let options = options_tx(&mut *tx, ctx, "request.classify").await?;
    Ok(offer(&WORDING.request_type, &options, false))
}

fn codes(choices: &[Choice]) -> Vec<&str> {
    choices.iter().map(|choice| choice.key.as_str()).collect()
}

/// The tenant's effective options for a decision, hidden ones included.
async fn options_tx(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    kind: &str,
) -> Result<Vec<Offered>, ActionError> {
    let set = store::ladder::effective_option_set_tx(&mut *tx, ctx.tenant, kind, None)
        .await
        .map_err(|error| failed(&error))?;
    Ok(set
        .map(|set| set.options)
        .unwrap_or_default()
        .into_iter()
        .map(|option| Offered {
            hidden: option.hidden,
            choice: Choice {
                key: option.key,
                title: option.label.trim().to_owned(),
                explain: one_line(&option.criteria),
            },
        })
        .collect())
}

/// How likely the model found each option, as the recorded decision holds it. It only orders the
/// choices; a person never sees it.
async fn odds_tx(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    decision_id: Option<Uuid>,
) -> Result<Value, ActionError> {
    let Some(id) = decision_id else {
        return Ok(Value::Null);
    };
    let decision = store::ladder::get_decision_tx(&mut *tx, ctx.tenant, id)
        .await
        .map_err(|error| failed(&error))?;
    Ok(decision.map_or(Value::Null, |decision| decision.probabilities))
}

/// One option of the tenant's own set.
struct Offered {
    hidden: bool,
    choice: Choice,
}

/// The worded choices in their fixed order, then the tenant's own options that describe
/// themselves. `unlisted` also offers a worded choice the option set does not name.
fn offer(kind: &Kind, options: &[Offered], unlisted: bool) -> Vec<Choice> {
    let worded = kind.choices.iter().filter(|choice| {
        options
            .iter()
            .find(|option| option.choice.key == choice.key)
            .map_or(unlisted, |option| !option.hidden)
    });
    let own = options.iter().filter(|option| {
        !option.hidden
            && !option.choice.title.is_empty()
            && !option.choice.explain.is_empty()
            && !kind
                .choices
                .iter()
                .any(|choice| choice.key == option.choice.key)
    });
    worded
        .chain(own.map(|option| &option.choice))
        .cloned()
        .collect()
}

/// At most [`MAX_CHOICES`]: the commonest one, then the likeliest, shown in their fixed order.
fn pick(offered: Vec<Choice>, always: &str, odds: &Value) -> Vec<Choice> {
    let weight = |choice: &Choice| {
        if choice.key == always {
            f64::INFINITY
        } else {
            odds[&choice.key].as_f64().unwrap_or(-1.0)
        }
    };
    let mut ranked: Vec<(usize, Choice)> = offered.into_iter().enumerate().collect();
    // Stable, so equally likely choices keep their fixed order.
    ranked.sort_by(|a, b| weight(&b.1).total_cmp(&weight(&a.1)));
    ranked.truncate(MAX_CHOICES);
    ranked.sort_by_key(|(position, _)| *position);
    ranked.into_iter().map(|(_, choice)| choice).collect()
}

/// The parts of a question besides its choices, as a screen shows them.
fn parts(subject: Subject, words: &str) -> Value {
    let (kind, after, if_none) = match subject {
        Subject::Project(_) => (
            &WORDING.project_type,
            "After your answer an active project continues by itself. A draft starts when somebody \
             activates it.",
            "Your project stays saved, but it does not start until it has a type. You can choose \
             one yourself later.",
        ),
        Subject::Request(_) => (
            &WORDING.request_type,
            "After your answer the request waits until somebody approves it.",
            "Your request stays saved without a kind and can still be handled.",
        ),
    };
    json!({
        "question": kind.question,
        "words": one_line(words),
        "after": after,
        "if_none": if_none,
    })
}

/// The question as one text, for a channel that shows no buttons.
fn text(parts: &Value, choices: &[Choice]) -> String {
    let part = |name: &str| parts[name].as_str().unwrap_or_default().to_owned();
    let mut lines = vec![
        part("question"),
        String::new(),
        format!("Your words: “{}”", part("words")),
        String::new(),
    ];
    for (index, choice) in choices.iter().enumerate() {
        lines.push(format!(
            "{}. {} – {}",
            index + 1,
            choice.title,
            choice.explain
        ));
    }
    lines.push(String::new());
    lines.push(format!(
        "Type the number or the name of your choice as the answer and approve. {}",
        part("after")
    ));
    lines.push(format!(
        "If none fits, say so and reject this question. {}",
        part("if_none")
    ));
    lines.join("\n")
}

/// The parts of a stored type question with its choices, or `None` for any other approval.
pub(crate) fn shown(kind: &str, meta: &Value) -> Option<ApprovalQuestionOut> {
    Subject::of(kind, meta)?;
    let mut shown = meta.get("shown")?.as_object()?.clone();
    shown.insert("choices".to_owned(), meta.get("choices")?.clone());
    serde_json::from_value(Value::Object(shown)).ok()
}

/// Text on one line, cut at [`QUOTED_CHARS`].
fn one_line(text: &str) -> String {
    let joined = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if joined.chars().count() <= QUOTED_CHARS {
        return joined;
    }
    let mut cut: String = joined.chars().take(QUOTED_CHARS).collect();
    cut.push('…');
    cut
}

/// The code and the name of the choice a person's words name by its number, its name or its code.
fn choose(question: &TypeQuestion, note: &str) -> Result<(String, String), ActionError> {
    let choices: Vec<Choice> =
        serde_json::from_value(question.meta["choices"].clone()).map_err(|error| failed(&error))?;
    let said = plain(note);
    let named = choices.iter().enumerate().find(|(index, choice)| {
        let number = (index + 1).to_string();
        let title = plain(&choice.title);
        said == number
            || said == title
            || said == plain(&choice.key)
            // The line as the question prints it, with or without its explanation.
            || said == format!("{number} {title}")
            || said == format!("{number} {title} {}", plain(&choice.explain))
    });
    if let Some((_, choice)) = named {
        return Ok((choice.key.clone(), choice.title.clone()));
    }
    let names: Vec<String> = choices
        .iter()
        .enumerate()
        .map(|(index, choice)| format!("{}. {}", index + 1, choice.title))
        .collect();
    Err(crate::control::invalid(
        "note",
        "invalid_value",
        format!(
            "That is not one of the choices. Answer with a number or a name: {}.",
            names.join(", ")
        ),
    ))
}

/// Lower-case words without punctuation, so `2.`, `“Build something new”` and `Build something
/// new` are what they look like.
fn plain(text: &str) -> String {
    text.to_lowercase()
        .split(|letter: char| !letter.is_alphanumeric())
        .filter(|word| !word.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

async fn event(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    topic: String,
    aggregate_type: &'static str,
    aggregate_id: Uuid,
    event_type: &'static str,
    payload: Value,
) -> Result<(), ActionError> {
    append_raw_event(
        tx,
        ctx,
        &RawEvent {
            topic,
            board_id: None,
            aggregate_type,
            aggregate_id,
            event_type,
            payload,
            data: Value::Null,
            prev_data: Value::Null,
        },
    )
    .await
}

fn over(detail: &str) -> ActionError {
    ActionError::new(
        409,
        "conflict",
        format!("{detail} Your answer was not needed and nothing was changed."),
    )
}

fn failed(error: &dyn std::error::Error) -> ActionError {
    tracing::error!(%error, "type question");
    ActionError::internal()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn option(code: &str, hidden: bool) -> Offered {
        Offered {
            hidden,
            choice: Choice {
                key: code.to_owned(),
                title: format!("Label {code}"),
                explain: format!("Description of {code}"),
            },
        }
    }

    fn usual_choices() -> Vec<Choice> {
        pick(
            WORDING.project_type.choices.clone(),
            "delivery",
            &Value::Null,
        )
    }

    #[test]
    fn every_worded_choice_is_one_plain_line() {
        for kind in [&WORDING.project_type, &WORDING.request_type] {
            assert!(kind.choices.iter().any(|choice| choice.key == kind.always));
            for choice in &kind.choices {
                for line in [&choice.title, &choice.explain] {
                    assert!(!line.trim().is_empty(), "{choice:?}");
                    assert!(!line.contains(['\n', '_', '%']), "{line}");
                }
            }
        }
    }

    #[test]
    fn the_likeliest_choices_are_shown_in_a_fixed_order_with_the_commonest_one() {
        let odds = json!({"operations": 0.3, "development": 0.4, "media": 0.2, "delivery": 0.01,
                          "architecture": 0.05});
        assert_eq!(
            codes(&pick(
                WORDING.project_type.choices.clone(),
                "delivery",
                &odds
            )),
            ["delivery", "operations", "development", "media"]
        );
        assert_eq!(
            codes(&usual_choices()),
            ["delivery", "improvement", "operations", "research"]
        );
    }

    #[test]
    fn a_tenants_option_set_adds_and_hides_choices() {
        let options = [
            option("bug", true),
            option("new_feature", false),
            option("wish", false),
        ];
        assert_eq!(
            codes(&offer(&WORDING.request_type, &options, false)),
            ["new_feature", "wish"]
        );
    }

    #[test]
    fn an_answer_is_a_number_or_a_name() {
        let asked = TypeQuestion {
            id: Uuid::nil(),
            status: "pending".to_owned(),
            meta: json!({ "choices": usual_choices() }),
        };
        for note in [
            "1",
            " 1. ",
            "build something new",
            "“Build something new”",
            "delivery",
            "1. Build something new",
        ] {
            assert_eq!(choose(&asked, note).expect(note).0, "delivery", "{note}");
        }
        for note in ["", "5", "0", "11", "not 1", "development", "I approve"] {
            let refused = choose(&asked, note).expect_err(note);
            assert_eq!(refused.status, 422, "{note}");
        }
    }

    #[test]
    fn only_an_active_project_is_said_to_continue_by_itself() {
        for open in [true, false] {
            assert!(waiting(open, true, true).contains("continues by itself"));
            let idle = waiting(open, false, true);
            assert!(idle.contains("activate the project"), "{idle}");
            assert!(!idle.contains("by itself"), "{idle}");
        }
        let unasked = waiting(false, true, false);
        assert!(unasked.ends_with("Choose its type."), "{unasked}");
        assert!(!unasked.contains("by itself"), "{unasked}");
    }

    #[test]
    fn only_a_known_kind_of_person_counts_as_one() {
        for person in ["user", "human"] {
            assert!(crate::board::projects::is_person(person), "{person}");
        }
        for other in ["agent", "service", "robot", "User", ""] {
            assert!(!crate::board::projects::is_person(other), "{other}");
        }
    }

    #[test]
    fn the_question_repeats_the_idea_and_shows_no_code() {
        let parts = parts(Subject::Project(Uuid::nil()), "A shared\nshopping list");
        let shown = text(&parts, &usual_choices());
        assert!(shown.contains("“A shared shopping list”"), "{shown}");
        assert!(shown.contains("1. Build something new – "), "{shown}");
        assert!(
            !shown.contains("delivery") && !shown.contains('%'),
            "{shown}"
        );
        assert!(one_line(&"word ".repeat(400)).chars().count() <= QUOTED_CHARS + 1);
    }
}
