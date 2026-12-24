//! conveyor#3147 (C-U1, absorbs DU2): the seven domain vocabulary, the 9→7 remap, the trigger
//! floor, the prior-release compatibility path and the store/provisioning mapping.
//!
//! The migration itself is proved through `TestDb::fresh_at(225)` — the prior release's schema —
//! then `sqlx::raw_sql(include_str!(0279…))` executed as `conveyor_migrate` (the non-bypass
//! table owner), so the FORCE-RLS lift/restore and the per-tenant data move run exactly as in a
//! deploy.
//!
//! `cargo test -p conveyor-store --test capability_domain_vocabulary`.

#[path = "../../../apps/server/tests/common/mod.rs"]
mod common;

#[path = "support/mod.rs"]
mod support;

use conveyor_domain::TenantId;
use conveyor_store::begin_scoped;
use conveyor_store::capability::{self, NewCapability};
use conveyor_store::capability_domain;
use conveyor_store::provisioning::STARTER_CAPABILITIES;
use serde_json::json;
use sqlx::PgPool;
use uuid::Uuid;

const MIGRATION: &str = include_str!("../../../migrations/0280_capability_domain_vocabulary.sql");

const SEVEN: [&str; 7] = [
    "strategy_architecture",
    "programme_benefits",
    "organisation_governance",
    "delivery_operations",
    "market_content",
    "measurement_data",
    "platform_tools",
];

const LEGACY_NINE: [(&str, &str); 9] = [
    ("content", "Content"),
    ("website", "Website"),
    ("marketing", "Marketing"),
    ("sales_crm", "Sales & CRM"),
    ("fulfilment", "Fulfilment"),
    ("conversation", "Conversation"),
    ("research", "Research"),
    ("money", "Money"),
    ("operations", "Operations"),
];

fn expected_mapped(old: &str) -> &'static str {
    match old {
        "content" | "website" | "marketing" | "sales_crm" => "market_content",
        "operations" => "organisation_governance",
        "fulfilment" => "delivery_operations",
        "conversation" => "platform_tools",
        "research" | "money" => "measurement_data",
        other => panic!("not a legacy code: {other}"),
    }
}

fn tenant_id(id: Uuid) -> TenantId {
    TenantId::from_uuid(id).expect("non-nil tenant id")
}

async fn bare_tenant(pool: &PgPool, slug: &str) -> Uuid {
    sqlx::query_scalar("INSERT INTO tenant (slug, name) VALUES ($1, $2) RETURNING id")
        .bind(slug)
        .bind(format!("Tenant {slug}"))
        .fetch_one(pool)
        .await
        .expect("insert the tenant")
}

async fn insert_old_domains(pool: &PgPool, tenant: Uuid) -> Vec<(String, Uuid)> {
    let mut rows = Vec::new();
    for (code, label) in LEGACY_NINE {
        let id: Uuid = sqlx::query_scalar(
            "INSERT INTO capability_domain (tenant_id, code, label)
             VALUES ($1, $2, $3)
             ON CONFLICT (tenant_id, code) DO UPDATE SET code = EXCLUDED.code
             RETURNING id",
        )
        .bind(tenant)
        .bind(code)
        .bind(label)
        .fetch_one(pool)
        .await
        .expect("seed a legacy domain");
        rows.push((code.to_owned(), id));
    }
    rows
}

async fn insert_capability(
    pool: &PgPool,
    tenant: Uuid,
    code: &str,
    domain_id: Option<Uuid>,
) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO capability (tenant_id, code, label, status, domain_id)
         VALUES ($1, $2, $2, 'active', $3)
         RETURNING id",
    )
    .bind(tenant)
    .bind(code)
    .bind(domain_id)
    .fetch_one(pool)
    .await
    .expect("insert a capability")
}

