//! WP-IGC — real ICP/profiling and GTM strategy artefacts (migration 0259).
//!
//! Source-complete integration tests; runtime execution is pending preflight
//! (`cargo test -p conveyor-actions --test icp_gtm`).
//!
//! @verify=ICPGTM.1 `strategy.icp_set`, `strategy.persona_set` and `strategy.segment_set` are
//!                 evidence-backed, versioned and linked to approved strategy claims: a missing or
//!                 unapproved source is refused 422, an unapproved claim is refused 409
//!                 `claim_unapproved` naming the claim, duplicate names refuse 409, updates bump
//!                 the version, reads (`strategy.icp_get`, `strategy.icp_list`) are tenant-scoped
//!                 and the tables carry ENABLE + FORCE RLS and tenant-composite FKs.
//! @verify=ICPGTM.2 `strategy.artefact_set`, `strategy.artefact_get` and `strategy.artefact_list`
//!                 store one governed, versioned artefact per (strategy set, one of the seven
//!                 strategic categories) with the authored content in a governed document linked
//!                 by `documents.get`, refuse an unknown category 422 and an unapproved claim 409
//!                 before writing, update in place with version bumps, and stay tenant-isolated.
//! @verify=ICPGTM.3 `strategy.icp_match` reads the tenant's existing `analyse.icp` evidence
//!                 deterministically, returns explicit `measured: false` / `evidence_state:
//!                 "unmeasured"` when no evidence exists, refuses a non-`icp` document 422, a
//!                 foreign or unknown document/profile 404, a malformed evidence body 409, and a
//!                 caller-supplied metric or summary field 422 `unknown_field`.

use crate::support;

use base64::Engine as _;
use serde_json::{Value, json};
use uuid::Uuid;

const TOKEN: &str = "dev:alice";
const TOKEN_CAROL: &str = "dev:carol";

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
    text(output(&body), "id")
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
    let id = text(out, "id");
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

