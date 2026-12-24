// @verify=ERPREG.1.1
// @verify=ERPREG.2.1
// @verify=ERPREG.2.2
// @verify=ERPREG.2.3
// @verify=ERPREG.3.1
// @verify=ERPREG.3.2
//! #3355 — the governance ERP register, its state guards, spend gates, audit and internal
//! toolkit exposure (scenarios ERPREG.1.1 – ERPREG.3.2).

use crate::support;

use std::collections::BTreeSet;

use conveyor_actions::registry::registry;
use conveyor_actions::spec::{ActionKind, HandlerRef};
use conveyor_actions::toolkits::manifest::validate;
use conveyor_actions::toolkits::publish::check_contract;
use conveyor_actions::toolkits::{ManifestError, ToolManifest, ToolkitManifest, manifests};
use conveyor_domain::TenantId;
use conveyor_store::{begin_scoped, tool};
use serde_json::{Value, json};
use sqlx::AssertSqlSafe;
use uuid::Uuid;

/// Insert an APPROVED gate for `action` and `target` directly (the gate name and `meta.target`
/// are what `require_approval_tx` compares).
async fn approve(pg: &support::Pg, tenant: TenantId, action: &str, target: &str) -> Uuid {
    let mut tx = begin_scoped(&pg.owner, tenant)
        .await
        .expect("scope the approval insert");
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO approval (tenant_id, gate, kind, status, required_decisions, meta)
         VALUES ($1, $2, 'gate', 'approved', 1, $3) RETURNING id",
    )
    .bind(tenant.as_uuid())
    .bind(action)
    .bind(json!({ "target": target }))
    .fetch_one(&mut *tx)
    .await
    .expect("insert an approved approval");
    tx.commit().await.expect("commit the approval");
    id
}

/// Insert a running run in the tenant with the given `inputs` document.
async fn seed_run(pg: &support::Pg, tenant: TenantId, inputs: Value) -> Uuid {
    let mut tx = begin_scoped(&pg.owner, tenant)
        .await
        .expect("scope the run insert");
    let project_id: Uuid = sqlx::query_scalar(
        "INSERT INTO project (tenant_id, key, name)
         VALUES ($1, $2, 'ERP test project') RETURNING id",
    )
    .bind(tenant.as_uuid())
    .bind(format!("ERP-{}", Uuid::now_v7().simple()))
    .fetch_one(&mut *tx)
    .await
    .expect("insert the project");
    let run_id: Uuid = sqlx::query_scalar(
        "INSERT INTO run (tenant_id, project_id, status, inputs)
         VALUES ($1, $2, 'running', $3) RETURNING id",
    )
    .bind(tenant.as_uuid())
    .bind(project_id)
    .bind(inputs)
    .fetch_one(&mut *tx)
    .await
    .expect("insert the run");
    tx.commit().await.expect("commit the run");
    run_id
}

async fn budget_run(pg: &support::Pg, tenant: TenantId, usd: f64) -> Uuid {
    seed_run(pg, tenant, json!({ "limits": { "cost_budget_usd": usd } })).await
}

async fn count_rows(pg: &support::Pg, table: &str, tenant_id: Uuid) -> i64 {
    assert!(
        matches!(
            table,
            "erp_party"
                | "erp_contract"
                | "erp_commitment"
                | "erp_invoice"
                | "erp_payment"
                | "erp_delivery"
        ),
        "test table name"
    );
    let sql = format!("SELECT count(*) FROM {table} WHERE tenant_id = $1");
    sqlx::query_scalar(AssertSqlSafe(sql))
        .bind(tenant_id)
        .fetch_one(&pg.super_pool)
        .await
        .expect("count rows")
}