/// scenario id CU1.1
#[tokio::test]
async fn migration_seeds_seven_defaults_and_remaps_every_capability_without_loss() {
    let db = support::TestDb::fresh_at(225).await;
    let seeded = support::seed_tenant(&db.super_pool, "domains-remap").await;
    let old = insert_old_domains(&db.super_pool, seeded.tenant).await;

    let mut capability_ids = Vec::new();
    for (code, _) in &old {
        let domain_id = old
            .iter()
            .find(|(name, _)| name == code)
            .map(|(_, id)| *id)
            .expect("the legacy domain row");
        capability_ids.push(
            insert_capability(
                &db.super_pool,
                seeded.tenant,
                &format!("cap_{code}"),
                Some(domain_id),
            )
            .await,
        );
    }
    let before: i64 =
        sqlx::query_scalar("SELECT count(*)::bigint FROM capability WHERE tenant_id = $1")
            .bind(seeded.tenant)
            .fetch_one(&db.super_pool)
            .await
            .expect("count before");
    assert_eq!(before, 9, "one capability per legacy domain");

    sqlx::raw_sql(MIGRATION)
        .execute(&db.owner)
        .await
        .expect("apply 0278 as the non-bypass schema owner");

    let after: i64 =
        sqlx::query_scalar("SELECT count(*)::bigint FROM capability WHERE tenant_id = $1")
            .bind(seeded.tenant)
            .fetch_one(&db.super_pool)
            .await
            .expect("count after");
    assert_eq!(after, before, "the remap loses no capability row");
    assert_eq!(capability_ids.len(), 9);

    let unassigned: i64 = sqlx::query_scalar(
        "SELECT count(*)::bigint FROM capability WHERE tenant_id = $1 AND domain_id IS NULL",
    )
    .bind(seeded.tenant)
    .fetch_one(&db.super_pool)
    .await
    .expect("count unassigned");
    assert_eq!(
        unassigned, 0,
        "every capability has a domain after the remap"
    );

    // capability_domains.list's store path returns the seven defaults.
    let tenant = tenant_id(seeded.tenant);
    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let domains = capability_domain::ensure_capability_domains_tx(&mut tx, tenant)
        .await
        .expect("list the domains");
    tx.commit().await.expect("commit");
    let mut codes: Vec<String> = domains.into_iter().map(|row| row.code).collect();
    codes.sort();
    let mut expected: Vec<String> = SEVEN.iter().map(|code| (*code).to_owned()).collect();
    expected.sort();
    assert_eq!(codes, expected, "the seven default codes are listed");

    // FORCE RLS is restored on both tables.
    let force: Vec<(String, bool)> = sqlx::query_as(
        "SELECT relname, relforcerowsecurity FROM pg_class
          WHERE relname IN ('capability', 'capability_domain') ORDER BY relname",
    )
    .fetch_all(&db.super_pool)
    .await
    .expect("read pg_class");
    assert_eq!(
        force,
        vec![
            ("capability".to_owned(), true),
            ("capability_domain".to_owned(), true)
        ],
        "the migration restores FORCE RLS"
    );
}

/// scenario id CU1.2
#[tokio::test]
async fn each_legacy_domain_maps_to_its_corrected_new_domain() {
    let db = support::TestDb::fresh_at(225).await;
    let seeded = support::seed_tenant(&db.super_pool, "domains-map").await;
    let old = insert_old_domains(&db.super_pool, seeded.tenant).await;
    for (code, _) in &old {
        let domain_id = old
            .iter()
            .find(|(name, _)| name == code)
            .map(|(_, id)| *id)
            .expect("the legacy domain row");
        insert_capability(
            &db.super_pool,
            seeded.tenant,
            &format!("cap_{code}"),
            Some(domain_id),
        )
        .await;
    }

    sqlx::raw_sql(MIGRATION)
        .execute(&db.owner)
        .await
        .expect("apply 0278");

    for (code, _) in LEGACY_NINE {
        let capability = format!("cap_{code}");
        let mapped: String = sqlx::query_scalar(
            "SELECT d.code
               FROM capability c JOIN capability_domain d
                 ON d.tenant_id = c.tenant_id AND d.id = c.domain_id
              WHERE c.tenant_id = $1 AND c.code = $2",
        )
        .bind(seeded.tenant)
        .bind(&capability)
        .fetch_one(&db.super_pool)
        .await
        .expect("read the remapped capability");
        assert_eq!(
            mapped,
            expected_mapped(code),
            "{code} must map to {}",
            expected_mapped(code)
        );
    }
}

