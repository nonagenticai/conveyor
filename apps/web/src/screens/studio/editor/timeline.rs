//! Timeline — the multi-track `studio.timeline/1` document (§4.2, §7.2).
//!
//! The lanes render the document, not a copy: every clip block is positioned from its integer
//! ticks, every cue from its cue range. Clicking a lane seeks; clicking a clip selects it; the
//! keyboard map (§7.3) moves, trims, splits and deletes through `studio.timeline_apply`. The
//! grid role, row/gridcell semantics and textual clip labels are §7.4's accessibility rules.

use leptos::prelude::*;
use wasm_bindgen::JsCast;

use super::ctx::EditorCtx;
use super::model::{
    Selection, TICKS_PER_SECOND, captions, clip_duration, clip_id, clips, duration_ticks, integer,
    ordered_tracks, short_time, timecode, track_kind, track_locked, track_muted, track_name,
};

#[component]
pub fn Timeline() -> impl IntoView {
    let ctx = expect_context::<EditorCtx>();
    view! {
        <section
            class="panel editor-wide"
            data-testid="editor-timeline"
            aria-labelledby="editor-timeline-title"
        >
            <div class="panel-head">
                <div>
                    <h2 id="editor-timeline-title">"Timeline"</h2>
                    <p class="muted">
                        "One integer timebase of 90,000 ticks per second. Every edit is one revision."
                    </p>
                </div>
                <div class="toolbar" role="toolbar" aria-label="Timeline controls">
                    <button class="btn small" data-testid="editor-zoom-out" on:click=move |_| ctx.zoom_by(0.8)>
                        "−"
                    </button>
                    <button class="btn small" data-testid="editor-zoom-in" on:click=move |_| ctx.zoom_by(1.25)>
                        "+"
                    </button>
                    <button class="btn small" data-testid="editor-fit" on:click=move |_| ctx.fit()>
                        "Fit"
                    </button>
                    <button
                        class="btn small"
                        data-testid="editor-snap"
                        aria-pressed=move || ctx.snap.get().to_string()
                        on:click=move |_| ctx.snap.update(|snap| *snap = !*snap)
                    >
                        "Snap"
                    </button>
                    <button
                        class="btn small"
                        data-testid="editor-split"
                        disabled=move || !ctx.can_write()
                        on:click=move |_| ctx.split_selected()
                    >
                        "Split"
                    </button>
                    <button
                        class="btn small"
                        data-testid="editor-delete"
                        disabled=move || !ctx.can_write()
                        on:click=move |_| ctx.delete_selected()
                    >
                        "Ripple delete"
                    </button>
                    <span class="muted mono" data-testid="editor-save-state">
                        {move || {
                            if ctx.paused.get() {
                                "Held for a rebase".to_owned()
                            } else if ctx.flushing.get() {
                                "Saving…".to_owned()
                            } else {
                                let count = ctx.pending.get().len();
                                if count == 0 {
                                    "Saved".to_owned()
                                } else {
                                    format!("{count} unsaved")
                                }
                            }
                        }}
                    </span>
                    <button
                        class="btn small"
                        data-testid="editor-save"
                        disabled=move || !ctx.can_write()
                        on:click=move |_| ctx.save_now()
                    >
                        "Save"
                    </button>
                </div>
            </div>
            {move || (!ctx.can_write()).then(|| view! {
                <p class="muted" data-testid="editor-read-only" role="note">
                    "Read-only: studio.timeline_apply is not in this role's manifest. The lanes, inspector, captions and mixer render the stored document; no edit control is offered."
                </p>
            })}
            {move || ctx.timeline_error.get().map(|error| view! {
                <div class="notice" role="alert" data-testid="editor-timeline-error">
                    <p>{error}</p>
                    <button class="btn small" data-testid="editor-timeline-retry" on:click=move |_| ctx.reload_now()>
                        "Retry the timeline read"
                    </button>
                </div>
            })}
            {move || match ctx.timeline.get() {
                None => view! {
                    <p class="muted" data-testid="editor-timeline-reading">
                        "Reading the timeline document…"
                    </p>
                }.into_any(),
                Some(state) => {
                    let body = state.body.clone();
                    let version = state.version;
                    let tracks = ordered_tracks(&body);
                    let track_count = tracks.len();
                    let zoom = ctx.zoom.get().clamp(4.0, 400.0);
                    let duration = duration_ticks(&body);
                    let span_seconds = duration as f64 / TICKS_PER_SECOND as f64;
                    let lane_width = (span_seconds * zoom).max(360.0);
                    let step = ((80.0 / zoom).ceil() as u64).max(1);
                    let ticks: Vec<u64> = (0..=span_seconds.ceil() as u64)
                        .step_by(step as usize)
                        .map(|second| second * TICKS_PER_SECOND)
                        .collect();
                    let playhead_left = (ctx.playhead.get() as f64
                        / TICKS_PER_SECOND as f64
                        * zoom)
                        .max(0.0);
                    let selected = ctx.selected.get();
                    let playhead = ctx.playhead.get();
                    view! {
                        <div class="tl-viewport" data-testid="editor-timeline-viewport">
                            // The ruler is outside the grid: a grid's children are rows, and a
                            // non-row first child is invalid ARIA (§7.4).
                            <div class="tl-ruler-row">
                                <div class="tl-head muted">"Track"</div>
                                <div class="tl-ruler" style=format!("width:{lane_width}px")>
                                    {ticks.into_iter().map(|tick| view! {
                                        <span
                                            class="tl-tick"
                                            style=format!(
                                                "left:{}px",
                                                tick as f64 / TICKS_PER_SECOND as f64 * zoom,
                                            )
                                        >
                                            {short_time(tick)}
                                        </span>
                                    }).collect_view()}
                                    <span class="tl-duration">
                                        {format!("end {}", short_time(duration))}
                                    </span>
                                </div>
                            </div>
                            <div
                                class="tl-grid"
                                role="grid"
                                aria-label=format!(
                                    "Timeline, {} tracks, revision {version}",
                                    track_count,
                                )
                                aria-rowcount=track_count.to_string()
                            >
                                {tracks.into_iter().map(|(position, track)| {
                                    let kind = track_kind(&track).to_owned();
                                    let name = track_name(&track).to_owned();
                                    let locked = track_locked(&track);
                                    let muted = track_muted(&track);
                                    let lane_label = format!("{name} lane, {kind} track");
                                    let is_caption = kind == "caption";
                                    let row_ticks =
                                        ticks_for_lane(position, &track, zoom, is_caption);
                                    let row_playhead = playhead_left;
                                    view! {
                                        <div
                                            class="tl-row"
                                            role="row"
                                            data-testid="editor-track"
                                            data-track-position=position.to_string()
                                            data-track-kind=kind.clone()
                                        >
                                            <div class="tl-head" role="rowheader">
                                                <span class="tl-track-name">{name.clone()}</span>
                                                <span class="muted">{kind.clone()}</span>
                                                <span class="tl-badges">
                                                    {locked.then(|| view! {
                                                        <span class="pill wait" data-testid="editor-track-locked">
                                                            "locked"
                                                        </span>
                                                    })}
                                                    {muted.then(|| view! {
                                                        <span class="pill muted">"muted"</span>
                                                    })}
                                                </span>
                                                <button
                                                    class="btn small"
                                                    data-testid=format!("editor-track-mute-{position}")
                                                    aria-pressed=if muted { "true" } else { "false" }
                                                    on:click=move |_| ctx.toggle_mute(position)
                                                >
                                                    {if muted { "Unmute" } else { "Mute" }}
                                                </button>
                                            </div>
                                            <div
                                                class="tl-lane"
                                                role="gridcell"
                                                tabindex="0"
                                                aria-label=lane_label
                                                style=format!("width:{lane_width}px")
                                                on:click=move |event| seek(ctx, event, zoom)
                                            >
                                                {row_ticks}
                                                <div
                                                    class="tl-playhead"
                                                    data-testid="editor-playhead"
                                                    style=format!("left:{row_playhead}px")
                                                    aria-hidden="true"
                                                ></div>
                                            </div>
                                        </div>
                                    }
                                }).collect_view()}
                            </div>
                        </div>
                        {move || {
                            let count = tracks_count(&body);
                            view! {
                                <p class="muted" data-testid="editor-timeline-summary">
                                    {format!(
                                        "{} track(s), {} clip(s), {} cue(s) at revision {version}; playhead {}.",
                                        count.0,
                                        count.1,
                                        count.2,
                                        timecode(&body, playhead),
                                    )}
                                </p>
                            }
                        }}
                        {selected.map(|selection| view! {
                            <span class="sr-only" data-testid="editor-selection-announce">
                                {format!("Selected track {} clip {}", selection.track, selection.clip)}
                            </span>
                        })}
                    }.into_any()
                }
            }}
            <details class="editor-shortcuts" data-testid="editor-shortcuts">
                <summary>"Keyboard map (design §7.3)"</summary>
                <dl class="editor-keys">
                    <dt>"Space"</dt><dd>"Play/pause"</dd>
                    <dt>"J / K / L"</dt><dd>"Reverse / stop / forward shuttle"</dd>
                    <dt>"← / →"</dt><dd>"One frame; Shift for one second"</dd>
                    <dt>"Alt+← / Alt+→"</dt><dd>"Trim the selected clip (or T for trim mode)"</dd>
                    <dt>"I / O"</dt><dd>"Mark in / out"</dd>
                    <dt>"X"</dt><dd>"Select the clip under the playhead"</dd>
                    <dt>"S"</dt><dd>"Split at the playhead"</dd>
                    <dt>"Delete"</dt><dd>"Ripple delete the selection"</dd>
                    <dt>"N"</dt><dd>"Snap toggle"</dd>
                    <dt>"Ctrl/Cmd+Z"</dt><dd>"Undo (a new revision)"</dd>
                    <dt>"Shift+Ctrl/Cmd+Z"</dt><dd>"Redo"</dd>
                    <dt>"Ctrl/Cmd+S"</dt><dd>"Flush the autosave queue"</dd>
                    <dt>"Ctrl/Cmd+K"</dt><dd>"Command palette"</dd>
                    <dt>"Shift+M"</dt><dd>"Name the head revision"</dd>
                    <dt>"+ / − / F"</dt><dd>"Zoom in / out / fit; Shift+F fits the selection"</dd>
                    <dt>"M"</dt><dd>"Markers are not in studio.timeline/1 yet (see §4); use Shift+M"</dd>
                </dl>
            </details>
        </section>
    }
}

