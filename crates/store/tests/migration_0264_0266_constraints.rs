//! Database-level coverage for the corrective constraints and triggers in migrations 0264-0266.
//!
//! Every assertion drives real SQL against a freshly migrated Postgres 19 database and checks
//! the SQLSTATE plus, for constraints, the constraint name PostgreSQL reports. A migration that
//! silently became a no-op would fail these tests.
//!
//! `cargo test -p conveyor-store --test integration migration_026 -- --nocapture`

use crate::support;

use sqlx::PgPool;
use uuid::Uuid;

const HASH: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";

fn assert_fk_refused(error: &sqlx::Error, expected: &str, what: &str) {
    let database = error
        .as_database_error()
        .unwrap_or_else(|| panic!("{what}: expected a database error, got {error:?}"));
    assert_eq!(
        database.code().as_deref(),
        Some("23503"),
        "{what}: expected a foreign-key violation: {error}"
    );
    assert_eq!(
        database.constraint(),
        Some(expected),
        "{what}: expected the refusal to name {expected}: {error}"
    );
}

fn assert_check_refused(error: &sqlx::Error, expected: &str, what: &str) {
    let database = error
        .as_database_error()
        .unwrap_or_else(|| panic!("{what}: expected a database error, got {error:?}"));
    assert_eq!(
        database.code().as_deref(),
        Some("23514"),
        "{what}: expected a CHECK violation: {error}"
    );
    assert_eq!(
        database.constraint(),
        Some(expected),
        "{what}: expected the refusal to name {expected}: {error}"
    );
}

fn assert_append_only_refused(error: &sqlx::Error, table: &str, what: &str) {
    let database = error
        .as_database_error()
        .unwrap_or_else(|| panic!("{what}: expected a database error, got {error:?}"));
    assert_eq!(
        database.code().as_deref(),
        Some("23514"),
        "{what}: expected the append-only trigger's CHECK-class refusal: {error}"
    );
    let message = database.message();
    assert!(
        message.contains(table) && message.contains("append-only"),
        "{what}: expected the trigger message to name {table} as append-only, got {message:?}"
    );
}

async fn insert_document(pool: &PgPool, tenant: Uuid, title: &str) -> Uuid {
    sqlx::query_scalar("INSERT INTO document (tenant_id, title) VALUES ($1, $2) RETURNING id")
        .bind(tenant)
        .bind(title)
        .fetch_one(pool)
        .await
        .expect("insert document fixture")
}

async fn insert_strategy_set(pool: &PgPool, tenant: Uuid, document: Uuid, title: &str) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO strategy_set (tenant_id, subject, title, document_id)
         VALUES ($1, 'conveyor', $2, $3) RETURNING id",
    )
    .bind(tenant)
    .bind(title)
    .bind(document)
    .fetch_one(pool)
    .await
    .expect("insert strategy_set fixture")
}

async fn insert_icp_profile(
    pool: &PgPool,
    tenant: Uuid,
    strategy_set: Uuid,
    document: Uuid,
    name: &str,
) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO icp_profile (tenant_id, strategy_set_id, name, source_document_id)
         VALUES ($1, $2, $3, $4) RETURNING id",
    )
    .bind(tenant)
    .bind(strategy_set)
    .bind(name)
    .bind(document)
    .fetch_one(pool)
    .await
    .expect("insert icp_profile fixture")
}

async fn insert_campaign(pool: &PgPool, tenant: Uuid, seat: Uuid, name: &str) -> Uuid {
    let programme: Uuid = sqlx::query_scalar(
        "INSERT INTO programme (tenant_id, name, owner_user_id) VALUES ($1, $2, $3) RETURNING id",
    )
    .bind(tenant)
    .bind(format!("{name} programme"))
    .bind(seat)
    .fetch_one(pool)
    .await
    .expect("insert campaign programme fixture");
    let project: Uuid = sqlx::query_scalar(
        "INSERT INTO project (tenant_id, key, name, programme_id)
         VALUES ($1, $2, 'Campaign project', $3) RETURNING id",
    )
    .bind(tenant)
    .bind(format!("CMP-{}", programme.simple()))
    .bind(programme)
    .fetch_one(pool)
    .await
    .expect("insert campaign project fixture");
    sqlx::query_scalar(
        "INSERT INTO campaign (tenant_id, name, accountable_seat, programme_id, project_id)
         VALUES ($1, $2, $3, $4, $5) RETURNING id",
    )
    .bind(tenant)
    .bind(name)
    .bind(seat)
    .bind(programme)
    .bind(project)
    .fetch_one(pool)
    .await
    .expect("insert campaign fixture")
}

