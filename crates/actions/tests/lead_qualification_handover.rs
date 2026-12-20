//! M4 Wave D D4 — lead qualification and the one evidence-backed handover record.
//!
//! @verify=LEAD-QUAL.1 weighted criteria produce a deterministic score, band and evidence snapshot.
//! @verify=LEAD-QUAL.2 an invalid qualification rule is refused with 422 and writes no row.
//! @verify=LEAD-QUAL.3 a suppressed address is refused with 409 and writes no qualification row.
//! @verify=LEAD-HAND.1 a qualified consented lead becomes one handover record with card evidence.
//! @verify=LEAD-HAND.2 handover refusals leave zero rows and an unchanged card.
//! @verify=LEAD-HAND.3 a repeat handover returns the existing record with deduplicated true.
//! @verify=LEAD-HAND.4 handover makes no outbound send or message row.
//! @verify=LEAD-HAND.5 two tenants are isolated for qualification, handover and reads.
//! @verify=LEAD-HAND.6 lead.capture records consent_to_contact and defaults it false.

#[path = "support/mod.rs"]
mod support;

use conveyor_actions::{ActionError, InvokeOutcome, InvokeRequest, invoke, registry};
use conveyor_auth::Role;
use serde_json::{Value, json};
use uuid::Uuid;

async fn call(
    pg: &support::Pg,
    seeded: &support::Seeded,
    action: &str,
    input: Value,
) -> Result<InvokeOutcome, ActionError> {
    invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        InvokeRequest {
            credential_alias: None,
            action: action.to_owned(),
            input,
            precondition: None,
            idempotency_key: None,
            approval_id: None,
            actor_id: seeded.user_id,
            actor_kind: "user".to_owned(),
            role: Role::Admin,
            policy: Default::default(),
            authority: conveyor_actions::Authority::Role,
            request_id: Some(format!("rid-{}", Uuid::now_v7())),
            trace_id: None,
            depth: 0,
            app_key: "conveyor-test".to_owned(),
            usage: None,
        },
    )
    .await
}

fn output(outcome: &InvokeOutcome) -> &Value {
    &outcome.body["output"]
}

fn passed_rule() -> Value {
    json!([
        {"key": "budget", "weight": 50, "passed": true, "evidence": "budget confirmed"},
        {"key": "timeline", "weight": 25, "passed": true, "evidence": "Q1 window"},
        {"key": "authority", "weight": 25, "passed": false, "evidence": "not yet identified"}
    ])
}

async fn capture_lead(
    pg: &support::Pg,
    seeded: &support::Seeded,
    address: &str,
    consent: Option<bool>,
) -> Uuid {
    let mut input = json!({"address": address, "source": "merqi-site"});
    if let Some(consent) = consent {
        input["consent_to_contact"] = json!(consent);
    }
    let outcome = call(pg, seeded, "lead.capture", input)
        .await
        .unwrap_or_else(|error| panic!("lead.capture refused: {} — {}", error.code, error.detail));
    assert_eq!(outcome.status, 201, "{}", outcome.body);
    Uuid::parse_str(output(&outcome)["card_id"].as_str().expect("card_id")).expect("card uuid")
}

async fn qualify(
    pg: &support::Pg,
    seeded: &support::Seeded,
    card_id: Uuid,
    criteria: Value,
    threshold: u16,
) -> Result<InvokeOutcome, ActionError> {
    call(
        pg,
        seeded,
        "lead.qualify",
        json!({"card_id": card_id, "criteria": criteria, "threshold": threshold}),
    )
    .await
}

async fn handover(
    pg: &support::Pg,
    seeded: &support::Seeded,
    card_id: Uuid,
    owner_id: Uuid,
) -> Result<InvokeOutcome, ActionError> {
    call(
        pg,
        seeded,
        "lead.handover",
        json!({"card_id": card_id, "owner_id": owner_id, "note": "manual sales handover"}),
    )
    .await
}

