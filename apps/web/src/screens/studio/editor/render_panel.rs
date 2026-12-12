//! RenderPanel — the final render (§7.1: "Start final render, progress by segment, output list,
//! manifest, caption export"; §5.2 actions 13–15).
//!
//! `studio.render_start` derives the whole segment plan from the saved timeline and enqueues the
//! `media.render_timeline` job; `studio.render_status` projects the job ledger as `queued`,
//! `rendering`, `succeeded` or `failed` with `segments_done`/`segments_total`; `studio.render_finalize`
//! writes the output document and the `conveyor.delivery/1` manifest once the job has succeeded.
//! The panel follows a started job on a two-second cadence, bounded at ten minutes, and stops on
//! a terminal state. Nothing here is a fixture: the timeline version comes from the loaded
//! `studio.timeline_get`, every state comes from `studio.render_status`, and a refusal is the
//! server's own sentence (a stale `409 version_mismatch` tells the user to reload or save).
//!
//! The output and manifest are documents, so their bytes come from `documents.download` — the
//! same read the documents screen and the Studio panes use — never a guessed file path.
//!
//! Caption export (design §7.1's RenderPanel row) is the SRT/VTT pair beside the output list:
//! `media.export_captions` takes the caption cues and one format, and the job writes the
//! `captions.srt|vtt` sidecar (§6.3). The cues come from the loaded `studio.timeline/1` body,
//! projected to the action's closed inline shape — a sidecar carries text and timing, so the
//! timeline's per-cue styling stays with burn-in. The export job is followed on the same
//! `studio.render_status` read as the render (the Preview drives its segment job the same way),
//! and the sidecar is fetched through the job's artefact route, the bearer-safe read the Studio
//! panes share — never a guessed file path. A timeline with no caption cues keeps both formats
//! disabled: no control that cannot succeed.

use leptos::prelude::*;
use leptos::task::spawn_local;
use serde_json::{Value, json};

use crate::api::{ApiError, InvokeOptions, Problem};

use super::super::artifact::{
    Artifact, Downloaded, RunArtifact, download_document, run_artifacts, sleep_ms,
};
use super::ctx::EditorCtx;
use super::model::{captions, ordered_tracks, track_kind};

/// The follow cadence: a final render is minutes, not the preview's frame-second.
const RENDER_POLL_MS: i32 = 2_000;
/// Follow a job for ten minutes, then stop and show the last state; the panel's "Check again"
/// resumes without inventing a second render.
const RENDER_MAX_POLLS: usize = 300;
/// Follow a caption export for two minutes on the render cadence, then stop: a sidecar is a text
/// transform, so a job still running after that is not one to keep polling.
const CAPTION_MAX_POLLS: usize = 60;

/// The action's own render states, plus the panel's no-job state. The strings below `Idle` are
/// `studio.render_status`'s `state` values verbatim; the panel invents none.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Phase {
    #[default]
    Idle,
    Queued,
    Rendering,
    Succeeded,
    Failed,
}

impl Phase {
    fn as_str(self) -> &'static str {
        match self {
            Self::Idle => "idle",
            Self::Queued => "queued",
            Self::Rendering => "rendering",
            Self::Succeeded => "succeeded",
            Self::Failed => "failed",
        }
    }
}

/// The panel's state. Every field is an `RwSignal` (or a `StoredValue` the loop reads), so the
/// struct is `Copy` and can move into every task and handler.
#[derive(Clone, Copy)]
struct RenderPanelState {
    ctx: EditorCtx,
    phase: RwSignal<Phase>,
    job: RwSignal<Option<String>>,
    /// The `studio.render-plan/1` document the job carries, when start returned one.
    plan: RwSignal<Option<String>>,
    progress: RwSignal<(u64, u64)>,
    output: RwSignal<Option<String>>,
    manifest: RwSignal<Option<String>>,
    /// The server's typed refusal, verbatim, with the panel's reload/save hint appended.
    refusal: RwSignal<Option<String>>,
    /// The panel's own status sentences (started, succeeded, poll cap).
    notice: RwSignal<Option<String>>,
    /// A start or finalize call is in flight.
    busy: RwSignal<bool>,
    /// The follow loop is running.
    polling: RwSignal<bool>,
    output_download: RwSignal<Option<Downloaded>>,
    manifest_download: RwSignal<Option<Downloaded>>,
    /// Caption export (§7.1): the last export job, its format, and the job ledger's own state.
    caption_job: RwSignal<Option<String>>,
    caption_format: RwSignal<Option<&'static str>>,
    caption_status: RwSignal<Option<String>>,
    /// The `captions.srt|vtt` sidecar a succeeded job wrote, as the artefact route lists it.
    caption_artifacts: RwSignal<Vec<RunArtifact>>,
    /// The follow loop's generation: bumping it stops the running loop (unmount or a new job).
    generation: StoredValue<u64>,
    /// The caption follow's own generation, so the two follows never cancel each other.
    caption_gen: StoredValue<u64>,
}

