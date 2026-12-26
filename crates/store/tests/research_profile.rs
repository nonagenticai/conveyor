//! R1 of the research capability (conveyor#3423): the research organisation seed, the tenant
//! research profile, the `research` project type and the vacant legal-governance seat.
//!
//! `cargo test -p conveyor-store --test integration research_profile`.
//!
//! The vantage points are the store's: fixtures and catalogue reads run as the superuser (the
//! positive control), and every behaviour under test — RLS visibility, the profile lifecycle, the
//! vacancy refusal — runs as `conveyor_runtime` in a tenant-scoped transaction.
//!
//! @verify=R1.1 seeding a fresh tenant installs the research industry, departments and jobs
//! idempotently; a second run creates nothing — and the same rows install into any tenant.
//! @verify=R1.2 a profile version is immutable once activated; activating a new version leaves
//! a project pinned to the old one reproducible.
//! @verify=R1.3 the `research` project type materialises the nine phases and the five gates.
//! @verify=R1.4 the legal-governance seat is vacant and resolves `research.interpretation_accept`
//! to `position_vacant`.

use crate::support;

use conveyor_domain::TenantId;
use conveyor_domain::compare::content_hash;
use conveyor_store::begin_scoped;
use conveyor_store::positions::{PositionStoreError, position_decision_grant_tx};
use conveyor_store::research_profile::{
    NewResearchProfile, NewResearchProfilePin, NewResearchProfileVersion,
    ResearchProfileStoreError, profile_activate_tx, profile_active_version_tx, profile_create_tx,
    profile_get_by_key_tx, profile_pin_get_tx, profile_pin_tx, profile_version_create_tx,
    profile_version_get_tx,
};
use conveyor_store::seed::seed_catalogue;
use conveyor_store::seed_organisation::{seed_organisation, seed_research_organisation};
use serde_json::{Value, json};
use uuid::Uuid;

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

