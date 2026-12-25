//! B-023 pilot research/dossier/contract defects through the action seams.

use crate::{blog_support, support};

use conveyor_actions::sources::IntegrationSources;
use conveyor_actions::{ActionError, invoke_with_build, registry};
use conveyor_blog::model::Dossier;
use serde_json::{Value, json};
use uuid::Uuid;

const HOMEPAGE_TAXONOMY: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../docs/blog/fixtures/homepage/taxonomy-pinned.json"
));
const HOMEPAGE_ROLE_MAP: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../docs/blog/fixtures/homepage/role-map.md"
));
const HOMEPAGE_RESEARCH_QUESTIONS: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../docs/blog/fixtures/homepage/research-questions.md"
));
const HOMEPAGE_SOURCES: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../docs/blog/fixtures/homepage/sources.toml"
));
const HOMEPAGE_BUILD_PY: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../docs/blog/fixtures/homepage/build.py"
));

const DESIGN_DOC: &str = "# Presence, stop and nudge — the design record (U2, conveyor#1259)\n\nStatus: design, 2026-12-02. Owner requirement: `docs/SPEC_V2.md` D78.\n\nIt records nothing as built; the parts land on the unit's own branch.\n";
const LEAN_URL: &str = "https://www.lean.org/lexicon-terms/visual-management/";
const WAYBACK_URL: &str = "https://web.archive.org/web/20261124070813/https://www.lean.org/lexicon-terms/visual-management/";
const LEAN_BODY: &str = "Visual management is the placement in plain view of tools, parts, production activities and indicators of production performance so that work status is understood at a glance by everyone in the workplace.";

fn homepage_vocabulary() -> conveyor_blog::Vocabulary {
    conveyor_blog::load_vocabulary(&conveyor_blog::VocabularyInput {
        content_ref: "e181075b3bc3b1cce6c9fdb9193610d8a51f4afd".to_owned(),
        taxonomy_json: HOMEPAGE_TAXONOMY.to_owned(),
        role_map_md: HOMEPAGE_ROLE_MAP.to_owned(),
        research_questions_md: HOMEPAGE_RESEARCH_QUESTIONS.to_owned(),
        sources_toml: HOMEPAGE_SOURCES.to_owned(),
        build_py: HOMEPAGE_BUILD_PY.to_owned(),
    })
    .expect("the pinned vocabulary loads")
}

async fn store_capture(pg: &support::Pg, seeded: &support::Seeded, body: &str, url: &str) -> Uuid {
    let id = Uuid::now_v7();
    let mut tx = conveyor_store::begin_scoped(&pg.owner, seeded.tenant)
        .await
        .expect("begin a tenant-scoped write");
    conveyor_store::document::create_document_tx(
        &mut tx,
        seeded.tenant,
        &conveyor_store::document::NewDocument {
            id,
            project_id: None,
            card_id: None,
            parent_document_id: None,
            kind: "document".to_owned(),
            title: "captured source".to_owned(),
            status: "active".to_owned(),
            object_key: None,
            content_hash: Some(conveyor_blog::sha256_hex(body.as_bytes())),
            body: Some(body.to_owned()),
            external_ref: Some(url.to_owned()),
            meta: json!({"url": url, "fetched_at": "2026-12-19T05:04:46Z"}),
            publishable: false,
            category: Some("evidence".to_owned()),
            unit: None,
            created_by: Some(seeded.user_id),
            updated_by: Some(seeded.user_id),
        },
    )
    .await
    .expect("store the capture document");
    tx.commit().await.expect("commit the capture document");
    id
}

async fn call_no_github(
    pg: &support::Pg,
    seeded: &support::Seeded,
    action: &str,
    input: Value,
) -> Result<conveyor_actions::InvokeOutcome, ActionError> {
    invoke_with_build(
        &pg.runtime,
        registry(),
        seeded.tenant,
        blog_support::request(action, seeded.user_id, input),
        Default::default(),
        IntegrationSources::default(),
    )
    .await
}

async fn call_with_github(
    pg: &support::Pg,
    seeded: &support::Seeded,
    stub: &blog_support::GitHubStub,
    action: &str,
    input: Value,
) -> Result<conveyor_actions::InvokeOutcome, ActionError> {
    invoke_with_build(
        &pg.runtime,
        registry(),
        seeded.tenant,
        blog_support::request(action, seeded.user_id, input),
        Default::default(),
        stub.sources(),
    )
    .await
}

const DESIGN_CONTRACT_DOSSIER: &str = r#"
[meta]
slug = "visual-management-visible-without-asking"
title = "Conveyor makes the state of AI work visible on its boards without asking anyone."

[[source]]
id = "msp-5"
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
claim = "c222222222222"
kind = "repo_path"
ref = "docs/design/GEMBA-WALK-PRESENCE.md"
date = "2026-12-19"
note = "capture_status=design; capture_date=2026-12-02"
"#;

const OBSERVED_DOSSIER: &str = r#"
[meta]
slug = "visual-management-visible-without-asking"
title = "Conveyor makes the state of AI work visible on its boards without asking anyone."

[[artefact]]
claim = "A measured result."
kind = "metric"
ref = "metric:rework-rate"
date = "2026-12-19"
"#;

/// `@verify=B023PILOT.1` — contract_build caps design-only evidence at hypothesis and downgrades
/// RQ supports/refutes to context, while a dated non-unbuilt metric keeps measured and supports.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn contract_build_caps_design_only_evidence_and_rq_stance() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-b023p1", "alice", "Alice").await;
    let vocabulary = serde_json::to_value(homepage_vocabulary()).expect("vocabulary JSON");
    let manifest = json!({
        "title": "How visual management sets the pace",
        "description": "A development note on how visual management sets the pace of the whole line and which local efficiencies do not transfer to it.",
        "roles": "principal-admin:primary",
        "topics": "throughput, determinism",
        "evidence": "demonstrated",
        "share_text": "Visual management sets the pace of the whole line. #throughput"
    });
    let base_input = json!({
        "vocabulary": vocabulary,
        "manifest": manifest,
        "slug": "visual-management-visible-without-asking",
        "claim": "Conveyor makes the state of AI work visible on its boards without asking anyone.",
        "series": "origins",
        "audience": "leader",
        "rqs": ["RQ-8:supports"],
        "sources": ["msp-5"],
        "published": "2026-12-19",
        "updated": "2026-12-19",
    });
    let mut design_input = base_input.clone();
    design_input["dossier_toml"] = json!(DESIGN_CONTRACT_DOSSIER);
    let design = call_no_github(&pg, &seeded, "blog.contract_build", design_input)
        .await
        .unwrap_or_else(|error| {
            panic!("contract_build refused: {} — {}", error.code, error.detail)
        });
    assert_eq!(design.status, 200, "{}", design.body);
    assert_eq!(design.body["output"]["evidence"], json!("hypothesis"));
    assert_eq!(design.body["output"]["rqs"], json!("RQ-8:context"));

    let mut observed_input = base_input;
    observed_input["dossier_toml"] = json!(OBSERVED_DOSSIER);
    let observed = call_no_github(&pg, &seeded, "blog.contract_build", observed_input)
        .await
        .expect("observed contract_build");
    assert_eq!(observed.status, 200, "{}", observed.body);
    assert_eq!(observed.body["output"]["evidence"], json!("demonstrated"));
    assert_eq!(observed.body["output"]["rqs"], json!("RQ-8:supports"));
}

/// `@verify=B023PILOT.2` — beat_slices caps the outline planner's manifest evidence level from the
/// merged dossier's metadata before handing the manifest to the parent process.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn beat_slices_caps_manifest_evidence_from_dossier() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-b023p2", "alice", "Alice").await;
    let dossier_toml = r#"
[meta]
slug = "beat-slices-evidence"
title = "Beat slices evidence"

[[source]]
id = "msp-5"

[[source.claim]]
text = "A bounded queue sets the pace of the whole line."
chapters = "ch. 4"

[[source.claim]]
text = "Throughput is set by the slowest station."
chapters = "ch. 5"

[[source.claim]]
text = "A named boundary keeps the analogy honest."
chapters = "ch. 6"

[[artefact]]
claim = "A bounded queue sets the pace of the whole line."
kind = "repo_path"
ref = "docs/design/GEMBA-WALK-PRESENCE.md"
date = "2026-12-19"
note = "capture_status=design; capture_date=2026-12-02"
"#;
    let merged = call_no_github(
        &pg,
        &seeded,
        "blog.dossier_merge",
        json!({"documents": [{"toml": dossier_toml}]}),
    )
    .await
    .expect("merge");
    assert_eq!(merged.status, 201, "{}", merged.body);
    let document_id = merged.body["output"]["dossier"]["document_id"]
        .as_str()
        .expect("document id")
        .to_owned();
    let merged_toml = merged.body["output"]["dossier"]["toml"]
        .as_str()
        .expect("toml");
    let dossier = Dossier::parse_toml(merged_toml).expect("dossier parses");
    let ids = conveyor_blog::slice::claim_ids(&dossier);
    let outline = json!({
        "outline": "1. Claim: bounded queue. 2. Mechanism: throughput. 3. Frontier: falsifier.",
        "beat_claims": {
            "claim": [ids[0]],
            "transfer": [ids[0]],
            "mechanism": [ids[0]],
            "frontier": [ids[0]]
        },
        "manifest": {
            "title": "How visual management sets the pace",
            "description": "A development note on how visual management sets the pace of the whole line and which local efficiencies do not transfer to it.",
            "roles": "principal-admin:primary",
            "topics": "throughput, determinism",
            "evidence": "demonstrated",
            "share_text": "Visual management sets the pace of the whole line. #throughput"
        }
    });
    let out = call_no_github(
        &pg,
        &seeded,
        "blog.beat_slices",
        json!({"dossier": {"document_id": document_id}, "outline_result": outline}),
    )
    .await
    .expect("beat_slices");
    assert_eq!(out.status, 201, "{}", out.body);
    assert_eq!(
        out.body["output"]["manifest"]["evidence"],
        json!("hypothesis"),
        "design-only dossier caps demonstrated to hypothesis: {}",
        out.body
    );
}

