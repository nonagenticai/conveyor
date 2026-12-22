//! @verify=ERPREG.1.2 — the governance ERP register links existing documents and programmes
//! without duplicating a document table, and every new table carries FORCE RLS and the runtime
//! role's schema-wide grant (conveyor#3355).

#[path = "support/mod.rs"]
mod support;

use conveyor_domain::TenantId;
use conveyor_store::begin_scoped;
use conveyor_store::erp::{
    ErpStoreError, NewErpCommitment, NewErpContract, NewErpDelivery, NewErpInvoice, NewErpParty,
    NewErpPayment,
};
use serde_json::json;
use uuid::Uuid;

const TABLES: [&str; 6] = [
    "erp_party",
    "erp_contract",
    "erp_commitment",
    "erp_invoice",
    "erp_payment",
    "erp_delivery",
];

#[tokio::test]
async fn erp_links_existing_documents_and_registers_grants() {
    let db = support::TestDb::fresh().await;
    let a = support::seed_tenant(&db.super_pool, "erp-a").await;
    let b = support::seed_tenant(&db.super_pool, "erp-b").await;
    let tenant_a = TenantId::from_uuid(a.tenant).expect("non-nil tenant A");

    // Existing rows in tenant A: a document (the one governed record, never an ERP copy), a
    // project deliverable, and tenant B's document for the cross-tenant link refusal.
    let document: Uuid = sqlx::query_scalar(
        "INSERT INTO document (tenant_id, title) VALUES ($1, 'Contract 1') RETURNING id",
    )
    .bind(a.tenant)
    .fetch_one(&db.super_pool)
    .await
    .expect("insert tenant A document");
    let deliverable: Uuid = sqlx::query_scalar(
        "INSERT INTO project_deliverable (tenant_id, project_id, name, kind)
         VALUES ($1, $2, 'Milestone 1', 'milestone') RETURNING id",
    )
    .bind(a.tenant)
    .bind(a.project)
    .fetch_one(&db.super_pool)
    .await
    .expect("insert tenant A deliverable");
    let foreign_document: Uuid = sqlx::query_scalar(
        "INSERT INTO document (tenant_id, title) VALUES ($1, 'Foreign doc') RETURNING id",
    )
    .bind(b.tenant)
    .fetch_one(&db.super_pool)
    .await
    .expect("insert tenant B document");

    // Every new table carries ENABLE + FORCE RLS, the tenant default and the tenant_isolation
    // policy, and the runtime role's schema-wide grant reaches it.
    for table in TABLES {
        let (enabled, forced): (bool, bool) = sqlx::query_as(
            "SELECT relrowsecurity, relforcerowsecurity FROM pg_class WHERE relname = $1",
        )
        .bind(table)
        .fetch_one(&db.super_pool)
        .await
        .unwrap_or_else(|error| panic!("{table}: pg_class row: {error}"));
        assert!(enabled, "{table}: ENABLE ROW LEVEL SECURITY is missing");
        assert!(forced, "{table}: FORCE ROW LEVEL SECURITY is missing");

        let default: Option<String> = sqlx::query_scalar(
            "SELECT column_default FROM information_schema.columns
              WHERE table_schema = 'public' AND table_name = $1 AND column_name = 'tenant_id'",
        )
        .bind(table)
        .fetch_one(&db.super_pool)
        .await
        .unwrap_or_else(|error| panic!("{table}: tenant_id default: {error}"));
        assert!(
            default
                .as_deref()
                .is_some_and(|value| value.contains("app_current_tenant")),
            "{table}: tenant_id must default to app_current_tenant(), got {default:?}"
        );

        let policies: i64 = sqlx::query_scalar(
            "SELECT count(*) FROM pg_policies
              WHERE schemaname = 'public' AND tablename = $1 AND policyname = 'tenant_isolation'",
        )
        .bind(table)
        .fetch_one(&db.super_pool)
        .await
        .unwrap_or_else(|error| panic!("{table}: pg_policies: {error}"));
        assert_eq!(
            policies, 1,
            "{table}: the tenant_isolation policy is missing"
        );

        for privilege in ["SELECT", "INSERT", "UPDATE", "DELETE"] {
            let granted: bool = sqlx::query_scalar(
                "SELECT has_table_privilege('conveyor_runtime', $1::text, $2::text)",
            )
            .bind(table)
            .bind(privilege)
            .fetch_one(&db.super_pool)
            .await
            .unwrap_or_else(|error| panic!("{table}: has_table_privilege {privilege}: {error}"));
            assert!(
                granted,
                "{table}: conveyor_runtime lacks {privilege} — the schema-wide grant did not reach it"
            );
        }
    }

    // No separate ERP document table (or any other erp_* table) exists: the contract links the
    // existing document row.
    let erp_tables: Vec<String> = sqlx::query_scalar(
        "SELECT tablename FROM pg_tables
          WHERE schemaname = 'public' AND tablename LIKE 'erp\\_%'
          ORDER BY tablename",
    )
    .fetch_all(&db.super_pool)
    .await
    .expect("list the erp_* tables");
    let mut expected_tables: Vec<String> = TABLES.iter().map(|t| (*t).to_owned()).collect();
    expected_tables.sort();
    assert_eq!(
        erp_tables, expected_tables,
        "the ERP register is exactly the six tables — no ERP document table"
    );

    // Write all six resources as the runtime role, linking the existing document and programme.
    let mut tx = begin_scoped(&db.runtime, tenant_a)
        .await
        .expect("scope the runtime write to tenant A");
    let party = conveyor_store::erp::create_party_tx(
        &mut tx,
        tenant_a,
        &NewErpParty {
            kind: "supplier".to_owned(),
            name: "Acme Supply".to_owned(),
            contact_name: Some("Pat".to_owned()),
            contact_email: Some("pat@acme.invalid".to_owned()),
            master_entity_id: Some("tenant".to_owned()),
            extra: json!({"source": "erp-register-test"}),
        },
    )
    .await
    .expect("runtime creates a party");
    assert_eq!(party.kind, "supplier");

    let contract = conveyor_store::erp::create_contract_tx(
        &mut tx,
        tenant_a,
        &NewErpContract {
            party_id: Some(party.id),
            title: "Supply contract".to_owned(),
            terms_version: Some(2),
            programme_id: Some(a.programme),
            project_id: Some(a.project),
            document_id: Some(document),
            extra: json!({}),
        },
    )
    .await
    .expect("runtime creates a contract linked to the existing document and programme");
    assert_eq!(contract.document_id, Some(document));
    assert_eq!(contract.programme_id, Some(a.programme));
    assert_eq!(contract.party_id, Some(party.id));
    assert_eq!(contract.terms_version, 2);
    assert_eq!(contract.status, "draft");

    let commitment = conveyor_store::erp::create_commitment_tx(
        &mut tx,
        tenant_a,
        &NewErpCommitment {
            contract_id: contract.id,
            title: "Purchase order 1".to_owned(),
            programme_id: Some(a.programme),
            project_id: Some(a.project),
            wbs_node_id: None,
            lines: json!([{"description": "delivery", "amount_minor": 10000}]),
            total_amount_minor: 10000,
            currency: Some("EUR".to_owned()),
            extra: json!({}),
        },
    )
    .await
    .expect("runtime creates a commitment");

    let invoice = conveyor_store::erp::create_invoice_tx(
        &mut tx,
        tenant_a,
        &NewErpInvoice {
            contract_id: Some(contract.id),
            commitment_id: Some(commitment.id),
            direction: "payable".to_owned(),
            amount_minor: 10000,
            currency: Some("EUR".to_owned()),
            issued_at: None,
            due_at: None,
            extra: json!({}),
        },
    )
    .await
    .expect("runtime creates an invoice");

    let payment = conveyor_store::erp::create_payment_tx(
        &mut tx,
        tenant_a,
        &NewErpPayment {
            direction: "payable".to_owned(),
            amount_minor: 10000,
            currency: Some("EUR".to_owned()),
            method: Some("bank_transfer".to_owned()),
            reference: Some("PO-1".to_owned()),
            contract_id: Some(contract.id),
            commitment_id: Some(commitment.id),
            invoice_id: Some(invoice.id),
            extra: json!({}),
        },
    )
    .await
    .expect("runtime creates a payment");

    let delivery = conveyor_store::erp::create_delivery_tx(
        &mut tx,
        tenant_a,
        &NewErpDelivery {
            title: "Milestone 1 acceptance".to_owned(),
            programme_id: Some(a.programme),
            project_id: Some(a.project),
            project_deliverable_id: Some(deliverable),
            notes: None,
            extra: json!({}),
        },
    )
    .await
    .expect("runtime creates a delivery");
    assert_eq!(delivery.project_deliverable_id, Some(deliverable));

    let fetched = conveyor_store::erp::get_contract_tx(&mut tx, tenant_a, contract.id)
        .await
        .expect("read the contract back")
        .expect("the contract exists");
    assert_eq!(fetched.document_id, Some(document));
    assert_eq!(fetched.programme_id, Some(a.programme));
    assert_eq!(payment.invoice_id, Some(invoice.id));

    // A linked row in another tenant is refused before the FK — no cross-tenant link.
    let refused = conveyor_store::erp::create_contract_tx(
        &mut tx,
        tenant_a,
        &NewErpContract {
            party_id: None,
            title: "Cross-tenant document".to_owned(),
            terms_version: None,
            programme_id: None,
            project_id: None,
            document_id: Some(foreign_document),
            extra: json!({}),
        },
    )
    .await;
    assert!(
        matches!(refused, Err(ErpStoreError::InvalidInput(ref detail)) if detail.contains("document_id")),
        "a contract may not link another tenant's document: {refused:?}"
    );
    tx.rollback().await.expect("roll back the runtime scope");
}
