//! R9-A of the research capability (conveyor#3423): the seeded field profiles over the one
//! kernel and their compatibility with the `apps/scientific` evidence-review contract.
//!
//! `cargo test -p conveyor-store --test integration research_profiles`.
//!
//! The vantage points are the store's: fixtures run as the superuser (the positive control) and
//! every behaviour under test — seeding, the pin, the shared protocol → evidence → claim →
//! output-prepare path and the version lifecycle — runs as `conveyor_runtime` in a tenant-scoped
//! transaction.
//!
//! @verify=R9.1 two substantively different profiles (`ahtapol-hta`, `business-research`) run on
//! the same primitives without a code branch on profile name.
//! @verify=R9.2 a project pinned to a profile version stays reproducible after a newer profile
//! version is released and activated.

use crate::support;

use conveyor_domain::{Decision, TenantId};
use conveyor_store::approval::record_decision_tx;
use conveyor_store::begin_scoped;
use conveyor_store::research_claim::{
    NewClaimEvidenceLink, NewResearchClaim, apply_claim_accept_tx, claim_link_evidence_tx,
    claim_propose_tx,
};
use conveyor_store::research_evidence::{NewResearchEvidence, evidence_capture_tx};
use conveyor_store::research_output::{NewResearchOutput, prepare_tx};
use conveyor_store::research_profile::{
    NewResearchProfilePin, NewResearchProfileVersion, profile_activate_tx,
    profile_active_version_tx, profile_get_by_key_tx, profile_pin_get_tx, profile_pin_tx,
    profile_version_create_tx, profile_version_get_tx,
};
use conveyor_store::research_protocol::{
    NewResearchProtocol, NewResearchProtocolVersion, apply_protocol_lock_tx, protocol_create_tx,
    protocol_version_create_tx,
};
use conveyor_store::seed_organisation::{
    AHTAPOL_HTA_PROFILE_KEY, BUSINESS_RESEARCH_PROFILE_KEY, CS_RESEARCH_PROFILE_KEY,
    RESEARCH_PROFILE_KEYS, ahtapol_hta_profile_definition, business_research_profile_definition,
    cs_research_profile_definition, legal_research_profile_definition, research_profile_seed_spec,
    seed_research_profile, seed_research_profiles,
};
use serde_json::{Value, json};
use sqlx::PgConnection;
use std::collections::BTreeSet;
use uuid::Uuid;

fn tenant_of(seeded: &support::Seeded) -> TenantId {
    TenantId::from_uuid(seeded.tenant).expect("tenant")
}

/// One active membership for the seeded user — the actor a seeded authority row records.
async fn member(db: &support::TestDb, tenant: Uuid, user: Uuid) {
    sqlx::query(
        "INSERT INTO membership (tenant_id, user_id, role) VALUES ($1, $2, 'admin')
         ON CONFLICT (tenant_id, user_id) DO NOTHING",
    )
    .bind(tenant)
    .bind(user)
    .execute(&db.super_pool)
    .await
    .expect("seed membership");
}

/// A document with a fixed content hash, seeded as the superuser.
async fn seed_document(db: &support::TestDb, tenant: Uuid, title: &str, hash: &str) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO document (tenant_id, title, content_hash) VALUES ($1, $2, $3)
         RETURNING id",
    )
    .bind(tenant)
    .bind(title)
    .bind(hash)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed document")
}

/// A research project in the seeded programme, created as the superuser.
async fn seed_project(db: &support::TestDb, seeded: &support::Seeded, key: &str) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO project (tenant_id, key, name, programme_id, project_type_code, owner_user_id)
         VALUES ($1, $2, $3, $4, 'research', $5) RETURNING id",
    )
    .bind(seeded.tenant)
    .bind(key)
    .bind(format!("Research {key}"))
    .bind(seeded.programme)
    .bind(seeded.user)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed project")
}

/// One pending approval row on a gate, seeded as the superuser.
async fn seed_pending_approval(db: &support::TestDb, tenant: Uuid, gate: &str) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO approval (tenant_id, gate, kind, status)
         VALUES ($1, $2, 'gate', 'pending')
         RETURNING id",
    )
    .bind(tenant)
    .bind(gate)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed approval")
}

/// One approved approval row on a gate, seeded as the superuser.
async fn seed_approved_approval(db: &support::TestDb, tenant: Uuid, gate: &str) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO approval (tenant_id, gate, kind, status)
         VALUES ($1, $2, 'gate', 'approved')
         RETURNING id",
    )
    .bind(tenant)
    .bind(gate)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed approval")
}

/// Pin a project to the named profile's active version; returns that version's id.
async fn pin_profile(
    tx: &mut PgConnection,
    tenant: TenantId,
    key: &str,
    project_id: Uuid,
    actor: Uuid,
) -> Uuid {
    let profile = profile_get_by_key_tx(&mut *tx, tenant, key)
        .await
        .expect("the profile exists");
    let active = profile_active_version_tx(&mut *tx, tenant, profile.id)
        .await
        .expect("read the active version")
        .expect("the profile has an active version");
    profile_pin_tx(
        tx,
        tenant,
        &NewResearchProfilePin {
            project_id,
            profile_version_id: active.id,
            pinned_by: Some(actor),
        },
    )
    .await
    .expect("pin the project");
    active.id
}