async fn seeded_decision(pool: &PgPool, tenant: Uuid, approval: Uuid) -> Uuid {
    sqlx::query_scalar(
        "SELECT id FROM approval_decision
          WHERE tenant_id = $1 AND approval_id = $2
          ORDER BY created_at, id LIMIT 1",
    )
    .bind(tenant)
    .bind(approval)
    .fetch_one(pool)
    .await
    .expect("read the seeded approval decision")
}

async fn insert_sales_proposal(pool: &PgPool, tenant: Uuid, document: Uuid, title: &str) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO sales_proposal (tenant_id, title, document_id)
         VALUES ($1, $2, $3) RETURNING id",
    )
    .bind(tenant)
    .bind(title)
    .bind(document)
    .fetch_one(pool)
    .await
    .expect("insert sales_proposal fixture")
}

async fn insert_sales_contract(pool: &PgPool, tenant: Uuid, document: Uuid, title: &str) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO sales_contract (tenant_id, title, document_id)
         VALUES ($1, $2, $3) RETURNING id",
    )
    .bind(tenant)
    .bind(title)
    .bind(document)
    .fetch_one(pool)
    .await
    .expect("insert sales_contract fixture")
}

async fn try_insert_sales_quote(
    pool: &PgPool,
    tenant: Uuid,
    basis: Uuid,
    document: Uuid,
) -> Result<Uuid, sqlx::Error> {
    sqlx::query_scalar(
        "INSERT INTO sales_quote
             (tenant_id, title, pricing_basis_id, basis_document_id, basis_document_version,
              currency, discount_bps, tax_bps, subtotal_cents, discount_cents, tax_cents,
              total_cents, line_count, content_hash)
         VALUES ($1, 'Quote', $2, $3, 1, 'USD', 0, 0, 1000, 0, 0, 1000, 1, $4)
         RETURNING id",
    )
    .bind(tenant)
    .bind(basis)
    .bind(document)
    .bind(HASH)
    .fetch_one(pool)
    .await
}

async fn try_insert_sales_document_template(
    pool: &PgPool,
    tenant: Uuid,
    document: Uuid,
) -> Result<Uuid, sqlx::Error> {
    sqlx::query_scalar(
        "INSERT INTO sales_document_template
             (tenant_id, template_key, template_kind, version, title, body_template,
              document_id, document_version, content_hash)
         VALUES ($1, 'quote.default', 'proposal', 1, 'Quote template', NULL, $2, 1, $3)
         RETURNING id",
    )
    .bind(tenant)
    .bind(document)
    .bind(HASH)
    .fetch_one(pool)
    .await
}

#[allow(clippy::too_many_arguments)]
async fn try_insert_proposal_acceptance(
    pool: &PgPool,
    tenant: Uuid,
    proposal: Uuid,
    document: Uuid,
    approval: Uuid,
    decision: Uuid,
    accepted_by: Uuid,
    role: &str,
) -> Result<Uuid, sqlx::Error> {
    sqlx::query_scalar(
        "INSERT INTO sales_proposal_acceptance
             (tenant_id, proposal_id, proposal_version, document_id, document_version,
              approval_id, decision_id, accepted_by, accepted_by_role, terms_snapshot,
              content_hash)
         VALUES ($1, $2, 1, $3, 1, $4, $5, $6, $7, 'Accepted terms', $8)
         RETURNING id",
    )
    .bind(tenant)
    .bind(proposal)
    .bind(document)
    .bind(approval)
    .bind(decision)
    .bind(accepted_by)
    .bind(role)
    .bind(HASH)
    .fetch_one(pool)
    .await
}