/// `@verify=B023PILOT.3` — the live mixed B-023 research reference puts only the lean.org
/// external claim under imai-gemba-kaizen; the two repository-path design claims become conveyor
/// claims with stable ids referenced by their repo_path artefacts, and no source claim carries a
/// repository-path sections value.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn merge_attributes_repository_claims_as_conveyor_claims() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-b023p3", "alice", "Alice").await;
    let capture_id = store_capture(&pg, &seeded, LEAN_BODY, LEAN_URL).await;
    let external_claim = "Visual management places work status, tools, parts, production activities and indicators in plain view so work status is understood at a glance.";
    let presence_claim = "Presence is a computed read projected from live run and lease state, never a stored heartbeat.";
    let stream_claim = "Presence is published on a tenant-wide SSE topic on every run transition, making work flow visible in real time.";
    let merged = call_no_github(
        &pg,
        &seeded,
        "blog.dossier_merge",
        json!({
            "documents": [],
            "research": [{
                "source_id": "imai-gemba-kaizen",
                "kind": "secondary",
                "capture": {"document_id": capture_id.to_string(), "url": LEAN_URL},
                "claims": [
                    {"text": external_claim, "locator": LEAN_URL},
                    {"text": presence_claim, "locator": "docs/design/GEMBA-WALK-PRESENCE.md §1 Presence"},
                    {"text": stream_claim, "locator": "docs/design/GEMBA-WALK-PRESENCE.md §2 The stream"}
                ],
                "artefacts": [
                    {"claim": presence_claim, "kind": "repo_path", "ref": "docs/design/GEMBA-WALK-PRESENCE.md", "date": "2026-12-19"},
                    {"claim": stream_claim, "kind": "repo_path", "ref": "docs/design/GEMBA-WALK-PRESENCE.md", "date": "2026-12-19"}
                ]
            }],
            "meta": {
                "slug": "visual-management-visible-without-asking",
                "title": "Conveyor makes the state of AI work visible on its boards without asking anyone.",
                "series": "origins",
                "rqs": ["RQ-8:context"]
            }
        }),
    )
    .await
    .expect("merge");
    assert_eq!(merged.status, 201, "{}", merged.body);
    let toml = merged.body["output"]["dossier"]["toml"]
        .as_str()
        .expect("toml");
    let dossier = Dossier::parse_toml(toml).expect("dossier parses");
    let source = dossier.source.first().expect("source");
    assert_eq!(source.id, "imai-gemba-kaizen");
    assert_eq!(
        source.claim.len(),
        1,
        "only the external claim is a source claim"
    );
    assert_eq!(source.claim[0].text, external_claim);
    assert!(!source.claim.iter().any(|claim| {
        claim
            .sections
            .as_deref()
            .is_some_and(conveyor_blog::is_repository_locator)
            || claim.text == presence_claim
            || claim.text == stream_claim
    }));
    assert_eq!(dossier.conveyor_claim.len(), 2);
    for claim in &dossier.conveyor_claim {
        assert!(
            claim
                .stable_id
                .as_deref()
                .is_some_and(|id| id.starts_with('c') && id.len() == 13)
        );
    }
    let presence = dossier
        .conveyor_claim
        .iter()
        .find(|claim| claim.text == presence_claim)
        .expect("presence conveyor claim");
    let presence_id = presence.stable_id.as_deref().expect("stable id");
    assert_eq!(dossier.artefact.len(), 2);
    assert!(
        dossier
            .artefact
            .iter()
            .any(|artefact| artefact.claim == presence_id
                && artefact.reference == "docs/design/GEMBA-WALK-PRESENCE.md"),
        "the repo_path artefact references the conveyor claim stable id"
    );
    let mapped = call_no_github(
        &pg,
        &seeded,
        "blog.claim_map",
        json!({
            "slug": "visual-management-visible-without-asking",
            "body": "The design record states that presence is a computed read projected from live run and lease state, never a stored heartbeat.",
            "dossier_toml": toml
        }),
    )
    .await
    .expect("claim_map");
    assert_eq!(mapped.status, 200, "{}", mapped.body);
    let sentence = mapped.body["output"]["sentences"]
        .as_array()
        .and_then(|sentences| sentences.first())
        .expect("one sentence mapping");
    assert_eq!(sentence["state"], json!("resolved"), "{sentence}");
    assert_eq!(sentence["claim_id"], json!(presence_id), "{sentence}");
}

/// `@verify=B023PILOT.4` — research_compose moves repository-located claims into conveyor_claims
/// and leaves only the captured external claim under the subscription source; merge writes the
/// conveyor claim with its repo_path artefact and never a repository-path sections value under
/// the source.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn compose_partitions_repository_claims_from_source_claims() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-b023p4", "alice", "Alice").await;
    let capture_id = store_capture(&pg, &seeded, LEAN_BODY, LEAN_URL).await;
    let repo_claim = "Presence is a computed read projected from live run and lease state, never a stored heartbeat.";
    let external_claim =
        "Visual management places work status in plain view so status is understood at a glance.";
    let model = json!({
        "source_id": "imai-gemba-kaizen",
        "kind": "secondary",
        "capture": {"document_id": capture_id.to_string(), "url": LEAN_URL},
        "claims": [
            {"text": external_claim, "locator": "Visual Management definition"},
            {"text": repo_claim, "locator": "docs/design/GEMBA-WALK-PRESENCE.md §1 Presence"}
        ],
        "artefacts": [{
            "claim": repo_claim,
            "kind": "repo_path",
            "ref": "docs/design/GEMBA-WALK-PRESENCE.md",
            "date": "2026-12-19"
        }],
        "open_questions": []
    });
    let composed = call_no_github(
        &pg,
        &seeded,
        "blog.research_compose",
        json!({
            "items": [{"output": model.to_string()}],
            "plan": [{
                "id": "research-1",
                "question": "RQ-8:supports",
                "source_ids": ["imai-gemba-kaizen"],
                "artefact_ids": ["docs/design/GEMBA-WALK-PRESENCE.md §1 Presence"],
                "sources": "imai-gemba-kaizen",
                "artefacts": "docs/design/GEMBA-WALK-PRESENCE.md §1 Presence"
            }],
            "sources": ["imai-gemba-kaizen"]
        }),
    )
    .await
    .expect("compose");
    assert_eq!(composed.status, 200, "{}", composed.body);
    let research = composed.body["output"]["research"].clone();
    assert_eq!(research[0]["claims"].as_array().map(Vec::len), Some(1));
    assert_eq!(
        research[0]["conveyor_claims"].as_array().map(Vec::len),
        Some(1)
    );
    assert_eq!(research[0]["claims"][0]["text"], json!(external_claim));
    assert_eq!(research[0]["conveyor_claims"][0]["text"], json!(repo_claim));

    let merged = call_no_github(
        &pg,
        &seeded,
        "blog.dossier_merge",
        json!({
            "documents": [],
            "research": research,
            "meta": {
                "slug": "visual-management-visible-without-asking",
                "title": "Conveyor makes the state of AI work visible on its boards without asking anyone.",
                "series": "origins",
                "rqs": ["RQ-8:context"]
            }
        }),
    )
    .await
    .expect("merge");
    assert_eq!(merged.status, 201, "{}", merged.body);
    let toml = merged.body["output"]["dossier"]["toml"]
        .as_str()
        .expect("toml");
    let dossier = Dossier::parse_toml(toml).expect("dossier parses");
    let source = dossier.source.first().expect("source");
    assert_eq!(source.id, "imai-gemba-kaizen");
    assert_eq!(
        source.claim.len(),
        1,
        "only the external claim stays under the source"
    );
    assert_eq!(source.claim[0].text, external_claim);
    assert!(!source.claim.iter().any(|claim| {
        claim
            .sections
            .as_deref()
            .is_some_and(conveyor_blog::is_repository_locator)
    }));
    let conveyor = dossier.conveyor_claim.first().expect("conveyor claim");
    let stable = conveyor.stable_id.clone().expect("stable id assigned");
    assert_eq!(conveyor.text, repo_claim);
    let artefact = dossier.artefact.first().expect("artefact");
    assert_eq!(artefact.claim, stable);
    assert_eq!(artefact.kind.as_deref(), Some("repo_path"));
    assert_eq!(artefact.reference, "docs/design/GEMBA-WALK-PRESENCE.md");
    assert_eq!(artefact.date, "2026-12-19");
}

