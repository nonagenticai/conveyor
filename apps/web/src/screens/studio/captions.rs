//! Captions — the Studio pane that turns one stored audio document into per-shot SRT/VTT cues
//! through `media.captions` (#1819 U1) and reads the stored export back.
//!
//! The action stores the export as a document and adds `document` to its output, so the export is
//! a second read: `documents.get`, with `documents.download` for the bytes (a bytes document has
//! no inline body). Cues are never invented on a refusal. No fixture row: an empty list names
//! what would create a document, and the in-flight state is the honest one, not a success.
//!
//! The action is not in every role's manifest; until it is, the pane renders its planned state
//! and names the action it is waiting on.

use leptos::prelude::*;
use serde::Deserialize;
use serde_json::{Value, json};

use crate::api::{ApiError, InvokeOptions, Page};
use crate::components::{Empty, ErrorPanel, Planned};
use crate::state::AppCtx;

/// The shot plan the form prefills: two two-second shots, in order from index 0.
const SHOTS_EXAMPLE: &str = r#"[{"index":0,"duration_ms":2000},{"index":1,"duration_ms":2000}]"#;

/// One document as `documents.list` / `documents.get` returns it.
#[derive(Clone, Debug, Default, Deserialize)]
struct DocumentRow {
    #[serde(default)]
    id: String,
    #[serde(default)]
    title: String,
    #[serde(default)]
    content_type: Option<String>,
    /// The action writes the export as bytes, so its inline body is normally absent.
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
pub fn CaptionsPane() -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    let refresh = RwSignal::new(0_u32);
    let selected = RwSignal::new(String::new());
    let shots = RwSignal::new(SHOTS_EXAMPLE.to_owned());
    let export_format = RwSignal::new("srt".to_owned());
    let busy = RwSignal::new(false);
    let notice = RwSignal::new(Option::<String>::None);
    let caption_id = RwSignal::new(Option::<String>::None);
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

