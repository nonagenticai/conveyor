//! Recording — an unauthenticated browser recording of a public URL (`media.record_browser`) or
//! a pasted Gherkin run (`media.run_gherkin`), followed in the queue and played here.

use leptos::prelude::*;
use serde_json::{Value, json};
use wasm_bindgen::JsCast;

use crate::api::InvokeOptions;
use crate::components::Planned;
use crate::state::AppCtx;

use super::artifact::{Artifact, JobStatus, RunArtifact, job_status, run_artifacts, sleep_ms};

const CLIP_MS: u64 = 5000;
const VIEWPORT_W: u32 = 1280;
const VIEWPORT_H: u32 = 720;

fn input_value(event: &web_sys::Event) -> String {
    let target = event
        .target()
        .and_then(|t| t.dyn_into::<web_sys::HtmlInputElement>().ok());
    target.map(|input| input.value()).unwrap_or_default()
}

fn area_value(event: &web_sys::Event) -> String {
    let target = event
        .target()
        .and_then(|t| t.dyn_into::<web_sys::HtmlTextAreaElement>().ok());
    target.map(|area| area.value()).unwrap_or_default()
}

#[allow(clippy::too_many_arguments)]
fn follow_job(
    ctx: AppCtx,
    job_id: String,
    job: RwSignal<Option<JobStatus>>,
    artifacts: RwSignal<Option<Vec<RunArtifact>>>,
    notice: RwSignal<Option<String>>,
    busy: RwSignal<bool>,
    generation: StoredValue<u64>,
    generation_now: u64,
) {
    leptos::task::spawn_local(async move {
        for _ in 0..30 {
            if generation.get_value() != generation_now {
                return;
            }
            let polled = job_status(&ctx, &job_id).await;
            if generation.get_value() != generation_now {
                return;
            }
            match polled {
                Ok(Some(status)) => {
                    let (finished, succeeded) = (status.finished(), status.succeeded());
                    job.set(Some(status));
                    if finished {
                        if succeeded {
                            let listed = run_artifacts(&ctx, &job_id).await;
                            if generation.get_value() != generation_now {
                                return;
                            }
                            match listed {
                                Ok(list) => artifacts.set(Some(list)),
                                Err(error) => notice.set(Some(format!(
                                    "The job succeeded but its artefacts did not list: {error}"
                                ))),
                            }
                        } else {
                            artifacts.set(Some(Vec::new()));
                        }
                        busy.set(false);
                        return;
                    }
                }
                Ok(None) => {}
                Err(error) => {
                    notice.set(Some(format!("Reading the job status was refused: {error}")));
                    busy.set(false);
                    return;
                }
            }
            sleep_ms(2000).await;
        }
        if generation.get_value() != generation_now {
            return;
        }
        notice.set(Some(
            "The job was still queued or running after ~60 s; the status above is the last read."
                .to_owned(),
        ));
        busy.set(false);
    });
}

#[allow(clippy::too_many_arguments)]
fn send(
    ctx: AppCtx,
    action: &'static str,
    payload: Value,
    job_id: RwSignal<Option<String>>,
    job: RwSignal<Option<JobStatus>>,
    artifacts: RwSignal<Option<Vec<RunArtifact>>>,
    notice: RwSignal<Option<String>>,
    busy: RwSignal<bool>,
    generation: StoredValue<u64>,
) {
    let generation_now = generation.get_value().wrapping_add(1);
    generation.set_value(generation_now);
    leptos::task::spawn_local(async move {
        let outcome = ctx.invoke(action, payload, InvokeOptions::default()).await;
        if generation.get_value() != generation_now {
            return;
        }
        match outcome {
            Ok(invocation) => match invocation.output.get("job_id").and_then(Value::as_str) {
                Some(id) => {
                    let id = id.to_owned();
                    job.set(None);
                    artifacts.set(None);
                    job_id.set(Some(id.clone()));
                    notice.set(Some(format!("{action} queued job {id}.")));
                    follow_job(
                        ctx,
                        id,
                        job,
                        artifacts,
                        notice,
                        busy,
                        generation,
                        generation_now,
                    );
                }
                None => {
                    notice.set(Some(format!(
                        "{action} returned no job_id; nothing was queued."
                    )));
                    busy.set(false);
                }
            },
            Err(error) => {
                notice.set(Some(format!("{action} refused: {error}")));
                busy.set(false);
            }
        }
    });
}