impl RenderPanelState {
    fn new(ctx: EditorCtx) -> Self {
        Self {
            ctx,
            phase: RwSignal::new(Phase::Idle),
            job: RwSignal::new(None),
            plan: RwSignal::new(None),
            progress: RwSignal::new((0, 0)),
            output: RwSignal::new(None),
            manifest: RwSignal::new(None),
            refusal: RwSignal::new(None),
            notice: RwSignal::new(None),
            busy: RwSignal::new(false),
            polling: RwSignal::new(false),
            output_download: RwSignal::new(None),
            manifest_download: RwSignal::new(None),
            caption_job: RwSignal::new(None),
            caption_format: RwSignal::new(None),
            caption_status: RwSignal::new(None),
            caption_artifacts: RwSignal::new(Vec::new()),
            generation: StoredValue::new(0),
            caption_gen: StoredValue::new(0),
        }
    }

    /// Stop the mounted panel's follow loops. The next poll re-checks the generation and returns.
    fn stop(self) {
        self.generation
            .set_value(self.generation.get_value().wrapping_add(1));
        self.caption_gen
            .set_value(self.caption_gen.get_value().wrapping_add(1));
        self.polling.set(false);
    }

    /// The state line: the action's state plus the segment progress it reported.
    fn state_text(self) -> String {
        let (done, total) = self.progress.get();
        let phase = self.phase.get();
        if phase == Phase::Idle {
            return "idle".to_owned();
        }
        format!("{} · {done}/{total} segment(s)", phase.as_str())
    }

    /// `studio.render_start` at the saved timeline head (§5.2 action 13).
    fn start(self) {
        if self.busy.get_untracked() {
            return;
        }
        if !self.ctx.app.has_action("studio.render_start") {
            self.refusal.set(Some(
                "studio.render_start is not in this role's manifest.".to_owned(),
            ));
            return;
        }
        if matches!(self.phase.get_untracked(), Phase::Queued | Phase::Rendering) {
            self.refusal.set(Some(
                "A render job is already in flight; wait for it to finish or fail.".to_owned(),
            ));
            return;
        }
        let generation_now = self.generation.get_value().wrapping_add(1);
        self.generation.set_value(generation_now);
        self.busy.set(true);
        self.refusal.set(None);
        self.notice.set(None);
        spawn_local(async move {
            // A queued gesture is not in the saved document. Flush it first so the render reads
            // the head the editor shows (§7.5); a save that did not land must not be rendered.
            if !self.ctx.pending.get_untracked().is_empty() {
                self.ctx.flush().await;
                if !self.ctx.pending.get_untracked().is_empty()
                    || self.ctx.conflict.get_untracked().is_some()
                    || self.ctx.paused.get_untracked()
                {
                    self.busy.set(false);
                    self.refusal.set(Some(
                        "The queued edit did not save, so the render was not started. Resolve the save and start again."
                            .to_owned(),
                    ));
                    return;
                }
            }
            let Some(timeline) = self.ctx.timeline.get_untracked() else {
                self.busy.set(false);
                self.refusal.set(Some(
                    "The timeline is not loaded; there is nothing to render.".to_owned(),
                ));
                return;
            };
            let version = timeline.version;
            let answer = self
                .ctx
                .app
                .client()
                .invoke_problem(
                    "studio.render_start",
                    json!({
                        "document_id": timeline.document_id,
                        "expected_version": version,
                    }),
                    InvokeOptions::default(),
                )
                .await;
            self.busy.set(false);
            match answer {
                Ok(invocation) => {
                    let output = invocation.output;
                    let Some(job_id) = output
                        .get("job_id")
                        .and_then(Value::as_str)
                        .map(str::to_owned)
                    else {
                        self.refusal.set(Some(format!(
                            "studio.render_start returned no job_id: {}",
                            serde_json::to_string(&output).unwrap_or_default()
                        )));
                        return;
                    };
                    self.plan.set(
                        output
                            .get("plan_document_id")
                            .and_then(Value::as_str)
                            .map(str::to_owned),
                    );
                    self.job.set(Some(job_id.clone()));
                    self.phase.set(Phase::Queued);
                    self.progress.set((0, 0));
                    self.output.set(None);
                    self.manifest.set(None);
                    self.output_download.set(None);
                    self.manifest_download.set(None);
                    self.notice.set(Some(format!(
                        "Started the final render at timeline version {version} (job {job_id})."
                    )));
                    self.follow(job_id, generation_now);
                }
                Err((error, problem)) => self.fail(error, problem),
            }
        });
    }