/// `@verify=B023PILOT.6` — merge reads the repository document a repo_path artefact names and
/// attaches its header status/document date to the artefact note while keeping the observation
/// date.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn merge_reads_repo_path_status_and_document_date() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-b023p6", "alice", "Alice").await;
    let stub = blog_support::GitHubStub::start().await;
    stub.set_file("docs/design/GEMBA-WALK-PRESENCE.md", DESIGN_DOC);
    let dossier_toml = r#"
[meta]
slug = "visual-management-visible-without-asking"
title = "Conveyor makes the state of AI work visible on its boards without asking anyone."

[[conveyor_claim]]
text = "Presence is a computed read projected from live run and lease state, never a stored heartbeat."

[[artefact]]
claim = "Presence is a computed read projected from live run and lease state, never a stored heartbeat."
kind = "repo_path"
ref = "docs/design/GEMBA-WALK-PRESENCE.md"
date = "2026-12-19"
"#;
    let merged = call_with_github(
        &pg,
        &seeded,
        &stub,
        "blog.dossier_merge",
        json!({"documents": [{"toml": dossier_toml}]}),
    )
    .await
    .expect("merge");
    assert_eq!(merged.status, 201, "{}", merged.body);
    let toml = merged.body["output"]["dossier"]["toml"]
        .as_str()
        .expect("toml");
    let dossier = Dossier::parse_toml(toml).expect("dossier parses");
    let artefact = dossier.artefact.first().expect("artefact");
    assert_eq!(artefact.date, "2026-12-19", "observation date stays");
    let note = artefact.note.as_deref().expect("metadata note");
    assert!(note.contains("capture_status=design"), "{note}");
    assert!(note.contains("capture_date=2026-12-02"), "{note}");
}

/// `@verify=B023PILOT.7` — compose and merge drop process-leak open questions (the live
/// SPEC_V2.md truncation note) while keeping content questions.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn compose_and_merge_drop_process_leak_open_questions() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-b023p7", "alice", "Alice").await;
    let capture_id = store_capture(&pg, &seeded, LEAN_BODY, LEAN_URL).await;
    let leak = "The SPEC_V2.md §4.7 computed queues section was truncated in the document read and could not be fully verified for its specific content about visual management alignment with Gemba Kaizen principles.";
    let content = "Does the design cover tenant isolation for the presence stream?";
    let external_claim =
        "Visual management places work status in plain view so status is understood at a glance.";
    let model = json!({
        "source_id": "imai-gemba-kaizen",
        "kind": "secondary",
        "capture": {"document_id": capture_id.to_string(), "url": LEAN_URL},
        "claims": [{"text": external_claim, "locator": "Visual Management definition"}],
        "artefacts": [],
        "open_questions": [leak, content]
    });
    let composed = call_no_github(
        &pg,
        &seeded,
        "blog.research_compose",
        json!({
            "items": [{"output": model.to_string()}],
            "plan": [{
                "id": "research-1",
                "question": "RQ-8:supports",
                "source_ids": ["imai-gemba-kaizen"],
                "artefact_ids": [],
                "sources": "imai-gemba-kaizen",
                "artefacts": ""
            }],
            "sources": ["imai-gemba-kaizen"]
        }),
    )
    .await
    .expect("compose");
    assert_eq!(composed.status, 200, "{}", composed.body);
    let research = composed.body["output"]["research"].clone();
    assert_eq!(research[0]["open_questions"], json!([content]));

    // Merge also filters a process-leak question handed directly to it.
    let direct = json!({
        "source_id": "imai-gemba-kaizen",
        "kind": "secondary",
        "capture": {"document_id": capture_id.to_string(), "url": LEAN_URL},
        "claims": [{"text": external_claim, "locator": "Visual Management definition"}],
        "open_questions": [leak, content]
    });
    let merged = call_no_github(
        &pg,
        &seeded,
        "blog.dossier_merge",
        json!({
            "documents": [],
            "research": [direct],
            "meta": {"slug": "open-questions", "title": "Open questions"}
        }),
    )
    .await
    .expect("merge");
    assert_eq!(merged.status, 201, "{}", merged.body);
    let toml = merged.body["output"]["dossier"]["toml"]
        .as_str()
        .expect("toml");
    let dossier = Dossier::parse_toml(toml).expect("dossier parses");
    let texts: Vec<&str> = dossier
        .open_question
        .iter()
        .map(|question| question.text.as_str())
        .collect();
    assert_eq!(texts, vec![content]);
}

/// `@verify=B023DET.4` — a Wayback URL locator produces no bogus chapter metadata and a
/// captured-page word-count open question is dropped at the merge seam.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn wayback_locator_and_bare_word_count_open_question_have_no_debris() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-b023det4", "alice", "Alice").await;
    let capture_id = store_capture(&pg, &seeded, LEAN_BODY, WAYBACK_URL).await;
    let question = "What does visual management mean beyond the lean.org definition, given the captured page returned only 44 words?";
    let content = "How does a daily management system sustain a visible board when the team is distributed across sites?";
    let merged = call_no_github(
        &pg,
        &seeded,
        "blog.dossier_merge",
        json!({
            "documents": [],
            "research": [{
                "source_id": "imai-gemba-kaizen",
                "kind": "secondary",
                "capture": {"document_id": capture_id.to_string(), "url": WAYBACK_URL},
                "claims": [{"text": LEAN_BODY, "locator": WAYBACK_URL}],
                "open_questions": [question, content]
            }],
            "meta": {"slug": "wayback-locator", "title": "Wayback locator"}
        }),
    )
    .await
    .unwrap_or_else(|error| {
        panic!(
            "blog.dossier_merge refused: {} — {}",
            error.code, error.detail
        )
    });
    assert_eq!(merged.status, 201, "{}", merged.body);
    let toml = merged.body["output"]["dossier"]["toml"]
        .as_str()
        .expect("toml");
    let dossier = Dossier::parse_toml(toml).expect("dossier parses");
    let claim = dossier
        .source
        .first()
        .expect("source")
        .claim
        .first()
        .expect("source claim");
    assert_eq!(
        claim.chapters, "",
        "the Wayback URL must not synthesize chapters: {claim:?}"
    );
    assert_eq!(
        claim.pages, None,
        "the Wayback URL must not synthesize pages: {claim:?}"
    );
    assert_eq!(claim.sections.as_deref(), Some(WAYBACK_URL));
    let texts: Vec<&str> = dossier
        .open_question
        .iter()
        .map(|question| question.text.as_str())
        .collect();
    assert_eq!(
        texts,
        vec![content],
        "the bare word-count question is dropped and the content question stays"
    );
}

/// `@verify=B023PILOT.9` — a claim asserting conveyor implementation under a short external
/// capture refuses claim_exceeds_capture with no dossier stored; a definition-only claim merges.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn merge_refuses_implementation_claim_under_external_capture() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-b023p9", "alice", "Alice").await;
    let capture_id = store_capture(&pg, &seeded, LEAN_BODY, LEAN_URL).await;
    let live_claim = "Visual management in Lean makes work status and abnormalities immediately visible to observers, enabling rapid response — the conveyor implements this through computed queues that project live work state without a separate storage layer.";
    let before: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM document WHERE tenant_id = $1 AND kind = 'export' AND meta->>'format' = 'blog-dossier'",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("count dossiers");
    let refused = call_no_github(
        &pg,
        &seeded,
        "blog.dossier_merge",
        json!({
            "documents": [],
            "research": [{
                "source_id": "imai-gemba-kaizen",
                "kind": "secondary",
                "capture": {"document_id": capture_id.to_string(), "url": LEAN_URL},
                "claims": [{"text": live_claim, "locator": LEAN_URL}]
            }],
            "meta": {"slug": "capture-grounding", "title": "Capture grounding"}
        }),
    )
    .await
    .expect_err("the implementation claim exceeds the capture");
    assert_eq!(refused.status, 422, "{refused:?}");
    assert_eq!(refused.code, "claim_exceeds_capture", "{refused:?}");
    let after: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM document WHERE tenant_id = $1 AND kind = 'export' AND meta->>'format' = 'blog-dossier'",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("count dossiers");
    assert_eq!(after, before, "a refused merge stores no dossier");

    let definition = "Visual management places tools, parts, production activities and indicators in plain view so work status is understood at a glance.";
    let merged = call_no_github(
        &pg,
        &seeded,
        "blog.dossier_merge",
        json!({
            "documents": [],
            "research": [{
                "source_id": "imai-gemba-kaizen",
                "kind": "secondary",
                "capture": {"document_id": capture_id.to_string(), "url": LEAN_URL},
                "claims": [{"text": definition, "locator": "Visual Management definition"}]
            }],
            "meta": {"slug": "capture-grounding", "title": "Capture grounding"}
        }),
    )
    .await
    .expect("definition-only claim merges");
    assert_eq!(merged.status, 201, "{}", merged.body);
}