/// One lane's absolutely-positioned children: clip blocks or caption cue blocks.
fn ticks_for_lane(
    track_position: usize,
    track: &serde_json::Value,
    zoom: f64,
    caption: bool,
) -> Vec<AnyView> {
    if caption {
        let owner = track_name(track).to_owned();
        captions(track)
            .iter()
            .map(|cue| {
                let cue_id = cue
                    .get("id")
                    .and_then(serde_json::Value::as_str)
                    .unwrap_or("");
                let text = cue
                    .get("text")
                    .and_then(serde_json::Value::as_str)
                    .unwrap_or("");
                let start = integer(cue, "start_ticks");
                let end = integer(cue, "end_ticks");
                let label = format!("Caption cue {cue_id} on {owner}: {text}");
                let cue_id = cue_id.to_owned();
                let text = text.to_owned();
                view! {
                    <div
                        class="tl-cue"
                        role="button"
                        tabindex="0"
                        data-testid="editor-cue"
                        data-cue-id=cue_id
                        aria-label=label.clone()
                        title=label
                        style=format!(
                            "left:{}px;width:{}px",
                            tick_px(start, zoom),
                            tick_px(end.saturating_sub(start), zoom).max(8.0),
                        )
                    >
                        {text}
                    </div>
                }
                .into_any()
            })
            .collect()
    } else {
        let owner = track_name(track).to_owned();
        clips(track)
            .iter()
            .enumerate()
            .map(|(index, clip)| clip_cell(clip, track_position, index, &owner, zoom))
            .collect()
    }
}