/// Create a protocol + version, one accepted evidence-linked claim and return the protocol
/// version id and the accepted claim id.
#[allow(clippy::too_many_arguments)]
async fn accepted_claim_for_project(
    db: &support::TestDb,
    tx: &mut PgConnection,
    tenant: TenantId,
    tenant_id: Uuid,
    project_id: Uuid,
    document_id: Uuid,
    key: &str,
    actor: Uuid,
) -> (Uuid, Uuid) {
    let protocol = protocol_create_tx(
        tx,
        tenant,
        &NewResearchProtocol {
            key: format!("{key}-protocol"),
            title: format!("{key} protocol"),
            description: String::new(),
            project_id: Some(project_id),
            meta: json!({}),
            created_by: Some(actor),
        },
    )
    .await
    .expect("create the protocol");
    let protocol_version = protocol_version_create_tx(
        tx,
        tenant,
        &NewResearchProtocolVersion {
            protocol_id: protocol.id,
            definition: json!({"question": {"text": "what does the evidence say"}}),
            created_by: Some(actor),
        },
    )
    .await
    .expect("create the protocol version");
    // R16-audit fix: output snapshots prepare only against a locked protocol version.
    let lock_approval = seed_approved_approval(db, tenant_id, "research.protocol.lock").await;
    apply_protocol_lock_tx(tx, tenant, protocol_version.id, lock_approval, Some(actor))
        .await
        .expect("lock the protocol version");
    let evidence = evidence_capture_tx(
        tx,
        tenant,
        &NewResearchEvidence {
            research_source_id: None,
            document_id: Some(document_id),
            source_id: None,
            passage_id: None,
            locator: "p. 1".to_owned(),
            selector: json!({"page": 1}),
            quote: "The evidence holds.".to_owned(),
            rights: None,
            meta: json!({}),
            captured_by: Some(actor),
        },
    )
    .await
    .expect("capture the evidence");
    let claim = claim_propose_tx(
        tx,
        tenant,
        &NewResearchClaim {
            protocol_version_id: Some(protocol_version.id),
            kind: "finding".to_owned(),
            statement: format!("{key} finding"),
            assertion_basis: "evidence".to_owned(),
            basis_text: String::new(),
            interpretation_state: None,
            supersedes_id: None,
            meta: json!({}),
            proposed_by: None,
            proposed_by_kind: "agent".to_owned(),
            bitemporal: conveyor_store::research_bitemporal::BitemporalInterval::default(),
        },
    )
    .await
    .expect("propose the claim");
    claim_link_evidence_tx(
        tx,
        tenant,
        &NewClaimEvidenceLink {
            claim_id: claim.id,
            evidence_id: evidence.id,
            relation: "supports".to_owned(),
            note: String::new(),
            created_by: Some(actor),
        },
    )
    .await
    .expect("link the evidence");
    let pending = seed_pending_approval(db, tenant_id, "research.claim.accept").await;
    record_decision_tx(tx, tenant, pending, &Decision::approve(actor), false)
        .await
        .expect("decision");
    let accepted = apply_claim_accept_tx(tx, tenant, claim.id, pending, Some(actor))
        .await
        .expect("accept the claim");
    assert_eq!(accepted.state, "accepted");
    (protocol_version.id, claim.id)
}

/// The three field profiles seed idempotently, carry distinct definitions, name no denied
/// identifier and are the only keys the installer accepts.
#[tokio::test]
async fn the_field_research_profiles_seed_idempotently() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "research-profiles-seed").await;
    member(&db, seeded.tenant, seeded.user).await;
    let tenant = tenant_of(&seeded);

    let first = seed_research_profiles(&db.super_pool, "research-profiles-seed")
        .await
        .expect("install the field profiles");
    assert_eq!(first.len(), 3);
    assert_eq!(
        first.iter().map(|(key, _)| *key).collect::<Vec<_>>(),
        RESEARCH_PROFILE_KEYS.to_vec()
    );
    for (_, counts) in &first {
        assert!(counts.profile_created);
        assert!(counts.version_created);
        assert!(!counts.skipped);
    }

    let second = seed_research_profiles(&db.super_pool, "research-profiles-seed")
        .await
        .expect("second install is a no-op");
    for (_, counts) in &second {
        assert!(!counts.profile_created);
        assert!(!counts.version_created);
        assert!(counts.skipped);
    }

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    for (key, expected) in [
        (
            BUSINESS_RESEARCH_PROFILE_KEY,
            business_research_profile_definition(),
        ),
        (AHTAPOL_HTA_PROFILE_KEY, ahtapol_hta_profile_definition()),
        (CS_RESEARCH_PROFILE_KEY, cs_research_profile_definition()),
    ] {
        let profile = profile_get_by_key_tx(&mut tx, tenant, key)
            .await
            .expect("the seeded profile exists");
        let active = profile_active_version_tx(&mut tx, tenant, profile.id)
            .await
            .expect("read the active version")
            .expect("the profile has an active version");
        assert_eq!(active.version_no, 1);
        assert_eq!(active.definition, expected);
    }
    tx.commit().await.expect("commit");

    // The three field profiles are substantively different from one another and from legal.
    let business = business_research_profile_definition();
    let hta = ahtapol_hta_profile_definition();
    let cs = cs_research_profile_definition();
    let legal = legal_research_profile_definition();
    assert_ne!(business, hta);
    assert_ne!(business, cs);
    assert_ne!(hta, cs);
    assert_ne!(hta, legal);
    assert_eq!(business["field"], "business");
    assert_eq!(hta["field"], "hta");
    assert_eq!(cs["field"], "computer_science");
    assert_eq!(hta["publication"]["dual_control"], true);
    assert_eq!(business["publication"]["dual_control"], false);
    assert_eq!(hta["languages"], json!(["pl", "en"]));
    assert!(
        hta["appraisal_frameworks"]
            .as_array()
            .expect("hta appraisal frameworks")
            .contains(&json!("grade"))
    );
    assert!(
        cs["analysis_engines"]
            .as_array()
            .expect("cs analysis engines")
            .contains(&json!("lean4"))
    );

    // Unknown keys are refused by the installer and the seed-spec lookup.
    assert!(research_profile_seed_spec("no-such-profile").is_none());
    let refused =
        seed_research_profile(&db.super_pool, "research-profiles-seed", "no-such-profile").await;
    assert!(refused.is_err(), "an unknown profile key is refused");
}