async fn row_count(pg: &support::Pg, tenant_id: Uuid, table: &str, card_id: Uuid) -> i64 {
    let sql = format!("SELECT count(*)::bigint FROM {table} WHERE tenant_id = $1 AND card_id = $2");
    sqlx::query_scalar::<_, i64>(sqlx::AssertSqlSafe(sql))
        .bind(tenant_id)
        .bind(card_id)
        .fetch_one(&pg.super_pool)
        .await
        .expect("count rows")
}

async fn tenant_count(pg: &support::Pg, tenant_id: Uuid, table: &str) -> i64 {
    let sql = format!("SELECT count(*)::bigint FROM {table} WHERE tenant_id = $1");
    sqlx::query_scalar::<_, i64>(sqlx::AssertSqlSafe(sql))
        .bind(tenant_id)
        .fetch_one(&pg.super_pool)
        .await
        .expect("count tenant rows")
}

async fn card_state(pg: &support::Pg, tenant_id: Uuid, card_id: Uuid) -> (Value, i64) {
    sqlx::query_as("SELECT meta, version FROM card WHERE tenant_id = $1 AND id = $2")
        .bind(tenant_id)
        .bind(card_id)
        .fetch_one(&pg.super_pool)
        .await
        .expect("read card state")
}

async fn comment_count(pg: &support::Pg, tenant_id: Uuid, card_id: Uuid) -> i64 {
    sqlx::query_scalar("SELECT count(*)::bigint FROM comment WHERE tenant_id = $1 AND card_id = $2")
        .bind(tenant_id)
        .bind(card_id)
        .fetch_one(&pg.super_pool)
        .await
        .expect("count comments")
}

async fn suppress(pg: &support::Pg, tenant_id: Uuid, address: &str) {
    sqlx::query(
        "INSERT INTO email_suppression (tenant_id, address, reason)
         VALUES ($1, $2, 'manual')",
    )
    .bind(tenant_id)
    .bind(address)
    .execute(&pg.super_pool)
    .await
    .expect("insert suppression");
}

/// @verify=LEAD-QUAL.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn qualification_scores_weighted_criteria() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let card_id = capture_lead(&pg, &seeded, "Score@Example.com", None).await;

    let outcome = qualify(&pg, &seeded, card_id, passed_rule(), 60)
        .await
        .unwrap_or_else(|error| panic!("lead.qualify refused: {} — {}", error.code, error.detail));
    assert_eq!(outcome.status, 201, "{}", outcome.body);
    let out = output(&outcome);
    let qualification_id = out["qualification_id"].as_str().expect("qualification_id");
    assert_eq!(out["score"], json!(75));
    assert_eq!(out["threshold"], json!(60));
    assert_eq!(out["band"], json!("qualified"));
    assert_eq!(out["address"], json!("score@example.com"));
    assert_eq!(out["source"], json!("merqi-site"));
    assert_eq!(out["evidence"]["budget"], json!("budget confirmed"));
    assert_eq!(out["criteria"].as_array().expect("criteria array").len(), 3);
    assert_eq!(
        row_count(&pg, seeded.tenant_id, "lead_qualification", card_id).await,
        1
    );

    let fetched = call(
        &pg,
        &seeded,
        "lead.qualification_get",
        json!({"card_id": card_id}),
    )
    .await
    .unwrap_or_else(|error| panic!("lead.qualification_get refused: {}", error.code));
    assert_eq!(fetched.status, 200, "{}", fetched.body);
    assert_eq!(
        output(&fetched)["qualification_id"].as_str().expect("id"),
        qualification_id
    );
    assert_eq!(output(&fetched)["score"], json!(75));

    // A second qualification below the threshold is the latest read and carries "unqualified".
    let unqualified_rule = json!([
        {"key": "budget", "weight": 100, "passed": false, "evidence": "no budget"}
    ]);
    let second = qualify(&pg, &seeded, card_id, unqualified_rule, 60)
        .await
        .expect("second qualification");
    assert_eq!(second.status, 201);
    assert_eq!(output(&second)["score"], json!(0));
    assert_eq!(output(&second)["band"], json!("unqualified"));
    let latest = call(
        &pg,
        &seeded,
        "lead.qualification_get",
        json!({"card_id": card_id}),
    )
    .await
    .expect("latest qualification");
    assert_eq!(
        output(&latest)["qualification_id"],
        output(&second)["qualification_id"]
    );
    assert_eq!(
        row_count(&pg, seeded.tenant_id, "lead_qualification", card_id).await,
        2
    );
}

