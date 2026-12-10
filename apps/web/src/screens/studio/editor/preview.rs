//! Preview — the composed-preview shell (§7.1, §7.6).
//!
//! `studio.preview_render` and `studio.render_status` are W6; until they are in the manifest
//! this panel is a shell that names them and shows the real playhead and project frame. It is
//! never a fake video: a planned state is rendered, not a black frame claiming to be one.

use leptos::prelude::*;

use super::ctx::EditorCtx;
use super::model::{duration_ticks, project_summary, short_time, timecode};

#[component]
pub fn Preview() -> impl IntoView {
    let ctx = expect_context::<EditorCtx>();
    let timecode_now = move || {
        ctx.timeline
            .get()
            .map(|state| timecode(&state.body, ctx.playhead.get()))
            .unwrap_or_else(|| "00:00:00:00".to_owned())
    };
    view! {
        <section class="panel" data-testid="editor-preview" aria-labelledby="editor-preview-title">
            <h2 id="editor-preview-title">"Preview"</h2>
            <div class="editor-preview-frame" role="img" aria-label="The composed preview is planned">
                <span>"Preview is planned"</span>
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
            <p class="muted mono" data-testid="editor-preview-project">
                {move || ctx.project.get().map(|project| project_summary(&project.card.settings)).unwrap_or_default()}
            </p>
            {move || ctx.project.get().and_then(|project| project.last_render).map(|pointer| view! {
                <p class="muted mono" data-testid="editor-last-render">
                    {format!("last render pointer: {pointer}")}
                </p>
            })}
            {move || (!ctx.app.has_action("studio.preview_render")).then(|| view! {
                <div class="planned-inline" data-testid="editor-preview-planned" role="note">
                    <strong>"Composed preview is planned (W6)."</strong>
                    " "
                    "studio.preview_render composes the frame at the playhead from proxies and studio.render_status follows a render; neither is in this role's manifest. The playhead, in/out marks and timebase above are the real timeline."
                </div>
            })}
        </section>
    }
}
