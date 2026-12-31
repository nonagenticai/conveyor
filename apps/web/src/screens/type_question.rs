//! The question about the kind of a project or request, as somebody who does not know conveyor
//! reads it (conveyor#4714): one question, each choice a button, one click is the answer.
//!
//! The server still judges who may answer; this card only shows a gate in plain words.

use std::collections::BTreeMap;
use std::sync::LazyLock;

use leptos::prelude::*;
use leptos_router::components::A;
use serde::Deserialize;
use serde_json::json;

use crate::api::{ApiError, InvokeOptions};
use crate::models::{ApprovalOut, ApprovalQuestionOut, ProjectView};
use crate::state::AppCtx;

/// The note of a person whose idea fits none of the choices.
const NONE_FITS: &str = "None of these fits";

/// The wording the question itself uses, so that a type has one name everywhere.
#[derive(Deserialize)]
struct TypeWording {
    project_type: TypeNames,
}

#[derive(Deserialize)]
struct TypeNames {
    choices: Vec<TypeName>,
}

#[derive(Deserialize)]
struct TypeName {
    key: String,
    title: String,
}

static TITLES: LazyLock<BTreeMap<String, String>> = LazyLock::new(|| {
    let wording: Option<TypeWording> = serde_json::from_str(include_str!(
        "../../../../crates/actions/src/type_question/wording.json"
    ))
    .ok();
    wording
        .into_iter()
        .flat_map(|wording| wording.project_type.choices)
        .map(|choice| (choice.key, choice.title))
        .collect()
});

/// A project type in plain words, when it has them.
pub fn type_title(code: &str) -> Option<String> {
    TITLES.get(code).cloned()
}

/// What the page says after an answer.
#[derive(Clone, Debug, PartialEq)]
pub struct Told {
    text: String,
    failed: bool,
    href: String,
    link: &'static str,
}

/// A refusal without the console's technical prefix.
fn plain(error: ApiError) -> String {
    match error {
        ApiError::Forbidden(detail)
        | ApiError::NotFound(detail)
        | ApiError::Conflict(detail)
        | ApiError::Invalid { detail, .. } => detail,
        other => other.to_string(),
    }
}

/// Record the answer and say what happens next.
async fn answer(
    ctx: AppCtx,
    approval_id: String,
    project_id: Option<String>,
    choice: Option<String>,
    if_none: String,
) -> Told {
    let (href, link) = match &project_id {
        Some(id) => (format!("/projects/{id}"), "Open the project"),
        None => ("/project-types".to_owned(), "See the requests"),
    };
    let input = json!({
        "approval_id": approval_id,
        "decision": if choice.is_some() { "approve" } else { "reject" },
        "note": choice.clone().unwrap_or_else(|| NONE_FITS.to_owned()),
    });
    let decided = ctx
        .invoke("approvals.decide", input, InvokeOptions::default())
        .await;
    let (text, failed) = match (decided, choice) {
        (Err(error), _) => (format!("Your answer was not saved. {}", plain(error)), true),
        (Ok(done), _) if done.output["status"] == "pending" => (
            "Your answer is saved. Somebody else has to answer too.".to_owned(),
            false,
        ),
        (Ok(_), None) => (
            format!("Your answer is saved: none of these fits. {if_none}"),
            false,
        ),
        (Ok(_), Some(title)) => {
            let next = match project_id {
                Some(id) => next_for_project(ctx, &id).await,
                None => "The request now waits until somebody approves it.".to_owned(),
            };
            (format!("Your answer “{title}” is saved. {next}"), false)
        }
    };
    Told {
        text,
        failed,
        href,
        link,
    }
}

