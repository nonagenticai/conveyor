//! Wave E.3 (WP-M1) — sales proposals, pricing bases and contracts acceptance (local build-out).
//!
//! @verify=WVE.3.1 a sales proposal cites only person-approved strategy claims through the
//!                 `strategy.claim_use` contract (`strategy.claim.approve` gate for
//!                 `strategy_claim/<id>`); an unapproved claim is refused `409 claim_unapproved`
//!                 with no row written and the proposal is stored as a versioned governed
//!                 document.
//! @verify=WVE.3.2 a pricing basis is recorded only from an approved, published governed
//!                 document + version (`documents.publish` gate with a human approver); priced
//!                 proposal lines reference that basis and its governed document version; an
//!                 unapproved or stale basis is refused `409 pricing_basis_unapproved`.
//! @verify=WVE.3.3 a contract is a governed document submitted through `approvals.*`
//!                 (`contract.approve` gate for `contract/<id>`) and decided by a distinct
//!                 human approver (requester self-approval and machine decisions refused; no
//!                 e-signature claimed); sending goes through `email.send` and honours
//!                 `email_suppression`; proposals, pricing bases and contracts are tenant
//!                 isolated.
//!
//! Runtime pending preflight; this file is source-complete and is not claimed compiled.

use std::sync::{Arc, Mutex};

use crate::support;