/// `@verify=B023RUN2.4` — the merged dossier carries the effective contract RQs: design-only
/// evidence downgrades the brief's `RQ-8:supports` to `RQ-8:context` in both the merged dossier
/// `[meta].rqs` and `blog.contract_build`, an observed dossier keeps `supports`, and a mismatched
/// supplied dossier is refused `dossier_rqs_incoherent`.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn merge_normalizes_dossier_rqs_to_effective_contract_stances() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-b023run2rq", "alice", "Alice").await;
    let vocabulary = serde_json::to_value(homepage_vocabulary()).expect("vocabulary JSON");

    let design_with_rqs = DESIGN_CONTRACT_DOSSIER
        .replace(
            "title = \"Conveyor makes the state of AI work visible on its boards without asking anyone.\"",
            "title = \"Conveyor makes the state of AI work visible on its boards without asking anyone.\"\nrqs = [\"RQ-8:supports\"]",
        )
        .replace(
            "claim = \"c222222222222\"",
            "claim = \"Presence is a computed read projected from live run and lease state, never a stored heartbeat.\"",
        );
    let legacy_design_dossier = design_with_rqs.clone();
    let merged = call_no_github(
        &pg,
        &seeded,
        "blog.dossier_merge",
        json!({"documents": [{"toml": design_with_rqs}]}),
    )
    .await
    .expect("design dossier merge");
    assert_eq!(merged.status, 201, "{}", merged.body);
    let design_toml = merged.body["output"]["dossier"]["toml"]
        .as_str()
        .expect("merged dossier toml");
    let design_dossier = Dossier::parse_toml(design_toml).expect("merged dossier parses");
    assert_eq!(
        design_dossier.meta.rqs,
        vec!["RQ-8:context".to_owned()],
        "design-only evidence downgrades supports to context in the merged dossier [meta]"
    );

    let manifest = json!({
        "title": "How visual management sets the pace",
        "description": "A development note on how visual management sets the pace of the whole line and which local efficiencies do not transfer to it.",
        "roles": "principal-admin:primary",
        "topics": "throughput, determinism",
        "evidence": "demonstrated",
        "share_text": "Visual management sets the pace of the whole line. #throughput"
    });
    let contract_input = json!({
        "vocabulary": vocabulary.clone(),
        "manifest": manifest,
        "slug": "visual-management-visible-without-asking",
        "claim": "Conveyor makes the state of AI work visible on its boards without asking anyone.",
        "series": "origins",
        "audience": "leader",
        "rqs": ["RQ-8:supports"],
        "sources": ["msp-5"],
        "dossier_toml": design_toml,
        "published": "2026-12-19",
        "updated": "2026-12-19",
    });
    let contract = call_no_github(&pg, &seeded, "blog.contract_build", contract_input.clone())
        .await
        .unwrap_or_else(|error| {
            panic!("contract_build refused: {} — {}", error.code, error.detail)
        });
    assert_eq!(contract.status, 200, "{}", contract.body);
    assert_eq!(contract.body["output"]["evidence"], json!("hypothesis"));
    assert_eq!(contract.body["output"]["rqs"], json!("RQ-8:context"));
    assert_eq!(
        design_dossier.meta.rqs,
        vec![
            contract.body["output"]["rqs"]
                .as_str()
                .expect("contract rqs")
                .to_owned()
        ],
        "merged dossier [meta].rqs and contract rqs agree"
    );

    // An observed (dated metric) dossier keeps the brief's supports stance in both places.
    let observed_with_rqs = r#"
[meta]
slug = "visual-management-visible-without-asking"
title = "Conveyor makes the state of AI work visible on its boards without asking anyone."
rqs = ["RQ-8:supports"]

[[source]]
id = "msp-5"
kind = "secondary"

[[source.claim]]
text = "Visual management places work status in plain view so status is understood at a glance."
kind = "secondary"
chapters = "ch. 1"

[[conveyor_claim]]
text = "A measured result."
stable_id = "c333333333333"

[[artefact]]
claim = "A measured result."
kind = "metric"
ref = "metric:rework-rate"
date = "2026-12-19"
"#;
    let observed_merged = call_no_github(
        &pg,
        &seeded,
        "blog.dossier_merge",
        json!({"documents": [{"toml": observed_with_rqs}]}),
    )
    .await
    .expect("observed dossier merge");
    assert_eq!(observed_merged.status, 201, "{}", observed_merged.body);
    let observed_toml = observed_merged.body["output"]["dossier"]["toml"]
        .as_str()
        .expect("merged observed toml");
    let observed_dossier = Dossier::parse_toml(observed_toml).expect("observed dossier parses");
    assert_eq!(
        observed_dossier.meta.rqs,
        vec!["RQ-8:supports".to_owned()],
        "an observed dossier keeps supports"
    );
    let mut observed_contract_input = contract_input.clone();
    observed_contract_input["manifest"]["evidence"] = json!("measured");
    observed_contract_input["dossier_toml"] = json!(observed_toml);
    let observed_contract =
        call_no_github(&pg, &seeded, "blog.contract_build", observed_contract_input)
            .await
            .expect("observed contract_build");
    assert_eq!(observed_contract.status, 200, "{}", observed_contract.body);
    assert_eq!(
        observed_contract.body["output"]["rqs"],
        json!("RQ-8:supports")
    );
    assert_eq!(observed_dossier.meta.rqs, vec!["RQ-8:supports".to_owned()]);

    // A legacy dossier whose [meta].rqs was not normalized would disagree with the effective
    // contract rqs; contract_build refuses it fast rather than letting review fail later.
    let mut legacy_contract_input = contract_input;
    legacy_contract_input["dossier_toml"] = json!(legacy_design_dossier);
    let mismatch = call_no_github(&pg, &seeded, "blog.contract_build", legacy_contract_input)
        .await
        .expect_err("a mismatched dossier rqs is refused");
    assert_eq!(mismatch.status, 422, "{mismatch:?}");
    assert!(
        mismatch
            .errors
            .iter()
            .any(|error| { error.field == "rqs" && error.code == "dossier_rqs_incoherent" }),
        "the refusal names dossier_rqs_incoherent: {:?}",
        mismatch.errors
    );
    let mismatch_detail = mismatch
        .errors
        .iter()
        .find(|error| error.code == "dossier_rqs_incoherent")
        .map(|error| error.detail.as_str())
        .unwrap_or("");
    assert!(
        mismatch_detail.contains("RQ-8:context") && mismatch_detail.contains("RQ-8:supports"),
        "the refusal names both stance lists: {mismatch_detail}"
    );
}

/// The real PR #354 LEI capture text, without the words the rejected claim adds.
const REAL_LEI_CAPTURE: &str = "Visual Management - Lean Enterprise Institute\nVisual Management\nThe placement in plain view of all tools, parts, production activities, and indicators of production system performance, so the status of the system can be understood at a glance by everyone involved.\nSee:\nAndon\n;\nJidoka";

/// `@verify=B023FID.2` — `blog.dossier_merge` refuses an external claim that adds content absent
/// from the capture (naming the unsupported terms) with no dossier stored; a faithful definition
/// claim merges, and a capture with no supplied claims gets a deterministic verbatim claim.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn merge_refuses_external_claim_unsupported_by_capture() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-b023-fidelity", "alice", "Alice").await;
    let capture_id = store_capture(&pg, &seeded, REAL_LEI_CAPTURE, LEAN_URL).await;
    let before: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM document WHERE tenant_id = $1 AND kind = 'export' AND meta->>'format' = 'blog-dossier'",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("count dossiers");
    let bad_claim = "Visual management is defined by the Lean Enterprise Institute as a technique that makes information visible so that problems and status can be understood at a glance by anyone in the workplace.";
    let refused = call_no_github(
        &pg,
        &seeded,
        "blog.dossier_merge",
        json!({
            "documents": [],
            "research": [{
                "source_id": "imai-gemba-kaizen",
                "kind": "secondary",
                "capture": {"document_id": capture_id.to_string(), "url": LEAN_URL},
                "claims": [{"text": bad_claim, "locator": LEAN_URL}]
            }],
            "meta": {"slug": "fidelity-refusal", "title": "Fidelity refusal"}
        }),
    )
    .await
    .expect_err("an ungrounded external claim refuses");
    assert_eq!(refused.status, 422, "{refused:?}");
    assert_eq!(refused.code, "claim_not_grounded_in_capture", "{refused:?}");
    for term in [
        "technique",
        "problems",
        "workplace",
        "information",
        "visible",
        "makes",
    ] {
        assert!(
            refused.detail.contains(term),
            "the refusal names unsupported term {term:?}: {}",
            refused.detail
        );
    }
    let after: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM document WHERE tenant_id = $1 AND kind = 'export' AND meta->>'format' = 'blog-dossier'",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("count dossiers");
    assert_eq!(after, before, "a refused merge stores no dossier");

    // The faithful baseline paraphrase merges.
    let faithful = "The Lean Enterprise Institute's published lexicon defines visual management as the placement in plain view of all tools, parts, production activities, and indicators of production system performance, so the status of the system can be understood at a glance by everyone involved.";
    let merged = call_no_github(
        &pg,
        &seeded,
        "blog.dossier_merge",
        json!({
            "documents": [],
            "research": [{
                "source_id": "imai-gemba-kaizen",
                "kind": "secondary",
                "capture": {"document_id": capture_id.to_string(), "url": LEAN_URL},
                "claims": [{"text": faithful, "locator": LEAN_URL}]
            }],
            "meta": {"slug": "fidelity-pass", "title": "Fidelity pass"}
        }),
    )
    .await
    .expect("a faithful paraphrase merges");
    assert_eq!(merged.status, 201, "{}", merged.body);

    // No supplied claims: compose deterministically extracts one verbatim claim from the capture.
    let composed = call_no_github(
        &pg,
        &seeded,
        "blog.research_compose",
        json!({
            "items": [{"output": serde_json::to_string(&json!({
                "source_id": "imai-gemba-kaizen",
                "kind": "secondary",
                "capture": {"document_id": capture_id.to_string(), "url": LEAN_URL},
                "claims": []
            })).expect("json")}],
            "plan": [{
                "id": "research-1",
                "question": "RQ-8:context",
                "source_ids": ["imai-gemba-kaizen"],
                "artefact_ids": [],
                "sources": "imai-gemba-kaizen",
                "artefacts": ""
            }],
            "sources": ["imai-gemba-kaizen"]
        }),
    )
    .await
    .expect("compose with empty claims extracts one");
    assert_eq!(composed.status, 200, "{}", composed.body);
    let extracted = &composed.body["output"]["research"][0]["claims"][0];
    assert!(
        extracted["text"]
            .as_str()
            .is_some_and(|text| text.starts_with("The placement in plain view")),
        "the extracted claim is the capture definition sentence: {extracted}"
    );
    assert_eq!(extracted["locator"], json!(LEAN_URL));

    // Merge of a claimless reference also extracts a claim and stores the dossier.
    let merged_extracted = call_no_github(
        &pg,
        &seeded,
        "blog.dossier_merge",
        json!({
            "documents": [],
            "research": [{
                "source_id": "imai-gemba-kaizen",
                "kind": "secondary",
                "capture": {"document_id": capture_id.to_string(), "url": LEAN_URL},
                "claims": []
            }],
            "meta": {"slug": "claims-extracted", "title": "Claims extracted"}
        }),
    )
    .await
    .expect("a claimless reference merges with an extracted claim");
    assert_eq!(merged_extracted.status, 201, "{}", merged_extracted.body);
    let toml = merged_extracted.body["output"]["dossier"]["toml"]
        .as_str()
        .expect("toml");
    assert!(
        toml.contains("The placement in plain view"),
        "the stored dossier carries the extracted verbatim claim: {toml}"
    );
}