#[allow(clippy::too_many_arguments)]
async fn try_insert_contract_acceptance(
    pool: &PgPool,
    tenant: Uuid,
    contract: Uuid,
    document: Uuid,
    approval: Uuid,
    decision: Uuid,
    accepted_by: Uuid,
    role: &str,
) -> Result<Uuid, sqlx::Error> {
    sqlx::query_scalar(
        "INSERT INTO sales_contract_acceptance
             (tenant_id, contract_id, contract_version, document_id, document_version,
              approval_id, decision_id, accepted_by, accepted_by_role, terms_snapshot,
              content_hash)
         VALUES ($1, $2, 1, $3, 1, $4, $5, $6, $7, 'Accepted terms', $8)
         RETURNING id",
    )
    .bind(tenant)
    .bind(contract)
    .bind(document)
    .bind(approval)
    .bind(decision)
    .bind(accepted_by)
    .bind(role)
    .bind(HASH)
    .fetch_one(pool)
    .await
}

async fn try_insert_discovery_record(
    pool: &PgPool,
    tenant: Uuid,
    campaign: Uuid,
    profile: Uuid,
    board: Uuid,
    list: Uuid,
    owner: Uuid,
) -> Result<Uuid, sqlx::Error> {
    sqlx::query_scalar(
        "INSERT INTO discovery_record
             (tenant_id, campaign_id, icp_profile_id, board_id, list_id, owner_id)
         VALUES ($1, $2, $3, $4, $5, $6)
         RETURNING id",
    )
    .bind(tenant)
    .bind(campaign)
    .bind(profile)
    .bind(board)
    .bind(list)
    .bind(owner)
    .fetch_one(pool)
    .await
}