/// @verify=LEAD-QUAL.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn qualification_refuses_invalid_rule() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let card_id = capture_lead(&pg, &seeded, "invalid@example.com", None).await;

    let invalid_rules = [
        json!({"card_id": card_id, "criteria": [], "threshold": 60}),
        json!({"card_id": card_id, "criteria": [
            {"key": "budget", "weight": 10, "passed": true, "evidence": "yes"},
            {"key": "budget", "weight": 20, "passed": false, "evidence": "no"}
        ], "threshold": 60}),
        json!({"card_id": card_id, "criteria": [
            {"key": "budget", "weight": 0, "passed": true, "evidence": "yes"}
        ], "threshold": 60}),
        json!({"card_id": card_id, "criteria": [
            {"key": "budget", "weight": 10, "passed": true, "evidence": "   "}
        ], "threshold": 60}),
        json!({"card_id": card_id, "criteria": [
            {"key": "budget", "weight": 10, "passed": true, "evidence": "yes"}
        ], "threshold": 101}),
        json!({"card_id": card_id, "criteria": [
            {"key": "  ", "weight": 10, "passed": true, "evidence": "yes"}
        ], "threshold": 60}),
    ];

    for input in invalid_rules {
        let error = call(&pg, &seeded, "lead.qualify", input)
            .await
            .expect_err("invalid rule must be refused");
        assert_eq!(error.status, 422, "{} — {}", error.code, error.detail);
        assert_eq!(
            row_count(&pg, seeded.tenant_id, "lead_qualification", card_id).await,
            0
        );
    }
}

/// @verify=LEAD-QUAL.3
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn qualification_refuses_suppressed_address() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let card_id = capture_lead(&pg, &seeded, "Suppressed@Example.com", None).await;
    suppress(&pg, seeded.tenant_id, "suppressed@example.com").await;

    let error = qualify(&pg, &seeded, card_id, passed_rule(), 60)
        .await
        .expect_err("suppressed address must be refused");
    assert_eq!(error.status, 409);
    assert_eq!(error.code, "lead_suppressed");
    assert_eq!(
        row_count(&pg, seeded.tenant_id, "lead_qualification", card_id).await,
        0
    );
}

