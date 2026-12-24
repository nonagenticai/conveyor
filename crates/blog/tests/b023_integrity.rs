//! B-023 publication-integrity guards: capture status/date metadata, design-as-built rejection,
//! process-leak rejection, and clean claim-marker stripping over the live pilot patterns.

use std::collections::BTreeMap;

use conveyor_blog::{
    Beat, ClaimMapInput, ClaimState, Draft, Question, RenderContract, apply_to_dossier,
    capture_status::{CaptureMetadata, parse_capture_metadata},
    claim_map, render,
};

const DESIGN_DOC: &str = "# Presence — the design record\n\nStatus: design, 2026-12-02. Owner requirement: x.\n\nIt records nothing as built; the parts land on the unit's own branch.\n";

const DESIGN_DOSSIER: &str = r#"
[meta]
slug = "visual-management-visible-without-asking"
title = "Conveyor makes the state of AI work visible on its boards without asking anyone."

[[source]]
id = "imai-gemba-kaizen"
kind = "secondary"

[[source.claim]]
text = "Presence is a computed read projected from live run and lease state, never a stored heartbeat."
kind = "secondary"
sections = "docs/design/GEMBA-WALK-PRESENCE.md §1 Presence"
url = "https://example.test/GEMBA-WALK-PRESENCE.md"
stable_id = "cbecad1fb5089"

[[source.claim]]
text = "The presence stream adds one tenant-wide topic on the existing SSE surface."
kind = "secondary"
sections = "docs/design/GEMBA-WALK-PRESENCE.md §2 The stream"
url = "https://example.test/GEMBA-WALK-PRESENCE.md"
stable_id = "c60140be27d0c"

[[artefact]]
claim = "cbecad1fb5089"
kind = "repo_path"
ref = "docs/design/GEMBA-WALK-PRESENCE.md"
date = "2026-12-19"
note = "capture_status=design; capture_date=2026-12-02"

[[artefact]]
claim = "c60140be27d0c"
kind = "repo_path"
ref = "docs/design/GEMBA-WALK-PRESENCE.md"
date = "2026-12-19"
note = "capture_status=design; capture_date=2026-12-02"
"#;

fn map(body: &str) -> conveyor_blog::ClaimMapResult {
    claim_map(&ClaimMapInput {
        slug: "visual-management-visible-without-asking".to_owned(),
        body: body.to_owned(),
        dossier_toml: DESIGN_DOSSIER.to_owned(),
        sections: None,
    })
    .expect("the design dossier parses")
}

/// `@verify=B023INT.1` — capture metadata is read from the captured design header and attached to
/// the dossier artefact notes.
#[test]
fn capture_metadata_is_extracted_from_the_design_document() {
    let meta = parse_capture_metadata(DESIGN_DOC);
    assert_eq!(meta.status.as_deref(), Some("design"));
    assert_eq!(meta.document_date.as_deref(), Some("2026-12-02"));
    assert!(meta.status_is_unbuilt());

    let mut dossier = conveyor_blog::Dossier::parse_toml(
        "[meta]\nslug = \"visual-management-visible-without-asking\"\ntitle = \"x\"\n\n\
         [[source]]\nid = \"imai-gemba-kaizen\"\n\n\
         [[source.claim]]\ntext = \"Presence is a computed read projected from live run and lease state, never a stored heartbeat.\"\n\
         sections = \"docs/design/GEMBA-WALK-PRESENCE.md §1 Presence\"\nstable_id = \"cbecad1fb5089\"\n\n\
         [[artefact]]\nclaim = \"cbecad1fb5089\"\nkind = \"repo_path\"\n\
         ref = \"docs/design/GEMBA-WALK-PRESENCE.md\"\ndate = \"2026-12-19\"\n",
    )
    .expect("dossier parses");
    let mut by_source = BTreeMap::new();
    by_source.insert("imai-gemba-kaizen".to_owned(), meta.clone());
    apply_to_dossier(&mut dossier, &by_source);
    let note = dossier.artefact[0].note.as_deref().expect("artefact note");
    let parsed = CaptureMetadata::from_note(note);
    assert_eq!(parsed.status.as_deref(), Some("design"));
    assert_eq!(parsed.document_date.as_deref(), Some("2026-12-02"));
    assert!(note.contains("capture_status=design"));
    assert!(note.contains("capture_date=2026-12-02"));
}

