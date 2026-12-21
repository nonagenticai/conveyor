//! Pure request and download helpers for the studio Decks pane.
//!
//! This module carries no DOM and no client: it compiles on the host target too, so the render
//! request, inline-cap retry and download-link logic is exercised without a browser
//! (`apps/web/tests/decks_client.rs`). `screens/studio/decks.rs` renders the controls and calls
//! these helpers.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]

use serde_json::{Value, json};

/// Build one `decks.render` invocation input.
///
/// Inline is the default; `as_document` adds the closed `as: "document"` destination so an
/// artefact past the 256 KiB inline cap is stored and returned by document id instead.
pub fn render_input(deck: Value, format: &str, as_document: bool) -> Value {
    let mut input = json!({ "deck": deck, "format": format });
    if as_document && let Some(map) = input.as_object_mut() {
        map.insert("as".to_owned(), json!("document"));
    }
    input
}

/// True when the server's field errors say the inline artefact crossed the inline cap.
pub fn over_inline_cap(errors: &[(String, String)]) -> bool {
    errors.iter().any(|(_, code)| code == "too_large")
}

/// The download's file name; a `png` render is a ZIP of PNGs, so its extension says so, and the
/// Office theme/template formats keep their own extension.
pub fn render_file_name(format: &str) -> String {
    match format {
        "pptx" => "deck.pptx".to_owned(),
        "pdf" => "deck.pdf".to_owned(),
        "thmx" => "deck.thmx".to_owned(),
        "potx" => "deck.potx".to_owned(),
        _ => "deck.zip".to_owned(),
    }
}

/// The `documents.download` input that reads one stored render back.
pub fn download_input(document_id: &str) -> Value {
    json!({ "id": document_id })
}
