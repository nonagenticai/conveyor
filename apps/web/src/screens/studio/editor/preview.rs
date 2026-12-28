//! Preview — the composed-preview panel (§7.1, §7.6).
//!
//! `studio.preview_render` composes the frame at the playhead through `media.render_segment` at
//! preview quality; `studio.render_status` follows the job and the panel shows the composed
//! window's artefact. A frame is never faked: the terminal states are the action's own
//! (`queued`, `rendering`, `shown`, `refused`), and a missing proxy is stated, not hidden.
//!
//! Scrubbing is debounced (100 ms) and the last request wins; a newer playhead move supersedes an
//! in-flight follow, so a stale answer never replaces a fresher frame. The action keeps the
//! timeline version check before a job exists; a stale panel therefore gets a `409` and shows it.

use leptos::prelude::*;
use leptos::task::spawn_local;
use serde_json::{Value, json};

use crate::api::InvokeOptions;

use super::super::artifact::{Artifact, RunArtifact, sleep_ms};
use super::ctx::EditorCtx;
use super::model::{duration_ticks, frame_ticks, project_summary, short_time, timecode};

/// §7.6's debounce, mirrored from `apps/media/src/timeline/preview.rs`.
const PREVIEW_DEBOUNCE_MS: i32 = 100;
/// How often the panel asks the job ledger for its state.
const PREVIEW_POLL_MS: i32 = 400;
/// Follow a job for about a minute, then stop and say so.
const PREVIEW_MAX_POLLS: usize = 150;

/// What the panel is showing. The strings are the panel's observable states.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum PreviewState {
    #[default]
    Idle,
    Queued,
    Rendering,
    Shown,
    Refused,
    Held,
}

impl PreviewState {
    fn as_str(self) -> &'static str {
        match self {
            Self::Idle => "idle",
            Self::Queued => "queued",
            Self::Rendering => "rendering",
            Self::Shown => "shown",
            Self::Refused => "refused",
            Self::Held => "held",
        }
    }
}

