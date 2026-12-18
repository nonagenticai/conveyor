//! Review — the cross-project review queue (conveyor#2122 P3).
//!
//! `review.artifacts` is the one read: every document awaiting publish, delivery manifest, open
//! run review and open annotation in the tenant, oldest first, grouped by project. The kind
//! filter re-invokes the action with `{"kind": …}`, so the server does the narrowing. A row opens
//! its artefact: the two document classes render through [`DocumentArtifact`], the run classes
//! through the run's driving job and [`Artifact`], and an annotation row also lists the run's
//! annotations. A detached annotation (its run was pruned) renders from the queue row's own
//! `body`, `author_id` and `timecode_ms`. A server 403 (the `runs:read` scope is missing) is a
//! named permission state, and an empty queue is a named empty state — never a fixture row.

use leptos::prelude::*;
use serde::Deserialize;
use serde_json::{Value, json};

use crate::api::{ApiError, InvokeOptions};
use crate::components::{Empty, ErrorPanel};
use crate::screens::studio::artifact::{Artifact, DocumentArtifact, RunArtifact, run_artifacts};
use crate::state::AppCtx;

/// One queued artefact, as `review.artifacts` returns it.
#[derive(Clone, Debug, Default, Deserialize)]
struct ReviewRow {
    #[serde(default)]
    kind: String,
    #[serde(default)]
    project_id: Option<String>,
    #[serde(default)]
    project_name: Option<String>,
    #[serde(default)]
    title: String,
    #[serde(default)]
    created_at: String,
    #[serde(default)]
    age_seconds: i64,
    #[serde(default)]
    document_id: Option<String>,
    #[serde(default)]
    run_id: Option<String>,
    #[serde(default)]
    item_id: Option<String>,
    #[serde(default)]
    stage_id: Option<String>,
    /// Carried only for annotation-class rows (some only for a detached annotation).
    #[serde(default)]
    body: Option<String>,
    #[serde(default)]
    author_id: Option<String>,
    #[serde(default)]
    timecode_ms: Option<i64>,
}

/// One annotation, as `annotations.list` returns it.
#[derive(Clone, Debug, Default, Deserialize)]
struct AnnotationRow {
    #[serde(default)]
    id: String,
    #[serde(default)]
    body: String,
    #[serde(default)]
    timecode_ms: Option<i64>,
    #[serde(default)]
    state: String,
    #[serde(default)]
    author_id: String,
    #[serde(default)]
    created_at: String,
}

/// The slice of `runs.get` this screen needs: the job that drove the run.
#[derive(Clone, Debug, Default, Deserialize)]
struct RunDetail {
    #[serde(default)]
    job: Option<RunJob>,
}

#[derive(Clone, Debug, Default, Deserialize)]
struct RunJob {
    #[serde(default)]
    id: String,
}

/// One document, as `documents.get` returns it: the detail pane renders its body, which is what a
/// delivery manifest's notes live in.
#[derive(Clone, Debug, Default, Deserialize)]
struct DocumentDetail {
    #[serde(default)]
    kind: String,
    #[serde(default)]
    status: String,
    #[serde(default)]
    content_type: Option<String>,
    #[serde(default)]
    body: Option<String>,
    #[serde(default)]
    published_at: Option<String>,
    /// Set while an author's publish request is open; the decision controls appear only then.
    #[serde(default)]
    publish_requested_at: Option<String>,
    #[serde(default)]
    version: i64,
    #[serde(default)]
    updated_at: String,
}

fn dash(value: Option<&String>) -> String {
    value
        .filter(|text| !text.trim().is_empty())
        .cloned()
        .unwrap_or_else(|| "—".to_owned())
}

fn project_label(row: &ReviewRow) -> String {
    row.project_name
        .clone()
        .filter(|name| !name.trim().is_empty())
        .unwrap_or_else(|| "No project".to_owned())
}

/// `just now` / `12 min` / `3 h` / `2 d` from the action's own `age_seconds`, never recomputed
/// from a client clock.
fn age_label(seconds: i64) -> String {
    let seconds = seconds.max(0);
    match seconds {
        0..=59 => "just now".to_owned(),
        60..=3_599 => format!("{} min", seconds / 60),
        3_600..=86_399 => {
            let hours = seconds / 3_600;
            let minutes = (seconds % 3_600) / 60;
            if minutes == 0 {
                format!("{hours} h")
            } else {
                format!("{hours} h {minutes} m")
            }
        }
        _ => {
            let days = seconds / 86_400;
            let hours = (seconds % 86_400) / 3_600;
            if hours == 0 {
                format!("{days} d")
            } else {
                format!("{days} d {hours} h")
            }
        }
    }
}