    /// Resume a follow that hit the poll cap without starting a second job.
    fn check_again(self) {
        if self.polling.get_untracked() {
            return;
        }
        if !matches!(self.phase.get_untracked(), Phase::Queued | Phase::Rendering) {
            return;
        }
        let Some(job_id) = self.job.get_untracked() else {
            return;
        };
        let generation_now = self.generation.get_value().wrapping_add(1);
        self.generation.set_value(generation_now);
        self.follow(job_id, generation_now);
    }

    /// `studio.render_status` every two seconds, only while this generation is live (§5.2
    /// action 14). The terminal states stop the loop; the cap shows the last state and says so.
    fn follow(self, job_id: String, generation_now: u64) {
        self.polling.set(true);
        spawn_local(async move {
            let mut last = Phase::Queued;
            for attempt in 0..RENDER_MAX_POLLS {
                if self.generation.get_value() != generation_now {
                    return;
                }
                let answer = self
                    .ctx
                    .app
                    .invoke(
                        "studio.render_status",
                        json!({ "job_id": &job_id }),
                        InvokeOptions::default(),
                    )
                    .await;
                if self.generation.get_value() != generation_now {
                    return;
                }
                match answer {
                    Ok(invocation) => {
                        let output = invocation.output;
                        let phase = match output
                            .get("state")
                            .and_then(Value::as_str)
                            .unwrap_or("queued")
                        {
                            "succeeded" => Phase::Succeeded,
                            "failed" => Phase::Failed,
                            "rendering" => Phase::Rendering,
                            _ => Phase::Queued,
                        };
                        let done = output
                            .get("segments_done")
                            .and_then(Value::as_u64)
                            .unwrap_or(0);
                        let total = output
                            .get("segments_total")
                            .and_then(Value::as_u64)
                            .unwrap_or(1);
                        self.progress.set((done, total));
                        self.phase.set(phase);
                        if let Some(id) = output.get("output_document_id").and_then(Value::as_str) {
                            self.output.set(Some(id.to_owned()));
                        }
                        if phase == Phase::Succeeded {
                            self.polling.set(false);
                            self.notice.set(Some(format!(
                                "Render job {job_id} succeeded ({done}/{total} segment(s)). Finalize to write the output and the delivery manifest."
                            )));
                            return;
                        }
                        if phase == Phase::Failed {
                            let error = output
                                .get("error")
                                .and_then(Value::as_str)
                                .unwrap_or("the executor failed");
                            self.polling.set(false);
                            self.refusal
                                .set(Some(format!("Render job {job_id} failed: {error}")));
                            return;
                        }
                        last = phase;
                    }
                    Err(error) => {
                        self.polling.set(false);
                        self.refusal.set(Some(format!(
                            "studio.render_status could not read job {job_id}: {error}"
                        )));
                        return;
                    }
                }
                if attempt + 1 < RENDER_MAX_POLLS {
                    sleep_ms(RENDER_POLL_MS).await;
                }
            }
            self.polling.set(false);
            self.notice.set(Some(format!(
                "Job {job_id} is still {state} after {RENDER_MAX_POLLS} checks; the panel stopped following. Use \"Check again\" to resume.",
                state = last.as_str()
            )));
        });
    }