/// @verify=LEAD-HAND.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn handover_writes_one_record_and_card_evidence() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let card_id = capture_lead(&pg, &seeded, "hand@example.com", Some(true)).await;
    qualify(&pg, &seeded, card_id, passed_rule(), 60)
        .await
        .expect("qualification");

    let outcome = handover(&pg, &seeded, card_id, seeded.user_id)
        .await
        .unwrap_or_else(|error| panic!("lead.handover refused: {} — {}", error.code, error.detail));
    assert_eq!(outcome.status, 201, "{}", outcome.body);
    let out = output(&outcome);
    let handover_id = out["handover_id"].as_str().expect("handover_id");
    assert_eq!(out["deduplicated"], json!(false));
    assert_eq!(out["score"], json!(75));
    assert_eq!(out["threshold"], json!(60));
    assert_eq!(out["band"], json!("qualified"));
    assert_eq!(out["owner_id"], json!(seeded.user_id));
    assert_eq!(out["address"], json!("hand@example.com"));
    assert_eq!(out["source"], json!("merqi-site"));
    assert_eq!(out["note"], json!("manual sales handover"));
    assert_eq!(
        row_count(&pg, seeded.tenant_id, "lead_handover", card_id).await,
        1
    );

    let (meta, _version) = card_state(&pg, seeded.tenant_id, card_id).await;
    assert_eq!(meta["lead_handover_id"], json!(handover_id));
    assert_eq!(meta["qualification_score"], json!(75));
    assert_eq!(meta["qualification_band"], json!("qualified"));
    assert_eq!(meta["handover_owner_id"], json!(seeded.user_id));

    let body: String =
        sqlx::query_scalar("SELECT body FROM comment WHERE tenant_id = $1 AND card_id = $2")
            .bind(seeded.tenant_id)
            .bind(card_id)
            .fetch_one(&pg.super_pool)
            .await
            .expect("handover comment");
    assert!(body.contains("75/60"), "{body}");
    assert!(body.contains("budget confirmed"), "{body}");
    assert!(body.contains("merqi-site"), "{body}");
    assert!(body.contains(&seeded.user_id.to_string()), "{body}");

    let events: i64 = sqlx::query_scalar(
        "SELECT count(*)::bigint FROM event
          WHERE tenant_id = $1 AND aggregate_id = $2 AND type = 'card.updated'",
    )
    .bind(seeded.tenant_id)
    .bind(card_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("card updated event");
    assert!(events >= 1, "handover must append a card.updated event");

    let by_id = call(
        &pg,
        &seeded,
        "lead.handover_get",
        json!({"handover_id": handover_id}),
    )
    .await
    .expect("handover_get by id");
    assert_eq!(by_id.status, 200, "{}", by_id.body);
    assert_eq!(output(&by_id)["handover_id"], json!(handover_id));
    let by_card = call(
        &pg,
        &seeded,
        "lead.handover_get",
        json!({"card_id": card_id}),
    )
    .await
    .expect("handover_get by card");
    assert_eq!(output(&by_card)["handover_id"], json!(handover_id));
    let listed = call(&pg, &seeded, "lead.handover_list", json!({}))
        .await
        .expect("handover_list");
    assert_eq!(listed.status, 200, "{}", listed.body);
    let items = output(&listed)["items"].as_array().expect("items");
    assert_eq!(items.len(), 1);
    assert_eq!(items[0]["handover_id"], json!(handover_id));
}