/// R9.1 — two substantively different profiles (`ahtapol-hta`, `business-research`) drive the
/// same protocol → evidence → claim → output-prepare path; only the profile data differs, and
/// no kernel source branches on a profile key.
#[tokio::test]
async fn two_field_profiles_run_on_the_same_primitives_without_a_name_branch() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "research-profiles-shared").await;
    member(&db, seeded.tenant, seeded.user).await;
    let tenant = tenant_of(&seeded);
    let user = seeded.user;

    seed_research_profiles(&db.super_pool, "research-profiles-shared")
        .await
        .expect("install the field profiles");
    let document_id = seed_document(&db, seeded.tenant, "Evidence", &"61".repeat(32)).await;
    let business_project = seed_project(&db, &seeded, "business-research").await;

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let mut snapshot_hashes = Vec::new();
    for (key, project_id, template, expected_title) in [
        (
            AHTAPOL_HTA_PROFILE_KEY,
            seeded.project,
            "hta_report_pl",
            "Raport HTA",
        ),
        (
            BUSINESS_RESEARCH_PROFILE_KEY,
            business_project,
            "market_scan",
            "Market scan",
        ),
    ] {
        let profile_version_id = pin_profile(&mut tx, tenant, key, project_id, user).await;
        let (protocol_version_id, _) = accepted_claim_for_project(
            &db,
            &mut tx,
            tenant,
            seeded.tenant,
            project_id,
            document_id,
            key,
            user,
        )
        .await;
        let (output, created) = prepare_tx(
            &mut tx,
            tenant,
            &NewResearchOutput {
                protocol_version_id,
                corpus_version_id: None,
                claim_ids: None,
                observation_ids: None,
                analysis_run_ids: None,
                template_name: Some(template.to_owned()),
                created_by: Some(user),
                created_by_kind: "user".to_owned(),
            },
        )
        .await
        .expect("prepare the output");
        assert!(created, "{key}: a new output is prepared");
        assert_eq!(output.template_name, template);
        assert_eq!(output.template_profile_version_id, Some(profile_version_id));
        assert_eq!(
            output.snapshot["template"]["definition"]["title"],
            expected_title
        );
        assert_eq!(output.snapshot["claims"].as_array().map(Vec::len), Some(1));
        snapshot_hashes.push(output.snapshot_hash);
    }
    tx.commit().await.expect("commit");
    assert_ne!(
        snapshot_hashes[0], snapshot_hashes[1],
        "two profiles produce distinct snapshots from the same primitives"
    );

    // No kernel source branches on a profile name: the profile keys appear only in seed data.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("repository root");
    let mut kernel_sources: Vec<std::path::PathBuf> = Vec::new();
    for entry in std::fs::read_dir(root.join("crates/store/src")).expect("store src") {
        let path = entry.expect("dir entry").path();
        let Some(name) = path.file_name().and_then(|name| name.to_str()) else {
            continue;
        };
        if name.starts_with("research_") && name.ends_with(".rs") {
            kernel_sources.push(path);
        }
    }
    kernel_sources.push(root.join("crates/actions/src/research.rs"));
    for path in &kernel_sources {
        let text = std::fs::read_to_string(path).expect("read kernel source");
        for key in RESEARCH_PROFILE_KEYS {
            assert!(
                !text.contains(&format!("\"{key}\"")),
                "{} branches on the profile key {key}",
                path.display()
            );
        }
    }
}

