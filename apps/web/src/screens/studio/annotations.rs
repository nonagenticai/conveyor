//! Annotations — the `/studio` panel for `annotations.*` on a run stage (#1823 P2.2, U4).
//!
//! The engine binds an annotation to one run stage (`run_step_id`); a timecode is valid only on
//! a video stage that recorded a probe duration. The panel therefore asks for the stage it is
//! annotating, lists that stage's rows from the server, and shows the server's refusal verbatim.
//! Nothing is fabricated: with the actions absent the panel is the typed planned state, and a
//! create that returns no row leaves the list as the server last reported it.

use leptos::prelude::*;
use serde_json::{Value, json};

use crate::api::InvokeOptions;
use crate::components::Planned;
use crate::state::AppCtx;

/// One annotation row as the server returns it (the fields this panel shows).
#[derive(Clone, Debug, PartialEq)]
struct AnnotationRow {
    author_id: String,
    body: String,
    timecode_ms: Option<i64>,
    state: String,
}

fn rows_from(output: &Value) -> Vec<AnnotationRow> {
    output
        .get("items")
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .map(|item| AnnotationRow {
                    author_id: item
                        .get("author_id")
                        .and_then(Value::as_str)
                        .unwrap_or_default()
                        .to_owned(),
                    body: item
                        .get("body")
                        .and_then(Value::as_str)
                        .unwrap_or_default()
                        .to_owned(),
                    timecode_ms: item.get("timecode_ms").and_then(Value::as_i64),
                    state: item
                        .get("state")
                        .and_then(Value::as_str)
                        .unwrap_or("unknown")
                        .to_owned(),
                })
                .collect()
        })
        .unwrap_or_default()
}

/// `mm:ss.mmm` for a millisecond timecode; `—` when the annotation carries none.
fn format_timecode(ms: Option<i64>) -> String {
    let Some(ms) = ms else {
        return "—".to_owned();
    };
    let minutes = ms / 60_000;
    let seconds = (ms % 60_000) / 1_000;
    let millis = ms % 1_000;
    format!("{minutes:02}:{seconds:02}.{millis:03}")
}