/// Migration 0264: the four ICP/strategy document references are tenant-composite, and
/// `campaign_target` / `campaign_member` carry the append-only trigger.
#[tokio::test]
async fn migration_0264_composite_document_fks_and_campaign_append_only_triggers() {
    let db = support::TestDb::fresh().await;
    let a = support::seed_tenant(&db.super_pool, "0264-a").await;
    let b = support::seed_tenant(&db.super_pool, "0264-b").await;

    let doc_a = insert_document(&db.super_pool, a.tenant, "Tenant A source").await;
    let doc_b = insert_document(&db.super_pool, b.tenant, "Tenant B source").await;
    let set_a = insert_strategy_set(&db.super_pool, a.tenant, doc_a, "Strategy A").await;

    // icp_profile.source_document_id
    let refused = sqlx::query(
        "INSERT INTO icp_profile (tenant_id, strategy_set_id, name, source_document_id)
         VALUES ($1, $2, 'Cross-tenant profile', $3)",
    )
    .bind(a.tenant)
    .bind(set_a)
    .bind(doc_b)
    .execute(&db.super_pool)
    .await
    .expect_err("a cross-tenant profile source document must be refused");
    assert_fk_refused(
        &refused,
        "icp_profile_source_document_fk",
        "icp_profile cross-tenant source_document_id",
    );
    let profile_a = insert_icp_profile(
        &db.super_pool,
        a.tenant,
        set_a,
        doc_a,
        "Same-tenant profile",
    )
    .await;

    // icp_persona.source_document_id
    let refused = sqlx::query(
        "INSERT INTO icp_persona (tenant_id, icp_profile_id, name, source_document_id)
         VALUES ($1, $2, 'Cross-tenant persona', $3)",
    )
    .bind(a.tenant)
    .bind(profile_a)
    .bind(doc_b)
    .execute(&db.super_pool)
    .await
    .expect_err("a cross-tenant persona source document must be refused");
    assert_fk_refused(
        &refused,
        "icp_persona_source_document_fk",
        "icp_persona cross-tenant source_document_id",
    );
    sqlx::query(
        "INSERT INTO icp_persona (tenant_id, icp_profile_id, name, source_document_id)
         VALUES ($1, $2, 'Same-tenant persona', $3)",
    )
    .bind(a.tenant)
    .bind(profile_a)
    .bind(doc_a)
    .execute(&db.super_pool)
    .await
    .expect("a same-tenant persona source document inserts");

    // icp_segment.source_document_id
    let refused = sqlx::query(
        "INSERT INTO icp_segment (tenant_id, icp_profile_id, name, source_document_id)
         VALUES ($1, $2, 'Cross-tenant segment', $3)",
    )
    .bind(a.tenant)
    .bind(profile_a)
    .bind(doc_b)
    .execute(&db.super_pool)
    .await
    .expect_err("a cross-tenant segment source document must be refused");
    assert_fk_refused(
        &refused,
        "icp_segment_source_document_fk",
        "icp_segment cross-tenant source_document_id",
    );
    sqlx::query(
        "INSERT INTO icp_segment (tenant_id, icp_profile_id, name, source_document_id)
         VALUES ($1, $2, 'Same-tenant segment', $3)",
    )
    .bind(a.tenant)
    .bind(profile_a)
    .bind(doc_a)
    .execute(&db.super_pool)
    .await
    .expect("a same-tenant segment source document inserts");

    // strategy_artefact.document_id
    let refused = sqlx::query(
        "INSERT INTO strategy_artefact
             (tenant_id, strategy_set_id, category, title, document_id)
         VALUES ($1, $2, 'go-to-market', 'Cross-tenant artefact', $3)",
    )
    .bind(a.tenant)
    .bind(set_a)
    .bind(doc_b)
    .execute(&db.super_pool)
    .await
    .expect_err("a cross-tenant strategy artefact document must be refused");
    assert_fk_refused(
        &refused,
        "strategy_artefact_document_fk",
        "strategy_artefact cross-tenant document_id",
    );
    sqlx::query(
        "INSERT INTO strategy_artefact
             (tenant_id, strategy_set_id, category, title, document_id)
         VALUES ($1, $2, 'swot-balanced-scorecard', 'Same-tenant artefact', $3)",
    )
    .bind(a.tenant)
    .bind(set_a)
    .bind(doc_a)
    .execute(&db.super_pool)
    .await
    .expect("a same-tenant strategy artefact document inserts");

    // ── append-only triggers added by 0264 ──────────────────────────────────────────────
    let campaign_a = insert_campaign(&db.super_pool, a.tenant, a.user, "Trigger campaign").await;

    let target_id: Uuid = sqlx::query_scalar(
        "INSERT INTO campaign_target (tenant_id, campaign_id, target_kind, target_ref)
         VALUES ($1, $2, 'company', 'Acme') RETURNING id",
    )
    .bind(a.tenant)
    .bind(campaign_a)
    .fetch_one(&db.super_pool)
    .await
    .expect("insert campaign_target fixture");

    let update = sqlx::query(
        "UPDATE campaign_target SET label = 'changed' WHERE tenant_id = $1 AND id = $2",
    )
    .bind(a.tenant)
    .bind(target_id)
    .execute(&db.super_pool)
    .await
    .expect_err("campaign_target UPDATE must be refused");
    assert_append_only_refused(&update, "campaign_target", "campaign_target UPDATE");

    let delete = sqlx::query("DELETE FROM campaign_target WHERE tenant_id = $1 AND id = $2")
        .bind(a.tenant)
        .bind(target_id)
        .execute(&db.super_pool)
        .await
        .expect_err("campaign_target DELETE must be refused");
    assert_append_only_refused(&delete, "campaign_target", "campaign_target DELETE");

    let member_id: Uuid = sqlx::query_scalar(
        "INSERT INTO campaign_member (tenant_id, campaign_id, user_id)
         VALUES ($1, $2, $3) RETURNING id",
    )
    .bind(a.tenant)
    .bind(campaign_a)
    .bind(a.user)
    .fetch_one(&db.super_pool)
    .await
    .expect("insert campaign_member fixture");

    let update =
        sqlx::query("UPDATE campaign_member SET role = 'owner' WHERE tenant_id = $1 AND id = $2")
            .bind(a.tenant)
            .bind(member_id)
            .execute(&db.super_pool)
            .await
            .expect_err("campaign_member UPDATE must be refused");
    assert_append_only_refused(&update, "campaign_member", "campaign_member UPDATE");

    let delete = sqlx::query("DELETE FROM campaign_member WHERE tenant_id = $1 AND id = $2")
        .bind(a.tenant)
        .bind(member_id)
        .execute(&db.super_pool)
        .await
        .expect_err("campaign_member DELETE must be refused");
    assert_append_only_refused(&delete, "campaign_member", "campaign_member DELETE");
}