/// R9.2 — a project pinned to a profile version stays reproducible after a newer version of the
/// same profile is released and activated: the pin still resolves to the old version and hash,
/// and the same primitives prepare the same snapshot (template included).
#[tokio::test]
async fn a_pinned_profile_version_stays_reproducible_after_a_newer_version_is_released() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "research-profiles-pin").await;
    member(&db, seeded.tenant, seeded.user).await;
    let tenant = tenant_of(&seeded);
    let user = seeded.user;

    seed_research_profile(
        &db.super_pool,
        "research-profiles-pin",
        BUSINESS_RESEARCH_PROFILE_KEY,
    )
    .await
    .expect("install the business profile");
    let document_id = seed_document(&db, seeded.tenant, "Evidence", &"62".repeat(32)).await;

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let profile = profile_get_by_key_tx(&mut tx, tenant, BUSINESS_RESEARCH_PROFILE_KEY)
        .await
        .expect("the business profile");
    let v1_id = pin_profile(
        &mut tx,
        tenant,
        BUSINESS_RESEARCH_PROFILE_KEY,
        seeded.project,
        user,
    )
    .await;
    let v1 = profile_version_get_tx(&mut tx, tenant, v1_id)
        .await
        .expect("v1");
    let v1_hash = v1.content_hash.clone();
    let v1_definition = v1.definition.clone();

    let (protocol_version_id, _) = accepted_claim_for_project(
        &db,
        &mut tx,
        tenant,
        seeded.tenant,
        seeded.project,
        document_id,
        "business-research",
        user,
    )
    .await;
    let output_input = NewResearchOutput {
        protocol_version_id,
        corpus_version_id: None,
        claim_ids: None,
        observation_ids: None,
        analysis_run_ids: None,
        template_name: Some("market_scan".to_owned()),
        created_by: Some(user),
        created_by_kind: "user".to_owned(),
    };
    let (first, created) = prepare_tx(&mut tx, tenant, &output_input)
        .await
        .expect("prepare the first output");
    assert!(created);

    // Release version 2 with a changed market_scan template and activate it.
    let mut v2_definition = business_research_profile_definition();
    v2_definition["templates"]["market_scan"]["title"] = json!("Market scan v2");
    let v2 = profile_version_create_tx(
        &mut tx,
        tenant,
        &NewResearchProfileVersion {
            profile_id: profile.id,
            definition: v2_definition,
            created_by: Some(user),
        },
    )
    .await
    .expect("write version 2 draft");
    assert_eq!(v2.version_no, 2);
    let activated = profile_activate_tx(&mut tx, tenant, v2.id, Some(user))
        .await
        .expect("activate version 2");
    assert_eq!(activated.status, "active");

    // Version 1 is now superseded history, unchanged in content and hash.
    let v1_after = profile_version_get_tx(&mut tx, tenant, v1_id)
        .await
        .expect("v1 after");
    assert_eq!(v1_after.status, "superseded");
    assert_eq!(v1_after.content_hash, v1_hash);
    assert_eq!(v1_after.definition, v1_definition);

    // The project's pin still names version 1 and its hash.
    let pin = profile_pin_get_tx(&mut tx, tenant, seeded.project)
        .await
        .expect("read the pin")
        .expect("the project is pinned");
    assert_eq!(pin.profile_version_id, v1_id);
    assert_eq!(pin.content_hash, v1_hash);
    assert_eq!(pin.version_status, "superseded");

    // The same primitives prepare the same output: the same row, the same snapshot hash and
    // the v1 template — the newer active version does not change a pinned project.
    let (second, created_again) = prepare_tx(&mut tx, tenant, &output_input)
        .await
        .expect("prepare the second output");
    assert!(
        !created_again,
        "the pinned project resolves to the existing output"
    );
    assert_eq!(second.id, first.id);
    assert_eq!(second.snapshot_hash, first.snapshot_hash);
    assert_eq!(second.template_profile_version_id, Some(v1_id));
    assert_eq!(
        second.snapshot["template"]["definition"]["title"],
        "Market scan"
    );
    tx.commit().await.expect("commit");
}

/// Every evidence-review route family of `apps/scientific` is mapped in
/// `docs/plans/research-capability/SCIENTIFIC-COMPAT.md` (the compatibility map is checked,
/// not a promise).
#[test]
fn scientific_evidence_review_families_are_mapped() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("repository root");
    let router = std::fs::read_to_string(root.join("apps/scientific/src/router/mod.rs"))
        .expect("read the scientific router");
    let doc =
        std::fs::read_to_string(root.join("docs/plans/research-capability/SCIENTIFIC-COMPAT.md"))
            .expect("read the scientific compatibility map");

    let mut families: BTreeSet<String> = BTreeSet::new();
    for (start, _) in router.match_indices("\"/api") {
        let rest = &router[start + 1..];
        let Some(end) = rest.find('"') else {
            continue;
        };
        if let Some(family) = route_family(&rest[..end]) {
            families.insert(family);
        }
    }
    assert!(
        families.len() >= 25,
        "the router parse found too few families: {families:?}"
    );
    for family in &families {
        assert!(
            doc.contains(&format!("`{family}`")),
            "SCIENTIFIC-COMPAT.md must map the apps/scientific route family `{family}`"
        );
    }
}

/// The family token of one `/api/...` route: the first segment after `/api`, except for
/// `/api/reviews/{review_id}/<family>...` which maps to `<family>` (or `reviews`).
fn route_family(path: &str) -> Option<String> {
    let mut segments = path.trim_start_matches('/').split('/').skip(1);
    let first = segments.next()?;
    if first.is_empty() {
        return None;
    }
    if first == "reviews" {
        let Some(_review_id) = segments.next() else {
            return Some("reviews".to_owned());
        };
        return match segments.next() {
            Some(segment) => {
                let token = segment.split(':').next().unwrap_or(segment);
                if token.is_empty() {
                    Some("reviews".to_owned())
                } else {
                    Some(token.to_owned())
                }
            }
            None => Some("reviews".to_owned()),
        };
    }
    let token = first.split(':').next().unwrap_or(first);
    (!token.is_empty()).then(|| token.to_owned())
}

/// Keep the `Value` import used when a profile definition is compared directly.
#[test]
fn profile_definitions_are_json_objects() {
    for definition in [
        business_research_profile_definition(),
        ahtapol_hta_profile_definition(),
        cs_research_profile_definition(),
    ] {
        let value: Value = definition;
        assert!(value.is_object());
    }
}