    /// `studio.render_finalize` once the job has succeeded (§5.2 action 15).
    fn finalize(self) {
        if self.busy.get_untracked() {
            return;
        }
        if !self.ctx.app.has_action("studio.render_finalize") {
            self.refusal.set(Some(
                "studio.render_finalize is not in this role's manifest.".to_owned(),
            ));
            return;
        }
        if self.phase.get_untracked() != Phase::Succeeded {
            self.refusal.set(Some(
                "Finalize waits for the job to succeed; the state is not succeeded.".to_owned(),
            ));
            return;
        }
        let Some(job_id) = self.job.get_untracked() else {
            self.refusal
                .set(Some("There is no render job to finalize.".to_owned()));
            return;
        };
        self.busy.set(true);
        self.refusal.set(None);
        spawn_local(async move {
            let answer = self
                .ctx
                .app
                .client()
                .invoke_problem(
                    "studio.render_finalize",
                    json!({ "job_id": job_id }),
                    InvokeOptions::default(),
                )
                .await;
            self.busy.set(false);
            match answer {
                Ok(invocation) => {
                    let output = invocation.output;
                    let output_id = output
                        .get("output_document_id")
                        .and_then(Value::as_str)
                        .map(str::to_owned);
                    let manifest_id = output
                        .get("manifest_document_id")
                        .and_then(Value::as_str)
                        .map(str::to_owned);
                    match (output_id, manifest_id) {
                        (Some(output_id), Some(manifest_id)) => {
                            self.output.set(Some(output_id.clone()));
                            self.manifest.set(Some(manifest_id.clone()));
                            self.notice.set(Some(format!(
                                "Finalized job {job_id}: output document {output_id}, delivery manifest {manifest_id}."
                            )));
                        }
                        _ => self.refusal.set(Some(format!(
                            "studio.render_finalize returned no output and manifest documents: {}",
                            serde_json::to_string(&output).unwrap_or_default()
                        ))),
                    }
                }
                Err((error, problem)) => self.fail(error, problem),
            }
        });
    }

    /// Read the output or manifest document's bytes through `documents.download`.
    fn download(self, manifest: bool) {
        let id = if manifest {
            self.manifest.get_untracked()
        } else {
            self.output.get_untracked()
        };
        let Some(id) = id else {
            return;
        };
        spawn_local(async move {
            match download_document(&self.ctx.app, &id).await {
                Ok(bytes) => {
                    if manifest {
                        self.manifest_download.set(Some(bytes));
                    } else {
                        self.output_download.set(Some(bytes));
                    }
                }
                Err(error) => self.refusal.set(Some(format!(
                    "documents.download could not read document {id}: {error}"
                ))),
            }
        });
    }

    // ── caption export (§7.1 RenderPanel "caption export") ───────────────────────────────

    /// `media.export_captions` for the loaded timeline's cues, as an SRT or WebVTT sidecar.
    fn export_captions(self, format: &'static str) {
        if self.busy.get_untracked() {
            return;
        }
        if !self.ctx.app.has_action("media.export_captions") {
            self.refusal.set(Some(
                "media.export_captions is not in this role's manifest.".to_owned(),
            ));
            return;
        }
        let Some(timeline) = self.ctx.timeline.get_untracked() else {
            self.refusal.set(Some(
                "The timeline is not loaded; there are no cues to export.".to_owned(),
            ));
            return;
        };
        // The cues are sent inline from the body the editor shows: nothing is derived
        // server-side from the saved document, so a queued edit is exported as displayed.
        let cues = caption_cues(&timeline.body);
        if cues.is_empty() {
            self.refusal.set(Some(
                "The timeline has no caption cues to export.".to_owned(),
            ));
            return;
        }
        let generation_now = self.caption_gen.get_value().wrapping_add(1);
        self.caption_gen.set_value(generation_now);
        self.busy.set(true);
        self.refusal.set(None);
        self.notice.set(None);
        spawn_local(async move {
            let answer = self
                .ctx
                .app
                .client()
                .invoke_problem(
                    "media.export_captions",
                    json!({ "cues": cues, "format": format }),
                    InvokeOptions::default(),
                )
                .await;
            self.busy.set(false);
            match answer {
                Ok(invocation) => {
                    let output = invocation.output;
                    let Some(job_id) = output
                        .get("job_id")
                        .and_then(Value::as_str)
                        .map(str::to_owned)
                    else {
                        self.refusal.set(Some(format!(
                            "media.export_captions returned no job_id: {}",
                            serde_json::to_string(&output).unwrap_or_default()
                        )));
                        return;
                    };
                    self.caption_format.set(Some(format));
                    self.caption_job.set(Some(job_id.clone()));
                    self.caption_status.set(Some("queued".to_owned()));
                    self.caption_artifacts.set(Vec::new());
                    self.notice.set(Some(format!(
                        "Enqueued the {} caption export of timeline {} (job {job_id}).",
                        format.to_ascii_uppercase(),
                        timeline.document_id
                    )));
                    self.follow_caption(job_id, generation_now);
                }
                Err((error, problem)) => self.fail(error, problem),
            }
        });
    }