#[component]
pub fn AnnotationsPanel() -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let stage = RwSignal::new(String::new());
    let body = RwSignal::new(String::new());
    let timecode = RwSignal::new(String::new());
    let notice = RwSignal::new(Option::<String>::None);
    let rows = RwSignal::new(Vec::<AnnotationRow>::new());
    let busy = RwSignal::new(false);

    if !ctx.has_action("annotations.create") || !ctx.has_action("annotations.list") {
        return view! {
            <div data-testid="studio-video-annotations">
                <Planned
                    title="Annotations are planned".to_owned()
                    detail="annotations.create and annotations.list are not in this role's manifest, so this panel cannot record or list stage annotations. The open→applied/dismissed lifecycle lands with U4 (#1822); nothing is fabricated here.".to_owned()
                />
            </div>
        }
        .into_any();
    }

    let list = {
        let ctx = ctx;
        move || {
            let stage_value = stage.get_untracked().trim().to_owned();
            if stage_value.is_empty() {
                notice.set(Some(
                    "A run stage id is required to list its annotations".to_owned(),
                ));
                return;
            }
            notice.set(None);
            busy.set(true);
            leptos::task::spawn_local(async move {
                let result = ctx
                    .invoke(
                        "annotations.list",
                        json!({ "run_step_id": stage_value }),
                        InvokeOptions::default(),
                    )
                    .await;
                busy.set(false);
                match result {
                    Ok(invocation) => rows.set(rows_from(&invocation.output)),
                    Err(error) => notice.set(Some(error.to_string())),
                }
            });
        }
    };

    let submit = {
        let ctx = ctx;
        move |_event: web_sys::MouseEvent| {
            let stage_value = stage.get_untracked().trim().to_owned();
            if stage_value.is_empty() {
                notice.set(Some(
                    "A run stage id is required to create an annotation".to_owned(),
                ));
                return;
            }
            let text = body.get_untracked().trim().to_owned();
            if text.is_empty() {
                notice.set(Some("The annotation text must not be empty".to_owned()));
                return;
            }
            let mut input = json!({ "run_step_id": stage_value, "body": text });
            let raw_timecode = timecode.get_untracked();
            let raw_timecode = raw_timecode.trim();
            if !raw_timecode.is_empty() {
                match raw_timecode.parse::<f64>() {
                    Ok(seconds) if seconds >= 0.0 => {
                        input["timecode_ms"] = json!((seconds * 1000.0).round() as i64);
                    }
                    _ => {
                        notice.set(Some(
                            "The timecode must be a non-negative number of seconds".to_owned(),
                        ));
                        return;
                    }
                }
            }
            notice.set(None);
            busy.set(true);
            let stage_for_list = input["run_step_id"].clone();
            leptos::task::spawn_local(async move {
                let created = ctx
                    .invoke("annotations.create", input, InvokeOptions::default())
                    .await;
                match created {
                    Err(error) => {
                        busy.set(false);
                        notice.set(Some(error.to_string()));
                    }
                    Ok(_) => {
                        body.set(String::new());
                        let listed = ctx
                            .invoke(
                                "annotations.list",
                                json!({ "run_step_id": stage_for_list }),
                                InvokeOptions::default(),
                            )
                            .await;
                        busy.set(false);
                        match listed {
                            Ok(invocation) => rows.set(rows_from(&invocation.output)),
                            Err(error) => notice.set(Some(error.to_string())),
                        }
                    }
                }
            });
        }
    };

    view! {
        <div class="panel" data-testid="studio-video-annotations">
            <div class="ph">
                <span>"Annotations"</span>
                <span class="muted">"timecoded notes on a run stage"</span>
            </div>
            <label class="field">
                <span>"Run stage id"</span>
                <input
                    type="text"
                    placeholder="the run stage this video stage belongs to"
                    aria-label="Run stage id"
                    data-testid="studio-annotations-run-step"
                    prop:value=move || stage.get()
                    on:input=move |event| stage.set(event_target_value(&event))
                />
            </label>
            <div class="grid-2">
                <label class="field">
                    <span>"Timecode (seconds, optional)"</span>
                    <input
                        type="number"
                        step="0.001"
                        min="0"
                        placeholder="1.5"
                        aria-label="Timecode in seconds"
                        data-testid="studio-annotations-timecode"
                        prop:value=move || timecode.get()
                        on:input=move |event| timecode.set(event_target_value(&event))
                    />
                </label>
                <label class="field">
                    <span>"Annotation"</span>
                    <textarea
                        class="mono"
                        rows="2"
                        aria-label="Annotation text"
                        data-testid="studio-annotations-body"
                        prop:value=move || body.get()
                        on:input=move |event| body.set(event_target_value(&event))
                    ></textarea>
                </label>
            </div>
            <div class="row">
                <button
                    type="button"
                    data-testid="studio-annotations-list"
                    disabled=move || busy.get()
                    on:click=move |_| list()
                >
                    "List"
                </button>
                <button
                    type="button"
                    data-testid="studio-annotations-create"
                    disabled=move || busy.get()
                    on:click=submit
                >
                    "Create"
                </button>
            </div>
            {move || notice.get().map(|text| view! {
                <p class="problem" data-testid="studio-annotations-notice">{text}</p>
            })}
            <ul class="rows" data-testid="studio-annotations-rows">
                {move || rows.get().into_iter().map(|row| view! {
                    <li class="row" data-testid="studio-annotation-row">
                        <span class="muted" data-testid="studio-annotation-author">{row.author_id.clone()}</span>
                        <span class="mono" data-testid="studio-annotation-timecode">{format_timecode(row.timecode_ms)}</span>
                        <span data-testid="studio-annotation-state">{row.state.clone()}</span>
                        <span data-testid="studio-annotation-body">{row.body.clone()}</span>
                    </li>
                }).collect_view()}
            </ul>
        </div>
    }
    .into_any()
}
