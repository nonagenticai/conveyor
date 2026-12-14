//! Collaboration — presence and timecoded comments (§9.3, §9.4).
//!
//! Presence is `studio.presence_list`: the members whose `studio.presence_report` heartbeat is
//! younger than 30 s. The editor reports every 15 s while the route is mounted (see
//! [`super::ctx::EditorCtx`]). Comments are the project card's existing message thread: the
//! panel lists `messages.list`'s notes and posts a note for the current playhead with
//! `meta.studio = {"document_id","timecode_ticks","clip_id","track_id"}`. No comment table and
//! no second thread kind exist, and a missing grant or thread is named, never simulated.
//!
//! The timecode on a comment is a real seek target: the timeline marker lane and this list read
//! the same message rows.

use leptos::prelude::*;

use super::ctx::EditorCtx;
use super::model::{short_time, timecode};

#[component]
pub fn Collaboration() -> impl IntoView {
    let ctx = expect_context::<EditorCtx>();
    let can_post = move || {
        ctx.app.has_action("messages.post")
            && ctx.project_thread.get().is_some()
            && ctx.app.has_action("messages.list")
    };
    view! {
        <section
            class="panel editor-wide"
            data-testid="editor-collab"
            aria-labelledby="editor-collab-title"
        >
            <div class="panel-head">
                <div>
                    <h2 id="editor-collab-title">"Collaboration"</h2>
                    <p class="muted">
                        "Presence is the last 30 seconds of studio.presence_report heartbeats. Comments are the project card's thread; a studio comment carries its timeline timecode in meta.studio."
                    </p>
                </div>
                <div class="toolbar" role="toolbar" aria-label="Collaboration controls">
                    <button
                        class="btn small"
                        data-testid="editor-presence-refresh"
                        on:click=move |_| ctx.refresh_collab_now()
                    >
                        "Refresh"
                    </button>
                </div>
            </div>
            <h3 id="editor-presence-title">"Present now"</h3>
            {move || match ctx.presence_error.get() {
                Some(error) => view! {
                    <p class="notice" role="alert" data-testid="editor-presence-error">{error}</p>
                }.into_any(),
                None if ctx.presence.get().is_empty() => view! {
                    <p class="muted" data-testid="editor-presence-empty">
                        "No heartbeat in the last 30 seconds."
                    </p>
                }.into_any(),
                None => view! {
                    <ul class="editor-presence-list" data-testid="editor-presence">
                        {ctx.presence.get().into_iter().map(|member| view! {
                            <li
                                class="editor-presence-row"
                                data-testid="editor-presence-member"
                                data-user-id=member.user_id.clone()
                            >
                                <strong>{member.name.clone()}</strong>
                                " "
                                <span class="muted mono">{member.last_seen.clone()}</span>
                            </li>
                        }).collect_view()}
                    </ul>
                }.into_any(),
            }}
            <h3 id="editor-comments-title">"Comments"</h3>
            {move || match ctx.comments_error.get() {
                Some(error) => view! {
                    <p class="notice" role="alert" data-testid="editor-comments-error">{error}</p>
                }.into_any(),
                None if !ctx.app.has_action("messages.list") => view! {
                    <p class="notice" role="note" data-testid="editor-comments-planned">
                        "messages.list is not in this role's manifest, so the project thread cannot be read."
                    </p>
                }.into_any(),
                None if ctx.project_thread.get().is_none() => view! {
                    <div class="planned-inline" data-testid="editor-comment-thread-missing" role="note">
                        <strong>"The project card has no open thread yet."</strong>
                        " "
                        "Comments reuse the card's message thread; open it to start the conversation."
                        {ctx.app.has_action("messages.open_thread").then(|| view! {
                            <button
                                class="btn small"
                                data-testid="editor-comment-open-thread"
                                on:click=move |_| ctx.open_thread()
                            >
                                "Open the project thread"
                            </button>
                        })}
                    </div>
                }.into_any(),
                None if ctx.comments.get().is_empty() => view! {
                    <p class="muted" data-testid="editor-comments-empty">
                        "No comment in the project thread yet."
                    </p>
                }.into_any(),
                None => view! {
                    <ul class="editor-comment-list" data-testid="editor-comments">
                        {ctx.comments.get().into_iter().map(|comment| {
                            // The timecode belongs to this timeline only: a note naming another
                            // document is still shown, but it is not a seek target here.
                            let document_id = ctx.timeline.get().map(|state| state.document_id);
                            let ticks = comment.timecode_ticks().filter(|_| {
                                comment
                                    .document_id()
                                    .is_none_or(|id| Some(id) == document_id.as_deref())
                            });
                            let timecode_label = ticks.map(|ticks| {
                                let body = ctx
                                    .timeline
                                    .get()
                                    .map(|state| state.body)
                                    .unwrap_or_default();
                                timecode(&body, ticks)
                            });
                            let short = ticks.map(short_time);
                            view! {
                                <li class="editor-comment-row" data-testid="editor-comment" data-note-id=comment.id.clone()>
                                    {match (ticks, timecode_label) {
                                        (Some(ticks), Some(label)) => view! {
                                            <button
                                                class="btn small mono"
                                                data-testid="editor-comment-timecode"
                                                title=short.unwrap_or_default()
                                                on:click=move |_| ctx.seek_ticks(ticks)
                                            >
                                                {label}
                                            </button>
                                        }.into_any(),
                                        _ => view! {
                                            <span class="muted" data-testid="editor-comment-untimed">"note"</span>
                                        }.into_any(),
                                    }}
                                    <span class="editor-comment-text" data-testid="editor-comment-text">
                                        {comment.body.clone()}
                                    </span>
                                    <span class="muted mono">{comment.created_at.clone()}</span>
                                </li>
                            }
                        }).collect_view()}
                    </ul>
                }.into_any(),
            }}
            <div class="toolbar" role="group" aria-label="Comment composer">
                <textarea
                    class="editor-comment-input"
                    data-testid="editor-comment-input"
                    aria-label="Comment body"
                    rows="2"
                    prop:value=move || ctx.comment_draft.get()
                    disabled=move || !can_post() || ctx.comment_busy.get()
                    on:input=move |event| ctx.comment_draft.set(event_target_value(&event))
                ></textarea>
                <button
                    class="btn primary"
                    data-testid="editor-comment-post"
                    disabled=move || !can_post() || ctx.comment_busy.get()
                    on:click=move |_| ctx.post_comment()
                >
                    "Post at the playhead"
                </button>
                <span class="muted mono" data-testid="editor-comment-at">
                    {move || {
                        let body = ctx.timeline.get().map(|state| state.body).unwrap_or_default();
                        format!("at {}", timecode(&body, ctx.playhead.get()))
                    }}
                </span>
            </div>
            {move || (!ctx.app.has_action("messages.post")).then(|| view! {
                <p class="muted" role="note" data-testid="editor-comment-post-planned">
                    "messages.post is not in this role's manifest, so this role can read the thread but not comment."
                </p>
            })}
        </section>
    }
}