    /// `studio.render_status` every two seconds until the export is terminal, bounded at
    /// [`CAPTION_MAX_POLLS`] — the same ledger read the render and the preview follow.
    fn follow_caption(self, job_id: String, generation_now: u64) {
        if !self.ctx.app.has_action("studio.render_status") {
            self.caption_status.set(Some("enqueued".to_owned()));
            self.notice.set(Some(format!(
                "Caption export job {job_id} is enqueued; studio.render_status is not in this role's manifest, so the panel cannot follow it."
            )));
            return;
        }
        spawn_local(async move {
            let mut last = "queued".to_owned();
            for attempt in 0..CAPTION_MAX_POLLS {
                if self.caption_gen.get_value() != generation_now {
                    return;
                }
                let answer = self
                    .ctx
                    .app
                    .invoke(
                        "studio.render_status",
                        json!({ "job_id": &job_id }),
                        InvokeOptions::default(),
                    )
                    .await;
                if self.caption_gen.get_value() != generation_now {
                    return;
                }
                match answer {
                    Ok(invocation) => {
                        let output = invocation.output;
                        let state = output
                            .get("state")
                            .and_then(Value::as_str)
                            .unwrap_or("queued")
                            .to_owned();
                        self.caption_status.set(Some(state.clone()));
                        if state == "succeeded" {
                            self.collect_caption_sidecar(job_id.clone()).await;
                            return;
                        }
                        if state == "failed" {
                            let error = output
                                .get("error")
                                .and_then(Value::as_str)
                                .unwrap_or("the executor failed");
                            self.refusal
                                .set(Some(format!("Caption export job {job_id} failed: {error}")));
                            return;
                        }
                        last = state;
                    }
                    Err(error) => {
                        self.refusal.set(Some(format!(
                            "studio.render_status could not read caption export job {job_id}: {error}"
                        )));
                        return;
                    }
                }
                if attempt + 1 < CAPTION_MAX_POLLS {
                    sleep_ms(RENDER_POLL_MS).await;
                }
            }
            self.notice.set(Some(format!(
                "Caption export job {job_id} is still {last} after {CAPTION_MAX_POLLS} checks; the panel stopped following it."
            )));
        });
    }

    /// The succeeded export's `captions.srt|vtt` sidecar, through the job's artefact route.
    async fn collect_caption_sidecar(self, job_id: String) {
        match run_artifacts(&self.ctx.app, &job_id).await {
            Ok(list) if list.is_empty() => self.refusal.set(Some(format!(
                "Caption export job {job_id} succeeded with no sidecar artefact."
            ))),
            Ok(list) => {
                self.caption_artifacts.set(list);
                let format = self
                    .caption_format
                    .get_untracked()
                    .unwrap_or("caption")
                    .to_ascii_uppercase();
                self.notice.set(Some(format!(
                    "Caption export job {job_id} succeeded; the {format} sidecar is below."
                )));
            }
            Err(error) => self.refusal.set(Some(format!(
                "Caption export job {job_id} succeeded but its sidecar could not be read: {error}"
            ))),
        }
    }

    /// The server's typed refusal, verbatim, with the remedy the panel owes the user.
    fn fail(self, error: ApiError, problem: Problem) {
        let hint = match problem.kind.as_deref() {
            Some("version_mismatch") => {
                " The timeline moved after this editor loaded it: reload the head (or save the queued edit) and start the render again."
            }
            Some("render_not_ready") => {
                " The job has not succeeded yet; check the state and finalize again once it reads succeeded."
            }
            _ => "",
        };
        self.refusal.set(Some(format!("{error}{hint}")));
    }
}

