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

    let merged = merge(&[parsed.clone()]);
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