/// What happens to a project now that it has a type, read from the project itself.
async fn next_for_project(ctx: AppCtx, id: &str) -> String {
    let project = ctx
        .client()
        .get(&format!("/api/projects/{id}"))
        .await
        .ok()
        .and_then(|view| serde_json::from_value::<ProjectView>(view).ok())
        .map(|view| view.project);
    let Some(project) = project else {
        return "Open the project to see how it goes on.".to_owned();
    };
    if project.status != "active" {
        return "The project does not run yet: open it and activate it to start it.".to_owned();
    }
    match project.meta["start_detail"].as_str() {
        Some(reason) if project.meta["start_state"] != "started" => {
            format!("The project does not run yet. {reason}")
        }
        _ => "The project now continues by itself.".to_owned(),
    }
}

/// What the page says after an answer, with the way to the project or request. The answered card
/// is gone by then, so the focus moves here.
#[component]
pub fn AnswerTold(told: RwSignal<Option<Told>>) -> impl IntoView {
    let place = NodeRef::<leptos::html::Div>::new();
    Effect::new(move |_| {
        if told.get().is_some()
            && let Some(element) = place.get()
        {
            let _ = element.focus();
        }
    });
    move || {
        told.get().map(|told| {
            let role = if told.failed { "alert" } else { "status" };
            view! {
                <div
                    node_ref=place
                    class="notice"
                    tabindex="-1"
                    role=role
                    data-testid="question-told"
                >
                    <p>{told.text}</p>
                    <A href=told.href>{told.link}</A>
                </div>
            }
        })
    }
}

/// One question with its choices. `refusal` is the reason why the caller may not answer it.
#[component]
pub fn QuestionCard(
    row: ApprovalOut,
    question: ApprovalQuestionOut,
    self_approval: String,
    refusal: Option<&'static str>,
    on_told: Callback<Told>,
) -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let busy = RwSignal::new(false);
    let subject = StoredValue::new((
        row.id.clone(),
        row.project_id.clone(),
        question.if_none.clone(),
    ));
    let send = move |choice: Option<String>| {
        if busy.get_untracked() {
            return;
        }
        busy.set(true);
        let (id, project, if_none) = subject.get_value();
        leptos::task::spawn_local(async move {
            on_told.run(answer(ctx, id, project, choice, if_none).await);
        });
    };
    let closed = refusal.is_some();
    let title_id = format!("question-{}", row.id);
    let none_id = format!("question-none-{}", row.id);
    let choices = question
        .choices
        .into_iter()
        .map(|choice| {
            let title = choice.title.clone();
            view! {
                <button
                    type="button"
                    class="btn question-choice"
                    data-testid="question-choice"
                    disabled=move || closed || busy.get()
                    on:click=move |_| send(Some(title.clone()))
                >
                    <strong>{choice.title}</strong>
                    " "
                    <span>{choice.explain}</span>
                </button>
            }
        })
        .collect_view();

    view! {
        <article
            class="panel approval-row"
            data-approval=row.id.clone()
            data-testid="type-question"
            aria-labelledby=title_id.clone()
        >
            <h2 id=title_id.clone()>{question.question}</h2>
            <p>{format!("The idea: “{}”", question.words)}</p>
            <p>"Click the answer that fits best. " {question.after}</p>
            {refusal.map(|reason| view! { <p class="refusal">{reason}</p> })}
            <div class="question-choices" role="group" aria-labelledby=title_id.clone()>
                {choices}
            </div>
            <button
                type="button"
                class="btn"
                data-testid="question-none"
                aria-describedby=none_id.clone()
                disabled=move || closed || busy.get()
                on:click=move |_| send(None)
            >
                {NONE_FITS}
            </button>
            <p class="muted" id=none_id>{question.if_none}</p>
            <details>
                <summary>"Details"</summary>
                <p class="muted">
                    <span class="mono">{row.gate}</span>
                    {row.target.map(|target| view! { " · " <span class="mono">{target}</span> })}
                    {row.requested_by_label.map(|name| format!(" · requested by {name}"))}
                    {format!(
                        " · {} of {} decisions · self-approval: {self_approval}",
                        row.approvals, row.required_decisions,
                    )}
                </p>
            </details>
        </article>
    }
}