async fn create_party(running: &support::Running, name: &str) -> String {
    let (status, body) = running
        .invoke(
            "erp.party_create",
            "dev:alice",
            json!({
                "kind": "supplier",
                "name": name,
                "contact_name": "Pat Contact",
                "contact_email": "secret.contact@erp.invalid",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "create party: {body}");
    body["output"]["id"]
        .as_str()
        .unwrap_or_else(|| panic!("party id: {body}"))
        .to_owned()
}

async fn create_contract(running: &support::Running, title: &str, party_id: &str) -> (String, i64) {
    let (status, body) = running
        .invoke(
            "erp.contract_create",
            "dev:alice",
            json!({ "title": title, "party_id": party_id }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "create contract: {body}");
    (
        body["output"]["id"]
            .as_str()
            .unwrap_or_else(|| panic!("contract id: {body}"))
            .to_owned(),
        body["output"]["version"].as_i64().unwrap_or(1),
    )
}

// ── ERPREG.1.1 ──────────────────────────────────────────────────────────────────────────

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn erp_rows_are_tenant_isolated() {
    let pg = support::Pg::fresh().await;
    let a = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let b = support::seed(&pg, "dev-b", "bob", "Bob").await;
    let running = support::Running::start(&pg).await;
    let run = budget_run(&pg, a.tenant, 1000.0).await;

    // Tenant A: a party, a contract and a payment row.
    let party_id = create_party(&running, "Tenant A Supplier").await;
    let (contract_id, _) = create_contract(&running, "Tenant A Contract", &party_id).await;
    let gate = approve(&pg, a.tenant, "erp.payment_create", "erp_payment").await;
    let (status, payment) = running
        .invoke_approved(
            "erp.payment_create",
            "dev:alice",
            json!({
                "direction": "payable",
                "amount_minor": 500,
                "currency": "EUR",
                "run_id": run,
            }),
            None,
            gate,
        )
        .await;
    assert_eq!(status, 201, "tenant A payment: {payment}");
    let payment_id = payment["output"]["id"]
        .as_str()
        .expect("payment id")
        .to_owned();

    // Tenant B sees nothing in any list, and reads/updates any of A's ids as not_found.
    for action in ["erp.party_list", "erp.contract_list", "erp.payment_list"] {
        let (status, body) = running
            .invoke(action, "dev:bob", json!({}), None, None, None)
            .await;
        assert_eq!(status, 200, "{action}: {body}");
        assert!(
            body["output"]["items"]
                .as_array()
                .expect("items array")
                .is_empty(),
            "{action} leaked tenant A's rows to tenant B: {body}"
        );
    }
    for (action, id) in [
        ("erp.party_get", &party_id),
        ("erp.contract_get", &contract_id),
        ("erp.payment_get", &payment_id),
    ] {
        let (status, body) = running
            .invoke(action, "dev:bob", json!({ "id": id }), None, None, None)
            .await;
        assert_eq!(status, 404, "{action}: {body}");
        assert_eq!(body["type"], "not_found", "{action}: {body}");
    }
    for (action, input) in [
        (
            "erp.party_update",
            json!({"id": party_id.as_str(), "name": "Hijacked"}),
        ),
        (
            "erp.contract_update",
            json!({"id": contract_id.as_str(), "title": "Hijacked"}),
        ),
        (
            "erp.payment_update",
            json!({"id": payment_id.as_str(), "reference": "hijacked"}),
        ),
    ] {
        let (status, body) = running
            .invoke(action, "dev:bob", input, Some("\"1\""), None, None)
            .await;
        assert_eq!(status, 404, "cross-tenant {action}: {body}");
        assert_eq!(body["type"], "not_found", "cross-tenant {action}: {body}");
    }
    // Nothing changed in tenant A.
    let mut tx = begin_scoped(&pg.super_pool, a.tenant)
        .await
        .expect("scope A read");
    let name: String = sqlx::query_scalar("SELECT name FROM erp_party WHERE id = $1")
        .bind(Uuid::parse_str(&party_id).expect("party uuid"))
        .fetch_one(&mut *tx)
        .await
        .expect("tenant A party still readable");
    tx.rollback().await.expect("roll back");
    assert_eq!(name, "Tenant A Supplier");

    // PostgreSQL RLS refuses the cross-tenant row for both the runtime role and the schema
    // owner (the app role): a scoped read of A's rows under B is empty, and a forged insert
    // naming tenant A under B's scope fails the WITH CHECK policy.
    for pool in [&pg.runtime, &pg.owner] {
        let mut tx = begin_scoped(pool, b.tenant).await.expect("scope B");
        for table in ["erp_party", "erp_contract", "erp_payment"] {
            let sql = format!("SELECT count(*) FROM {table}");
            let visible: i64 = sqlx::query_scalar(AssertSqlSafe(sql))
                .fetch_one(&mut *tx)
                .await
                .expect("count visible rows");
            assert_eq!(
                visible, 0,
                "{table}: tenant B must see no rows under RLS (runtime and owner)"
            );
        }
        let forged = sqlx::query(
            "INSERT INTO erp_party (tenant_id, kind, name)
             VALUES ($1, 'supplier', 'forged cross-tenant')",
        )
        .bind(a.tenant_id)
        .execute(&mut *tx)
        .await;
        assert!(
            forged.is_err(),
            "PostgreSQL RLS must refuse a forged cross-tenant insert for the runtime/owner role"
        );
        let _ = tx.rollback().await;
    }
    // FORCE RLS: the schema owner with no tenant scope sees 0 rows.
    let owner_unscoped: i64 = sqlx::query_scalar("SELECT count(*) FROM erp_party")
        .fetch_one(&pg.owner)
        .await
        .expect("owner unscoped count");
    assert_eq!(
        owner_unscoped, 0,
        "FORCE RLS: the owner must see no rows without a tenant scope"
    );
    // The superuser is the positive control: the rows exist.
    assert_eq!(count_rows(&pg, "erp_party", a.tenant_id).await, 1);
    assert_eq!(count_rows(&pg, "erp_contract", a.tenant_id).await, 1);
    assert_eq!(count_rows(&pg, "erp_payment", a.tenant_id).await, 1);
}

// ── ERPREG.2.1 ──────────────────────────────────────────────────────────────────────────

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn terminal_states_and_refund_bound() {
    let pg = support::Pg::fresh().await;
    let a = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;
    let run = budget_run(&pg, a.tenant, 1000.0).await;
    let party_id = create_party(&running, "Refund Supplier").await;
    let (contract_id, _) = create_contract(&running, "Refund Contract", &party_id).await;

    // A cancelled commitment and a paid commitment are terminal.
    let (status, created) = running
        .invoke(
            "erp.commitment_create",
            "dev:alice",
            json!({
                "contract_id": contract_id.as_str(),
                "title": "Cancelled PO",
                "total_amount_minor": 10000,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "create commitment: {created}");
    assert_eq!(created["output"]["status"], "open", "{created}");
    let cancelled_id = created["output"]["id"].as_str().expect("commitment id");
    let (status, cancelled) = running
        .invoke(
            "erp.commitment_cancel",
            "dev:alice",
            json!({ "id": cancelled_id }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "cancel commitment: {cancelled}");
    assert_eq!(cancelled["output"]["status"], "cancelled", "{cancelled}");
    let cancelled_version = cancelled["output"]["version"].as_i64().expect("version");

    let (status, body) = running
        .invoke(
            "erp.commitment_update",
            "dev:alice",
            json!({ "id": cancelled_id, "title": "Modified cancelled PO" }),
            Some(&format!("\"{cancelled_version}\"")),
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "modify a cancelled commitment: {body}");
    assert_eq!(body["type"], "invalid_state", "{body}");

    let (status, created) = running
        .invoke(
            "erp.commitment_create",
            "dev:alice",
            json!({
                "contract_id": contract_id.as_str(),
                "title": "Paid PO",
                "total_amount_minor": 2000,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "create paid commitment: {created}");
    let paid_id = created["output"]["id"]
        .as_str()
        .expect("commitment id")
        .to_owned();
    let (status, paid) = running
        .invoke(
            "erp.commitment_settle",
            "dev:alice",
            json!({ "id": paid_id.as_str() }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "settle commitment: {paid}");
    assert_eq!(paid["output"]["status"], "paid", "{paid}");
    let paid_version = paid["output"]["version"].as_i64().expect("version");
    let (status, body) = running
        .invoke(
            "erp.commitment_update",
            "dev:alice",
            json!({ "id": paid_id.as_str(), "title": "Modified paid PO" }),
            Some(&format!("\"{paid_version}\"")),
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "modify a paid commitment: {body}");
    assert_eq!(body["type"], "invalid_state", "{body}");
    let (status, body) = running
        .invoke(
            "erp.commitment_cancel",
            "dev:alice",
            json!({ "id": paid_id.as_str() }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "cancel a paid commitment: {body}");
    assert_eq!(body["type"], "invalid_state", "{body}");

    // A captured payment of 100 EUR.
    let create_gate = approve(&pg, a.tenant, "erp.payment_create", "erp_payment").await;
    let (status, payment) = running
        .invoke_approved(
            "erp.payment_create",
            "dev:alice",
            json!({
                "direction": "payable",
                "amount_minor": 100,
                "currency": "EUR",
                "run_id": run,
            }),
            None,
            create_gate,
        )
        .await;
    assert_eq!(status, 201, "create payment: {payment}");
    let payment_id = payment["output"]["id"]
        .as_str()
        .expect("payment id")
        .to_owned();
    let capture_gate = approve(
        &pg,
        a.tenant,
        "erp.payment_capture",
        &format!("erp_payment/{payment_id}"),
    )
    .await;
    let (status, captured) = running
        .invoke_approved(
            "erp.payment_capture",
            "dev:alice",
            json!({ "id": payment_id.as_str(), "run_id": run }),
            None,
            capture_gate,
        )
        .await;
    assert_eq!(status, 200, "capture payment: {captured}");
    assert_eq!(captured["output"]["status"], "captured", "{captured}");

    // A refund is bounded by the captured amount: 150 > 100 is 422 invalid_input.
    let refund_gate = approve(
        &pg,
        a.tenant,
        "erp.payment_refund",
        &format!("erp_payment/{payment_id}"),
    )
    .await;
    let (status, body) = running
        .invoke_approved(
            "erp.payment_refund",
            "dev:alice",
            json!({
                "payment_id": payment_id.as_str(),
                "amount_minor": 150,
                "currency": "EUR",
                "run_id": run,
            }),
            None,
            refund_gate,
        )
        .await;
    assert_eq!(status, 422, "oversized refund: {body}");
    assert_eq!(body["type"], "invalid_input", "{body}");
    assert_eq!(
        count_rows(&pg, "erp_payment", a.tenant_id).await,
        1,
        "the refused refund wrote no row"
    );

    // A refund of 40 EUR creates a pending refund row whose refund_of is the original payment.
    let (status, refund) = running
        .invoke_approved(
            "erp.payment_refund",
            "dev:alice",
            json!({
                "payment_id": payment_id.as_str(),
                "amount_minor": 40,
                "currency": "EUR",
                "run_id": run,
            }),
            None,
            refund_gate,
        )
        .await;
    assert_eq!(status, 201, "refund 40 EUR: {refund}");
    assert_eq!(refund["output"]["status"], "pending", "{refund}");
    assert_eq!(
        refund["output"]["refund_of"],
        payment_id.as_str(),
        "{refund}"
    );
    assert_eq!(refund["output"]["amount_minor"], 40, "{refund}");
    assert_eq!(refund["output"]["currency"], "EUR", "{refund}");
    assert_eq!(refund["output"]["direction"], "payable", "{refund}");
    assert_eq!(count_rows(&pg, "erp_payment", a.tenant_id).await, 2);

    // A refund against a payment that is not captured is 409 invalid_state.
    let (status, pending) = running
        .invoke_approved(
            "erp.payment_create",
            "dev:alice",
            json!({
                "direction": "payable",
                "amount_minor": 60,
                "currency": "EUR",
                "run_id": run,
            }),
            None,
            create_gate,
        )
        .await;
    assert_eq!(status, 201, "create pending payment: {pending}");
    let pending_id = pending["output"]["id"]
        .as_str()
        .expect("pending payment id")
        .to_owned();
    let pending_gate = approve(
        &pg,
        a.tenant,
        "erp.payment_refund",
        &format!("erp_payment/{pending_id}"),
    )
    .await;
    let (status, body) = running
        .invoke_approved(
            "erp.payment_refund",
            "dev:alice",
            json!({
                "payment_id": pending_id.as_str(),
                "amount_minor": 10,
                "currency": "EUR",
                "run_id": run,
            }),
            None,
            pending_gate,
        )
        .await;
    assert_eq!(status, 409, "refund a pending payment: {body}");
    assert_eq!(body["type"], "invalid_state", "{body}");
}

// ── ERPREG.2.2 ──────────────────────────────────────────────────────────────────────────

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn payment_requires_spend_budget_and_approval_audit_no_values() {
    let pg = support::Pg::fresh().await;
    let a = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;
    let run = budget_run(&pg, a.tenant, 1000.0).await;
    let unbudgeted = seed_run(&pg, a.tenant, json!({})).await;

    // A party with a distinctive name and contact, to prove the audit rows never carry them.
    let party_id = create_party(&running, "AcmeSecretName").await;
    assert!(!party_id.is_empty());

    // 1. Without an approved approval: refused 403 approval_required before any row is written.
    let (status, body) = running
        .invoke(
            "erp.payment_create",
            "dev:alice",
            json!({
                "direction": "payable",
                "amount_minor": 250,
                "currency": "EUR",
                "run_id": run,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 403, "payment without approval: {body}");
    assert_eq!(body["type"], "approval_required", "{body}");
    assert_eq!(
        count_rows(&pg, "erp_payment", a.tenant_id).await,
        0,
        "the refused payment wrote no row"
    );

    // 2. With an approved approval but a run carrying no declared spend budget: refused 422
    // budget_missing (D45), still before any row is written.
    let gate = approve(&pg, a.tenant, "erp.payment_create", "erp_payment").await;
    let (status, body) = running
        .invoke_approved(
            "erp.payment_create",
            "dev:alice",
            json!({
                "direction": "payable",
                "amount_minor": 250,
                "currency": "EUR",
                "run_id": unbudgeted,
            }),
            None,
            gate,
        )
        .await;
    assert_eq!(status, 422, "payment without a declared budget: {body}");
    assert_eq!(body["type"], "budget_missing", "{body}");
    let (status, body) = running
        .invoke_approved(
            "erp.payment_create",
            "dev:alice",
            json!({
                "direction": "payable",
                "amount_minor": 250,
                "currency": "EUR",
            }),
            None,
            gate,
        )
        .await;
    assert_eq!(status, 422, "payment without run_id: {body}");
    assert_eq!(body["type"], "budget_missing", "{body}");
    assert_eq!(
        count_rows(&pg, "erp_payment", a.tenant_id).await,
        0,
        "no row is written before the budget gate passes"
    );

    // 3. With the approved approval and a run declaring a spend budget: one payment row.
    let (status, body) = running
        .invoke_approved(
            "erp.payment_create",
            "dev:alice",
            json!({
                "direction": "payable",
                "amount_minor": 250,
                "currency": "EUR",
                "run_id": run,
            }),
            None,
            gate,
        )
        .await;
    assert_eq!(status, 201, "approved and budgeted payment: {body}");
    let payment_id = body["output"]["id"]
        .as_str()
        .expect("payment id")
        .to_owned();
    assert_eq!(count_rows(&pg, "erp_payment", a.tenant_id).await, 1);

    // The audit rows carry only ids, collection and action — never amount, name or contact.
    let audit_rows: Vec<(String, Option<String>, Option<Uuid>, Value)> = sqlx::query_as(
        "SELECT action, resource_type, resource_id, details FROM audit_event
          WHERE tenant_id = $1 ORDER BY created_at, id",
    )
    .bind(a.tenant_id)
    .fetch_all(&pg.super_pool)
    .await
    .expect("read the audit rows");
    assert!(!audit_rows.is_empty(), "the invocation wrote audit rows");
    let mut saw_erp_payment = false;
    let forbidden = [
        "amount",
        "amount_minor",
        "name",
        "contact",
        "contact_name",
        "contact_email",
        "email",
        "currency",
        "method",
        "reference",
    ];
    for (action, resource_type, resource_id, details) in &audit_rows {
        assert_forbidden_keys_absent(details, &forbidden, action);
        let text = details.to_string();
        assert!(
            !text.contains("AcmeSecretName"),
            "audit row {action} leaked the party name: {details}"
        );
        assert!(
            !text.contains("secret.contact@erp.invalid"),
            "audit row {action} leaked contact data: {details}"
        );
        if action == "erp.payment_create" && resource_type.as_deref() == Some("erp_payment") {
            saw_erp_payment = true;
            assert_eq!(
                *resource_id,
                Uuid::parse_str(&payment_id).ok(),
                "the ERP audit row names the payment id"
            );
            assert_eq!(
                details,
                &json!({ "collection": "erp_payment" }),
                "the ERP audit row carries only the collection"
            );
        }
    }
    assert!(
        saw_erp_payment,
        "the ERP payment audit row is absent: {audit_rows:?}"
    );
}

fn assert_forbidden_keys_absent(value: &Value, forbidden: &[&str], action: &str) {
    match value {
        Value::Object(object) => {
            for (key, member) in object {
                assert!(
                    !forbidden.contains(&key.as_str()),
                    "audit row {action} details carry forbidden key {key:?}: {value}"
                );
                assert_forbidden_keys_absent(member, forbidden, action);
            }
        }
        Value::Array(items) => {
            for item in items {
                assert_forbidden_keys_absent(item, forbidden, action);
            }
        }
        _ => {}
    }
}

// ── ERPREG.2.3 ──────────────────────────────────────────────────────────────────────────

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn scope_split_reads_allowed_writes_refused() {
    let pg = support::Pg::fresh().await;
    let a = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;
    let party_id = create_party(&running, "Scope Split Supplier").await;

    // The caller now holds only the viewer role: `portfolio:read` is granted, `erp:write` is not.
    sqlx::query("UPDATE membership SET role = 'viewer' WHERE tenant_id = $1 AND user_id = $2")
        .bind(a.tenant_id)
        .bind(a.user_id)
        .execute(&pg.super_pool)
        .await
        .expect("demote alice to viewer");

    let (status, listed) = running
        .invoke("erp.party_list", "dev:alice", json!({}), None, None, None)
        .await;
    assert_eq!(status, 200, "viewer lists parties: {listed}");
    assert_eq!(
        listed["output"]["items"].as_array().expect("items").len(),
        1,
        "{listed}"
    );

    let (status, refused) = running
        .invoke(
            "erp.contract_create",
            "dev:alice",
            json!({ "title": "Viewer contract", "party_id": party_id.as_str() }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 403, "viewer creates a contract: {refused}");
    assert_eq!(refused["type"], "action-forbidden", "{refused}");
    assert_eq!(
        count_rows(&pg, "erp_contract", a.tenant_id).await,
        0,
        "no contract row is written by the refused create"
    );
}

// ── ERPREG.3.1 ──────────────────────────────────────────────────────────────────────────

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn erp_tool_dispatches_in_process_under_broker_checks() {
    let pg = support::Pg::fresh().await;
    let a = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;
    let run_id = seed_run(&pg, a.tenant, json!({})).await;

    // Publish the embedded manifests (the `erp` manifest is published by #3461 with its dated
    // T14 serve-route receipt); promote the row as a no-op guard for older fixtures.
    let (status, published) = running
        .invoke("toolkits.publish", "dev:alice", json!({}), None, None, None)
        .await;
    assert_eq!(status, 200, "publish toolkits: {published}");
    let mut tx = begin_scoped(&pg.owner, a.tenant)
        .await
        .expect("scope the toolkit promotion");
    let toolkit_id: Uuid =
        sqlx::query_scalar("SELECT id FROM toolkit WHERE tenant_id = $1 AND key = 'erp'")
            .bind(a.tenant_id)
            .fetch_one(&mut *tx)
            .await
            .expect("the published erp toolkit row");
    tool::set_toolkit_status(&mut tx, a.tenant, toolkit_id, "published")
        .await
        .expect("promote the erp toolkit");
    tx.commit().await.expect("commit the promotion");

    // Bind the run to the erp toolkit with a read ceiling.
    let (status, binding) = running
        .invoke(
            "tool_bindings.create",
            "dev:alice",
            json!({
                "run_id": run_id,
                "toolkit_key": "erp",
                "effect_ceiling": "read",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "bind the erp toolkit: {binding}");

    // Within the grant: tools.call reaches the compiled erp action in-process.
    let (code, body) = running
        .invoke(
            "tools.call",
            "dev:alice",
            json!({
                "run_id": run_id,
                "tool": "erp.party_list",
                "input": {},
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(code, 200, "in-process erp tool call: {body}");
    assert!(
        body["output"]["items"].is_array(),
        "the compiled erp.party_list action answered: {body}"
    );

    // One tool_call ledger row and one tool.called event.
    let mut tx = begin_scoped(&pg.owner, a.tenant)
        .await
        .expect("scope the ledger read");
    let rows = tool::calls_for_run(&mut tx, a.tenant, run_id)
        .await
        .expect("read the ledger");
    tx.commit().await.expect("commit the ledger read");
    assert_eq!(rows.len(), 1, "one ledger row for the call: {rows:?}");
    assert_eq!(rows[0].toolkit_key, "erp");
    assert_eq!(rows[0].tool_key, "erp.party_list");
    assert_eq!(rows[0].status, "ok");
    let events: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM event WHERE tenant_id = $1 AND type = 'tool.called'",
    )
    .bind(a.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("count tool.called events");
    assert_eq!(events, 1, "one tool.called event");

    // Above the ceiling: a write tool under the read ceiling is refused 403 before dispatch.
    let (code, body) = running
        .invoke(
            "tools.call",
            "dev:alice",
            json!({
                "run_id": run_id,
                "tool": "erp.party_create",
                "input": {"kind": "supplier", "name": "Above ceiling"},
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(code, 403, "above-ceiling erp call: {body}");
    assert_eq!(body["type"], "tool_effect_forbidden", "{body}");
    let mut tx = begin_scoped(&pg.owner, a.tenant)
        .await
        .expect("scope the ledger read");
    let rows = tool::calls_for_run(&mut tx, a.tenant, run_id)
        .await
        .expect("read the ledger");
    tx.commit().await.expect("commit the ledger read");
    assert_eq!(
        rows.len(),
        1,
        "the refused call wrote no ledger row: {rows:?}"
    );
    assert_eq!(
        count_rows(&pg, "erp_party", a.tenant_id).await,
        0,
        "the refused call never reached the erp.party_create handler"
    );
}

// ── ERPREG.3.2 ──────────────────────────────────────────────────────────────────────────

#[test]
fn only_declared_internal_toolkits_may_declare_internal() {
    let manifests = manifests().expect("the embedded toolkit manifests validate");
    let erp = manifests
        .iter()
        .find(|manifest| manifest.key == "erp")
        .expect("the erp toolkit is embedded");
    assert_eq!(erp.destination.as_deref(), Some("internal"));
    // #3461 publishes the erp toolkit once its dated T14 serve-route receipt exists.
    assert_eq!(erp.status, "published");
    validate(erp).expect("the erp manifest validates against the registry");
    check_contract(erp)
        .expect("every erp write tool declares idempotency required and a read-back sibling");

    let actions = registry();
    let mut covered: BTreeSet<String> = BTreeSet::new();
    for tool in &erp.tools {
        assert!(
            tool.action.starts_with("erp."),
            "{} is not an erp.* action",
            tool.action
        );
        let spec = actions
            .get(tool.action.as_str())
            .unwrap_or_else(|| panic!("{} is not a registered action", tool.action));
        assert!(
            matches!(spec.kind, ActionKind::Internal),
            "{} is not an internal action",
            tool.action
        );
        assert!(
            matches!(
                spec.handler,
                HandlerRef::Internal(_) | HandlerRef::Detached(_)
            ),
            "{} is not an in-process handler",
            tool.action
        );
        covered.insert(tool.action.clone());
    }
    let registered: BTreeSet<String> = actions
        .iter()
        .filter(|spec| spec.name.as_ref().starts_with("erp."))
        .map(|spec| spec.name.to_string())
        .collect();
    assert!(!registered.is_empty(), "no erp.* action is registered");
    assert_eq!(
        covered, registered,
        "the erp manifest must expose every registered erp.* action"
    );

    // A toolkit not declared in INTERNAL_TOOLKITS cannot declare destination internal.
    let bad = ToolkitManifest {
        key: "not_internal".to_owned(),
        service: "erp".to_owned(),
        destination: Some("internal".to_owned()),
        title: "Undeclared internal".to_owned(),
        owner: "test".to_owned(),
        auth_adapter: "none".to_owned(),
        licence_app: None,
        status: "published".to_owned(),
        health_path: "/health".to_owned(),
        tools: vec![ToolManifest {
            key: "party_list".to_owned(),
            action: "erp.party_list".to_owned(),
            idempotency: None,
            redact: Vec::new(),
            verification: None,
            verify: None,
            timeout_class: None,
            scope_echo: None,
        }],
    };
    assert_eq!(
        validate(&bad),
        Err(ManifestError::InternalToolkit {
            key: "not_internal".to_owned(),
        })
    );
}
