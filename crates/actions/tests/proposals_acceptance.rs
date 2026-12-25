//! WP-PRICE — deterministic pricing quote snapshots, versioned proposal/contract document
//! templates and non-e-signature acceptance events (local build-out).
//!
//! @verify=PRICING.2 deterministic pricing math (integer minor units + basis points, half-up
//!                 rounding, no float) computes explicit subtotal/discount/tax/total for a
//!                 quote from lines + an approved pricing basis and refuses negative/zero and
//!                 overflow; proposal/contract acceptance pins the current subject version
//!                 (superseded versions refused), requires a person actor with tenant
//!                 membership (machine principals refused), requires an approved distinct-human
//!                 gate, records the terms snapshot + content hash + approval/decision reference
//!                 and pins `e_signature_claimed` false; template versions append immutably
//!                 with version-conflict refusal; all records are tenant-scoped and append-only.
//!
//! Runtime pending preflight; this file is source-complete and is not claimed compiled.

use crate::support;

use conveyor_actions::{ActionError, Authority, InvokeRequest, invoke, registry};
use conveyor_auth::Role;
use serde_json::{Value, json};
use uuid::Uuid;

const TOKEN: &str = "dev:alice";
const B_TOKEN: &str = "dev:bob";

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

fn text(value: &Value, field: &str) -> String {
    value[field]
        .as_str()
        .unwrap_or_else(|| panic!("{field} is not a string in {value}"))
        .to_owned()
}

fn sqlstate(error: &sqlx::Error) -> Option<String> {
    error
        .as_database_error()
        .and_then(|database| database.code())
        .map(|code| code.into_owned())
}

async fn call(running: &support::Running, action: &str, token: &str, input: Value) -> (u16, Value) {
    running.invoke(action, token, input, None, None, None).await
}

async fn invoke_as_agent(
    pg: &support::Pg,
    tenant: conveyor_domain::TenantId,
    actor_id: Uuid,
    action: &str,
    input: Value,
) -> ActionError {
    invoke(
        &pg.runtime,
        registry(),
        tenant,
        InvokeRequest {
            credential_alias: None,
            action: action.to_owned(),
            input,
            precondition: None,
            idempotency_key: None,
            approval_id: None,
            actor_id,
            actor_kind: "agent".to_owned(),
            role: Role::Admin,
            policy: Default::default(),
            authority: Authority::Internal,
            request_id: Some(format!("rid-pricing-agent-{action}")),
            trace_id: Some(format!("trace-pricing-agent-{action}")),
            depth: 0,
            app_key: "conveyor-test".to_owned(),
            usage: None::<conveyor_actions::UsageContext>,
        },
    )
    .await
    .expect_err("a machine principal cannot record an acceptance")
}

async fn publish_governed_document(running: &support::Running, title: &str) -> String {
    let (status, body) = call(
        running,
        "documents.compose",
        TOKEN,
        json!({"title": title, "body": format!("# {title}\n\nGoverned pricing evidence.\n")}),
    )
    .await;
    assert_eq!(status, 201, "documents.compose: {body}");
    let out = output(&body);
    let id = text(out, "id");
    let version = out["version"].as_i64().expect("composed document version");
    support::approve_publish(running, TOKEN, &id).await;
    let (status, published) = running
        .invoke(
            "documents.publish",
            TOKEN,
            json!({"id": id, "publish": true}),
            Some(&format!("\"{version}\"")),
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "documents.publish: {published}");
    id
}

async fn approved_basis(running: &support::Running) -> (String, String, i64) {
    let document_id = publish_governed_document(running, "Approved pricing basis").await;
    let (status, basis) = call(
        running,
        "pricing.basis_create",
        TOKEN,
        json!({"document_id": document_id, "currency": "USD"}),
    )
    .await;
    assert_eq!(status, 201, "pricing.basis_create: {basis}");
    let out = output(&basis);
    (
        text(out, "id"),
        document_id,
        out["document_version"]
            .as_i64()
            .expect("basis document version"),
    )
}

