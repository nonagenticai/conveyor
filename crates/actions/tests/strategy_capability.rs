//! M8 — the strategy + brand capability (#2779 P3).
//!
//! A strategy set carries positioning, ICP, personas and messaging as a governed conveyor
//! document; every claim cites an active, published tenant document and is approved by a person
//! before it can be used or published; the brand identity is grounded in brand facts with their
//! provenance and approved by a person.

use crate::support;

use conveyor_actions::{ActionError, Authority, InvokeRequest, invoke, registry};
use conveyor_auth::Role;
use conveyor_domain::TenantId;
use conveyor_store as store;
use serde_json::{Value, json};
use uuid::Uuid;

const TOKEN: &str = "dev:alice";

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

async fn create_set(running: &support::Running, token: &str, subject: &str, title: &str) -> Value {
    let (status, body) = running
        .invoke(
            "strategy.set_create",
            token,
            json!({"subject": subject, "title": title}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "strategy.set_create: {body}");
    output(&body).clone()
}

async fn compose_draft(running: &support::Running, title: &str) -> String {
    let (status, body) = running
        .invoke(
            "documents.compose",
            TOKEN,
            json!({"title": title, "body": format!("# {title}\n\nA governed page.\n")}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "documents.compose: {body}");
    output(&body)["id"]
        .as_str()
        .expect("the composed document id")
        .to_owned()
}

/// Compose, approve and publish a source page through the real document actions.
async fn publish_source(running: &support::Running, title: &str) -> String {
    let (status, body) = running
        .invoke(
            "documents.compose",
            TOKEN,
            json!({"title": title, "body": format!("# {title}\n\nPublished evidence.\n")}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "compose source page: {body}");
    let out = output(&body);
    let id = out["id"].as_str().expect("source document id").to_owned();
    let version = out["version"].as_i64().expect("source document version");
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
    assert_eq!(status, 200, "publish source page: {published}");
    id
}

async fn request_gate(running: &support::Running, gate: &str, target: String) -> Uuid {
    let (status, body) = running
        .invoke(
            "approvals.request",
            TOKEN,
            json!({
                "gate": gate,
                "kind": "gate",
                "description": format!("Approve {gate}"),
                "target": target,
            }),
            None,
            None,
            None,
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

async fn decide_as_person(running: &support::Running, approval_id: Uuid) {
    let (status, body) = running
        .invoke(
            "approvals.decide",
            support::REVIEWER,
            json!({"approval_id": approval_id, "decision": "approve"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "approvals.decide: {body}");
}

async fn decide_as_agent(
    pg: &support::Pg,
    tenant: TenantId,
    actor_id: Uuid,
    approval_id: Uuid,
) -> ActionError {
    invoke(
        &pg.runtime,
        registry(),
        tenant,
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
            request_id: Some("rid-strategy-agent".to_owned()),
            trace_id: Some("trace-strategy-agent".to_owned()),
            depth: 0,
            app_key: "conveyor-test".to_owned(),
            usage: None::<conveyor_actions::UsageContext>,
        },
    )
    .await
    .expect_err("an agent cannot decide a strategy gate")
}

/// @verify=M8-SET
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn strategy_set_carries_elements() {
    let pg = support::Pg::fresh().await;
    let _seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    let positioning = json!({"statement": "Conveyor governs the work, not the toil"});
    let icp = json!({"segment": "owner-led product companies"});
    let personas = json!([{"name": "Owner", "goal": "ship governed work"}]);
    let messaging = json!({"headline": "Governed delivery"});
    let (status, created) = running
        .invoke(
            "strategy.set_create",
            TOKEN,
            json!({
                "subject": "conveyor",
                "title": "Conveyor strategy",
                "positioning": positioning,
                "icp": icp,
                "personas": personas,
                "messaging": messaging,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "strategy.set_create: {created}");
    let out = output(&created);
    let set_id = out["id"].as_str().expect("strategy set id").to_owned();
    let document_id = out["document_id"].as_str().expect("document id").to_owned();
    assert_eq!(out["subject"], json!("conveyor"));
    assert_eq!(out["title"], json!("Conveyor strategy"));
    assert_eq!(out["positioning"], positioning);
    assert_eq!(out["icp"], icp);
    assert_eq!(out["personas"], personas);
    assert_eq!(out["messaging"], messaging);
    assert_eq!(out["claims"], json!([]));
    assert!(out["brand_identity"].is_null(), "{out}");
    assert_eq!(out["version"], json!(1));

    // The governed document exists and is readable through documents.get.
    let (status, document) = running
        .invoke(
            "documents.get",
            TOKEN,
            json!({"id": document_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "documents.get: {document}");
    assert_eq!(output(&document)["id"], json!(document_id));
    assert_eq!(
        output(&document)["meta"]["strategy_set_id"],
        json!(set_id),
        "{document}"
    );

    // Reading the set back returns the same elements.
    let (status, read) = running
        .invoke(
            "strategy.set_get",
            TOKEN,
            json!({"strategy_set_id": set_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "strategy.set_get: {read}");
    let read_out = output(&read);
    assert_eq!(read_out["id"], json!(set_id));
    assert_eq!(read_out["positioning"], positioning);
    assert_eq!(read_out["icp"], icp);
    assert_eq!(read_out["personas"], personas);
    assert_eq!(read_out["messaging"], messaging);
    assert_eq!(read_out["document_id"], json!(document_id));
    assert!(read_out["document_version"].as_i64().unwrap_or(0) >= 1);
    assert_eq!(read_out["claims"], json!([]));
    assert!(read_out["brand_identity"].is_null(), "{read_out}");

    // A provisioned tenant resolves every registered strategy.* action to the marketing
    // capability (not ungoverned).
    let provisioned = store::provisioning::provision(
        &pg.runtime,
        &store::provisioning::TenantProvision {
            slug: "merqi",
            name: "Merqi",
            site_slug: "merqi",
            admin_email: "merqi-admin@example.test",
            admin_name: "Merqi Admin",
            tenant_id: None,
            licence_token: None,
            request_id: Some("test.provision"),
        },
        "conveyor",
    )
    .await
    .expect("provision the tenant");
    let tenant = TenantId::from_uuid(provisioned.tenant_id).expect("a non-nil tenant id");
    let strategy_actions: Vec<String> = registry()
        .iter()
        .filter(|spec| spec.name.starts_with("strategy."))
        .map(|spec| spec.name.as_ref().to_owned())
        .collect();
    assert_eq!(
        strategy_actions.len(),
        11,
        "eleven strategy actions are registered (8 + the 3 research consumer actions, #3423)"
    );
    let mut tx = store::begin_scoped(&pg.runtime, tenant)
        .await
        .expect("scoped transaction");
    for action in &strategy_actions {
        let resolved = store::capability::resolve_action_tx(&mut tx, tenant, action)
            .await
            .expect("resolve_action_tx");
        let (_id, code, _pattern) =
            resolved.unwrap_or_else(|| panic!("{action} resolves to no capability"));
        assert_eq!(
            code, "marketing",
            "{action} must resolve to the marketing capability"
        );
    }
    tx.rollback().await.expect("roll back the read");
}

/// @verify=M8-CLAIM-EVIDENCE
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn claim_requires_cited_source() {
    let pg = support::Pg::fresh().await;
    let _seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;
    let set = create_set(&running, TOKEN, "conveyor", "Conveyor strategy").await;
    let set_id = set["id"].as_str().expect("set id").to_owned();

    // No source at all: 422 naming the missing source.
    let (status, refused) = running
        .invoke(
            "strategy.claim_add",
            TOKEN,
            json!({"strategy_set_id": set_id, "text": "Customers value speed"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{refused}");
    assert_eq!(refused["errors"][0]["field"], "source_id", "{refused}");
    assert_eq!(refused["errors"][0]["code"], "source_missing", "{refused}");

    // A draft (unpublished) document is not an approved source.
    let draft_id = compose_draft(&running, "Draft evidence").await;
    let (status, refused) = running
        .invoke(
            "strategy.claim_add",
            TOKEN,
            json!({
                "strategy_set_id": set_id,
                "text": "Customers value speed",
                "source_id": draft_id,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{refused}");
    assert_eq!(
        refused["errors"][0]["code"], "source_unapproved",
        "{refused}"
    );
    assert!(
        refused["errors"][0]["detail"]
            .as_str()
            .unwrap_or_default()
            .contains(&draft_id),
        "the refusal names the unapproved source id: {refused}"
    );

    // An approved and published document resolves as the claim's source.
    let source_id = publish_source(&running, "Approved evidence").await;
    let (status, created) = running
        .invoke(
            "strategy.claim_add",
            TOKEN,
            json!({
                "strategy_set_id": set_id,
                "text": "Customers value speed",
                "source_id": source_id,
                "source_ref": "section 1",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "strategy.claim_add: {created}");
    let out = output(&created);
    assert_eq!(out["status"], json!("draft"));
    assert_eq!(out["version"], json!(1));
    assert_eq!(out["source_ref"], json!("section 1"));
    assert_eq!(out["source"]["document_id"], json!(source_id));
    assert_eq!(out["source"]["title"], json!("Approved evidence"));
    assert!(
        !out["source"]["published_at"].is_null(),
        "the source resolves its publication instant: {out}"
    );
    assert!(
        out["source"]["content_hash"]
            .as_str()
            .is_some_and(|hash| !hash.is_empty()),
        "{out}"
    );
}

/// @verify=M8-CLAIM-APPROVAL
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn claim_person_approval_gates_use() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;
    let reviewer = support::reviewer_id(&pg).await;
    let source_id = publish_source(&running, "Claim evidence").await;

    let set = create_set(&running, TOKEN, "conveyor", "Conveyor strategy").await;
    let set_id = set["id"].as_str().expect("set id").to_owned();
    let set_doc_id = set["document_id"]
        .as_str()
        .expect("set document id")
        .to_owned();
    let set_doc_version = set["document_version"]
        .as_i64()
        .expect("set document version");

    let (status, created) = running
        .invoke(
            "strategy.claim_add",
            TOKEN,
            json!({
                "strategy_set_id": set_id,
                "text": "Customers value speed",
                "source_id": source_id,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "strategy.claim_add: {created}");
    let claim_id = output(&created)["id"]
        .as_str()
        .expect("claim id")
        .to_owned();

    // An unapproved claim cannot be used.
    let (status, refused) = running
        .invoke(
            "strategy.claim_use",
            TOKEN,
            json!({"claim_id": claim_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(refused["type"], "claim_unapproved", "{refused}");
    assert!(
        refused["detail"]
            .as_str()
            .unwrap_or_default()
            .contains(&claim_id),
        "the refusal names the claim: {refused}"
    );

    // Publishing the strategy set's document is refused while the claim is unapproved, even
    // when the document's own publish gate is approved.
    support::approve_publish(&running, TOKEN, &set_doc_id).await;
    let (status, refused) = running
        .invoke(
            "documents.publish",
            TOKEN,
            json!({"id": set_doc_id, "publish": true}),
            Some(&format!("\"{set_doc_version}\"")),
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(refused["type"], "claim_unapproved", "{refused}");
    assert!(
        refused["detail"]
            .as_str()
            .unwrap_or_default()
            .contains(&claim_id),
        "the refusal names the claim: {refused}"
    );

    // A person's approval records the approver, the version and the timestamp.
    let approval_id = request_gate(
        &running,
        "strategy.claim.approve",
        format!("strategy_claim/{claim_id}"),
    )
    .await;
    decide_as_person(&running, approval_id).await;
    let (status, used) = running
        .invoke(
            "strategy.claim_use",
            TOKEN,
            json!({"claim_id": claim_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "strategy.claim_use: {used}");
    let used_out = output(&used);
    assert_eq!(used_out["status"], json!("approved"));
    assert_eq!(used_out["approval_id"], json!(approval_id.to_string()));
    assert_eq!(used_out["approved_by"], json!(reviewer.to_string()));
    assert_eq!(used_out["approved_version"], json!(1));
    assert!(!used_out["approved_at"].is_null(), "{used_out}");

    // An agent cannot self-approve a claim: 403 human_only_gate and no decision row.
    let (status, created) = running
        .invoke(
            "strategy.claim_add",
            TOKEN,
            json!({
                "strategy_set_id": set_id,
                "text": "A second claim",
                "source_id": source_id,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "second strategy.claim_add: {created}");
    let claim_two = output(&created)["id"]
        .as_str()
        .expect("second claim id")
        .to_owned();
    let approval_two = request_gate(
        &running,
        "strategy.claim.approve",
        format!("strategy_claim/{claim_two}"),
    )
    .await;
    let refused = decide_as_agent(&pg, seeded.tenant, reviewer, approval_two).await;
    assert_eq!(refused.status, 403, "{}", refused.detail);
    assert_eq!(refused.code, "human_only_gate", "{}", refused.detail);
    let decisions: i64 = sqlx::query_scalar(
        "SELECT count(*)::bigint FROM approval_decision WHERE tenant_id = $1 AND approval_id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(approval_two)
    .fetch_one(&pg.super_pool)
    .await
    .expect("count the decision rows");
    assert_eq!(decisions, 0, "a refused agent decision writes no row");
}

/// @verify=M8-BRAND-IDENTITY
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn brand_identity_grounded_and_approved() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;
    let reviewer = support::reviewer_id(&pg).await;
    let set = create_set(&running, TOKEN, "conveyor", "Conveyor strategy").await;
    let set_id = set["id"].as_str().expect("set id").to_owned();
    let page_id = compose_draft(&running, "Conveyor home page").await;

    let brand_facts = json!({
        "palette": ["#0b3d2e", "#f4f1e8"],
        "typography": ["Inter"],
        "voice": {
            "required_terms": ["evidence"],
            "forbidden_terms": ["hype"]
        }
    });
    let (status, created) = running
        .invoke(
            "strategy.brand_identity_set",
            TOKEN,
            json!({
                "strategy_set_id": set_id,
                "name": "Conveyor",
                "voice": {"tone": "direct"},
                "visuals": {"logo": "conveyor-mark"},
                "narrative": "Governed delivery for owner-led product companies.",
                "perceived_value_index": {"candidate": true, "score": 0.72},
                "brand_facts": brand_facts,
                "brand_facts_provenance": {
                    "source": "analyse.brand",
                    "document_id": page_id,
                    "note": "extracted from the home page"
                }
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "strategy.brand_identity_set: {created}");
    let out = output(&created);
    let identity_id = out["id"].as_str().expect("identity id").to_owned();
    let identity_doc_id = out["document_id"]
        .as_str()
        .expect("identity document id")
        .to_owned();
    assert_eq!(out["brand_facts"], brand_facts, "{out}");
    assert_eq!(out["provenance"]["source"], json!("analyse.brand"));
    assert_eq!(out["provenance"]["document_id"], json!(page_id));
    assert_eq!(
        out["provenance"]["note"],
        json!("extracted from the home page")
    );
    assert_eq!(
        out["provenance"]["recorded_by"],
        json!(seeded.user_id.to_string()),
        "{out}"
    );
    assert!(!out["provenance"]["recorded_at"].is_null(), "{out}");
    assert_eq!(out["status"], json!("draft"));
    assert_eq!(out["version"], json!(1));
    assert_eq!(out["name"], json!("Conveyor"));
    assert_eq!(out["perceived_value_index"]["candidate"], json!(true));

    // The identity document's meta carries the brand facts.
    let (status, document) = running
        .invoke(
            "documents.get",
            TOKEN,
            json!({"id": identity_doc_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "documents.get identity: {document}");
    assert_eq!(
        output(&document)["meta"]["brand_facts"],
        brand_facts,
        "{document}"
    );

    let facts_rows: i64 = sqlx::query_scalar(
        "SELECT count(*)::bigint FROM strategy_brand_fact WHERE tenant_id = $1 AND strategy_set_id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(Uuid::parse_str(&set_id).expect("set uuid"))
    .fetch_one(&pg.super_pool)
    .await
    .expect("count brand fact rows");
    assert_eq!(facts_rows, 1, "one append-only brand fact row");

    // An agent cannot self-approve the identity.
    let approval_id = request_gate(
        &running,
        "strategy.brand_identity.approve",
        format!("strategy_brand_identity/{identity_id}"),
    )
    .await;
    let refused = decide_as_agent(&pg, seeded.tenant, reviewer, approval_id).await;
    assert_eq!(refused.status, 403, "{}", refused.detail);
    assert_eq!(refused.code, "human_only_gate", "{}", refused.detail);

    // A person approves the identity.
    decide_as_person(&running, approval_id).await;
    let (status, read) = running
        .invoke(
            "strategy.set_get",
            TOKEN,
            json!({"strategy_set_id": set_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "strategy.set_get: {read}");
    let identity = &output(&read)["brand_identity"];
    assert_eq!(identity["status"], json!("approved"), "{read}");
    assert_eq!(identity["approved_by"], json!(reviewer.to_string()));
    assert_eq!(identity["approved_version"], json!(1));
    assert!(!identity["approved_at"].is_null(), "{identity}");

    // Updating the identity resets it to draft, bumps the version and clears the approval.
    let (status, updated) = running
        .invoke(
            "strategy.brand_identity_set",
            TOKEN,
            json!({
                "strategy_set_id": set_id,
                "name": "Conveyor updated",
                "voice": {"tone": "direct"},
                "visuals": {"logo": "conveyor-mark"},
                "narrative": "Updated narrative.",
                "perceived_value_index": {"candidate": true, "score": 0.8},
                "brand_facts": brand_facts,
                "brand_facts_provenance": {"source": "caller", "note": "recorded by the caller"}
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "strategy.brand_identity_set update: {updated}");
    let updated_out = output(&updated);
    assert_eq!(updated_out["status"], json!("draft"));
    assert_eq!(updated_out["version"], json!(2));
    assert!(
        updated_out["approval_id"].is_null(),
        "an update clears the approval: {updated_out}"
    );
    assert!(updated_out["approved_by"].is_null(), "{updated_out}");
    assert_eq!(updated_out["provenance"]["source"], json!("caller"));
}

/// @verify=M8-TENANT
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn strategy_tenant_isolation() {
    let pg = support::Pg::fresh().await;
    let seeded_a = support::seed(&pg, "conveyor", "alice", "Alice").await;
    let seeded_c = support::seed(&pg, "commonpractice", "carol", "Carol").await;
    let running = support::Running::start(&pg).await;

    let set_a = create_set(&running, "dev:alice", "conveyor", "Conveyor strategy").await;
    let set_c = create_set(
        &running,
        "dev:carol",
        "commonpractice",
        "Common Practice strategy",
    )
    .await;
    let set_a_id = set_a["id"].as_str().expect("conveyor set id").to_owned();
    let set_c_id = set_c["id"]
        .as_str()
        .expect("commonpractice set id")
        .to_owned();
    let doc_c_id = set_c["document_id"]
        .as_str()
        .expect("commonpractice set document id")
        .to_owned();

    // Tenant A cannot read tenant C's strategy set.
    let (status, refused) = running
        .invoke(
            "strategy.set_get",
            "dev:alice",
            json!({"strategy_set_id": set_c_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 404, "cross-tenant set read: {refused}");

    // Tenant A cannot read tenant C's governed document either.
    let (status, refused) = running
        .invoke(
            "documents.get",
            "dev:alice",
            json!({"id": doc_c_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 404, "cross-tenant document read: {refused}");

    // Tenant A reads its own set.
    let (status, own) = running
        .invoke(
            "strategy.set_get",
            "dev:alice",
            json!({"strategy_set_id": set_a_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "own set read: {own}");
    assert_eq!(output(&own)["subject"], json!("conveyor"));

    // Both rows exist: RLS is isolation, not absence.
    let rows: i64 =
        sqlx::query_scalar("SELECT count(*)::bigint FROM strategy_set WHERE tenant_id IN ($1, $2)")
            .bind(seeded_a.tenant_id)
            .bind(seeded_c.tenant_id)
            .fetch_one(&pg.super_pool)
            .await
            .expect("count strategy sets as superuser");
    assert_eq!(rows, 2, "both tenants' strategy sets exist");
}

/// Seed one research claim row directly (the R3 acceptance gate itself is covered by the store
/// tests); an accepted claim carries the acceptance columns its CHECK requires.
async fn seed_research_claim(
    pg: &support::Pg,
    seeded: &support::Seeded,
    statement: &str,
    accepted: bool,
    hash: &str,
) -> Uuid {
    if accepted {
        let approval_id: Uuid = sqlx::query_scalar(
            "INSERT INTO approval (tenant_id, gate, kind, status)
             VALUES ($1, 'research.claim.accept', 'gate', 'pending') RETURNING id",
        )
        .bind(seeded.tenant_id)
        .fetch_one(&pg.super_pool)
        .await
        .expect("seed approval");
        sqlx::query_scalar(
            "INSERT INTO research_claim
                 (tenant_id, kind, statement, assertion_basis, basis_text, content_hash,
                  state, accepted_by, accepted_at, approval_id)
             VALUES ($1, 'finding', $2, 'expert_assertion', 'expert basis', $3,
                     'accepted', $4, now(), $5)
             RETURNING id",
        )
        .bind(seeded.tenant_id)
        .bind(statement)
        .bind(hash)
        .bind(seeded.user_id)
        .bind(approval_id)
        .fetch_one(&pg.super_pool)
        .await
        .expect("seed accepted research claim")
    } else {
        sqlx::query_scalar(
            "INSERT INTO research_claim
                 (tenant_id, kind, statement, assertion_basis, basis_text, content_hash, state)
             VALUES ($1, 'finding', $2, 'expert_assertion', 'expert basis', $3, 'proposed')
             RETURNING id",
        )
        .bind(seeded.tenant_id)
        .bind(statement)
        .bind(hash)
        .fetch_one(&pg.super_pool)
        .await
        .expect("seed proposed research claim")
    }
}

/// @verify=R9.3 — a strategy claim citing an unaccepted research claim is refused with
/// `409 research_claim_not_accepted` and writes no strategy claim; citing an accepted research
/// claim succeeds and every claim read returns it.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn strategy_claim_cites_only_accepted_research_claims() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;
    let source_id = publish_source(&running, "Research-backed evidence").await;
    let set = create_set(&running, TOKEN, "conveyor", "Conveyor strategy").await;
    let set_id = set["id"].as_str().expect("set id").to_owned();

    let proposed_id =
        seed_research_claim(&pg, &seeded, "Proposed finding.", false, &"71".repeat(32)).await;
    let accepted_id =
        seed_research_claim(&pg, &seeded, "Accepted finding.", true, &"72".repeat(32)).await;
    let second_accepted_id = seed_research_claim(
        &pg,
        &seeded,
        "Second accepted finding.",
        true,
        &"73".repeat(32),
    )
    .await;

    // Citing an unaccepted research claim on claim_add is refused and writes no claim.
    let (status, refused) = running
        .invoke(
            "strategy.claim_add",
            TOKEN,
            json!({
                "strategy_set_id": set_id,
                "text": "Customers value governed speed",
                "source_id": source_id,
                "research_claims": [{"claim_id": proposed_id}],
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(refused["type"], "research_claim_not_accepted", "{refused}");
    let (status, read) = running
        .invoke(
            "strategy.set_get",
            TOKEN,
            json!({"strategy_set_id": set_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "strategy.set_get: {read}");
    assert_eq!(
        output(&read)["claims"],
        json!([]),
        "a refused research citation writes no strategy claim"
    );

    // Citing an accepted research claim succeeds and returns the citation on the claim.
    let (status, created) = running
        .invoke(
            "strategy.claim_add",
            TOKEN,
            json!({
                "strategy_set_id": set_id,
                "text": "Customers value governed speed",
                "source_id": source_id,
                "research_claims": [{"claim_id": accepted_id, "relation": "supports"}],
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "strategy.claim_add: {created}");
    let out = output(&created);
    let claim_id = out["id"].as_str().expect("claim id").to_owned();
    assert_eq!(out["research"].as_array().map(Vec::len), Some(1), "{out}");
    assert_eq!(out["research"][0]["research_claim_id"], json!(accepted_id));
    assert_eq!(out["research"][0]["statement"], json!("Accepted finding."));
    assert_eq!(out["research"][0]["kind"], json!("finding"));
    assert_eq!(out["research"][0]["state"], json!("accepted"));
    assert_eq!(out["research"][0]["relation"], json!("supports"));

    // The claim_research read returns the same citation.
    let (status, listed) = running
        .invoke(
            "strategy.claim_research",
            TOKEN,
            json!({"claim_id": claim_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "strategy.claim_research: {listed}");
    let listed_out = output(&listed);
    assert_eq!(listed_out["research"].as_array().map(Vec::len), Some(1));
    assert_eq!(
        listed_out["research"][0]["research_claim_id"],
        json!(accepted_id)
    );

    // claim_cite_research appends a further accepted citation to the draft claim.
    let (status, cited) = running
        .invoke(
            "strategy.claim_cite_research",
            TOKEN,
            json!({
                "claim_id": claim_id,
                "research_claims": [{"claim_id": second_accepted_id, "relation": "context"}],
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "strategy.claim_cite_research: {cited}");
    let cited_out = output(&cited);
    assert_eq!(cited_out["research"].as_array().map(Vec::len), Some(2));
    assert!(
        cited_out["research"]
            .as_array()
            .expect("research list")
            .iter()
            .any(
                |cite| cite["research_claim_id"] == json!(second_accepted_id)
                    && cite["relation"] == json!("context")
            )
    );

    // claim_cite_research refuses an unaccepted research claim with the typed 409.
    let (status, refused) = running
        .invoke(
            "strategy.claim_cite_research",
            TOKEN,
            json!({
                "claim_id": claim_id,
                "research_claims": [{"claim_id": proposed_id}],
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(refused["type"], "research_claim_not_accepted", "{refused}");

    // An evidence id not linked to the cited claim is a 422 refusal.
    let stray_evidence = Uuid::now_v7();
    let (status, refused) = running
        .invoke(
            "strategy.claim_cite_research",
            TOKEN,
            json!({
                "claim_id": claim_id,
                "research_claims": [{
                    "claim_id": accepted_id,
                    "evidence_id": stray_evidence,
                }],
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{refused}");
    assert_eq!(
        refused["errors"][0]["code"], "evidence_not_linked",
        "{refused}"
    );

    // The authenticated claim set read carries the citations too.
    let (status, read) = running
        .invoke(
            "strategy.set_get",
            TOKEN,
            json!({"strategy_set_id": set_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "strategy.set_get: {read}");
    assert_eq!(
        output(&read)["claims"][0]["research"]
            .as_array()
            .map(Vec::len),
        Some(2)
    );
}

/// @verify=R14.1 — `strategy.claim_by_research` lists every strategy claim citing a research
/// claim with its approval state, filters by evidence id and answers empty for an unknown claim.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn strategy_claim_by_research_lists_consumers_with_approval() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;
    let source_id = publish_source(&running, "Research-backed evidence").await;
    let set = create_set(&running, TOKEN, "conveyor", "Conveyor strategy").await;
    let set_id = set["id"].as_str().expect("set id").to_owned();
    let accepted_id =
        seed_research_claim(&pg, &seeded, "Accepted finding.", true, &"74".repeat(32)).await;

    let (status, first) = running
        .invoke(
            "strategy.claim_add",
            TOKEN,
            json!({
                "strategy_set_id": set_id,
                "text": "Customers value governed speed",
                "source_id": source_id,
                "research_claims": [{"claim_id": accepted_id, "relation": "supports"}],
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "strategy.claim_add: {first}");
    let first_id = output(&first)["id"].as_str().expect("claim id").to_owned();
    let (status, second) = running
        .invoke(
            "strategy.claim_add",
            TOKEN,
            json!({
                "strategy_set_id": set_id,
                "text": "Governed speed wins the enterprise",
                "source_id": source_id,
                "research_claims": [{"claim_id": accepted_id, "relation": "context"}],
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "second strategy.claim_add: {second}");

    let (status, listed) = running
        .invoke(
            "strategy.claim_by_research",
            TOKEN,
            json!({"claim_id": accepted_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "strategy.claim_by_research: {listed}");
    let out = output(&listed);
    let claims = out["claims"].as_array().expect("claims");
    assert_eq!(claims.len(), 2, "both citing claims are listed: {out}");
    for claim in claims {
        assert_eq!(claim["research_claim_id"], json!(accepted_id));
        assert_eq!(claim["research_claim_state"], json!("accepted"));
        assert_eq!(claim["status"], json!("draft"));
        assert!(claim["approval_id"].is_null());
        assert_eq!(claim["subject"], json!("conveyor"));
        assert_eq!(claim["set_title"], json!("Conveyor strategy"));
    }
    assert!(claims.iter().any(|claim| claim["id"] == json!(first_id)));

    let (status, filtered) = running
        .invoke(
            "strategy.claim_by_research",
            TOKEN,
            json!({"claim_id": accepted_id, "evidence_id": Uuid::now_v7()}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "evidence-filtered lookup: {filtered}");
    assert_eq!(
        output(&filtered)["claims"].as_array().map(Vec::len),
        Some(0)
    );

    let (status, unknown) = running
        .invoke(
            "strategy.claim_by_research",
            TOKEN,
            json!({"claim_id": Uuid::now_v7()}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "unknown claim lookup: {unknown}");
    assert_eq!(output(&unknown)["claims"].as_array().map(Vec::len), Some(0));
}

/// @verify=R15.4 — `strategy.brand_fact_cite_research` cites accepted research claims from a
/// recorded brand-fact row (an unaccepted claim is refused with `409 research_claim_not_accepted`
/// and nothing is written); `strategy.brand_fact_research` lists the citations; a repeat cite is
/// idempotent and an unknown brand fact is `404`.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn brand_fact_cites_accepted_research_claims() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;
    let set = create_set(&running, TOKEN, "conveyor", "Conveyor strategy").await;
    let set_id = set["id"].as_str().expect("set id").to_owned();
    let brand_facts = json!({
        "palette": ["#0b3d2e", "#f4f1e8"],
        "typography": ["Inter"],
        "voice": {"required_terms": ["evidence"], "forbidden_terms": ["hype"]}
    });
    let (status, identity) = running
        .invoke(
            "strategy.brand_identity_set",
            TOKEN,
            json!({
                "strategy_set_id": set_id,
                "name": "Conveyor",
                "voice": {"tone": "direct"},
                "visuals": {"logo": "conveyor-mark"},
                "narrative": "Governed delivery for owner-led product companies.",
                "perceived_value_index": {"candidate": true, "score": 0.72},
                "brand_facts": brand_facts,
                "brand_facts_provenance": {"source": "caller", "note": "recorded by the caller"}
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "strategy.brand_identity_set: {identity}");
    let brand_fact_id = output(&identity)["brand_fact_id"].clone();
    let accepted_id = seed_research_claim(
        &pg,
        &seeded,
        "Accepted brand finding.",
        true,
        &"75".repeat(32),
    )
    .await;
    let proposed_id = seed_research_claim(
        &pg,
        &seeded,
        "Proposed brand finding.",
        false,
        &"76".repeat(32),
    )
    .await;

    // An unaccepted claim is refused and nothing is written.
    let (status, body) = running
        .invoke(
            "strategy.brand_fact_cite_research",
            TOKEN,
            json!({
                "brand_fact_id": brand_fact_id,
                "research_claims": [{"claim_id": proposed_id, "relation": "supports"}]
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "an unaccepted claim is refused: {body}");
    assert_eq!(body["type"], "research_claim_not_accepted", "{body}");
    let (status, listed) = running
        .invoke(
            "strategy.brand_fact_research",
            TOKEN,
            json!({"brand_fact_id": brand_fact_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "brand fact research list: {listed}");
    assert!(
        output(&listed)["cites"]
            .as_array()
            .expect("cites")
            .is_empty(),
        "nothing was written for the refused cite: {listed}"
    );

    // An accepted claim is cited, and a repeat cite is idempotent.
    let (status, body) = running
        .invoke(
            "strategy.brand_fact_cite_research",
            TOKEN,
            json!({
                "brand_fact_id": brand_fact_id,
                "research_claims": [{"claim_id": accepted_id, "relation": "supports"}]
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "an accepted claim is cited: {body}");
    let cites = output(&body)["cites"].as_array().expect("cites");
    assert_eq!(cites.len(), 1);
    assert_eq!(cites[0]["research_claim_id"], json!(accepted_id));
    assert_eq!(cites[0]["state"], "accepted");
    assert_eq!(cites[0]["relation"], "supports");
    let (status, body) = running
        .invoke(
            "strategy.brand_fact_cite_research",
            TOKEN,
            json!({
                "brand_fact_id": brand_fact_id,
                "research_claims": [{"claim_id": accepted_id, "relation": "supports"}]
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "a repeat cite is idempotent: {body}");
    assert_eq!(output(&body)["cites"].as_array().map(Vec::len), Some(1));

    // An unknown brand fact is 404 on both actions.
    let (status, body) = running
        .invoke(
            "strategy.brand_fact_research",
            TOKEN,
            json!({"brand_fact_id": Uuid::now_v7()}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 404, "an unknown brand fact is not found: {body}");
    let (status, body) = running
        .invoke(
            "strategy.brand_fact_cite_research",
            TOKEN,
            json!({
                "brand_fact_id": Uuid::now_v7(),
                "research_claims": [{"claim_id": accepted_id}]
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 404, "an unknown brand fact is not found: {body}");
}