/// `@verify=B023SUB.2` — the measured B-023 retry thin attribution claim gets the captured
/// definition sentence deterministically in compose and merge, while a faithful paraphrase keeps
/// its single claim.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn compose_and_merge_add_captured_definition_for_thin_claim() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-b023sub2", "alice", "Alice").await;
    let capture_id = store_capture(&pg, &seeded, REAL_LEI_CAPTURE, LEAN_URL).await;
    let thin = "Visual Management is a term defined in the Lean Enterprise Institute lexicon.";
    let plan = json!([{
        "id": "research-1",
        "question": "RQ-8:context",
        "source_ids": ["imai-gemba-kaizen"],
        "artefact_ids": [],
        "sources": "imai-gemba-kaizen",
        "artefacts": ""
    }]);
    let model = json!({
        "source_id": "imai-gemba-kaizen",
        "kind": "secondary",
        "capture": {"document_id": capture_id.to_string(), "url": LEAN_URL},
        "claims": [{"text": thin, "locator": LEAN_URL}]
    });
    let composed = call_no_github(
        &pg,
        &seeded,
        "blog.research_compose",
        json!({
            "items": [{"output": model.to_string()}],
            "plan": plan.clone(),
            "sources": ["imai-gemba-kaizen"]
        }),
    )
    .await
    .expect("compose accepts the thin attribution claim");
    assert_eq!(composed.status, 200, "{}", composed.body);
    let research = composed.body["output"]["research"].clone();
    let claims = research[0]["claims"].as_array().expect("composed claims");
    assert_eq!(
        claims.len(),
        2,
        "the thin claim and the captured definition are both present: {claims:?}"
    );
    assert_eq!(claims[0]["text"], json!(thin));
    let definition = claims[1]["text"].as_str().expect("definition text");
    assert!(
        definition.starts_with("The placement in plain view"),
        "the appended claim is the captured definition sentence: {definition:?}"
    );
    assert_eq!(claims[1]["locator"], json!(LEAN_URL));

    let merged = call_no_github(
        &pg,
        &seeded,
        "blog.dossier_merge",
        json!({
            "documents": [],
            "research": research,
            "meta": {"slug": "visual-management-visible-without-asking", "title": "Visual management visible without asking"}
        }),
    )
    .await
    .expect("the composed research merges");
    assert_eq!(merged.status, 201, "{}", merged.body);
    let toml = merged.body["output"]["dossier"]["toml"]
        .as_str()
        .expect("toml");
    let dossier = Dossier::parse_toml(toml).expect("dossier parses");
    let source = dossier.source.first().expect("source");
    assert_eq!(source.claim.len(), 2, "{toml}");
    assert_eq!(source.claim[0].text, thin);
    assert!(
        source.claim[1]
            .text
            .starts_with("The placement in plain view"),
        "{toml}"
    );
    assert_eq!(source.claim[1].url.as_deref(), Some(LEAN_URL));

    // A direct merge (without compose) carries the same deterministic addition.
    let direct = call_no_github(
        &pg,
        &seeded,
        "blog.dossier_merge",
        json!({
            "documents": [],
            "research": [{
                "source_id": "imai-gemba-kaizen",
                "kind": "secondary",
                "capture": {"document_id": capture_id.to_string(), "url": LEAN_URL},
                "claims": [{"text": thin, "locator": LEAN_URL}]
            }],
            "meta": {"slug": "thin-direct-merge", "title": "Thin direct merge"}
        }),
    )
    .await
    .expect("a direct thin merge adds the definition");
    assert_eq!(direct.status, 201, "{}", direct.body);
    let direct_toml = direct.body["output"]["dossier"]["toml"]
        .as_str()
        .expect("toml");
    let direct_dossier = Dossier::parse_toml(direct_toml).expect("dossier parses");
    let direct_source = direct_dossier.source.first().expect("source");
    assert_eq!(direct_source.claim.len(), 2, "{direct_toml}");
    assert!(
        direct_source
            .claim
            .iter()
            .any(|claim| claim.text.starts_with("The placement in plain view")),
        "{direct_toml}"
    );

    // A faithful paraphrase keeps one claim; no duplicate definition is appended.
    let faithful = "The Lean Enterprise Institute's published lexicon defines visual management as the placement in plain view of all tools, parts, production activities, and indicators of production system performance, so the status of the system can be understood at a glance by everyone involved.";
    let faithful_model = json!({
        "source_id": "imai-gemba-kaizen",
        "kind": "secondary",
        "capture": {"document_id": capture_id.to_string(), "url": LEAN_URL},
        "claims": [{"text": faithful, "locator": LEAN_URL}]
    });
    let composed_faithful = call_no_github(
        &pg,
        &seeded,
        "blog.research_compose",
        json!({
            "items": [{"output": faithful_model.to_string()}],
            "plan": plan,
            "sources": ["imai-gemba-kaizen"]
        }),
    )
    .await
    .expect("compose accepts the faithful paraphrase");
    assert_eq!(composed_faithful.status, 200, "{}", composed_faithful.body);
    let faithful_claims = composed_faithful.body["output"]["research"][0]["claims"]
        .as_array()
        .expect("faithful claims");
    assert_eq!(
        faithful_claims.len(),
        1,
        "a faithful paraphrase needs no duplicate claim: {faithful_claims:?}"
    );
    assert_eq!(faithful_claims[0]["text"], json!(faithful));
}

