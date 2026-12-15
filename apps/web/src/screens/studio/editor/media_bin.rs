//! MediaBin — the project's media documents (§7.1).
//!
//! The bin read is `studio.project_get.media` (the W1 pointer), which the W3 import
//! (`studio.media_import`) and generation (`studio.media_generate`) actions fill through
//! `studio.media_list`'s same media documents; this panel renders what the project read returns.

use leptos::prelude::*;

use super::ctx::EditorCtx;
use super::model::short_hash;

#[component]
pub fn MediaBin() -> impl IntoView {
    let ctx = expect_context::<EditorCtx>();
    view! {
        <section class="panel" data-testid="editor-media-bin" aria-labelledby="editor-media-title">
            <h2 id="editor-media-title">"Media bin"</h2>
            <p class="muted">
                "The project's media documents. A clip references one by id and exact content hash."
            </p>
            {move || match ctx.project.get() {
                None => view! { <p class="muted">"Reading the bin…"</p> }.into_any(),
                Some(project) if project.media.is_empty() => view! {
                    <p class="muted" data-testid="editor-media-empty">
                        "The bin is empty. studio.media_import imports a stored document, a web URL or a generated still."
                    </p>
                }.into_any(),
                Some(project) => view! {
                    <ul class="editor-media-list" data-testid="editor-media-list">
                        {project.media.into_iter().map(|media| view! {
                            <li
                                class="editor-media-row"
                                data-testid="editor-media-row"
                                data-document-id=media.document_id.clone()
                            >
                                <div class="editor-media-title">{media.title.clone()}</div>
                                <div class="mono muted">
                                    "id " {media.document_id.clone()} " · role " {media.role.clone()}
                                </div>
                                <div class="mono muted">
                                    "sha256 " {short_hash(media.content_hash.as_ref())}
                                    " · v" {media.version}
                                </div>
                            </li>
                        }).collect_view()}
                    </ul>
                }.into_any(),
            }}
        </section>
    }
}
