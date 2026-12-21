//! The Decks pane's host-testable request/retry and download helpers, exercised through the
//! same functions the wasm screen calls.

use conveyor_web::decks_client::{download_input, over_inline_cap, render_file_name, render_input};
use serde_json::json;

#[test]
fn inline_render_input_keeps_the_closed_default_shape() {
    let deck = json!({"title": "D", "slides": []});
    let input = render_input(deck.clone(), "pdf", false);
    assert_eq!(input, json!({"deck": deck, "format": "pdf"}));
    assert!(input.get("as").is_none(), "inline omits the destination");
}

#[test]
fn document_render_input_adds_the_document_destination() {
    let deck = json!({"title": "D", "slides": []});
    let input = render_input(deck.clone(), "pptx", true);
    assert_eq!(
        input,
        json!({"deck": deck, "format": "pptx", "as": "document"})
    );
}

#[test]
fn only_a_too_large_field_error_retries_as_a_document() {
    let too_large = vec![("deck".to_owned(), "too_large".to_owned())];
    assert!(over_inline_cap(&too_large));
    let other = vec![
        ("deck".to_owned(), "empty_deck".to_owned()),
        ("format".to_owned(), "invalid_value".to_owned()),
    ];
    assert!(!over_inline_cap(&other));
    assert!(!over_inline_cap(&[]));
}

#[test]
fn rendered_download_names_carry_the_format_extension() {
    assert_eq!(render_file_name("pptx"), "deck.pptx");
    assert_eq!(render_file_name("pdf"), "deck.pdf");
    assert_eq!(render_file_name("png"), "deck.zip");
    assert_eq!(render_file_name("thmx"), "deck.thmx");
    assert_eq!(render_file_name("potx"), "deck.potx");
}

#[test]
fn saved_document_download_names_the_document_id() {
    assert_eq!(
        download_input("0190a2f4-0000-7000-8000-000000000001"),
        json!({"id": "0190a2f4-0000-7000-8000-000000000001"})
    );
}
