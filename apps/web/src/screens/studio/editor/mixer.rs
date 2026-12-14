//! AudioMixer — per-clip gain, mute and ducking on the audio and music tracks (§4.3, §7.1).
//!
//! The track's `muted` flag and each clip's `volume`/`duck_*` fields are `studio.timeline_apply`
//! writes. Per-track metres need `media.waveform` (W3/W6); when it is absent the panel names it
//! and shows the loudness target the project declares instead of a fake meter.

use leptos::prelude::*;
use serde_json::{Value, json};

use super::ctx::{EditorCtx, audio_track_positions};
use super::model::{clip_id, clips, integer, number, track_kind, track_muted, track_name};

#[component]
pub fn AudioMixer() -> impl IntoView {
    let ctx = expect_context::<EditorCtx>();
    view! {
        <section class="panel" data-testid="editor-mixer" aria-labelledby="editor-mixer-title">
            <h2 id="editor-mixer-title">"Audio mixer"</h2>
            <p class="muted" data-testid="editor-mixer-loudness">
                {move || ctx.project.get().map(|project| {
                    let lufs = project
                        .card
                        .settings
                        .get("loudness_lufs")
                        .and_then(Value::as_f64)
                        .map(|value| format!("{value} LUFS"))
                        .unwrap_or_else(|| "no loudness target".to_owned());
                    let peak = project
                        .card
                        .settings
                        .get("true_peak_db")
                        .and_then(Value::as_f64)
                        .map(|value| format!("{value} dBTP"))
                        .unwrap_or_else(|| "no true-peak target".to_owned());
                    format!("Delivery target: {lufs}, true peak {peak}. Mixing happens on render; gains and ducking are timeline data.")
                }).unwrap_or_default()}
            </p>
            {move || match ctx.timeline.get() {
                None => view! { <p class="muted">"The timeline is still loading."</p> }.into_any(),
                Some(state) => {
                    let body = state.body.clone();
                    let tracks = audio_track_positions(&body);
                    let choices: Vec<(String, String)> = tracks
                        .iter()
                        .map(|(position, track)| {
                            (
                                track.get("id").and_then(Value::as_str).unwrap_or("").to_owned(),
                                format!("#{position} {}", track_name(track)),
                            )
                        })
                        .collect();
                    if tracks.is_empty() {
                        view! {
                            <p class="muted" data-testid="editor-mixer-empty">
                                "This timeline has no audio or music track."
                            </p>
                        }.into_any()
                    } else {
                        tracks.into_iter().map(|(position, track)| {
                            let owner = track_name(&track).to_owned();
                            let kind = track_kind(&track).to_owned();
                            let muted = track_muted(&track);
                            let clip_rows: Vec<Value> = clips(&track).to_vec();
                            let clip_choices = choices.clone();
                            view! {
                                <section
                                    class="editor-mixer-track"
                                    data-testid="editor-mixer-track"
                                    data-track-position=position.to_string()
                                >
                                    <header class="editor-mixer-head">
                                        <strong>{owner.clone()}</strong>
                                        <span class="muted">{kind.clone()}</span>
                                        <button
                                            class="btn small"
                                            data-testid=format!("editor-mixer-mute-{position}")
                                            aria-pressed=if muted { "true" } else { "false" }
                                            on:click=move |_| ctx.toggle_mute(position)
                                        >
                                            {if muted { "Unmute" } else { "Mute" }}
                                        </button>
                                    </header>
                                    {if clip_rows.is_empty() {
                                        view! {
                                            <p class="muted" data-testid="editor-mixer-no-clips">
                                                "No clip on this track yet."
                                            </p>
                                        }.into_any()
                                    } else {
                                        view! {
                                            <table class="table">
                                                <thead>
                                                    <tr>
                                                        <th scope="col">"Clip"</th>
                                                        <th scope="col">"Gain"</th>
                                                        <th scope="col">"Ducks under"</th>
                                                        <th scope="col">"Depth (dB)"</th>
                                                    </tr>
                                                </thead>
                                                <tbody>
                                                    {clip_rows.into_iter().enumerate().map(|(index, clip)| {
                                                        let id = clip_id(&clip).to_owned();
                                                        let volume = number(&clip, "volume").unwrap_or(1.0);
                                                        let volume_path = format!(
                                                            "/tracks/{position}/clips/{index}/volume",
                                                        );
                                                        let duck_path = format!(
                                                            "/tracks/{position}/clips/{index}/duck_under",
                                                        );
                                                        let depth_path = format!(
                                                            "/tracks/{position}/clips/{index}/duck_db",
                                                        );
                                                        let duck_under = clip
                                                            .get("duck_under")
                                                            .and_then(Value::as_str)
                                                            .unwrap_or("")
                                                            .to_owned();
                                                        let duck_db = number(&clip, "duck_db").unwrap_or(-12.0);
                                                        let choices = clip_choices.clone();
                                                        let remove_path = duck_path.clone();
                                                        view! {
                                                            <tr data-testid="editor-mixer-clip" data-clip-id=id.clone()>
                                                                <td class="mono">
                                                                    {id.clone()}
                                                                    <span class="muted">
                                                                        {format!(" · {} ticks", integer(&clip, "source_out_ticks").saturating_sub(integer(&clip, "source_in_ticks")))}
                                                                    </span>
                                                                </td>
                                                                <td>
                                                                    <input
                                                                        type="number"
                                                                        step="0.01"
                                                                        min="0"
                                                                        max="2"
                                                                        aria-label=format!("Gain for clip {id}")
                                                                        data-testid=format!("editor-mixer-gain-{position}-{index}")
                                                                        disabled=move || !ctx.can_write()
                                                                        prop:value=format!("{volume}")
                                                                        on:input=move |event| {
                                                                            let Ok(value) = event_target_value(&event).parse::<f64>() else {
                                                                                return;
                                                                            };
                                                                            ctx.queue_set(volume_path.clone(), json!(value));
                                                                        }
                                                                    />
                                                                </td>
                                                                <td>
                                                                    <select
                                                                        aria-label=format!("Duck under for clip {id}")
                                                                        data-testid=format!("editor-mixer-duck-{position}-{index}")
                                                                        disabled=move || !ctx.can_write()
                                                                        on:change=move |event| {
                                                                            let value = event_target_value(&event);
                                                                            if value.is_empty() {
                                                                                ctx.queue_remove(remove_path.clone());
                                                                            } else {
                                                                                ctx.queue_set(duck_path.clone(), json!(value));
                                                                            }
                                                                        }
                                                                    >
                                                                        <option value="" selected=duck_under.is_empty()>"none"</option>
                                                                        {choices.into_iter().map(|(value, text)| view! {
                                                                            <option value=value.clone() selected=value == duck_under>{text}</option>
                                                                        }).collect_view()}
                                                                    </select>
                                                                </td>
                                                                <td>
                                                                    <input
                                                                        type="number"
                                                                        step="0.5"
                                                                        aria-label=format!("Ducking depth for clip {id}")
                                                                        data-testid=format!("editor-mixer-depth-{position}-{index}")
                                                                        disabled=move || !ctx.can_write()
                                                                        prop:value=format!("{duck_db}")
                                                                        on:input=move |event| {
                                                                            let Ok(value) = event_target_value(&event).parse::<f64>() else {
                                                                                return;
                                                                            };
                                                                            ctx.queue_set(depth_path.clone(), json!(value));
                                                                        }
                                                                    />
                                                                </td>
                                                            </tr>
                                                        }
                                                    }).collect_view()}
                                                </tbody>
                                            </table>
                                        }.into_any()
                                    }}
                                </section>
                            }
                        }).collect_view().into_any()
                    }
                }
            }}
            {move || (!ctx.app.has_action("media.waveform")).then(|| view! {
                <div class="planned-inline" data-testid="editor-mixer-metres-planned" role="note">
                    <strong>"Per-track metres are planned."</strong>
                    " "
                    "media.waveform (W3/W6) supplies the peak data a metre draws; it is not in this role's manifest. Gain, mute and ducking below are the real timeline fields."
                </div>
            })}
        </section>
    }
}