#[component]
pub fn Preview() -> impl IntoView {
    let ctx = expect_context::<EditorCtx>();
    let available = ctx.app.has_action("studio.preview_render");
    let state = RwSignal::new(PreviewState::Idle);
    let notice = RwSignal::new(Option::<String>::None);
    let job = RwSignal::new(Option::<String>::None);
    let progress = RwSignal::new((0_u64, 0_u64));
    let artifact = RwSignal::new(Option::<RunArtifact>::None);
    let fell_back = RwSignal::new(false);
    // The last request key, so an effect re-run that did not move the playhead does nothing.
    let last_key = StoredValue::new(String::new());
    // Last-request-wins: a follow stops as soon as this no longer equals its generation.
    let generation = StoredValue::new(0_u64);
    // Leaving the route stops the debounce/follow loop: no poller outlives the panel.
    on_cleanup(move || {
        generation.set_value(generation.get_value().wrapping_add(1));
    });

    let timecode_now = move || {
        ctx.timeline
            .get()
            .map(|state| timecode(&state.body, ctx.playhead.get()))
            .unwrap_or_else(|| "00:00:00:00".to_owned())
    };

    // Ask for the frame at the playhead. The debounce timer is inside the task; the generation
    // is re-checked after it and after every await, so a superseded request never paints.
    let request = move || {
        if !available {
            return;
        }
        let Some(timeline) = ctx.timeline.get_untracked() else {
            return;
        };
        let at_ticks = ctx.playhead.get_untracked();
        let key = format!("{}:{}:{at_ticks}", timeline.document_id, timeline.version);
        if last_key.get_value() == key {
            return;
        }
        last_key.set_value(key);
        let generation_now = generation.get_value().wrapping_add(1);
        generation.set_value(generation_now);
        state.set(PreviewState::Queued);
        notice.set(None);
        job.set(None);
        artifact.set(None);
        progress.set((0, 0));
        fell_back.set(false);

        let window_ticks = frame_ticks(&timeline.body);
        let document_id = timeline.document_id.clone();
        let version = timeline.version;
        spawn_local(async move {
            sleep_ms(PREVIEW_DEBOUNCE_MS).await;
            if generation.get_value() != generation_now {
                return;
            }
            let answer = ctx
                .app
                .invoke(
                    "studio.preview_render",
                    json!({
                        "document_id": document_id,
                        "expected_version": version,
                        "at_ticks": at_ticks,
                        "window_ticks": window_ticks,
                    }),
                    InvokeOptions::default(),
                )
                .await;
            if generation.get_value() != generation_now {
                return;
            }
            let output = match answer {
                Ok(invocation) => invocation.output,
                Err(error) => {
                    // The action refused before a job existed: a stale version, an empty
                    // picture, or a role without studio:write. Shown verbatim.
                    state.set(PreviewState::Refused);
                    notice.set(Some(error.to_string()));
                    return;
                }
            };
            let Some(job_id) = output
                .get("job_id")
                .and_then(Value::as_str)
                .map(str::to_owned)
            else {
                state.set(PreviewState::Refused);
                notice.set(Some(format!(
                    "studio.preview_render returned no job_id: {}",
                    serde_json::to_string(&output).unwrap_or_default()
                )));
                return;
            };
            job.set(Some(job_id.clone()));
            fell_back.set(
                output
                    .get("fell_back")
                    .and_then(Value::as_bool)
                    .unwrap_or(false),
            );
            state.set(PreviewState::Rendering);

            let mut shown = false;
            for attempt in 0..PREVIEW_MAX_POLLS {
                if generation.get_value() != generation_now {
                    return;
                }
                let status = ctx
                    .app
                    .invoke(
                        "studio.render_status",
                        json!({ "job_id": &job_id }),
                        InvokeOptions::default(),
                    )
                    .await;
                if generation.get_value() != generation_now {
                    return;
                }
                match status {
                    Ok(invocation) => {
                        let output = invocation.output;
                        let phase = output
                            .get("state")
                            .and_then(Value::as_str)
                            .unwrap_or("queued");
                        let done = output
                            .get("segments_done")
                            .and_then(Value::as_u64)
                            .unwrap_or(0);
                        let total = output
                            .get("segments_total")
                            .and_then(Value::as_u64)
                            .unwrap_or(1);
                        progress.set((done, total));
                        match phase {
                            "queued" => state.set(PreviewState::Queued),
                            "rendering" => state.set(PreviewState::Rendering),
                            "succeeded" => {
                                // The composed window is the job's declared artefact; the panel
                                // renders its bytes through the action client (bearer-safe).
                                match super::super::artifact::run_artifacts(&ctx.app, &job_id).await
                                {
                                    Ok(list) => {
                                        if let Some(frame) =
                                            list.into_iter().find(RunArtifact::is_video)
                                        {
                                            artifact.set(Some(frame));
                                            state.set(PreviewState::Shown);
                                            let composed_at = ctx
                                                .timeline
                                                .get_untracked()
                                                .map(|timeline| timecode(&timeline.body, at_ticks))
                                                .unwrap_or_default();
                                            notice.set(Some(format!(
                                                "Frame composed at {composed_at} (job {job_id})."
                                            )));
                                            shown = true;
                                        } else {
                                            state.set(PreviewState::Refused);
                                            notice.set(Some(format!(
                                                "Job {job_id} succeeded without a video artefact."
                                            )));
                                        }
                                    }
                                    Err(error) => {
                                        state.set(PreviewState::Refused);
                                        notice.set(Some(format!(
                                            "Job {job_id} succeeded but its frame could not be read: {error}"
                                        )));
                                    }
                                }
                                break;
                            }
                            _ => {
                                let error = output
                                    .get("error")
                                    .and_then(Value::as_str)
                                    .unwrap_or("the executor failed");
                                state.set(PreviewState::Refused);
                                notice.set(Some(format!("Preview job {job_id} failed: {error}")));
                                break;
                            }
                        }
                    }
                    Err(error) => {
                        state.set(PreviewState::Refused);
                        notice.set(Some(format!(
                            "studio.render_status refused job {job_id}: {error}"
                        )));
                        break;
                    }
                }
                if attempt + 1 < PREVIEW_MAX_POLLS {
                    sleep_ms(PREVIEW_POLL_MS).await;
                }
            }
            if !shown && state.get_untracked() != PreviewState::Refused {
                state.set(PreviewState::Held);
                notice.set(Some(format!(
                    "Job {job_id} is still running; the frame is held and will follow the playhead."
                )));
            }
        });
    };

    // The playhead, the timeline and the playing flag are the preview's inputs. A move during
    // playback would issue a request per frame, so playback holds the current frame; pausing
    // requests the frame at the paused playhead (§7.6's debounce is for scrubbing).
    Effect::new(move |_| {
        let _ = ctx.playhead.get();
        let _ = ctx.timeline.get();
        let _ = ctx.playing.get();
        if !available {
            return;
        }
        if ctx.playing.get_untracked() {
            state.set(PreviewState::Held);
            return;
        }
        request();
    });

    let state_text = move || match state.get() {
        PreviewState::Idle => "No frame requested yet.".to_owned(),
        PreviewState::Queued => {
            "Queued: the composed frame is waiting for the executor.".to_owned()
        }
        PreviewState::Rendering => {
            let (done, total) = progress.get();
            format!("Rendering {done}/{total} segment(s)…")
        }
        PreviewState::Shown => format!("Frame at {}", timecode_now()),
        PreviewState::Refused => "The preview was refused.".to_owned(),
        PreviewState::Held => "Playback holds the frame; pause to request the playhead.".to_owned(),
    };

    view! {
        <section class="panel" data-testid="editor-preview" aria-labelledby="editor-preview-title">
            <h2 id="editor-preview-title">"Preview"</h2>
            <div class="editor-preview-frame" role="img" aria-label=move || state_text()>
                {move || artifact.get().map(|frame| {
                    let job_id = job.get().unwrap_or_default();
                    view! { <Artifact job_id=job_id artifact=frame/> }
                })}
                <span
                    data-testid="editor-preview-state"
                    data-state=move || state.get().as_str()
                >
                    {state_text}
                </span>
            </div>
            <div class="editor-preview-transport">
                <button
                    class="btn small"
                    data-testid="editor-preview-play"
                    aria-label=move || if ctx.playing.get() { "Pause the playhead" } else { "Play the playhead" }
                    aria-pressed=move || ctx.playing.get().to_string()
                    on:click=move |_| ctx.toggle_play()
                >
                    {move || if ctx.playing.get() { "Pause" } else { "Play" }}
                </button>
                <button
                    class="btn small"
                    data-testid="editor-preview-refresh"
                    on:click=move |_| {
                        last_key.set_value(String::new());
                        request();
                    }
                >
                    "Render frame"
                </button>
                <button class="btn small" data-testid="editor-preview-in" on:click=move |_| ctx.mark_in()>
                    "Mark in"
                </button>
                <button class="btn small" data-testid="editor-preview-out" on:click=move |_| ctx.mark_out()>
                    "Mark out"
                </button>
                <span class="mono" data-testid="editor-preview-timecode">{timecode_now}</span>
                <span class="muted" data-testid="editor-preview-points">
                    {move || {
                        let in_point = ctx.in_point.get().map(short_time).unwrap_or_else(|| "—".to_owned());
                        let out_point = ctx.out_point.get().map(short_time).unwrap_or_else(|| "—".to_owned());
                        format!("in {in_point} · out {out_point}")
                    }}
                </span>
                <span class="muted" data-testid="editor-preview-duration">
                    {move || ctx.timeline.get().map(|state| {
                        format!("duration {}", short_time(duration_ticks(&state.body)))
                    }).unwrap_or_default()}
                </span>
            </div>
            <p class="muted mono" data-testid="editor-preview-job">
                {move || job.get().map(|id| format!("preview job: {id}")).unwrap_or_default()}
            </p>
            {move || fell_back.get().then(|| view! {
                <p class="planned-inline" data-testid="editor-preview-fallback" role="note">
                    "No proxy for at least one source; the preview used the original. The final render is authoritative."
                </p>
            })}
            {move || notice.get().map(|message| view! {
                <p class="notice" role="alert" data-testid="editor-preview-notice">{message}</p>
            })}
            <p class="muted mono" data-testid="editor-preview-project">
                {move || ctx.project.get().map(|project| project_summary(&project.card.settings)).unwrap_or_default()}
            </p>
            {move || ctx.project.get().and_then(|project| project.last_render).map(|pointer| view! {
                <p class="muted mono" data-testid="editor-last-render">
                    {format!("last render pointer: {pointer}")}
                </p>
            })}
            {move || (!available).then(|| view! {
                <div class="planned-inline" data-testid="editor-preview-planned" role="note">
                    <strong>"Composed preview is planned (W6)."</strong>
                    " "
                    "studio.preview_render composes the frame at the playhead from proxies and studio.render_status follows a render; neither is in this role's manifest. The playhead, in/out marks and timebase above are the real timeline."
                </div>
            })}
        </section>
    }
}
