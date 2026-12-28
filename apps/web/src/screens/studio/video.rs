//! Video — the launcher and monitor for the media executor kinds (conveyor#<N> P7).
//!
//! A launcher and a monitor, never a timeline or an editor: it sends one of the four media kinds,
//! follows the returned job to a terminal state, then plays or links what the executed attempt
//! produced. A `media.probe_video` job answers in its result rather than an artefact.

use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos_router::hooks::use_query_map;
use serde::Deserialize;
use serde_json::{Value, json};

use crate::api::{ApiError, InvokeOptions};
use crate::components::Planned;
use crate::state::AppCtx;

use super::artifact::{Artifact, JobStatus, RunArtifact, job_status, run_artifacts, sleep_ms};

/// Polls of the durable queue before the pane stops following (each 2 s).
const MAX_POLLS: usize = 30;
const POLL_MS: i32 = 2000;

// A minimal valid example per kind. `CompileShotIn` has no `document` field: a stored document is
// linked through `documents` (keyed by the bare file name) and the param names the work-directory
// path `inputs/<file>` where the runner materialises it. `produce_video` takes exactly one mode,
// so the title card is the shortest; `thumbnail`/`probe_video` name the same `inputs/<file>` path.
const COMPILE_EXAMPLE: &str = r#"{"documents":{"clip.mp4":"00000000-0000-0000-0000-000000000000"},"shots":[{"id":"s1","seconds":1.0,"video_url":"inputs/clip.mp4"}]}"#;
const PRODUCE_EXAMPLE: &str =
    r#"{"title":"A title card","subtitle":"a line under it","duration":2.0}"#;
const THUMBNAIL_EXAMPLE: &str = r#"{"documents":{"clip.mp4":"00000000-0000-0000-0000-000000000000"},"video_url":"inputs/clip.mp4"}"#;
const PROBE_EXAMPLE: &str = r#"{"documents":{"clip.mp4":"00000000-0000-0000-0000-000000000000"},"input":"inputs/clip.mp4"}"#;

/// The four media kinds this pane launches, each with its default inputs.
const PANES: [(&str, &str); 4] = [
    ("media.compile_video", COMPILE_EXAMPLE),
    ("media.produce_video", PRODUCE_EXAMPLE),
    ("media.thumbnail", THUMBNAIL_EXAMPLE),
    ("media.probe_video", PROBE_EXAMPLE),
];

/// A probe's answer is JSON when it names no content type or names a JSON one.
fn result_is_json(value: &Value) -> bool {
    match value.get("content_type").and_then(Value::as_str) {
        None => true,
        Some(content_type) => content_type.contains("json"),
    }
}

