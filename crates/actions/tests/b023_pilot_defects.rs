//! B-023 pilot research/dossier/contract defects through the action seams.

use crate::{blog_support, support};

use conveyor_actions::sources::IntegrationSources;
use conveyor_actions::{ActionError, invoke_with_build, registry};
use conveyor_blog::model::{ConveyorClaim, Dossier};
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
    let _ = ConveyorClaim::default();
}