/// R1.1 — the research industry seeds idempotently and installs into any tenant.
#[tokio::test]
async fn research_industry_seeds_idempotently_and_installs_into_any_tenant() {
    let db = support::TestDb::fresh().await;
    let research = support::seed_tenant(&db.super_pool, "research").await;
    member(&db, research.tenant, research.user).await;

    let first = seed_organisation(&db.super_pool, Some("research"))
        .await
        .expect("seed the research tenant");
    assert_eq!(first.len(), 1, "one tenant targeted");
    assert_eq!(first[0].0, "research");
    assert_eq!(
        first[0].1.created, 37,
        "1 industry + 6 departments + 15 jobs + 15 seats"
    );
    assert_eq!(
        first[0].1.releases_published, 15,
        "every research job is described and compiles one release"
    );
    assert_eq!(
        first[0].1.authority_created, 5,
        "the research lead's protocol-lock row, the legal-governance seat's two rows and the extractor/appraiser acceptance rows"
    );

    // The departments resolve in the research industry, in order, one primary.
    let departments: Vec<(String, i32, bool)> = sqlx::query_as(
        "SELECT d.name, d.ordinal, d.is_primary
           FROM department d
           JOIN industry i ON i.id = d.industry_id AND i.tenant_id = d.tenant_id
          WHERE d.tenant_id = $1 AND i.key = 'research'
          ORDER BY d.ordinal",
    )
    .bind(research.tenant)
    .fetch_all(&db.super_pool)
    .await
    .expect("research departments");
    let names: Vec<&str> = departments
        .iter()
        .map(|(name, _, _)| name.as_str())
        .collect();
    assert_eq!(
        names,
        [
            "research governance",
            "discovery",
            "evidence",
            "synthesis",
            "legal",
            "output"
        ]
    );
    assert!(
        departments[0].2,
        "research governance is the primary department"
    );
    assert_eq!(
        departments
            .iter()
            .filter(|(_, _, primary)| *primary)
            .count(),
        1,
        "exactly one primary department"
    );

    // Every research job is active, described, placed primary, with one compiled release.
    let jobs: Vec<(String, String, i64)> = sqlx::query_as(
        "SELECT j.job_key, j.status,
                (SELECT count(*) FROM job_release r
                  WHERE r.tenant_id = j.tenant_id AND r.job_id = j.id)
           FROM job_catalogue j
           JOIN industry i ON i.id = j.industry_id AND i.tenant_id = j.tenant_id
          WHERE j.tenant_id = $1 AND i.key = 'research'
          ORDER BY j.job_key",
    )
    .bind(research.tenant)
    .fetch_all(&db.super_pool)
    .await
    .expect("research jobs");
    assert_eq!(jobs.len(), 15, "the research industry's fifteen jobs");
    for (key, status, releases) in &jobs {
        assert_eq!(status, "active", "research job {key} is active");
        assert_eq!(*releases, 1, "research job {key} compiles one release");
    }
    let keys: Vec<&str> = jobs.iter().map(|(key, _, _)| key.as_str()).collect();
    for expected in [
        "research_lead",
        "research_governance_owner",
        "legal_governance_owner",
        "information_specialist",
        "screening_reviewer",
        "systematic_reviewer",
        "data_extractor",
        "appraiser",
        "methodologist",
        "statistician",
        "synthesis_author",
        "legal_analyst",
        "terminology_curator",
        "report_author",
        "publication_manager",
    ] {
        assert!(
            keys.contains(&expected),
            "research job {expected} is seeded"
        );
    }

    // A second run creates nothing and skips every row it already owns.
    let second = seed_organisation(&db.super_pool, Some("research"))
        .await
        .expect("second research seed");
    assert_eq!(second[0].1.created, 0, "a second run creates nothing");
    assert_eq!(second[0].1.skipped, 37);
    assert_eq!(second[0].1.updated, 0, "a second run upgrades nothing");
    assert_eq!(second[0].1.releases_published, 0);
    assert_eq!(second[0].1.authority_created, 0);

    // The same template installs into any other tenant on request.
    let acme = support::seed_tenant(&db.super_pool, "acme").await;
    member(&db, acme.tenant, acme.user).await;
    let installed = seed_research_organisation(&db.super_pool, "acme")
        .await
        .expect("install the research organisation into acme");
    assert_eq!(installed.created, 37);
    assert_eq!(installed.releases_published, 15);
    assert_eq!(installed.authority_created, 5);
    let again = seed_research_organisation(&db.super_pool, "acme")
        .await
        .expect("a second install creates nothing");
    assert_eq!(again.created, 0);
    assert_eq!(again.skipped, 37);
    let acme_jobs: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM job_catalogue j
           JOIN industry i ON i.id = j.industry_id AND i.tenant_id = j.tenant_id
          WHERE j.tenant_id = $1 AND i.key = 'research'",
    )
    .bind(acme.tenant)
    .fetch_one(&db.super_pool)
    .await
    .expect("count acme research jobs");
    assert_eq!(acme_jobs, 15, "the install lands the fifteen research jobs");
    let research_jobs: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM job_catalogue j
           JOIN industry i ON i.id = j.industry_id AND i.tenant_id = j.tenant_id
          WHERE j.tenant_id = $1 AND i.key = 'research'",
    )
    .bind(research.tenant)
    .fetch_one(&db.super_pool)
    .await
    .expect("count research jobs");
    assert_eq!(
        research_jobs, 15,
        "the install into another tenant leaves the research tenant's rows untouched"
    );
    // An unknown tenant is refused, never silently treated as "every tenant".
    let unknown = seed_research_organisation(&db.super_pool, "no-such-tenant").await;
    assert!(unknown.is_err(), "an unknown tenant is refused");
}