#[component]
pub fn VideoPane() -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let granted: Vec<(&'static str, &'static str)> = PANES
        .iter()
        .copied()
        .filter(|pane| ctx.has_action(pane.0))
        .collect();

    if granted.is_empty() {
        return view! {
            <Planned
                title="Video is planned".to_owned()
                detail="media.compile_video, media.produce_video, media.thumbnail and media.probe_video are not in this role's manifest; the pane appears when one is granted.".to_owned()
            />
        }
        .into_any();
    }

    let first = granted[0];
    let kind = RwSignal::new(first.0.to_owned());
    let inputs = RwSignal::new(first.1.to_owned());
    let notice = RwSignal::new(Option::<String>::None);
    let job = RwSignal::new(Option::<JobStatus>::None);
    let artifacts = RwSignal::new(Vec::<RunArtifact>::new());
    let result = RwSignal::new(Option::<Value>::None);
    let busy = RwSignal::new(false);
    // The follow loop's generation: unmounting bumps it so a poller never outlives the pane.
    let generation = StoredValue::new(0_u64);
    on_cleanup(move || {
        generation.set_value(generation.get_value().wrapping_add(1));
    });

    let on_kind = move |event: web_sys::Event| {
        let value = event_target_value(&event);
        if let Some((_, example)) = PANES.iter().copied().find(|pane| pane.0 == value.as_str()) {
            kind.set(value);
            inputs.set(example.to_owned());
            notice.set(None);
        }
    };

    let submit = move |_event: web_sys::MouseEvent| {
        let action = kind.get();
        let parsed = match serde_json::from_str::<Value>(&inputs.get()) {
            Ok(value) if value.is_object() => value,
            Ok(_) => {
                notice.set(Some("The inputs must be a JSON object".to_owned()));
                return;
            }
            Err(error) => {
                notice.set(Some(format!("The inputs are not JSON: {error}")));
                return;
            }
        };
        notice.set(None);
        job.set(None);
        artifacts.set(Vec::new());
        result.set(None);
        busy.set(true);
        let generation_now = generation.get_value().wrapping_add(1);
        generation.set_value(generation_now);
        let ctx = ctx;
        spawn_local(async move {
            let output = match ctx.invoke(&action, parsed, InvokeOptions::default()).await {
                Ok(invocation) => invocation.output,
                Err(error) => {
                    if generation.get_value() != generation_now {
                        return;
                    }
                    // A server 4xx is shown verbatim; there is no optimistic success.
                    notice.set(Some(error.to_string()));
                    busy.set(false);
                    return;
                }
            };
            if generation.get_value() != generation_now {
                return;
            }
            let Some(job_id) = output
                .get("job_id")
                .and_then(Value::as_str)
                .map(str::to_owned)
            else {
                notice.set(Some(format!(
                    "{action} returned no job_id: {}",
                    serde_json::to_string(&output).unwrap_or_default()
                )));
                busy.set(false);
                return;
            };
            notice.set(Some(format!("{action} enqueued job {job_id}.")));

            let mut done: Option<JobStatus> = None;
            for attempt in 0..MAX_POLLS {
                if generation.get_value() != generation_now {
                    return;
                }
                let polled = job_status(&ctx, &job_id).await;
                if generation.get_value() != generation_now {
                    return;
                }
                match polled {
                    Ok(Some(status)) => {
                        let finished = status.finished();
                        job.set(Some(status.clone()));
                        if finished {
                            done = Some(status);
                            break;
                        }
                    }
                    Ok(None) => {}
                    Err(error) => {
                        notice.set(Some(error.to_string()));
                        busy.set(false);
                        return;
                    }
                }
                if attempt + 1 < MAX_POLLS {
                    sleep_ms(POLL_MS).await;
                }
            }
            if generation.get_value() != generation_now {
                return;
            }

            let Some(status) = done else {
                notice.set(Some(format!(
                    "Job {job_id} is still running; reopen the pane to follow it."
                )));
                busy.set(false);
                return;
            };
            if !status.succeeded() {
                let error = status.last_error.clone().unwrap_or_default();
                let sep = if error.is_empty() { "" } else { ": " };
                notice.set(Some(format!(
                    "Job {} {}{sep}{error}",
                    status.id, status.status
                )));
                busy.set(false);
                return;
            }

            // A probe answers in its result; a write kind leaves run artefacts behind.
            result.set(status.result.clone());
            let listed = run_artifacts(&ctx, &job_id).await;
            if generation.get_value() != generation_now {
                return;
            }
            match listed {
                Ok(list) => {
                    let count = list.len();
                    artifacts.set(list);
                    notice.set(Some(if count == 0 {
                        format!("Job {job_id} succeeded with no run artefact.")
                    } else {
                        format!("Job {job_id} succeeded; {count} artefact(s).")
                    }));
                }
                Err(error) => notice.set(Some(format!(
                    "Job {job_id} succeeded but its artefacts could not be read: {error}"
                ))),
            }
            busy.set(false);
        });
    };

    view! {
        <section class="screen" aria-labelledby="studio-video-title">
            <header class="screen-head">
                <div>
                    <h1 id="studio-video-title">"Video"</h1>
                    <p class="muted">
                        "Launches and follows the media executor kinds. This is a monitor: it sends a job, watches it finish and plays or links what it produced — it is not a timeline or an editor."
                    </p>
                </div>
            </header>

            <section class="panel">
                <label class="field">
                    <span>"Kind"</span>
                    <select data-testid="studio-video-kind" prop:value=move || kind.get() on:change=on_kind>
                        {granted.into_iter().map(|(action, _)| view! {
                            <option value=action>{action}</option>
                        }).collect_view()}
                    </select>
                </label>
                <label class="field">
                    <span>"inputs (JSON)"</span>
                    <textarea
                        class="inp"
                        data-testid="studio-video-json"
                        rows="8"
                        prop:value=move || inputs.get()
                        on:input=move |event| inputs.set(event_target_value(&event))
                    ></textarea>
                </label>
                <button
                    class="btn primary"
                    data-testid="studio-video-submit"
                    disabled=move || busy.get()
                    on:click=submit
                >
                    "Run the job"
                </button>
                <p class="muted">
                    "The JSON is sent unchanged; a parse error is shown and nothing is called. Only the four media kinds above are launched here."
                </p>
            </section>

            {move || notice.get().map(|message| view! {
                <p class="notice" role="alert" data-testid="studio-video-notice">{message}</p>
            })}

            {move || job.get().map(|status| {
                let error = status.last_error.clone();
                view! {
                    <section class="panel" data-testid="studio-video-job">
                        <div class="ph">
                            <span>"Job"</span>
                            <span class="muted">{status.status.clone()}</span>
                        </div>
                        <dl class="kv">
                            <dt>"Job id"</dt><dd class="mono">{status.id.clone()}</dd>
                            <dt>"Status"</dt><dd>{status.status.clone()}</dd>
                        </dl>
                        {error.map(|message| view! {
                            <p class="notice" role="alert">{message}</p>
                        })}
                    </section>
                }
            })}

            <section class="panel" data-testid="studio-video-artifacts">
                <div class="ph">
                    <span>"Artefacts"</span>
                    <span class="muted">"what the executed attempt produced"</span>
                </div>
                {move || {
                    let list = artifacts.get();
                    if list.is_empty() {
                        view! { <p class="muted">"No artefact yet."</p> }.into_any()
                    } else {
                        let job_id = job.get().map(|status| status.id).unwrap_or_default();
                        view! {
                            <div class="grid-2">
                                {list.into_iter().map(|artifact| {
                                    let job_id = job_id.clone();
                                    view! { <Artifact job_id=job_id artifact=artifact/> }
                                }).collect_view()}
                            </div>
                        }
                        .into_any()
                    }
                }}
                {move || result.get().filter(|value| result_is_json(value)).map(|value| view! {
                    <pre class="log" data-testid="studio-video-result">
                        {serde_json::to_string_pretty(&value).unwrap_or_default()}
                    </pre>
                })}

                <AnnotationPanel/>
            </section>

        </section>
    }
    .into_any()
}