/// Migration 0265: the four sales document references are tenant-composite, and
/// `discovery_record.board_id` / `list_id` carry tenant-composite foreign keys.
#[tokio::test]
async fn migration_0265_composite_document_board_and_list_fks() {
    let db = support::TestDb::fresh().await;
    let a = support::seed_tenant(&db.super_pool, "0265-a").await;
    let b = support::seed_tenant(&db.super_pool, "0265-b").await;

    let doc_a = insert_document(&db.super_pool, a.tenant, "Tenant A document").await;
    let doc_b = insert_document(&db.super_pool, b.tenant, "Tenant B document").await;

    // sales_quote.basis_document_id
    let basis_a: Uuid = sqlx::query_scalar(
        "INSERT INTO pricing_basis (tenant_id, title, document_id, document_version)
         VALUES ($1, 'Pricing basis A', $2, 1) RETURNING id",
    )
    .bind(a.tenant)
    .bind(doc_a)
    .fetch_one(&db.super_pool)
    .await
    .expect("insert pricing_basis fixture");
    let refused = try_insert_sales_quote(&db.super_pool, a.tenant, basis_a, doc_b)
        .await
        .expect_err("a cross-tenant quote basis document must be refused");
    assert_fk_refused(
        &refused,
        "sales_quote_basis_document_fk",
        "sales_quote cross-tenant basis_document_id",
    );
    try_insert_sales_quote(&db.super_pool, a.tenant, basis_a, doc_a)
        .await
        .expect("a same-tenant quote basis document inserts");

    // sales_document_template.document_id
    let refused = try_insert_sales_document_template(&db.super_pool, a.tenant, doc_b)
        .await
        .expect_err("a cross-tenant template document must be refused");
    assert_fk_refused(
        &refused,
        "sales_document_template_document_fk",
        "sales_document_template cross-tenant document_id",
    );
    try_insert_sales_document_template(&db.super_pool, a.tenant, doc_a)
        .await
        .expect("a same-tenant template document inserts");

    // sales_proposal_acceptance.document_id
    let decision = seeded_decision(&db.super_pool, a.tenant, a.approval).await;
    let proposal_cross =
        insert_sales_proposal(&db.super_pool, a.tenant, doc_a, "Cross-doc proposal").await;
    let refused = try_insert_proposal_acceptance(
        &db.super_pool,
        a.tenant,
        proposal_cross,
        doc_b,
        a.approval,
        decision,
        a.user,
        "owner",
    )
    .await
    .expect_err("a cross-tenant proposal acceptance document must be refused");
    assert_fk_refused(
        &refused,
        "sales_proposal_acceptance_document_fk",
        "sales_proposal_acceptance cross-tenant document_id",
    );
    try_insert_proposal_acceptance(
        &db.super_pool,
        a.tenant,
        proposal_cross,
        doc_a,
        a.approval,
        decision,
        a.user,
        "owner",
    )
    .await
    .expect("a same-tenant proposal acceptance document inserts");

    // sales_contract_acceptance.document_id
    let contract_cross =
        insert_sales_contract(&db.super_pool, a.tenant, doc_a, "Cross-doc contract").await;
    let refused = try_insert_contract_acceptance(
        &db.super_pool,
        a.tenant,
        contract_cross,
        doc_b,
        a.approval,
        decision,
        a.user,
        "owner",
    )
    .await
    .expect_err("a cross-tenant contract acceptance document must be refused");
    assert_fk_refused(
        &refused,
        "sales_contract_acceptance_document_fk",
        "sales_contract_acceptance cross-tenant document_id",
    );
    try_insert_contract_acceptance(
        &db.super_pool,
        a.tenant,
        contract_cross,
        doc_a,
        a.approval,
        decision,
        a.user,
        "owner",
    )
    .await
    .expect("a same-tenant contract acceptance document inserts");

    // discovery_record.board_id / list_id
    let campaign_a = insert_campaign(&db.super_pool, a.tenant, a.user, "Discovery campaign").await;
    let set_a = insert_strategy_set(&db.super_pool, a.tenant, doc_a, "Discovery set").await;
    let profile_a =
        insert_icp_profile(&db.super_pool, a.tenant, set_a, doc_a, "Discovery profile").await;

    let refused = try_insert_discovery_record(
        &db.super_pool,
        a.tenant,
        campaign_a,
        profile_a,
        b.board,
        a.list,
        a.user,
    )
    .await
    .expect_err("a cross-tenant discovery board must be refused");
    assert_fk_refused(
        &refused,
        "discovery_record_board_fk",
        "discovery_record cross-tenant board_id",
    );

    let refused = try_insert_discovery_record(
        &db.super_pool,
        a.tenant,
        campaign_a,
        profile_a,
        a.board,
        b.list,
        a.user,
    )
    .await
    .expect_err("a cross-tenant discovery list must be refused");
    assert_fk_refused(
        &refused,
        "discovery_record_list_fk",
        "discovery_record cross-tenant list_id",
    );

    try_insert_discovery_record(
        &db.super_pool,
        a.tenant,
        campaign_a,
        profile_a,
        a.board,
        a.list,
        a.user,
    )
    .await
    .expect("a same-tenant discovery board and list insert");
}