fn timecode_label(milliseconds: Option<i64>) -> String {
    match milliseconds {
        Some(ms) if ms >= 0 => {
            let total = ms / 1_000;
            format!("{}:{:02}", total / 60, total % 60)
        }
        _ => "—".to_owned(),
    }
}

/// `review.artifacts` answers `{ "items": [...] }`; a bare array is accepted too.
fn items_from_output(output: Value) -> Result<Vec<ReviewRow>, ApiError> {
    let items = if output.is_array() {
        output
    } else {
        output
            .get("items")
            .cloned()
            .unwrap_or(Value::Array(Vec::new()))
    };
    serde_json::from_value(items)
        .map_err(|error| ApiError::Network(format!("review queue: {error}")))
}

#[component]
pub fn ReviewScreen() -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let refresh = RwSignal::new(0_u32);
    let kind = RwSignal::new(String::new());
    let selected = RwSignal::new(Option::<ReviewRow>::None);
    // The open row's own artefact targets, set on click so the readers below are driven by
    // signals, not by re-deriving the row.
    let document = RwSignal::new(Option::<String>::None);
    let run_target = RwSignal::new(Option::<String>::None);
    let annotation_run = RwSignal::new(Option::<String>::None);
    // A detached annotation (its run was pruned, so `review.artifacts` carries `run_id: null`
    // and `item_id` is the annotation id) cannot be fetched through `annotations.list` by run;
    // its queue row's own `body`, `author_id` and `timecode_ms` are shown as the one annotation
    // so it can still be applied or dismissed.
    let detached_annotation = RwSignal::new(Option::<AnnotationRow>::None);

    let queue = LocalResource::new(move || {
        // Every reactive input is read before the first await.
        let _tenant = ctx.tenant.get();
        let _ = refresh.get();
        let client = ctx.client();
        let kind = kind.get();
        // The served manifest is the role's read: absent, this is the permission state, not an
        // invocation the server would allow because the route exists.
        let granted = ctx.has_action("review.artifacts");
        async move {
            if !granted {
                return Ok(Vec::new());
            }
            let mut input = json!({});
            if !kind.is_empty() {
                input["kind"] = json!(kind);
            }
            let invocation = client
                .invoke("review.artifacts", input, InvokeOptions::default())
                .await?;
            items_from_output(invocation.output)
        }
    });
    let retry = Callback::new(move |_| queue.refetch());

    // The two document classes: `documents.get` carries the body a delivery manifest's notes live
    // in; `DocumentArtifact` below renders the stored bytes for a media document.
    let document_detail = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        let _ = refresh.get();
        let id = document.get();
        let client = ctx.client();
        async move {
            let Some(id) = id else {
                return Ok(None::<DocumentDetail>);
            };
            let invocation = client
                .invoke(
                    "documents.get",
                    json!({ "id": id }),
                    InvokeOptions::default(),
                )
                .await?;
            let row: DocumentDetail = serde_json::from_value(invocation.output)
                .map_err(|error| ApiError::Network(format!("document: {error}")))?;
            Ok(Some(row))
        }
    });
    let retry_document = Callback::new(move |_| document_detail.refetch());

    // The run classes: `runs.get` names the driving job, whose artefacts the shared reader lists.
    let run_artefacts = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        let _ = refresh.get();
        let run = run_target.get();
        let client = ctx.client();
        async move {
            let Some(run) = run else {
                return Ok(None::<(Option<String>, Vec<RunArtifact>)>);
            };
            let invocation = client
                .invoke("runs.get", json!({ "id": run }), InvokeOptions::default())
                .await?;
            let job_id = serde_json::from_value::<RunDetail>(invocation.output)
                .ok()
                .and_then(|detail| detail.job)
                .map(|job| job.id)
                .filter(|id| !id.trim().is_empty());
            let Some(job_id) = job_id else {
                return Ok(Some((None::<String>, Vec::<RunArtifact>::new())));
            };
            let artefacts = run_artifacts(&ctx, &job_id).await?;
            Ok(Some((Some(job_id), artefacts)))
        }
    });
    let retry_run = Callback::new(move |_| run_artefacts.refetch());

    let annotations = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        let _ = refresh.get();
        let run = annotation_run.get();
        let detached = detached_annotation.get();
        let client = ctx.client();
        async move {
            let Some(run) = run else {
                return Ok(detached.into_iter().collect::<Vec<AnnotationRow>>());
            };
            let invocation = client
                .invoke(
                    "annotations.list",
                    json!({ "run_id": run }),
                    InvokeOptions::default(),
                )
                .await?;
            let items = invocation
                .output
                .get("items")
                .cloned()
                .unwrap_or(Value::Array(Vec::new()));
            serde_json::from_value(items)
                .map_err(|error| ApiError::Network(format!("annotations: {error}")))
        }
    });
    let retry_annotations = Callback::new(move |_| annotations.refetch());

    let refresh_all = Callback::new(move |_| {
        queue.refetch();
        document_detail.refetch();
        run_artefacts.refetch();
        annotations.refetch();
    });

    let open = move |row: ReviewRow| {
        document.set(row.document_id.clone());
        run_target.set(row.run_id.clone());
        annotation_run.set(
            (row.kind == "annotation")
                .then(|| row.run_id.clone())
                .flatten(),
        );
        // A detached row already decided in this session keeps its terminal state even if a
        // stale queue refresh still lists the open row.
        let prior_state = detached_annotation
            .get_untracked()
            .filter(|detached| row.item_id.as_deref() == Some(detached.id.as_str()))
            .map(|detached| detached.state);
        detached_annotation.set(if row.kind == "annotation" && row.run_id.is_none() {
            row.item_id.clone().map(|id| AnnotationRow {
                id,
                body: row.body.clone().unwrap_or_default(),
                timecode_ms: row.timecode_ms,
                state: prior_state.unwrap_or_else(|| "open".to_owned()),
                author_id: row.author_id.clone().unwrap_or_else(|| "—".to_owned()),
                created_at: row.created_at.clone(),
            })
        } else {
            None
        });
        selected.set(Some(row));
    };
    let close = move |_event: web_sys::MouseEvent| {
        selected.set(None);
        document.set(None);
        run_target.set(None);
        annotation_run.set(None);
        detached_annotation.set(None);
    };

    view! {
        <section class="screen" aria-labelledby="review-title">
            <header class="screen-head">
                <div>
                    <h1 id="review-title">"Review"</h1>
                    <p class="muted">
                        "Everything waiting for a review decision across the tenant's projects: pending-publish documents, delivery manifests, open run reviews and open annotations, oldest first."
                    </p>
                </div>
                <button class="btn" data-testid="review-refresh" on:click=move |_| refresh_all.run(())>
                    "Refresh"
                </button>
            </header>
            <div class="filterbar">
                <label class="filter">
                    <span>"Kind"</span>
                    <select data-testid="review-filter-kind"
                        on:change=move |event| kind.set(event_target_value(&event))>
                        <option value="">"all kinds"</option>
                        <option value="document">"document"</option>
                        <option value="delivery-manifest">"delivery-manifest"</option>
                        <option value="run-review">"run-review"</option>
                        <option value="annotation">"annotation"</option>
                    </select>
                </label>
            </div>
            {move || {
                if !ctx.has_action("review.artifacts") {
                    return view! {
                        <div class="panel problem" role="alert" data-testid="review-permission">
                            <h2>"Review is outside this role's scope"</h2>
                            <p>
                                "review.artifacts is not in this role's manifest, so the cross-project queue is unavailable."
                            </p>
                            <p class="muted">
                                "review.artifacts needs the documents:read and runs:read scopes. Ask the tenant admin to grant them; the queue stays unavailable until then."
                            </p>
                        </div>
                    }.into_any();
                }
                match queue.get() {
                None => view! { <p class="muted">"Reading the review queue…"</p> }.into_any(),
                Some(Err(ApiError::Forbidden(detail))) => view! {
                    <div class="panel problem" role="alert" data-testid="review-permission">
                        <h2>"Review is outside this role's scope"</h2>
                        <p>{format!("review.artifacts was refused: {detail}")}</p>
                        <p class="muted">
                            "review.artifacts needs the documents:read and runs:read scopes. Ask the tenant admin to grant them; the queue stays unavailable until then."
                        </p>
                    </div>
                }.into_any(),
                Some(Err(error)) => view! { <ErrorPanel error=error on_retry=retry/> }.into_any(),
                Some(Ok(rows)) if rows.is_empty() => view! {
                    <div data-testid="review-empty">
                        <Empty message="No artefact is waiting for review. A document with a pending publish, a delivery manifest, an open run review or an open annotation puts an item here.".to_owned()/>
                    </div>
                }.into_any(),
                Some(Ok(rows)) => {
                    let mut groups: Vec<(String, Vec<ReviewRow>)> = Vec::new();
                    for row in rows {
                        let name = project_label(&row);
                        let found = groups
                            .iter()
                            .position(|(key, _)| key.as_str() == name.as_str());
                        match found {
                            Some(index) => groups[index].1.push(row),
                            None => groups.push((name, vec![row])),
                        }
                    }
                    view! {
                        <table class="table" data-testid="review-queue">
                            <thead>
                                <tr>
                                    <th>"Kind"</th><th>"Title"</th><th>"Age"</th><th></th>
                                </tr>
                            </thead>
                            {groups.into_iter().map(|(project, items)| view! {
                                <tbody>
                                    <tr class="group">
                                        <td colspan="4"><strong>{project}</strong></td>
                                    </tr>
                                    {items.into_iter().map(|row| {
                                        let kind = row.kind.clone();
                                        let title = row.title.clone();
                                        let age = age_label(row.age_seconds);
                                        let open_row = row.clone();
                                        view! {
                                            <tr data-testid="review-row"
                                                style="cursor:pointer"
                                                on:click=move |_| open(open_row.clone())>
                                                <td>{kind}</td>
                                                <td><strong>{title}</strong></td>
                                                <td>{age}</td>
                                                <td>
                                                    <button class="btn small">"Open"</button>
                                                </td>
                                            </tr>
                                        }
                                    }).collect_view()}
                                </tbody>
                            }).collect_view()}
                        </table>
                    }.into_any()
                }
                }
            }}

            {move || selected.get().map(|row| {
                let is_document = matches!(row.kind.as_str(), "document" | "delivery-manifest");
                let is_annotation = row.kind == "annotation";
                let meta = format!(
                    "{} · {} · {} · created {} · item {} · stage {} · project {}",
                    row.kind,
                    project_label(&row),
                    age_label(row.age_seconds),
                    row.created_at,
                    dash(row.item_id.as_ref()),
                    dash(row.stage_id.as_ref()),
                    dash(row.project_id.as_ref()),
                );
                let run_link = row.run_id.clone();
                // The decision state is per open row: the notice is the server's answer, never a
                // guess, and `busy` stops a second click landing during the call.
                let is_run_review = row.kind == "run-review";
                let item_id = row.item_id.clone();
                let document_id = row.document_id.clone();
                let notice = RwSignal::new(Option::<String>::None);
                let busy = RwSignal::new(false);
                view! {
                    <section class="panel" data-testid="review-detail">
                        <div class="panel-head">
                            <div>
                                <h2>{row.title.clone()}</h2>
                                <p class="muted mono">{meta}</p>
                            </div>
                            <button class="btn small" on:click=close>"Close"</button>
                        </div>
                        {move || notice.get().map(|message| view! {
                            <p class="notice" role="alert" data-testid="review-decision-notice">{message}</p>
                        })}
                        {if is_document {
                            view! {
                                {move || match document_detail.get() {
                                    None => view! { <p class="muted">"Reading the document…"</p> }.into_any(),
                                    Some(Err(error)) => view! { <ErrorPanel error=error on_retry=retry_document/> }.into_any(),
                                    Some(Ok(None)) => view! {
                                        <Empty message="This row names no document, so no preview can be read.".to_owned()/>
                                    }.into_any(),
                                    Some(Ok(Some(doc))) => {
                                        let meta = format!(
                                            "{} · {} · {} · v{} · published {} · request {} · updated {}",
                                            doc.kind,
                                            doc.status,
                                            dash(doc.content_type.as_ref()),
                                            doc.version,
                                            dash(doc.published_at.as_ref()),
                                            dash(doc.publish_requested_at.as_ref()),
                                            doc.updated_at,
                                        );
                                        // The document decision, under the server's own rules: a
                                        // publish and a return are admin transitions (`can_publish`),
                                        // and a publish needs the row's If-Match version. The control
                                        // is offered whenever the role's manifest carries the action;
                                        // a role that is not an admin is offered it too, because the
                                        // server's refusal is the authority and is shown verbatim.
                                        let pending = doc.publish_requested_at.is_some();
                                        let version = doc.version;
                                        let can_publish_action = ctx.has_action("documents.publish");
                                        let can_return_action = ctx.has_action("documents.return");
                                        let id_for_publish = document_id.clone();
                                        let id_for_return = document_id.clone();
                                        let note = RwSignal::new(String::new());
                                        let on_publish = move |_event: web_sys::MouseEvent| {
                                            if busy.get_untracked() {
                                                return;
                                            }
                                            let Some(id) = id_for_publish.clone() else {
                                                return;
                                            };
                                            busy.set(true);
                                            notice.set(None);
                                            leptos::task::spawn_local(async move {
                                                match ctx
                                                    .invoke(
                                                        "documents.publish",
                                                        json!({ "id": id, "publish": true }),
                                                        InvokeOptions {
                                                            if_match: Some(version),
                                                            ..Default::default()
                                                        },
                                                    )
                                                    .await
                                                {
                                                    Ok(_) => {
                                                        notice.set(Some(
                                                            "Published. The output is now public.".to_owned(),
                                                        ));
                                                        refresh_all.run(());
                                                    }
                                                    Err(error) => notice.set(Some(error.to_string())),
                                                }
                                                busy.set(false);
                                            });
                                        };
                                        let on_return = move |_event: web_sys::MouseEvent| {
                                            if busy.get_untracked() {
                                                return;
                                            }
                                            let note_text = note.get_untracked().trim().to_owned();
                                            if note_text.is_empty() {
                                                notice.set(Some(
                                                    "A note is required to return a draft.".to_owned(),
                                                ));
                                                return;
                                            }
                                            let Some(id) = id_for_return.clone() else {
                                                return;
                                            };
                                            busy.set(true);
                                            notice.set(None);
                                            leptos::task::spawn_local(async move {
                                                match ctx
                                                    .invoke(
                                                        "documents.return",
                                                        json!({ "id": id, "note": note_text }),
                                                        InvokeOptions {
                                                            if_match: Some(version),
                                                            ..Default::default()
                                                        },
                                                    )
                                                    .await
                                                {
                                                    Ok(_) => {
                                                        notice.set(Some(
                                                            "Returned. The request is closed and the author's note is recorded.".to_owned(),
                                                        ));
                                                        refresh_all.run(());
                                                    }
                                                    Err(error) => notice.set(Some(error.to_string())),
                                                }
                                                busy.set(false);
                                            });
                                        };
                                        view! {
                                            <p class="muted mono" data-testid="review-document-meta">{meta}</p>
                                            {doc.body.clone().map(|body| view! {
                                                <pre class="code" data-testid="review-document-body">{body}</pre>
                                            })}
                                            {if !pending {
                                                view! {
                                                    <p class="muted" data-testid="review-no-publish-request">
                                                        "No publish request is open on this output, so there is nothing to publish or return."
                                                    </p>
                                                }.into_any()
                                            } else {
                                                view! {
                                                    <div class="toolbar" data-testid="review-document-decision">
                                                        {(!can_publish_action).then(|| view! {
                                                            <span class="muted" data-testid="review-publish-permission">
                                                                "documents.publish is not in this role's manifest, so this output cannot be published here."
                                                            </span>
                                                        })}
                                                        {(!can_return_action).then(|| view! {
                                                            <span class="muted" data-testid="review-return-permission">
                                                                "documents.return is not in this role's manifest, so this output cannot be returned here."
                                                            </span>
                                                        })}
                                                        {can_publish_action.then(|| view! {
                                                            <button
                                                                class="btn small"
                                                                data-testid="review-publish"
                                                                disabled=move || busy.get()
                                                                on:click=on_publish
                                                            >
                                                                "Publish"
                                                            </button>
                                                        })}
                                                        {can_return_action.then(|| view! {
                                                            <input
                                                                type="text"
                                                                aria-label="Return note"
                                                                placeholder="Why is this returned to its author?"
                                                                data-testid="review-return-note"
                                                                prop:value=move || note.get()
                                                                on:input=move |event| note.set(event_target_value(&event))
                                                            />
                                                            <button
                                                                class="btn small"
                                                                data-testid="review-return"
                                                                disabled=move || busy.get()
                                                                on:click=on_return
                                                            >
                                                                "Return"
                                                            </button>
                                                        })}
                                                    </div>
                                                }.into_any()
                                            }}
                                        }.into_any()
                                    }
                                }}
                                <h3>"Stored bytes"</h3>
                                <DocumentArtifact id=document/>
                            }.into_any()
                        } else {
                            view! {
                                <p>
                                    <a class="link" href=run_link.map(|id| format!("/runs/{id}")).unwrap_or_else(|| "/runs".to_owned())>
                                        "Open the run screen"
                                    </a>
                                </p>
                                <h3>"Artefacts"</h3>
                                {move || match run_artefacts.get() {
                                    None => view! { <p class="muted">"Reading the run's artefacts…"</p> }.into_any(),
                                    Some(Err(error)) => view! { <ErrorPanel error=error on_retry=retry_run/> }.into_any(),
                                    Some(Ok(None)) => view! {
                                        <Empty message="This row names no run, so no artefact can be read.".to_owned()/>
                                    }.into_any(),
                                    Some(Ok(Some((None, _)))) => view! {
                                        <Empty message="The run has no driving job yet, so it has produced no artefact.".to_owned()/>
                                    }.into_any(),
                                    Some(Ok(Some((Some(_), artefacts)))) if artefacts.is_empty() => view! {
                                        <Empty message="The run's job has produced no artefact yet.".to_owned()/>
                                    }.into_any(),
                                    Some(Ok(Some((Some(job_id), artefacts)))) => view! {
                                        <div data-testid="review-artefacts">
                                            {artefacts.into_iter().map(|artifact| {
                                                view! { <Artifact job_id=job_id.clone() artifact=artifact/> }
                                            }).collect_view()}
                                        </div>
                                    }.into_any(),
                                }}
                                {is_annotation.then(|| view! {
                                    <div data-testid="review-annotations">
                                        <h3>"Annotations"</h3>
                                        {move || match annotations.get() {
                                            None => view! { <p class="muted">"Reading the run's annotations…"</p> }.into_any(),
                                            Some(Err(error)) => view! { <ErrorPanel error=error on_retry=retry_annotations/> }.into_any(),
                                            Some(Ok(rows)) if rows.is_empty() => view! {
                                                <Empty message="No annotation is recorded on this run.".to_owned()/>
                                            }.into_any(),
                                            Some(Ok(rows)) => view! {
                                                <table class="table">
                                                    <thead>
                                                        <tr>
                                                            <th>"Body"</th><th>"Timecode"</th><th>"State"</th>
                                                            <th>"Author"</th><th>"Created"</th><th>"Decision"</th>
                                                        </tr>
                                                    </thead>
                                                    <tbody>
                                                        {rows.into_iter().map(|annotation| {
                                                            let timecode = timecode_label(annotation.timecode_ms);
                                                            // `annotations.apply` takes
                                                            // `{id, resolution_ref}` and
                                                            // `annotations.dismiss` takes
                                                            // `{id, reason}`; the lifecycle is
                                                            // `open -> applied | dismissed` and a
                                                            // terminal annotation refuses a second
                                                            // transition. The refusal is shown
                                                            // verbatim, and the controls stay
                                                            // present on a terminal row; on an
                                                            // attached terminal row they stay
                                                            // enabled so the refusal is observable
                                                            // rather than hidden behind a dead
                                                            // state, and they are disabled only
                                                            // when the row is detached (its run
                                                            // was pruned) and already terminal.
                                                            let annotation_state = annotation.state.clone();
                                                            let state_is_open = annotation.state == "open";
                                                            let is_detached_row = detached_annotation
                                                                .get_untracked()
                                                                .is_some_and(|detached| detached.id == annotation.id);
                                                            let can_apply = ctx.has_action("annotations.apply");
                                                            let can_dismiss = ctx.has_action("annotations.dismiss");
                                                            let apply_id = annotation.id.clone();
                                                            let dismiss_id = annotation.id.clone();
                                                            let resolution = RwSignal::new(String::new());
                                                            let dismiss_reason = RwSignal::new(String::new());
                                                            let on_apply = move |_event: web_sys::MouseEvent| {
                                                                if busy.get_untracked() {
                                                                    return;
                                                                }
                                                                let reference =
                                                                    resolution.get_untracked().trim().to_owned();
                                                                if reference.is_empty() {
                                                                    notice.set(Some(
                                                                        "A resolution reference is required to apply an annotation."
                                                                            .to_owned(),
                                                                    ));
                                                                    return;
                                                                }
                                                                let id = apply_id.clone();
                                                                let decided_id = id.clone();
                                                                busy.set(true);
                                                                notice.set(None);
                                                                leptos::task::spawn_local(async move {
                                                                    match ctx
                                                                        .invoke(
                                                                            "annotations.apply",
                                                                            json!({ "id": id, "resolution_ref": reference }),
                                                                            InvokeOptions::default(),
                                                                        )
                                                                        .await
                                                                    {
                                                                        Ok(_) => {
                                                                            // A detached annotation has no run query to
                                                                            // refresh its state, so record the decision
                                                                            // on the synthetic row; otherwise it would
                                                                            // stay `open` with live controls.
                                                                            if let Some(mut detached) = detached_annotation
                                                                                .get_untracked()
                                                                                .filter(|detached| detached.id == decided_id)
                                                                            {
                                                                                detached.state = "applied".to_owned();
                                                                                detached_annotation.set(Some(detached));
                                                                            }
                                                                            notice.set(Some(
                                                                                "Applied. The annotation records what resolved it."
                                                                                    .to_owned(),
                                                                            ));
                                                                            refresh_all.run(());
                                                                        }
                                                                        Err(error) => notice.set(Some(error.to_string())),
                                                                    }
                                                                    busy.set(false);
                                                                });
                                                            };
                                                            let on_dismiss = move |_event: web_sys::MouseEvent| {
                                                                if busy.get_untracked() {
                                                                    return;
                                                                }
                                                                let reason_text =
                                                                    dismiss_reason.get_untracked().trim().to_owned();
                                                                if reason_text.is_empty() {
                                                                    notice.set(Some(
                                                                        "A reason is required to dismiss an annotation."
                                                                            .to_owned(),
                                                                    ));
                                                                    return;
                                                                }
                                                                let id = dismiss_id.clone();
                                                                let decided_id = id.clone();
                                                                busy.set(true);
                                                                notice.set(None);
                                                                leptos::task::spawn_local(async move {
                                                                    match ctx
                                                                        .invoke(
                                                                            "annotations.dismiss",
                                                                            json!({ "id": id, "reason": reason_text }),
                                                                            InvokeOptions::default(),
                                                                        )
                                                                        .await
                                                                    {
                                                                        Ok(_) => {
                                                                            // Same as apply: a detached row has no run
                                                                            // query, so record the terminal state here.
                                                                            if let Some(mut detached) = detached_annotation
                                                                                .get_untracked()
                                                                                .filter(|detached| detached.id == decided_id)
                                                                            {
                                                                                detached.state = "dismissed".to_owned();
                                                                                detached_annotation.set(Some(detached));
                                                                            }
                                                                            notice.set(Some(
                                                                                "Dismissed. The annotation records why it does not apply."
                                                                                    .to_owned(),
                                                                            ));
                                                                            refresh_all.run(());
                                                                        }
                                                                        Err(error) => notice.set(Some(error.to_string())),
                                                                    }
                                                                    busy.set(false);
                                                                });
                                                            };
                                                            view! {
                                                                <tr data-testid="review-annotation" data-id=annotation.id.clone()>
                                                                    <td>{annotation.body.clone()}</td>
                                                                    <td class="mono">{timecode}</td>
                                                                    <td>{annotation.state.clone()}</td>
                                                                    <td class="mono">{annotation.author_id.clone()}</td>
                                                                    <td>{annotation.created_at.clone()}</td>
                                                                    <td>
                                                                        <div class="toolbar">
                                                                            {(!state_is_open).then(move || view! {
                                                                                <span class="muted" data-testid="review-annotation-terminal">
                                                                                    {format!("This annotation is {annotation_state}; a terminal annotation never changes again, and the server refuses any further transition.")}
                                                                                </span>
                                                                            })}
                                                                            {(!can_apply).then(|| view! {
                                                                                <span class="muted" data-testid="review-annotation-apply-permission">
                                                                                    "annotations.apply is not in this role's manifest, so this annotation cannot be applied here."
                                                                                </span>
                                                                            })}
                                                                            {(!can_dismiss).then(|| view! {
                                                                                <span class="muted" data-testid="review-annotation-dismiss-permission">
                                                                                    "annotations.dismiss is not in this role's manifest, so this annotation cannot be dismissed here."
                                                                                </span>
                                                                            })}
                                                                            {can_apply.then(|| view! {
                                                                                <input
                                                                                    type="text"
                                                                                    aria-label="Resolution reference"
                                                                                    placeholder="What was it applied to?"
                                                                                    data-testid="review-annotation-apply-ref"
                                                                                    disabled=move || busy.get() || (is_detached_row && !state_is_open)
                                                                                    prop:value=move || resolution.get()
                                                                                    on:input=move |event| resolution.set(event_target_value(&event))
                                                                                />
                                                                                <button
                                                                                    class="btn small"
                                                                                    data-testid="review-annotation-apply"
                                                                                    disabled=move || busy.get() || (is_detached_row && !state_is_open)
                                                                                    on:click=on_apply
                                                                                >
                                                                                    "Apply"
                                                                                </button>
                                                                            })}
                                                                            {can_dismiss.then(|| view! {
                                                                                <input
                                                                                    type="text"
                                                                                    aria-label="Annotation dismissal reason"
                                                                                    placeholder="Why does it not apply?"
                                                                                    data-testid="review-annotation-dismiss-reason"
                                                                                    disabled=move || busy.get() || (is_detached_row && !state_is_open)
                                                                                    prop:value=move || dismiss_reason.get()
                                                                                    on:input=move |event| dismiss_reason.set(event_target_value(&event))
                                                                                />
                                                                                <button
                                                                                    class="btn small"
                                                                                    data-testid="review-annotation-dismiss"
                                                                                    disabled=move || busy.get() || (is_detached_row && !state_is_open)
                                                                                    on:click=on_dismiss
                                                                                >
                                                                                    "Dismiss"
                                                                                </button>
                                                                            })}
                                                                        </div>
                                                                    </td>
                                                                </tr>
                                                            }
                                                        }).collect_view()}
                                                    </tbody>
                                                </table>
                                            }.into_any(),
                                        }}
                                    </div>
                                })}
                            }.into_any()
                        }}
                        {is_run_review.then(move || {
                            // `review.dismiss` takes `{item_id, reason}`; the reason is required by
                            // the server, and an empty one is refused here before the call so no
                            // silent dismissal is ever recorded. A refusal is shown verbatim.
                            let can_dismiss = ctx.has_action("review.dismiss");
                            let id = item_id.clone();
                            let reason = RwSignal::new(String::new());
                            let on_dismiss = move |_event: web_sys::MouseEvent| {
                                if busy.get_untracked() {
                                    return;
                                }
                                let reason_text = reason.get_untracked().trim().to_owned();
                                if reason_text.is_empty() {
                                    notice.set(Some(
                                        "A reason is required to dismiss a review item.".to_owned(),
                                    ));
                                    return;
                                }
                                let Some(id) = id.clone() else {
                                    return;
                                };
                                busy.set(true);
                                notice.set(None);
                                leptos::task::spawn_local(async move {
                                    match ctx
                                        .invoke(
                                            "review.dismiss",
                                            json!({ "item_id": id, "reason": reason_text }),
                                            InvokeOptions::default(),
                                        )
                                        .await
                                    {
                                        Ok(_) => {
                                            notice.set(Some(
                                                "Dismissed. The item left the review queue.".to_owned(),
                                            ));
                                            refresh_all.run(());
                                        }
                                        Err(error) => notice.set(Some(error.to_string())),
                                    }
                                    busy.set(false);
                                });
                            };
                            view! {
                                <div data-testid="review-run-decision">
                                    <h3>"Decision"</h3>
                                    {if !can_dismiss {
                                        view! {
                                            <p class="muted" data-testid="review-dismiss-permission">
                                                "review.dismiss is not in this role's manifest, so this run review cannot be dismissed here."
                                            </p>
                                        }.into_any()
                                    } else if item_id.is_none() {
                                        view! {
                                            <p class="muted">
                                                "This row names no review item, so there is nothing to dismiss."
                                            </p>
                                        }.into_any()
                                    } else {
                                        view! {
                                            <div class="toolbar">
                                                <input
                                                    type="text"
                                                    aria-label="Dismissal reason"
                                                    placeholder="Why is this item dismissed?"
                                                    data-testid="review-dismiss-reason"
                                                    prop:value=move || reason.get()
                                                    on:input=move |event| reason.set(event_target_value(&event))
                                                />
                                                <button
                                                    class="btn small"
                                                    data-testid="review-dismiss"
                                                    disabled=move || busy.get()
                                                    on:click=on_dismiss
                                                >
                                                    "Dismiss"
                                                </button>
                                            </div>
                                        }.into_any()
                                    }}
                                </div>
                            }
                        })}
                    </section>
                }
            })}
        </section>
    }
}
