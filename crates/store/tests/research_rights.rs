//! R20-A of the research capability (conveyor#3423; S1 of the session-8 source-delta
//! register): rights evaluated per (action × use_basis) with territory, attribution, expiry
//! and link-only honoured, plus the append-only `research_rights_grant` override layer.
//!
//! `cargo test -p conveyor-store --test integration research_rights`.
//!
//! @verify=R20.1 each use is allowed or refused on its own basis with territory, attribution,
//!          expiry and link-only honoured; a subject grant overrides the snapshot and a tenant
//!          grant, the latest grant wins, an exact action beats the wildcard, and the grant
//!          table is append-only.

use crate::support;

use chrono::{DateTime, Utc};
use conveyor_domain::TenantId;
use conveyor_store::begin_scoped;
use conveyor_store::research_evidence::{NewResearchEvidence, evidence_capture_tx};
use conveyor_store::research_rights::{
    NewResearchRightsGrant, ResearchRightsError, UseCheck, analysis_input_allowed, apply_grants,
    display_allowed, evaluate_subject_use_tx, evaluate_use, export_allowed, grant_list_tx,
    grant_set_tx, model_inference_allowed, provider_send_allowed, redistribute_allowed,
    store_allowed, translation_allowed,
};
use conveyor_store::research_source::{NewResearchSource, source_register_tx};
use serde_json::json;
use uuid::Uuid;

fn at(raw: &str) -> DateTime<Utc> {
    DateTime::parse_from_rfc3339(raw)
        .expect("rfc3339")
        .with_timezone(&Utc)
}

fn tenant_of(seeded: &support::Seeded) -> TenantId {
    TenantId::from_uuid(seeded.tenant).expect("tenant")
}

fn territory_check<'a>(territory: Option<&'a str>, at: DateTime<Utc>) -> UseCheck<'a> {
    UseCheck {
        territory,
        attribution: None,
        at: Some(at),
    }
}

#[test]
fn each_use_basis_is_evaluated_on_its_own_flag() {
    let rights = json!({
        "store": true,
        "display": true,
        "provider_send": false,
        "model_inference": false,
        "translation": false
    });
    assert!(store_allowed(&rights));
    assert!(display_allowed(&rights));
    assert!(analysis_input_allowed(&rights));
    assert!(export_allowed(&rights));
    assert!(redistribute_allowed(&rights));
    assert!(!provider_send_allowed(&rights));
    assert!(!model_inference_allowed(&rights));
    assert!(!translation_allowed(&rights));

    // A legacy snapshot with only the old flags evaluates exactly as before.
    let legacy = json!({"store": false});
    assert!(!store_allowed(&legacy));
    assert!(!analysis_input_allowed(&legacy));
    assert!(display_allowed(&legacy));
    assert!(provider_send_allowed(&legacy));

    // process:false refuses the provider-bound bases too.
    let no_process = json!({"process": false});
    assert!(!analysis_input_allowed(&no_process));
    assert!(!provider_send_allowed(&no_process));
    assert!(!model_inference_allowed(&no_process));
    assert!(!translation_allowed(&no_process));

    // An explicit per-basis flag under `use_bases` wins over the legacy key.
    let explicit = json!({"use_bases": {"export": true, "display": true}, "export": false});
    assert!(export_allowed(&explicit));
    let refused = json!({"use_bases": {"analysis_input": false}, "process": true, "store": true});
    assert!(!analysis_input_allowed(&refused));

    // An export of restricted-display material stays refused.
    let restricted = json!({"default_display": "restricted", "export": true});
    assert!(display_allowed(&restricted));
    assert!(!export_allowed(&restricted));

    // An unknown basis is refused with the machine reason.
    let verdict = evaluate_use(&rights, "*", "telepathy", &UseCheck::default());
    assert!(!verdict.allowed);
    assert_eq!(verdict.reason, Some("unknown_use_basis"));
}

