//! B04.1 / B04.2 — merge dedupes with deterministic ids and surfaces conflicts.
//!
//! Verify: B04.1 `verify_merge_dedupes_and_is_idempotent`,
//! B04.2 `verify_conflict_is_surfaced` (`cargo nextest run -p conveyor-blog --test merge`).

mod common;

use conveyor_blog::{Dossier, Meta, Source, SourceClaim, merge};

fn meta(slug: &str) -> Option<Meta> {
    Some(Meta {
        slug: slug.to_owned(),
        ..Meta::default()
    })
}

fn claim(text: &str, quote: Option<&str>) -> SourceClaim {
    SourceClaim {
        text: text.to_owned(),
        chapters: "ch. 8".to_owned(),
        pages: "pp. 66–67".to_owned(),
        quote: quote.map(str::to_owned),
        page: quote.map(|_| 66),
    }
}

fn document(slug: &str, claim: SourceClaim) -> Dossier {
    Dossier {
        meta: meta(slug),
        source: vec![Source {
            id: "goldratt-goal".to_owned(),
            claim: vec![claim],
        }],
        ..Dossier::default()
    }
}

/// @verify=B04.1
#[test]
fn verify_merge_dedupes_and_is_idempotent() {
    let quote = "Through sales—not production";
    let first = document(
        "b04-merge",
        claim("Throughput is generated through sales.", Some(quote)),
    );
    let second = document(
        "b04-merge",
        claim("Throughput is generated through sales.", Some(quote)),
    );

    let merged = merge(&[first.clone(), second.clone()]);

    // One claim for the shared key; the duplicate is counted, not silently lost.
    assert_eq!(merged.stats.claims, 1, "the duplicate claim is dropped");
    assert_eq!(merged.stats.dropped, 1, "the dropped row is counted");
    assert!(
        merged.conflicts.is_empty(),
        "identical rows are not a conflict"
    );
    assert_eq!(merged.claims.len(), 1);

    // Every claim carries a deterministic `c` + 12 hex id.
    let id = &merged.claims[0].stable_id;
    assert_eq!(id.len(), 13, "stable id is c + 12 hex: {id}");
    assert!(id.starts_with('c'), "stable id starts with c: {id}");
    assert!(
        id[1..]
            .chars()
            .all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase()),
        "stable id suffix is lowercase hex: {id}"
    );

    // Merging the same inputs again is byte-identical, with the same sha256 and id.
    let again = merge(&[first, second]);
    assert_eq!(again.toml, merged.toml, "re-merge is byte-identical");
    assert_eq!(again.sha256, merged.sha256, "re-merge has the same sha256");
    assert_eq!(
        again.document_id, merged.document_id,
        "re-merge has the same id"
    );
}

/// @verify=B04.2
#[test]
fn verify_conflict_is_surfaced() {
    let quote = "Through sales—not production";
    let first = document(
        "b04-conflict",
        claim("The first reading of the passage.", Some(quote)),
    );
    let second = document(
        "b04-conflict",
        claim("A different reading of the same passage.", Some(quote)),
    );

    let merged = merge(&[first, second]);

    assert_eq!(merged.stats.claims, 1, "the key keeps one claim");
    assert_eq!(merged.stats.dropped, 1, "the duplicate is dropped");

    // The key is listed with both values; nothing is dropped without appearing here.
    assert_eq!(merged.conflicts.len(), 1, "one conflict");
    let conflict = &merged.conflicts[0];
    assert_eq!(conflict.field, "text");
    assert_eq!(
        conflict.values,
        vec![
            "The first reading of the passage.".to_owned(),
            "A different reading of the same passage.".to_owned(),
        ],
        "both values are recorded"
    );
    assert!(
        conflict
            .values
            .contains(&"A different reading of the same passage.".to_owned()),
        "the dropped claim appears in the conflict"
    );
}