/// `@verify=B023INT.2` — unbuilt design material presented as built, and the observation date
/// presented as the document date, both fail deterministically in `claim_map`; a design-attributed
/// sentence dated by the capture is not refused by these guards.
#[test]
fn design_status_claims_fail_as_unbuilt_and_date_mismatched() {
    let works = map("The mechanism works as designed.");
    assert_eq!(works.sentences.len(), 1);
    let works = &works.sentences[0];
    assert_eq!(works.state, ClaimState::Failed, "{works:?}");
    assert!(
        works
            .reason
            .as_deref()
            .is_some_and(|reason| reason.starts_with("unbuilt_as_built")),
        "{works:?}"
    );

    // A marker-bearing sentence is not exempt: even attributed design prose cannot say it works.
    for body in [
        "The design document says the mechanism works as designed {{claim:cbecad1fb5089}}.",
        "The design document reports that the stream is live {{claim:c60140be27d0c}}.",
    ] {
        let marked = map(body);
        let marked = &marked.sentences[0];
        assert_eq!(marked.state, ClaimState::Failed, "{body}: {marked:?}");
        assert!(
            marked
                .reason
                .as_deref()
                .is_some_and(|reason| reason.starts_with("unbuilt_as_built")),
            "{body}: {marked:?}"
        );
    }

    let dated =
        map("The design document, dated 2026-12-19, specifies the mechanism with precision.");
    let dated = &dated.sentences[0];
    assert_eq!(dated.state, ClaimState::Failed, "{dated:?}");
    assert!(
        dated
            .reason
            .as_deref()
            .is_some_and(|reason| reason.starts_with("observation_date_as_document_date")),
        "{dated:?}"
    );

    let honest = map(
        "The design record, dated 2026-12-02, states that presence is a computed read projected \
         from live run and lease state, never a stored heartbeat.",
    );
    let honest = &honest.sentences[0];
    assert_eq!(honest.state, ClaimState::Resolved, "{honest:?}");
}

/// `@verify=B023INT.4` — the live process-leak sentences fail deterministically, while an ordinary
/// sentence with no process vocabulary is not marked as a process leak.
#[test]
fn process_leak_sentences_fail_in_claim_map() {
    for body in [
        "The open question about computed queues remains unverified due to document truncation.",
        "The open question about whether computed queues in SPEC_V2.md section 4.7 contain relevant measurement data remains unverified.",
        "The lean.org visual management page returned minimal text content (44 words).",
        "The record could not be extracted from the document.",
        "The open question remains unverified (44 words).",
        "What does visual management mean beyond the lean.org definition, given the captured page returned only 44 words?",
    ] {
        let mapped = map(body);
        let sentence = &mapped.sentences[0];
        assert_eq!(sentence.state, ClaimState::Failed, "{body}: {sentence:?}");
        assert!(
            sentence
                .reason
                .as_deref()
                .is_some_and(|reason| reason.starts_with("process_leak")),
            "{body}: {sentence:?}"
        );
    }

    for benign in [
        "A claim is one sentence.",
        "In other words, the board shows the state of work.",
        "The essay uses 300 words to explain the board.",
        "A checkerboard pattern marks the finished column.",
    ] {
        let ordinary = map(benign);
        let ordinary = &ordinary.sentences[0];
        assert!(
            !ordinary
                .reason
                .as_deref()
                .is_some_and(|reason| reason.starts_with("process_leak")),
            "{benign}: {ordinary:?}"
        );
    }
}

fn contract() -> RenderContract {
    RenderContract {
        title: "Rendering prose into one article".to_owned(),
        description: "Deterministic rendering turns authored prose into the article shape the site consumes, with registered citations, the seven beats in order, and typed refusals.".to_owned(),
        claim: "Conveyor makes the state of AI work visible on its boards without asking anyone, but no measurement yet shows that visibility shortens feedback or reduces rework.".to_owned(),
        series: "origins".to_owned(),
        audience: "leader".to_owned(),
        roles: "principal-admin:primary".to_owned(),
        topics: "visual-management, measurement".to_owned(),
        rqs: "RQ-8:supports".to_owned(),
        evidence: "hypothesis".to_owned(),
        sources: "msp-5".to_owned(),
        research: "research/visual-management-visible-without-asking.toml".to_owned(),
        published: "2026-12-18".to_owned(),
        updated: "2026-12-18".to_owned(),
        og_slug: "blog-visual-management-visible-without-asking".to_owned(),
        share_text: "Conveyor makes AI work visible without asking; no measurement yet shows the outcome.".to_owned(),
        ..RenderContract::default()
    }
}

fn beat(id: &str, prose: &str) -> Beat {
    Beat {
        id: id.to_owned(),
        prose: prose.to_owned(),
    }
}

