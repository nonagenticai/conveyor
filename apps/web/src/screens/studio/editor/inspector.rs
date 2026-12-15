//! ClipInspector — the selected clip's §4.3 fields.
//!
//! Every field is a `studio.timeline_apply` replace (or add) at the clip's JSON path; the field
//! debounces into the same 800 ms queue as every other gesture. The grade's and transform's
//! numeric values are always visible, not only a visual, so §7.4's numeric-equivalent rule
//! holds. A locked track's fields stay visible and the server's `409 track_locked` is the
//! answer, shown verbatim.

use leptos::prelude::*;
use serde_json::{Value, json};

use super::ctx::EditorCtx;
use super::model::{
    clip_duration, clip_id, integer, number, ordered_tracks, selected_clip, short_hash, short_time,
    track_kind, track_locked, track_name,
};

#[component]
pub fn ClipInspector() -> impl IntoView {
    let ctx = expect_context::<EditorCtx>();
    view! {
        <section
            class="panel"
            data-testid="editor-inspector"
            aria-labelledby="editor-inspector-title"
        >
            <h2 id="editor-inspector-title">"Clip inspector"</h2>
            {move || match (ctx.selected.get(), ctx.timeline.get()) {
                (None, _) => view! {
                    <p class="muted" data-testid="editor-inspector-empty">
                        "Select a clip on the timeline to inspect and edit its trim, speed, fit, transform, opacity, gain, fades, transitions, grade, ducking and keyframes."
                    </p>
                }.into_any(),
                (Some(_), None) => view! {
                    <p class="muted">"The timeline is still loading."</p>
                }.into_any(),
                (Some(selection), Some(state)) => {
                    let Some(clip) = selected_clip(&state.body, selection) else {
                        return view! {
                            <p class="muted" data-testid="editor-inspector-empty">
                                "The selected clip is no longer in the timeline; select another."
                            </p>
                        }.into_any();
                    };
                    let tracks = ordered_tracks(&state.body);
                    let track = tracks
                        .iter()
                        .find(|(position, _)| *position == selection.track)
                        .map(|(_, track)| track.clone())
                        .unwrap_or_else(|| json!({}));
                    let kind = track_kind(&track).to_owned();
                    let owner = track_name(&track).to_owned();
                    let locked = track_locked(&track);
                    let prefix = format!("/tracks/{}/clips/{}", selection.track, selection.clip);
                    let path = |suffix: &str| format!("{prefix}/{suffix}");
                    let id = clip_id(&clip).to_owned();
                    let media = clip
                        .get("media_document_id")
                        .and_then(Value::as_str)
                        .unwrap_or("—")
                        .to_owned();
                    let hash = clip
                        .get("media_hash")
                        .and_then(Value::as_str)
                        .map(|hash| short_hash(Some(&hash.to_owned())))
                        .unwrap_or_else(|| "—".to_owned());
                    let duration = clip_duration(&clip);
                    let source_in = integer(&clip, "source_in_ticks");
                    let source_out = integer(&clip, "source_out_ticks");
                    let start = integer(&clip, "start_ticks");
                    let speed_num = clip.pointer("/speed/num").and_then(Value::as_u64).unwrap_or(1);
                    let speed_den = clip.pointer("/speed/den").and_then(Value::as_u64).unwrap_or(1);
                    let fit = clip.get("fit").and_then(Value::as_str).unwrap_or("none").to_owned();
                    let transform = |key: &str, default: f64| {
                        clip.pointer(&format!("/transform/{key}"))
                            .and_then(Value::as_f64)
                            .unwrap_or(default)
                    };
                    let tx = transform("x", 0.0);
                    let ty = transform("y", 0.0);
                    let scale = transform("scale", 1.0);
                    let rotation = transform("rotation_deg", 0.0);
                    let opacity = number(&clip, "opacity").unwrap_or(1.0);
                    let volume = number(&clip, "volume").unwrap_or(1.0);
                    let fade_in = clip.pointer("/fade/in_ticks").and_then(Value::as_u64).unwrap_or(0);
                    let fade_out = clip.pointer("/fade/out_ticks").and_then(Value::as_u64).unwrap_or(0);
                    let transition_in_kind = clip
                        .pointer("/transition_in/kind")
                        .and_then(Value::as_str)
                        .unwrap_or("cut")
                        .to_owned();
                    let transition_in_duration = clip
                        .pointer("/transition_in/duration_ticks")
                        .and_then(Value::as_u64)
                        .unwrap_or(0);
                    let transition_in_alignment = clip
                        .pointer("/transition_in/alignment")
                        .and_then(Value::as_str)
                        .unwrap_or("center")
                        .to_owned();
                    let transition_out_kind = clip
                        .pointer("/transition_out/kind")
                        .and_then(Value::as_str)
                        .unwrap_or("cut")
                        .to_owned();
                    let transition_out_duration = clip
                        .pointer("/transition_out/duration_ticks")
                        .and_then(Value::as_u64)
                        .unwrap_or(0);
                    let transition_out_alignment = clip
                        .pointer("/transition_out/alignment")
                        .and_then(Value::as_str)
                        .unwrap_or("center")
                        .to_owned();
                    let grade = clip
                        .get("effects")
                        .and_then(Value::as_array)
                        .and_then(|effects| {
                            effects.iter().enumerate().find_map(|(index, effect)| {
                                (effect.get("kind").and_then(Value::as_str) == Some("grade"))
                                    .then(|| (index, effect.clone()))
                            })
                        });
                    let keyframes: Vec<Value> = clip
                        .get("keyframes")
                        .and_then(Value::as_array)
                        .cloned()
                        .unwrap_or_default();
                    // Ken Burns and title effects are closed §4.3 objects; they are shown as
                    // their numeric JSON so no field is invisible to a screen reader.
                    let other_effects: Vec<Value> = clip
                        .get("effects")
                        .and_then(Value::as_array)
                        .map(|effects| {
                            effects
                                .iter()
                                .filter(|effect| {
                                    effect.get("kind").and_then(Value::as_str) != Some("grade")
                                })
                                .cloned()
                                .collect()
                        })
                        .unwrap_or_default();
                    let audio = matches!(kind.as_str(), "audio" | "music");
                    let duck_under = clip
                        .get("duck_under")
                        .and_then(Value::as_str)
                        .unwrap_or("")
                        .to_owned();
                    let duck_db = number(&clip, "duck_db").unwrap_or(-12.0);
                    let duck_attack = integer(&clip, "duck_attack_ticks");
                    let duck_release = integer(&clip, "duck_release_ticks");
                    let track_choices: Vec<(String, String)> = tracks
                        .iter()
                        .filter(|(_, track)| {
                            matches!(track_kind(track), "audio" | "music")
                        })
                        .map(|(position, track)| {
                            (
                                track
                                    .get("id")
                                    .and_then(Value::as_str)
                                    .unwrap_or("")
                                    .to_owned(),
                                format!("#{position} {}", track_name(track)),
                            )
                        })
                        .collect();
                    view! {
                        <div class="editor-inspector-head">
                            <div>
                                <div class="mono" data-testid="editor-inspector-clip-id">{id.clone()}</div>
                                <div class="muted">
                                    {format!("{owner} ({kind}) · {} timeline", short_time(start))}
                                    " · duration " {short_time(duration)}
                                </div>
                            </div>
                            <button class="btn small" data-testid="editor-inspector-deselect" on:click=move |_| ctx.select(None)>
                                "Deselect"
                            </button>
                        </div>
                        {locked.then(|| view! {
                            <p class="notice" role="note" data-testid="editor-inspector-locked">
                                "This track is locked. The fields stay visible; the server refuses a change to a locked track with 409 track_locked."
                            </p>
                        })}
                        <p class="muted mono">
                            {format!("media {media} · sha256 {hash}")}
                        </p>
                        {move || (!ctx.can_write()).then(|| view! {
                            <p class="muted" data-testid="editor-inspector-read-only" role="note">
                                "Read-only: studio.timeline_apply is not in this role's manifest; the inspector shows the stored values."
                            </p>
                        })}
                        <fieldset
                            class="editor-inspector-grid"
                            disabled=move || !ctx.can_write()
                        >
                            <fieldset class="editor-fieldset">
                                <legend>"Trim and placement (ticks)"</legend>
                                {number_field(ctx, "Source in", path("source_in_ticks"), source_in as f64, "1", "source-in")}
                                {number_field(ctx, "Source out", path("source_out_ticks"), source_out as f64, "1", "source-out")}
                                {number_field(ctx, "Start", path("start_ticks"), start as f64, "1", "start")}
                                <p class="muted mono">
                                    "timeline duration = (out − in) × den / num = "
                                    {format!("{duration} ticks")}
                                </p>
                            </fieldset>
                            <fieldset class="editor-fieldset">
                                <legend>"Speed and fit"</legend>
                                {integer_field(ctx, "Speed numerator", path("speed/num"), speed_num, "speed-num")}
                                {integer_field(ctx, "Speed denominator", path("speed/den"), speed_den, "speed-den")}
                                {select_field(
                                    ctx,
                                    "Fit",
                                    path("fit"),
                                    &fit,
                                    &[
                                        ("contain", "contain"),
                                        ("cover", "cover"),
                                        ("stretch", "stretch"),
                                        ("none", "none"),
                                    ],
                                    "fit",
                                )}
                            </fieldset>
                            <fieldset class="editor-fieldset">
                                <legend>"Transform"</legend>
                                {number_field(ctx, "x", path("transform/x"), tx, "0.01", "transform-x")}
                                {number_field(ctx, "y", path("transform/y"), ty, "0.01", "transform-y")}
                                {number_field(ctx, "scale", path("transform/scale"), scale, "0.01", "transform-scale")}
                                {number_field(ctx, "rotation (deg)", path("transform/rotation_deg"), rotation, "0.1", "transform-rotation")}
                            </fieldset>
                            <fieldset class="editor-fieldset">
                                <legend>"Picture and gain"</legend>
                                {number_field(ctx, "Opacity (0–1)", path("opacity"), opacity, "0.01", "opacity")}
                                {number_field(ctx, "Volume (0–2)", path("volume"), volume, "0.01", "volume")}
                                {integer_field(ctx, "Fade in (ticks)", path("fade/in_ticks"), fade_in, "fade-in")}
                                {integer_field(ctx, "Fade out (ticks)", path("fade/out_ticks"), fade_out, "fade-out")}
                            </fieldset>
                            <fieldset class="editor-fieldset">
                                <legend>"Transition in"</legend>
                                {select_field(ctx, "Kind", path("transition_in/kind"), &transition_in_kind, TRANSITION_KINDS, "transition-in-kind")}
                                {integer_field(ctx, "Duration (ticks)", path("transition_in/duration_ticks"), transition_in_duration, "transition-in-duration")}
                                {select_field(ctx, "Alignment", path("transition_in/alignment"), &transition_in_alignment, ALIGNMENTS, "transition-in-alignment")}
                            </fieldset>
                            <fieldset class="editor-fieldset">
                                <legend>"Transition out"</legend>
                                {select_field(ctx, "Kind", path("transition_out/kind"), &transition_out_kind, TRANSITION_KINDS, "transition-out-kind")}
                                {integer_field(ctx, "Duration (ticks)", path("transition_out/duration_ticks"), transition_out_duration, "transition-out-duration")}
                                {select_field(ctx, "Alignment", path("transition_out/alignment"), &transition_out_alignment, ALIGNMENTS, "transition-out-alignment")}
                            </fieldset>
                            <fieldset class="editor-fieldset">
                                <legend>"Grade"</legend>
                                {match grade {
                                    None => view! {
                                        <p class="muted" data-testid="editor-inspector-grade-empty">
                                            "No grade effect on this clip."
                                        </p>
                                    }.into_any(),
                                    Some((index, effect)) => {
                                        let grade_path = |key: &str| format!("{prefix}/effects/{index}/{key}");
                                        let lut = effect.get("lut").and_then(Value::as_str).unwrap_or("neutral").to_owned();
                                        view! {
                                            {text_field(ctx, "LUT", grade_path("lut"), &lut, "grade-lut")}
                                            {number_field(ctx, "Exposure", grade_path("exposure"), number(&effect, "exposure").unwrap_or(0.0), "0.01", "grade-exposure")}
                                            {number_field(ctx, "Contrast", grade_path("contrast"), number(&effect, "contrast").unwrap_or(1.0), "0.01", "grade-contrast")}
                                            {number_field(ctx, "Saturation", grade_path("saturation"), number(&effect, "saturation").unwrap_or(1.0), "0.01", "grade-saturation")}
                                            {number_field(ctx, "Temperature", grade_path("temperature"), number(&effect, "temperature").unwrap_or(0.0), "0.01", "grade-temperature")}
                                        }.into_any()
                                    }
                                }}
                            </fieldset>
                            <fieldset class="editor-fieldset">
                                <legend>"Other effects"</legend>
                                {if other_effects.is_empty() {
                                    view! {
                                        <p class="muted" data-testid="editor-inspector-effects-empty">
                                            "No Ken Burns or title effect on this clip."
                                        </p>
                                    }.into_any()
                                } else {
                                    view! {
                                        {other_effects.into_iter().map(|effect| view! {
                                            <p class="muted mono" data-testid="editor-inspector-effect">
                                                {serde_json::to_string(&effect).unwrap_or_default()}
                                            </p>
                                        }).collect_view()}
                                    }.into_any()
                                }}
                            </fieldset>
                            <fieldset class="editor-fieldset">
                                <legend>"Ducking"</legend>
                                {if !audio {
                                    view! {
                                        <p class="muted" data-testid="editor-inspector-duck-na">
                                            "Ducking applies to audio and music tracks."
                                        </p>
                                    }.into_any()
                                } else {
                                    let mut choices = vec![(String::new(), "none".to_owned())];
                                    choices.extend(track_choices.clone());
                                    view! {
                                        {choice_field(ctx, "Duck under", path("duck_under"), &duck_under, &choices, "duck-under")}
                                        {number_field(ctx, "Depth (dB)", path("duck_db"), duck_db, "0.5", "duck-db")}
                                        {integer_field(ctx, "Attack (ticks)", path("duck_attack_ticks"), duck_attack, "duck-attack")}
                                        {integer_field(ctx, "Release (ticks)", path("duck_release_ticks"), duck_release, "duck-release")}
                                    }.into_any()
                                }}
                            </fieldset>
                        </fieldset>
                        <section class="editor-keyframes" data-testid="editor-inspector-keyframes">
                            <h3>"Keyframes"</h3>
                            {if keyframes.is_empty() {
                                view! { <p class="muted">"No keyframe on this clip."</p> }.into_any()
                            } else {
                                view! {
                                    <table class="table">
                                        <thead>
                                            <tr>
                                                <th scope="col">"Property"</th>
                                                <th scope="col">"At (ticks)"</th>
                                                <th scope="col">"Value"</th>
                                                <th scope="col">"Easing"</th>
                                            </tr>
                                        </thead>
                                        <tbody>
                                            {keyframes.into_iter().map(|keyframe| view! {
                                                <tr>
                                                    <td class="mono">{keyframe.get("property").and_then(Value::as_str).unwrap_or("").to_owned()}</td>
                                                    <td class="mono">{integer(&keyframe, "at_ticks").to_string()}</td>
                                                    <td class="mono">{number(&keyframe, "value").unwrap_or(0.0).to_string()}</td>
                                                    <td>{keyframe.get("easing").and_then(Value::as_str).unwrap_or("").to_owned()}</td>
                                                </tr>
                                            }).collect_view()}
                                        </tbody>
                                    </table>
                                }.into_any()
                            }}
                        </section>
                    }.into_any()
                }
            }}
        </section>
    }
}

