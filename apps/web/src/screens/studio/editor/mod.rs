//! The M5V video editor route (`/studio/edit/:card_id`) — design §7, W4; the AI-proposal panel
//! is W7 (§8).
//!
//! A nested route under the existing `/studio/:tool` bench: the two-segment bench keeps its
//! slugs (`/studio/voice`, …) and the editor takes three segments. The shell reads
//! `studio.project_get` + `studio.timeline_get`, then renders MediaBin, Preview, the multi-track
//! Timeline, ClipInspector, CaptionEditor, AudioMixer, History, the RenderPanel and the Proposals
//! panel. The shell adds no action of its own: an action that does not exist (W3 caption
//! transcription) is a planned state that names it, never a fixture row. The W3 media bin's
//! import/list/generate actions are
//! in the manifest and the bin renders their documents; the W6 preview action is live; the
//! proposal panel (`proposals.rs`) requests `studio.propose` as a machine binding and decides
//! through `studio.proposal_decide` as a person.

mod captions;
mod collab;
mod ctx;
mod history;
mod inspector;
mod media_bin;
mod mixer;
mod model;
mod patch;
mod preview;
mod proposals;
mod render_panel;
mod timeline;

use leptos::prelude::*;
use leptos_router::hooks::use_params_map;
use serde_json::Value;

use crate::components::Planned;
use crate::state::AppCtx;

pub use ctx::EditorCtx;

use captions::CaptionEditor;
use collab::Collaboration;
use history::History;
use inspector::ClipInspector;
use media_bin::MediaBin;
use mixer::AudioMixer;
use preview::Preview;
use proposals::Proposals;
use render_panel::RenderPanel;
use timeline::Timeline;