/// scenario id CU1.3
#[tokio::test]
async fn trigger_ensures_defaults_only_and_chooses_the_fallback_domain() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "domains-trigger").await;

    // A tenant custom code, a renamed default code and a renamed governance label survive.
    let custom_id: Uuid = sqlx::query_scalar(
        "INSERT INTO capability_domain (tenant_id, code, label)
         VALUES ($1, 'brand_voice', 'Brand voice') RETURNING id",
    )
    .bind(seeded.tenant)
    .fetch_one(&db.super_pool)
    .await
    .expect("insert a custom domain");
    let renamed_id: Uuid = sqlx::query_scalar(
        "INSERT INTO capability_domain (tenant_id, code, label)
         VALUES ($1, 'market_content', 'Market & Story') RETURNING id",
    )
    .bind(seeded.tenant)
    .fetch_one(&db.super_pool)
    .await
    .expect("insert a renamed default");
    sqlx::query(
        "INSERT INTO capability_domain (tenant_id, code, label)
         VALUES ($1, 'organisation_governance', 'Governance (ours)')",
    )
    .bind(seeded.tenant)
    .execute(&db.super_pool)
    .await
    .expect("insert a renamed governance default");

    // A raw insert without domain_id fires the trigger.
    let (capability_id, domain_id): (Uuid, Uuid) = sqlx::query_as(
        "INSERT INTO capability (tenant_id, code, label, status)
         VALUES ($1, 'trigger_probe', 'Trigger probe', 'active')
         RETURNING id, domain_id",
    )
    .bind(seeded.tenant)
    .fetch_one(&db.super_pool)
    .await
    .expect("the trigger fills the default domain");

    let chosen: String = sqlx::query_scalar("SELECT code FROM capability_domain WHERE id = $1")
        .bind(domain_id)
        .fetch_one(&db.super_pool)
        .await
        .expect("read the chosen domain");
    assert_eq!(
        chosen, "organisation_governance",
        "the trigger chooses organisation_governance"
    );

    let rows: Vec<(String, String, Uuid)> = sqlx::query_as(
        "SELECT code, label, id FROM capability_domain WHERE tenant_id = $1 ORDER BY code",
    )
    .bind(seeded.tenant)
    .fetch_all(&db.super_pool)
    .await
    .expect("read the domains");
    let mut codes: Vec<String> = rows.iter().map(|(code, _, _)| code.clone()).collect();
    codes.sort();
    let mut want: Vec<String> = SEVEN.iter().map(|code| (*code).to_owned()).collect();
    want.push("brand_voice".to_owned());
    want.sort();
    assert_eq!(codes, want, "seven defaults plus the custom code");
    let market = rows
        .iter()
        .find(|(code, _, _)| code == "market_content")
        .expect("market_content survives");
    assert_eq!(market.1, "Market & Story", "the tenant label is preserved");
    assert_eq!(market.2, renamed_id, "the existing row is not replaced");
    let governance = rows
        .iter()
        .find(|(code, _, _)| code == "organisation_governance")
        .expect("organisation_governance survives");
    assert_eq!(
        governance.1, "Governance (ours)",
        "a renamed default label is preserved"
    );
    let custom = rows
        .iter()
        .find(|(code, _, _)| code == "brand_voice")
        .expect("the custom code survives");
    assert_eq!(custom.2, custom_id);

    // The trigger's second insert keeps the existing rows and does not replace the capability's
    // explicit domain.
    let custom_capability: (Uuid, Uuid) = sqlx::query_as(
        "INSERT INTO capability (tenant_id, code, label, status, domain_id)
         VALUES ($1, 'custom_probe', 'Custom probe', 'active', $2)
         RETURNING id, domain_id",
    )
    .bind(seeded.tenant)
    .bind(custom_id)
    .fetch_one(&db.super_pool)
    .await
    .expect("insert a capability with an explicit custom domain");
    assert_eq!(custom_capability.1, custom_id);
    assert_ne!(custom_capability.0, capability_id);
}