async fn add_claim(
    running: &support::Running,
    set_id: &str,
    source_id: &str,
    claim: &str,
) -> String {
    let (status, body) = running
        .invoke(
            "strategy.claim_add",
            TOKEN,
            json!({
                "strategy_set_id": set_id,
                "text": claim,
                "source_id": source_id,
                "source_ref": "section 2",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "strategy.claim_add: {body}");
    text(output(&body), "id")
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

async fn approve_claim(running: &support::Running, claim_id: &str) {
    let approval_id = request_gate(
        running,
        "strategy.claim.approve",
        format!("strategy_claim/{claim_id}"),
    )
    .await;
    decide_as_person(running, approval_id).await;
}

async fn create_json_document(
    running: &support::Running,
    token: &str,
    title: &str,
    body: &Value,
    kind: &str,
) -> String {
    let bytes = serde_json::to_vec(body).expect("evidence JSON serialises");
    let (status, created) = running
        .invoke(
            "documents.create",
            token,
            json!({
                "title": title,
                "content_type": "application/json",
                "content_base64": base64::engine::general_purpose::STANDARD.encode(bytes),
                "meta": {"kind": kind},
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "documents.create evidence: {created}");
    text(output(&created), "id")
}

async fn count_rows(pg: &support::Pg, table: &str, tenant_id: Uuid) -> i64 {
    let sql = format!("SELECT count(*)::bigint FROM {table} WHERE tenant_id = $1");
    sqlx::query_scalar(sqlx::AssertSqlSafe(sql))
        .bind(tenant_id)
        .fetch_one(&pg.super_pool)
        .await
        .unwrap_or_else(|error| panic!("count {table}: {error}"))
}

async fn assert_rls_forced(pg: &support::Pg, table: &str) {
    let (enabled, forced): (bool, bool) = sqlx::query_as(
        "SELECT relrowsecurity, relforcerowsecurity FROM pg_class WHERE relname = $1",
    )
    .bind(table)
    .fetch_one(&pg.super_pool)
    .await
    .unwrap_or_else(|error| panic!("pg_class row for {table}: {error}"));
    assert!(enabled, "{table} has ENABLE ROW LEVEL SECURITY");
    assert!(forced, "{table} has FORCE ROW LEVEL SECURITY");
}

async fn profile_with_claim(
    running: &support::Running,
    set_id: &str,
    source_id: &str,
    name: &str,
) -> (String, String) {
    let claim_id = add_claim(
        running,
        set_id,
        source_id,
        "Customers value governed delivery",
    )
    .await;
    approve_claim(running, &claim_id).await;
    let (status, created) = running
        .invoke(
            "strategy.icp_set",
            TOKEN,
            json!({
                "strategy_set_id": set_id,
                "name": name,
                "summary": "Owner-led product companies",
                "firmographics": {"employees": "10-200", "region": "EU"},
                "criteria": {"industry": ["software"]},
                "source_id": source_id,
                "source_ref": "section 2",
                "claim_ids": [claim_id],
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "strategy.icp_set: {created}");
    (text(output(&created), "id"), claim_id)
}

/// @verify=ICPGTM.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn icp_profile_personas_segments_are_evidence_backed_and_versioned() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;
    let set = create_set(&running, TOKEN, "conveyor", "Conveyor strategy").await;
    let set_id = text(&set, "id");
    let source_id = publish_source(&running, "ICP evidence page").await;
    let draft_id = compose_draft(&running, "Draft evidence page").await;

    // Missing source is refused 422 source_missing.
    let (status, refused) = running
        .invoke(
            "strategy.icp_set",
            TOKEN,
            json!({"strategy_set_id": set_id, "name": "Owner-led product companies"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{refused}");
    assert_eq!(
        refused["errors"][0]["field"],
        json!("source_id"),
        "{refused}"
    );
    assert_eq!(
        refused["errors"][0]["code"],
        json!("source_missing"),
        "{refused}"
    );

    // An unpublished draft is not an approved evidence source.
    let (status, refused) = running
        .invoke(
            "strategy.icp_set",
            TOKEN,
            json!({
                "strategy_set_id": set_id,
                "name": "Owner-led product companies",
                "source_id": draft_id,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{refused}");
    assert_eq!(
        refused["errors"][0]["code"],
        json!("source_unapproved"),
        "{refused}"
    );
    assert!(
        refused["errors"][0]["detail"]
            .as_str()
            .unwrap_or_default()
            .contains(&draft_id),
        "the refusal names the unapproved source: {refused}"
    );

    // An absent strategy set refuses 404.
    let (status, refused) = running
        .invoke(
            "strategy.icp_set",
            TOKEN,
            json!({
                "strategy_set_id": Uuid::now_v7(),
                "name": "Ghost profile",
                "source_id": source_id,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 404, "{refused}");

    // Create the evidence-backed profile.
    let (status, created) = running
        .invoke(
            "strategy.icp_set",
            TOKEN,
            json!({
                "strategy_set_id": set_id,
                "name": "Owner-led product companies",
                "summary": "Owner-led product companies that govern delivery",
                "firmographics": {"employees": "10-200", "region": "EU"},
                "criteria": {"industry": ["software"]},
                "source_id": source_id,
                "source_ref": "section 2",
                "claim_ids": [],
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "strategy.icp_set: {created}");
    let out = output(&created);
    let profile_id = text(out, "id");
    assert_eq!(out["strategy_set_id"], json!(set_id));
    assert_eq!(out["name"], json!("Owner-led product companies"));
    assert_eq!(
        out["firmographics"],
        json!({"employees": "10-200", "region": "EU"})
    );
    assert_eq!(out["criteria"], json!({"industry": ["software"]}));
    assert_eq!(out["source"]["document_id"], json!(source_id));
    assert_eq!(out["source"]["title"], json!("ICP evidence page"));
    assert!(!out["source"]["published_at"].is_null(), "{out}");
    assert_eq!(out["source_ref"], json!("section 2"));
    assert_eq!(out["claim_ids"], json!([]));
    assert_eq!(out["version"], json!(1));

    // A duplicate name on the same strategy set refuses 409 and writes no row.
    let (status, refused) = running
        .invoke(
            "strategy.icp_set",
            TOKEN,
            json!({
                "strategy_set_id": set_id,
                "name": "Owner-led product companies",
                "source_id": source_id,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(
        refused["type"],
        json!("icp_profile_name_conflict"),
        "{refused}"
    );
    assert_eq!(count_rows(&pg, "icp_profile", seeded.tenant_id).await, 1);

    // An unapproved claim cannot be cited as the profile's basis.
    let draft_claim = add_claim(
        &running,
        &set_id,
        &source_id,
        "Customers value governed delivery",
    )
    .await;
    let (status, refused) = running
        .invoke(
            "strategy.icp_set",
            TOKEN,
            json!({
                "strategy_set_id": set_id,
                "name": "Second profile",
                "source_id": source_id,
                "claim_ids": [draft_claim],
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(refused["type"], json!("claim_unapproved"), "{refused}");
    assert!(
        refused["detail"]
            .as_str()
            .unwrap_or_default()
            .contains(&draft_claim),
        "the refusal names the unapproved claim: {refused}"
    );
    assert_eq!(count_rows(&pg, "icp_profile", seeded.tenant_id).await, 1);

    // A missing claim refuses 422 claim_missing.
    let (status, refused) = running
        .invoke(
            "strategy.icp_set",
            TOKEN,
            json!({
                "strategy_set_id": set_id,
                "name": "Second profile",
                "source_id": source_id,
                "claim_ids": [Uuid::now_v7()],
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{refused}");
    assert_eq!(
        refused["errors"][0]["field"],
        json!("claim_ids"),
        "{refused}"
    );
    assert_eq!(
        refused["errors"][0]["code"],
        json!("claim_missing"),
        "{refused}"
    );

    // Approve the claim and update the profile with it; the version bumps.
    approve_claim(&running, &draft_claim).await;
    let (status, updated) = running
        .invoke(
            "strategy.icp_set",
            TOKEN,
            json!({
                "strategy_set_id": set_id,
                "icp_profile_id": profile_id,
                "name": "Owner-led product companies",
                "summary": "Updated summary",
                "firmographics": {"employees": "10-200"},
                "criteria": {"industry": ["software"]},
                "source_id": source_id,
                "claim_ids": [draft_claim],
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "strategy.icp_set update: {updated}");
    let updated_out = output(&updated);
    assert_eq!(updated_out["version"], json!(2));
    assert_eq!(updated_out["claim_ids"], json!([draft_claim]));
    assert_eq!(updated_out["summary"], json!("Updated summary"));
    assert_eq!(count_rows(&pg, "icp_claim_link", seeded.tenant_id).await, 1);

    // Personas: evidence required, duplicate name refused, update bumps version.
    let (status, refused) = running
        .invoke(
            "strategy.persona_set",
            TOKEN,
            json!({"icp_profile_id": profile_id, "name": "Programme owner"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{refused}");
    assert_eq!(
        refused["errors"][0]["code"],
        json!("source_missing"),
        "{refused}"
    );
    let (status, persona_created) = running
        .invoke(
            "strategy.persona_set",
            TOKEN,
            json!({
                "icp_profile_id": profile_id,
                "name": "Programme owner",
                "role_title": "SRO",
                "needs": ["Coherent benefit realisation"],
                "pains": ["Fragmented evidence"],
                "triggers": ["New tenant onboarding"],
                "source_id": source_id,
                "source_ref": "personas section",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "strategy.persona_set: {persona_created}");
    let persona = output(&persona_created);
    let persona_id = text(persona, "id");
    assert_eq!(persona["version"], json!(1));
    assert_eq!(persona["needs"], json!(["Coherent benefit realisation"]));
    assert_eq!(persona["source"]["document_id"], json!(source_id));
    let (status, refused) = running
        .invoke(
            "strategy.persona_set",
            TOKEN,
            json!({
                "icp_profile_id": profile_id,
                "name": "Programme owner",
                "source_id": source_id,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(
        refused["type"],
        json!("icp_persona_name_conflict"),
        "{refused}"
    );
    let (status, persona_updated) = running
        .invoke(
            "strategy.persona_set",
            TOKEN,
            json!({
                "icp_profile_id": profile_id,
                "persona_id": persona_id,
                "name": "Programme owner",
                "role_title": "Programme owner / SRO",
                "needs": ["Coherent benefit realisation"],
                "pains": ["Fragmented evidence"],
                "triggers": ["New tenant onboarding"],
                "source_id": source_id,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "persona update: {persona_updated}");
    assert_eq!(output(&persona_updated)["version"], json!(2));
    assert_eq!(
        output(&persona_updated)["role_title"],
        json!("Programme owner / SRO")
    );

    // Segments: evidence required, duplicate name refused, update bumps version.
    let (status, refused) = running
        .invoke(
            "strategy.segment_set",
            TOKEN,
            json!({"icp_profile_id": profile_id, "name": "Owner-led product companies"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{refused}");
    assert_eq!(
        refused["errors"][0]["code"],
        json!("source_missing"),
        "{refused}"
    );
    let (status, segment_created) = running
        .invoke(
            "strategy.segment_set",
            TOKEN,
            json!({
                "icp_profile_id": profile_id,
                "name": "Owner-led product companies",
                "description": "Small owner-led product estates",
                "criteria": {"industry": "software"},
                "source_id": source_id,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "strategy.segment_set: {segment_created}");
    let segment = output(&segment_created);
    let segment_id = text(segment, "id");
    assert_eq!(segment["version"], json!(1));
    assert_eq!(segment["criteria"], json!({"industry": "software"}));
    let (status, refused) = running
        .invoke(
            "strategy.segment_set",
            TOKEN,
            json!({
                "icp_profile_id": profile_id,
                "name": "Owner-led product companies",
                "source_id": source_id,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(
        refused["type"],
        json!("icp_segment_name_conflict"),
        "{refused}"
    );
    let (status, segment_updated) = running
        .invoke(
            "strategy.segment_set",
            TOKEN,
            json!({
                "icp_profile_id": profile_id,
                "segment_id": segment_id,
                "name": "Owner-led product companies",
                "description": "Updated description",
                "criteria": {"industry": "software"},
                "source_id": source_id,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "segment update: {segment_updated}");
    assert_eq!(output(&segment_updated)["version"], json!(2));

    // Read back through strategy.icp_get and strategy.icp_list.
    let (status, fetched) = running
        .invoke(
            "strategy.icp_get",
            TOKEN,
            json!({"icp_profile_id": profile_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "strategy.icp_get: {fetched}");
    let detail = output(&fetched);
    assert_eq!(detail["id"], json!(profile_id));
    assert_eq!(detail["version"], json!(2));
    assert_eq!(detail["claim_ids"], json!([draft_claim]));
    assert_eq!(detail["claims"][0]["id"], json!(draft_claim));
    assert_eq!(detail["claims"][0]["status"], json!("approved"));
    assert_eq!(detail["personas"].as_array().expect("personas").len(), 1);
    assert_eq!(detail["personas"][0]["version"], json!(2));
    assert_eq!(detail["segments"].as_array().expect("segments").len(), 1);
    assert_eq!(detail["segments"][0]["version"], json!(2));

    let (status, listed) = running
        .invoke(
            "strategy.icp_list",
            TOKEN,
            json!({"strategy_set_id": set_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "strategy.icp_list: {listed}");
    let items = output(&listed)["items"].as_array().expect("items");
    assert_eq!(items.len(), 1, "{listed}");
    assert_eq!(items[0]["id"], json!(profile_id));
    let (status, refused) = running
        .invoke(
            "strategy.icp_list",
            TOKEN,
            json!({"strategy_set_id": Uuid::now_v7()}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 404, "{refused}");
    let (status, refused) = running
        .invoke(
            "strategy.icp_get",
            TOKEN,
            json!({"icp_profile_id": Uuid::now_v7()}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 404, "{refused}");

    // Tenant isolation: Carol cannot read or list Alice's profile; both rows exist.
    let seeded_c = support::seed(&pg, "commonpractice", "carol", "Carol").await;
    let (status, refused) = running
        .invoke(
            "strategy.icp_get",
            TOKEN_CAROL,
            json!({"icp_profile_id": profile_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 404, "cross-tenant icp_get: {refused}");
    let (status, listed) = running
        .invoke(
            "strategy.icp_list",
            TOKEN_CAROL,
            json!({}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "cross-tenant icp_list: {listed}");
    assert_eq!(
        output(&listed)["items"].as_array().expect("items").len(),
        0,
        "tenant B sees no tenant A profile: {listed}"
    );
    assert_eq!(count_rows(&pg, "icp_profile", seeded.tenant_id).await, 1);

    // The composite tenant FK refuses a cross-tenant profile link even with RLS bypassed.
    let profile_uuid = Uuid::parse_str(&profile_id).expect("profile id");
    let source_uuid = Uuid::parse_str(&source_id).expect("source id");
    let cross = sqlx::query(
        "INSERT INTO icp_persona
             (tenant_id, icp_profile_id, name, source_document_id)
         VALUES ($1, $2, 'Cross tenant persona', $3)",
    )
    .bind(seeded_c.tenant_id)
    .bind(profile_uuid)
    .bind(source_uuid)
    .execute(&pg.super_pool)
    .await;
    assert_eq!(
        cross.as_ref().err().and_then(sqlstate).as_deref(),
        Some("23503"),
        "composite tenant FK refuses a foreign profile: {cross:?}"
    );

    for table in [
        "icp_profile",
        "icp_persona",
        "icp_segment",
        "icp_claim_link",
    ] {
        assert_rls_forced(&pg, table).await;
    }
}

/// @verify=ICPGTM.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn strategy_artefacts_are_governed_documents_for_the_seven_categories() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;
    let set = create_set(&running, TOKEN, "conveyor", "Conveyor strategy").await;
    let set_id = text(&set, "id");
    let source_id = publish_source(&running, "Artefact evidence page").await;
    let unapproved = add_claim(&running, &set_id, &source_id, "Unapproved basis").await;
    let approved = add_claim(&running, &set_id, &source_id, "Approved basis").await;
    approve_claim(&running, &approved).await;

    // An unknown category is refused 422 before any write.
    let (status, refused) = running
        .invoke(
            "strategy.artefact_set",
            TOKEN,
            json!({
                "strategy_set_id": set_id,
                "category": "unknown-canvas",
                "title": "Unknown",
                "body": "# Unknown\n\nBody\n",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{refused}");
    assert_eq!(
        refused["errors"][0]["field"],
        json!("category"),
        "{refused}"
    );
    assert_eq!(
        refused["errors"][0]["code"],
        json!("unknown_strategic_category"),
        "{refused}"
    );
    assert_eq!(
        count_rows(&pg, "strategy_artefact", seeded.tenant_id).await,
        0
    );

    // An unapproved claim cannot be cited as an artefact's basis; no document is written.
    let documents_before = count_rows(&pg, "document", seeded.tenant_id).await;
    let (status, refused) = running
        .invoke(
            "strategy.artefact_set",
            TOKEN,
            json!({
                "strategy_set_id": set_id,
                "category": "business-model-canvas",
                "title": "Conveyor BMC",
                "body": "# Conveyor BMC\n\n## Value propositions\n\nGAP\n",
                "structure": {"blocks": {"value_propositions": "GAP"}},
                "claim_ids": [unapproved],
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(refused["type"], json!("claim_unapproved"), "{refused}");
    assert!(
        refused["detail"]
            .as_str()
            .unwrap_or_default()
            .contains(&unapproved),
        "the refusal names the unapproved claim: {refused}"
    );
    assert_eq!(
        count_rows(&pg, "strategy_artefact", seeded.tenant_id).await,
        0
    );
    assert_eq!(
        count_rows(&pg, "document", seeded.tenant_id).await,
        documents_before,
        "a refused artefact writes no governed document"
    );

    // All seven strategic categories become governed documents tagged with the category.
    let categories = [
        "business-model-canvas",
        "target-operating-model",
        "go-to-market",
        "three-horizon-planning",
        "enterprise-continuum",
        "swot-balanced-scorecard",
        "strategic-workshop-sequence",
    ];
    let mut first: Option<(String, String, String)> = None;
    for category in categories {
        let template =
            conveyor_domain::output_standard::template(category).expect("strategic template");
        let mut body = format!("# {category} artefact\n\n");
        for heading in &template.required {
            body.push_str(&format!("## {heading}\n\nGAP\n\n"));
        }
        let structure = json!({"category": category, "entries": {"status": "GAP"}});
        let (status, created) = running
            .invoke(
                "strategy.artefact_set",
                TOKEN,
                json!({
                    "strategy_set_id": set_id,
                    "category": category,
                    "title": format!("Conveyor {category}"),
                    "body": body,
                    "structure": structure,
                    "claim_ids": [approved],
                }),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(status, 201, "strategy.artefact_set {category}: {created}");
        let out = output(&created);
        let artefact_id = text(out, "id");
        let document_id = text(out, "document_id");
        assert_eq!(out["category"], json!(category));
        assert_eq!(out["version"], json!(1));
        assert_eq!(out["structure"], structure);
        assert_eq!(out["claim_ids"], json!([approved]));
        assert_eq!(out["body"], json!(body), "{out}");
        assert!(out["document_version"].as_i64().unwrap_or(0) >= 1, "{out}");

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
        assert_eq!(status, 200, "documents.get {category}: {document}");
        let document_out = output(&document);
        assert_eq!(document_out["category"], json!(category));
        assert_eq!(
            document_out["meta"]["strategy_artefact_id"],
            json!(artefact_id)
        );
        assert_eq!(
            document_out["meta"]["strategy_artefact_category"],
            json!(category)
        );
        assert_eq!(document_out["meta"]["strategy_set_id"], json!(set_id));
        assert_eq!(document_out["meta"]["structure"], structure);
        assert_eq!(document_out["meta"]["claim_ids"], json!([approved]));

        if category == "business-model-canvas" {
            let (status, preview) = running
                .invoke(
                    "documents.preview",
                    TOKEN,
                    json!({"id": document_id}),
                    None,
                    None,
                    None,
                )
                .await;
            assert_eq!(status, 200, "documents.preview: {preview}");
            assert_eq!(
                output(&preview)["missing"],
                json!([]),
                "the rendered body carries every required heading: {preview}"
            );
            first = Some((artefact_id, document_id, body));
        }
    }
    assert_eq!(
        count_rows(&pg, "strategy_artefact", seeded.tenant_id).await,
        7
    );
    assert_eq!(
        count_rows(&pg, "strategy_artefact_claim", seeded.tenant_id).await,
        7
    );

    // Updating a category reuses the same artefact and governed document, bumping versions.
    let (artefact_id, document_id, original_body) = first.expect("the BMC artefact");
    let updated_body = format!("{original_body}## Links\n\nGAP\n\n");
    let updated_structure =
        json!({"category": "business-model-canvas", "entries": {"status": "GAP"}, "version": 2});
    let (status, updated) = running
        .invoke(
            "strategy.artefact_set",
            TOKEN,
            json!({
                "strategy_set_id": set_id,
                "category": "business-model-canvas",
                "title": "Conveyor BMC v2",
                "body": updated_body,
                "structure": updated_structure,
                "claim_ids": [approved],
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "artefact update: {updated}");
    let updated_out = output(&updated);
    assert_eq!(updated_out["id"], json!(artefact_id));
    assert_eq!(updated_out["document_id"], json!(document_id));
    assert_eq!(updated_out["version"], json!(2));
    assert_eq!(updated_out["title"], json!("Conveyor BMC v2"));
    assert!(
        updated_out["document_version"].as_i64().unwrap_or(0) >= 2,
        "{updated_out}"
    );

    // An unapproved claim on the update is refused and leaves the artefact untouched.
    let (status, refused) = running
        .invoke(
            "strategy.artefact_set",
            TOKEN,
            json!({
                "strategy_set_id": set_id,
                "category": "business-model-canvas",
                "title": "Conveyor BMC v3",
                "body": updated_body,
                "structure": updated_structure,
                "claim_ids": [unapproved],
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(refused["type"], json!("claim_unapproved"), "{refused}");

    // Read back through strategy.artefact_get (with body) and strategy.artefact_list.
    let (status, fetched) = running
        .invoke(
            "strategy.artefact_get",
            TOKEN,
            json!({"artefact_id": artefact_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "strategy.artefact_get: {fetched}");
    let fetched_out = output(&fetched);
    assert_eq!(fetched_out["version"], json!(2));
    assert_eq!(fetched_out["body"], json!(updated_body));
    assert_eq!(fetched_out["structure"], updated_structure);
    assert_eq!(fetched_out["claim_ids"], json!([approved]));

    let (status, listed) = running
        .invoke(
            "strategy.artefact_list",
            TOKEN,
            json!({"strategy_set_id": set_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "strategy.artefact_list: {listed}");
    let items = output(&listed)["items"].as_array().expect("items");
    assert_eq!(items.len(), 7, "{listed}");
    assert!(items.iter().all(|item| item["body"].is_null()), "{listed}");

    let (status, filtered) = running
        .invoke(
            "strategy.artefact_list",
            TOKEN,
            json!({"strategy_set_id": set_id, "category": "business-model-canvas"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "strategy.artefact_list filtered: {filtered}");
    let filtered_items = output(&filtered)["items"].as_array().expect("items");
    assert_eq!(filtered_items.len(), 1, "{filtered}");
    assert_eq!(filtered_items[0]["id"], json!(artefact_id));

    let (status, refused) = running
        .invoke(
            "strategy.artefact_list",
            TOKEN,
            json!({"category": "not-a-category"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{refused}");
    assert_eq!(
        refused["errors"][0]["code"],
        json!("unknown_strategic_category"),
        "{refused}"
    );
    let (status, refused) = running
        .invoke(
            "strategy.artefact_get",
            TOKEN,
            json!({"artefact_id": Uuid::now_v7()}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 404, "{refused}");

    // Tenant isolation: Carol cannot read or list Alice's artefacts.
    let seeded_c = support::seed(&pg, "commonpractice", "carol", "Carol").await;
    let (status, refused) = running
        .invoke(
            "strategy.artefact_get",
            TOKEN_CAROL,
            json!({"artefact_id": artefact_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 404, "cross-tenant artefact_get: {refused}");
    let (status, listed) = running
        .invoke(
            "strategy.artefact_list",
            TOKEN_CAROL,
            json!({}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "cross-tenant artefact_list: {listed}");
    assert_eq!(
        output(&listed)["items"].as_array().expect("items").len(),
        0,
        "{listed}"
    );
    let (status, refused) = running
        .invoke(
            "strategy.artefact_set",
            TOKEN_CAROL,
            json!({
                "strategy_set_id": set_id,
                "category": "business-model-canvas",
                "title": "Foreign artefact",
                "body": "# Foreign\n\n## Value propositions\n\nGAP\n",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 404, "cross-tenant artefact_set: {refused}");

    // Composite tenant FKs refuse a cross-tenant artefact link even with RLS bypassed.
    let artefact_uuid = Uuid::parse_str(&artefact_id).expect("artefact id");
    let claim_uuid = Uuid::parse_str(&approved).expect("claim id");
    let cross = sqlx::query(
        "INSERT INTO strategy_artefact_claim (tenant_id, artefact_id, claim_id)
         VALUES ($1, $2, $3)",
    )
    .bind(seeded_c.tenant_id)
    .bind(artefact_uuid)
    .bind(claim_uuid)
    .execute(&pg.super_pool)
    .await;
    assert_eq!(
        cross.as_ref().err().and_then(sqlstate).as_deref(),
        Some("23503"),
        "composite tenant FK refuses a foreign artefact: {cross:?}"
    );

    for table in ["strategy_artefact", "strategy_artefact_claim"] {
        assert_rls_forced(&pg, table).await;
    }
}

/// @verify=ICPGTM.3
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn icp_match_reads_analyse_icp_evidence_and_is_explicit_when_unmeasured() {
    let pg = support::Pg::fresh().await;
    let _seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;
    let set = create_set(&running, TOKEN, "conveyor", "Conveyor strategy").await;
    let set_id = text(&set, "id");
    let source_id = publish_source(&running, "Profiling evidence page").await;
    let (profile_id, claim_id) =
        profile_with_claim(&running, &set_id, &source_id, "Conveyor ICP").await;

    // A persona need and a segment name that the evidence can overlap.
    let (status, persona) = running
        .invoke(
            "strategy.persona_set",
            TOKEN,
            json!({
                "icp_profile_id": profile_id,
                "name": "Programme owner",
                "needs": ["Work must be auditable at the level of a single decision"],
                "pains": ["Fragmented evidence"],
                "triggers": ["New tenant onboarding"],
                "source_id": source_id,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "strategy.persona_set: {persona}");
    let (status, segment) = running
        .invoke(
            "strategy.segment_set",
            TOKEN,
            json!({
                "icp_profile_id": profile_id,
                "name": "Owner-led product companies",
                "description": "Owner-led product estates",
                "criteria": {"industry": "software"},
                "source_id": source_id,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "strategy.segment_set: {segment}");

    // With no analyse.icp evidence document, the reading is explicitly unmeasured.
    let (status, unmeasured) = running
        .invoke(
            "strategy.icp_match",
            TOKEN,
            json!({"icp_profile_id": profile_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "strategy.icp_match unmeasured: {unmeasured}");
    let unmeasured_out = output(&unmeasured);
    assert_eq!(unmeasured_out["measured"], json!(false));
    assert_eq!(unmeasured_out["evidence_state"], json!("unmeasured"));
    assert!(unmeasured_out["evidence_document_id"].is_null());
    assert!(unmeasured_out["evidence_title"].is_null());
    assert_eq!(unmeasured_out["evidence_segments"], json!([]));
    assert_eq!(unmeasured_out["evidence_fit_signals"], json!([]));
    assert_eq!(unmeasured_out["matched_segment_names"], json!([]));
    assert_eq!(unmeasured_out["matched_fit_signals"], json!([]));
    assert!(
        unmeasured_out["unmeasured_reason"]
            .as_str()
            .is_some_and(|reason| !reason.is_empty()),
        "{unmeasured_out}"
    );
    assert_eq!(unmeasured_out["claim_ids"], json!([claim_id]));
    assert_eq!(unmeasured_out["approved_claim_ids"], json!([claim_id]));
    assert_eq!(unmeasured_out["persona_count"], json!(1));
    assert_eq!(unmeasured_out["segment_count"], json!(1));

    // The input is closed: no caller-invented metric or score field exists.
    let spec = conveyor_actions::registry::registry()
        .get("strategy.icp_match")
        .expect("strategy.icp_match is registered");
    let schema = spec.input.json();
    let mut properties: Vec<String> = schema["properties"]
        .as_object()
        .expect("properties")
        .keys()
        .cloned()
        .collect();
    properties.sort();
    assert_eq!(
        properties,
        vec![
            "evidence_document_id".to_owned(),
            "icp_profile_id".to_owned()
        ],
        "strategy.icp_match input schema: {schema}"
    );
    assert_eq!(schema["additionalProperties"], json!(false), "{schema}");
    let (status, refused) = running
        .invoke(
            "strategy.icp_match",
            TOKEN,
            json!({
                "icp_profile_id": profile_id,
                "score": 0.91,
                "match_count": 4,
                "summary": "invented"
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{refused}");
    let errors = refused["errors"].as_array().expect("errors");
    for field in ["score", "match_count", "summary"] {
        assert!(
            errors
                .iter()
                .any(|error| error["field"] == json!(field)
                    && error["code"] == json!("unknown_field")),
            "unknown field {field} refused: {refused}"
        );
    }

    // An analyse.icp-shaped evidence document (application/json, meta.kind = icp) drives the
    // deterministic match.
    let evidence_body = json!({
        "segments": ["owner-led product companies", "enterprise teams"],
        "fit_signals": [
            "Work must be auditable at the level of a single decision",
            "A cheaper tool with no record trail"
        ],
        "brand_document_id": Uuid::now_v7().to_string(),
        "source_document_id": source_id,
        "provenance": {
            "requested_url": "https://conveyor.test/",
            "final_url": "https://conveyor.test/",
            "fetched_at": "2026-12-22T00:00:00Z",
            "content_sha256": "sha256:fixture"
        }
    });
    let evidence_doc = create_json_document(
        &running,
        TOKEN,
        "ICP profile — https://conveyor.test/",
        &evidence_body,
        "icp",
    )
    .await;
    let (status, measured) = running
        .invoke(
            "strategy.icp_match",
            TOKEN,
            json!({"icp_profile_id": profile_id, "evidence_document_id": evidence_doc}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "strategy.icp_match measured: {measured}");
    let measured_out = output(&measured);
    assert_eq!(measured_out["measured"], json!(true));
    assert_eq!(measured_out["evidence_state"], json!("measured"));
    assert_eq!(measured_out["evidence_document_id"], json!(evidence_doc));
    assert_eq!(
        measured_out["evidence_title"],
        json!("ICP profile — https://conveyor.test/")
    );
    assert_eq!(
        measured_out["evidence_segments"],
        json!(["owner-led product companies", "enterprise teams"])
    );
    assert_eq!(
        measured_out["evidence_fit_signals"],
        json!([
            "Work must be auditable at the level of a single decision",
            "A cheaper tool with no record trail"
        ])
    );
    assert_eq!(
        measured_out["matched_segment_names"],
        json!(["Owner-led product companies"])
    );
    assert_eq!(
        measured_out["matched_fit_signals"],
        json!(["Work must be auditable at the level of a single decision"])
    );
    assert!(measured_out["unmeasured_reason"].is_null());
    assert_eq!(measured_out["approved_claim_ids"], json!([claim_id]));

    // Without an explicit document the latest analyse.icp evidence in the tenant is read.
    let second_body = json!({
        "segments": ["direct segment"],
        "fit_signals": ["No overlapping terms here"],
        "brand_document_id": Uuid::now_v7().to_string(),
        "source_document_id": source_id,
        "provenance": {"requested_url": "https://conveyor.test/second"}
    });
    let second_doc = create_json_document(
        &running,
        TOKEN,
        "ICP profile — https://conveyor.test/second",
        &second_body,
        "icp",
    )
    .await;
    let (status, latest) = running
        .invoke(
            "strategy.icp_match",
            TOKEN,
            json!({"icp_profile_id": profile_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "strategy.icp_match latest: {latest}");
    let latest_out = output(&latest);
    assert_eq!(latest_out["measured"], json!(true));
    assert_eq!(latest_out["evidence_document_id"], json!(second_doc));
    assert_eq!(latest_out["matched_segment_names"], json!([]));
    assert_eq!(latest_out["matched_fit_signals"], json!([]));

    // A document that is not an analyse.icp evidence document is refused 422.
    let (status, report) = running
        .invoke(
            "documents.compose",
            TOKEN,
            json!({
                "title": "Not ICP evidence",
                "body": "# Report\n\nNot an ICP profile.\n",
                "meta": {"kind": "report"}
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "documents.compose report: {report}");
    let report_id = text(output(&report), "id");
    let (status, refused) = running
        .invoke(
            "strategy.icp_match",
            TOKEN,
            json!({"icp_profile_id": profile_id, "evidence_document_id": report_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{refused}");
    assert_eq!(
        refused["type"],
        json!("evidence_not_analyse_icp"),
        "{refused}"
    );

    // A malformed JSON body in an `icp`-tagged document is refused 409 malformed.
    let (status, malformed) = running
        .invoke(
            "documents.compose",
            TOKEN,
            json!({
                "title": "Malformed ICP evidence",
                "body": "this is not json",
                "meta": {"kind": "icp"}
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "documents.compose malformed: {malformed}");
    let malformed_id = text(output(&malformed), "id");
    let (status, refused) = running
        .invoke(
            "strategy.icp_match",
            TOKEN,
            json!({"icp_profile_id": profile_id, "evidence_document_id": malformed_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(
        refused["type"],
        json!("icp_evidence_malformed"),
        "{refused}"
    );

    // Foreign evidence and unknown profiles refuse 404.
    let _seeded_c = support::seed(&pg, "commonpractice", "carol", "Carol").await;
    let foreign_doc = create_json_document(
        &running,
        TOKEN_CAROL,
        "Carol ICP evidence",
        &evidence_body,
        "icp",
    )
    .await;
    let (status, refused) = running
        .invoke(
            "strategy.icp_match",
            TOKEN,
            json!({"icp_profile_id": profile_id, "evidence_document_id": foreign_doc}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 404, "foreign evidence: {refused}");
    let (status, refused) = running
        .invoke(
            "strategy.icp_match",
            TOKEN,
            json!({"icp_profile_id": Uuid::now_v7()}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 404, "unknown profile: {refused}");
}