/// `@verify=B023INT.7` — the exact live pilot sentences render with clean spacing where the
/// `{{claim:…}}` markers were stripped.
#[test]
fn live_pilot_patterns_render_without_stray_spaces() {
    let claim = "Conveyor makes the state of AI work visible on its boards without asking anyone, but no measurement yet shows that visibility shortens feedback or reduces rework.";
    let draft = Draft {
        beats: vec![
            beat("claim", claim),
            beat(
                "classical",
                "The classical account explains why a visible board changes behaviour.",
            ),
            beat(
                "transfer",
                "The design document describes a system that eliminates stale stored state in favour of real-time projection {{claim:cbecad1fb5089}}, and that architectural choice is sound.",
            ),
            beat(
                "mechanism",
                "A team can adopt computed reads, atomic publication on every run transition, and a single source of truth for presence {{claim:c60140be27d0c}} and still find that operators do not act faster. A crashed writer leaves a ghost {{claim:ca8a90d863c4b}}. The stream publishes in the same transaction that appends the run's own event {{claim:c60140be27d0c}}.",
            ),
            beat(
                "evidence",
                "The evidence base is architectural, not empirical {{claim:cbecad1fb5089}}.",
            ),
            beat(
                "frontier",
                "The claim would be falsified by a controlled measurement of feedback time.",
            ),
            beat(
                "action",
                "A leader should ship with a measurement plan before deployment.",
            ),
        ],
        questions: vec![
            Question {
                question: "What is the claim?".to_owned(),
                answer: "Visibility is unmeasured as an outcome.".to_owned(),
            },
            Question {
                question: "What does not transfer?".to_owned(),
                answer: "The causal link from seeing to acting.".to_owned(),
            },
            Question {
                question: "What would falsify it?".to_owned(),
                answer: "A controlled measurement of feedback time.".to_owned(),
            },
        ],
    };
    let html = render(&contract(), &draft).expect("the live draft renders");
    assert!(html.contains("real-time projection, and"));
    assert!(html.contains("presence and still find"));
    assert!(html.contains("leaves a ghost."));
    assert!(html.contains("own event."));
    for broken in [
        "projection ,",
        "presence  and",
        "ghost .",
        "own event .",
        "{{claim:",
    ] {
        assert!(
            !html.contains(broken),
            "the rendered html carries {broken:?}"
        );
    }
}

/// `@verify=B023RUN2.5` — honest design attribution (`is designed as`, `designed as`, a design
/// document dated 2026-12-02) resolves against a design artefact while built-as-fact claims still
/// fail `unbuilt_as_built`.
#[test]
fn design_attributed_accepts_designed_as_and_still_refuses_built_as_fact() {
    let designed = map(
        "The conveyor's presence system is designed as a computed read projected from live run \
         and lease state {{claim:cbecad1fb5089}}.",
    );
    let designed = &designed.sentences[0];
    assert_eq!(designed.state, ClaimState::Resolved, "{designed:?}");
    assert_eq!(
        designed
            .artefact
            .as_ref()
            .map(|artefact| artefact.date.as_str()),
        Some("2026-12-19")
    );
    assert_eq!(designed.reason, None, "{designed:?}");

    let dated = map(
        "A design document dated 2026-12-02 proposes a computed read projected from live run and \
         lease state {{claim:cbecad1fb5089}}.",
    );
    let dated = &dated.sentences[0];
    assert_eq!(dated.state, ClaimState::Resolved, "{dated:?}");
    assert_eq!(dated.reason, None, "{dated:?}");

    for body in [
        "The mechanism works as designed {{claim:cbecad1fb5089}}.",
        "The presence stream is live {{claim:c60140be27d0c}}.",
        "The presence stream is implemented {{claim:c60140be27d0c}}.",
    ] {
        let mapped = map(body);
        let sentence = &mapped.sentences[0];
        assert_eq!(sentence.state, ClaimState::Failed, "{body}: {sentence:?}");
        assert!(
            sentence
                .reason
                .as_deref()
                .is_some_and(|reason| reason.starts_with("unbuilt_as_built")),
            "{body}: {sentence:?}"
        );
    }
}

/// `@verify=B023RUN2.6` — the exact run-2 capture-status sentence fails deterministically as a
/// process leak naming capture metadata vocabulary, while natural design-attributed prose is not
/// a process leak.
#[test]
fn capture_status_metadata_is_a_process_leak() {
    for body in [
        "These are design documents, captured as of December 2026, with a capture status of design.",
        "The presence record has capture_status=design and capture_date=2026-12-02.",
        "The source notes capture metadata that marks it as a design.",
    ] {
        let mapped = map(body);
        let sentence = &mapped.sentences[0];
        assert_eq!(sentence.state, ClaimState::Failed, "{body}: {sentence:?}");
        let reason = sentence.reason.as_deref().unwrap_or("");
        assert!(
            reason.starts_with("process_leak") && reason.contains("capture metadata vocabulary"),
            "{body}: {sentence:?}"
        );
    }

    let natural = map(
        "A design document dated 2026-12-02 proposes a computed read projected from live run and \
         lease state {{claim:cbecad1fb5089}}.",
    );
    let natural = &natural.sentences[0];
    assert_eq!(natural.state, ClaimState::Resolved, "{natural:?}");
    assert!(
        !natural
            .reason
            .as_deref()
            .is_some_and(|reason| reason.starts_with("process_leak")),
        "natural design attribution is not a process leak: {natural:?}"
    );
}