#[test]
fn territory_attribution_expiry_and_link_only_are_honoured() {
    let territorial = json!({"store": true, "territories": ["NL", "EU"]});
    let at_now = at("2026-12-01T00:00:00Z");
    assert!(
        evaluate_use(
            &territorial,
            "*",
            "store",
            &territory_check(Some("nl"), at_now)
        )
        .allowed
    );
    let refused = evaluate_use(
        &territorial,
        "*",
        "store",
        &territory_check(Some("US"), at_now),
    );
    assert!(!refused.allowed);
    assert_eq!(refused.reason, Some("territory"));
    let missing = evaluate_use(&territorial, "*", "store", &territory_check(None, at_now));
    assert!(!missing.allowed);
    assert_eq!(missing.reason, Some("territory"));
    let world = json!({"territory": "world"});
    assert!(evaluate_use(&world, "*", "store", &territory_check(Some("US"), at_now)).allowed);

    let attributed =
        json!({"display": true, "attribution_required": true, "attribution": "© Trial"});
    let no_attribution = UseCheck {
        territory: None,
        attribution: None,
        at: Some(at_now),
    };
    let refused = evaluate_use(&attributed, "*", "display", &no_attribution);
    assert!(!refused.allowed);
    assert_eq!(refused.reason, Some("attribution_required"));
    assert!(refused.attribution_required);
    assert_eq!(refused.attribution.as_deref(), Some("© Trial"));
    let with_attribution = UseCheck {
        territory: None,
        attribution: Some("© Trial"),
        at: Some(at_now),
    };
    assert!(evaluate_use(&attributed, "*", "display", &with_attribution).allowed);
    // A local use (store) does not need the attribution.
    assert!(evaluate_use(&attributed, "*", "store", &no_attribution).allowed);

    let expiring = json!({"store": true, "expires_at": "2026-12-15T00:00:00Z"});
    let before = UseCheck {
        territory: None,
        attribution: None,
        at: Some(at("2026-12-14T23:59:59Z")),
    };
    assert!(evaluate_use(&expiring, "*", "store", &before).allowed);
    let after = UseCheck {
        territory: None,
        attribution: None,
        at: Some(at("2026-12-15T00:00:00Z")),
    };
    let expired = evaluate_use(&expiring, "*", "store", &after);
    assert!(!expired.allowed);
    assert_eq!(expired.reason, Some("expired"));

    let linked = json!({"zone": "link_only", "store": true, "display": true});
    assert!(evaluate_use(&linked, "*", "display", &no_attribution).allowed);
    for basis in [
        "store",
        "export",
        "analysis_input",
        "provider_send",
        "model_inference",
    ] {
        let verdict = evaluate_use(&linked, "*", basis, &no_attribution);
        assert!(
            !verdict.allowed,
            "{basis} must be refused in a link-only zone"
        );
        assert_eq!(verdict.reason, Some("link_only"));
        assert!(verdict.link_only);
    }
}

#[test]
fn grant_overrides_are_applied_by_subject_exact_action_and_recency() {
    let tenant_id = Uuid::now_v7();
    let source_id = Uuid::now_v7();
    let row =
        |subject_kind: &str,
         subject_id: Option<Uuid>,
         action: &str,
         use_basis: &str,
         allowed: bool,
         created_at: &str| conveyor_store::research_rights::ResearchRightsGrantRow {
            id: Uuid::now_v7(),
            tenant_id,
            subject_kind: subject_kind.to_owned(),
            subject_id,
            action: action.to_owned(),
            use_basis: use_basis.to_owned(),
            allowed,
            territory: json!([]),
            attribution: None,
            expires_at: None,
            link_only: false,
            note: String::new(),
            created_by: None,
            created_at: at(created_at),
        };
    let grants = vec![
        row(
            "tenant",
            None,
            "*",
            "provider_send",
            false,
            "2026-12-01T00:00:00Z",
        ),
        row(
            "source",
            Some(source_id),
            "research.extract_propose",
            "provider_send",
            true,
            "2026-12-01T01:00:00Z",
        ),
        row(
            "source",
            Some(source_id),
            "*",
            "model_inference",
            true,
            "2026-12-01T02:00:00Z",
        ),
        row(
            "tenant",
            None,
            "research.extract_propose",
            "model_inference",
            false,
            "2026-12-01T03:00:00Z",
        ),
    ];
    let snapshot = json!({});
    // Exact action on the subject beats the tenant wildcard.
    let effective = apply_grants(&snapshot, &grants, "research.extract_propose");
    let verdict = evaluate_use(
        &effective,
        "research.extract_propose",
        "provider_send",
        &UseCheck::default(),
    );
    assert!(verdict.allowed);
    // Subject wildcard beats tenant exact action.
    let verdict = evaluate_use(
        &effective,
        "research.extract_propose",
        "model_inference",
        &UseCheck::default(),
    );
    assert!(verdict.allowed);
    // Another action sees the tenant wildcard refusal.
    let effective = apply_grants(&snapshot, &grants, "research.output_export");
    let verdict = evaluate_use(
        &effective,
        "research.output_export",
        "provider_send",
        &UseCheck::default(),
    );
    assert!(!verdict.allowed);
    assert_eq!(verdict.reason, Some("denied"));
}