    let caption = LocalResource::new(move || {
        let _tenant = ctx.tenant.get();
        let id = caption_id.get().unwrap_or_default();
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
    let retry_caption = Callback::new(move |_| caption.refetch());

    let run_download = Callback::new(move |_: ()| {
        let Some(id) = caption_id.get_untracked() else {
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
            notice.set(Some("Choose an audio document to caption.".to_owned()));
            return;
        }
        // Parsed locally first: a malformed plan is a notice and never reaches the server.
        let plan: Value = match serde_json::from_str(&shots.get_untracked()) {
            Ok(value) => value,
            Err(error) => {
                notice.set(Some(format!("The shot plan is not JSON: {error}")));
                return;
            }
        };
        if !plan
            .as_array()
            .map(|entries| !entries.is_empty())
            .unwrap_or(false)
        {
            notice.set(Some(
                "The shot plan must be a non-empty array of {\"index\":n,\"duration_ms\":n}."
                    .to_owned(),
            ));
            return;
        }
        let input = json!({
            "document": document,
            "shots": plan,
            "format": export_format.get_untracked(),
        });
        let ctx = ctx;
        busy.set(true);
        notice.set(None);
        download.set(None);
        caption_id.set(None);
        leptos::task::spawn_local(async move {
            let answered = ctx
                .invoke("media.captions", input, InvokeOptions::default())
                .await;
            busy.set(false);
            match answered {
                Ok(invocation) => {
                    let export = invocation
                        .output
                        .get("document")
                        .and_then(|document| document.get("id"))
                        .and_then(Value::as_str);
                    match export {
                        Some(id) => {
                            caption_id.set(Some(id.to_owned()));
                            refresh.update(|count| *count += 1);
                        }
                        None => notice.set(Some(
                            "media.captions returned no stored document.".to_owned(),
                        )),
                    }
                }
                Err(error) => notice.set(Some(error.to_string())),
            }
        });
    });

    view! {
        {move || if !ctx.has_action("media.captions") {
            view! {
                <div data-testid="studio-captions-planned">
                    <Planned
                        title="Captions are not in this role's manifest".to_owned()
                        detail="media.captions is not in this role's manifest (U1, #1819). The form appears when this role is granted the action, not before.".to_owned()
                    />
                </div>
            }.into_any()
        } else if !ctx.has_action("documents.list") {
            view! {
                <section class="panel" data-testid="studio-captions" aria-labelledby="studio-captions-title">
                    <h2 id="studio-captions-title">"Captions"</h2>
                    <p class="muted" role="note" data-testid="studio-captions-no-list">
                        "documents.list is not in this role's manifest, so there is no audio document to caption."
                    </p>
                </section>
            }.into_any()
        } else {
            view! {
                <section class="panel" data-testid="studio-captions" aria-labelledby="studio-captions-title">
                    <div class="panel-head">
                        <div>
                            <h2 id="studio-captions-title">"Captions"</h2>
                            <p class="muted">
                                "Cut a stored audio transcript into a shot plan with media.captions; the SRT/VTT export is stored as a document."
                            </p>
                        </div>
                        <button
                            class="btn small"
                            data-testid="studio-captions-refresh"
                            on:click=move |_| list.refetch()
                        >
                            "Refresh"
                        </button>
                    </div>
                    {move || notice.get().map(|message| view! {
                        <p class="notice" role="alert" data-testid="studio-captions-notice">{message}</p>
                    })}
                    {move || match list.get() {
                        None => view! { <p class="muted">"Reading the documents…"</p> }.into_any(),
                        Some(Err(error)) => view! { <ErrorPanel error=error on_retry=retry/> }.into_any(),
                        Some(Ok(rows)) if rows.is_empty() => view! {
                            <Empty message="No document in this tenant yet. documents.create (or a media action) stores one; captions need a stored audio document to read.".to_owned()/>
                        }.into_any(),
                        Some(Ok(rows)) => {
                            let audio: Vec<DocumentRow> = rows.iter().filter(|row| row.is_audio()).cloned().collect();
                            let shown = if audio.is_empty() { rows } else { audio };
                            view! {
                                <div class="toolbar">
                                    <label class="field">
                                        <span>"Audio document"</span>
                                        <select
                                            data-testid="studio-captions-document"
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
                                    <label class="field">
                                        <span>"Format"</span>
                                        <select
                                            data-testid="studio-captions-format"
                                            disabled=move || busy.get()
                                            on:change=move |event| export_format.set(event_target_value(&event))
                                        >
                                            <option value="srt">"SRT"</option>
                                            <option value="vtt">"VTT"</option>
                                        </select>
                                    </label>
                                </div>
                                <label class="field">
                                    <span>"Shot plan (JSON: index, duration_ms)"</span>
                                    <textarea
                                        class="inp mono"
                                        rows="4"
                                        data-testid="studio-captions-shots"
                                        prop:value=move || shots.get()
                                        on:input=move |event| shots.set(event_target_value(&event))
                                    ></textarea>
                                </label>
                                <button
                                    class="btn"
                                    data-testid="studio-captions-submit"
                                    disabled=move || busy.get()
                                    on:click=move |_| submit.run(())
                                >
                                    {move || if busy.get() { "Extracting…" } else { "Extract captions" }}
                                </button>
                                {move || busy.get().then(|| view! {
                                    <p class="muted" data-testid="studio-captions-busy">
                                        "Extracting… nothing is stored until the action answers."
                                    </p>
                                })}
                            }.into_any()
                        }
                    }}

                    {move || caption_id.get().map(|id| view! {
                        <section class="panel" data-testid="studio-captions-document">
                            <h3>"The stored export"</h3>
                            <p class="muted">"Document " <span class="mono">{id.clone()}</span></p>
                            {move || if !ctx.has_action("documents.get") {
                                view! {
                                    <p class="muted" data-testid="studio-captions-unreadable">
                                        "documents.get is not in this role's manifest, so the export cannot be shown here."
                                    </p>
                                }.into_any()
                            } else {
                                match caption.get() {
                                    None | Some(Ok(None)) => view! { <p class="muted">"Reading the stored export…"</p> }.into_any(),
                                    Some(Err(error)) => view! { <ErrorPanel error=error on_retry=retry_caption/> }.into_any(),
                                    Some(Ok(Some(row))) => {
                                        let title = row.title.clone();
                                        match row.body.clone() {
                                            Some(body) => view! {
                                                <h4>{title}</h4>
                                                <pre class="code" data-testid="studio-captions-text">{body}</pre>
                                            }.into_any(),
                                            None => view! {
                                                <h4>{title}</h4>
                                                <p class="muted">"The stored export is bytes, not an inline body. Save it to read the cues."</p>
                                                <button
                                                    class="btn small"
                                                    data-testid="studio-captions-save"
                                                    on:click=move |_| run_download.run(())
                                                >
                                                    "Save the captions"
                                                </button>
                                                {move || download.get().map(|(content_type, bytes)| view! {
                                                    <p>
                                                        <a
                                                            class="link"
                                                            data-testid="studio-captions-save-link"
                                                            download="captions"
                                                            href=format!("data:{content_type};base64,{bytes}")
                                                        >
                                                            "Download the caption bytes"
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
            }.into_any()
        }}
    }
}