#[component]
pub fn RenderPanel() -> impl IntoView {
    let ctx = expect_context::<EditorCtx>();
    let state = RenderPanelState::new(ctx);
    // Leaving the route stops the follow loop: no poller of a closed job outlives the panel.
    on_cleanup(move || state.stop());
    let start_available = ctx.app.has_action("studio.render_start");
    let status_available = ctx.app.has_action("studio.render_status");
    let finalize_available = ctx.app.has_action("studio.render_finalize");
    let download_available = ctx.app.has_action("documents.download");
    let caption_available = ctx.app.has_action("media.export_captions");
    let caption_count = move || {
        ctx.timeline
            .get()
            .map(|timeline| caption_cues(&timeline.body).len())
            .unwrap_or(0)
    };

    view! {
        <section
            class="panel editor-wide"
            data-testid="render-panel"
            aria-labelledby="render-panel-title"
        >
            <h2 id="render-panel-title">"Final render"</h2>
            <p class="muted">
                "The final render reads the saved timeline. studio.render_start derives the segment plan, studio.render_status reports progress by segment, and studio.render_finalize writes the output document and the delivery manifest."
            </p>
            <div class="toolbar" role="group" aria-label="Final render">
                <button
                    class="btn primary"
                    data-testid="render-start"
                    disabled=move || {
                        !start_available
                            || ctx.timeline.get().is_none()
                            || state.busy.get()
                            || matches!(state.phase.get(), Phase::Queued | Phase::Rendering)
                    }
                    on:click=move |_| state.start()
                >
                    "Start final render"
                </button>
                <button
                    class="btn"
                    data-testid="render-check"
                    disabled=move || {
                        state.polling.get()
                            || state.job.get().is_none()
                            || !matches!(state.phase.get(), Phase::Queued | Phase::Rendering)
                    }
                    on:click=move |_| state.check_again()
                >
                    "Check again"
                </button>
                <button
                    class="btn"
                    data-testid="render-finalize"
                    disabled=move || {
                        !finalize_available
                            || state.busy.get()
                            || state.phase.get() != Phase::Succeeded
                            || state.job.get().is_none()
                    }
                    on:click=move |_| state.finalize()
                >
                    "Finalize"
                </button>
                <span
                    class="mono"
                    data-testid="render-state"
                    data-state=move || state.phase.get().as_str()
                >
                    {move || state.state_text()}
                </span>
                <span class="muted mono" data-testid="render-job">
                    {move || state.job.get().map(|id| format!("job {id}")).unwrap_or_default()}
                </span>
                <span class="muted mono" data-testid="render-plan">
                    {move || state.plan.get().map(|id| format!("plan {id}")).unwrap_or_default()}
                </span>
            </div>
            {move || state.output.get().map(|id| view! {
                <div class="render-document" data-testid="render-output">
                    <span class="mono">{format!("output document {id}")}</span>
                    {download_available.then(|| view! {
                        <button
                            class="btn small"
                            data-testid="render-output-download"
                            on:click=move |_| state.download(false)
                        >
                            "Download the output"
                        </button>
                    })}
                    {move || state.output_download.get().map(|bytes| view! {
                        <a
                            class="link"
                            download="render-output"
                            href=bytes.data_uri()
                            data-testid="render-output-link"
                        >
                            {format!("Save the output ({} byte(s))", bytes.byte_len)}
                        </a>
                    })}
                </div>
            })}
            {move || state.manifest.get().map(|id| view! {
                <div class="render-document" data-testid="render-manifest">
                    <span class="mono">{format!("delivery manifest {id}")}</span>
                    {download_available.then(|| view! {
                        <button
                            class="btn small"
                            data-testid="render-manifest-download"
                            on:click=move |_| state.download(true)
                        >
                            "Download the manifest"
                        </button>
                    })}
                    {move || state.manifest_download.get().map(|bytes| view! {
                        <a
                            class="link"
                            download="render-manifest"
                            href=bytes.data_uri()
                            data-testid="render-manifest-link"
                        >
                            {format!("Save the manifest ({} byte(s))", bytes.byte_len)}
                        </a>
                    })}
                </div>
            })}
            <div
                class="toolbar"
                role="group"
                aria-label="Caption export"
                data-testid="render-caption-export"
            >
                <span class="muted">"Caption export"</span>
                <button
                    class="btn small"
                    data-testid="render-caption-export-srt"
                    disabled=move || {
                        !caption_available || state.busy.get() || caption_count() == 0
                    }
                    on:click=move |_| state.export_captions("srt")
                >
                    "SRT"
                </button>
                <button
                    class="btn small"
                    data-testid="render-caption-export-vtt"
                    disabled=move || {
                        !caption_available || state.busy.get() || caption_count() == 0
                    }
                    on:click=move |_| state.export_captions("vtt")
                >
                    "VTT"
                </button>
                <span class="muted mono" data-testid="render-caption-cues">
                    {move || match caption_count() {
                        0 => "no caption cues".to_owned(),
                        count => format!("{count} caption cue(s)"),
                    }}
                </span>
            </div>
            {(!caption_available).then(|| view! {
                <p class="planned-inline" data-testid="render-caption-planned" role="note">
                    <strong>"Caption export is planned."</strong>
                    " "
                    "media.export_captions is not in this role's manifest."
                </p>
            })}
            {move || state.caption_job.get().map(|job_id| {
                let status = state.caption_status.get().unwrap_or_else(|| "queued".to_owned());
                let format = state.caption_format.get().unwrap_or("caption");
                let artifacts = state.caption_artifacts.get();
                view! {
                    <div class="render-document" data-testid="render-caption-job">
                        <span class="mono">
                            {format!("{format} caption export job {job_id}")}
                        </span>
                        <span class="muted" data-testid="render-caption-state">{status}</span>
                        {artifacts
                            .into_iter()
                            .map(|artifact| {
                                let job_id = job_id.clone();
                                view! { <Artifact job_id=job_id artifact=artifact/> }
                            })
                            .collect_view()}
                    </div>
                }
            })}
            <p class="muted mono" data-testid="render-timeline-head">
                {move || ctx.timeline.get().map(|state| {
                    format!("timeline {} v{}", state.document_id, state.version)
                }).unwrap_or_default()}
            </p>
            {move || state.refusal.get().map(|message| view! {
                <p class="notice" role="alert" data-testid="render-refusal">{message}</p>
            })}
            {move || state.notice.get().map(|message| view! {
                <p class="muted" role="status" data-testid="render-notice">{message}</p>
            })}
            {move || {
                let mut missing = Vec::new();
                if !start_available {
                    missing.push("studio.render_start");
                }
                if !status_available {
                    missing.push("studio.render_status");
                }
                if !finalize_available {
                    missing.push("studio.render_finalize");
                }
                (!missing.is_empty()).then(|| view! {
                    <div class="planned-inline" data-testid="render-planned" role="note">
                        <strong>"The final render is planned."</strong>
                        " "
                        {format!("Absent from this manifest: {}.", missing.join(", "))}
                    </div>
                })
            }}
        </section>
    }
}