const TRANSITION_KINDS: &[(&str, &str)] = &[
    ("cut", "cut"),
    ("fade", "fade"),
    ("wipe", "wipe"),
    ("slide", "slide"),
    ("dip_to_black", "dip to black"),
];

const ALIGNMENTS: &[(&str, &str)] = &[("start", "start"), ("center", "center"), ("end", "end")];

fn number_field(
    ctx: EditorCtx,
    label: &'static str,
    path: String,
    value: f64,
    step: &'static str,
    slug: &'static str,
) -> AnyView {
    let change_path = path;
    view! {
        <label class="field">
            <span>{label}</span>
            <input
                type="number"
                step=step
                data-testid=format!("editor-inspector-{slug}")
                prop:value=format!("{value}")
                on:input=move |event| {
                    let raw = event_target_value(&event);
                    let Ok(parsed) = raw.parse::<f64>() else { return };
                    if parsed.is_finite() {
                        ctx.queue_set(change_path.clone(), json!(parsed));
                    }
                }
            />
        </label>
    }
    .into_any()
}

fn integer_field(
    ctx: EditorCtx,
    label: &'static str,
    path: String,
    value: u64,
    slug: &'static str,
) -> AnyView {
    let change_path = path;
    view! {
        <label class="field">
            <span>{label}</span>
            <input
                type="number"
                step="1"
                min="0"
                data-testid=format!("editor-inspector-{slug}")
                prop:value=value.to_string()
                on:input=move |event| {
                    let raw = event_target_value(&event);
                    let Ok(parsed) = raw.parse::<u64>() else { return };
                    ctx.queue_set(change_path.clone(), json!(parsed));
                }
            />
        </label>
    }
    .into_any()
}

