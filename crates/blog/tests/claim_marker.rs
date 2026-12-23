//! `@verify=BR.3 @verify=BR.4` — claim-map sentence splitting keeps marker bodies whole and a
//! valid `{{claim:<stable-id>}}` marker resolves its sentence to the dossier claim and dated
//! artefact without resolving an unknown or artefact-less marker.

use conveyor_blog::{ClaimMapInput, ClaimState, claim_map};

const DOSSIER: &str = r#"
[meta]
slug = "claim-marker"
title = "Claim marker"

[[source]]
id = "conveyor-metrics"

[[source.claim]]
text = "Every conveyor metric figure is a read-time aggregate."
chapters = "ch. 9"
pages = "pp. 1-2"
stable_id = "c111111111111"

[[source.claim]]
text = "A claim with no dated observation is only a hypothesis."
chapters = "ch. 10"
pages = "pp. 3-4"
stable_id = "c222222222222"

[[artefact]]
claim = "Every conveyor metric figure is a read-time aggregate."
kind = "migration"
ref = "nonagenticai/conveyor crates/store/src/metrics.rs@a1b2c3"
date = "2026-12-06"
"#;

fn map(body: &str) -> conveyor_blog::ClaimMapResult {
    claim_map(&ClaimMapInput {
        slug: "claim-marker".to_owned(),
        body: body.to_owned(),
        dossier_toml: DOSSIER.to_owned(),
        sections: None,
    })
    .expect("the dossier parses")
}

/// `@verify=BR.3`
#[test]
fn claim_map_splits_without_breaking_markers() {
    let body = "Every conveyor metric figure is a read-time aggregate. {{cite:imai-gemba-kaizen, ch. 2}} The river runs past the old mill every spring.";
    let map = map(body);
    assert_eq!(map.sentences.len(), 2, "{:?}", map.sentences);
    assert!(
        map.sentences[0]
            .text
            .contains("{{cite:imai-gemba-kaizen, ch. 2}}"),
        "the marker stays with the sentence it annotates: {:?}",
        map.sentences[0].text
    );
    assert!(
        !map.sentences
            .iter()
            .any(|sentence| sentence.text.starts_with("2}}")),
        "the period inside the citation marker is not a sentence boundary: {:?}",
        map.sentences
    );
    assert_eq!(
        map.sentences[0].state,
        ClaimState::Resolved,
        "the claim-text join still resolves the first sentence"
    );
    assert_eq!(map.sentences[1].state, ClaimState::Unresolved);
}

/// `@verify=BR.4`
#[test]
fn claim_map_resolves_valid_claim_marker() {
    let body = "The board shows the figure instantly. {{claim:c111111111111}} Another sentence cites {{claim:c999999999999}} with no claim. A hypothesis stays open. {{claim:c222222222222}}";
    let map = map(body);
    assert_eq!(map.sentences.len(), 3, "{:?}", map.sentences);
    let resolved = &map.sentences[0];
    assert_eq!(resolved.state, ClaimState::Resolved, "{resolved:?}");
    assert_eq!(resolved.claim_id.as_deref(), Some("c111111111111"));
    let artefact = resolved
        .artefact
        .as_ref()
        .expect("a resolved claim marker names its dated artefact");
    assert_eq!(artefact.date, "2026-12-06");
    assert!(
        artefact.reference.contains("metrics.rs"),
        "{:?}",
        artefact.reference
    );

    let unknown = &map.sentences[1];
    assert_eq!(
        unknown.state,
        ClaimState::Unresolved,
        "an unknown marker does not resolve: {unknown:?}"
    );
    assert!(unknown.claim_id.is_none());
    assert!(
        unknown
            .candidates
            .iter()
            .any(|candidate| candidate.kind == "artefact"),
        "an unresolved sentence still carries candidates: {unknown:?}"
    );

    let no_artefact = &map.sentences[2];
    assert_eq!(
        no_artefact.state,
        ClaimState::Unresolved,
        "a marker for a claim without a dated artefact does not resolve: {no_artefact:?}"
    );
    assert!(no_artefact.claim_id.is_none());
}

/// `@verify=B023R.1` — dotted identifiers (`run.queued`, `SPEC_V2.md §4.7`, `www.lean.org`) are
/// not sentence boundaries; the live B-023 claim map must not produce `queued, run.` fragments.
#[test]
fn sentence_split_keeps_dotted_identifiers_whole() {
    let body = "In Conveyor, the presence stream publishes tenant-wide events on every run transition (run.queued, run.started, run.finished, run.cancelled) so that clients receive real-time visual updates without polling {{claim:c111111111111}}. The open question about whether SPEC_V2.md §4.7 computed queues content reveals a relationship between visual management and feedback speed remains unresolved. The source page at www.lean.org describes a threshold of 0.5 seconds. A claim is one sentence. The board is visible.{{cite:imai-gemba-kaizen, ch. 2}} No. the next sentence starts here.";
    let map = map(body);
    assert_eq!(map.sentences.len(), 7, "{:?}", map.sentences);
    assert!(
        map.sentences[0]
            .text
            .contains("run.queued, run.started, run.finished, run.cancelled"),
        "the event sentence stays whole: {:?}",
        map.sentences[0].text
    );
    assert!(
        map.sentences[0].text.contains("{{claim:c111111111111}}"),
        "the claim marker stays attached to its sentence: {:?}",
        map.sentences[0].text
    );
    assert_eq!(
        map.sentences[0].state,
        ClaimState::Resolved,
        "the claim marker still resolves the sentence"
    );
    assert!(
        map.sentences[1]
            .text
            .contains("SPEC_V2.md §4.7 computed queues content"),
        "the section identifier stays whole: {:?}",
        map.sentences[1].text
    );
    assert!(
        map.sentences[2].text.contains("www.lean.org")
            && map.sentences[2].text.contains("0.5 seconds"),
        "the URL and decimal stay whole: {:?}",
        map.sentences[2].text
    );
    assert!(
        map.sentences[4]
            .text
            .contains("The board is visible.{{cite:imai-gemba-kaizen, ch. 2}}"),
        "a marker immediately after a period stays attached to the sentence: {:?}",
        map.sentences[4].text
    );
    assert_eq!(
        map.sentences[5].text, "No.",
        "an abbreviation-like word ending a sentence still splits: {:?}",
        map.sentences[5].text
    );
    assert_eq!(map.sentences[6].text, "the next sentence starts here.");
    for fragment in ["queued,", "started,", "finished,", "md §", "7 computed"] {
        assert!(
            !map.sentences
                .iter()
                .any(|sentence| sentence.text.starts_with(fragment)),
            "no fragment starts with {fragment:?}: {:?}",
            map.sentences
        );
    }
}

#[test]
fn unclosed_marker_does_not_swallow_following_sentences() {
    let body = "Every conveyor metric figure is a read-time aggregate. {{claim:c111111111111 unclosed. The river runs past the old mill every spring.";
    let map = map(body);
    assert_eq!(map.sentences.len(), 3, "{:?}", map.sentences);
    assert_eq!(map.sentences[0].state, ClaimState::Resolved);
    assert!(
        map.sentences[2]
            .text
            .contains("The river runs past the old mill"),
        "the sentence after the unclosed marker still splits: {:?}",
        map.sentences
    );
}
