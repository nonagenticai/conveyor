//! CaptionEditor — the caption tracks' cue table (§4.4, §7.1).
//!
//! A real table with row navigation (§7.4): start/end timecodes, the cue text (edited through
//! `studio.timeline_apply`), word timing and the cue style. Transcription and burn-in/export are
//! the W3/W5 actions `studio.caption_transcribe` and `studio.caption_update`; when a role does
//! not hold them the panel names them instead of drawing a dead button.

use leptos::prelude::*;
use serde_json::{Value, json};
use wasm_bindgen::JsCast;

use super::ctx::EditorCtx;
use super::model::{
    captions, integer, ordered_tracks, short_time, timecode, track_kind, track_name,
};

#[component]
pub fn CaptionEditor() -> impl IntoView {
    let ctx = expect_context::<EditorCtx>();
    let row_keys = move |event: web_sys::KeyboardEvent| {
        let key = event.key();
        if key != "ArrowDown" && key != "ArrowUp" {
            return;
        }
        let Some(target) = event
            .current_target()
            .and_then(|target| target.dyn_into::<web_sys::Element>().ok())
        else {
            return;
        };
        let sibling = if key == "ArrowDown" {
            target.next_element_sibling()
        } else {
            target.previous_element_sibling()
        };
        if let Some(sibling) =
            sibling.and_then(|sibling| sibling.dyn_into::<web_sys::HtmlElement>().ok())
        {
            let _ = sibling.focus();
            event.prevent_default();
        }
    };
    view! {
        <section
            class="panel editor-wide"
            data-testid="editor-captions"
            aria-labelledby="editor-captions-title"
        >
            <h2 id="editor-captions-title">"Captions"</h2>
            <p class="muted">
                "Cues are sorted, non-overlapping and at most one active per tick. Editing the text writes one timeline revision; word timing drives karaoke burn-in."
            </p>
            {move || match ctx.timeline.get() {
                None => view! { <p class="muted">"The timeline is still loading."</p> }.into_any(),
                Some(state) => {
                    let body = state.body.clone();
                    let tracks = ordered_tracks(&body);
                    let mut rows: Vec<(usize, usize, Value, String)> = Vec::new();
                    for (position, track) in &tracks {
                        if track_kind(track) != "caption" {
                            continue;
                        }
                        for (index, cue) in captions(track).iter().enumerate() {
                            rows.push((*position, index, cue.clone(), track_name(track).to_owned()));
                        }
                    }
                    if rows.is_empty() {
                        view! {
                            <p class="muted" data-testid="editor-captions-empty">
                                "No cue on the caption tracks yet. studio.caption_transcribe (W3) would fill them from a transcript; a cue added by studio.timeline_apply appears here."
                            </p>
                        }.into_any()
                    } else {
                        let body_for_time = body.clone();
                        view! {
                            <table class="table" data-testid="editor-caption-table">
                                <caption class="muted">
                                    "Cues on the caption tracks, in document order"
                                </caption>
                                <thead>
                                    <tr>
                                        <th scope="col">"Track"</th>
                                        <th scope="col">"Start"</th>
                                        <th scope="col">"End"</th>
                                        <th scope="col">"Duration"</th>
                                        <th scope="col">"Text"</th>
                                        <th scope="col">"Words and style"</th>
                                    </tr>
                                </thead>
                                <tbody>
                                    {rows.into_iter().map(|(track_position, cue_index, cue, owner)| {
                                        let body = body_for_time.clone();
                                        let cue_id = cue.get("id").and_then(Value::as_str).unwrap_or("").to_owned();
                                        let start = integer(&cue, "start_ticks");
                                        let end = integer(&cue, "end_ticks");
                                        let text = cue.get("text").and_then(Value::as_str).unwrap_or("").to_owned();
                                        let words = cue.get("words").and_then(Value::as_array).cloned().unwrap_or_default();
                                        let style = cue.get("style").cloned().unwrap_or_else(|| json!({}));
                                        let style_summary = format!(
                                            "{} {}pt {} on {} · {} · max {} chars",
                                            style.get("font").and_then(Value::as_str).unwrap_or("—"),
                                            style.get("size_pt").and_then(Value::as_f64).unwrap_or(0.0),
                                            style.get("color").and_then(Value::as_str).unwrap_or("—"),
                                            style.get("background").and_then(Value::as_str).unwrap_or("—"),
                                            style.get("position").and_then(Value::as_str).unwrap_or("—"),
                                            style.get("max_chars_per_line").and_then(Value::as_u64).unwrap_or(0),
                                        );
                                        let style_size = style.get("size_pt").and_then(Value::as_f64).unwrap_or(0.0);
                                        let style_chars = style.get("max_chars_per_line").and_then(Value::as_u64).unwrap_or(0);
                                        let text_path = format!("/tracks/{track_position}/captions/{cue_index}/text");
                                        let size_path = format!("/tracks/{track_position}/captions/{cue_index}/style/size_pt");
                                        let chars_path = format!("/tracks/{track_position}/captions/{cue_index}/style/max_chars_per_line");
                                        let body_words = body.clone();
                                        view! {
                                            <tr
                                                tabindex="0"
                                                data-testid="editor-caption-row"
                                                data-cue-id=cue_id
                                                on:keydown=row_keys
                                            >
                                                <td>{owner}</td>
                                                <td class="mono" data-testid="editor-caption-start">
                                                    {timecode(&body, start)}
                                                </td>
                                                <td class="mono" data-testid="editor-caption-end">
                                                    {timecode(&body, end)}
                                                </td>
                                                <td class="mono">{short_time(end.saturating_sub(start))}</td>
                                                <td>
                                                    <input
                                                        class="inp"
                                                        type="text"
                                                        aria-label=format!("Cue text {cue_id}")
                                                        data-testid=format!(
                                                            "editor-caption-text-{track_position}-{cue_index}",
                                                        )
                                                        disabled=move || !ctx.can_write()
                                                        prop:value=text
                                                        on:input=move |event| {
                                                            ctx.queue_set(
                                                                text_path.clone(),
                                                                json!(event_target_value(&event)),
                                                            );
                                                        }
                                                    />
                                                </td>
                                                <td>
                                                    <details>
                                                        <summary>
                                                            {format!(
                                                                "{} word timing(s); {}",
                                                                words.len(),
                                                                style_summary,
                                                            )}
                                                        </summary>
                                                        <ul class="editor-word-list">
                                                            {words.into_iter().map(|word| view! {
                                                                <li>
                                                                    <span class="mono">
                                                                        {format!(
                                                                            "{} {}–{}",
                                                                            word.get("text").and_then(Value::as_str).unwrap_or(""),
                                                                            timecode(&body_words, integer(&word, "start_ticks")),
                                                                            timecode(&body_words, integer(&word, "end_ticks")),
                                                                        )}
                                                                    </span>
                                                                </li>
                                                            }).collect_view()}
                                                        </ul>
                                                        <div class="toolbar">
                                                            <label class="field">
                                                                <span>"Size (pt)"</span>
                                                                <input
                                                                    type="number"
                                                                    step="1"
                                                                    min="1"
                                                                    data-testid=format!(
                                                                        "editor-caption-size-{track_position}-{cue_index}",
                                                                    )
                                                                    disabled=move || !ctx.can_write()
                                                                    prop:value=format!("{style_size}")
                                                                    on:input=move |event| {
                                                                        let Ok(value) = event_target_value(&event).parse::<f64>() else {
                                                                            return;
                                                                        };
                                                                        ctx.queue_set(size_path.clone(), json!(value));
                                                                    }
                                                                />
                                                            </label>
                                                            <label class="field">
                                                                <span>"Max chars per line"</span>
                                                                <input
                                                                    type="number"
                                                                    step="1"
                                                                    min="1"
                                                                    data-testid=format!(
                                                                        "editor-caption-chars-{track_position}-{cue_index}",
                                                                    )
                                                                    disabled=move || !ctx.can_write()
                                                                    prop:value=style_chars.to_string()
                                                                    on:input=move |event| {
                                                                        let Ok(value) = event_target_value(&event).parse::<u64>() else {
                                                                            return;
                                                                        };
                                                                        ctx.queue_set(chars_path.clone(), json!(value));
                                                                    }
                                                                />
                                                            </label>
                                                        </div>
                                                        <p class="muted mono">
                                                            {format!(
                                                                "font {} · colour {} · background {} · position {}",
                                                                style.get("font").and_then(Value::as_str).unwrap_or("—"),
                                                                style.get("color").and_then(Value::as_str).unwrap_or("—"),
                                                                style.get("background").and_then(Value::as_str).unwrap_or("—"),
                                                                style.get("position").and_then(Value::as_str).unwrap_or("—"),
                                                            )}
                                                        </p>
                                                    </details>
                                                </td>
                                            </tr>
                                        }
                                    }).collect_view()}
                                </tbody>
                            </table>
                        }.into_any()
                    }
                }
            }}
            <div class="planned-inline" data-testid="editor-captions-planned" role="note">
                <strong>"Transcription and caption export are planned."</strong>
                " "
                {move || {
                    let mut missing = Vec::new();
                    if !ctx.app.has_action("studio.caption_transcribe") {
                        missing.push("studio.caption_transcribe (W3)");
                    }
                    if !ctx.app.has_action("studio.caption_update") {
                        missing.push("studio.caption_update (burn-in and SRT/VTT export)");
                    }
                    if missing.is_empty() {
                        "Both are in this manifest.".to_owned()
                    } else {
                        format!("Absent from this manifest: {}.", missing.join(", "))
                    }
                }}
            </div>
        </section>
    }
}