/// `@verify=B023CMP.3` — the run-01a2a119 artefact-only shape (claims holding only the captured
/// lean.org definition, two repo_path artefacts carrying design-doc claims in `artefact.claim`,
/// and no `conveyor_claims`) composes into canonical research and merges through
/// `normalize_research_entry` / `blog.dossier_merge` with no model retry; the claims-list,
/// conveyor_claims-list and artefact-only shapes produce byte-identical dossiers.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn artefact_only_repo_claims_compose_and_merge_deterministically() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-b023cmp3", "alice", "Alice").await;
    let capture_id = store_capture(&pg, &seeded, LEAN_BODY, LEAN_URL).await;
    let external_claim = "Visual management places tools, parts, production activities and indicators in plain view so work status is understood at a glance.";
    let presence_claim = "Presence is a computed read projected from live run and lease state, never a stored heartbeat.";
    let stream_claim = "Presence is published on a tenant-wide SSE topic on every run transition, making work flow visible in real time.";
    let repo_path = "docs/design/GEMBA-WALK-PRESENCE.md";
    let presence_locator = format!("{repo_path} §1 Presence");
    let stream_locator = format!("{repo_path} §2 The stream");
    let artefacts = json!([
        {"claim": presence_claim, "kind": "repo_path", "ref": repo_path, "date": "2026-12-19"},
        {"claim": stream_claim, "kind": "repo_path", "ref": repo_path, "date": "2026-12-19"}
    ]);
    let external = json!({"text": external_claim, "locator": "Visual Management definition"});
    let base = json!({
        "source_id": "imai-gemba-kaizen",
        "kind": "secondary",
        "capture": {"document_id": capture_id.to_string(), "url": LEAN_URL},
        "open_questions": []
    });
    let mut claims_list = base.clone();
    claims_list["claims"] = json!([
        external.clone(),
        {"text": presence_claim, "locator": presence_locator.clone()},
        {"text": stream_claim, "locator": stream_locator.clone()}
    ]);
    claims_list["artefacts"] = artefacts.clone();
    let mut conveyor_list = base.clone();
    conveyor_list["claims"] = json!([external.clone()]);
    conveyor_list["conveyor_claims"] = json!([
        {"text": presence_claim, "locator": presence_locator.clone()},
        {"text": stream_claim, "locator": stream_locator.clone()}
    ]);
    conveyor_list["artefacts"] = artefacts.clone();
    let mut artefact_only = base;
    artefact_only["claims"] = json!([external]);
    artefact_only["artefacts"] = artefacts.clone();

    let plan = json!([{
        "id": "research-1",
        "question": "RQ-8:supports",
        "source_ids": ["imai-gemba-kaizen"],
        "artefact_ids": [
            format!("nonagenticai/conveyor {repo_path} §1 Presence"),
            format!("nonagenticai/conveyor {repo_path} §2 The stream")
        ],
        "sources": "imai-gemba-kaizen",
        "artefacts": format!("nonagenticai/conveyor {repo_path} §1 Presence, nonagenticai/conveyor {repo_path} §2 The stream")
    }]);
    let meta = json!({
        "slug": "visual-management-visible-without-asking",
        "title": "Conveyor makes the state of AI work visible on its boards without asking anyone.",
        "series": "origins",
        "rqs": ["RQ-8:context"]
    });

    let mut research_by_shape = Vec::new();
    let mut dossiers = Vec::new();
    for (label, entry) in [
        ("claims-list", claims_list),
        ("conveyor_claims-list", conveyor_list),
        ("artefact-only", artefact_only),
    ] {
        let composed = call_no_github(
            &pg,
            &seeded,
            "blog.research_compose",
            json!({
                "items": [{"output": entry.to_string()}],
                "plan": plan.clone(),
                "sources": ["imai-gemba-kaizen"]
            }),
        )
        .await
        .unwrap_or_else(|error| {
            panic!("{label} compose refused: {} — {}", error.code, error.detail)
        });
        assert_eq!(composed.status, 200, "{label}: {}", composed.body);
        let research = composed.body["output"]["research"][0].clone();
        assert_eq!(
            research["claims"].as_array().map(Vec::len),
            Some(1),
            "{label}: only the external claim stays in claims: {research}"
        );
        assert_eq!(
            research["claims"][0]["text"],
            json!(external_claim),
            "{label}"
        );
        assert_eq!(
            research["conveyor_claims"].as_array().map(Vec::len),
            Some(2),
            "{label}: both repo-path claims are conveyor_claims: {research}"
        );
        research_by_shape.push((label, research.clone()));

        let merged = call_no_github(
            &pg,
            &seeded,
            "blog.dossier_merge",
            json!({"documents": [], "research": [research], "meta": meta.clone()}),
        )
        .await
        .unwrap_or_else(|error| panic!("{label} merge refused: {} — {}", error.code, error.detail));
        assert_eq!(merged.status, 201, "{label}: {}", merged.body);
        let toml = merged.body["output"]["dossier"]["toml"]
            .as_str()
            .expect("toml")
            .to_owned();
        let sha = merged.body["output"]["dossier"]["sha256"]
            .as_str()
            .expect("sha256")
            .to_owned();
        let dossier = Dossier::parse_toml(&toml).expect("merged dossier parses");
        let source = dossier.source.first().expect("the captured source");
        assert_eq!(source.id, "imai-gemba-kaizen");
        assert_eq!(source.claim.len(), 1, "{label}: one external source claim");
        assert_eq!(source.claim[0].text, external_claim, "{label}");
        assert!(
            !source.claim.iter().any(|claim| {
                claim.text == presence_claim
                    || claim.text == stream_claim
                    || claim
                        .sections
                        .as_deref()
                        .is_some_and(conveyor_blog::is_repository_locator)
            }),
            "{label}: no repository-path claim is under the subscription source"
        );
        assert_eq!(
            dossier.conveyor_claim.len(),
            2,
            "{label}: two conveyor claims"
        );
        for claim in &dossier.conveyor_claim {
            assert!(
                claim
                    .stable_id
                    .as_deref()
                    .is_some_and(|id| id.starts_with('c') && id.len() == 13),
                "{label}: conveyor claim stable id: {claim:?}"
            );
        }
        let presence = dossier
            .conveyor_claim
            .iter()
            .find(|claim| claim.text == presence_claim)
            .expect("presence conveyor claim");
        let presence_id = presence.stable_id.as_deref().expect("stable id");
        assert_eq!(dossier.artefact.len(), 2, "{label}: two artefacts");
        assert!(
            dossier
                .artefact
                .iter()
                .any(|artefact| artefact.claim == presence_id
                    && artefact.kind.as_deref() == Some("repo_path")
                    && artefact.reference == repo_path),
            "{label}: the repo_path artefact names the conveyor claim stable id"
        );
        dossiers.push((label, sha, toml));
    }

    for (index, (label, research)) in research_by_shape.iter().enumerate() {
        assert_eq!(
            research, &research_by_shape[0].1,
            "{label} canonical research equals claims-list"
        );
        let _ = index;
    }
    for (label, sha, toml) in &dossiers {
        assert_eq!(
            sha, &dossiers[0].1,
            "{label} dossier sha256 equals claims-list"
        );
        assert_eq!(
            toml, &dossiers[0].2,
            "{label} dossier toml equals claims-list"
        );
    }
}

/// `@verify=B023CMP.4` — a direct `blog.dossier_merge` research reference whose artefact claim is
/// missing from `claims` and `conveyor_claims` refuses 422 `artefact_claim_unresolved` naming the
/// source, artefact index/kind/ref/date and missing claim text/id, and pointing at `claims` /
/// `conveyor_claims` as the declaration arrays.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn dossier_merge_unresolved_artefact_names_artefact_and_claim() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-b023cmp4", "alice", "Alice").await;
    let capture_id = store_capture(&pg, &seeded, LEAN_BODY, LEAN_URL).await;
    let external_claim = "Visual management places tools, parts, production activities and indicators in plain view so work status is understood at a glance.";
    let meta = json!({"slug": "unresolved-artefact", "title": "Unresolved artefact"});

    let missing_metric = call_no_github(
        &pg,
        &seeded,
        "blog.dossier_merge",
        json!({
            "documents": [],
            "research": [{
                "source_id": "imai-gemba-kaizen",
                "kind": "secondary",
                "capture": {"document_id": capture_id.to_string(), "url": LEAN_URL},
                "claims": [{"text": external_claim, "locator": "Visual Management definition"}],
                "artefacts": [{
                    "claim": "A measured result.",
                    "kind": "metric",
                    "ref": "metric:rework-rate",
                    "date": "2026-12-19"
                }]
            }],
            "meta": meta.clone()
        }),
    )
    .await
    .expect_err("an unresolved metric artefact refuses");
    assert_eq!(missing_metric.status, 422, "{missing_metric:?}");
    assert_eq!(
        missing_metric.code, "artefact_claim_unresolved",
        "{missing_metric:?}"
    );
    for marker in [
        "imai-gemba-kaizen",
        "artefact[0]",
        "metric",
        "metric:rework-rate",
        "2026-12-19",
        "A measured result.",
        "claims",
        "conveyor_claims",
    ] {
        assert!(
            missing_metric.detail.contains(marker),
            "detail {:?} names {marker:?}",
            missing_metric.detail
        );
    }

    // Direct merge consumes the canonical form: a repo_path artefact whose claim was never
    // promoted into conveyor_claims is refused in detail rather than guessed.
    let repo_claim = "Presence is a computed read projected from live run and lease state, never a stored heartbeat.";
    let missing_repo = call_no_github(
        &pg,
        &seeded,
        "blog.dossier_merge",
        json!({
            "documents": [],
            "research": [{
                "source_id": "imai-gemba-kaizen",
                "kind": "secondary",
                "capture": {"document_id": capture_id.to_string(), "url": LEAN_URL},
                "claims": [{"text": external_claim, "locator": "Visual Management definition"}],
                "artefacts": [{
                    "claim": repo_claim,
                    "kind": "repo_path",
                    "ref": "docs/design/GEMBA-WALK-PRESENCE.md",
                    "date": "2026-12-19"
                }]
            }],
            "meta": meta.clone()
        }),
    )
    .await
    .expect_err("an unresolved repo_path artefact directly at merge refuses");
    assert_eq!(
        missing_repo.code, "artefact_claim_unresolved",
        "{missing_repo:?}"
    );
    for marker in [
        "artefact[0]",
        "repo_path",
        "docs/design/GEMBA-WALK-PRESENCE.md",
        "2026-12-19",
        repo_claim,
        "conveyor_claims",
    ] {
        assert!(
            missing_repo.detail.contains(marker),
            "detail {:?} names {marker:?}",
            missing_repo.detail
        );
    }
}