#[component]
pub fn StudioEditorScreen() -> impl IntoView {
    let app = expect_context::<AppCtx>();
    let params = use_params_map();
    let ctx = EditorCtx::new(app);
    provide_context(ctx);

    Effect::new(move |_| {
        // The manifest may still be in flight; subscribe to it so the read starts when the
        // grant is known, instead of sending a call the role cannot make.
        let _ = app.manifest.get();
        let card_id = params.get().get("card_id").unwrap_or_default();
        if !card_id.is_empty() && app.has_action("studio.project_get") {
            ctx.set_card(card_id);
        }
    });

    // §7.3 is an editor-wide keyboard map: the listener is on the window while this route is
    // mounted (a section-level handler only sees keys while focus is inside it). It is removed
    // on unmount, so no other screen inherits it. The handler itself ignores targets whose own
    // keyboard activation must win (fields, selects, buttons and links).
    let listener = window_event_listener(leptos::ev::keydown, move |event| ctx.on_keydown(event));
    on_cleanup(move || listener.remove());
    // W8: leaving the route stops the 15 s presence heartbeat, so no poller of the closed
    // project outlives the screen (§9.3).
    on_cleanup(move || {
        ctx.collab_gen
            .update(|generation| *generation = generation.wrapping_add(1))
    });
    view! {
        <section
            class="screen studio-editor"
            tabindex="0"
            aria-labelledby="studio-editor-title"
            data-testid="studio-editor"
        >
            {move || {
                if !app.has_action("studio.project_get") {
                    return view! {
                        <Planned
                            title="The video editor is not in this role's manifest".to_owned()
                            detail="studio.project_get is not in this role's manifest, so no video project can be opened. studio.timeline_get is the other read the editor needs.".to_owned()
                        />
                    }.into_any();
                }
                view! {
                    <header class="screen-head">
                        <div>
                            <p class="muted">
                                <a class="link" href="/studio">"Content studio"</a>
                                " / video project"
                            </p>
                            <h1 id="studio-editor-title">
                                {move || ctx.project.get().map(|project| project.card.name).filter(|name| !name.is_empty()).unwrap_or_else(|| "Video editor".to_owned())}
                            </h1>
                            <p class="muted">
                                {move || ctx.project.get().map(|project| project.card.description).unwrap_or_default()}
                            </p>
                        </div>
                        <div class="editor-project-meta" data-testid="editor-project-meta">
                            <span class="pill">"video project"</span>
                            {move || ctx.project.get().filter(|project| project.card.archived).map(|_| view! {
                                <span class="pill wait" data-testid="editor-project-archived">"archived"</span>
                            })}
                            <span class="muted" data-testid="editor-project-role">
                                {move || ctx.project.get().map(|project| format!("role {}", project.role)).unwrap_or_default()}
                            </span>
                            <span class="muted mono" data-testid="editor-project-card">
                                {move || ctx.project.get().map(|project| format!("card {} v{}", project.card.id, project.card.version)).unwrap_or_default()}
                            </span>
                        </div>
                    </header>
                    {move || ctx.conflict.get().map(|conflict| view! {
                        <div class="conflict-banner" role="alert" data-testid="editor-conflict">
                            <h2>"Conflict: the timeline moved under this save"</h2>
                            <p>{conflict.detail.clone()}</p>
                            <p class="mono">
                                {format!(
                                    "base version {} · head version {}",
                                    conflict.base_version, conflict.head_version,
                                )}
                            </p>
                            <table class="table" data-testid="editor-conflict-paths">
                                <thead>
                                    <tr>
                                        <th scope="col">"Path"</th>
                                        <th scope="col">"Base"</th>
                                        <th scope="col">"Head"</th>
                                        <th scope="col">"Incoming"</th>
                                    </tr>
                                </thead>
                                <tbody>
                                    {conflict.paths.into_iter().map(|row| view! {
                                        <tr data-testid="editor-conflict-row">
                                            <td class="mono">{row.get("path").and_then(Value::as_str).unwrap_or("").to_owned()}</td>
                                            <td class="mono">{compact(row.get("base"))}</td>
                                            <td class="mono">{compact(row.get("head"))}</td>
                                            <td class="mono">{compact(row.get("incoming"))}</td>
                                        </tr>
                                    }).collect_view()}
                                </tbody>
                            </table>
                            <div class="toolbar" role="group" aria-label="Conflict resolution">
                                <button class="btn primary" data-testid="editor-conflict-rebase" on:click=move |_| ctx.rebase()>
                                    "Rebase my changes"
                                </button>
                                <button class="btn" data-testid="editor-conflict-load" on:click=move |_| ctx.load_head()>
                                    "Load head (keep my queue)"
                                </button>
                                <button class="btn" data-testid="editor-conflict-discard" on:click=move |_| ctx.discard_mine()>
                                    "Discard mine"
                                </button>
                            </div>
                        </div>
                    })}
                    <p
                        class=move || if ctx.notice.get().is_some() { "notice" } else { "muted" }
                        role="status"
                        aria-live="polite"
                        data-testid="editor-notice"
                    >
                        {move || ctx.notice.get().unwrap_or_default()}
                    </p>
                    {move || {
                        if let Some(error) = ctx.load_error.get() {
                            return view! {
                                <div class="panel problem" role="alert" data-testid="editor-load-error">
                                    <h2>"That did not open"</h2>
                                    <p>{error}</p>
                                    <button class="btn" on:click=move |_| ctx.load()>"Try again"</button>
                                </div>
                            }.into_any();
                        }
                        if ctx.loading.get() {
                            return view! {
                                <p class="muted" data-testid="editor-loading">"Opening the video project…"</p>
                            }.into_any();
                        }
                        let Some(project) = ctx.project.get() else {
                            return view! {
                                <p class="muted" data-testid="editor-loading">"Opening the video project…"</p>
                            }.into_any();
                        };
                        if project.timeline.is_none() {
                            return view! {
                                <div class="panel" data-testid="editor-no-timeline">
                                    <h2>"This project has no active timeline"</h2>
                                    <p class="muted">
                                        "A video project normally opens with a revision-1 timeline. This card has none, so the editor cannot render lanes."
                                    </p>
                                    {ctx.app.has_action("studio.timeline_create").then(|| view! {
                                        <button class="btn primary" data-testid="editor-create-timeline" on:click=move |_| ctx.create_timeline()>
                                            "Create the timeline"
                                        </button>
                                    })}
                                </div>
                            }.into_any();
                        }
                        view! {
                            <div class="editor-grid" data-testid="editor-grid">
                                <MediaBin/>
                                <Preview/>
                                <Timeline/>
                                <ClipInspector/>
                                <CaptionEditor/>
                                <AudioMixer/>
                                <History/>
                                <RenderPanel/>
                                <Collaboration/>
                                <Proposals/>
                            </div>
                        }.into_any()
                    }}
                }.into_any()
            }}
        </section>
    }
}

/// A conflict row's value as one short line; a long body is truncated, never hidden.
fn compact(value: Option<&Value>) -> String {
    let text = value.cloned().unwrap_or(Value::Null).to_string();
    if text.chars().count() > 120 {
        let mut short: String = text.chars().take(117).collect();
        short.push('…');
        short
    } else {
        text
    }
}
