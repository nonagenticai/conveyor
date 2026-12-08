//! Transcript — the Studio pane that transcribes one stored audio document through
//! `media.transcribe` and reads the result back.
//!
//! The action stores the recognised text as a document and adds `document` to its output, so the
//! text is a second read: `documents.get`. A text output serves its `body`; when there is none the
//! bytes are saved through `documents.download`, never invented. No fixture row: an empty list
//! names what would create a document, and the in-flight state is the honest one, not a success.

use leptos::prelude::*;
use serde::Deserialize;
use serde_json::{Value, json};

use crate::api::{ApiError, InvokeOptions, Page};
use crate::components::{Empty, ErrorPanel, Planned};
use crate::state::AppCtx;

/// One document as `documents.list` / `documents.get` returns it.
#[derive(Clone, Debug, Default, Deserialize)]
struct DocumentRow {
    #[serde(default)]
    id: String,
    #[serde(default)]
    title: String,
    #[serde(default)]
    content_type: Option<String>,
    /// A text output serves its bytes inline; a transcript normally does.
    #[serde(default)]
    body: Option<String>,
}

impl DocumentRow {
    fn is_audio(&self) -> bool {
        self.content_type
            .as_deref()
            .map(|content_type| content_type.starts_with("audio/"))
            .unwrap_or(false)
    }
}