const SPEC_V2_DOSSIER: &str = r#"
[meta]
slug = "visual-management-visible-without-asking"
title = "Conveyor makes the state of AI work visible on its boards without asking anyone."

[[conveyor_claim]]
text = "Conveyor's shared work surface is three computed reads over card, run and lease rows, with no separate table."
stable_id = "c333333333333"

[[artefact]]
claim = "c333333333333"
kind = "repo_path"
ref = "docs/SPEC_V2.md"
date = "2026-12-23"
note = "capture_status=adopted; capture_date=2026-11-11"
"#;

fn map_with(dossier_toml: &str, body: &str) -> conveyor_blog::ClaimMapResult {
    claim_map(&ClaimMapInput {
        slug: "visual-management-visible-without-asking".to_owned(),
        body: body.to_owned(),
        dossier_toml: dossier_toml.to_owned(),
        sections: None,
    })
    .expect("the dossier parses")
}

/// `@verify=B023DSGN.1` — the audit's absolutist and present-tense design-only sentences fail
/// deterministically as `unbuilt_as_built`, while a design-attributed sentence resolves.
#[test]
fn outdated_design_wording_fails_against_design_only_evidence() {
    for body in [
        "The architectural guarantee that computed state eliminates drift is real and valuable",
        "The architecture prevents drift.",
        "The mechanism is sound.",
        "The computed-queue mechanism projects work status.",
    ] {
        let mapped = map(body);
        let sentence = &mapped.sentences[0];
        assert_eq!(sentence.state, ClaimState::Failed, "{body}: {sentence:?}");
        assert!(
            sentence
                .reason
                .as_deref()
                .is_some_and(|reason| reason.starts_with("unbuilt_as_built")),
            "{body}: {sentence:?}"
        );
    }

    let attributed = map(
        "The design record proposes that the architecture prevents drift {{claim:cbecad1fb5089}}.",
    );
    let attributed = &attributed.sentences[0];
    assert_eq!(attributed.state, ClaimState::Resolved, "{attributed:?}");
    assert_eq!(attributed.reason, None, "{attributed:?}");
}

/// `@verify=B023DSGN.4` — an adopted requirement/spec record refuses an unattributed present-tense
/// built claim, but a requirement/specification attribution or built implementation evidence
/// resolves; an implementation-backed design claim also resolves.
#[test]
fn spec_v2_requirement_not_built_guard_allows_attribution_and_implementation_evidence() {
    let present = map_with(
        SPEC_V2_DOSSIER,
        "The computed-queue mechanism projects work status {{claim:c333333333333}}.",
    );
    let present = &present.sentences[0];
    assert_eq!(present.state, ClaimState::Failed, "{present:?}");
    assert!(
        present
            .reason
            .as_deref()
            .is_some_and(|reason| reason.starts_with("unbuilt_as_built")
                && reason.contains("requirement or specification")),
        "{present:?}"
    );

    let unresolved = map_with(SPEC_V2_DOSSIER, "The architecture prevents drift.");
    let unresolved = &unresolved.sentences[0];
    assert_eq!(unresolved.state, ClaimState::Failed, "{unresolved:?}");
    assert!(
        unresolved
            .reason
            .as_deref()
            .is_some_and(|reason| reason.starts_with("unbuilt_as_built")),
        "{unresolved:?}"
    );

    for body in [
        "The specification requires that the computed-queue mechanism projects work status {{claim:c333333333333}}.",
        "The requirement is that the architecture prevents drift {{claim:c333333333333}}.",
        "The computed-queue mechanism projects work status, implemented in crates/store/src/collaboration.rs at commit 2389a9f0e0 {{claim:c333333333333}}.",
    ] {
        let mapped = map_with(SPEC_V2_DOSSIER, body);
        let sentence = &mapped.sentences[0];
        assert_eq!(sentence.state, ClaimState::Resolved, "{body}: {sentence:?}");
        assert_eq!(sentence.reason, None, "{body}: {sentence:?}");
    }

    let implementation = map(
        "The mechanism is implemented in crates/actions/src/collaboration.rs at commit 2389a9f0e0 {{claim:cbecad1fb5089}}.",
    );
    let implementation = &implementation.sentences[0];
    assert_eq!(
        implementation.state,
        ClaimState::Resolved,
        "{implementation:?}"
    );
}