fn clip_cell(
    clip: &serde_json::Value,
    track_position: usize,
    clip_index: usize,
    owner: &str,
    zoom: f64,
) -> AnyView {
    let ctx = expect_context::<EditorCtx>();
    let id = clip_id(clip).to_owned();
    let start = integer(clip, "start_ticks");
    let duration = clip_duration(clip);
    let label = format!(
        "Clip {id} on {owner}, starts {} at tick {start}, lasts {}, media {}",
        short_time(start),
        short_time(duration),
        clip.get("media_document_id")
            .and_then(serde_json::Value::as_str)
            .unwrap_or("unknown"),
    );
    let selection = Selection {
        track: track_position,
        clip: clip_index,
    };
    let selected = move || ctx.selected.get() == Some(selection);
    view! {
        <div
            class=move || if selected() { "tl-clip selected" } else { "tl-clip" }
            role="button"
            tabindex="0"
            data-testid="editor-clip"
            data-clip-id=id.clone()
            data-track-position=track_position.to_string()
            data-clip-index=clip_index.to_string()
            aria-label=label.clone()
            title=label
            style=format!(
                "left:{}px;width:{}px",
                tick_px(start, zoom),
                tick_px(duration, zoom).max(10.0),
            )
            on:focus=move |_| ctx.select(Some(selection))
            on:click=move |event| {
                event.stop_propagation();
                ctx.select(Some(selection));
            }
        >
            <span class="tl-clip-id">{id.clone()}</span>
            <span class="tl-clip-time">{short_time(start)}</span>
        </div>
    }
    .into_any()
}

fn tick_px(ticks: u64, zoom: f64) -> f64 {
    ticks as f64 / TICKS_PER_SECOND as f64 * zoom
}

fn tracks_count(body: &serde_json::Value) -> (usize, usize, usize) {
    let tracks = ordered_tracks(body);
    let mut clip_count = 0;
    let mut cue_count = 0;
    for (_, track) in &tracks {
        clip_count += clips(track).len();
        cue_count += captions(track).len();
    }
    (tracks.len(), clip_count, cue_count)
}

fn seek(ctx: EditorCtx, event: web_sys::MouseEvent, zoom: f64) {
    let Some(target) = event
        .current_target()
        .and_then(|target| target.dyn_into::<web_sys::Element>().ok())
    else {
        return;
    };
    let rect = target.get_bounding_client_rect();
    let x = (event.client_x() as f64 - rect.left()).max(0.0);
    ctx.playhead
        .set((x / zoom.max(1.0) * TICKS_PER_SECOND as f64) as u64);
}
