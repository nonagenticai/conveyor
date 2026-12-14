//! Acceptance tests for the delivery manifest (issue #1725, S9).

use conveyor_produce::deliver::{Entry, Manifest, SCHEMA, body_json, build};

/// `sha256("")`: the source hash of a manifest with no entries.
const EMPTY_SHA256: &str = "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855";

fn created_at() -> String {
    "2026-12-07T12:00:00Z".to_owned()
}

fn entry(document_id: &str, content_hash: Option<&str>) -> Entry {
    Entry {
        document_id: document_id.to_owned(),
        title: format!("Document {document_id}"),
        kind: "output".to_owned(),
        category: Some("delivery".to_owned()),
        content_type: Some("text/html".to_owned()),
        size_bytes: Some(2048),
        content_hash: content_hash.map(str::to_owned),
        status: "published".to_owned(),
    }
}

#[test]
fn schema_is_the_delivery_contract() {
    let manifest = build(None, None, created_at(), Vec::new());
    assert_eq!(SCHEMA, "conveyor.delivery/1");
    assert_eq!(manifest.schema, SCHEMA);
}

/// @verify=P6.3.2 — the manifest binds its entries and their source hash in input order; the
/// action's refusal of a missing or inactive document is exercised end to end by P6.4.1.
#[test]
fn entries_keep_their_input_order() {
    let manifest = build(
        Some("Release".to_owned()),
        None,
        created_at(),
        vec![entry("doc-b", Some("h2")), entry("doc-a", Some("h1"))],
    );
    let ids: Vec<&str> = manifest
        .entries
        .iter()
        .map(|entry| entry.document_id.as_str())
        .collect();
    assert_eq!(ids, vec!["doc-b", "doc-a"]);
    assert_eq!(manifest.title.as_deref(), Some("Release"));
    assert_eq!(manifest.notes, None);
    assert_eq!(manifest.created_at, created_at());
}

#[test]
fn source_hash_is_sha256_hex_of_the_entries() {
    let manifest = build(
        None,
        None,
        created_at(),
        vec![entry("doc-a", Some("h1")), entry("doc-b", None)],
    );
    assert_eq!(manifest.source_hash.len(), 64);
    assert!(
        manifest
            .source_hash
            .chars()
            .all(|character| character.is_ascii_hexdigit())
    );
    assert_eq!(
        build(None, None, created_at(), Vec::new()).source_hash,
        EMPTY_SHA256
    );
}

#[test]
fn source_hash_changes_with_the_entries() {
    let base = build(
        None,
        None,
        created_at(),
        vec![entry("doc-a", Some("h1")), entry("doc-b", Some("h2"))],
    );
    let changed_hash = build(
        None,
        None,
        created_at(),
        vec![entry("doc-a", Some("h1")), entry("doc-b", Some("h3"))],
    );
    let removed = build(None, None, created_at(), vec![entry("doc-a", Some("h1"))]);
    let added = build(
        None,
        None,
        created_at(),
        vec![
            entry("doc-a", Some("h1")),
            entry("doc-b", Some("h2")),
            entry("doc-c", None),
        ],
    );
    let reordered = build(
        None,
        None,
        created_at(),
        vec![entry("doc-b", Some("h2")), entry("doc-a", Some("h1"))],
    );
    for other in [&changed_hash, &removed, &added, &reordered] {
        assert_ne!(other.source_hash, base.source_hash);
    }
}

#[test]
fn source_hash_ignores_manifest_metadata() {
    let entries = vec![entry("doc-a", Some("h1"))];
    let one = build(
        Some("One".to_owned()),
        Some("first".to_owned()),
        "2026-12-07T00:00:00Z".to_owned(),
        entries.clone(),
    );
    let two = build(
        Some("Two".to_owned()),
        None,
        "2030-01-01T00:00:00Z".to_owned(),
        entries,
    );
    assert_eq!(one.source_hash, two.source_hash);
}

#[test]
fn absent_content_hash_equals_empty_content_hash() {
    let absent = build(None, None, created_at(), vec![entry("doc-a", None)]);
    let empty = build(None, None, created_at(), vec![entry("doc-a", Some(""))]);
    assert_eq!(absent.source_hash, empty.source_hash);
}

#[test]
fn body_json_is_deterministic() {
    let manifest = build(
        Some("Release".to_owned()),
        Some("notes".to_owned()),
        created_at(),
        vec![entry("doc-a", Some("h1"))],
    );
    let body = body_json(&manifest);
    assert_eq!(body, body_json(&manifest));
    assert!(body.starts_with("{\"schema\":\"conveyor.delivery/1\""));
}

#[test]
fn body_json_follows_the_canonical_field_order() {
    let manifest = build(
        Some("Release".to_owned()),
        Some("notes".to_owned()),
        created_at(),
        vec![entry("doc-a", Some("h1"))],
    );
    let body = body_json(&manifest);
    let positions: Vec<usize> = [
        "\"schema\"",
        "\"title\"",
        "\"notes\"",
        "\"created_at\"",
        "\"entries\"",
        "\"source_hash\"",
    ]
    .iter()
    .map(|field| body.find(field).unwrap())
    .collect();
    assert!(
        positions.windows(2).all(|pair| pair[0] < pair[1]),
        "canonical field order violated: {body}"
    );
}

#[test]
fn body_json_round_trips() {
    let manifest = build(
        Some("Release".to_owned()),
        None,
        created_at(),
        vec![entry("doc-a", Some("h1")), entry("doc-b", None)],
    );
    let parsed: Manifest = serde_json::from_str(&body_json(&manifest)).unwrap();
    assert_eq!(parsed, manifest);
}