const SPEC_V2_DOC: &str = "# SPEC V2 — conveyor: the organisational operating model\n\nwhen in doubt take the least efficient route.\nPrelude line 1.\nPrelude line 2.\nPrelude line 3.\nPrelude line 4.\nPrelude line 5.\nPrelude line 6.\nPrelude line 7.\nPrelude line 8.\nPrelude line 9.\nPrelude line 10.\nPrelude line 11.\nPrelude line 12.\nPrelude line 13.\nPrelude line 14.\nPrelude line 15.\n**Date:** 2026-11-11 · **Status:** adopted 2026-11-26 · the V2 model is implemented and operating\n\n**Adoption record (2026-11-26).** This document is the adopted V2 operating model.\n";

/// `@verify=B023DSGN.3` — merge resolves a section-suffixed repo_path ref to docs/SPEC_V2.md,
/// keeps the observation date and attaches capture_status=adopted / capture_date=2026-11-11.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn merge_reads_spec_v2_header_status_and_document_date() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-b023dsgn3", "alice", "Alice").await;
    let stub = blog_support::GitHubStub::start().await;
    stub.set_file("docs/SPEC_V2.md", SPEC_V2_DOC);
    let dossier_toml = r#"
[meta]
slug = "visual-management-visible-without-asking"
title = "Conveyor makes the state of AI work visible on its boards without asking anyone."

[[conveyor_claim]]
text = "Conveyor's shared work surface is three computed reads over card, run and lease rows, with no separate table."

[[artefact]]
claim = "Conveyor's shared work surface is three computed reads over card, run and lease rows, with no separate table."
kind = "repo_path"
ref = "nonagenticai/conveyor docs/SPEC_V2.md, §4.7 Multiple org charts and the chain of command, at origin/main"
date = "2026-12-23"
"#;
    let merged = call_with_github(
        &pg,
        &seeded,
        &stub,
        "blog.dossier_merge",
        json!({"documents": [{"toml": dossier_toml}]}),
    )
    .await
    .expect("merge");
    assert_eq!(merged.status, 201, "{}", merged.body);
    let toml = merged.body["output"]["dossier"]["toml"]
        .as_str()
        .expect("toml");
    let dossier = Dossier::parse_toml(toml).expect("dossier parses");
    let artefact = dossier.artefact.first().expect("artefact");
    assert_eq!(artefact.date, "2026-12-23", "observation date stays");
    let note = artefact.note.as_deref().expect("metadata note");
    assert!(note.contains("capture_status=adopted"), "{note}");
    assert!(note.contains("capture_date=2026-11-11"), "{note}");
}

const SPEC_V2_COVERAGE_DOC: &str = "# SPEC V2 — conveyor: the organisational operating model\n\nwhen in doubt take the least efficient route.\nPrelude line 1.\nPrelude line 2.\nPrelude line 3.\nPrelude line 4.\nPrelude line 5.\nPrelude line 6.\nPrelude line 7.\nPrelude line 8.\nPrelude line 9.\nPrelude line 10.\nPrelude line 11.\nPrelude line 12.\nPrelude line 13.\nPrelude line 14.\nPrelude line 15.\n**Date:** 2026-11-11 · **Status:** adopted 2026-11-26 · the V2 model is implemented and operating\n\n**Adoption record (2026-11-26).** This document is the adopted V2 operating model.\n\n### 4.7 Multiple org charts and the chain of command\n\nEvery chart is a projection of the same rows, so no chart can drift from another.\n\nThe queues are computed reads over card, run and lease rows, with no stored queue table.\n";

fn spec_v2_brief_artefacts() -> Value {
    json!([
        "docs/SPEC_V2.md §4.7 computed queues",
        "docs/design/GEMBA-WALK-PRESENCE.md §1 Presence",
        "docs/design/GEMBA-WALK-PRESENCE.md §2 The stream"
    ])
}

fn spec_v2_plan() -> Value {
    json!([{
        "id": "research-1",
        "question": "RQ-8:supports",
        "source_ids": ["imai-gemba-kaizen"],
        "artefact_ids": [
            "docs/SPEC_V2.md §4.7 computed queues",
            "docs/design/GEMBA-WALK-PRESENCE.md §1 Presence",
            "docs/design/GEMBA-WALK-PRESENCE.md §2 The stream"
        ],
        "sources": "imai-gemba-kaizen",
        "artefacts": "docs/SPEC_V2.md §4.7 computed queues, docs/design/GEMBA-WALK-PRESENCE.md §1 Presence, docs/design/GEMBA-WALK-PRESENCE.md §2 The stream"
    }])
}

fn model_output_omitting_spec_v2(capture_id: Uuid) -> Value {
    let external_claim = "Visual management places tools, parts, production activities and indicators in plain view so work status is understood at a glance.";
    let presence_claim = "Presence is a computed read projected from live run and lease state, never a stored heartbeat.";
    let stream_claim = "Presence is published on a tenant-wide SSE topic on every run transition, making work flow visible in real time.";
    json!({
        "source_id": "imai-gemba-kaizen",
        "kind": "secondary",
        "capture": {"document_id": capture_id.to_string(), "url": LEAN_URL},
        "claims": [
            {"text": external_claim, "locator": "Visual Management definition"},
            {"text": presence_claim, "locator": "docs/design/GEMBA-WALK-PRESENCE.md §1 Presence"},
            {"text": stream_claim, "locator": "docs/design/GEMBA-WALK-PRESENCE.md §2 The stream"}
        ],
        "artefacts": [
            {
                "claim": presence_claim,
                "kind": "repo_path",
                "ref": "docs/design/GEMBA-WALK-PRESENCE.md",
                "date": "2026-12-19"
            },
            {
                "claim": stream_claim,
                "kind": "repo_path",
                "ref": "docs/design/GEMBA-WALK-PRESENCE.md",
                "date": "2026-12-19"
            }
        ],
        "open_questions": [
            "SPEC_V2.md §4.7 computed queues section was truncated in the document read and could not be fully verified."
        ]
    })
}

/// `@verify=B023ART.1` — a brief repo_path artefact `docs/SPEC_V2.md §4.7 computed queues`
/// omitted by the researcher gets a conveyor claim derived from the SPEC_V2 document and a
/// kind repo_path artefact whose ref canonicalizes to `docs/SPEC_V2.md` with no section suffix or
/// bogus locator, while the external source claim and GEMBA repo claims keep their split.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn brief_spec_v2_compose_adds_omitted_repo_path_artefact() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-b023cov1", "alice", "Alice").await;
    let stub = blog_support::GitHubStub::start().await;
    stub.set_file("docs/SPEC_V2.md", SPEC_V2_COVERAGE_DOC);
    let capture_id = store_capture(&pg, &seeded, LEAN_BODY, LEAN_URL).await;
    let model = model_output_omitting_spec_v2(capture_id);

    let composed = call_with_github(
        &pg,
        &seeded,
        &stub,
        "blog.research_compose",
        json!({
            "items": [{"output": model.to_string()}],
            "plan": spec_v2_plan(),
            "sources": ["imai-gemba-kaizen"],
            "artefacts": spec_v2_brief_artefacts()
        }),
    )
    .await
    .unwrap_or_else(|error| {
        panic!(
            "compose with brief artefacts refused: {} — {}",
            error.code, error.detail
        )
    });
    assert_eq!(composed.status, 200, "{}", composed.body);
    let research = composed.body["output"]["research"][0].clone();
    let open_questions = research["open_questions"]
        .as_array()
        .cloned()
        .unwrap_or_default();
    assert!(
        !open_questions.iter().any(|question| question
            .as_str()
            .is_some_and(|text| text.contains("SPEC_V2.md"))),
        "the SPEC_V2 process-leak open question is dropped: {research}"
    );
    let conveyor_claims = research["conveyor_claims"]
        .as_array()
        .expect("compose carries conveyor_claims");
    let spec_claim = conveyor_claims
        .iter()
        .find(|claim| {
            claim
                .get("text")
                .and_then(Value::as_str)
                .is_some_and(|text| {
                    let lower = text.to_ascii_lowercase();
                    lower.contains("computed") && lower.contains("queue")
                })
        })
        .unwrap_or_else(|| {
            panic!("the omitted SPEC_V2 brief artefact is covered by a document-derived conveyor claim: {conveyor_claims:?}")
        });
    let spec_claim_text = spec_claim["text"].as_str().expect("claim text").to_owned();
    assert!(
        spec_claim_text
            .starts_with("The adopted specification records a requirement, not a built state:"),
        "the adopted SPEC_V2 claim carries requirement-not-built framing: {spec_claim_text}"
    );
    assert_eq!(
        spec_claim["locator"],
        json!("docs/SPEC_V2.md"),
        "the conveyor claim locator is the canonical repository path without the section suffix"
    );
    let artefact = research["artefacts"]
        .as_array()
        .expect("compose carries artefacts")
        .iter()
        .find(|artefact| {
            artefact.get("kind").and_then(Value::as_str) == Some("repo_path")
                && artefact.get("ref").and_then(Value::as_str) == Some("docs/SPEC_V2.md")
        })
        .unwrap_or_else(|| panic!("the omitted SPEC_V2 repo_path artefact is added: {research}"));
    assert_eq!(artefact["claim"], json!(spec_claim_text));
    let note = artefact["note"].as_str().unwrap_or("");
    assert!(note.contains("capture_status=adopted"), "{note}");
    assert!(note.contains("capture_date=2026-11-11"), "{note}");
    assert!(
        !research["artefacts"]
            .as_array()
            .expect("artefacts")
            .iter()
            .any(|artefact| artefact
                .get("ref")
                .and_then(Value::as_str)
                .is_some_and(|reference| reference.contains("§4.7"))),
        "no artefact ref carries the section suffix or a bogus chapter locator: {research}"
    );
    assert_eq!(
        research["claims"].as_array().map(Vec::len),
        Some(1),
        "only the captured external claim stays under the source: {research}"
    );
    assert_eq!(
        research["claims"][0]["text"],
        json!(
            "Visual management places tools, parts, production activities and indicators in plain view so work status is understood at a glance."
        )
    );
}

