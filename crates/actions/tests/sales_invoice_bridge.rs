//! Sales-acceptance → ERP invoice bridge (owner direction 2026-12-25, migration 0291).
//!
//! @verify=PRICING.4 an accepted `sales_contract_acceptance` bridges to a draft receivable
//!                 `erp_invoice`: amount_minor = sales_contract.amount_cents, currency =
//!                 sales_contract.currency, direction = receivable, with the sales contract,
//!                 acceptance, content hash, governed document id/version and terms-snapshot
//!                 sha256 in `extra`; an absent `erp_contract_id` creates a draft `erp_contract`
//!                 in the same transaction, a supplied one must be active (409
//!                 `erp_contract_not_active`) and tenant-scoped (404); a zero-amount sales
//!                 contract is refused 422 `sales_contract_amount_zero`; a second bridge for
//!                 the same acceptance is refused 409 `invoice_exists` carrying the existing
//!                 invoice id; a missing or other-tenant acceptance is 404.
//!
//! Runtime pending preflight; this file is source-complete and is not claimed compiled.

use crate::support;

use serde_json::{Value, json};
use uuid::Uuid;

const TOKEN: &str = "dev:alice";
const B_TOKEN: &str = "dev:bob";
const DUE_AT: &str = "2027-02-01T00:00:00Z";

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

fn text(value: &Value, field: &str) -> String {
    value[field]
        .as_str()
        .unwrap_or_else(|| panic!("{field} is not a string in {value}"))
        .to_owned()
}

async fn call(running: &support::Running, action: &str, token: &str, input: Value) -> (u16, Value) {
    running.invoke(action, token, input, None, None, None).await
}

struct AcceptedContract {
    contract_id: String,
    document_id: String,
    acceptance_id: String,
    content_hash: String,
    document_version: i64,
}

/// Create a sales contract, submit it, have the distinct reviewer approve it, and record the
/// person acceptance event — the exact flow `contract.accept` requires.
async fn accepted_contract(
    running: &support::Running,
    title: &str,
    body: &str,
    currency: &str,
    amount_cents: i64,
) -> AcceptedContract {
    let (status, created) = call(
        running,
        "contract.create",
        TOKEN,
        json!({
            "title": title,
            "body": body,
            "currency": currency,
            "amount_cents": amount_cents,
        }),
    )
    .await;
    assert_eq!(status, 201, "contract.create: {created}");
    let created_out = output(&created);
    let contract_id = text(created_out, "id");
    let document_id = text(created_out, "document_id");
    let initial_version = created_out["version"].as_i64().expect("contract version");

    let (status, submitted) = call(
        running,
        "contract.submit",
        TOKEN,
        json!({"contract_id": contract_id}),
    )
    .await;
    assert_eq!(status, 201, "contract.submit: {submitted}");
    let approval_id = text(output(&submitted), "approval_id");
    let current_version = initial_version + 1;

    let (status, approved) = call(
        running,
        "approvals.decide",
        support::REVIEWER,
        json!({"approval_id": approval_id, "decision": "approve", "note": "approved"}),
    )
    .await;
    assert_eq!(status, 200, "approvals.decide: {approved}");

    let (status, accepted) = call(
        running,
        "contract.accept",
        TOKEN,
        json!({"contract_id": contract_id, "expected_version": current_version}),
    )
    .await;
    assert_eq!(status, 201, "contract.accept: {accepted}");
    let accepted_out = output(&accepted);
    AcceptedContract {
        contract_id,
        document_id,
        acceptance_id: text(accepted_out, "id"),
        content_hash: text(accepted_out, "content_hash"),
        document_version: accepted_out["document_version"]
            .as_i64()
            .expect("accepted document version"),
    }
}