/// Migration 0266: `campaign.budget_id` is a tenant-composite FK to `campaign_budget`.
#[tokio::test]
async fn migration_0266_campaign_budget_fk_rejects_a_cross_tenant_budget() {
    let db = support::TestDb::fresh().await;
    let a = support::seed_tenant(&db.super_pool, "0266-a").await;
    let b = support::seed_tenant(&db.super_pool, "0266-b").await;

    let campaign_a = insert_campaign(&db.super_pool, a.tenant, a.user, "Budget campaign A").await;
    let campaign_b = insert_campaign(&db.super_pool, b.tenant, b.user, "Budget campaign B").await;

    let budget_b: Uuid = sqlx::query_scalar(
        "INSERT INTO campaign_budget (tenant_id, campaign_id, ceiling_usd)
         VALUES ($1, $2, 100.00) RETURNING id",
    )
    .bind(b.tenant)
    .bind(campaign_b)
    .fetch_one(&db.super_pool)
    .await
    .expect("insert tenant B campaign_budget fixture");

    let refused =
        sqlx::query("UPDATE campaign SET budget_id = $1 WHERE tenant_id = $2 AND id = $3")
            .bind(budget_b)
            .bind(a.tenant)
            .bind(campaign_a)
            .execute(&db.super_pool)
            .await
            .expect_err("a cross-tenant campaign budget must be refused");
    assert_fk_refused(
        &refused,
        "campaign_budget_fk",
        "campaign.budget_id cross-tenant campaign_budget",
    );

    let budget_a: Uuid = sqlx::query_scalar(
        "INSERT INTO campaign_budget (tenant_id, campaign_id, ceiling_usd)
         VALUES ($1, $2, 50.00) RETURNING id",
    )
    .bind(a.tenant)
    .bind(campaign_a)
    .fetch_one(&db.super_pool)
    .await
    .expect("insert tenant A campaign_budget fixture");

    sqlx::query("UPDATE campaign SET budget_id = $1 WHERE tenant_id = $2 AND id = $3")
        .bind(budget_a)
        .bind(a.tenant)
        .bind(campaign_a)
        .execute(&db.super_pool)
        .await
        .expect("a same-tenant campaign budget links");
    let stored: Option<Uuid> =
        sqlx::query_scalar("SELECT budget_id FROM campaign WHERE tenant_id = $1 AND id = $2")
            .bind(a.tenant)
            .bind(campaign_a)
            .fetch_one(&db.super_pool)
            .await
            .expect("read stored budget_id");
    assert_eq!(stored, Some(budget_a));

    // The column stays nullable: clearing the link is allowed.
    sqlx::query("UPDATE campaign SET budget_id = NULL WHERE tenant_id = $1 AND id = $2")
        .bind(a.tenant)
        .bind(campaign_a)
        .execute(&db.super_pool)
        .await
        .expect("clearing campaign.budget_id is allowed");
}

