//! R12 of the research capability (conveyor#3423): consumer activation.
//!
//! `cargo test -p conveyor-store --test integration research_activation`.
//!
//! @verify=R12.2 activating a consumer (`business | ahtapol | cs | legal`) in a tenant installs
//! the research organisation template and the consumer's profile, creates the starter research
//! project pinned to the active profile version, its anchored starter protocol version 1 and the
//! RACI `A` over the project naming the department-scoped `research_lead` seat — idempotently;
//! the legal consumer keeps the legal-governance seat vacant and its accountable `Vacant`.

use crate::support;

use conveyor_domain::TenantId;
use conveyor_store::begin_scoped;
use conveyor_store::research_profile::{
    profile_active_version_tx, profile_get_by_key_tx, profile_pin_get_tx,
};
use conveyor_store::research_protocol::{ProtocolAccountable, accountable_holder_tx};
use conveyor_store::seed_organisation::{
    RESEARCH_CONSUMERS, research_consumer_spec, seed_research_activation,
};
use uuid::Uuid;

fn tenant_of(seeded: &support::Seeded) -> TenantId {
    TenantId::from_uuid(seeded.tenant).expect("tenant")
}

/// One active membership for a user — the actor a seeded authority row records and the member
/// a seated position requires.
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

/// R12.2 — every consumer activates once and a second run creates nothing; the starter
/// project is pinned to its profile, its protocol is anchored and draft, and its RACI `A`
/// names the vacant `research_lead` seat.
#[tokio::test]
async fn every_research_consumer_activates_once_and_idempotently() {
    for key in RESEARCH_CONSUMERS {
        let spec = research_consumer_spec(key).expect("every consumed key has a spec");
        let slug = format!("research-activation-{key}");
        let db = support::TestDb::fresh().await;
        let seeded = support::seed_tenant(&db.super_pool, &slug).await;
        member(&db, seeded.tenant, seeded.user).await;
        let tenant = tenant_of(&seeded);

        let first = seed_research_activation(&db.super_pool, &slug, key)
            .await
            .expect("the first activation succeeds");
        assert!(
            first.organisation_created > 0,
            "{key}: the research organisation template is installed"
        );
        assert!(
            first.profile.profile_created || first.profile.version_created,
            "{key}: the consumer profile is seeded: {:?}",
            first.profile
        );
        assert!(
            first.project_created,
            "{key}: the starter project is created"
        );
        assert!(
            first.pin_created,
            "{key}: the project is pinned to the profile"
        );
        assert!(
            first.protocol_created,
            "{key}: the starter protocol is created"
        );
        assert!(
            first.version_created,
            "{key}: the starter protocol version 1 is created"
        );
        assert!(
            first.accountable_created,
            "{key}: the project RACI A is created"
        );

        // The starter project: `research` type in the `protocol` phase, active.
        let (project_id, project_type, phase, status): (
            Uuid,
            Option<String>,
            Option<String>,
            String,
        ) = sqlx::query_as(
            "SELECT id, project_type_code, phase_code, status FROM project
                  WHERE tenant_id = $1 AND key = $2",
        )
        .bind(seeded.tenant)
        .bind(spec.project_key)
        .fetch_one(&db.super_pool)
        .await
        .expect("the starter research project is seeded");
        assert_eq!(
            project_type.as_deref(),
            Some("research"),
            "{key}: research project type"
        );
        assert_eq!(
            phase.as_deref(),
            Some("protocol"),
            "{key}: the project starts in protocol"
        );
        assert_eq!(status, "active", "{key}: the starter project is active");

        // The profile pin points at the profile's active version.
        let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
        let profile = profile_get_by_key_tx(&mut tx, tenant, spec.profile_key)
            .await
            .expect("the consumer profile is seeded");
        let active = profile_active_version_tx(&mut tx, tenant, profile.id)
            .await
            .expect("read the active profile version")
            .expect("the consumer profile has an active version");
        let pin = profile_pin_get_tx(&mut tx, tenant, project_id)
            .await
            .expect("read the project's profile pin")
            .expect("the starter project is pinned");
        assert_eq!(
            pin.profile_version_id, active.id,
            "{key}: pinned to the active version"
        );
        assert_eq!(
            pin.profile_id, profile.id,
            "{key}: pinned to the consumer profile"
        );

        // The starter protocol is anchored to the project and its version 1 is a draft.
        let (protocol_id, anchored_to): (Uuid, Option<Uuid>) = sqlx::query_as(
            "SELECT id, project_id FROM research_protocol
              WHERE tenant_id = $1 AND key = $2",
        )
        .bind(seeded.tenant)
        .bind(spec.protocol_key)
        .fetch_one(&db.super_pool)
        .await
        .expect("the starter protocol is seeded");
        assert_eq!(
            anchored_to,
            Some(project_id),
            "{key}: the protocol is anchored to the project"
        );
        let versions: Vec<(i32, String, String)> = sqlx::query_as(
            "SELECT version_no, status, content_hash FROM research_protocol_version
              WHERE tenant_id = $1 AND protocol_id = $2 ORDER BY version_no",
        )
        .bind(seeded.tenant)
        .bind(protocol_id)
        .fetch_all(&db.super_pool)
        .await
        .expect("the starter protocol versions");
        assert_eq!(versions.len(), 1, "{key}: one starter protocol version");
        assert_eq!(versions[0].0, 1);
        assert_eq!(
            versions[0].1, "draft",
            "{key}: the starter protocol version is a draft"
        );
        assert!(
            !versions[0].2.is_empty(),
            "{key}: the version carries its content hash"
        );

        // The RACI A over the project names the department-scoped `research_lead` seat, which
        // is vacant by construction.
        let (letter, job_key, holder): (String, String, Option<Uuid>) = sqlx::query_as(
            "SELECT r.letter, j.job_key, p.holder_user_id
               FROM raci_assignment r
               JOIN position p ON p.id = r.position_id AND p.tenant_id = r.tenant_id
               JOIN job_catalogue j ON j.id = p.job_id AND j.tenant_id = p.tenant_id
              WHERE r.tenant_id = $1 AND r.subject_kind = 'project' AND r.subject_id = $2
                AND r.letter = 'A'",
        )
        .bind(seeded.tenant)
        .bind(project_id)
        .fetch_one(&db.super_pool)
        .await
        .expect("the project's RACI A row");
        assert_eq!(letter, "A");
        assert_eq!(
            job_key, "research_lead",
            "{key}: the accountable is the research lead seat"
        );
        assert!(
            holder.is_none(),
            "{key}: the research lead seat stays vacant"
        );

        // The accountable lookup resolves the seeded project to a vacant seat.
        let accountable = accountable_holder_tx(&mut tx, tenant, Some(project_id))
            .await
            .expect("resolve the project's accountable");
        assert_eq!(
            accountable,
            ProtocolAccountable::Vacant,
            "{key}: no holder is seated"
        );

        // The legal-governance seat stays vacant for every consumer, legal included.
        let legal_holder: Option<Uuid> = sqlx::query_scalar(
            "SELECT p.holder_user_id
               FROM position p
               JOIN job_catalogue j ON j.id = p.job_id AND j.tenant_id = p.tenant_id
              WHERE p.tenant_id = $1 AND j.job_key = 'legal_governance_owner'",
        )
        .bind(seeded.tenant)
        .fetch_one(&db.super_pool)
        .await
        .expect("the legal-governance seat is seeded");
        assert!(
            legal_holder.is_none(),
            "{key}: the legal-governance seat stays vacant"
        );
        tx.commit().await.expect("commit the reads");

        // The second run creates nothing.
        let second = seed_research_activation(&db.super_pool, &slug, key)
            .await
            .expect("the second activation succeeds");
        assert_eq!(
            second.organisation_created, 0,
            "{key}: the second run creates no template row"
        );
        assert!(
            second.profile.skipped,
            "{key}: the second run skips the active profile"
        );
        assert!(!second.project_created, "{key}: no second project");
        assert!(!second.pin_created, "{key}: no second pin");
        assert!(!second.protocol_created, "{key}: no second protocol");
        assert!(!second.version_created, "{key}: no second protocol version");
        assert!(!second.accountable_created, "{key}: no second RACI A");
    }
}