/// @verify=PRICING.4
/// @verify=REF.5
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn pricing_4_acceptance_bridges_to_receivable_invoice() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let _other = support::seed(&pg, "dev-b", "bob", "Bob").await;
    let running = support::Running::start(&pg).await;

    let accepted = accepted_contract(
        &running,
        "Contract — Bridge",
        "# Contract\n\nBridge terms for invoicing.",
        "EUR",
        250_000,
    )
    .await;

    let (status, created) = call(
        &running,
        "erp.invoice_from_acceptance",
        TOKEN,
        json!({"acceptance_id": accepted.acceptance_id, "due_at": DUE_AT}),
    )
    .await;
    assert_eq!(status, 201, "bridge: {created}");
    let out = output(&created);
    let invoice_id = text(out, "id");
    let erp_contract_id = text(out, "erp_contract_id");
    assert_eq!(out["direction"], "receivable", "{out}");
    assert_eq!(out["amount_minor"], 250_000, "{out}");
    assert_eq!(out["currency"], "EUR", "{out}");
    assert_eq!(out["status"], "draft", "{out}");
    assert_eq!(out["contract_id"], erp_contract_id.as_str(), "{out}");
    assert_eq!(
        out["sales_contract_acceptance_id"],
        accepted.acceptance_id.as_str(),
        "{out}"
    );
    assert_eq!(out["erp_contract_created"], true, "{out}");
    assert!(!out["issued_at"].is_null(), "{out}");
    assert_eq!(out["due_at"], DUE_AT, "{out}");
    let extra = &out["extra"];
    assert_eq!(
        extra["sales_contract_id"],
        accepted.contract_id.as_str(),
        "{extra}"
    );
    assert_eq!(
        extra["sales_contract_acceptance_id"],
        accepted.acceptance_id.as_str(),
        "{extra}"
    );
    assert_eq!(
        extra["acceptance_content_hash"],
        accepted.content_hash.as_str(),
        "{extra}"
    );
    assert_eq!(
        extra["document_id"],
        accepted.document_id.as_str(),
        "{extra}"
    );
    assert_eq!(
        extra["document_version"], accepted.document_version,
        "{extra}"
    );
    assert_eq!(
        extra["terms_snapshot_sha256"],
        accepted.content_hash.as_str(),
        "{extra}"
    );

    // The invoice reads back with the acceptance link.
    let (status, fetched) = call(
        &running,
        "erp.invoice_get",
        TOKEN,
        json!({"id": invoice_id}),
    )
    .await;
    assert_eq!(status, 200, "invoice_get: {fetched}");
    assert_eq!(
        output(&fetched)["sales_contract_acceptance_id"],
        accepted.acceptance_id.as_str(),
        "{fetched}"
    );

    // The auto-created ERP contract is a draft carrying the acceptance provenance.
    let (status, contract) = call(
        &running,
        "erp.contract_get",
        TOKEN,
        json!({"id": erp_contract_id}),
    )
    .await;
    assert_eq!(status, 200, "contract_get: {contract}");
    let contract_out = output(&contract);
    assert_eq!(contract_out["title"], "Contract — Bridge", "{contract_out}");
    assert_eq!(contract_out["status"], "draft", "{contract_out}");
    assert_eq!(
        contract_out["extra"]["source"], "sales_acceptance",
        "{contract_out}"
    );
    assert_eq!(
        contract_out["extra"]["sales_contract_id"],
        accepted.contract_id.as_str(),
        "{contract_out}"
    );
    assert_eq!(
        contract_out["extra"]["sales_contract_acceptance_id"],
        accepted.acceptance_id.as_str(),
        "{contract_out}"
    );
    assert_eq!(
        contract_out["extra"]["acceptance_content_hash"],
        accepted.content_hash.as_str(),
        "{contract_out}"
    );

    // A second bridge for the same acceptance is refused 409 carrying the existing invoice id.
    let (status, refused) = call(
        &running,
        "erp.invoice_from_acceptance",
        TOKEN,
        json!({"acceptance_id": accepted.acceptance_id, "due_at": "2027-03-01T00:00:00Z"}),
    )
    .await;
    assert_eq!(status, 409, "duplicate bridge: {refused}");
    let refused_out = output(&refused);
    assert_eq!(refused_out["type"], "invoice_exists", "{refused}");
    assert_eq!(
        refused_out["current"]["id"],
        invoice_id.as_str(),
        "{refused}"
    );
    let linked: i64 = sqlx::query_scalar(
        "SELECT count(*)::bigint FROM erp_invoice
          WHERE tenant_id = $1 AND sales_contract_acceptance_id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(Uuid::parse_str(&accepted.acceptance_id).expect("acceptance uuid"))
    .fetch_one(&pg.super_pool)
    .await
    .expect("count bridged invoices");
    assert_eq!(linked, 1, "the refused duplicate writes no second invoice");

    // A missing acceptance is 404.
    let (status, refused) = call(
        &running,
        "erp.invoice_from_acceptance",
        TOKEN,
        json!({"acceptance_id": Uuid::now_v7().to_string(), "due_at": DUE_AT}),
    )
    .await;
    assert_eq!(status, 404, "missing acceptance: {refused}");
    assert_eq!(output(&refused)["type"], "not_found", "{refused}");

    // Another tenant's acceptance is 404 and writes no row.
    let (status, refused) = call(
        &running,
        "erp.invoice_from_acceptance",
        B_TOKEN,
        json!({"acceptance_id": accepted.acceptance_id, "due_at": DUE_AT}),
    )
    .await;
    assert_eq!(status, 404, "foreign tenant acceptance: {refused}");
    assert_eq!(output(&refused)["type"], "not_found", "{refused}");
}

