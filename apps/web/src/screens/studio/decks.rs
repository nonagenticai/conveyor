//! Decks — the deck model rendered to pptx, pdf or png through `decks.render`, inline as base64
//! beside its media type, bytes, page count and SHA-256. A PDF previews in an iframe; every
//! format offers a download. A `png` render is the server's shape — a ZIP of one PNG per slide —
//! so it downloads rather than inlining an image. A render past the 256 KiB inline cap retries
//! in document mode (`as: "document"`) and offers a save link read through `documents.download`.
//! The example deck seeds the editor only.

use leptos::prelude::*;
use serde::Deserialize;
use serde_json::json;

use crate::api::{ApiError, InvokeOptions};
use crate::components::Planned;
use crate::decks_client::{download_input, over_inline_cap, render_file_name, render_input};
use crate::state::AppCtx;

/// One rendered artefact, as `decks.render` returns it.
#[derive(Clone, Debug, Default, Deserialize)]
struct DeckRenderOut {
    #[serde(default)]
    format: String,
    #[serde(default)]
    media_type: String,
    #[serde(default)]
    bytes: u64,
    #[serde(default)]
    sha256: String,
    #[serde(default)]
    pages: u64,
    #[serde(default)]
    base64: String,
    #[serde(default)]
    document_id: Option<String>,
}

/// One example deck for the editor: a title slide and one bullets slide.
fn example_json() -> String {
    let deck = json!({
        "title": "Quarterly review",
        "slides": [
            {
                "layout": "title",
                "title": "Quarterly review",
                "subtitle": "An example deck for the editor"
            },
            {
                "layout": "bullets",
                "title": "What shipped",
                "bullets": ["The deck model", "The render action", "This pane"]
            }
        ]
    });
    serde_json::to_string_pretty(&deck).unwrap_or_default()
}

/// A refusal's text; a 422's field errors are carried verbatim, not flattened to one line.
fn error_text(error: &ApiError) -> String {
    match error {
        ApiError::Invalid { detail, errors } if !errors.is_empty() => {
            let fields: Vec<String> = errors
                .iter()
                .map(|e| format!("{}: {} [{}]", e.field, e.detail, e.code))
                .collect();
            format!("{detail} · {}", fields.join(" · "))
        }
        other => other.to_string(),
    }
}