/// @verify=PRICING.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn pricing_2_quote_compute_is_deterministic_and_requires_approved_basis() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    // Pure math: deterministic integer minor units + basis points, half-up rounding.
    let pure_lines = [
        conveyor_store::pricing::QuoteLineAmount {
            quantity: 2,
            unit_amount_cents: 50_000,
        },
        conveyor_store::pricing::QuoteLineAmount {
            quantity: 3,
            unit_amount_cents: 12_345,
        },
    ];
    let pure = conveyor_store::pricing::compute_quote_totals(&pure_lines, 1_250, 825)
        .expect("pure quote totals");
    assert_eq!(pure.subtotal_cents, 137_035);
    assert_eq!(pure.discount_bps, 1_250);
    assert_eq!(pure.discount_cents, 17_129);
    assert_eq!(pure.tax_bps, 825);
    assert_eq!(pure.tax_cents, 9_892);
    assert_eq!(pure.total_cents, 129_798);
    assert_eq!(
        conveyor_store::pricing::sum_line_totals_cents(&pure_lines).expect("sum"),
        137_035
    );
    assert!(conveyor_store::pricing::line_total_cents(0, 100).is_err());
    assert!(conveyor_store::pricing::line_total_cents(1, 0).is_err());
    assert!(conveyor_store::pricing::line_total_cents(1, -5).is_err());
    assert!(conveyor_store::pricing::compute_quote_totals(&[], 0, 0).is_err());
    assert!(
        conveyor_store::pricing::compute_quote_totals(
            &[conveyor_store::pricing::QuoteLineAmount {
                quantity: 1,
                unit_amount_cents: 100,
            }],
            10_001,
            0,
        )
        .is_err()
    );
    assert!(
        conveyor_store::pricing::compute_quote_totals(
            &[conveyor_store::pricing::QuoteLineAmount {
                quantity: 1,
                unit_amount_cents: 100,
            }],
            0,
            -1,
        )
        .is_err()
    );

    // A draft pricing basis cannot price a quote.
    let (status, draft_doc) = call(
        &running,
        "documents.compose",
        TOKEN,
        json!({"title": "Draft pricing basis", "body": "# Draft pricing\n\nNot approved."}),
    )
    .await;
    assert_eq!(status, 201, "{draft_doc}");
    let draft_doc_id = Uuid::parse_str(&text(output(&draft_doc), "id")).expect("draft doc uuid");
    let draft_basis_id: Uuid = sqlx::query_scalar(
        "INSERT INTO pricing_basis
             (tenant_id, title, document_id, document_version, currency, status)
         VALUES ($1, 'Draft basis', $2, 1, 'USD', 'draft')
         RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(draft_doc_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert draft pricing basis");
    let (status, refused) = call(
        &running,
        "pricing.quote_compute",
        TOKEN,
        json!({
            "pricing_basis_id": draft_basis_id,
            "lines": [{
                "description": "Licence",
                "quantity": 1,
                "unit_amount_cents": 100
            }]
        }),
    )
    .await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(
        output(&refused)["type"],
        "pricing_basis_unapproved",
        "{refused}"
    );
    let quotes: i64 = sqlx::query_scalar("SELECT count(*)::bigint FROM sales_quote")
        .fetch_one(&pg.super_pool)
        .await
        .expect("count quotes");
    assert_eq!(quotes, 0, "a refused basis writes no quote row");

    let (basis_id, basis_doc_id, basis_version) = approved_basis(&running).await;
    let line_input = json!([
        {"description": "Platform licence", "quantity": 2, "unit_amount_cents": 50000},
        {"description": "Onboarding", "quantity": 3, "unit_amount_cents": 12345}
    ]);
    let (status, computed) = call(
        &running,
        "pricing.quote_compute",
        TOKEN,
        json!({
            "pricing_basis_id": basis_id,
            "basis_version": basis_version,
            "title": "Quote — Acme",
            "discount_bps": 1250,
            "tax_bps": 825,
            "lines": line_input
        }),
    )
    .await;
    assert_eq!(status, 201, "{computed}");
    let quote = output(&computed);
    assert_eq!(quote["title"], "Quote — Acme", "{quote}");
    assert_eq!(quote["pricing_basis_id"], basis_id.as_str(), "{quote}");
    assert_eq!(quote["basis_document_id"], basis_doc_id.as_str(), "{quote}");
    assert_eq!(quote["basis_document_version"], basis_version, "{quote}");
    assert_eq!(quote["currency"], "USD", "{quote}");
    assert_eq!(quote["discount_bps"], 1250, "{quote}");
    assert_eq!(quote["tax_bps"], 825, "{quote}");
    assert_eq!(quote["subtotal_cents"], 137_035, "{quote}");
    assert_eq!(quote["discount_cents"], 17_129, "{quote}");
    assert_eq!(quote["tax_cents"], 9_892, "{quote}");
    assert_eq!(quote["total_cents"], 129_798, "{quote}");
    assert_eq!(quote["line_count"], 2, "{quote}");
    assert_eq!(quote["lines"].as_array().map(Vec::len), Some(2), "{quote}");
    assert_eq!(quote["lines"][0]["line_total_cents"], 100_000, "{quote}");
    assert_eq!(quote["lines"][1]["line_total_cents"], 37_035, "{quote}");
    let content_hash = quote["content_hash"].as_str().expect("quote content hash");
    assert_eq!(content_hash.len(), 64, "{quote}");
    assert!(
        content_hash
            .bytes()
            .all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f')),
        "{quote}"
    );
    let quote_id = text(quote, "id");

    let (status, fetched) = call(
        &running,
        "pricing.quote_get",
        TOKEN,
        json!({"quote_id": quote_id}),
    )
    .await;
    assert_eq!(status, 200, "{fetched}");
    assert_eq!(output(&fetched)["total_cents"], 129_798, "{fetched}");
    assert_eq!(
        output(&fetched)["lines"].as_array().map(Vec::len),
        Some(2),
        "{fetched}"
    );
    let (status, listed) = call(&running, "pricing.quote_list", TOKEN, json!({})).await;
    assert_eq!(status, 200, "{listed}");
    assert_eq!(
        output(&listed)["items"].as_array().map(Vec::len),
        Some(1),
        "{listed}"
    );

    // Negative/zero lines, empty lines and out-of-range rates are refused 422.
    for bad in [
        json!({"pricing_basis_id": basis_id, "lines": []}),
        json!({"pricing_basis_id": basis_id, "lines": [
            {"description": "Zero qty", "quantity": 0, "unit_amount_cents": 100}
        ]}),
        json!({"pricing_basis_id": basis_id, "lines": [
            {"description": "Zero unit", "quantity": 1, "unit_amount_cents": 0}
        ]}),
        json!({"pricing_basis_id": basis_id, "lines": [
            {"description": "Negative unit", "quantity": 1, "unit_amount_cents": -1}
        ]}),
        json!({"pricing_basis_id": basis_id, "discount_bps": 10001, "lines": [
            {"description": "Licence", "quantity": 1, "unit_amount_cents": 100}
        ]}),
        json!({"pricing_basis_id": basis_id, "tax_bps": -1, "lines": [
            {"description": "Licence", "quantity": 1, "unit_amount_cents": 100}
        ]}),
    ] {
        let (status, refused) = call(&running, "pricing.quote_compute", TOKEN, bad).await;
        assert_eq!(status, 422, "{refused}");
        assert_eq!(
            output(&refused)["type"],
            "action-invalid-input",
            "{refused}"
        );
    }
    let (status, refused) = call(
        &running,
        "pricing.quote_compute",
        TOKEN,
        json!({
            "pricing_basis_id": basis_id,
            "basis_version": basis_version + 100,
            "lines": [{"description": "Licence", "quantity": 1, "unit_amount_cents": 100}]
        }),
    )
    .await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(
        output(&refused)["type"],
        "pricing_basis_version_mismatch",
        "{refused}"
    );
}

/// @verify=PRICING.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn pricing_2_proposal_acceptance_pins_version_and_person() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;
    let reviewer = support::reviewer_id(&pg).await;

    let body = "# Proposal\n\nTerms of the proposal for acceptance.";
    let (status, created) = call(
        &running,
        "proposal.create",
        TOKEN,
        json!({"title": "Proposal — Acceptance", "body": body}),
    )
    .await;
    assert_eq!(status, 201, "{created}");
    let created_out = output(&created);
    let proposal_id = text(created_out, "id");
    let document_id = text(created_out, "document_id");
    let initial_version = created_out["version"].as_i64().expect("proposal version");

    // No approval gate yet: acceptance is refused.
    let (status, refused) = call(
        &running,
        "proposal.accept",
        TOKEN,
        json!({"proposal_id": proposal_id, "expected_version": initial_version}),
    )
    .await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(
        output(&refused)["type"],
        "proposal_not_approved",
        "{refused}"
    );

    let (status, submitted) = call(
        &running,
        "proposal.submit",
        TOKEN,
        json!({"proposal_id": proposal_id}),
    )
    .await;
    assert_eq!(status, 201, "{submitted}");
    let approval_id = text(output(&submitted), "approval_id");
    let current_version = initial_version + 1;

    // A superseded version is refused; an unapproved gate is refused.
    let (status, refused) = call(
        &running,
        "proposal.accept",
        TOKEN,
        json!({"proposal_id": proposal_id, "expected_version": initial_version}),
    )
    .await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(
        output(&refused)["type"],
        "proposal_version_superseded",
        "{refused}"
    );
    let (status, refused) = call(
        &running,
        "proposal.accept",
        TOKEN,
        json!({"proposal_id": proposal_id, "expected_version": current_version}),
    )
    .await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(
        output(&refused)["type"],
        "proposal_not_approved",
        "{refused}"
    );

    // Requester self-approval is refused; a distinct human reviewer approves.
    let (status, refused) = call(
        &running,
        "approvals.decide",
        TOKEN,
        json!({"approval_id": approval_id, "decision": "approve"}),
    )
    .await;
    assert_eq!(status, 409, "{refused}");
    let (status, approved) = call(
        &running,
        "approvals.decide",
        support::REVIEWER,
        json!({"approval_id": approval_id, "decision": "approve", "note": "approved"}),
    )
    .await;
    assert_eq!(status, 200, "{approved}");

    // A machine principal cannot record an acceptance (no agent self-claim).
    let agent_refusal = invoke_as_agent(
        &pg,
        seeded.tenant,
        reviewer,
        "proposal.accept",
        json!({"proposal_id": proposal_id, "expected_version": current_version}),
    )
    .await;
    assert_eq!(agent_refusal.status, 403, "{agent_refusal:?}");
    assert_eq!(
        agent_refusal.code, "acceptance_requires_person",
        "{agent_refusal:?}"
    );
    let refunds: i64 = sqlx::query_scalar(
        "SELECT count(*)::bigint FROM sales_proposal_acceptance
          WHERE tenant_id = $1 AND proposal_id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(Uuid::parse_str(&proposal_id).expect("proposal uuid"))
    .fetch_one(&pg.super_pool)
    .await
    .expect("count proposal acceptances");
    assert_eq!(refunds, 0, "a refused machine claim writes no acceptance");

    // A person who is an active tenant member records the non-e-signature acceptance.
    let (status, accepted) = call(
        &running,
        "proposal.accept",
        TOKEN,
        json!({
            "proposal_id": proposal_id,
            "expected_version": current_version,
            "note": "customer accepted"
        }),
    )
    .await;
    assert_eq!(status, 201, "{accepted}");
    let accepted_out = output(&accepted);
    let alice_id = seeded.user_id.to_string();
    assert_eq!(accepted_out["subject_kind"], "proposal", "{accepted_out}");
    assert_eq!(
        accepted_out["subject_id"],
        proposal_id.as_str(),
        "{accepted_out}"
    );
    assert_eq!(
        accepted_out["subject_version"], current_version,
        "{accepted_out}"
    );
    assert_eq!(
        accepted_out["document_id"],
        document_id.as_str(),
        "{accepted_out}"
    );
    assert_eq!(
        accepted_out["approval_id"],
        approval_id.as_str(),
        "{accepted_out}"
    );
    assert!(!accepted_out["decision_id"].is_null(), "{accepted_out}");
    assert_eq!(
        accepted_out["accepted_by"],
        alice_id.as_str(),
        "{accepted_out}"
    );
    assert_eq!(accepted_out["accepted_by_kind"], "human", "{accepted_out}");
    assert_eq!(accepted_out["accepted_by_role"], "admin", "{accepted_out}");
    assert_eq!(accepted_out["note"], "customer accepted", "{accepted_out}");
    assert_eq!(accepted_out["e_signature_claimed"], false, "{accepted_out}");
    assert_eq!(accepted_out["terms_snapshot"], body, "{accepted_out}");
    let content_hash = accepted_out["content_hash"]
        .as_str()
        .expect("acceptance content hash");
    assert_eq!(content_hash.len(), 64, "{accepted_out}");
    assert!(
        content_hash
            .bytes()
            .all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f')),
        "{accepted_out}"
    );
    let acceptance_id = text(accepted_out, "id");

    let decision_uuid = Uuid::parse_str(accepted_out["decision_id"].as_str().expect("decision id"))
        .expect("decision uuid");
    let decision: (String, String, Uuid) = sqlx::query_as(
        "SELECT decision, decided_by_kind, approver_id
           FROM approval_decision WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(decision_uuid)
    .fetch_one(&pg.super_pool)
    .await
    .expect("decision row");
    assert_eq!(decision.0, "approve");
    assert_eq!(decision.1, "human");
    assert_eq!(decision.2, reviewer);

    // The database pins the non-e-signature event.
    let row: (bool, String, String, i64) = sqlx::query_as(
        "SELECT e_signature_claimed, accepted_by_kind, accepted_by_role, proposal_version
           FROM sales_proposal_acceptance WHERE tenant_id = $1 AND proposal_id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(Uuid::parse_str(&proposal_id).expect("proposal uuid"))
    .fetch_one(&pg.super_pool)
    .await
    .expect("acceptance row");
    assert!(!row.0, "e_signature_claimed is pinned false");
    assert_eq!(row.1, "human");
    assert_eq!(row.2, "admin");
    assert_eq!(row.3, current_version);

    // A second acceptance of the same proposal is refused.
    let (status, refused) = call(
        &running,
        "proposal.accept",
        TOKEN,
        json!({"proposal_id": proposal_id, "expected_version": current_version}),
    )
    .await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(
        output(&refused)["type"],
        "proposal_already_accepted",
        "{refused}"
    );

    // Read back by proposal and by acceptance id, and list.
    let (status, fetched) = call(
        &running,
        "proposal.acceptance_get",
        TOKEN,
        json!({"proposal_id": proposal_id}),
    )
    .await;
    assert_eq!(status, 200, "{fetched}");
    assert_eq!(output(&fetched)["id"], acceptance_id.as_str(), "{fetched}");
    assert_eq!(output(&fetched)["e_signature_claimed"], false, "{fetched}");
    let (status, by_id) = call(
        &running,
        "proposal.acceptance_get",
        TOKEN,
        json!({"acceptance_id": acceptance_id}),
    )
    .await;
    assert_eq!(status, 200, "{by_id}");
    let (status, invalid_get) = call(&running, "proposal.acceptance_get", TOKEN, json!({})).await;
    assert_eq!(status, 422, "{invalid_get}");
    let (status, listed) = call(
        &running,
        "proposal.acceptance_list",
        TOKEN,
        json!({"proposal_id": proposal_id}),
    )
    .await;
    assert_eq!(status, 200, "{listed}");
    assert_eq!(
        output(&listed)["items"].as_array().map(Vec::len),
        Some(1),
        "{listed}"
    );

    // The acceptance event is append-only: update/delete are refused by the trigger.
    let update_error = sqlx::query(
        "UPDATE sales_proposal_acceptance SET note = 'tampered'
          WHERE tenant_id = $1 AND proposal_id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(Uuid::parse_str(&proposal_id).expect("proposal uuid"))
    .execute(&pg.super_pool)
    .await
    .expect_err("append-only update is refused");
    assert_eq!(sqlstate(&update_error).as_deref(), Some("23514"));
    let delete_error = sqlx::query(
        "DELETE FROM sales_proposal_acceptance WHERE tenant_id = $1 AND proposal_id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(Uuid::parse_str(&proposal_id).expect("proposal uuid"))
    .execute(&pg.super_pool)
    .await
    .expect_err("append-only delete is refused");
    assert_eq!(sqlstate(&delete_error).as_deref(), Some("23514"));
}

/// @verify=PRICING.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn pricing_2_contract_acceptance_and_tenant_scoping() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let other = support::seed(&pg, "dev-b", "bob", "Bob").await;
    let running = support::Running::start(&pg).await;
    let reviewer = support::reviewer_id(&pg).await;

    let body = "# Contract\n\nTerms of the contract for acceptance.";
    let (status, created) = call(
        &running,
        "contract.create",
        TOKEN,
        json!({
            "title": "Contract — Acceptance",
            "body": body,
            "amount_cents": 100000
        }),
    )
    .await;
    assert_eq!(status, 201, "{created}");
    let created_out = output(&created);
    let contract_id = text(created_out, "id");
    let document_id = text(created_out, "document_id");
    let initial_version = created_out["version"].as_i64().expect("contract version");

    // Unsubmitted contract has no approved gate: acceptance is refused.
    let (status, refused) = call(
        &running,
        "contract.accept",
        TOKEN,
        json!({"contract_id": contract_id, "expected_version": initial_version}),
    )
    .await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(
        output(&refused)["type"],
        "contract_not_approved",
        "{refused}"
    );

    let (status, submitted) = call(
        &running,
        "contract.submit",
        TOKEN,
        json!({"contract_id": contract_id}),
    )
    .await;
    assert_eq!(status, 201, "{submitted}");
    let approval_id = text(output(&submitted), "approval_id");
    let current_version = initial_version + 1;

    // A superseded version is refused.
    let (status, refused) = call(
        &running,
        "contract.accept",
        TOKEN,
        json!({"contract_id": contract_id, "expected_version": initial_version}),
    )
    .await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(
        output(&refused)["type"],
        "contract_version_superseded",
        "{refused}"
    );

    // Requester cannot decide; distinct human approves; machine principal cannot accept.
    let (status, refused) = call(
        &running,
        "approvals.decide",
        TOKEN,
        json!({"approval_id": approval_id, "decision": "approve"}),
    )
    .await;
    assert_eq!(status, 409, "{refused}");
    let (status, approved) = call(
        &running,
        "approvals.decide",
        support::REVIEWER,
        json!({"approval_id": approval_id, "decision": "approve", "note": "approved"}),
    )
    .await;
    assert_eq!(status, 200, "{approved}");
    let agent_refusal = invoke_as_agent(
        &pg,
        seeded.tenant,
        reviewer,
        "contract.accept",
        json!({"contract_id": contract_id, "expected_version": current_version}),
    )
    .await;
    assert_eq!(agent_refusal.status, 403, "{agent_refusal:?}");
    assert_eq!(
        agent_refusal.code, "acceptance_requires_person",
        "{agent_refusal:?}"
    );

    let (status, accepted) = call(
        &running,
        "contract.accept",
        TOKEN,
        json!({"contract_id": contract_id, "expected_version": current_version}),
    )
    .await;
    assert_eq!(status, 201, "{accepted}");
    let accepted_out = output(&accepted);
    assert_eq!(accepted_out["subject_kind"], "contract", "{accepted_out}");
    assert_eq!(
        accepted_out["subject_id"],
        contract_id.as_str(),
        "{accepted_out}"
    );
    assert_eq!(
        accepted_out["subject_version"], current_version,
        "{accepted_out}"
    );
    assert_eq!(
        accepted_out["document_id"],
        document_id.as_str(),
        "{accepted_out}"
    );
    assert_eq!(
        accepted_out["approval_id"],
        approval_id.as_str(),
        "{accepted_out}"
    );
    assert_eq!(accepted_out["terms_snapshot"], body, "{accepted_out}");
    assert_eq!(accepted_out["e_signature_claimed"], false, "{accepted_out}");
    assert!(!accepted_out["decision_id"].is_null(), "{accepted_out}");
    let acceptance_id = text(accepted_out, "id");

    let (status, refused) = call(
        &running,
        "contract.accept",
        TOKEN,
        json!({"contract_id": contract_id, "expected_version": current_version}),
    )
    .await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(
        output(&refused)["type"],
        "contract_already_accepted",
        "{refused}"
    );

    let (status, fetched) = call(
        &running,
        "contract.acceptance_get",
        TOKEN,
        json!({"contract_id": contract_id}),
    )
    .await;
    assert_eq!(status, 200, "{fetched}");
    assert_eq!(output(&fetched)["id"], acceptance_id.as_str(), "{fetched}");
    let (status, listed) = call(&running, "contract.acceptance_list", TOKEN, json!({})).await;
    assert_eq!(status, 200, "{listed}");
    assert_eq!(
        output(&listed)["items"].as_array().map(Vec::len),
        Some(1),
        "{listed}"
    );

    // Append-only trigger on the contract acceptance too.
    let update_error = sqlx::query(
        "UPDATE sales_contract_acceptance SET terms_snapshot = 'tampered'
          WHERE tenant_id = $1 AND contract_id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(Uuid::parse_str(&contract_id).expect("contract uuid"))
    .execute(&pg.super_pool)
    .await
    .expect_err("append-only update is refused");
    assert_eq!(sqlstate(&update_error).as_deref(), Some("23514"));

    // Cross-tenant reads are not found and lists are empty.
    let (status, refused) = call(
        &running,
        "contract.acceptance_get",
        B_TOKEN,
        json!({"contract_id": contract_id}),
    )
    .await;
    assert_eq!(status, 404, "{refused}");
    let (status, listed) = call(&running, "contract.acceptance_list", B_TOKEN, json!({})).await;
    assert_eq!(status, 200, "{listed}");
    assert_eq!(
        output(&listed)["items"].as_array().map(Vec::len),
        Some(0),
        "{listed}"
    );

    // Row-level security: tenant B sees none of tenant A's acceptance rows.
    let mut tx_b = conveyor_store::begin_scoped_read_only(&pg.runtime, other.tenant)
        .await
        .expect("scoped read tx for tenant B");
    let visible_b: i64 = sqlx::query_scalar(
        "SELECT (SELECT count(*) FROM sales_proposal_acceptance)
              + (SELECT count(*) FROM sales_contract_acceptance)",
    )
    .fetch_one(&mut *tx_b)
    .await
    .expect("count visible acceptance rows in tenant B");
    assert_eq!(visible_b, 0, "tenant B sees no tenant A acceptance rows");
    let _ = tx_b.rollback().await;
}

/// @verify=PRICING.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn pricing_2_templates_are_versioned_and_tenant_scoped() {
    let pg = support::Pg::fresh().await;
    let _seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let _other = support::seed(&pg, "dev-b", "bob", "Bob").await;
    let running = support::Running::start(&pg).await;

    // Version 1 inline body template.
    let (status, first) = call(
        &running,
        "pricing.template_set",
        TOKEN,
        json!({
            "template_key": "proposal.default",
            "template_kind": "proposal",
            "title": "Default proposal template",
            "body_template": "# Proposal\n\nPrepared for {{opportunity.name}}.\n"
        }),
    )
    .await;
    assert_eq!(status, 201, "{first}");
    let first_out = output(&first);
    assert_eq!(first_out["version"], 1, "{first_out}");
    assert_eq!(first_out["template_kind"], "proposal", "{first_out}");
    assert_eq!(first_out["template_key"], "proposal.default", "{first_out}");
    let first_id = text(first_out, "id");
    assert_eq!(
        first_out["body_template"], "# Proposal\n\nPrepared for {{opportunity.name}}.\n",
        "{first_out}"
    );

    // Base version 0 on an existing key is a conflict; base version 1 appends version 2.
    let (status, refused) = call(
        &running,
        "pricing.template_set",
        TOKEN,
        json!({
            "template_key": "proposal.default",
            "template_kind": "proposal",
            "title": "Default proposal template",
            "body_template": "# Proposal v2\n",
            "base_version": 0
        }),
    )
    .await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(
        output(&refused)["type"],
        "template_version_conflict",
        "{refused}"
    );
    let (status, second) = call(
        &running,
        "pricing.template_set",
        TOKEN,
        json!({
            "template_key": "proposal.default",
            "template_kind": "proposal",
            "title": "Default proposal template v2",
            "body_template": "# Proposal v2\n\nPrepared for {{opportunity.name}}.\n",
            "base_version": 1
        }),
    )
    .await;
    assert_eq!(status, 201, "{second}");
    assert_eq!(output(&second)["version"], 2, "{second}");
    let second_id = text(output(&second), "id");

    // The same base version again is refused; versions are immutable.
    let (status, refused) = call(
        &running,
        "pricing.template_set",
        TOKEN,
        json!({
            "template_key": "proposal.default",
            "template_kind": "proposal",
            "title": "Stale base",
            "body_template": "# Stale\n",
            "base_version": 1
        }),
    )
    .await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(
        output(&refused)["type"],
        "template_version_conflict",
        "{refused}"
    );

    // get by id, by key (latest) and by explicit version.
    let (status, by_id) = call(
        &running,
        "pricing.template_get",
        TOKEN,
        json!({"template_id": first_id}),
    )
    .await;
    assert_eq!(status, 200, "{by_id}");
    assert_eq!(output(&by_id)["version"], 1, "{by_id}");
    let (status, latest) = call(
        &running,
        "pricing.template_get",
        TOKEN,
        json!({"template_key": "proposal.default", "template_kind": "proposal"}),
    )
    .await;
    assert_eq!(status, 200, "{latest}");
    assert_eq!(output(&latest)["version"], 2, "{latest}");
    assert_eq!(output(&latest)["id"], second_id.as_str(), "{latest}");
    let (status, v1) = call(
        &running,
        "pricing.template_get",
        TOKEN,
        json!({
            "template_key": "proposal.default",
            "template_kind": "proposal",
            "version": 1
        }),
    )
    .await;
    assert_eq!(status, 200, "{v1}");
    assert_eq!(output(&v1)["id"], first_id.as_str(), "{v1}");

    // A document-backed contract template pins the governed document id + version.
    let document_id = publish_governed_document(&running, "Contract template document").await;
    let (status, document) =
        call(&running, "documents.get", TOKEN, json!({"id": document_id})).await;
    assert_eq!(status, 200, "{document}");
    let document_version = output(&document)["version"]
        .as_i64()
        .expect("document version");
    let document_hash = output(&document)["meta"]["sha256"]
        .as_str()
        .expect("document sha256")
        .to_owned();
    let (status, contract_template) = call(
        &running,
        "pricing.template_set",
        TOKEN,
        json!({
            "template_key": "contract.default",
            "template_kind": "contract",
            "title": "Default contract template",
            "document_id": document_id,
            "document_version": document_version
        }),
    )
    .await;
    assert_eq!(status, 201, "{contract_template}");
    let contract_out = output(&contract_template);
    assert_eq!(
        contract_out["document_id"],
        document_id.as_str(),
        "{contract_out}"
    );
    assert_eq!(
        contract_out["document_version"], document_version,
        "{contract_out}"
    );
    assert_eq!(
        contract_out["content_hash"],
        document_hash.as_str(),
        "{contract_out}"
    );

    // Neither or both sources are refused; a stale document version is refused.
    for bad in [
        json!({
            "template_key": "proposal.empty",
            "template_kind": "proposal",
            "title": "No source"
        }),
        json!({
            "template_key": "proposal.both",
            "template_kind": "proposal",
            "title": "Both sources",
            "body_template": "# Body",
            "document_id": document_id
        }),
        json!({
            "template_key": "proposal.badkey",
            "template_kind": "handbook",
            "title": "Wrong kind",
            "body_template": "# Body"
        }),
    ] {
        let (status, refused) = call(&running, "pricing.template_set", TOKEN, bad).await;
        assert_eq!(status, 422, "{refused}");
    }
    let (status, refused) = call(
        &running,
        "pricing.template_set",
        TOKEN,
        json!({
            "template_key": "contract.stale",
            "template_kind": "contract",
            "title": "Stale document version",
            "document_id": document_id,
            "document_version": document_version + 100
        }),
    )
    .await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(
        output(&refused)["type"],
        "template_document_version_mismatch",
        "{refused}"
    );

    // List filters by kind and key; newest first.
    let (status, listed) = call(
        &running,
        "pricing.template_list",
        TOKEN,
        json!({"template_kind": "proposal"}),
    )
    .await;
    assert_eq!(status, 200, "{listed}");
    assert_eq!(
        output(&listed)["items"].as_array().map(Vec::len),
        Some(2),
        "{listed}"
    );
    let (status, listed) = call(
        &running,
        "pricing.template_list",
        TOKEN,
        json!({"template_kind": "contract", "template_key": "contract.default"}),
    )
    .await;
    assert_eq!(status, 200, "{listed}");
    assert_eq!(
        output(&listed)["items"].as_array().map(Vec::len),
        Some(1),
        "{listed}"
    );

    // Cross-tenant reads are not found and lists are empty.
    let (status, refused) = call(
        &running,
        "pricing.template_get",
        B_TOKEN,
        json!({"template_id": first_id}),
    )
    .await;
    assert_eq!(status, 404, "{refused}");
    let (status, listed) = call(&running, "pricing.template_list", B_TOKEN, json!({})).await;
    assert_eq!(status, 200, "{listed}");
    assert_eq!(
        output(&listed)["items"].as_array().map(Vec::len),
        Some(0),
        "{listed}"
    );

    // Template versions are immutable: update/delete are refused by the trigger.
    let update_error = sqlx::query(
        "UPDATE sales_document_template SET title = 'tampered'
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(_seeded.tenant_id)
    .bind(Uuid::parse_str(&first_id).expect("template uuid"))
    .execute(&pg.super_pool)
    .await
    .expect_err("append-only template update is refused");
    assert_eq!(sqlstate(&update_error).as_deref(), Some("23514"));
}