use axum::extract::{Request, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::{Router, body::to_bytes};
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

async fn call(running: &support::Running, action: &str, token: &str, input: Value) -> (u16, Value) {
    running.invoke(action, token, input, None, None, None).await
}

#[derive(Clone, Debug)]
struct Sent {
    path: String,
    auth: String,
    body: Value,
}

type Seen = Arc<Mutex<Vec<Sent>>>;

async fn graph_send(State(seen): State<Seen>, request: Request) -> Response {
    let path = request.uri().path().to_owned();
    let auth = request
        .headers()
        .get("authorization")
        .and_then(|value| value.to_str().ok())
        .unwrap_or_default()
        .to_owned();
    let body = to_bytes(request.into_body(), usize::MAX)
        .await
        .unwrap_or_default();
    let parsed = serde_json::from_slice::<Value>(&body).unwrap_or(Value::Null);
    seen.lock().expect("stub lock").push(Sent {
        path,
        auth,
        body: parsed,
    });
    StatusCode::ACCEPTED.into_response()
}

async fn start_graph_stub() -> (Seen, String) {
    let seen: Seen = Arc::new(Mutex::new(Vec::new()));
    let app = Router::new().fallback(graph_send).with_state(seen.clone());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind the Graph stub");
    let addr = listener.local_addr().expect("stub address");
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    (seen, format!("http://{addr}"))
}

async fn seed_sender(
    pg: &support::Pg,
    seeded: &support::Seeded,
    api_base: &str,
    from_address: &str,
    sending_domain: &str,
) -> Uuid {
    let mut tx = conveyor_store::begin_scoped(&pg.owner, seeded.tenant)
        .await
        .expect("scoped tx");
    let secret = conveyor_store::secret::create_secret_tx(
        &mut tx,
        seeded.tenant,
        "microsoft365.send",
        b"test-m365-token",
        "tenant",
    )
    .await
    .expect("the sender credential secret");
    let sender_id: Uuid = sqlx::query_scalar(
        "INSERT INTO email_sender
             (tenant_id, provider, from_address, from_name, reply_to, sending_domain,
              api_base, credential_secret_id)
         VALUES ($1, 'microsoft365', $2, 'George Dekker', 'reply@nonagentic.ai', $3, $4, $5)
         RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(from_address)
    .bind(sending_domain)
    .bind(api_base)
    .bind(secret.id)
    .fetch_one(&mut *tx)
    .await
    .expect("insert the sender config");
    tx.commit().await.expect("commit the sender config");
    sender_id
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

async fn create_set(running: &support::Running, title: &str) -> String {
    let (status, body) = call(
        running,
        "strategy.set_create",
        TOKEN,
        json!({"subject": "conveyor", "title": title}),
    )
    .await;
    assert_eq!(status, 201, "strategy.set_create: {body}");
    text(output(&body), "id")
}

async fn add_claim(
    running: &support::Running,
    set_id: &str,
    source_id: &str,
    claim_text: &str,
) -> String {
    let (status, body) = call(
        running,
        "strategy.claim_add",
        TOKEN,
        json!({
            "strategy_set_id": set_id,
            "text": claim_text,
            "source_id": source_id,
        }),
    )
    .await;
    assert_eq!(status, 201, "strategy.claim_add: {body}");
    text(output(&body), "id")
}

async fn request_gate(running: &support::Running, gate: &str, target: String) -> Uuid {
    let (status, body) = call(
        running,
        "approvals.request",
        TOKEN,
        json!({
            "gate": gate,
            "kind": "gate",
            "description": format!("Approve {gate}"),
            "target": target,
        }),
    )
    .await;
    assert_eq!(status, 200, "approvals.request {gate}: {body}");
    Uuid::parse_str(
        output(&body)["id"]
            .as_str()
            .unwrap_or_else(|| panic!("no approval id in {body}")),
    )
    .expect("approval uuid")
}

async fn approve_claim(running: &support::Running, claim_id: &str) {
    let approval_id = request_gate(
        running,
        "strategy.claim.approve",
        format!("strategy_claim/{claim_id}"),
    )
    .await;
    let (status, decided) = call(
        running,
        "approvals.decide",
        support::REVIEWER,
        json!({"approval_id": approval_id, "decision": "approve", "note": "approved"}),
    )
    .await;
    assert_eq!(status, 200, "approvals.decide claim: {decided}");
}

async fn decide_as_agent(
    pg: &support::Pg,
    seeded: &support::Seeded,
    actor_id: Uuid,
    approval_id: Uuid,
) -> ActionError {
    invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        InvokeRequest {
            credential_alias: None,
            action: "approvals.decide".to_owned(),
            input: json!({"approval_id": approval_id, "decision": "approve"}),
            precondition: None,
            idempotency_key: None,
            approval_id: None,
            actor_id,
            actor_kind: "agent".to_owned(),
            role: Role::Admin,
            policy: Default::default(),
            authority: Authority::Internal,
            request_id: Some("rid-proposals-agent".to_owned()),
            trace_id: Some("trace-proposals-agent".to_owned()),
            depth: 0,
            app_key: "conveyor-test".to_owned(),
            usage: None::<conveyor_actions::UsageContext>,
        },
    )
    .await
    .expect_err("an agent cannot decide a proposal or contract gate")
}

/// @verify=WVE.3.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn wve_3_1_proposal_cites_only_person_approved_strategy_claims() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    let source_id = publish_governed_document(&running, "Claim evidence").await;
    let set_id = create_set(&running, "Conveyor strategy").await;
    let approved_claim = add_claim(
        &running,
        &set_id,
        &source_id,
        "Customers value governed speed",
    )
    .await;
    let unapproved_claim =
        add_claim(&running, &set_id, &source_id, "Draft claim not approved").await;
    approve_claim(&running, &approved_claim).await;

    // strategy.claim_use accepts the approved claim and refuses the draft claim.
    let (status, used) = call(
        &running,
        "strategy.claim_use",
        TOKEN,
        json!({"claim_id": approved_claim}),
    )
    .await;
    assert_eq!(status, 200, "{used}");
    assert_eq!(output(&used)["status"], "approved", "{used}");
    let (status, refused) = call(
        &running,
        "strategy.claim_use",
        TOKEN,
        json!({"claim_id": unapproved_claim}),
    )
    .await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(output(&refused)["type"], "claim_unapproved", "{refused}");

    // proposal.create refuses the unapproved claim and writes no proposal or document row.
    let (status, refused) = call(
        &running,
        "proposal.create",
        TOKEN,
        json!({
            "title": "Proposal — Acme",
            "body": "# Proposal\n\nGoverned scope and pricing for Acme.",
            "claim_ids": [unapproved_claim],
        }),
    )
    .await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(output(&refused)["type"], "claim_unapproved", "{refused}");
    assert!(
        refused.to_string().contains(&unapproved_claim),
        "the refusal names the claim: {refused}"
    );
    let proposals: i64 = sqlx::query_scalar("SELECT count(*)::bigint FROM sales_proposal")
        .fetch_one(&pg.super_pool)
        .await
        .expect("count proposals");
    assert_eq!(
        proposals, 0,
        "a refused unapproved claim writes no proposal row"
    );
    let documents: i64 = sqlx::query_scalar(
        "SELECT count(*)::bigint FROM document WHERE meta->>'kind' = 'sales_proposal'",
    )
    .fetch_one(&pg.super_pool)
    .await
    .expect("count proposal documents");
    assert_eq!(
        documents, 0,
        "a refused unapproved claim writes no document"
    );

    // The approved claim is accepted and the proposal is a versioned governed document.
    let (status, created) = call(
        &running,
        "proposal.create",
        TOKEN,
        json!({
            "title": "Proposal — Acme",
            "body": "# Proposal\n\nGoverned scope and pricing for Acme.",
            "claim_ids": [approved_claim],
        }),
    )
    .await;
    assert_eq!(status, 201, "{created}");
    let created_out = output(&created);
    assert_eq!(created_out["status"], "draft", "{created_out}");
    assert_eq!(
        created_out["claims"].as_array().map(Vec::len),
        Some(1),
        "{created_out}"
    );
    assert_eq!(
        created_out["claims"][0]["claim_id"],
        approved_claim.as_str(),
        "{created_out}"
    );
    let proposal_id = text(created_out, "id");
    let document_id = text(created_out, "document_id");
    let document_uuid = Uuid::parse_str(&document_id).expect("document uuid");
    let row: (String, String, Value) =
        sqlx::query_as("SELECT status, body, meta FROM document WHERE tenant_id = $1 AND id = $2")
            .bind(seeded.tenant_id)
            .bind(document_uuid)
            .fetch_one(&pg.super_pool)
            .await
            .expect("read proposal document");
    assert_eq!(row.0, "active", "the proposal document is active");
    assert!(
        row.1.contains("# Proposal"),
        "the body is stored: {}",
        row.1
    );
    assert_eq!(row.2["kind"], "sales_proposal", "{}", row.2);
    assert_eq!(row.2["proposal_id"], proposal_id.as_str(), "{}", row.2);
    let revisions: i64 = sqlx::query_scalar(
        "SELECT count(*)::bigint FROM revision
          WHERE tenant_id = $1 AND entity_type = 'document' AND entity_id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(document_uuid)
    .fetch_one(&pg.super_pool)
    .await
    .expect("count proposal revisions");
    assert_eq!(revisions, 1, "the proposal document is versioned");

    // The governed document and its revision read back through documents.*.
    let (status, document) =
        call(&running, "documents.get", TOKEN, json!({"id": document_id})).await;
    assert_eq!(status, 200, "{document}");
    assert_eq!(
        output(&document)["meta"]["kind"],
        "sales_proposal",
        "{document}"
    );
    let (status, revision_list) = call(
        &running,
        "documents.revision_list",
        TOKEN,
        json!({"id": document_id}),
    )
    .await;
    assert_eq!(status, 200, "{revision_list}");
    assert_eq!(
        output(&revision_list).as_array().map(Vec::len),
        Some(1),
        "{revision_list}"
    );

    let (status, fetched) = call(
        &running,
        "proposal.get",
        TOKEN,
        json!({"proposal_id": proposal_id}),
    )
    .await;
    assert_eq!(status, 200, "{fetched}");
    assert_eq!(
        output(&fetched)["document_id"],
        document_id.as_str(),
        "{fetched}"
    );
    assert_eq!(output(&fetched)["approved"], false, "{fetched}");
    let (status, listed) = call(&running, "proposal.list", TOKEN, json!({})).await;
    assert_eq!(status, 200, "{listed}");
    assert_eq!(
        output(&listed)["items"].as_array().map(Vec::len),
        Some(1),
        "{listed}"
    );
}

/// @verify=WVE.3.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn wve_3_2_pricing_basis_from_approved_governed_document_and_priced_proposal() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;
    let reviewer = support::reviewer_id(&pg).await;

    let source_id = publish_governed_document(&running, "Claim evidence").await;
    let set_id = create_set(&running, "Conveyor strategy").await;
    let claim_id = add_claim(
        &running,
        &set_id,
        &source_id,
        "Customers value governed pricing",
    )
    .await;
    approve_claim(&running, &claim_id).await;

    // A draft governed document is not an approved pricing basis.
    let (status, draft_doc) = call(
        &running,
        "documents.compose",
        TOKEN,
        json!({"title": "Draft pricing basis", "body": "# Draft pricing\n\nNot approved."}),
    )
    .await;
    assert_eq!(status, 201, "{draft_doc}");
    let draft_doc_id = text(output(&draft_doc), "id");
    let (status, refused) = call(
        &running,
        "pricing.basis_create",
        TOKEN,
        json!({"document_id": draft_doc_id}),
    )
    .await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(
        output(&refused)["type"],
        "pricing_basis_unapproved",
        "{refused}"
    );
    let bases: i64 = sqlx::query_scalar("SELECT count(*)::bigint FROM pricing_basis")
        .fetch_one(&pg.super_pool)
        .await
        .expect("count bases");
    assert_eq!(bases, 0, "an unapproved document records no pricing basis");

    // An approved, published governed document records the approved pricing basis.
    let basis_doc_id = publish_governed_document(&running, "Approved pricing basis").await;
    let (status, basis_doc) = call(
        &running,
        "documents.get",
        TOKEN,
        json!({"id": basis_doc_id}),
    )
    .await;
    assert_eq!(status, 200, "{basis_doc}");
    let basis_version = output(&basis_doc)["version"]
        .as_i64()
        .expect("basis document version");
    let (status, created_basis) = call(
        &running,
        "pricing.basis_create",
        TOKEN,
        json!({
            "document_id": basis_doc_id,
            "currency": "usd",
            "notes": "FY27 list"
        }),
    )
    .await;
    assert_eq!(status, 201, "{created_basis}");
    let basis_out = output(&created_basis);
    assert_eq!(basis_out["status"], "approved", "{basis_out}");
    assert_eq!(
        basis_out["document_id"],
        basis_doc_id.as_str(),
        "{basis_out}"
    );
    assert_eq!(basis_out["document_version"], basis_version, "{basis_out}");
    assert_eq!(basis_out["currency"], "USD", "{basis_out}");
    let reviewer_text = reviewer.to_string();
    assert_eq!(
        basis_out["approved_by"],
        reviewer_text.as_str(),
        "{basis_out}"
    );
    assert!(!basis_out["approval_id"].is_null(), "{basis_out}");
    let basis_id = text(basis_out, "id");

    // Re-recording the same document version is refused; get and list read the basis back.
    let (status, refused) = call(
        &running,
        "pricing.basis_create",
        TOKEN,
        json!({"document_id": basis_doc_id}),
    )
    .await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(
        output(&refused)["type"],
        "pricing_basis_exists",
        "{refused}"
    );
    let (status, fetched_basis) = call(
        &running,
        "pricing.basis_get",
        TOKEN,
        json!({"basis_id": basis_id}),
    )
    .await;
    assert_eq!(status, 200, "{fetched_basis}");
    assert_eq!(
        output(&fetched_basis)["id"],
        basis_id.as_str(),
        "{fetched_basis}"
    );
    let (status, listed_bases) = call(
        &running,
        "pricing.basis_list",
        TOKEN,
        json!({"document_id": basis_doc_id}),
    )
    .await;
    assert_eq!(status, 200, "{listed_bases}");
    assert_eq!(
        output(&listed_bases)["items"].as_array().map(Vec::len),
        Some(1),
        "{listed_bases}"
    );

    // A priced proposal line references the basis and its governed document version.
    let (status, proposal) = call(
        &running,
        "proposal.create",
        TOKEN,
        json!({
            "title": "Priced proposal — Acme",
            "body": "# Proposal\n\nPriced against the approved basis.",
            "claim_ids": [claim_id],
            "lines": [{
                "description": "Platform licence",
                "quantity": 2,
                "unit_amount_cents": 50000,
                "pricing_basis_id": basis_id,
                "basis_version": basis_version
            }]
        }),
    )
    .await;
    assert_eq!(status, 201, "{proposal}");
    let proposal_out = output(&proposal);
    assert_eq!(proposal_out["total_cents"], 100000, "{proposal_out}");
    assert_eq!(
        proposal_out["lines"].as_array().map(Vec::len),
        Some(1),
        "{proposal_out}"
    );
    let line = &proposal_out["lines"][0];
    assert_eq!(
        line["pricing_basis_id"],
        basis_id.as_str(),
        "{proposal_out}"
    );
    assert_eq!(
        line["basis_document_id"],
        basis_doc_id.as_str(),
        "{proposal_out}"
    );
    assert_eq!(
        line["basis_document_version"], basis_version,
        "{proposal_out}"
    );
    assert_eq!(line["line_total_cents"], 100000, "{proposal_out}");
    let proposal_id = text(proposal_out, "id");
    let proposal_uuid = Uuid::parse_str(&proposal_id).expect("proposal uuid");
    let line_rows: i64 = sqlx::query_scalar(
        "SELECT count(*)::bigint FROM sales_proposal_line
          WHERE tenant_id = $1 AND proposal_id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(proposal_uuid)
    .fetch_one(&pg.super_pool)
    .await
    .expect("count proposal lines");
    assert_eq!(line_rows, 1, "the priced line row is stored");

    // A line naming a different basis version is refused.
    let (status, refused) = call(
        &running,
        "proposal.create",
        TOKEN,
        json!({
            "title": "Wrong basis version",
            "body": "# Proposal\n\nStale.",
            "lines": [{
                "description": "Licence",
                "quantity": 1,
                "unit_amount_cents": 100,
                "pricing_basis_id": basis_id,
                "basis_version": basis_version + 100
            }]
        }),
    )
    .await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(
        output(&refused)["type"],
        "pricing_basis_version_mismatch",
        "{refused}"
    );

    // A draft pricing-basis row (not approved) is refused by proposal.create.
    let draft_basis_doc = publish_governed_document(&running, "Second pricing document").await;
    let (status, second_doc) = call(
        &running,
        "documents.get",
        TOKEN,
        json!({"id": draft_basis_doc}),
    )
    .await;
    assert_eq!(status, 200, "{second_doc}");
    let second_version = output(&second_doc)["version"]
        .as_i64()
        .expect("second document version");
    let draft_basis_id: Uuid = sqlx::query_scalar(
        "INSERT INTO pricing_basis
             (tenant_id, title, document_id, document_version, currency, status)
         VALUES ($1, 'Draft basis', $2, $3, 'USD', 'draft')
         RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(Uuid::parse_str(&draft_basis_doc).expect("draft basis document uuid"))
    .bind(second_version)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert draft pricing basis");
    let (status, refused) = call(
        &running,
        "proposal.create",
        TOKEN,
        json!({
            "title": "Draft basis proposal",
            "body": "# Proposal\n\nUnapproved basis.",
            "lines": [{
                "description": "Licence",
                "quantity": 1,
                "unit_amount_cents": 100,
                "pricing_basis_id": draft_basis_id.to_string()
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

    // Unpublishing the governed document invalidates the approved basis for new proposals.
    let (status, published_doc) = call(
        &running,
        "documents.get",
        TOKEN,
        json!({"id": basis_doc_id}),
    )
    .await;
    assert_eq!(status, 200, "{published_doc}");
    let published_version = output(&published_doc)["version"]
        .as_i64()
        .expect("published document version");
    let (status, unpublished) = running
        .invoke(
            "documents.publish",
            TOKEN,
            json!({"id": basis_doc_id, "publish": false}),
            Some(&format!("\"{published_version}\"")),
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{unpublished}");
    let (status, refused) = call(
        &running,
        "proposal.create",
        TOKEN,
        json!({
            "title": "Stale basis proposal",
            "body": "# Proposal\n\nBasis no longer published.",
            "lines": [{
                "description": "Licence",
                "quantity": 1,
                "unit_amount_cents": 100,
                "pricing_basis_id": basis_id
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
}

/// @verify=WVE.3.3
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn wve_3_3_contract_submit_requires_distinct_human_approver() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;
    let reviewer = support::reviewer_id(&pg).await;

    let (status, created) = call(
        &running,
        "contract.create",
        TOKEN,
        json!({
            "title": "Contract — Acme",
            "body": "# Contract\n\nTerms agreed; signature handled outside conveyor.",
            "currency": "usd",
            "amount_cents": 100000
        }),
    )
    .await;
    assert_eq!(status, 201, "{created}");
    let contract_out = output(&created);
    assert_eq!(contract_out["status"], "draft", "{contract_out}");
    assert_eq!(contract_out["e_signature_claimed"], false, "{contract_out}");
    assert_eq!(contract_out["approved"], false, "{contract_out}");
    let contract_id = text(contract_out, "id");
    let document_id = text(contract_out, "document_id");
    let contract_uuid = Uuid::parse_str(&contract_id).expect("contract uuid");
    let document_uuid = Uuid::parse_str(&document_id).expect("contract document uuid");
    let doc_row: (String, Value) =
        sqlx::query_as("SELECT status, meta FROM document WHERE tenant_id = $1 AND id = $2")
            .bind(seeded.tenant_id)
            .bind(document_uuid)
            .fetch_one(&pg.super_pool)
            .await
            .expect("read contract document");
    assert_eq!(doc_row.0, "active");
    assert_eq!(doc_row.1["kind"], "sales_contract", "{:?}", doc_row.1);
    assert_eq!(doc_row.1["e_signature_claimed"], false, "{:?}", doc_row.1);
    let revisions: i64 = sqlx::query_scalar(
        "SELECT count(*)::bigint FROM revision
          WHERE tenant_id = $1 AND entity_type = 'document' AND entity_id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(document_uuid)
    .fetch_one(&pg.super_pool)
    .await
    .expect("count contract revisions");
    assert_eq!(revisions, 1, "the contract document is versioned");

    // Submit opens a contract.approve approval gate through approvals.*.
    let (status, submitted) = call(
        &running,
        "contract.submit",
        TOKEN,
        json!({"contract_id": contract_id, "evidence": {"terms": "v1"}}),
    )
    .await;
    assert_eq!(status, 201, "{submitted}");
    let submitted_out = output(&submitted);
    assert_eq!(submitted_out["gate"], "contract.approve", "{submitted_out}");
    assert_eq!(
        submitted_out["approval_status"], "pending",
        "{submitted_out}"
    );
    let target = format!("contract/{contract_id}");
    assert_eq!(submitted_out["target"], target.as_str(), "{submitted_out}");
    assert_eq!(
        submitted_out["e_signature_claimed"], false,
        "{submitted_out}"
    );
    let approval_id = text(submitted_out, "approval_id");
    let approval_uuid = Uuid::parse_str(&approval_id).expect("approval uuid");
    let approval_row: (String, String, Value) =
        sqlx::query_as("SELECT status, gate, meta FROM approval WHERE tenant_id = $1 AND id = $2")
            .bind(seeded.tenant_id)
            .bind(approval_uuid)
            .fetch_one(&pg.super_pool)
            .await
            .expect("read contract approval");
    assert_eq!(approval_row.0, "pending");
    assert_eq!(approval_row.1, "contract.approve");
    assert_eq!(
        approval_row.2["target"].as_str(),
        Some(target.as_str()),
        "{:?}",
        approval_row.2
    );
    assert_eq!(
        approval_row.2["e_signature_claimed"], false,
        "{:?}",
        approval_row.2
    );

    // The requester cannot decide its own contract gate.
    let (status, refused) = call(
        &running,
        "approvals.decide",
        TOKEN,
        json!({
            "approval_id": approval_id,
            "decision": "approve",
            "note": "self approval attempt"
        }),
    )
    .await;
    assert_eq!(status, 409, "{refused}");
    let pending: String =
        sqlx::query_scalar("SELECT status FROM approval WHERE tenant_id = $1 AND id = $2")
            .bind(seeded.tenant_id)
            .bind(approval_uuid)
            .fetch_one(&pg.super_pool)
            .await
            .expect("read approval status");
    assert_eq!(
        pending, "pending",
        "a refused self-decision leaves the gate pending"
    );
    let decisions: i64 = sqlx::query_scalar(
        "SELECT count(*)::bigint FROM approval_decision
          WHERE tenant_id = $1 AND approval_id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(approval_uuid)
    .fetch_one(&pg.super_pool)
    .await
    .expect("count decision rows");
    assert_eq!(
        decisions, 0,
        "a refused self-decision writes no decision row"
    );

    // A machine decision on the human-only gate is refused.
    let agent_refusal = decide_as_agent(&pg, &seeded, reviewer, approval_uuid).await;
    assert_eq!(agent_refusal.status, 403, "{agent_refusal:?}");
    assert_eq!(agent_refusal.code, "human_only_gate", "{agent_refusal:?}");

    // A distinct human approver decides through approvals.decide.
    let (status, approved) = call(
        &running,
        "approvals.decide",
        support::REVIEWER,
        json!({
            "approval_id": approval_id,
            "decision": "approve",
            "note": "approved by distinct reviewer"
        }),
    )
    .await;
    assert_eq!(status, 200, "{approved}");
    let (status, fetched) = call(
        &running,
        "contract.get",
        TOKEN,
        json!({"contract_id": contract_id}),
    )
    .await;
    assert_eq!(status, 200, "{fetched}");
    let fetched_out = output(&fetched);
    assert_eq!(fetched_out["approval_status"], "approved", "{fetched_out}");
    assert_eq!(fetched_out["approved"], true, "{fetched_out}");
    assert_eq!(fetched_out["e_signature_claimed"], false, "{fetched_out}");
    let decision: (String, String) = sqlx::query_as(
        "SELECT decision, decided_by_kind FROM approval_decision
          WHERE tenant_id = $1 AND approval_id = $2 AND approver_id = $3",
    )
    .bind(seeded.tenant_id)
    .bind(approval_uuid)
    .bind(reviewer)
    .fetch_one(&pg.super_pool)
    .await
    .expect("read human decision");
    assert_eq!(decision.0, "approve");
    assert_eq!(decision.1, "human");
    let db_contract: bool = sqlx::query_scalar(
        "SELECT e_signature_claimed FROM sales_contract WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(contract_uuid)
    .fetch_one(&pg.super_pool)
    .await
    .expect("read e_signature_claimed");
    assert!(!db_contract, "no electronic signature is claimed");
    let pinned: i64 = sqlx::query_scalar(
        "SELECT count(*)::bigint FROM sales_contract
          WHERE tenant_id = $1 AND id = $2 AND e_signature_claimed = false",
    )
    .bind(seeded.tenant_id)
    .bind(contract_uuid)
    .fetch_one(&pg.super_pool)
    .await
    .expect("count pinned contract");
    assert_eq!(pinned, 1);

    let (status, listed) = call(
        &running,
        "contract.list",
        TOKEN,
        json!({"status": "pending_approval"}),
    )
    .await;
    assert_eq!(status, 200, "{listed}");
    assert_eq!(
        output(&listed)["items"].as_array().map(Vec::len),
        Some(1),
        "{listed}"
    );
}

/// @verify=WVE.3.3
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn wve_3_3_send_honours_email_send_and_suppression() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let (seen, base) = start_graph_stub().await;
    seed_sender(&pg, &seeded, &base, "george@nonagentic.ai", "nonagentic.ai").await;
    let running = support::Running::start(&pg).await;

    let source_id = publish_governed_document(&running, "Claim evidence").await;
    let set_id = create_set(&running, "Conveyor strategy").await;
    let claim_id = add_claim(
        &running,
        &set_id,
        &source_id,
        "Customers value governed proposals",
    )
    .await;
    approve_claim(&running, &claim_id).await;
    let basis_doc_id = publish_governed_document(&running, "Approved pricing basis").await;
    let (status, basis) = call(
        &running,
        "pricing.basis_create",
        TOKEN,
        json!({"document_id": basis_doc_id}),
    )
    .await;
    assert_eq!(status, 201, "{basis}");
    let basis_id = text(output(&basis), "id");
    let (status, proposal) = call(
        &running,
        "proposal.create",
        TOKEN,
        json!({
            "title": "Proposal — Acme",
            "body": "# Proposal\n\nGoverned proposal body.",
            "claim_ids": [claim_id],
            "lines": [{
                "description": "Platform licence",
                "quantity": 1,
                "unit_amount_cents": 50000,
                "pricing_basis_id": basis_id
            }]
        }),
    )
    .await;
    assert_eq!(status, 201, "{proposal}");
    let proposal_id = text(output(&proposal), "id");

    // Proposal submission: requester self-approval is refused; a distinct person approves.
    let (status, submitted) = call(
        &running,
        "proposal.submit",
        TOKEN,
        json!({"proposal_id": proposal_id, "evidence": {"version": "v1"}}),
    )
    .await;
    assert_eq!(status, 201, "{submitted}");
    assert_eq!(
        output(&submitted)["gate"],
        "proposal.approve",
        "{submitted}"
    );
    let approval_id = text(output(&submitted), "approval_id");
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
        json!({
            "approval_id": approval_id,
            "decision": "approve",
            "note": "approved"
        }),
    )
    .await;
    assert_eq!(status, 200, "{approved}");

    // A suppressed address is refused before any send row or transport call.
    sqlx::query(
        "INSERT INTO email_suppression (tenant_id, address, reason)
         VALUES ($1, 'blocked@example.test', 'manual')",
    )
    .bind(seeded.tenant_id)
    .execute(&pg.super_pool)
    .await
    .expect("insert suppression");
    let (status, refused) = call(
        &running,
        "proposal.send",
        TOKEN,
        json!({"proposal_id": proposal_id, "to": "Blocked@Example.Test"}),
    )
    .await;
    assert_eq!(status, 422, "{refused}");
    assert_eq!(
        output(&refused)["type"],
        "recipient_suppressed",
        "{refused}"
    );
    let emails: i64 =
        sqlx::query_scalar("SELECT count(*)::bigint FROM email_send WHERE tenant_id = $1")
            .bind(seeded.tenant_id)
            .fetch_one(&pg.super_pool)
            .await
            .expect("count email_send");
    assert_eq!(emails, 0, "a suppressed recipient writes no email_send row");
    assert!(
        seen.lock().expect("stub lock").is_empty(),
        "a suppressed recipient makes no transport call"
    );
    // So is a person who was erased on request (#4773).
    support::remember_erased(&pg, seeded.tenant, "erased@example.test").await;
    let (status, refused) = call(
        &running,
        "proposal.send",
        TOKEN,
        json!({"proposal_id": proposal_id, "to": "Erased@Example.Test"}),
    )
    .await;
    assert_eq!(status, 422, "{refused}");
    assert_eq!(
        output(&refused)["type"],
        "recipient_suppressed",
        "{refused}"
    );
    assert!(
        seen.lock().expect("stub lock").is_empty(),
        "nothing is sent"
    );

    // The approved proposal sends through email.send and records the send linkage.
    let (status, sent) = call(
        &running,
        "proposal.send",
        TOKEN,
        json!({"proposal_id": proposal_id, "to": "Buyer@Example.Test"}),
    )
    .await;
    assert_eq!(status, 201, "{sent}");
    let sent_out = output(&sent);
    assert_eq!(sent_out["to"], "buyer@example.test", "{sent_out}");
    assert_eq!(
        sent_out["subject"], "Proposal: Proposal — Acme",
        "{sent_out}"
    );
    assert_eq!(sent_out["proposal_id"], proposal_id.as_str(), "{sent_out}");
    let email_send_id = text(sent_out, "email_send_id");
    let email_uuid = Uuid::parse_str(&email_send_id).expect("email_send id");
    let email_row: (String, String, String, Value) = sqlx::query_as(
        "SELECT to_address, subject, body_text, metadata
           FROM email_send WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(email_uuid)
    .fetch_one(&pg.super_pool)
    .await
    .expect("read email_send row");
    assert_eq!(email_row.0, "buyer@example.test");
    assert_eq!(email_row.1, "Proposal: Proposal — Acme");
    assert!(email_row.2.contains("Governed proposal body"));
    assert_eq!(email_row.3["kind"], "sales_proposal", "{:?}", email_row.3);
    assert_eq!(
        email_row.3["entity_id"],
        proposal_id.as_str(),
        "{:?}",
        email_row.3
    );
    assert_eq!(
        email_row.3["approval_id"],
        approval_id.as_str(),
        "{:?}",
        email_row.3
    );
    let usage_rows: i64 = sqlx::query_scalar(
        "SELECT count(*)::bigint FROM usage_event
          WHERE tenant_id = $1 AND kind = 'email_send' AND subject = $2",
    )
    .bind(seeded.tenant_id)
    .bind(&email_send_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("count usage rows");
    assert_eq!(
        usage_rows, 1,
        "email.send records one usage_event for the send"
    );
    let calls = seen.lock().expect("stub lock").clone();
    assert_eq!(calls.len(), 1, "one Graph sendMail call");
    assert_eq!(calls[0].path, "/users/george@nonagentic.ai/sendMail");
    assert_eq!(calls[0].auth, "Bearer test-m365-token");
    assert_eq!(
        calls[0].body["message"]["subject"],
        "Proposal: Proposal — Acme"
    );
    let (status, fetched) = call(
        &running,
        "proposal.get",
        TOKEN,
        json!({"proposal_id": proposal_id}),
    )
    .await;
    assert_eq!(status, 200, "{fetched}");
    let fetched_out = output(&fetched);
    assert_eq!(
        fetched_out["sent_to"], "buyer@example.test",
        "{fetched_out}"
    );
    assert!(!fetched_out["sent_at"].is_null(), "{fetched_out}");
    assert_eq!(
        fetched_out["email_send_id"],
        email_send_id.as_str(),
        "{fetched_out}"
    );

    // A contract follows the same path: approved first, then suppression and send.
    let (status, contract) = call(
        &running,
        "contract.create",
        TOKEN,
        json!({
            "title": "Contract — Acme",
            "body": "# Contract\n\nTerms.",
            "proposal_id": proposal_id
        }),
    )
    .await;
    assert_eq!(status, 201, "{contract}");
    let contract_id = text(output(&contract), "id");
    let (status, refused) = call(
        &running,
        "contract.send",
        TOKEN,
        json!({"contract_id": contract_id, "to": "buyer@example.test"}),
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
    let contract_approval = text(output(&submitted), "approval_id");
    let (status, approved) = call(
        &running,
        "approvals.decide",
        support::REVIEWER,
        json!({
            "approval_id": contract_approval,
            "decision": "approve",
            "note": "approved"
        }),
    )
    .await;
    assert_eq!(status, 200, "{approved}");
    let (status, refused) = call(
        &running,
        "contract.send",
        TOKEN,
        json!({"contract_id": contract_id, "to": "Blocked@Example.Test"}),
    )
    .await;
    assert_eq!(status, 422, "{refused}");
    assert_eq!(
        output(&refused)["type"],
        "recipient_suppressed",
        "{refused}"
    );
    let (status, sent) = call(
        &running,
        "contract.send",
        TOKEN,
        json!({"contract_id": contract_id, "to": "Buyer@Example.Test"}),
    )
    .await;
    assert_eq!(status, 201, "{sent}");
    assert_eq!(output(&sent)["e_signature_claimed"], false, "{sent}");
    assert_eq!(output(&sent)["to"], "buyer@example.test", "{sent}");
    let emails: i64 =
        sqlx::query_scalar("SELECT count(*)::bigint FROM email_send WHERE tenant_id = $1")
            .bind(seeded.tenant_id)
            .fetch_one(&pg.super_pool)
            .await
            .expect("count email_send rows");
    assert_eq!(
        emails, 2,
        "one email_send row per successful proposal and contract send"
    );
}

/// @verify=WVE.3.3
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn wve_3_3_cross_tenant_reads_refused() {
    let pg = support::Pg::fresh().await;
    let a = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let b = support::seed(&pg, "dev-b", "bob", "Bob").await;
    let running = support::Running::start(&pg).await;

    let source_id = publish_governed_document(&running, "Claim evidence").await;
    let set_id = create_set(&running, "Conveyor strategy").await;
    let claim_id = add_claim(&running, &set_id, &source_id, "Tenant A claim").await;
    approve_claim(&running, &claim_id).await;
    let basis_doc_id = publish_governed_document(&running, "Tenant A pricing basis").await;
    let (status, basis) = call(
        &running,
        "pricing.basis_create",
        TOKEN,
        json!({"document_id": basis_doc_id}),
    )
    .await;
    assert_eq!(status, 201, "{basis}");
    let basis_id = text(output(&basis), "id");
    let (status, proposal) = call(
        &running,
        "proposal.create",
        TOKEN,
        json!({
            "title": "Tenant A proposal",
            "body": "# Proposal\n\nTenant A only.",
            "claim_ids": [claim_id],
            "lines": [{
                "description": "Licence",
                "quantity": 1,
                "unit_amount_cents": 100,
                "pricing_basis_id": basis_id
            }]
        }),
    )
    .await;
    assert_eq!(status, 201, "{proposal}");
    let proposal_id = text(output(&proposal), "id");
    let (status, contract) = call(
        &running,
        "contract.create",
        TOKEN,
        json!({"title": "Tenant A contract", "body": "# Contract\n\nTenant A only."}),
    )
    .await;
    assert_eq!(status, 201, "{contract}");
    let contract_id = text(output(&contract), "id");

    for (action, input) in [
        ("pricing.basis_get", json!({"basis_id": basis_id})),
        ("proposal.get", json!({"proposal_id": proposal_id})),
        ("contract.get", json!({"contract_id": contract_id})),
    ] {
        let (status, refused) = call(&running, action, B_TOKEN, input).await;
        assert_eq!(status, 404, "tenant B read of {action}: {refused}");
    }
    for (action, input) in [
        ("pricing.basis_list", json!({})),
        ("proposal.list", json!({})),
        ("contract.list", json!({})),
    ] {
        let (status, listed) = call(&running, action, B_TOKEN, input).await;
        assert_eq!(status, 200, "tenant B list of {action}: {listed}");
        assert_eq!(
            output(&listed)["items"].as_array().map(Vec::len),
            Some(0),
            "tenant B sees no rows from {action}: {listed}"
        );
    }
    // Tenant B cannot cite tenant A's claim, link tenant A's proposal or use tenant A's
    // governed document as a pricing basis.
    let (status, refused) = call(
        &running,
        "proposal.create",
        B_TOKEN,
        json!({
            "title": "B proposal",
            "body": "# B",
            "claim_ids": [claim_id]
        }),
    )
    .await;
    assert_eq!(status, 404, "{refused}");
    let (status, refused) = call(
        &running,
        "contract.create",
        B_TOKEN,
        json!({
            "title": "B contract",
            "body": "# B",
            "proposal_id": proposal_id
        }),
    )
    .await;
    assert_eq!(status, 404, "{refused}");
    let (status, refused) = call(
        &running,
        "pricing.basis_create",
        B_TOKEN,
        json!({"document_id": basis_doc_id}),
    )
    .await;
    assert_eq!(status, 404, "{refused}");

    // Row-level security: a scoped read in tenant B sees none of tenant A's rows.
    let mut tx_b = conveyor_store::begin_scoped_read_only(&pg.runtime, b.tenant)
        .await
        .expect("scoped read tx for tenant B");
    let visible_b: i64 = sqlx::query_scalar(
        "SELECT (SELECT count(*) FROM pricing_basis)
              + (SELECT count(*) FROM sales_proposal)
              + (SELECT count(*) FROM sales_proposal_claim)
              + (SELECT count(*) FROM sales_proposal_line)
              + (SELECT count(*) FROM sales_contract)",
    )
    .fetch_one(&mut *tx_b)
    .await
    .expect("count visible rows in tenant B");
    assert_eq!(
        visible_b, 0,
        "tenant B sees no tenant A pricing/proposal/contract rows under RLS"
    );
    let _ = tx_b.rollback().await;
    let mut tx_a = conveyor_store::begin_scoped_read_only(&pg.runtime, a.tenant)
        .await
        .expect("scoped read tx for tenant A");
    let visible_a: i64 = sqlx::query_scalar(
        "SELECT (SELECT count(*) FROM pricing_basis)
              + (SELECT count(*) FROM sales_proposal)
              + (SELECT count(*) FROM sales_proposal_claim)
              + (SELECT count(*) FROM sales_proposal_line)
              + (SELECT count(*) FROM sales_contract)",
    )
    .fetch_one(&mut *tx_a)
    .await
    .expect("count visible rows in tenant A");
    assert_eq!(
        visible_a, 5,
        "tenant A sees its basis, proposal, claim, line and contract rows"
    );
    let _ = tx_a.rollback().await;
}

/// Install a BEFORE UPDATE trigger on `table` that raises, simulating the outer transaction
/// failing after the nested `email.send` has already committed its own transaction.
async fn install_outer_failure_trigger(pg: &support::Pg, table: &str) {
    sqlx::query(
        "CREATE OR REPLACE FUNCTION conveyor_test_outer_failure() RETURNS trigger AS $$
         BEGIN
             RAISE EXCEPTION 'injected outer-transaction failure';
         END;
         $$ LANGUAGE plpgsql",
    )
    .execute(&pg.super_pool)
    .await
    .expect("create the outer-failure trigger function");
    let sql = format!(
        "CREATE TRIGGER conveyor_test_outer_failure_{table}
         BEFORE UPDATE ON {table}
         FOR EACH ROW EXECUTE FUNCTION conveyor_test_outer_failure()"
    );
    sqlx::query(sqlx::AssertSqlSafe(sql))
        .execute(&pg.super_pool)
        .await
        .expect("create the outer-failure trigger");
}

async fn remove_outer_failure_trigger(pg: &support::Pg, table: &str) {
    let sql = format!("DROP TRIGGER IF EXISTS conveyor_test_outer_failure_{table} ON {table}");
    sqlx::query(sqlx::AssertSqlSafe(sql))
        .execute(&pg.super_pool)
        .await
        .expect("drop the outer-failure trigger");
    sqlx::query("DROP FUNCTION IF EXISTS conveyor_test_outer_failure()")
        .execute(&pg.super_pool)
        .await
        .expect("drop the outer-failure trigger function");
}

/// @verify=WVE.3.3
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn wve_3_3_send_retry_replays_without_duplicate_or_missing_mark() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let (seen, base) = start_graph_stub().await;
    seed_sender(&pg, &seeded, &base, "george@nonagentic.ai", "nonagentic.ai").await;
    let running = support::Running::start(&pg).await;

    // Approve a proposal, then make its outer mark fail AFTER email.send commits.
    let (status, proposal) = call(
        &running,
        "proposal.create",
        TOKEN,
        json!({
            "title": "Proposal — Retry",
            "body": "# Proposal\n\nGoverned proposal body.",
        }),
    )
    .await;
    assert_eq!(status, 201, "{proposal}");
    let proposal_id = text(output(&proposal), "id");
    let (status, submitted) = call(
        &running,
        "proposal.submit",
        TOKEN,
        json!({"proposal_id": proposal_id}),
    )
    .await;
    assert_eq!(status, 201, "{submitted}");
    let proposal_approval = text(output(&submitted), "approval_id");
    let (status, approved) = call(
        &running,
        "approvals.decide",
        support::REVIEWER,
        json!({
            "approval_id": proposal_approval,
            "decision": "approve",
            "note": "approved"
        }),
    )
    .await;
    assert_eq!(status, 200, "{approved}");

    install_outer_failure_trigger(&pg, "sales_proposal").await;
    let proposal_send_input = json!({"proposal_id": proposal_id, "to": "Buyer@Example.Test"});
    let (status, failed) = call(
        &running,
        "proposal.send",
        TOKEN,
        proposal_send_input.clone(),
    )
    .await;
    assert_eq!(status, 500, "the injected outer failure surfaces: {failed}");
    remove_outer_failure_trigger(&pg, "sales_proposal").await;

    assert_eq!(
        seen.lock().expect("stub lock").len(),
        1,
        "the first attempt reached the transport once"
    );
    let sends: i64 =
        sqlx::query_scalar("SELECT count(*)::bigint FROM email_send WHERE tenant_id = $1")
            .bind(seeded.tenant_id)
            .fetch_one(&pg.super_pool)
            .await
            .expect("count email_send rows");
    assert_eq!(sends, 1, "the inner email.send committed its send row");
    let (has_sent_at, sent_to): (bool, Option<String>) = sqlx::query_as(
        "SELECT sent_at IS NOT NULL, sent_to
           FROM sales_proposal WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(Uuid::parse_str(&proposal_id).expect("proposal uuid"))
    .fetch_one(&pg.super_pool)
    .await
    .expect("read proposal after the failed outer tx");
    assert!(!has_sent_at, "the outer transaction rolled the mark back");
    assert_eq!(sent_to, None);

    // The retry replays the committed email.send outcome instead of sending a second mail.
    let (status, sent) = call(&running, "proposal.send", TOKEN, proposal_send_input).await;
    assert_eq!(status, 201, "{sent}");
    let sent_out = output(&sent);
    let email_send_id = text(sent_out, "email_send_id");
    assert_eq!(
        seen.lock().expect("stub lock").len(),
        1,
        "the retry replayed; no second Graph sendMail"
    );
    let sends: i64 =
        sqlx::query_scalar("SELECT count(*)::bigint FROM email_send WHERE tenant_id = $1")
            .bind(seeded.tenant_id)
            .fetch_one(&pg.super_pool)
            .await
            .expect("count email_send rows after retry");
    assert_eq!(sends, 1, "the retry wrote no second email_send row");
    let usage: i64 = sqlx::query_scalar(
        "SELECT count(*)::bigint FROM usage_event
          WHERE tenant_id = $1 AND kind = 'email_send'",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("count email usage events");
    assert_eq!(usage, 1, "the retry metered no second send");
    let (has_sent_at, sent_to, linked): (bool, Option<String>, Option<String>) = sqlx::query_as(
        "SELECT sent_at IS NOT NULL, sent_to, email_send_id::text
           FROM sales_proposal WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(Uuid::parse_str(&proposal_id).expect("proposal uuid"))
    .fetch_one(&pg.super_pool)
    .await
    .expect("read proposal after retry");
    assert!(has_sent_at, "the retry marked the proposal sent");
    assert_eq!(sent_to.as_deref(), Some("buyer@example.test"));
    assert_eq!(
        linked.as_deref(),
        Some(email_send_id.as_str()),
        "the proposal links the replayed email_send row"
    );

    // The contract path shares the same helper and the same guarantee.
    let (status, contract) = call(
        &running,
        "contract.create",
        TOKEN,
        json!({
            "title": "Contract — Retry",
            "body": "# Contract\n\nTerms.",
        }),
    )
    .await;
    assert_eq!(status, 201, "{contract}");
    let contract_id = text(output(&contract), "id");
    let (status, submitted) = call(
        &running,
        "contract.submit",
        TOKEN,
        json!({"contract_id": contract_id}),
    )
    .await;
    assert_eq!(status, 201, "{submitted}");
    let contract_approval = text(output(&submitted), "approval_id");
    let (status, approved) = call(
        &running,
        "approvals.decide",
        support::REVIEWER,
        json!({
            "approval_id": contract_approval,
            "decision": "approve",
            "note": "approved"
        }),
    )
    .await;
    assert_eq!(status, 200, "{approved}");

    install_outer_failure_trigger(&pg, "sales_contract").await;
    let contract_send_input = json!({"contract_id": contract_id, "to": "Buyer@Example.Test"});
    let (status, failed) = call(
        &running,
        "contract.send",
        TOKEN,
        contract_send_input.clone(),
    )
    .await;
    assert_eq!(
        status, 500,
        "the injected contract outer failure surfaces: {failed}"
    );
    remove_outer_failure_trigger(&pg, "sales_contract").await;
    assert_eq!(
        seen.lock().expect("stub lock").len(),
        2,
        "the first contract attempt reached the transport once"
    );

    let (status, sent) = call(&running, "contract.send", TOKEN, contract_send_input).await;
    assert_eq!(status, 201, "{sent}");
    let contract_email_send_id = text(output(&sent), "email_send_id");
    assert_eq!(
        seen.lock().expect("stub lock").len(),
        2,
        "the contract retry replayed; no second Graph sendMail"
    );
    let emails: i64 =
        sqlx::query_scalar("SELECT count(*)::bigint FROM email_send WHERE tenant_id = $1")
            .bind(seeded.tenant_id)
            .fetch_one(&pg.super_pool)
            .await
            .expect("count email_send rows after contract retry");
    assert_eq!(
        emails, 2,
        "one email_send row for the proposal and one for the contract"
    );
    let (has_sent_at, sent_to, linked): (bool, Option<String>, Option<String>) = sqlx::query_as(
        "SELECT sent_at IS NOT NULL, sent_to, email_send_id::text
           FROM sales_contract WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(Uuid::parse_str(&contract_id).expect("contract uuid"))
    .fetch_one(&pg.super_pool)
    .await
    .expect("read contract after retry");
    assert!(has_sent_at, "the retry marked the contract sent");
    assert_eq!(sent_to.as_deref(), Some("buyer@example.test"));
    assert_eq!(
        linked.as_deref(),
        Some(contract_email_send_id.as_str()),
        "the contract links the replayed email_send row"
    );
}