#[component]
pub fn DecksPane() -> impl IntoView {
    let ctx = expect_context::<AppCtx>();
    if !ctx.has_action("decks.render") {
        return view! {
            <Planned
                title="Decks is planned".to_owned()
                detail="decks.render is not in this role's manifest; the pane appears when the deck render action is granted.".to_owned()
            />
        }
        .into_any();
    }

    let deck_json = RwSignal::new(example_json());
    let format = RwSignal::new("pdf".to_owned());
    let notice = RwSignal::new(Option::<String>::None);
    let result = RwSignal::new(Option::<DeckRenderOut>::None);
    let saved_document = RwSignal::new(Option::<(String, String)>::None);

    let load_example = move |_event: web_sys::MouseEvent| {
        deck_json.set(example_json());
        notice.set(None);
        result.set(None);
        saved_document.set(None);
    };

    let submit = move |_event: web_sys::MouseEvent| {
        let text = deck_json.get();
        // Parsed locally first: a malformed deck is a notice and never reaches the server.
        let deck = match serde_json::from_str::<serde_json::Value>(&text) {
            Ok(deck) => deck,
            Err(error) => {
                notice.set(Some(format!("The deck is not JSON: {error}")));
                return;
            }
        };
        let format = format.get();
        notice.set(None);
        result.set(None);
        saved_document.set(None);
        leptos::task::spawn_local(async move {
            let first = ctx
                .invoke(
                    "decks.render",
                    render_input(deck.clone(), &format, false),
                    InvokeOptions::default(),
                )
                .await;
            // An artefact past the 256 KiB inline cap answers 422 `too_large`; retry once in
            // document mode so the render is stored and downloadable instead of lost.
            let invocation = match first {
                Err(ApiError::Invalid { detail, errors }) => {
                    let codes: Vec<(String, String)> = errors
                        .iter()
                        .map(|error| (error.field.clone(), error.code.clone()))
                        .collect();
                    if over_inline_cap(&codes) {
                        notice.set(Some(
                            "The render crossed the 256 KiB inline cap; storing it as a document."
                                .to_owned(),
                        ));
                        ctx.invoke(
                            "decks.render",
                            render_input(deck, &format, true),
                            InvokeOptions::default(),
                        )
                        .await
                    } else {
                        Err(ApiError::Invalid { detail, errors })
                    }
                }
                other => other,
            };
            match invocation {
                Ok(invocation) => {
                    match serde_json::from_value::<DeckRenderOut>(invocation.output) {
                        Ok(out)
                            if out.base64.is_empty()
                                && out.document_id.as_deref().is_some_and(|id| !id.is_empty()) =>
                        {
                            notice.set(Some(format!(
                                "Rendered {} — {} page(s), {} bytes; stored as document {}.",
                                out.format,
                                out.pages,
                                out.bytes,
                                out.document_id.as_deref().unwrap_or_default()
                            )));
                            result.set(Some(out));
                        }
                        Ok(out) if out.base64.is_empty() => {
                            notice.set(Some("decks.render returned no base64 bytes or document id; there is nothing to preview or download.".to_owned()));
                            result.set(Some(out));
                        }
                        Ok(out) => {
                            notice.set(Some(format!(
                                "Rendered {} — {} page(s), {} bytes.",
                                out.format, out.pages, out.bytes
                            )));
                            result.set(Some(out));
                        }
                        Err(error) => notice.set(Some(format!(
                            "decks.render's output is not DeckRenderOut: {error}"
                        ))),
                    }
                }
                Err(error) => notice.set(Some(format!(
                    "decks.render refused: {}",
                    error_text(&error)
                ))),
            }
        });
    };

    // A document-mode render carries no inline bytes; the save link reads them back through
    // `documents.download`, which carries the bearer in memory (ADR 0001).
    let fetch_saved = Callback::new(move |_: ()| {
        let Some(id) = result
            .get_untracked()
            .and_then(|out| out.document_id)
            .filter(|id| !id.is_empty())
        else {
            return;
        };
        let ctx = ctx;
        saved_document.set(None);
        leptos::task::spawn_local(async move {
            match ctx
                .invoke(
                    "documents.download",
                    download_input(&id),
                    InvokeOptions::default(),
                )
                .await
            {
                Ok(invocation) => {
                    let content_type = invocation
                        .output
                        .get("content_type")
                        .and_then(serde_json::Value::as_str)
                        .unwrap_or("application/octet-stream")
                        .to_owned();
                    let bytes = invocation
                        .output
                        .get("content_base64")
                        .and_then(serde_json::Value::as_str)
                        .unwrap_or_default()
                        .to_owned();
                    saved_document.set(Some((content_type, bytes)));
                }
                Err(error) => notice.set(Some(format!(
                    "documents.download refused: {}",
                    error_text(&error)
                ))),
            }
        });
    });

    view! {
        <section class="screen" aria-labelledby="studio-decks-title">
            <header class="screen-head">
                <div>
                    <h1 id="studio-decks-title">"Decks"</h1>
                    <p class="muted">
                        "a deck model rendered to pptx, pdf or png by decks.render; the artefact comes back inline with its hash, so the pane previews a PDF and offers every format for download. A render past the 256 KiB inline cap is stored as a document and saved through documents.download."
                    </p>
                </div>
                <div class="filterbar">
                    <button class="btn small" data-testid="studio-decks-example" on:click=load_example>"Load example"</button>
                </div>
            </header>
            <label class="field">
                <span>"Deck model (JSON: a title and `slides` tagged by `layout`)"</span>
                <textarea
                    class="inp" rows="12" aria-label="Deck JSON" data-testid="studio-decks-json"
                    prop:value=move || deck_json.get()
                    on:input=move |event| deck_json.set(event_target_value(&event))
                ></textarea>
            </label>
            <div class="filterbar">
                <label class="filter"><span>"Format"</span>
                    <select
                        class="inp" aria-label="Deck format" data-testid="studio-decks-format"
                        prop:value=move || format.get()
                        on:change=move |event| format.set(event_target_value(&event))
                    >
                        <option value="pptx">"pptx"</option>
                        <option value="pdf">"pdf"</option>
                        <option value="png">"png"</option>
                    </select>
                </label>
                <button class="btn primary" data-testid="studio-decks-submit" on:click=submit>"Render the deck"</button>
            </div>
            <p class="muted">
                "A deck is at most 100 slides and 1000 characters per text field; a png render is a ZIP of one PNG per slide. The example is a seed for the editor, not a rendered result."
            </p>
            {move || notice.get().map(|message| view! {
                <p class="notice" role="alert" data-testid="studio-decks-notice">{message}</p>
            })}
            {move || result.get().map(|out| {
                let has_bytes = !out.base64.is_empty();
                let document_id = out.document_id.clone().filter(|id| !id.is_empty());
                let has_document = document_id.is_some();
                let document_id_text = document_id.unwrap_or_default();
                let data_uri = format!("data:{};base64,{}", out.media_type, out.base64);
                let name = render_file_name(&out.format);
                let save_name = name.clone();
                let preview_pdf = has_bytes && out.media_type == "application/pdf";
                view! {
                    <section class="panel" data-testid="studio-decks-result" style="margin-top:12px">
                        <div class="ph">
                            <span>"Rendered artefact"</span>
                            <span class="muted">{out.media_type.clone()}</span>
                        </div>
                        <dl class="kv">
                            <dt>"Format"</dt><dd class="mono" data-testid="studio-decks-format-out">{out.format.clone()}</dd>
                            <dt>"Pages"</dt><dd data-testid="studio-decks-pages">{out.pages.to_string()}</dd>
                            <dt>"Bytes"</dt><dd data-testid="studio-decks-bytes">{out.bytes.to_string()}</dd>
                            <dt>"SHA-256"</dt><dd class="mono" data-testid="studio-decks-sha256">{out.sha256.clone()}</dd>
                        </dl>
                        {if has_bytes {
                            view! {
                                {preview_pdf.then(|| view! {
                                    <iframe
                                        data-testid="studio-decks-preview" title="Deck preview"
                                        src=data_uri.clone() style="width:100%;height:600px;"
                                    ></iframe>
                                })}
                                <p class="artifact">
                                    <a class="link" data-testid="studio-decks-download" href=data_uri.clone() download=name.clone()>
                                        {format!("Download {name}")}
                                    </a>
                                </p>
                            }.into_any()
                        } else if has_document {
                            view! {
                                <p class="notice" role="note" data-testid="studio-decks-document">
                                    "The render is stored as document "
                                    <span class="mono">{document_id_text.clone()}</span>
                                </p>
                                <p class="artifact">
                                    <button
                                        class="btn small"
                                        data-testid="studio-decks-save"
                                        on:click=move |_| fetch_saved.run(())
                                    >
                                        "Save the rendered deck"
                                    </button>
                                </p>
                                {move || saved_document.get().map(|(content_type, bytes)| {
                                    let href = format!("data:{content_type};base64,{bytes}");
                                    let download_name = save_name.clone();
                                    view! {
                                        <p>
                                            <a
                                                class="link"
                                                data-testid="studio-decks-save-link"
                                                href=href
                                                download=download_name
                                            >
                                                {format!("Download {save_name}")}
                                            </a>
                                        </p>
                                    }
                                })}
                            }.into_any()
                        } else {
                            view! {
                                <p class="notice" role="alert" data-testid="studio-decks-no-bytes">
                                    "The response carried no base64 bytes or document id, so there is nothing to preview or download."
                                </p>
                            }.into_any()
                        }}
                    </section>
                }
            })}
        </section>
    }
    .into_any()
}
