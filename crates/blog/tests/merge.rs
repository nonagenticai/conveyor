//! B04.1 and B04.2 — merge dedupes, assigns deterministic ids, and surfaces a conflict.

use conveyor_blog::Dossier;
use conveyor_blog::merge::merge;

const DOC: &str = r#"
[meta]
slug = "the-goal-is-throughput"
title = "The goal is throughput"

[[source]]
id = "goldratt-goal"

[[source.claim]]
text = "The goal of a plant is throughput, not local efficiency."
chapters = "ch. 12"
pages = "pp. 128-131"
quote = "an hour lost at the bottleneck is an hour lost for the entire system"
page = 130
"#;

const DOC_OTHER_TEXT: &str = r#"
[meta]
slug = "the-goal-is-throughput"
title = "The goal is throughput"

[[source]]
id = "goldratt-goal"

[[source.claim]]
text = "Local efficiency is the goal a plant should optimise for."
chapters = "ch. 12"
pages = "pp. 128-131"
quote = "an hour lost at the bottleneck is an hour lost for the entire system"
page = 130
"#;

/// @verify=B04.1 — merge dedupes evidence and assigns deterministic stable ids.
#[test]
fn verify_merge_dedupes_and_is_idempotent() {
    let a = Dossier::parse_toml(DOC).expect("fixture parses");
    let b = Dossier::parse_toml(DOC).expect("fixture parses");
    let out = merge(&[a, b]);

    assert_eq!(out.stats.claims, 1, "the duplicate key yields one claim");
    assert_eq!(out.stats.dropped, 1, "the duplicate is counted as dropped");
    assert!(out.conflicts.is_empty(), "identical text is not a conflict");

    let (_, claim) = out.dossier.claims().next().expect("one claim");
    let id = claim
        .stable_id
        .as_deref()
        .expect("merge assigns a stable id");
    assert!(id.starts_with('c'), "ids are prefixed c: {id}");
    assert_eq!(id.len(), 13, "c + 12 hex: {id}");

    let first = out.dossier.to_toml().expect("renders");
    let first_sha = out.dossier.sha256().expect("hashes");
    let reparsed = Dossier::parse_toml(&first).expect("the merged dossier re-parses");
    let again = merge(&[reparsed]);
    assert_eq!(
        again.dossier.to_toml().expect("renders"),
        first,
        "merging the merged dossier is byte-identical"
    );
    assert_eq!(
        again.dossier.sha256().expect("hashes"),
        first_sha,
        "and the sha256 is unchanged"
    );
}

/// @verify=B04.2 — merge surfaces a conflict instead of silently choosing.
#[test]
fn verify_conflict_is_surfaced() {
    let a = Dossier::parse_toml(DOC).expect("fixture parses");
    let b = Dossier::parse_toml(DOC_OTHER_TEXT).expect("fixture parses");
    let out = merge(&[a, b]);

    assert_eq!(out.stats.claims, 1, "the first occurrence wins");
    assert_eq!(out.conflicts.len(), 1, "the disagreement is surfaced");
    let conflict = &out.conflicts[0];
    assert_eq!(conflict.field, "text");
    assert!(
        conflict
            .values
            .iter()
            .any(|value| value.contains("throughput")),
        "the kept value is listed: {:?}",
        conflict.values
    );
    assert!(
        conflict
            .values
            .iter()
            .any(|value| value.contains("Local efficiency")),
        "the refused value is listed: {:?}",
        conflict.values
    );
    let kept = out.dossier.claims().next().expect("one claim").1;
    assert!(
        kept.text.contains("throughput"),
        "the dossier keeps the first"
    );
    assert_eq!(out.stats.dropped, 1, "nothing vanishes without a count");
}

const URL_DOC: &str = r#"
[meta]
slug = "secondary-url"
title = "Secondary url"

[[source]]
id = "msp-5"
kind = "secondary"
url = "https://example.test/captured"

[[source.claim]]
text = "A claim read second-hand."
sections = "§ 4"
url = "https://example.test/captured"

[[source.claim]]
text = "Another claim."
chapters = "ch. 4"
pages = "pp. 61–74"
"#;