/// Compatibility rule 1 (SCIENTIFIC-COMPAT.md): the `ahtapol-hta` profile's screening vocabulary
/// is a superset of the closed decision vocabulary of the `apps/scientific` evidence-review
/// contract (`ck_decision_disposition` in `apps/scientific/migrations/0001_evidence_review.sql`).
#[test]
fn ahtapol_profile_screening_vocabulary_covers_the_evidence_review_contract() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("repository root");
    let migration =
        std::fs::read_to_string(root.join("apps/scientific/migrations/0001_evidence_review.sql"))
            .expect("read the evidence-review migration");
    let marker = "ck_decision_disposition CHECK (disposition IN (";
    let start = migration
        .find(marker)
        .expect("the ck_decision_disposition constraint is present")
        + marker.len();
    let rest = &migration[start..];
    let end = rest.find("))").expect("the constraint list closes");
    let app_decisions: BTreeSet<String> = rest[..end]
        .split(',')
        .filter_map(|part| {
            let part = part.trim();
            part.strip_prefix('\'')
                .and_then(|text| text.strip_suffix('\''))
                .map(str::to_owned)
        })
        .collect();
    assert!(
        app_decisions.len() >= 3,
        "parsed too few app decisions: {app_decisions:?}"
    );
    let hta = ahtapol_hta_profile_definition();
    let kernel_decisions: BTreeSet<String> = hta["screening"]["decisions"]
        .as_array()
        .expect("the ahtapol-hta profile declares its screening decisions")
        .iter()
        .filter_map(Value::as_str)
        .map(str::to_owned)
        .collect();
    for decision in &app_decisions {
        assert!(
            kernel_decisions.contains(decision),
            "the ahtapol-hta screening vocabulary must cover the evidence-review decision \
             `{decision}`: {kernel_decisions:?}"
        );
    }
}

/// R13.4 — every one of the four seeded profiles declares the complete solution-profile
/// surface: question, eligibility, extraction, appraisal and outcome schemas, allowed
/// transitions, gates, enabled packs, enabled methods and (where relevant) terminology
/// bindings; every enabled pack is in the capability-pack catalogue, every enabled method is a
/// registered analysis method, and no definition names a denied regulatory identifier.
#[test]
fn profile_definitions_declare_the_complete_solution_profile_surface() {
    use conveyor_store::research_analysis::ANALYSIS_METHODS;
    use conveyor_store::research_pack::research_pack_spec;
    use conveyor_store::seed_organisation::LEGAL_RESEARCH_PROFILE_KEY;

    for key in [
        LEGAL_RESEARCH_PROFILE_KEY,
        BUSINESS_RESEARCH_PROFILE_KEY,
        AHTAPOL_HTA_PROFILE_KEY,
        CS_RESEARCH_PROFILE_KEY,
    ] {
        let spec = research_profile_seed_spec(key).expect("seeded profile spec");
        let definition = &spec.definition;
        assert!(
            conveyor_store::research_denylist::find_denied_identifier(definition).is_none(),
            "{key}: names no denied regulatory identifier"
        );
        for field in [
            "question",
            "eligibility",
            "extraction",
            "appraisal",
            "outcome",
            "allowed_transitions",
            "gates",
            "enabled_packs",
            "enabled_methods",
        ] {
            assert!(definition.get(field).is_some(), "{key}: declares {field}");
        }
        assert!(
            definition["extraction"]["schemas"].is_object(),
            "{key}: declares extraction schemas"
        );
        assert!(
            definition["appraisal"]["schemas"].is_object(),
            "{key}: declares appraisal schemas"
        );
        let packs = definition["enabled_packs"]
            .as_array()
            .expect("enabled_packs array");
        for pack in packs {
            let pack = pack.as_str().expect("pack key string");
            assert!(
                research_pack_spec(pack).is_some(),
                "{key}: enabled pack {pack} is in the capability-pack catalogue"
            );
        }
        let methods = definition["enabled_methods"]
            .as_array()
            .expect("enabled_methods array");
        for method in methods {
            let method = method.as_str().expect("method string");
            assert!(
                ANALYSIS_METHODS.contains(&method),
                "{key}: enabled method {method} is a registered analysis method"
            );
        }
    }
}

/// R13.4 — the extraction-schema and appraisal-framework validators refuse a missing or
/// mistyped required field, an undeclared field when `additional: false`, an unknown schema
/// key, and a framework the pinned profile does not declare.
#[test]
fn extraction_schema_and_appraisal_validators_refuse_mismatches() {
    use conveyor_store::research_profile::{check_appraisal_framework, validate_extraction_fields};

    let hta = ahtapol_hta_profile_definition();
    let valid = json!({
        "population": "adults",
        "intervention": "new treatment",
        "outcomes": ["mortality"]
    });
    assert!(
        validate_extraction_fields(&hta, "picots", &valid).is_ok(),
        "a conforming extraction passes"
    );
    let missing_required = json!({"population": "adults", "intervention": "new treatment"});
    let refused = validate_extraction_fields(&hta, "picots", &missing_required);
    assert!(
        refused
            .as_ref()
            .is_err_and(|detail| detail.contains("outcomes")),
        "a missing required field is refused: {refused:?}"
    );
    let mistyped = json!({
        "population": "adults",
        "intervention": "new treatment",
        "outcomes": "mortality"
    });
    assert!(
        validate_extraction_fields(&hta, "picots", &mistyped).is_err(),
        "a mistyped field is refused"
    );
    let undeclared = json!({
        "population": "adults",
        "intervention": "new treatment",
        "outcomes": ["mortality"],
        "unexpected": "value"
    });
    assert!(
        validate_extraction_fields(&hta, "picots", &undeclared).is_err(),
        "an undeclared field is refused when additional is false"
    );
    assert!(
        validate_extraction_fields(&hta, "no_such_schema", &valid).is_err(),
        "an unknown schema key is refused"
    );
    // A definition without extraction schemas accepts every field set.
    assert!(
        validate_extraction_fields(&json!({}), "anything", &json!({"x": 1})).is_ok(),
        "an unconstrained definition accepts the fields"
    );

    assert!(check_appraisal_framework(&hta, "grade").is_ok());
    assert!(check_appraisal_framework(&hta, "made_up").is_err());
    let business = business_research_profile_definition();
    assert!(check_appraisal_framework(&business, "applicability").is_ok());
    assert!(
        check_appraisal_framework(&business, "rob").is_err(),
        "the business profile declares applicability only"
    );
    assert!(
        check_appraisal_framework(&json!({}), "rob").is_ok(),
        "an unconstrained definition accepts every framework"
    );
}