#[component]
pub fn RecordPane() -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let url = RwSignal::new(String::new());
    let name = RwSignal::new(String::new());
    let gherkin = RwSignal::new(String::new());
    let notice = RwSignal::new(Option::<String>::None);
    let job_id = RwSignal::new(Option::<String>::None);
    let job = RwSignal::new(Option::<JobStatus>::None);
    let artifacts = RwSignal::new(Option::<Vec<RunArtifact>>::None);
    let busy = RwSignal::new(false);
    // The follow loop's generation: unmounting bumps it so a poller never outlives the pane.
    let generation = StoredValue::new(0_u64);
    on_cleanup(move || {
        generation.set_value(generation.get_value().wrapping_add(1));
    });

    let submit_record = move |_event: web_sys::MouseEvent| {
        let target = url.get().trim().to_owned();
        if !(target.starts_with("http://") || target.starts_with("https://")) {
            notice.set(Some(
                "A public URL starts with http:// or https://".to_owned(),
            ));
            return;
        }
        let mut payload = json!({
            "url": target,
            "duration_ms": CLIP_MS,
            "width": VIEWPORT_W,
            "height": VIEWPORT_H,
            "allow_network": true,
        });
        let stem = name.get().trim().to_owned();
        if !stem.is_empty() {
            payload["part_id"] = Value::String(stem);
        }
        busy.set(true);
        notice.set(None);
        send(
            ctx,
            "media.record_browser",
            payload,
            job_id,
            job,
            artifacts,
            notice,
            busy,
            generation,
        );
    };

    let submit_gherkin = move |_event: web_sys::MouseEvent| {
        let feature = gherkin.get().trim().to_owned();
        if feature.is_empty() {
            notice.set(Some("Paste the Gherkin feature first".to_owned()));
            return;
        }
        let target = url.get().trim().to_owned();
        if !(target.starts_with("http://") || target.starts_with("https://")) {
            notice.set(Some(
                "The page under test starts with http:// or https://".to_owned(),
            ));
            return;
        }
        let payload = json!({
            "feature": feature,
            "target_url": target,
            "allow_network": true,
        });
        busy.set(true);
        notice.set(None);
        send(
            ctx,
            "media.run_gherkin",
            payload,
            job_id,
            job,
            artifacts,
            notice,
            busy,
            generation,
        );
    };

    view! {
        <section class="screen" aria-labelledby="studio-record-title">
            {move || {
                if !ctx.has_action("media.record_browser") && !ctx.has_action("media.run_gherkin") {
                    return view! {
                        <Planned
                            title="Recording is planned".to_owned()
                            detail="Neither media.record_browser nor media.run_gherkin is in this role's manifest; the pane appears when one lands.".to_owned()
                        />
                    }
                    .into_any();
                }
                view! {
                    <header class="screen-head">
                        <div>
                            <h1 id="studio-record-title">"Recording"</h1>
                            <p class="muted">
                                "an unauthenticated browser recording of a public page, or a pasted Gherkin feature run against it. The job is followed in the queue and its artefacts play here; authenticated recording and composed runs are a later unit."
                            </p>
                        </div>
                    </header>
                    <label class="field"><span>"Page URL (shared by both tools)"</span>
                        <input class="inp" data-testid="studio-record-url" placeholder="https://"
                            aria-label="Public page URL" prop:value=move || url.get()
                            on:input=move |event| url.set(input_value(&event))/></label>
                    <div class="grid-2">
                        {ctx.has_action("media.record_browser").then(|| view! {
                            <section class="panel">
                                <div class="ph"><span>"Record a public page"</span><span class="muted">"media.record_browser · 5 s at 1280×720"</span></div>
                                <label class="field"><span>"Output name (optional)"</span>
                                    <input class="inp" data-testid="studio-record-name"
                                        aria-label="Output name" prop:value=move || name.get()
                                        on:input=move |event| name.set(input_value(&event))/></label>
                                <button class="btn primary" data-testid="studio-record-submit"
                                    prop:disabled=move || busy.get() on:click=submit_record>
                                    "Start the recording"
                                </button>
                            </section>
                        })}
                        {ctx.has_action("media.run_gherkin").then(|| view! {
                            <section class="panel">
                                <div class="ph"><span>"Run a Gherkin feature"</span><span class="muted">"media.run_gherkin"</span></div>
                                <label class="field"><span>"Gherkin feature"</span>
                                    <textarea class="inp" rows="8" data-testid="studio-gherkin-text"
                                        aria-label="Gherkin feature" prop:value=move || gherkin.get()
                                        on:input=move |event| gherkin.set(area_value(&event))></textarea></label>
                                <button class="btn primary" data-testid="studio-gherkin-submit"
                                    prop:disabled=move || busy.get() on:click=submit_gherkin>
                                    "Run the feature"
                                </button>
                            </section>
                        })}
                    </div>
                    {move || notice.get().map(|message| view! {
                        <p class="notice" role="alert" data-testid="studio-record-notice">{message}</p>
                    })}
                    <div class="panel" data-testid="studio-record-job">
                        {move || match (job_id.get(), job.get()) {
                            (None, _) => view! {
                                <p class="muted">"No job has been launched in this pane."</p>
                            }.into_any(),
                            (Some(id), None) => view! {
                                <p><span class="mono">{id}</span> " · queued; reading its status…"</p>
                            }.into_any(),
                            (Some(id), Some(status)) => view! {
                                <div>
                                    <p><span class="mono">{id}</span> " · " <strong>{status.status.clone()}</strong></p>
                                    {status.last_error.clone().map(|error| view! {
                                        <pre class="log" data-testid="studio-record-job-error">{error}</pre>
                                    })}
                                </div>
                            }.into_any(),
                        }}
                    </div>
                    <div class="panel" data-testid="studio-record-artifacts">
                        {move || match (job_id.get(), artifacts.get()) {
                            (Some(id), Some(list)) if !list.is_empty() => view! {
                                <div class="artifacts">
                                    {list.into_iter().map(|artifact| view! {
                                        <Artifact job_id=id.clone() artifact=artifact/>
                                    }).collect_view()}
                                </div>
                            }.into_any(),
                            (_, Some(_)) => view! {
                                <p class="muted">"The job produced no artefact."</p>
                            }.into_any(),
                            (_, None) => view! {
                                <p class="muted">"Artefacts appear here when the job succeeds."</p>
                            }.into_any(),
                        }}
                    </div>
                }
                .into_any()
            }}
        </section>
    }
}