/// `@verify=B04.1` — a secondary claim's captured `url` round-trips through the dossier TOML,
/// merge and export, and an absent url is omitted rather than rendered empty.
#[test]
fn secondary_claim_url_round_trips_through_toml_merge_and_export() {
    use conveyor_blog::export::{ExportClaim, ExportRows, export};

    let parsed = Dossier::parse_toml(URL_DOC).expect("parses");
    let (_, claim) = parsed.claims().next().expect("a claim");
    assert_eq!(claim.url.as_deref(), Some("https://example.test/captured"));
    assert_eq!(claim.sections.as_deref(), Some("§ 4"));

    let rendered = parsed.to_toml().expect("renders");
    assert!(
        rendered.contains("url = \"https://example.test/captured\""),
        "the claim url is serialized: {rendered}"
    );
    assert_eq!(
        Dossier::parse_toml(&rendered).expect("re-parses"),
        parsed,
        "TOML round-trip keeps the claim url"
    );

    let merged = merge(std::slice::from_ref(&parsed));
    let (_, kept) = merged.dossier.claims().next().expect("one claim");
    assert_eq!(kept.url.as_deref(), Some("https://example.test/captured"));

    let exported = export(&ExportRows {
        meta: merged.dossier.meta.clone(),
        claims: merged
            .dossier
            .claims()
            .map(|(source_id, claim)| ExportClaim {
                source_id: source_id.to_owned(),
                claim: claim.clone(),
            })
            .collect(),
        artefacts: merged.dossier.artefact.clone(),
        open_questions: merged.dossier.open_question.clone(),
    })
    .expect("exports");
    let from_export = Dossier::parse_toml(&exported).expect("the export parses");
    let (_, exported_claim) = from_export.claims().next().expect("a claim");
    assert_eq!(
        exported_claim.url.as_deref(),
        Some("https://example.test/captured"),
        "export keeps the claim url"
    );
    let (_, second) = from_export.claims().nth(1).expect("the second claim");
    assert_eq!(second.url, None, "an absent url is omitted");
    assert!(
        !exported.contains("url = \"\""),
        "no empty url field is rendered: {exported}"
    );
}

/// Claims identical in text/chapters/pages but differing in `sections` or `url` are separate
/// evidence, not one row: they do not dedupe on merge and receive distinct content-addressed ids.
/// A legacy claim with neither field keeps its original id (the suffix adds nothing).
#[test]
fn claims_differing_only_in_sections_or_url_do_not_collapse() {
    use conveyor_blog::SourceClaim;

    let base = r#"
[meta]
slug = "claim-identity"
title = "Claim identity"

[[source]]
id = "msp-5"

[[source.claim]]
text = "A shared claim text."
chapters = "ch. 4"
pages = "pp. 61-74"
sections = "§ First section"
url = "https://example.test/first"

[[source.claim]]
text = "A shared claim text."
chapters = "ch. 4"
pages = "pp. 61-74"
sections = "§ Second section"
url = "https://example.test/second"

[[source.claim]]
text = "A shared claim text."
chapters = "ch. 4"
pages = "pp. 61-74"
sections = "§ First section"
url = "https://example.test/second"
"#;
    let dossier = Dossier::parse_toml(base).expect("fixture parses");
    let out = merge(&[dossier]);
    assert_eq!(
        out.stats.claims, 3,
        "claims differing only in sections/url stay distinct: {:?}",
        out.stats
    );
    assert_eq!(out.stats.dropped, 0, "nothing is dropped as a duplicate");
    let ids: Vec<String> = out
        .dossier
        .claims()
        .map(|(_, claim)| claim.stable_id.clone().expect("stable id"))
        .collect();
    assert_eq!(
        ids.iter().collect::<std::collections::BTreeSet<_>>().len(),
        3,
        "each distinct section/url claim has its own stable id: {ids:?}"
    );

    // Legacy claim with neither sections nor url keeps the exact pre-existing id material.
    let legacy = SourceClaim {
        text: "A shared claim text.".to_owned(),
        chapters: "ch. 4".to_owned(),
        pages: Some("pp. 61-74".to_owned()),
        ..Default::default()
    };
    let material = "claim-identity\u{1f}msp-5\u{1f}ch. 4\u{1f}pp. 61-74\u{1f}a shared claim text.";
    let expected = format!("c{}", &conveyor_blog::sha256_hex(material.as_bytes())[..12]);
    assert_eq!(
        legacy.content_id("claim-identity", "msp-5"),
        expected,
        "a claim with no sections or url keeps its legacy content id"
    );

    let mut with_sections = legacy.clone();
    with_sections.sections = Some("§ Results".to_owned());
    assert_ne!(
        with_sections.content_id("claim-identity", "msp-5"),
        legacy.content_id("claim-identity", "msp-5"),
        "a section locator changes the content id"
    );
    assert_ne!(
        with_sections.dedupe_key("msp-5"),
        legacy.dedupe_key("msp-5"),
        "a section locator changes the dedupe key"
    );

    let mut with_url = legacy.clone();
    with_url.url = Some("https://example.test/captured".to_owned());
    assert_ne!(
        with_url.content_id("claim-identity", "msp-5"),
        legacy.content_id("claim-identity", "msp-5"),
        "a captured url changes the content id"
    );
    assert_ne!(
        with_url.dedupe_key("msp-5"),
        legacy.dedupe_key("msp-5"),
        "a captured url changes the dedupe key"
    );
}