fn text_field(
    ctx: EditorCtx,
    label: &'static str,
    path: String,
    value: &str,
    slug: &'static str,
) -> AnyView {
    let change_path = path;
    let initial = value.to_owned();
    view! {
        <label class="field">
            <span>{label}</span>
            <input
                type="text"
                data-testid=format!("editor-inspector-{slug}")
                prop:value=initial
                on:input=move |event| {
                    let raw = event_target_value(&event);
                    ctx.queue_set(change_path.clone(), json!(raw));
                }
            />
        </label>
    }
    .into_any()
}

fn select_field(
    ctx: EditorCtx,
    label: &'static str,
    path: String,
    current: &str,
    options: &'static [(&'static str, &'static str)],
    slug: &'static str,
) -> AnyView {
    let change_path = path;
    let current = current.to_owned();
    view! {
        <label class="field">
            <span>{label}</span>
            <select
                data-testid=format!("editor-inspector-{slug}")
                on:change=move |event| {
                    let value = event_target_value(&event);
                    ctx.queue_set(change_path.clone(), json!(value));
                }
            >
                {options.iter().map(|(value, text)| view! {
                    <option value=*value selected=*value == current.as_str()>{*text}</option>
                }).collect_view()}
            </select>
        </label>
    }
    .into_any()
}

fn choice_field(
    ctx: EditorCtx,
    label: &'static str,
    path: String,
    current: &str,
    options: &[(String, String)],
    slug: &'static str,
) -> AnyView {
    let change_path = path.clone();
    let remove_path = path;
    let current = current.to_owned();
    view! {
        <label class="field">
            <span>{label}</span>
            <select
                data-testid=format!("editor-inspector-{slug}")
                on:change=move |event| {
                    let value = event_target_value(&event);
                    if value.is_empty() {
                        ctx.queue_remove(remove_path.clone());
                    } else {
                        ctx.queue_set(change_path.clone(), json!(value));
                    }
                }
            >
                {options.iter().map(|(value, text)| view! {
                    <option value=value.clone() selected=*value == current.as_str()>{text.clone()}</option>
                }).collect_view()}
            </select>
        </label>
    }
    .into_any()
}