/// R1.2 — a profile version is immutable once activated; a newer activation leaves a pinned
/// project reproducible on the old version; cross-tenant reads see nothing.
#[tokio::test]
async fn profile_version_is_immutable_once_activated_and_a_pin_keeps_the_old_version() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "research-profile").await;
    let tenant = TenantId::from_uuid(seeded.tenant).expect("tenant");
    let user = seeded.user;
    let definition_v1 = json!({
        "vocabulary": "hta",
        "interpretation_ceiling": "machine_proposed",
        "gates": ["protocol_lock", "publication"]
    });
    let definition_v2 = json!({
        "vocabulary": "hta",
        "interpretation_ceiling": "non_authoritative_summary",
        "gates": ["protocol_lock", "publication"]
    });

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let profile = profile_create_tx(
        &mut tx,
        tenant,
        &NewResearchProfile {
            key: "ahtapol-hta".to_owned(),
            name: "AHTAPol HTA".to_owned(),
            description: "Health technology assessment profile".to_owned(),
            meta: json!({"field": "health-technology-assessment"}),
            created_by: Some(user),
        },
    )
    .await
    .expect("create the profile");
    assert_eq!(profile.key, "ahtapol-hta");
    assert_eq!(profile.status, "active");

    let v1 = profile_version_create_tx(
        &mut tx,
        tenant,
        &NewResearchProfileVersion {
            profile_id: profile.id,
            definition: definition_v1.clone(),
            created_by: Some(user),
        },
    )
    .await
    .expect("create v1");
    assert_eq!(v1.version_no, 1);
    assert_eq!(v1.status, "draft");
    assert_eq!(
        v1.content_hash,
        content_hash(&definition_v1),
        "the version pins the canonical content hash of its definition"
    );

    let v1 = profile_activate_tx(&mut tx, tenant, v1.id, Some(user))
        .await
        .expect("activate v1");
    assert_eq!(v1.status, "active");
    assert_eq!(v1.activated_by, Some(user));
    assert!(v1.activated_at.is_some(), "activation records its instant");

    let pin = profile_pin_tx(
        &mut tx,
        tenant,
        &NewResearchProfilePin {
            project_id: seeded.project,
            profile_version_id: v1.id,
            pinned_by: Some(user),
        },
    )
    .await
    .expect("pin the project to v1");
    assert_eq!(pin.profile_version_id, v1.id);
    assert_eq!(pin.version_status, "active");
    assert_eq!(pin.content_hash, v1.content_hash);

    // A new version activates: v1 becomes superseded, its definition and hash are untouched,
    // and the pinned project still resolves v1.
    let v2 = profile_version_create_tx(
        &mut tx,
        tenant,
        &NewResearchProfileVersion {
            profile_id: profile.id,
            definition: definition_v2.clone(),
            created_by: Some(user),
        },
    )
    .await
    .expect("create v2");
    assert_eq!(v2.version_no, 2);
    let v2 = profile_activate_tx(&mut tx, tenant, v2.id, Some(user))
        .await
        .expect("activate v2");
    assert_eq!(v2.status, "active");
    assert_eq!(v2.version_no, 2);

    let old = profile_version_get_tx(&mut tx, tenant, v1.id)
        .await
        .expect("read v1");
    assert_eq!(old.status, "superseded");
    assert_eq!(
        old.definition, definition_v1,
        "a superseded version keeps its definition"
    );
    assert_eq!(old.content_hash, v1.content_hash, "the hash is unchanged");
    let pinned = profile_pin_get_tx(&mut tx, tenant, seeded.project)
        .await
        .expect("read the pin")
        .expect("the project is pinned");
    assert_eq!(pinned.profile_version_id, v1.id);
    assert_eq!(pinned.version_status, "superseded");
    assert_eq!(
        pinned.content_hash, v1.content_hash,
        "the pinned version stays reproducible after a newer activation"
    );
    let active = profile_active_version_tx(&mut tx, tenant, profile.id)
        .await
        .expect("read the active version")
        .expect("one active version");
    assert_eq!(active.id, v2.id, "v2 is the profile's active version");

    // Re-activating superseded history is refused; a draft cannot be pinned.
    let reactivate = profile_activate_tx(&mut tx, tenant, v1.id, Some(user)).await;
    assert!(
        matches!(
            reactivate,
            Err(ResearchProfileStoreError::VersionSuperseded)
        ),
        "a superseded version is immutable history: {reactivate:?}"
    );
    let v3 = profile_version_create_tx(
        &mut tx,
        tenant,
        &NewResearchProfileVersion {
            profile_id: profile.id,
            definition: json!({"vocabulary": "hta"}),
            created_by: Some(user),
        },
    )
    .await
    .expect("create v3");
    assert_eq!(v3.status, "draft");
    let draft_pin = profile_pin_tx(
        &mut tx,
        tenant,
        &NewResearchProfilePin {
            project_id: seeded.project,
            profile_version_id: v3.id,
            pinned_by: Some(user),
        },
    )
    .await;
    assert!(
        matches!(
            draft_pin,
            Err(ResearchProfileStoreError::VersionNotActivated)
        ),
        "a project pins an activated version, never a draft: {draft_pin:?}"
    );

    // Cross-tenant: another tenant's scoped transaction sees no profile of this tenant.
    let other = support::seed_tenant(&db.super_pool, "research-profile-other").await;
    let other_tenant = TenantId::from_uuid(other.tenant).expect("other tenant");
    let mut other_tx = begin_scoped(&db.runtime, other_tenant)
        .await
        .expect("other scope");
    let hidden = profile_get_by_key_tx(&mut other_tx, other_tenant, "ahtapol-hta").await;
    assert!(
        matches!(hidden, Err(ResearchProfileStoreError::NotFound(_))),
        "a profile is invisible across tenants: {hidden:?}"
    );
    other_tx
        .rollback()
        .await
        .expect("rollback the other tenant");
    tx.commit().await.expect("commit");

    // The runtime role cannot rewrite a version's content: the database refuses the UPDATE.
    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let rewrite = sqlx::query(
        "UPDATE research_profile_version SET definition = '{}'::jsonb
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(v1.id)
    .execute(&mut *tx)
    .await;
    assert!(
        rewrite.is_err(),
        "the runtime role must not rewrite a profile version definition: {rewrite:?}"
    );
    let _ = tx.rollback().await;
}