/// The caption tracks' cues in `media.export_captions`' inline shape. The action's closed schema
/// takes the cue id, timing, text and word timing; the timeline's cue additionally carries its
/// styling, which a sidecar does not use (§6.3 keeps styling for burn-in). Document order is the
/// timeline's own — the server validates each caption track's cues sorted.
fn caption_cues(body: &Value) -> Vec<Value> {
    let mut cues = Vec::new();
    for (_, track) in ordered_tracks(body) {
        if track_kind(&track) != "caption" {
            continue;
        }
        for cue in captions(&track) {
            let mut projected = json!({
                "start_ticks": cue.get("start_ticks").and_then(Value::as_u64).unwrap_or(0),
                "end_ticks": cue.get("end_ticks").and_then(Value::as_u64).unwrap_or(0),
                "text": cue.get("text").and_then(Value::as_str).unwrap_or_default(),
                "words": cue
                    .get("words")
                    .and_then(Value::as_array)
                    .map(|words| {
                        words
                            .iter()
                            .map(|word| {
                                json!({
                                    "text": word.get("text").and_then(Value::as_str).unwrap_or_default(),
                                    "start_ticks": word.get("start_ticks").and_then(Value::as_u64).unwrap_or(0),
                                    "end_ticks": word.get("end_ticks").and_then(Value::as_u64).unwrap_or(0),
                                })
                            })
                            .collect::<Vec<Value>>()
                    })
                    .unwrap_or_default(),
            });
            if let Some(id) = cue.get("id").and_then(Value::as_str) {
                projected["id"] = json!(id);
            }
            cues.push(projected);
        }
    }
    cues
}