/// R13.4 — the validators refuse an empty declared framework list, a malformed list, and a
/// schema that declares no fields with `additional: false`; the legal profile now declares its
/// applicability framework; the schema summaries name the declared fields.
#[test]
fn profile_validators_refuse_empty_lists_and_closed_empty_schemas() {
    use conveyor_store::research_profile::{
        appraisal_schema_summary, check_appraisal_framework, check_enabled_method,
        extraction_schema_summary, validate_extraction_fields,
    };
    let business = business_research_profile_definition();
    assert!(check_enabled_method(&business, "confidence_interval").is_ok());
    assert!(
        check_enabled_method(&business, "meta_analysis").is_err(),
        "the business profile no longer enables meta_analysis (R17-A)"
    );
    assert!(check_enabled_method(&business, "diagnostic_accuracy").is_err());
    assert!(check_enabled_method(&json!({"enabled_methods": []}), "meta_analysis").is_err());
    assert!(
        check_enabled_method(
            &json!({"enabled_methods": "meta_analysis"}),
            "meta_analysis"
        )
        .is_err()
    );
    assert!(check_enabled_method(&json!({}), "diagnostic_accuracy").is_ok());

    assert!(
        check_appraisal_framework(&json!({"appraisal_frameworks": []}), "rob").is_err(),
        "an empty declared framework list refuses every framework"
    );
    assert!(
        check_appraisal_framework(&json!({"appraisal_frameworks": "rob"}), "rob").is_err(),
        "a malformed framework list is refused rather than trusted"
    );
    let closed = json!({"extraction": {"schemas": {"closed": {"additional": false}}}});
    assert!(
        validate_extraction_fields(&closed, "closed", &json!({"anything": 1})).is_err(),
        "additional: false with no declared fields refuses every field"
    );
    let legal = legal_research_profile_definition();
    assert!(check_appraisal_framework(&legal, "applicability").is_ok());
    assert!(check_appraisal_framework(&legal, "rob").is_err());

    let hta = ahtapol_hta_profile_definition();
    let summary = extraction_schema_summary(&hta, "picots").expect("the picots schema summary");
    assert!(
        summary.contains("population (string, required)"),
        "summary names the field, type and requirement: {summary}"
    );
    assert!(
        summary.contains("no other fields"),
        "summary names the closed schema: {summary}"
    );
    let appraisal =
        appraisal_schema_summary(&hta, "grade").expect("the grade appraisal schema summary");
    assert!(appraisal.contains("certainty (string, required)"));
}

/// R13 audit — profile schema validators refuse malformed declarations: a non-object
/// extraction/appraisal block, a non-object schema entry, and a non-object field spec or a
/// non-boolean `required` / non-string or unknown `type` / non-boolean `additional`.
#[test]
fn profile_validators_refuse_malformed_schema_declarations() {
    use conveyor_store::research_profile::{
        validate_appraisal_judgements, validate_extraction_fields, validate_question_fields,
    };
    let fields = json!({"x": "value"});
    // `extraction`/`appraisal`, when present and non-null, must be objects.
    for bad in [json!({"extraction": "nope"}), json!({"extraction": []})] {
        assert!(
            validate_extraction_fields(&bad, "s", &fields).is_err(),
            "a non-object extraction block is refused: {bad}"
        );
    }
    for bad in [json!({"appraisal": "nope"}), json!({"appraisal": 1})] {
        assert!(
            validate_appraisal_judgements(&bad, "rob", &fields).is_err(),
            "a non-object appraisal block is refused: {bad}"
        );
    }
    assert!(validate_extraction_fields(&json!({"extraction": null}), "s", &fields).is_ok());
    assert!(validate_appraisal_judgements(&json!({"appraisal": null}), "rob", &fields).is_ok());

    // Each schema entry must be an object.
    assert!(
        validate_extraction_fields(
            &json!({"extraction": {"schemas": {"s": "not-an-object"}}}),
            "s",
            &fields
        )
        .is_err(),
        "a non-object extraction schema entry is refused"
    );
    assert!(
        validate_appraisal_judgements(
            &json!({"appraisal": {"schemas": {"rob": ["fields"]}}}),
            "rob",
            &fields
        )
        .is_err(),
        "a non-object appraisal schema entry is refused"
    );

    // Field specs must be objects with boolean `required` (when present) and a known type.
    for spec in [
        json!("string"),
        json!(5),
        json!([]),
        json!({"required": "yes", "type": "string"}),
        json!({"required": 1, "type": "string"}),
        json!({"type": "bogus"}),
        json!({"type": 7}),
    ] {
        let definition = json!({
            "extraction": {"schemas": {"s": {"fields": {"x": spec.clone()}}}}
        });
        assert!(
            validate_extraction_fields(&definition, "s", &fields).is_err(),
            "a malformed field spec is refused: {spec}"
        );
    }
    let bad_additional = json!({
        "extraction": {"schemas": {"s": {"additional": "no", "fields": {}}}}
    });
    assert!(
        validate_extraction_fields(&bad_additional, "s", &json!({})).is_err(),
        "a non-boolean additional is refused"
    );
    // The same rules apply to the direct-map question schema.
    let bad_question = json!({"question": {"x": "string"}});
    assert!(validate_question_fields(&bad_question, &fields).is_err());
    let bad_question_type = json!({"question": {"x": {"type": "bogus"}}});
    assert!(validate_question_fields(&bad_question_type, &fields).is_err());
    // A well-formed declaration still passes.
    let good = json!({
        "extraction": {"schemas": {"s": {
            "additional": false,
            "fields": {"x": {"type": "string", "required": true}}
        }}}
    });
    assert!(validate_extraction_fields(&good, "s", &fields).is_ok());
    assert!(
        validate_question_fields(
            &json!({"question": {"x": {"type": "string", "required": true}}}),
            &fields
        )
        .is_ok()
    );
}