/// Seed one research source and one evidence row as the runtime role and commit the setup.
async fn seed_source_and_evidence(
    db: &support::TestDb,
    tenant: TenantId,
    user: Uuid,
) -> (Uuid, Uuid) {
    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let source = source_register_tx(
        &mut tx,
        tenant,
        &NewResearchSource {
            kind: "report".to_owned(),
            title: "R20-A licensed source".to_owned(),
            authors: json!([]),
            year: Some(2025),
            meta: json!({}),
            rights: json!({"store": true, "display": true}),
            origin: json!({}),
            source_id: None,
            document_id: None,
            created_by: Some(user),
            authority_level: None,
        },
    )
    .await
    .expect("register source")
    .id;
    let evidence = evidence_capture_tx(
        &mut tx,
        tenant,
        &NewResearchEvidence {
            research_source_id: Some(source),
            document_id: None,
            source_id: None,
            passage_id: None,
            locator: "p. 2".to_owned(),
            selector: json!({"page": 2}),
            quote: "Licensed content.".to_owned(),
            rights: None,
            meta: json!({}),
            captured_by: Some(user),
        },
    )
    .await
    .expect("capture evidence")
    .id;
    tx.commit().await.expect("commit setup");
    (source, evidence)
}

#[tokio::test]
async fn grants_are_recorded_read_immutable_and_evaluated_for_a_subject() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "research-r20a-rights").await;
    let tenant = tenant_of(&seeded);
    let (source, evidence) = seed_source_and_evidence(&db, tenant, seeded.user).await;

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    // Tenant-wide refusal of provider_send for every action.
    grant_set_tx(
        &mut tx,
        tenant,
        &NewResearchRightsGrant {
            subject_kind: "tenant".to_owned(),
            subject_id: None,
            action: "*".to_owned(),
            use_basis: "provider_send".to_owned(),
            allowed: false,
            territory: vec![],
            attribution: None,
            expires_at: None,
            link_only: false,
            note: "tenant refusal".to_owned(),
            created_by: Some(seeded.user),
        },
    )
    .await
    .expect("tenant grant");
    // The source snapshot allows storage and display only; the tenant grant refuses
    // provider_send for the source too, while capture (store) and display are allowed.
    let snapshot = json!({"store": true, "display": true});
    let store = evaluate_subject_use_tx(
        &mut tx,
        tenant,
        "source",
        Some(source),
        &snapshot,
        "research.evidence_capture",
        "store",
        &UseCheck::default(),
    )
    .await
    .expect("store check");
    assert!(store.allowed);
    let send = evaluate_subject_use_tx(
        &mut tx,
        tenant,
        "source",
        Some(source),
        &snapshot,
        "research.extract_propose",
        "provider_send",
        &UseCheck::default(),
    )
    .await
    .expect("provider check");
    assert!(!send.allowed);
    assert_eq!(send.reason, Some("denied"));

    // A newer subject grant for one action allows provider_send on the evidence row only.
    let allowed = grant_set_tx(
        &mut tx,
        tenant,
        &NewResearchRightsGrant {
            subject_kind: "evidence".to_owned(),
            subject_id: Some(evidence),
            action: "research.extract_propose".to_owned(),
            use_basis: "provider_send".to_owned(),
            allowed: true,
            territory: vec!["NL".to_owned()],
            attribution: Some("© Trial".to_owned()),
            expires_at: Some(at("2030-01-01T00:00:00Z")),
            link_only: false,
            note: String::new(),
            created_by: Some(seeded.user),
        },
    )
    .await
    .expect("evidence grant");
    assert!(allowed.allowed);
    let in_territory = UseCheck {
        territory: Some("NL"),
        attribution: Some("© Trial"),
        at: Some(at("2026-12-01T00:00:00Z")),
    };
    let verdict = evaluate_subject_use_tx(
        &mut tx,
        tenant,
        "evidence",
        Some(evidence),
        &snapshot,
        "research.extract_propose",
        "provider_send",
        &in_territory,
    )
    .await
    .expect("evidence check");
    assert!(verdict.allowed);
    assert!(verdict.attribution_required);
    let no_attribution = UseCheck {
        territory: Some("NL"),
        attribution: None,
        at: Some(at("2026-12-01T00:00:00Z")),
    };
    let verdict = evaluate_subject_use_tx(
        &mut tx,
        tenant,
        "evidence",
        Some(evidence),
        &snapshot,
        "research.extract_propose",
        "provider_send",
        &no_attribution,
    )
    .await
    .expect("evidence check");
    assert!(!verdict.allowed);
    assert_eq!(verdict.reason, Some("attribution_required"));
    let other_territory = UseCheck {
        territory: Some("US"),
        attribution: Some("© Trial"),
        at: Some(at("2026-12-01T00:00:00Z")),
    };
    let verdict = evaluate_subject_use_tx(
        &mut tx,
        tenant,
        "evidence",
        Some(evidence),
        &snapshot,
        "research.extract_propose",
        "provider_send",
        &other_territory,
    )
    .await
    .expect("evidence check");
    assert!(!verdict.allowed);
    assert_eq!(verdict.reason, Some("territory"));
    // The evidence grant does not leak to another action.
    let verdict = evaluate_subject_use_tx(
        &mut tx,
        tenant,
        "evidence",
        Some(evidence),
        &snapshot,
        "research.appraise_draft",
        "provider_send",
        &in_territory,
    )
    .await
    .expect("other action check");
    assert!(!verdict.allowed);

    // The list returns rows newest first and the subject filter narrows it.
    let all = grant_list_tx(&mut tx, tenant, None, None)
        .await
        .expect("list");
    assert_eq!(all.len(), 2);
    let subject_rows = grant_list_tx(&mut tx, tenant, Some("evidence"), Some(evidence))
        .await
        .expect("list subject");
    assert_eq!(subject_rows.len(), 1);
    assert_eq!(subject_rows[0].use_basis, "provider_send");

    // Validation: unknown basis, missing subject id, unknown subject.
    let invalid = grant_set_tx(
        &mut tx,
        tenant,
        &NewResearchRightsGrant {
            subject_kind: "tenant".to_owned(),
            subject_id: None,
            action: "*".to_owned(),
            use_basis: "telepathy".to_owned(),
            allowed: true,
            territory: vec![],
            attribution: None,
            expires_at: None,
            link_only: false,
            note: String::new(),
            created_by: None,
        },
    )
    .await;
    assert!(matches!(invalid, Err(ResearchRightsError::Invalid(_))));
    let missing_id = grant_set_tx(
        &mut tx,
        tenant,
        &NewResearchRightsGrant {
            subject_kind: "source".to_owned(),
            subject_id: None,
            action: "*".to_owned(),
            use_basis: "store".to_owned(),
            allowed: true,
            territory: vec![],
            attribution: None,
            expires_at: None,
            link_only: false,
            note: String::new(),
            created_by: None,
        },
    )
    .await;
    assert!(matches!(missing_id, Err(ResearchRightsError::Invalid(_))));
    let unknown = grant_set_tx(
        &mut tx,
        tenant,
        &NewResearchRightsGrant {
            subject_kind: "evidence".to_owned(),
            subject_id: Some(Uuid::now_v7()),
            action: "*".to_owned(),
            use_basis: "store".to_owned(),
            allowed: true,
            territory: vec![],
            attribution: None,
            expires_at: None,
            link_only: false,
            note: String::new(),
            created_by: None,
        },
    )
    .await;
    assert!(matches!(unknown, Err(ResearchRightsError::NotFound(_))));
    tx.commit().await.expect("commit grants");

    // The table is append-only at the database: UPDATE and DELETE are refused.
    let update = sqlx::query("UPDATE research_rights_grant SET allowed = false")
        .execute(&db.super_pool)
        .await;
    assert!(update.is_err(), "UPDATE on a grant row must be refused");
    let delete = sqlx::query("DELETE FROM research_rights_grant")
        .execute(&db.super_pool)
        .await;
    assert!(delete.is_err(), "DELETE on a grant row must be refused");
}