/// @verify=PRICING.4
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn pricing_4_explicit_erp_contract_must_be_active_and_tenant_scoped() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let _other = support::seed(&pg, "dev-b", "bob", "Bob").await;
    let running = support::Running::start(&pg).await;

    let accepted = accepted_contract(
        &running,
        "Contract — Explicit ERP",
        "# Contract\n\nExplicit ERP contract path.",
        "USD",
        125_000,
    )
    .await;

    let (status, created) = call(
        &running,
        "erp.contract_create",
        TOKEN,
        json!({"title": "ERP explicit contract"}),
    )
    .await;
    assert_eq!(status, 201, "erp.contract_create: {created}");
    let erp_contract_id = text(output(&created), "id");

    // A draft ERP contract is not active: refused 409 and no invoice is written.
    let (status, refused) = call(
        &running,
        "erp.invoice_from_acceptance",
        TOKEN,
        json!({
            "acceptance_id": accepted.acceptance_id,
            "due_at": DUE_AT,
            "erp_contract_id": erp_contract_id,
        }),
    )
    .await;
    assert_eq!(status, 409, "inactive erp contract: {refused}");
    assert_eq!(
        output(&refused)["type"],
        "erp_contract_not_active",
        "{refused}"
    );
    let linked: i64 = sqlx::query_scalar(
        "SELECT count(*)::bigint FROM erp_invoice
          WHERE tenant_id = $1 AND sales_contract_acceptance_id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(Uuid::parse_str(&accepted.acceptance_id).expect("acceptance uuid"))
    .fetch_one(&pg.super_pool)
    .await
    .expect("count invoices for the refused acceptance");
    assert_eq!(linked, 0, "an inactive contract refusal writes no invoice");
    let contracts: i64 =
        sqlx::query_scalar("SELECT count(*)::bigint FROM erp_contract WHERE tenant_id = $1")
            .bind(seeded.tenant_id)
            .fetch_one(&pg.super_pool)
            .await
            .expect("count erp contracts");
    assert_eq!(
        contracts, 1,
        "the explicit path creates no second ERP contract"
    );

    // Another tenant's ERP contract id is 404.
    let (status, created_b) = call(
        &running,
        "erp.contract_create",
        B_TOKEN,
        json!({"title": "Tenant B ERP contract"}),
    )
    .await;
    assert_eq!(status, 201, "tenant B erp.contract_create: {created_b}");
    let foreign_contract_id = text(output(&created_b), "id");
    let (status, refused) = call(
        &running,
        "erp.invoice_from_acceptance",
        TOKEN,
        json!({
            "acceptance_id": accepted.acceptance_id,
            "due_at": DUE_AT,
            "erp_contract_id": foreign_contract_id,
        }),
    )
    .await;
    assert_eq!(status, 404, "foreign erp contract: {refused}");
    assert_eq!(output(&refused)["type"], "not_found", "{refused}");

    // Activate the tenant's own contract and bridge against it.
    let (status, activated) = running
        .invoke(
            "erp.contract_activate",
            TOKEN,
            json!({"id": erp_contract_id}),
            Some("\"1\""),
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "erp.contract_activate: {activated}");
    assert_eq!(output(&activated)["status"], "active", "{activated}");

    let (status, created_invoice) = call(
        &running,
        "erp.invoice_from_acceptance",
        TOKEN,
        json!({
            "acceptance_id": accepted.acceptance_id,
            "due_at": DUE_AT,
            "erp_contract_id": erp_contract_id,
        }),
    )
    .await;
    assert_eq!(status, 201, "explicit bridge: {created_invoice}");
    let out = output(&created_invoice);
    assert_eq!(out["contract_id"], erp_contract_id.as_str(), "{out}");
    assert_eq!(out["erp_contract_id"], erp_contract_id.as_str(), "{out}");
    assert_eq!(out["erp_contract_created"], false, "{out}");
    assert_eq!(out["direction"], "receivable", "{out}");
    assert_eq!(out["amount_minor"], 125_000, "{out}");
    assert_eq!(out["currency"], "USD", "{out}");
}

/// @verify=PRICING.4
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn pricing_4_zero_amount_sales_contract_is_refused() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    let accepted = accepted_contract(
        &running,
        "Contract — Zero",
        "# Contract\n\nNo value stated.",
        "USD",
        0,
    )
    .await;

    let (status, refused) = call(
        &running,
        "erp.invoice_from_acceptance",
        TOKEN,
        json!({"acceptance_id": accepted.acceptance_id, "due_at": DUE_AT}),
    )
    .await;
    assert_eq!(status, 422, "zero-amount contract: {refused}");
    assert_eq!(
        output(&refused)["type"],
        "sales_contract_amount_zero",
        "{refused}"
    );

    let invoices: i64 =
        sqlx::query_scalar("SELECT count(*)::bigint FROM erp_invoice WHERE tenant_id = $1")
            .bind(seeded.tenant_id)
            .fetch_one(&pg.super_pool)
            .await
            .expect("count invoices");
    assert_eq!(invoices, 0, "a zero-amount refusal writes no invoice");
    let contracts: i64 =
        sqlx::query_scalar("SELECT count(*)::bigint FROM erp_contract WHERE tenant_id = $1")
            .bind(seeded.tenant_id)
            .fetch_one(&pg.super_pool)
            .await
            .expect("count erp contracts");
    assert_eq!(
        contracts, 0,
        "a zero-amount refusal creates no ERP contract"
    );
}