/// R13.4 — a tenant whose active profile version predates the current seed definition is
/// refreshed: the seed creates and activates a new version carrying the current definition,
/// and a further run then skips.
#[tokio::test]
async fn a_stale_active_profile_version_is_refreshed_by_the_seed() {
    use conveyor_store::research_profile::NewResearchProfile;

    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "research-profile-refresh").await;
    member(&db, seeded.tenant, seeded.user).await;
    let tenant = tenant_of(&seeded);

    // An active version carrying an older, minimal definition.
    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let profile = conveyor_store::research_profile::profile_create_tx(
        &mut tx,
        tenant,
        &NewResearchProfile {
            key: BUSINESS_RESEARCH_PROFILE_KEY.to_owned(),
            name: "Business research".to_owned(),
            description: "Old definition".to_owned(),
            meta: json!({"field": "business"}),
            created_by: Some(seeded.user),
        },
    )
    .await
    .expect("create stale profile");
    let old = profile_version_create_tx(
        &mut tx,
        tenant,
        &NewResearchProfileVersion {
            profile_id: profile.id,
            definition: json!({"field": "business", "version": 0}),
            created_by: Some(seeded.user),
        },
    )
    .await
    .expect("create old version");
    profile_activate_tx(&mut tx, tenant, old.id, Some(seeded.user))
        .await
        .expect("activate old version");
    tx.commit().await.expect("commit stale profile");

    let refreshed = seed_research_profile(
        &db.super_pool,
        "research-profile-refresh",
        BUSINESS_RESEARCH_PROFILE_KEY,
    )
    .await
    .expect("seed refreshes the stale profile");
    assert!(
        refreshed.version_created,
        "the seed writes a new version for a stale active definition"
    );
    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let active = profile_active_version_tx(&mut tx, tenant, profile.id)
        .await
        .expect("read active")
        .expect("an active version");
    assert!(active.definition.get("extraction").is_some());
    assert!(active.definition.get("enabled_packs").is_some());
    tx.commit().await.expect("commit");

    let again = seed_research_profile(
        &db.super_pool,
        "research-profile-refresh",
        BUSINESS_RESEARCH_PROFILE_KEY,
    )
    .await
    .expect("re-seed");
    assert!(again.skipped && !again.version_created);
}

/// R14.1 — the enriched business profile enables the `market-research` pack, declares the
/// marketing/sales question and outcome fields and validates an experiment outcome against the
/// new `experiment_outcome` extraction schema.
#[test]
fn business_profile_enables_market_research_and_experiment_outcome() {
    use conveyor_store::research_pack::research_pack_spec;
    use conveyor_store::research_profile::validate_extraction_fields;

    let business = business_research_profile_definition();
    let packs = business["enabled_packs"].as_array().expect("enabled_packs");
    assert!(
        packs.iter().any(|pack| pack == "market-research"),
        "the business profile enables the market-research pack: {packs:?}"
    );
    for pack in packs {
        let key = pack.as_str().expect("pack key");
        assert!(
            research_pack_spec(key).is_some(),
            "enabled pack {key} exists in the catalogue"
        );
    }
    let market = research_pack_spec("market-research").expect("the market-research pack");
    assert_eq!(market.key, "market-research");
    assert!(
        conveyor_store::research_denylist::find_denied_identifier(&market.definition).is_none(),
        "the market-research pack names no denied regulatory identifier"
    );
    for field in ["function", "market", "segment", "channel", "sales_motion"] {
        assert!(
            business["question"][field].is_object(),
            "the business question declares {field}"
        );
    }
    for field in ["market_outcomes", "sales_outcomes", "experiment_outcomes"] {
        assert!(
            business["outcome"][field].is_object(),
            "the business outcome declares {field}"
        );
    }
    let valid = json!({
        "arm": "treatment",
        "metric": "conversion",
        "n": 1200,
        "mean": 0.041,
        "sd": 0.012,
        "relative_lift": 0.08,
    });
    assert!(
        validate_extraction_fields(&business, "experiment_outcome", &valid).is_ok(),
        "a well-formed experiment outcome validates"
    );
    assert!(
        validate_extraction_fields(
            &business,
            "experiment_outcome",
            &json!({"arm": "treatment", "metric": "conversion"}),
        )
        .is_err(),
        "missing required experiment outcome fields are refused"
    );
}