/// R1.2 (schema) — the three new tables carry ENABLE + FORCE RLS and the tenant_isolation
/// policy.
#[tokio::test]
async fn research_profile_tables_force_rls() {
    let db = support::TestDb::fresh().await;
    for table in [
        "research_profile",
        "research_profile_version",
        "research_profile_pin",
    ] {
        let (enabled, forced): (bool, bool) = sqlx::query_as(
            "SELECT relrowsecurity, relforcerowsecurity FROM pg_class
              WHERE relname = $1 AND relnamespace = 'public'::regnamespace",
        )
        .bind(table)
        .fetch_one(&db.super_pool)
        .await
        .unwrap_or_else(|error| panic!("{table}: pg_class: {error}"));
        assert!(enabled, "{table}: ENABLE ROW LEVEL SECURITY is missing");
        assert!(forced, "{table}: FORCE ROW LEVEL SECURITY is missing");
        let policies: i64 = sqlx::query_scalar(
            "SELECT count(*) FROM pg_policies
              WHERE schemaname = 'public' AND tablename = $1
                AND policyname = 'tenant_isolation'",
        )
        .bind(table)
        .fetch_one(&db.super_pool)
        .await
        .expect("pg_policies");
        assert_eq!(
            policies, 1,
            "{table}: the tenant_isolation policy is missing"
        );
    }
}