/// @verify=LEAD-HAND.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn handover_refusals_leave_no_rows_or_card_change() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;

    // No qualification at all.
    let card_no_qual = capture_lead(&pg, &seeded, "noqual@example.com", Some(true)).await;
    let before = card_state(&pg, seeded.tenant_id, card_no_qual).await;
    let error = handover(&pg, &seeded, card_no_qual, seeded.user_id)
        .await
        .expect_err("unqualified lead must be refused");
    assert_eq!((error.status, error.code), (409, "lead_not_qualified"));
    assert_eq!(
        row_count(&pg, seeded.tenant_id, "lead_handover", card_no_qual).await,
        0
    );
    assert_eq!(
        card_state(&pg, seeded.tenant_id, card_no_qual).await,
        before
    );

    // Qualified band below threshold.
    let card_unqualified = capture_lead(&pg, &seeded, "unqualified@example.com", Some(true)).await;
    let before = card_state(&pg, seeded.tenant_id, card_unqualified).await;
    let low_rule = json!([
        {"key": "budget", "weight": 90, "passed": false, "evidence": "no budget"},
        {"key": "source", "weight": 10, "passed": true, "evidence": "website"}
    ]);
    qualify(&pg, &seeded, card_unqualified, low_rule, 60)
        .await
        .expect("low qualification");
    let error = handover(&pg, &seeded, card_unqualified, seeded.user_id)
        .await
        .expect_err("unqualified band must be refused");
    assert_eq!((error.status, error.code), (409, "lead_unqualified"));
    assert!(
        error.detail.contains("10") && error.detail.contains("60"),
        "{}",
        error.detail
    );
    assert_eq!(
        row_count(&pg, seeded.tenant_id, "lead_handover", card_unqualified).await,
        0
    );
    assert_eq!(
        card_state(&pg, seeded.tenant_id, card_unqualified).await,
        before
    );

    // Qualified but no consent.
    let card_no_consent = capture_lead(&pg, &seeded, "noconsent@example.com", Some(false)).await;
    qualify(&pg, &seeded, card_no_consent, passed_rule(), 60)
        .await
        .expect("qualification");
    let before = card_state(&pg, seeded.tenant_id, card_no_consent).await;
    let error = handover(&pg, &seeded, card_no_consent, seeded.user_id)
        .await
        .expect_err("unconsented lead must be refused");
    assert_eq!((error.status, error.code), (409, "lead_consent_required"));
    assert_eq!(
        row_count(&pg, seeded.tenant_id, "lead_handover", card_no_consent).await,
        0
    );
    assert_eq!(
        card_state(&pg, seeded.tenant_id, card_no_consent).await,
        before
    );

    // Qualified, consented, suppressed after qualification.
    let card_suppressed = capture_lead(&pg, &seeded, "later@example.com", Some(true)).await;
    qualify(&pg, &seeded, card_suppressed, passed_rule(), 60)
        .await
        .expect("qualification");
    suppress(&pg, seeded.tenant_id, "later@example.com").await;
    let before = card_state(&pg, seeded.tenant_id, card_suppressed).await;
    let error = handover(&pg, &seeded, card_suppressed, seeded.user_id)
        .await
        .expect_err("suppressed lead must be refused");
    assert_eq!((error.status, error.code), (409, "lead_suppressed"));
    assert_eq!(
        row_count(&pg, seeded.tenant_id, "lead_handover", card_suppressed).await,
        0
    );
    assert_eq!(
        card_state(&pg, seeded.tenant_id, card_suppressed).await,
        before
    );

    // Qualified, consented, but owner is not an active tenant member.
    let card_owner = capture_lead(&pg, &seeded, "owner@example.com", Some(true)).await;
    qualify(&pg, &seeded, card_owner, passed_rule(), 60)
        .await
        .expect("qualification");
    let outsider: Uuid = sqlx::query_scalar(
        "INSERT INTO app_user (oidc_subject, email, display_name)
         VALUES ($1, $2, $3) RETURNING id",
    )
    .bind(format!("dev:outsider-{}", Uuid::now_v7()))
    .bind("outsider@dev.invalid")
    .bind("Outsider")
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert outsider");
    let before = card_state(&pg, seeded.tenant_id, card_owner).await;
    let error = handover(&pg, &seeded, card_owner, outsider)
        .await
        .expect_err("non-member owner must be refused");
    assert_eq!((error.status, error.code), (422, "owner_not_member"));
    assert_eq!(
        row_count(&pg, seeded.tenant_id, "lead_handover", card_owner).await,
        0
    );
    assert_eq!(card_state(&pg, seeded.tenant_id, card_owner).await, before);
}

/// @verify=LEAD-HAND.3
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn handover_is_idempotent() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let card_id = capture_lead(&pg, &seeded, "repeat@example.com", Some(true)).await;
    qualify(&pg, &seeded, card_id, passed_rule(), 60)
        .await
        .expect("qualification");

    let first = handover(&pg, &seeded, card_id, seeded.user_id)
        .await
        .expect("first handover");
    assert_eq!(first.status, 201, "{}", first.body);
    let handover_id = output(&first)["handover_id"].clone();
    let state_after_first = card_state(&pg, seeded.tenant_id, card_id).await;
    let comments_after_first = comment_count(&pg, seeded.tenant_id, card_id).await;

    let second = handover(&pg, &seeded, card_id, seeded.user_id)
        .await
        .expect("repeat handover");
    assert_eq!(second.status, 200, "{}", second.body);
    assert_eq!(output(&second)["handover_id"], handover_id);
    assert_eq!(output(&second)["deduplicated"], json!(true));
    assert_eq!(
        row_count(&pg, seeded.tenant_id, "lead_handover", card_id).await,
        1
    );
    assert_eq!(
        card_state(&pg, seeded.tenant_id, card_id).await,
        state_after_first
    );
    assert_eq!(
        comment_count(&pg, seeded.tenant_id, card_id).await,
        comments_after_first
    );
}

