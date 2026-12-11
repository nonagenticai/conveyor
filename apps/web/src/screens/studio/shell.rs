//! The Studio route family: one bench over the content actions.
//!
//! `/studio` lists the panes and their gate; `/studio/:tool` renders one pane. A pane whose action
//! is absent from the caller's manifest is not a hidden tab — the overview shows it as unavailable
//! and the pane itself names the action, so a deep link stays honest (SPEC_V2 §10.5.3).

use leptos::prelude::*;
use leptos_router::hooks::use_params_map;

use crate::components::Planned;
use crate::state::AppCtx;

use super::{
    blueprints, captions, decks, design, music, record, reviews, transcribe, video, voice,
};

/// One pane: the URL slug, the label and the actions that can open it. A pane that accepts more
/// than one action (recording, video) opens on ANY of them — the tab, the overview row and the
/// pane itself must agree, or a role holding only the alternate kind sees "unavailable" over a
/// working deep link.
pub const PANES: [(&str, &str, &[&str]); 10] = [
    ("voice", "Voice", &["produce.speech"]),
    ("transcribe", "Transcript", &["media.transcribe"]),
    ("captions", "Captions", &["media.captions"]),
    (
        "music",
        "Music",
        &["music.register", "music.list", "music.attach"],
    ),
    (
        "record",
        "Recording",
        &["media.record_browser", "media.run_gherkin"],
    ),
    ("design", "Web design", &["produce.redesign"]),
    ("decks", "Decks", &["decks.render"]),
    (
        "video",
        "Video",
        &[
            "media.produce_video",
            "media.compile_video",
            "media.thumbnail",
            "media.probe_video",
        ],
    ),
    ("reviews", "Reviews", &["review.inbox"]),
    (
        "blueprints",
        "Blueprints",
        &["produce.blueprints", "produce.run"],
    ),
];

/// Whether the caller may open a pane: any one of its actions is in the manifest.
fn granted(ctx: &AppCtx, actions: &[&str]) -> bool {
    actions.iter().any(|action| ctx.has_action(action))
}

#[component]
pub fn StudioScreen() -> impl IntoView {
    let params = use_params_map();
    let ctx = expect_context::<AppCtx>();
    let tool = move || params.get().get("tool").unwrap_or_default();
    let any_granted = move || PANES.iter().any(|(_, _, actions)| granted(&ctx, actions));

    view! {
        <section class="screen" aria-labelledby="studio-title">
            <header class="screen-head">
                <div>
                    <h1 id="studio-title">"Content studio"</h1>
                    <p class="muted">
                        "One bench over the content actions: speech, transcription, captions, music, browser recording, site redesign, decks, video, reviews and the production blueprints. Every pane runs the registered action and shows its real output; an absent action or an unconfigured service is named, never simulated."
                    </p>
                </div>
            </header>
            {move || if !any_granted() {
                view! {
                    <Planned
                        title="The content studio is not in this role's manifest".to_owned()
                        detail="None of produce.speech, media.transcribe, media.captions, music.register, media.record_browser, produce.redesign, decks.render, media.produce_video, review.inbox or produce.blueprints is granted to this role. The panes appear when one of them is.".to_owned()
                    />
                }.into_any()
            } else {
                view! {
                    <nav class="filterbar" aria-label="Content studio panes" data-testid="studio-tabs">
                        <a class="btn small" href="/studio">"Overview"</a>
                        {PANES.into_iter().map(|(slug, label, actions)| {
                            let href = format!("/studio/{slug}");
                            let available = granted(&ctx, actions);
                            view! {
                                <a
                                    class="btn small"
                                    class:primary=move || tool() == slug
                                    href=href
                                    data-testid=format!("studio-tab-{slug}")
                                    aria-disabled=(!available).to_string()
                                >
                                    {if available { label.to_owned() } else { format!("{label} (unavailable)") }}
                                </a>
                            }
                        }).collect_view()}
                    </nav>
                    {move || match tool().as_str() {
                        "" => view! { <StudioOverview/> }.into_any(),
                        "voice" => view! { <voice::VoicePane/> }.into_any(),
                        "transcribe" => view! { <transcribe::TranscribePane/> }.into_any(),
                        "captions" => view! { <captions::CaptionsPane/> }.into_any(),
                        "music" => view! { <music::MusicPane/> }.into_any(),
                        "record" => view! { <record::RecordPane/> }.into_any(),
                        "design" => view! { <design::DesignPane/> }.into_any(),
                        "decks" => view! { <decks::DecksPane/> }.into_any(),
                        "video" => view! { <video::VideoPane/> }.into_any(),
                        "reviews" => view! { <reviews::ReviewsPane/> }.into_any(),
                        "edit" => view! {
                            <Planned
                                title="The video editor needs a project card".to_owned()
                                detail="Open /studio/edit/<card_id>, the video project's card id. The character- and range-based panes stay under /studio/<tool>.".to_owned()
                            />
                        }.into_any(),
                        "blueprints" => view! { <blueprints::BlueprintsPane/> }.into_any(),
                        other => view! {
                            <Planned
                                title=format!("No pane {other:?}")
                                detail="The Studio has voice, transcribe, captions, music, record, design, decks, video, reviews and blueprints panes.".to_owned()
                            />
                        }.into_any(),
                    }}
                }.into_any()
            }}
        </section>
    }
}

#[component]
fn StudioOverview() -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    view! {
        <table class="table" data-testid="studio-overview">
            <thead>
                <tr><th>"Pane"</th><th>"Action"</th><th>"State"</th></tr>
            </thead>
            <tbody>
                {PANES.into_iter().map(|(slug, label, actions)| {
                    let href = format!("/studio/{slug}");
                    let available = granted(&ctx, actions);
                    view! {
                        <tr>
                            <td><a class="link" href=href>{label}</a></td>
                            <td class="mono">{actions.join(", ")}</td>
                            <td>
                                {if available {
                                    view! { <span class="pill ok">"granted"</span> }.into_any()
                                } else {
                                    view! { <span class="pill">"not in this role's manifest"</span> }.into_any()
                                }}
                            </td>
                        </tr>
                    }
                }).collect_view()}
            </tbody>
        </table>
    }
}
