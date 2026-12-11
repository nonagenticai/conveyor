//! Review — the cross-project review queue (conveyor#2122 P3).
//!
//! `review.artifacts` is the one read: every document awaiting publish, delivery manifest, open
//! run review and open annotation in the tenant, oldest first, grouped by project. The kind
//! filter re-invokes the action with `{"kind": …}`, so the server does the narrowing. A row opens
//! its artefact: the two document classes render through [`DocumentArtifact`], the run classes
//! through the run's driving job and [`Artifact`], and an annotation row also lists the run's
//! annotations. A server 403 (the `runs:read` scope is missing) is a named permission state, and
//! an empty queue is a named empty state — never a fixture row.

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
        let client = ctx.client();
        async move {
            let Some(run) = run else {
                return Ok(Vec::<AnnotationRow>::new());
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
        selected.set(Some(row));
    };
    let close = move |_event: web_sys::MouseEvent| {
        selected.set(None);
        document.set(None);
        run_target.set(None);
        annotation_run.set(None);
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
                view! {
                    <section class="panel" data-testid="review-detail">
                        <div class="panel-head">
                            <div>
                                <h2>{row.title.clone()}</h2>
                                <p class="muted mono">{meta}</p>
                            </div>
                            <button class="btn small" on:click=close>"Close"</button>
                        </div>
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
                                            "{} · {} · {} · v{} · published {} · updated {}",
                                            doc.kind,
                                            doc.status,
                                            dash(doc.content_type.as_ref()),
                                            doc.version,
                                            dash(doc.published_at.as_ref()),
                                            doc.updated_at,
                                        );
                                        view! {
                                            <p class="muted mono" data-testid="review-document-meta">{meta}</p>
                                            {doc.body.clone().map(|body| view! {
                                                <pre class="code" data-testid="review-document-body">{body}</pre>
                                            })}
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
                                                            <th>"Author"</th><th>"Created"</th>
                                                        </tr>
                                                    </thead>
                                                    <tbody>
                                                        {rows.into_iter().map(|annotation| {
                                                            let timecode = timecode_label(annotation.timecode_ms);
                                                            view! {
                                                                <tr data-testid="review-annotation" data-id=annotation.id.clone()>
                                                                    <td>{annotation.body.clone()}</td>
                                                                    <td class="mono">{timecode}</td>
                                                                    <td>{annotation.state.clone()}</td>
                                                                    <td class="mono">{annotation.author_id.clone()}</td>
                                                                    <td>{annotation.created_at.clone()}</td>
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
                    </section>
                }
            })}
        </section>
    }
}