/// R12.2 — an unknown consumer key is refused and names no tenant rows.
#[tokio::test]
async fn an_unknown_research_consumer_is_refused() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "research-activation-unknown").await;
    member(&db, seeded.tenant, seeded.user).await;
    let error =
        seed_research_activation(&db.super_pool, "research-activation-unknown", "marketing")
            .await
            .expect_err("an unknown consumer is refused");
    assert!(
        error.to_string().contains("unknown research consumer"),
        "the refusal names the consumer: {error}"
    );
    let projects: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM project WHERE tenant_id = $1 AND project_type_code = 'research'",
    )
    .bind(seeded.tenant)
    .fetch_one(&db.super_pool)
    .await
    .expect("count projects");
    assert_eq!(
        projects, 0,
        "no research project is created for an unknown consumer"
    );
}

/// R13.1/R13.4 — activating a consumer installs the capability packs its profile enables,
/// once: a second activation installs nothing and the installed set equals `enabled_packs`.
#[tokio::test]
async fn activation_installs_the_enabled_packs_once() {
    for key in RESEARCH_CONSUMERS {
        let spec = research_consumer_spec(key).expect("consumer spec");
        let slug = format!("research-activation-packs-{key}");
        let db = support::TestDb::fresh().await;
        let seeded = support::seed_tenant(&db.super_pool, &slug).await;
        member(&db, seeded.tenant, seeded.user).await;
        let tenant = tenant_of(&seeded);

        let profile_spec =
            conveyor_store::seed_organisation::research_profile_seed_spec(spec.profile_key)
                .expect("profile seed spec");
        let enabled = conveyor_store::research_pack::enabled_pack_keys(&profile_spec.definition);
        assert!(
            !enabled.is_empty(),
            "{key}: the profile enables capability packs"
        );

        let first = seed_research_activation(&db.super_pool, &slug, key)
            .await
            .expect("first activation");
        assert_eq!(
            first.packs_installed as usize,
            enabled.len(),
            "{key}: every enabled pack is installed on the first activation"
        );
        let second = seed_research_activation(&db.super_pool, &slug, key)
            .await
            .expect("second activation");
        assert_eq!(
            second.packs_installed, 0,
            "{key}: the second run installs nothing"
        );

        let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
        let mut installed: Vec<String> =
            conveyor_store::research_pack::pack_list_tx(&mut tx, tenant)
                .await
                .expect("list packs")
                .into_iter()
                .map(|row| row.key().to_owned())
                .collect();
        tx.commit().await.expect("commit");
        installed.sort();
        let mut want = enabled.clone();
        want.sort();
        assert_eq!(
            installed, want,
            "{key}: installed packs equal enabled_packs"
        );
    }
}