/// R1.3 — the `research` project type materialises the nine phases and the five gates.
#[tokio::test]
async fn the_research_project_type_declares_nine_phases_and_five_gates() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "research-pt").await;
    seed_catalogue(&db.runtime, Some("research-pt"))
        .await
        .expect("seed the catalogue");
    let meta: Value = sqlx::query_scalar(
        "SELECT meta FROM catalogue_entry
          WHERE tenant_id = $1 AND kind = 'project_type' AND code = 'research'",
    )
    .bind(seeded.tenant)
    .fetch_one(&db.super_pool)
    .await
    .expect("the research project type is seeded");
    let phases: Vec<&str> = meta["phases"]
        .as_array()
        .expect("phases is an array")
        .iter()
        .filter_map(Value::as_str)
        .collect();
    assert_eq!(
        phases,
        [
            "protocol",
            "corpus",
            "screening",
            "extraction",
            "appraisal",
            "synthesis",
            "analysis",
            "publication",
            "close"
        ],
        "the nine research phases, in order"
    );
    let gates: Vec<&str> = meta["gates"]
        .as_array()
        .expect("gates is an array")
        .iter()
        .filter_map(Value::as_str)
        .collect();
    assert_eq!(
        gates,
        [
            "protocol_lock",
            "screening_complete",
            "extraction_accepted",
            "appraisal_judged",
            "publication"
        ],
        "the five research gates"
    );
    let card_types: Vec<&str> = meta["card_types"]
        .as_array()
        .expect("card_types is an array")
        .iter()
        .filter_map(|row| row["code"].as_str())
        .collect();
    assert!(
        card_types.contains(&"project_start_request_analysis"),
        "the entry card type is declared: {card_types:?}"
    );
    // R12 (conveyor#3423): one research card type per phase (protocol..publication); `close`
    // keeps `project_closure` and `analysis` also carries `research_spike`.
    for (code, phase) in [
        ("research_protocol", "protocol"),
        ("research_corpus_curation", "corpus"),
        ("research_screening", "screening"),
        ("research_extraction", "extraction"),
        ("research_appraisal", "appraisal"),
        ("research_synthesis", "synthesis"),
        ("research_analysis_run", "analysis"),
        ("research_publication", "publication"),
    ] {
        let row = meta["card_types"]
            .as_array()
            .expect("card_types is an array")
            .iter()
            .find(|row| row["code"].as_str() == Some(code))
            .unwrap_or_else(|| {
                panic!("the {code} card type is declared in the research project type")
            });
        assert_eq!(
            row["phase"].as_str(),
            Some(phase),
            "{code} sits in its phase"
        );
        assert_eq!(
            row["is_entry"].as_bool(),
            Some(false),
            "{code} is not the entry card"
        );
    }
    let matrix = meta["matrix"].as_object().expect("matrix is an object");
    for code in &card_types {
        assert!(
            matrix.contains_key(*code),
            "the matrix carries the lane flow for {code}"
        );
    }
}

/// R1.4 — the legal-governance seat is vacant and resolves `research.interpretation_accept` to
/// `position_vacant`.
#[tokio::test]
async fn the_legal_governance_seat_is_vacant_and_resolves_to_position_vacant() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "research-seat").await;
    member(&db, seeded.tenant, seeded.user).await;
    let counts = seed_research_organisation(&db.super_pool, "research-seat")
        .await
        .expect("install the research organisation");
    assert_eq!(counts.authority_created, 5);

    let tenant = TenantId::from_uuid(seeded.tenant).expect("tenant");
    let (position_id, holder, title): (Uuid, Option<Uuid>, String) = sqlx::query_as(
        "SELECT p.id, p.holder_user_id, p.title
           FROM position p
           JOIN job_catalogue j ON j.id = p.job_id AND j.tenant_id = p.tenant_id
          WHERE p.tenant_id = $1 AND j.job_key = 'legal_governance_owner'",
    )
    .bind(seeded.tenant)
    .fetch_one(&db.super_pool)
    .await
    .expect("the legal-governance seat is seeded");
    assert!(
        holder.is_none(),
        "the legal-governance seat is vacant by default"
    );
    assert_eq!(title, "Legal governance owner");

    let (allowed, decision_class): (bool, String) = sqlx::query_as(
        "SELECT allowed, decision_class FROM position_authority
          WHERE tenant_id = $1 AND position_id = $2 AND action = 'research.interpretation_accept'",
    )
    .bind(seeded.tenant)
    .bind(position_id)
    .fetch_one(&db.super_pool)
    .await
    .expect("the seat's interpretation authority row is seeded");
    assert!(allowed, "the row grants the interpretation decision");
    assert_eq!(decision_class, "approve");
    let adr_rows: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM position_authority
          WHERE tenant_id = $1 AND position_id = $2
            AND action = 'research.regulatory_adr_accept' AND allowed",
    )
    .bind(seeded.tenant)
    .bind(position_id)
    .fetch_one(&db.super_pool)
    .await
    .expect("count the ADR authority rows");
    assert_eq!(
        adr_rows, 1,
        "the seat also holds the regulatory ADR acceptance"
    );

    // The resolver refuses a vacant seat even though its authority row allows — the action
    // layer maps `Vacant` to `409 position_vacant`.
    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let resolved = position_decision_grant_tx(
        &mut tx,
        tenant,
        position_id,
        "research.interpretation_accept",
        "approve",
    )
    .await;
    assert!(
        matches!(resolved, Err(PositionStoreError::Vacant)),
        "a vacant seat refuses: {resolved:?}"
    );
    tx.rollback().await.expect("rollback");
}
