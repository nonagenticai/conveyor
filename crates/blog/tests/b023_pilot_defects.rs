//! B-023 pilot research/dossier/contract defects: repository-path metadata extraction, conveyor
//! claim attribution and evidence-level derivation over the pure dossier model.

use conveyor_blog::{
    ClaimMapInput, ClaimState, Dossier,
    capture_status::parse_capture_metadata,
    claim_map,
    evidence::{
        claim_exceeds_capture, coherent_stance, effective_evidence_level, max_evidence_level,
    },
    merge::merge,
};

const DESIGN_HEADER: &str = "# Presence, stop and nudge — the design record (U2, conveyor#1259)\n\nStatus: design, 2026-12-02. Owner requirement: `docs/SPEC_V2.md` D78. It records nothing as built.\n";

const DESIGN_DOSSIER: &str = r#"
[meta]
slug = "visual-management-visible-without-asking"
title = "Conveyor makes the state of AI work visible on its boards without asking anyone."

[[source]]
id = "imai-gemba-kaizen"
kind = "secondary"
url = "https://www.lean.org/lexicon-terms/visual-management/"

[[source.claim]]
text = "Visual management places work status in plain view so status is understood at a glance."
kind = "secondary"
sections = "Visual Management definition"
url = "https://www.lean.org/lexicon-terms/visual-management/"
stable_id = "c111111111111"

[[conveyor_claim]]
text = "Presence is a computed read projected from live run and lease state, never a stored heartbeat."
stable_id = "c222222222222"

[[artefact]]
claim = "Presence is a computed read projected from live run and lease state, never a stored heartbeat."
kind = "repo_path"
ref = "docs/design/GEMBA-WALK-PRESENCE.md"
date = "2026-12-19"
note = "capture_status=design; capture_date=2026-12-02"
"#;

/// `@verify=B023PILOT.5` — a repository document's own status and document date are parsed from
/// its header, YAML front matter or a dated heading.
#[test]
fn parse_repo_document_metadata_forms() {
    let header = parse_capture_metadata(DESIGN_HEADER);
    assert_eq!(header.status.as_deref(), Some("design"));
    assert_eq!(header.document_date.as_deref(), Some("2026-12-02"));
    assert!(header.status_is_unbuilt());

    let front_matter = parse_capture_metadata(
        "---\nstatus: design\ndate: 2026-12-02\n---\n\n# Design record\n\nRecords nothing as built.\n",
    );
    assert_eq!(front_matter.status.as_deref(), Some("design"));
    assert_eq!(front_matter.document_date.as_deref(), Some("2026-12-02"));
    assert!(front_matter.status_is_unbuilt());

    let heading = parse_capture_metadata(
        "# Presence design record (2026-12-02)\n\nIt records nothing as built.\n",
    );
    assert_eq!(heading.status.as_deref(), Some("design"));
    assert_eq!(heading.document_date.as_deref(), Some("2026-12-02"));

    let live = parse_capture_metadata("# Live service report\n\nStatus: live, 2026-12-02\n");
    assert!(!live.status_is_unbuilt());
}

/// Merging two dossiers with the same conveyor claim assigns one deterministic stable id and the
/// artefact resolves to it through `claim_map`; design-only evidence derives `hypothesis` only.
#[test]
fn merge_conveyor_claim_model_and_design_evidence() {
    let first = Dossier::parse_toml(DESIGN_DOSSIER).expect("fixture parses");
    let second = Dossier::parse_toml(DESIGN_DOSSIER).expect("fixture parses");
    let merged = merge(&[first, second]);
    assert_eq!(
        merged.dossier.conveyor_claim.len(),
        1,
        "deduped conveyor claim"
    );
    assert_eq!(
        merged.stats.dropped, 3,
        "duplicate source claim, conveyor claim and artefact"
    );
    let claim = &merged.dossier.conveyor_claim[0];
    let id = claim.stable_id.clone().expect("merge assigns a stable id");
    assert!(id.starts_with('c') && id.len() == 13, "{id}");
    let artefact = merged.dossier.artefact.first().expect("artefact");
    assert_eq!(
        artefact.claim, id,
        "artefact claims the conveyor claim stable id"
    );
    assert_eq!(
        artefact.date, "2026-12-19",
        "observation date stays unchanged"
    );

    // The pure claim map resolves a sentence backed by the conveyor claim's artefact.
    let mapped = claim_map(&ClaimMapInput {
        slug: merged.dossier.meta.slug.clone(),
        body: "Presence is a computed read projected from live run and lease state, never a stored heartbeat.".to_owned(),
        dossier_toml: merged.dossier.to_toml().expect("renders"),
        sections: None,
    })
    .expect("claim map parses");
    let sentence = mapped.sentences.first().expect("one sentence");
    assert_eq!(
        sentence.state,
        ClaimState::Failed,
        "design note fails built-as-fact/attribution: {sentence:?}"
    );
    assert!(
        sentence
            .reason
            .as_deref()
            .is_some_and(|reason| reason.starts_with("unbuilt_as_built")),
        "{sentence:?}"
    );
    assert_eq!(sentence.claim_id.as_deref(), Some(id.as_str()));
}

/// Supporting checks for evidence-level derivation and capture grounding.
#[test]
fn evidence_level_and_capture_grounding_rules() {
    let design = Dossier::parse_toml(DESIGN_DOSSIER).expect("design dossier");
    assert_eq!(max_evidence_level(&design), "hypothesis");
    assert_eq!(
        effective_evidence_level("demonstrated", &design),
        "hypothesis"
    );
    assert_eq!(coherent_stance("supports", "hypothesis"), "context");
    assert_eq!(coherent_stance("completely", "measured"), "completely");

    let observed = Dossier::parse_toml(
        "[meta]\nslug = \"x\"\ntitle = \"x\"\n\n[[artefact]]\nclaim = \"A measured result.\"\nkind = \"metric\"\nref = \"metric:x\"\ndate = \"2026-12-19\"\n",
    )
    .expect("observed dossier");
    assert_eq!(max_evidence_level(&observed), "measured");
    assert_eq!(
        effective_evidence_level("demonstrated", &observed),
        "demonstrated"
    );
    assert_eq!(coherent_stance("supports", "measured"), "supports");

    let dequeued = Dossier::parse_toml(
        "[meta]\nslug = \"x\"\ntitle = \"x\"\n\n[[artefact]]\nclaim = \"A deployment.\"\nkind = \"deployment\"\nref = \"deploy:1\"\ndate = \"2026-12-19\"\n",
    )
    .expect("deployed dossier");
    assert_eq!(max_evidence_level(&dequeued), "demonstrated");

    let short_capture = "Visual management places tools, parts and production indicators in plain view so status is understood at a glance.";
    assert!(claim_exceeds_capture(
        "Visual management makes abnormalities visible — the conveyor implements this through computed queues.",
        short_capture
    ));
    assert!(!claim_exceeds_capture(
        "Visual management places tools and production indicators in plain view so status is understood at a glance.",
        short_capture
    ));
}