/// scenario id CU1.4
#[tokio::test]
async fn prior_release_lazy_ensure_of_the_nine_codes_still_runs() {
    let db = support::TestDb::fresh_at(225).await;
    let seeded = support::seed_tenant(&db.super_pool, "domains-prior").await;
    insert_old_domains(&db.super_pool, seeded.tenant).await;
    let operations: Uuid = sqlx::query_scalar(
        "SELECT id FROM capability_domain WHERE tenant_id = $1 AND code = 'operations'",
    )
    .bind(seeded.tenant)
    .fetch_one(&db.super_pool)
    .await
    .expect("operations domain");
    insert_capability(
        &db.super_pool,
        seeded.tenant,
        "prior_probe",
        Some(operations),
    )
    .await;

    sqlx::raw_sql(MIGRATION)
        .execute(&db.owner)
        .await
        .expect("apply 0278");

    // The prior release's `ensure_capability_domains_tx` loops the nine legacy inserts with
    // `ON CONFLICT DO NOTHING`; it must still run without error against the new schema.
    let tenant = tenant_id(seeded.tenant);
    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    for (code, label) in LEGACY_NINE {
        sqlx::query(
            "INSERT INTO capability_domain (tenant_id, code, label)
             VALUES ($1, $2, $3)
             ON CONFLICT (tenant_id, code) DO NOTHING",
        )
        .bind(seeded.tenant)
        .bind(code)
        .bind(label)
        .execute(&mut *tx)
        .await
        .expect("the prior release's lazy ensure stays runnable");
    }
    tx.commit().await.expect("commit");

    let codes: Vec<String> =
        sqlx::query_scalar("SELECT code FROM capability_domain WHERE tenant_id = $1 ORDER BY code")
            .bind(seeded.tenant)
            .fetch_all(&db.super_pool)
            .await
            .expect("read the domains");
    for code in SEVEN {
        assert!(
            codes.iter().any(|row| row == code),
            "{code} is still present"
        );
    }
    for (code, _) in LEGACY_NINE {
        assert!(
            codes.iter().any(|row| row == code),
            "the prior release's lazy ensure re-ensured {code} idempotently"
        );
    }
    assert_eq!(
        codes.len(),
        16,
        "seven defaults plus nine re-ensured legacy codes"
    );

    // The default labels are unchanged by the re-ensure.
    let market_label: String = sqlx::query_scalar(
        "SELECT label FROM capability_domain WHERE tenant_id = $1 AND code = 'market_content'",
    )
    .bind(seeded.tenant)
    .fetch_one(&db.super_pool)
    .await
    .expect("market_content label");
    assert_eq!(market_label, "Market & content");
}