/// @verify=LEAD-HAND.4
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn handover_makes_no_outbound_send() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let card_id = capture_lead(&pg, &seeded, "quiet@example.com", Some(true)).await;
    qualify(&pg, &seeded, card_id, passed_rule(), 60)
        .await
        .expect("qualification");

    let emails_before = tenant_count(&pg, seeded.tenant_id, "email_send").await;
    let messages_before = tenant_count(&pg, seeded.tenant_id, "message").await;
    let outcome = handover(&pg, &seeded, card_id, seeded.user_id)
        .await
        .expect("handover");
    assert_eq!(outcome.status, 201, "{}", outcome.body);
    assert_eq!(
        tenant_count(&pg, seeded.tenant_id, "email_send").await,
        emails_before
    );
    assert_eq!(
        tenant_count(&pg, seeded.tenant_id, "message").await,
        messages_before
    );
}

/// @verify=LEAD-HAND.5
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn lead_handover_is_tenant_isolated() {
    let pg = support::Pg::fresh().await;
    let a = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let b = support::seed(&pg, "dev-b", "bob", "Bob").await;
    let card_id = capture_lead(&pg, &a, "isolated@example.com", Some(true)).await;
    qualify(&pg, &a, card_id, passed_rule(), 60)
        .await
        .expect("qualification");
    let handed = handover(&pg, &a, card_id, a.user_id)
        .await
        .expect("handover");
    assert_eq!(handed.status, 201, "{}", handed.body);
    let handover_id = output(&handed)["handover_id"].clone();

    let qualify_error = qualify(&pg, &b, card_id, passed_rule(), 60)
        .await
        .expect_err("tenant B cannot qualify tenant A's card");
    assert_eq!(qualify_error.status, 404, "{}", qualify_error.detail);
    let get_error = call(
        &pg,
        &b,
        "lead.qualification_get",
        json!({"card_id": card_id}),
    )
    .await
    .expect_err("tenant B cannot read tenant A's qualification");
    assert_eq!(get_error.status, 404);
    let handover_error = handover(&pg, &b, card_id, b.user_id)
        .await
        .expect_err("tenant B cannot hand over tenant A's card");
    assert_eq!(handover_error.status, 404);
    let read_error = call(
        &pg,
        &b,
        "lead.handover_get",
        json!({"handover_id": handover_id}),
    )
    .await
    .expect_err("tenant B cannot read tenant A's handover");
    assert_eq!(read_error.status, 404);
    let listed = call(&pg, &b, "lead.handover_list", json!({}))
        .await
        .expect("list tenant B");
    assert_eq!(listed.status, 200, "{}", listed.body);
    assert!(
        output(&listed)["items"]
            .as_array()
            .expect("items")
            .is_empty()
    );

    assert_eq!(
        row_count(&pg, a.tenant_id, "lead_qualification", card_id).await,
        1
    );
    assert_eq!(
        row_count(&pg, a.tenant_id, "lead_handover", card_id).await,
        1
    );
}

/// @verify=LEAD-HAND.6
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn capture_records_consent() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let yes_card = capture_lead(&pg, &seeded, "yes@example.com", Some(true)).await;
    let (yes_meta, _) = card_state(&pg, seeded.tenant_id, yes_card).await;
    assert_eq!(yes_meta["consent_to_contact"], json!(true));

    let no_card = capture_lead(&pg, &seeded, "no@example.com", None).await;
    let (no_meta, _) = card_state(&pg, seeded.tenant_id, no_card).await;
    assert_eq!(no_meta["consent_to_contact"], json!(false));

    // Caller meta cannot override the reserved field.
    let outcome = call(
        &pg,
        &seeded,
        "lead.capture",
        json!({
            "address": "override@example.com",
            "source": "merqi-site",
            "meta": {"consent_to_contact": true}
        }),
    )
    .await
    .expect("capture with attempted meta override");
    assert_eq!(outcome.status, 201, "{}", outcome.body);
    let override_card =
        Uuid::parse_str(output(&outcome)["card_id"].as_str().expect("card_id")).expect("uuid");
    let (override_meta, _) = card_state(&pg, seeded.tenant_id, override_card).await;
    assert_eq!(override_meta["consent_to_contact"], json!(false));
}