/// One annotation as `annotations.list` returns it.
#[derive(Clone, Debug, Default, Deserialize)]
struct AnnotationRow {
    #[serde(default)]
    id: String,
    #[serde(default)]
    author_id: String,
    #[serde(default)]
    body: String,
    #[serde(default)]
    timecode_ms: Option<i64>,
    #[serde(default)]
    state: String,
}

/// The `annotations.list` output.
#[derive(Clone, Debug, Default, Deserialize)]
struct AnnotationList {
    #[serde(default)]
    items: Vec<AnnotationRow>,
}

/// The video result's annotations panel (#1822 U4).
///
/// It drives the real `annotations.*` actions on the run stage named by `?step=` (or typed into
/// the stage field). A role without the actions sees the named Planned state, never a fake row;
/// an empty list is the named empty state.
#[component]
fn AnnotationPanel() -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let query = use_query_map();
    let initial = query.get().get("step").unwrap_or_default();
    let stage = RwSignal::new(initial);
    let stage_input = RwSignal::new(stage.get_untracked());
    let body = RwSignal::new(String::new());
    let timecode = RwSignal::new(String::new());
    let reason = RwSignal::new(String::new());
    let notice = RwSignal::new(Option::<String>::None);
    let busy = RwSignal::new(false);

    let supported = ctx.has_action("annotations.list")
        && ctx.has_action("annotations.create")
        && ctx.has_action("annotations.dismiss");
    if !supported {
        return view! {
            <section class="panel" data-testid="studio-annotations">
                <Planned
                    title="Annotations are planned".to_owned()
                    detail="annotations.create, annotations.list and annotations.dismiss are \
                            not in this role's manifest; the panel appears when they are granted."
                        .to_owned()
                />
            </section>
        }
        .into_any();
    }

    let list = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        let client = ctx.client();
        let step = stage.get();
        async move {
            if step.trim().is_empty() {
                return Ok::<AnnotationList, ApiError>(AnnotationList::default());
            }
            let invocation = client
                .invoke(
                    "annotations.list",
                    json!({ "run_step_id": step }),
                    InvokeOptions::default(),
                )
                .await?;
            serde_json::from_value(invocation.output)
                .map_err(|error| ApiError::schema("annotations", error.to_string()))
        }
    });

    let submit = move |_| {
        let step = stage.get_untracked();
        if step.trim().is_empty() {
            notice.set(Some("Load a run stage first.".to_owned()));
            return;
        }
        let text = body.get_untracked();
        if text.trim().is_empty() {
            notice.set(Some("Write the annotation first.".to_owned()));
            return;
        }
        let mut input = json!({ "run_step_id": step, "body": text });
        let raw = timecode.get_untracked();
        if !raw.trim().is_empty() {
            let seconds: f64 = match raw.trim().parse() {
                Ok(seconds) => seconds,
                Err(_) => {
                    notice.set(Some("The timecode is seconds, for example 42.5".to_owned()));
                    return;
                }
            };
            input["timecode_ms"] = json!((seconds * 1000.0).round() as i64);
        }
        busy.set(true);
        notice.set(None);
        spawn_local(async move {
            match ctx
                .invoke("annotations.create", input, InvokeOptions::default())
                .await
            {
                Ok(_) => {
                    body.set(String::new());
                    timecode.set(String::new());
                    list.refetch();
                }
                Err(error) => notice.set(Some(error.to_string())),
            }
            busy.set(false);
        });
    };

    view! {
        <section class="panel" data-testid="studio-annotations">
            <div class="ph">
                <span>"Annotations"</span>
                <span class="muted">"timecoded notes on the run stage"</span>
            </div>
            <div class="row">
                <label class="field">
                    <span>"Run stage"</span>
                    <input
                        class="input"
                        data-testid="studio-annotations-stage"
                        prop:value=move || stage_input.get()
                        on:input=move |ev| stage_input.set(event_target_value(&ev))
                    />
                </label>
                <button
                    class="btn small"
                    data-testid="studio-annotations-load"
                    on:click=move |_| {
                        stage.set(stage_input.get_untracked());
                        list.refetch();
                    }
                >
                    "Load"
                </button>
            </div>
            <label class="field">
                <span>"Annotation"</span>
                <input
                    class="input"
                    data-testid="studio-annotations-body"
                    prop:value=move || body.get()
                    on:input=move |ev| body.set(event_target_value(&ev))
                />
            </label>
            <label class="field">
                <span>"Timecode (seconds)"</span>
                <input
                    class="input"
                    data-testid="studio-annotations-timecode"
                    prop:value=move || timecode.get()
                    on:input=move |ev| timecode.set(event_target_value(&ev))
                />
            </label>
            <label class="field">
                <span>"Dismissal reason"</span>
                <input
                    class="input"
                    data-testid="studio-annotations-reason"
                    prop:value=move || reason.get()
                    on:input=move |ev| reason.set(event_target_value(&ev))
                />
            </label>
            <button
                class="btn"
                data-testid="studio-annotations-add"
                disabled=move || busy.get()
                on:click=submit
            >
                "Add annotation"
            </button>
            {move || notice.get().map(|message| view! {
                <p class="notice" role="alert" data-testid="studio-annotations-notice">
                    {message}
                </p>
            })}
            {move || match list.get() {
                None => view! { <p class="muted">"Reading the annotations…"</p> }.into_any(),
                Some(Err(error)) => view! {
                    <p class="notice" role="alert">"annotations.list refused: "{error.to_string()}</p>
                }
                .into_any(),
                Some(Ok(annotations)) => {
                    // The panel is the open review queue: an applied or dismissed annotation
                    // leaves it, which is what makes the named empty state reachable.
                    let open: Vec<AnnotationRow> = annotations
                        .items
                        .into_iter()
                        .filter(|annotation| annotation.state == "open")
                        .collect();
                    if open.is_empty() {
                        view! {
                            <p class="muted" data-testid="studio-annotations-empty">
                                "No annotations on this stage."
                            </p>
                        }
                        .into_any()
                    } else {
                        view! {
                            <ul class="list" data-testid="studio-annotations-list">
                                {open
                                    .into_iter()
                                    .map(|annotation| {
                                        let id = annotation.id.clone();
                                        let when = annotation
                                            .timecode_ms
                                            .map(|ms| format!("{:.1}s", ms as f64 / 1000.0))
                                            .unwrap_or_else(|| "no timecode".to_owned());
                                        let dismiss = move |_| {
                                            let id = id.clone();
                                            let why = reason.get_untracked();
                                            if why.trim().is_empty() {
                                                notice
                                                    .set(
                                                        Some(
                                                            "A dismissal needs a reason.".to_owned(),
                                                        ),
                                                    );
                                                return;
                                            }
                                            busy.set(true);
                                            notice.set(None);
                                            spawn_local(async move {
                                                match ctx
                                                    .invoke(
                                                        "annotations.dismiss",
                                                        json!({ "id": id, "reason": why }),
                                                        InvokeOptions::default(),
                                                    )
                                                    .await
                                                {
                                                    Ok(_) => list.refetch(),
                                                    Err(error) => {
                                                        notice.set(Some(error.to_string()))
                                                    }
                                                }
                                                busy.set(false);
                                            });
                                        };
                                        view! {
                                            <li data-testid="studio-annotation">
                                                <span class="mono">{when}</span>
                                                " "
                                                {annotation.body.clone()}
                                                " "
                                                <span class="muted" data-testid="studio-annotation-author">{annotation.author_id.clone()}</span>
                                                " "
                                                <span class="muted">{annotation.state.clone()}</span>
                                                <button class="btn small" on:click=dismiss>
                                                    "Dismiss"
                                                </button>
                                            </li>
                                        }
                                    })
                                    .collect_view()}
                            </ul>
                        }
                        .into_any()
                    }
                }
            }}
        </section>
    }
    .into_any()
}