/// R16-C — the seeded profiles carry the business and HTA depth from the 2026-12-23 audits:
/// the business `role_mappings` and `screening` block, the AHTAPol `etd` / `model_structure`
/// appraisal frameworks and schemas, the `economic_model_inputs` extraction schema, the
/// `probabilistic_analysis` method, the per-role publication authorities and the bilingual
/// output labels; every starter protocol questions conforms to its profile's `question` schema.
#[test]
fn r16_profiles_declare_business_and_hta_depth_and_conforming_starters() {
    use conveyor_store::seed_organisation::{
        ahtapol_hta_consumer_definition, business_research_consumer_definition,
        cs_research_consumer_definition, legal_research_consumer_definition,
    };

    let business = business_research_profile_definition();
    assert_eq!(
        business["screening"]["stages"],
        json!(["title_abstract", "full_text"])
    );
    assert_eq!(
        business["screening"]["decisions"],
        json!(["include", "exclude", "maybe", "uncertain"])
    );
    let mappings = business["role_mappings"]
        .as_object()
        .expect("the business profile declares role_mappings");
    assert_eq!(mappings.len(), 15, "one mapping per business research job");
    let departments = ["strategy", "marketing", "sales"];
    for (role, mapping) in mappings {
        assert_eq!(
            mapping["industry"], "software",
            "{role} maps into the software industry"
        );
        let department = mapping["department"].as_str().expect("department");
        assert!(
            departments.contains(&department),
            "{role} maps into a business department: {department}"
        );
        assert_eq!(
            mapping["job"],
            role.as_str(),
            "{role} maps to its own job key"
        );
    }

    let hta = ahtapol_hta_profile_definition();
    let frameworks: Vec<&str> = hta["appraisal_frameworks"]
        .as_array()
        .expect("appraisal frameworks")
        .iter()
        .filter_map(Value::as_str)
        .collect();
    assert!(frameworks.contains(&"etd"));
    assert!(frameworks.contains(&"model_structure"));
    for framework in ["etd", "model_structure"] {
        assert!(
            hta["appraisal"]["schemas"][framework]["fields"].is_object(),
            "the {framework} appraisal schema is declared"
        );
    }
    let economic = &hta["extraction"]["schemas"]["economic_model_inputs"];
    assert_eq!(economic["additional"], false);
    for field in [
        "perspective",
        "time_horizon",
        "discount_rate",
        "cycle_length",
        "uncertainty",
    ] {
        assert!(
            economic["fields"][field].is_object(),
            "economic_model_inputs declares {field}"
        );
    }
    assert_eq!(
        hta["extraction"]["schemas"]["economic_model_inputs"]["fields"]["discount_rate"]["type"],
        "number"
    );
    let methods: Vec<&str> = hta["enabled_methods"]
        .as_array()
        .expect("enabled methods")
        .iter()
        .filter_map(Value::as_str)
        .collect();
    assert!(
        methods.contains(&"probabilistic_analysis"),
        "the ahtapol-hta profile enables probabilistic_analysis: {methods:?}"
    );
    assert_eq!(
        hta["publication"]["role_authorities"]["clinical"],
        "research.output_signoff_clinical"
    );
    assert_eq!(
        hta["publication"]["role_authorities"]["economic"],
        "research.output_signoff_economic"
    );
    assert_eq!(
        hta["publication"]["role_authorities"]["legal_governance"],
        "research.interpretation_accept"
    );
    assert_eq!(hta["terminology_bindings"]["bilingual_review"], true);

    // Both bilingual label maps render the R15-C review fields.
    for labels in [
        &hta["templates"]["default"]["labels"],
        &hta["templates"]["hta_report_en"]["labels"],
        &business["templates"]["default"]["labels"],
    ] {
        assert!(labels["language"].is_string(), "labels declare language");
        assert!(
            labels["translation_status"].is_string(),
            "labels declare translation_status"
        );
    }
    assert_eq!(hta["templates"]["default"]["labels"]["language"], "Język");
    assert_eq!(
        hta["templates"]["default"]["labels"]["translation_status"],
        "Status tłumaczenia"
    );

    // Every starter protocol question conforms to its profile's declared question schema.
    let profiles = [
        (
            BUSINESS_RESEARCH_PROFILE_KEY,
            business_research_consumer_definition(),
        ),
        (AHTAPOL_HTA_PROFILE_KEY, ahtapol_hta_consumer_definition()),
        (CS_RESEARCH_PROFILE_KEY, cs_research_consumer_definition()),
        (
            conveyor_store::seed_organisation::LEGAL_RESEARCH_PROFILE_KEY,
            legal_research_consumer_definition(),
        ),
    ];
    for (key, starter) in profiles {
        let spec = research_profile_seed_spec(key).expect("profile spec");
        let schema = spec.definition["question"]
            .as_object()
            .expect("the profile declares its question schema");
        let question = starter["question"]
            .as_object()
            .expect("the starter declares its question");
        for (field, definition) in schema {
            let required = definition["required"].as_bool().unwrap_or(false);
            let kind = definition["type"].as_str().unwrap_or("string");
            match question.get(field) {
                Some(value) => {
                    let ok = match kind {
                        "string" => value.is_string(),
                        "array" => value.is_array(),
                        "number" => value.is_number(),
                        "object" => value.is_object(),
                        "boolean" => value.is_boolean(),
                        _ => true,
                    };
                    assert!(ok, "{key}: question.{field} is a {kind}: {value}");
                }
                None => assert!(!required, "{key}: required question.{field} is missing"),
            }
        }
        for field in question.keys() {
            assert!(
                schema.contains_key(field),
                "{key}: question.{field} is not declared by the profile schema"
            );
        }
        for list in ["include", "exclude"] {
            assert!(
                starter["eligibility"][list].is_array(),
                "{key}: eligibility.{list} is an array"
            );
        }
        assert_eq!(starter["profile_key"], key);
    }
}