#[component]
pub fn TranscribePane() -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let refresh = RwSignal::new(0_u32);
    let selected = RwSignal::new(String::new());
    let busy = RwSignal::new(false);
    let notice = RwSignal::new(Option::<String>::None);
    let transcript_id = RwSignal::new(Option::<String>::None);
    let download = RwSignal::new(Option::<(String, String)>::None);

    let list = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        let _ = refresh.get();
        let client = ctx.client();
        async move {
            if !ctx.has_action("documents.list") {
                return Ok(Vec::<DocumentRow>::new());
            }
            let invocation = client
                .invoke(
                    "documents.list",
                    json!({ "page": { "limit": 100 } }),
                    InvokeOptions::default(),
                )
                .await?;
            let page: Page<DocumentRow> = serde_json::from_value(invocation.output)
                .map_err(|error| ApiError::Network(format!("documents: {error}")))?;
            Ok(page.items)
        }
    });
    let retry = Callback::new(move |_| list.refetch());

    let transcript = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        let id = transcript_id.get().unwrap_or_default();
        let client = ctx.client();
        async move {
            if id.is_empty() || !ctx.has_action("documents.get") {
                return Ok(None);
            }
            let invocation = client
                .invoke(
                    "documents.get",
                    json!({ "id": id }),
                    InvokeOptions::default(),
                )
                .await?;
            let row: DocumentRow = serde_json::from_value(invocation.output)
                .map_err(|error| ApiError::Network(format!("document: {error}")))?;
            Ok(Some(row))
        }
    });
    let retry_transcript = Callback::new(move |_| transcript.refetch());

    let run_download = Callback::new(move |_: ()| {
        let Some(id) = transcript_id.get_untracked() else {
            return;
        };
        let ctx = ctx;
        leptos::task::spawn_local(async move {
            match ctx
                .invoke(
                    "documents.download",
                    json!({ "id": id }),
                    InvokeOptions::default(),
                )
                .await
            {
                Ok(invocation) => {
                    let content_type = invocation
                        .output
                        .get("content_type")
                        .and_then(Value::as_str)
                        .unwrap_or("application/octet-stream")
                        .to_owned();
                    let bytes = invocation
                        .output
                        .get("content_base64")
                        .and_then(Value::as_str)
                        .unwrap_or_default()
                        .to_owned();
                    download.set(Some((content_type, bytes)));
                }
                Err(error) => notice.set(Some(error.to_string())),
            }
        });
    });

    let submit = Callback::new(move |_: ()| {
        let document = selected.get_untracked();
        if document.is_empty() {
            notice.set(Some("Choose an audio document to transcribe.".to_owned()));
            return;
        }
        let ctx = ctx;
        busy.set(true);
        notice.set(None);
        download.set(None);
        transcript_id.set(None);
        leptos::task::spawn_local(async move {
            let answered = ctx
                .invoke(
                    "media.transcribe",
                    json!({ "document": document }),
                    InvokeOptions::default(),
                )
                .await;
            busy.set(false);
            match answered {
                Ok(invocation) => {
                    let transcript = invocation
                        .output
                        .get("document")
                        .and_then(|document| document.get("id"))
                        .and_then(Value::as_str);
                    match transcript {
                        Some(id) => {
                            transcript_id.set(Some(id.to_owned()));
                            refresh.update(|count| *count += 1);
                        }
                        None => notice.set(Some(
                            "media.transcribe returned no stored document.".to_owned(),
                        )),
                    }
                }
                Err(error) => notice.set(Some(error.to_string())),
            }
        });
    });

    view! {
        <section class="panel" data-testid="studio-transcribe" aria-labelledby="studio-transcribe-title">
            <div class="panel-head">
                <div>
                    <h2 id="studio-transcribe-title">"Transcript"</h2>
                    <p class="muted">
                        "Transcribe a stored audio document with media.transcribe; the text is stored as a document."
                    </p>
                </div>
                <button
                    class="btn small"
                    data-testid="studio-transcribe-refresh"
                    on:click=move |_| list.refetch()
                >
                    "Refresh"
                </button>
            </div>
            {move || notice.get().map(|message| view! {
                <p class="notice" role="alert" data-testid="studio-transcribe-notice">{message}</p>
            })}
            {move || if !ctx.has_action("media.transcribe") {
                view! {
                    <div data-testid="studio-transcribe-planned">
                        <Planned
                            title="Transcription is planned".to_owned()
                            detail="media.transcribe is not in this role's manifest. This pane appears when the action lands, not before.".to_owned()
                        />
                    </div>
                }.into_any()
            } else if !ctx.has_action("documents.list") {
                view! {
                    <p class="muted" role="note" data-testid="studio-transcribe-no-list">
                        "documents.list is not in this role's manifest, so there is no document to choose."
                    </p>
                }.into_any()
            } else {
                view! {
                    {move || match list.get() {
                        None => view! { <p class="muted">"Reading the documents…"</p> }.into_any(),
                        Some(Err(error)) => view! { <ErrorPanel error=error on_retry=retry/> }.into_any(),
                        Some(Ok(rows)) if rows.is_empty() => view! {
                            <Empty message="No document in this tenant yet. documents.create (or a media action) stores one; a transcript needs a stored audio document to read.".to_owned()/>
                        }.into_any(),
                        Some(Ok(rows)) => {
                            let audio: Vec<DocumentRow> = rows.iter().filter(|row| row.is_audio()).cloned().collect();
                            let shown = if audio.is_empty() { rows } else { audio };
                            view! {
                                <div class="toolbar">
                                    <label class="field">
                                        <span>"Audio document"</span>
                                        <select
                                            data-testid="studio-transcribe-document"
                                            disabled=move || busy.get()
                                            on:change=move |event| selected.set(event_target_value(&event))
                                        >
                                            <option value="">"Choose a stored document…"</option>
                                            {shown.into_iter().map(|row| {
                                                let label = match row.content_type.as_deref() {
                                                    Some(content_type) if !content_type.is_empty() => {
                                                        format!("{} ({content_type})", row.title)
                                                    }
                                                    _ => row.title.clone(),
                                                };
                                                view! { <option value=row.id.clone()>{label}</option> }
                                            }).collect_view()}
                                        </select>
                                    </label>
                                    <button
                                        class="btn"
                                        data-testid="studio-transcribe-submit"
                                        disabled=move || busy.get()
                                        on:click=move |_| submit.run(())
                                    >
                                        {move || if busy.get() { "Transcribing…" } else { "Transcribe" }}
                                    </button>
                                </div>
                                {move || busy.get().then(|| view! {
                                    <p class="muted" data-testid="studio-transcribe-busy">
                                        "Transcribing… the document is unchanged until the action answers."
                                    </p>
                                })}
                            }.into_any()
                        }
                    }}
                }.into_any()
            }}

            {move || transcript_id.get().map(|id| view! {
                <section class="panel" data-testid="studio-transcript">
                    <h3>"The stored transcript"</h3>
                    <p class="muted">"Document " <span class="mono">{id.clone()}</span></p>
                    {move || if !ctx.has_action("documents.get") {
                        view! {
                            <p class="muted" data-testid="studio-transcript-unreadable">
                                "documents.get is not in this role's manifest, so the transcript text cannot be shown here."
                            </p>
                        }.into_any()
                    } else {
                        match transcript.get() {
                            None | Some(Ok(None)) => view! { <p class="muted">"Reading the transcript…"</p> }.into_any(),
                            Some(Err(error)) => view! { <ErrorPanel error=error on_retry=retry_transcript/> }.into_any(),
                            Some(Ok(Some(row))) => {
                                let title = row.title.clone();
                                match row.body.clone() {
                                    Some(body) => view! {
                                        <h4>{title}</h4>
                                        <pre class="code" data-testid="studio-transcript-text">{body}</pre>
                                    }.into_any(),
                                    None => view! {
                                        <h4>{title}</h4>
                                        <p class="muted">"The stored transcript carries no inline body. Save the bytes to read it."</p>
                                        <button
                                            class="btn small"
                                            data-testid="studio-transcribe-download"
                                            on:click=move |_| run_download.run(())
                                        >
                                            "Save the transcript"
                                        </button>
                                        {move || download.get().map(|(content_type, bytes)| view! {
                                            <p>
                                                <a
                                                    class="link"
                                                    data-testid="studio-transcript-save-link"
                                                    download="transcript"
                                                    href=format!("data:{content_type};base64,{bytes}")
                                                >
                                                    "Download the transcript bytes"
                                                </a>
                                            </p>
                                        })}
                                    }.into_any(),
                                }
                            }
                        }
                    }}
                </section>
            })}
        </section>
    }
}