/// `@verify=B023ART.2` — merge covers the brief repo_path artefact even when research output
/// omits it (including an empty research list), canonicalizes the ref to docs/SPEC_V2.md, keeps
/// the lean source claim and GEMBA repo_path claims separate, attaches adopted/2026-11-11
/// metadata, frames the claim as a requirement/specification, and invents no chapter locator.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn brief_spec_v2_merge_adds_omitted_repo_path_artefact_with_adopted_metadata() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-b023cov2", "alice", "Alice").await;
    let stub = blog_support::GitHubStub::start().await;
    stub.set_file("docs/SPEC_V2.md", SPEC_V2_COVERAGE_DOC);
    let capture_id = store_capture(&pg, &seeded, LEAN_BODY, LEAN_URL).await;
    let model = model_output_omitting_spec_v2(capture_id);
    let meta = json!({
        "slug": "visual-management-visible-without-asking",
        "title": "Conveyor makes the state of AI work visible on its boards without asking anyone.",
        "series": "origins",
        "rqs": ["RQ-8:context"]
    });

    let merged = call_with_github(
        &pg,
        &seeded,
        &stub,
        "blog.dossier_merge",
        json!({
            "documents": [],
            "research": [model],
            "artefacts": spec_v2_brief_artefacts(),
            "meta": meta.clone()
        }),
    )
    .await
    .unwrap_or_else(|error| {
        panic!(
            "merge with brief artefacts refused: {} — {}",
            error.code, error.detail
        )
    });
    assert_eq!(merged.status, 201, "{}", merged.body);
    let toml = merged.body["output"]["dossier"]["toml"]
        .as_str()
        .expect("toml");
    let dossier = Dossier::parse_toml(toml).expect("dossier parses");
    let source = dossier.source.first().expect("the captured source");
    assert_eq!(source.id, "imai-gemba-kaizen");
    assert_eq!(source.claim.len(), 1, "one captured external source claim");
    assert_eq!(
        source.claim[0].sections.as_deref(),
        Some("Visual Management definition")
    );
    assert!(
        !source.claim.iter().any(|claim| {
            claim
                .sections
                .as_deref()
                .is_some_and(|sections| sections.contains("SPEC_V2") || sections.contains("§4.7"))
                || claim.text.contains("SPEC_V2")
        }),
        "no SPEC_V2 or bogus section locator is under the subscription source: {source:?}"
    );
    let spec_claim = dossier
        .conveyor_claim
        .iter()
        .find(|claim| {
            let lower = claim.text.to_ascii_lowercase();
            lower.contains("computed") && lower.contains("queue")
        })
        .unwrap_or_else(|| {
            panic!(
                "the merged dossier carries the SPEC_V2 conveyor claim: {:?}",
                dossier.conveyor_claim
            )
        });
    assert!(
        spec_claim
            .text
            .starts_with("The adopted specification records a requirement, not a built state:"),
        "requirement-not-built framing is present: {}",
        spec_claim.text
    );
    let spec_id = spec_claim.stable_id.as_deref().expect("stable id assigned");
    assert!(
        spec_id.starts_with('c') && spec_id.len() == 13,
        "stable id shape: {spec_id}"
    );
    let spec_artefact = dossier
        .artefact
        .iter()
        .find(|artefact| artefact.reference == "docs/SPEC_V2.md")
        .unwrap_or_else(|| {
            panic!(
                "the merged dossier carries the SPEC_V2 repo_path artefact: {:?}",
                dossier.artefact
            )
        });
    assert_eq!(spec_artefact.kind.as_deref(), Some("repo_path"));
    assert_eq!(spec_artefact.claim, spec_id);
    assert!(
        !spec_artefact.reference.contains("§4.7"),
        "the ref has no section suffix: {}",
        spec_artefact.reference
    );
    let note = spec_artefact
        .note
        .as_deref()
        .expect("metadata note attached");
    assert!(note.contains("capture_status=adopted"), "{note}");
    assert!(note.contains("capture_date=2026-11-11"), "{note}");
    assert!(
        dossier
            .artefact
            .iter()
            .any(|artefact| artefact.reference == "docs/design/GEMBA-WALK-PRESENCE.md"),
        "the model-provided GEMBA repo_path artefacts are preserved: {:?}",
        dossier.artefact
    );

    // An empty research list still gets the brief repo_path artefact and metadata through merge.
    let empty_merged = call_with_github(
        &pg,
        &seeded,
        &stub,
        "blog.dossier_merge",
        json!({
            "documents": [],
            "research": [],
            "artefacts": ["docs/SPEC_V2.md §4.7 computed queues"],
            "meta": meta.clone()
        }),
    )
    .await
    .expect("merge with empty research and brief artefact");
    assert_eq!(empty_merged.status, 201, "{}", empty_merged.body);
    let empty_toml = empty_merged.body["output"]["dossier"]["toml"]
        .as_str()
        .expect("toml");
    let empty_dossier = Dossier::parse_toml(empty_toml).expect("empty-research dossier parses");
    let empty_artefact = empty_dossier
        .artefact
        .iter()
        .find(|artefact| artefact.reference == "docs/SPEC_V2.md")
        .expect("empty research still carries the SPEC_V2 repo_path artefact");
    assert_eq!(empty_artefact.kind.as_deref(), Some("repo_path"));
    let empty_note = empty_artefact.note.as_deref().expect("note");
    assert!(
        empty_note.contains("capture_status=adopted"),
        "{empty_note}"
    );
    assert!(
        empty_note.contains("capture_date=2026-11-11"),
        "{empty_note}"
    );

    // Compose without a GitHub transport writes the non-content fallback; a later merge with
    // the document transport upgrades the fallback claim, attaches metadata and keeps the ref.
    let fallback_composed = call_no_github(
        &pg,
        &seeded,
        "blog.research_compose",
        json!({
            "items": [{"output": model_output_omitting_spec_v2(capture_id).to_string()}],
            "plan": spec_v2_plan(),
            "sources": ["imai-gemba-kaizen"]
        }),
    )
    .await
    .expect("compose without GitHub falls back");
    assert_eq!(fallback_composed.status, 200, "{}", fallback_composed.body);
    let fallback_research = fallback_composed.body["output"]["research"].clone();
    assert!(
        fallback_research[0]["artefacts"]
            .as_array()
            .is_some_and(|artefacts| artefacts.iter().any(|artefact| {
                artefact.get("kind").and_then(Value::as_str) == Some("repo_path")
                    && artefact.get("ref").and_then(Value::as_str) == Some("docs/SPEC_V2.md")
            })),
        "the fallback compose still covers the brief repo_path artefact: {fallback_research}"
    );
    let upgraded = call_with_github(
        &pg,
        &seeded,
        &stub,
        "blog.dossier_merge",
        json!({
            "documents": [],
            "research": fallback_research,
            "meta": meta
        }),
    )
    .await
    .expect("merge without the brief list upgrades the fallback from the document");
    assert_eq!(upgraded.status, 201, "{}", upgraded.body);
    let upgraded_toml = upgraded.body["output"]["dossier"]["toml"]
        .as_str()
        .expect("toml");
    let upgraded_dossier = Dossier::parse_toml(upgraded_toml).expect("dossier parses");
    let upgraded_claim = upgraded_dossier
        .conveyor_claim
        .iter()
        .find(|claim| {
            let lower = claim.text.to_ascii_lowercase();
            lower.contains("computed") && lower.contains("queue")
        })
        .unwrap_or_else(|| {
            panic!(
                "the fallback claim is upgraded from the SPEC_V2 document: {:?}",
                upgraded_dossier.conveyor_claim
            )
        });
    assert!(
        upgraded_claim
            .text
            .starts_with("The adopted specification records a requirement, not a built state:"),
        "{}",
        upgraded_claim.text
    );
    let upgraded_artefact = upgraded_dossier
        .artefact
        .iter()
        .find(|artefact| artefact.reference == "docs/SPEC_V2.md")
        .expect("the upgraded dossier keeps the SPEC_V2 repo_path artefact");
    assert_eq!(upgraded_artefact.kind.as_deref(), Some("repo_path"));
    let upgraded_note = upgraded_artefact.note.as_deref().expect("note");
    assert!(
        upgraded_note.contains("capture_status=adopted"),
        "{upgraded_note}"
    );
    assert!(
        upgraded_note.contains("capture_date=2026-11-11"),
        "{upgraded_note}"
    );
}