/// Migration 0266: both acceptance role snapshots widened the CHECK to the five membership roles.
#[tokio::test]
async fn migration_0266_acceptance_role_checks_accept_kata_executor_and_refuse_unknown() {
    let db = support::TestDb::fresh().await;
    let a = support::seed_tenant(&db.super_pool, "0266-role").await;
    let doc_a = insert_document(&db.super_pool, a.tenant, "Acceptance document").await;
    let decision = seeded_decision(&db.super_pool, a.tenant, a.approval).await;

    // sales_proposal_acceptance
    let proposal_kata =
        insert_sales_proposal(&db.super_pool, a.tenant, doc_a, "Kata proposal").await;
    try_insert_proposal_acceptance(
        &db.super_pool,
        a.tenant,
        proposal_kata,
        doc_a,
        a.approval,
        decision,
        a.user,
        "kata_executor",
    )
    .await
    .expect("kata_executor is a valid proposal acceptance role");

    let proposal_unknown =
        insert_sales_proposal(&db.super_pool, a.tenant, doc_a, "Unknown-role proposal").await;
    let refused = try_insert_proposal_acceptance(
        &db.super_pool,
        a.tenant,
        proposal_unknown,
        doc_a,
        a.approval,
        decision,
        a.user,
        "guest",
    )
    .await
    .expect_err("an unknown proposal acceptance role must be refused");
    assert_check_refused(
        &refused,
        "sales_proposal_acceptance_accepted_by_role_check",
        "sales_proposal_acceptance unknown role",
    );

    // sales_contract_acceptance
    let contract_kata =
        insert_sales_contract(&db.super_pool, a.tenant, doc_a, "Kata contract").await;
    try_insert_contract_acceptance(
        &db.super_pool,
        a.tenant,
        contract_kata,
        doc_a,
        a.approval,
        decision,
        a.user,
        "kata_executor",
    )
    .await
    .expect("kata_executor is a valid contract acceptance role");

    let contract_unknown =
        insert_sales_contract(&db.super_pool, a.tenant, doc_a, "Unknown-role contract").await;
    let refused = try_insert_contract_acceptance(
        &db.super_pool,
        a.tenant,
        contract_unknown,
        doc_a,
        a.approval,
        decision,
        a.user,
        "guest",
    )
    .await
    .expect_err("an unknown contract acceptance role must be refused");
    assert_check_refused(
        &refused,
        "sales_contract_acceptance_accepted_by_role_check",
        "sales_contract_acceptance unknown role",
    );
}

/// Migration 0258's append-only guard on `campaign_budget_approval` (included here because the
/// 0264-0266 follow-up touched the same campaign/budget family and no test exercised it).
#[tokio::test]
async fn campaign_budget_approval_is_append_only() {
    let db = support::TestDb::fresh().await;
    let a = support::seed_tenant(&db.super_pool, "0258-trigger").await;
    let campaign_a =
        insert_campaign(&db.super_pool, a.tenant, a.user, "Budget approval campaign").await;
    let budget_a: Uuid = sqlx::query_scalar(
        "INSERT INTO campaign_budget (tenant_id, campaign_id, ceiling_usd)
         VALUES ($1, $2, 100.00) RETURNING id",
    )
    .bind(a.tenant)
    .bind(campaign_a)
    .fetch_one(&db.super_pool)
    .await
    .expect("insert campaign_budget fixture");

    let crossing_id: Uuid = sqlx::query_scalar(
        "INSERT INTO campaign_budget_approval
             (tenant_id, budget_id, campaign_id, approval_id, trigger_kind,
              proposed_ceiling_usd, target)
         VALUES ($1, $2, $3, $4, 'ceiling', 200.00, 'campaign_budget') RETURNING id",
    )
    .bind(a.tenant)
    .bind(budget_a)
    .bind(campaign_a)
    .bind(a.approval)
    .fetch_one(&db.super_pool)
    .await
    .expect("insert campaign_budget_approval fixture");

    let update = sqlx::query(
        "UPDATE campaign_budget_approval SET observed_spent_usd = 10
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(a.tenant)
    .bind(crossing_id)
    .execute(&db.super_pool)
    .await
    .expect_err("campaign_budget_approval UPDATE must be refused");
    assert_append_only_refused(
        &update,
        "campaign_budget_approval",
        "campaign_budget_approval UPDATE",
    );

    let delete =
        sqlx::query("DELETE FROM campaign_budget_approval WHERE tenant_id = $1 AND id = $2")
            .bind(a.tenant)
            .bind(crossing_id)
            .execute(&db.super_pool)
            .await
            .expect_err("campaign_budget_approval DELETE must be refused");
    assert_append_only_refused(
        &delete,
        "campaign_budget_approval",
        "campaign_budget_approval DELETE",
    );
}