/// scenario id CU1.5
#[tokio::test]
async fn custom_and_renamed_domains_survive_while_unreferenced_legacy_rows_are_deleted() {
    let db = support::TestDb::fresh_at(225).await;
    let seeded = support::seed_tenant(&db.super_pool, "domains-custom").await;
    let old = insert_old_domains(&db.super_pool, seeded.tenant).await;

    // A tenant custom code and a pre-existing renamed row for a new default code.
    let custom_id: Uuid = sqlx::query_scalar(
        "INSERT INTO capability_domain (tenant_id, code, label)
         VALUES ($1, 'brand_voice', 'Brand voice') RETURNING id",
    )
    .bind(seeded.tenant)
    .fetch_one(&db.super_pool)
    .await
    .expect("insert a custom domain");
    let renamed_new_id: Uuid = sqlx::query_scalar(
        "INSERT INTO capability_domain (tenant_id, code, label)
         VALUES ($1, 'market_content', 'Market & Story') RETURNING id",
    )
    .bind(seeded.tenant)
    .fetch_one(&db.super_pool)
    .await
    .expect("insert a renamed default");

    let content_domain = old
        .iter()
        .find(|(code, _)| code == "content")
        .map(|(_, id)| *id)
        .expect("content domain");
    let operations_domain = old
        .iter()
        .find(|(code, _)| code == "operations")
        .map(|(_, id)| *id)
        .expect("operations domain");
    let content_capability = insert_capability(
        &db.super_pool,
        seeded.tenant,
        "custom_content",
        Some(content_domain),
    )
    .await;
    let custom_capability = insert_capability(
        &db.super_pool,
        seeded.tenant,
        "custom_voice",
        Some(custom_id),
    )
    .await;
    let ops_capability = insert_capability(
        &db.super_pool,
        seeded.tenant,
        "custom_ops",
        Some(operations_domain),
    )
    .await;

    sqlx::raw_sql(MIGRATION)
        .execute(&db.owner)
        .await
        .expect("apply 0278");

    // Custom and renamed rows survive with their identity and label.
    let custom: (String, String) = sqlx::query_as(
        "SELECT code, label FROM capability_domain WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seeded.tenant)
    .bind(custom_id)
    .fetch_one(&db.super_pool)
    .await
    .expect("the custom row survives");
    assert_eq!(custom, ("brand_voice".to_owned(), "Brand voice".to_owned()));
    let renamed: (String, String) = sqlx::query_as(
        "SELECT code, label FROM capability_domain WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seeded.tenant)
    .bind(renamed_new_id)
    .fetch_one(&db.super_pool)
    .await
    .expect("the renamed default survives");
    assert_eq!(
        renamed,
        ("market_content".to_owned(), "Market & Story".to_owned()),
        "the default insert does not overwrite a tenant label"
    );

    // Every legacy row is now unreferenced and deleted.
    let legacy_left: i64 = sqlx::query_scalar(
        "SELECT count(*)::bigint FROM capability_domain
          WHERE tenant_id = $1
            AND code IN ('content', 'website', 'marketing', 'sales_crm', 'fulfilment',
                         'conversation', 'research', 'money', 'operations')",
    )
    .bind(seeded.tenant)
    .fetch_one(&db.super_pool)
    .await
    .expect("count legacy rows");
    assert_eq!(
        legacy_left, 0,
        "unreferenced legacy rows are deleted, not hidden"
    );

    // Capabilities point at the seven default rows; the custom row is untouched.
    let content_domain_after: Uuid =
        sqlx::query_scalar("SELECT domain_id FROM capability WHERE id = $1")
            .bind(content_capability)
            .fetch_one(&db.super_pool)
            .await
            .expect("content capability domain");
    assert_eq!(
        content_domain_after, renamed_new_id,
        "the remap targets the tenant's surviving market_content row"
    );
    let ops_domain_after: String = sqlx::query_scalar(
        "SELECT d.code FROM capability c JOIN capability_domain d ON d.id = c.domain_id
          WHERE c.id = $1",
    )
    .bind(ops_capability)
    .fetch_one(&db.super_pool)
    .await
    .expect("operations capability domain");
    assert_eq!(ops_domain_after, "organisation_governance");
    let custom_domain_after: Uuid =
        sqlx::query_scalar("SELECT domain_id FROM capability WHERE id = $1")
            .bind(custom_capability)
            .fetch_one(&db.super_pool)
            .await
            .expect("custom capability domain");
    assert_eq!(
        custom_domain_after, custom_id,
        "the custom link is untouched"
    );

    // No CHECK freezes the code set: a new tenant-added code inserts cleanly after the migration.
    sqlx::query(
        "INSERT INTO capability_domain (tenant_id, code, label)
         VALUES ($1, 'tenant_extra', 'Tenant extra')",
    )
    .bind(seeded.tenant)
    .execute(&db.super_pool)
    .await
    .expect("the code set is open");
    let frozen: i64 = sqlx::query_scalar(
        "SELECT count(*)::bigint FROM pg_constraint
          WHERE conrelid = 'capability_domain'::regclass
            AND contype = 'c'
            AND pg_get_constraintdef(oid) LIKE '%strategy_architecture%'",
    )
    .fetch_one(&db.super_pool)
    .await
    .expect("read capability_domain constraints");
    assert_eq!(frozen, 0, "no CHECK constraint freezes the domain code set");
}

/// scenario id CU1.6
#[tokio::test]
async fn store_fallback_and_starters_carry_the_corrected_mapping() {
    assert_eq!(
        capability_domain::DOMAIN_CODES.map(|(code, _)| code),
        SEVEN,
        "DOMAIN_CODES is the seven-code default seed set"
    );
    for (code, label) in capability_domain::DOMAIN_CODES {
        assert!(
            !code.is_empty() && !label.is_empty(),
            "a default has a code and label"
        );
    }
    assert_eq!(capability_domain::DOMAIN_CODES.len(), 7);

    // Starters keep their codes and map to the seven defaults.
    let expected_starters = [
        ("content", "market_content"),
        ("website", "market_content"),
        ("marketing", "market_content"),
        ("sales_crm", "market_content"),
        ("fulfilment", "delivery_operations"),
        ("conversation", "platform_tools"),
        ("research_insight", "measurement_data"),
        ("money", "measurement_data"),
        ("operations_governance", "organisation_governance"),
    ];
    assert_eq!(STARTER_CAPABILITIES.len(), expected_starters.len());
    for (starter, (code, domain)) in STARTER_CAPABILITIES.iter().zip(expected_starters) {
        assert_eq!(starter.code, code, "starter codes are unchanged");
        assert_eq!(
            starter.domain, domain,
            "{code} maps to the seven-code domain"
        );
        assert!(
            SEVEN.contains(&starter.domain),
            "{code} lands in one of the seven defaults"
        );
    }

    // The store creates an unassigned capability in organisation_governance.
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "domains-store").await;
    let tenant = tenant_id(seeded.tenant);
    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let created = capability::create_capability_tx(
        &mut tx,
        tenant,
        &NewCapability {
            portfolio_id: None,
            parent_id: None,
            domain_id: None,
            code: "fallback_probe".to_owned(),
            label: "Fallback probe".to_owned(),
            description: String::new(),
            status: "draft".to_owned(),
            meta: json!({}),
            action_patterns: Vec::new(),
        },
    )
    .await
    .expect("create without a domain");
    let fallback_code: String =
        sqlx::query_scalar("SELECT code FROM capability_domain WHERE id = $1")
            .bind(created.domain_id.expect("domain assigned"))
            .fetch_one(&mut *tx)
            .await
            .expect("read the fallback domain code");
    assert_eq!(fallback_code, "organisation_governance");
    tx.commit().await.expect("commit");

    // When organisation_governance is absent the helper chooses the tenant's first domain.
    let other = bare_tenant(&db.super_pool, "domains-store-fallback").await;
    let first_id: Uuid = sqlx::query_scalar(
        "INSERT INTO capability_domain (tenant_id, code, label)
         VALUES ($1, 'aaa_first', 'First') RETURNING id",
    )
    .bind(other)
    .fetch_one(&db.super_pool)
    .await
    .expect("custom first domain");
    let mut tx = begin_scoped(&db.runtime, tenant_id(other))
        .await
        .expect("scope fallback tenant");
    let picked = capability_domain::default_domain_id_tx(&mut tx, tenant_id(other))
        .await
        .expect("default domain helper");
    assert_eq!(
        picked,
        Some(first_id),
        "the first domain by code is the fallback"
    );
    tx.commit().await.expect("commit");

    // With organisation_governance present it wins over a lexically earlier code.
    sqlx::query(
        "INSERT INTO capability_domain (tenant_id, code, label)
         VALUES ($1, 'organisation_governance', 'Organisation & governance')",
    )
    .bind(other)
    .execute(&db.super_pool)
    .await
    .expect("insert organisation_governance");
    let mut tx = begin_scoped(&db.runtime, tenant_id(other))
        .await
        .expect("scope fallback tenant");
    let preferred: String = sqlx::query_scalar("SELECT code FROM capability_domain WHERE id = $1")
        .bind(
            capability_domain::default_domain_id_tx(&mut tx, tenant_id(other))
                .await
                .expect("default domain helper")
                .expect("a domain"),
        )
        .fetch_one(&mut *tx)
        .await
        .expect("read code");
    assert_eq!(preferred, "organisation_governance");
    tx.commit().await.expect("commit");
}
