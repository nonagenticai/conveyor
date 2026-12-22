//! Wave E.1 — conversational SDR: policy, conversation export, qualification loop and the
//! conversation→handover procedure over the existing transcript and lead seams.
//!
//! @verify=WVE.1.1 a web_chat conversation exports as one ordered tenant transcript; an
//!                 identical replay writes nothing and a changed transcript is a new snapshot.
//! @verify=WVE.1.2 a conversation-derived lead is qualified and handed over with recorded
//!                 consent; one lead_handover record carries the score, evidence and source and
//!                 the existing lead seam reads it.
//! @verify=WVE.1.3 the local SDR surface declares no website.* action, no send effect and no
//!                 outbound send.
//! @verify=WVE.1.4 the SDR policy is stored, read back and fails closed when absent or invalid.
//! @verify=WVE.1.5 the qualification loop enforces the policy channel, required criteria,
//!                 suppression and rule validation before writing any row.
//! @verify=WVE.1.6 handover refuses missing consent, an unqualified band, a suppressed address,
//!                 a non-member owner and machine self-approval, leaving no handover row.
//! @verify=WVE.1.7 the SDR tables are tenant-isolated under FORCE RLS and through the actions.

use crate::support;

use conveyor_actions::{
    ActionError, ActionKind, Effect, InvokeOutcome, InvokeRequest, invoke, registry,
};
use conveyor_auth::Role;
use serde_json::{Value, json};
use uuid::Uuid;

async fn call_as(
    pg: &support::Pg,
    seeded: &support::Seeded,
    action: &str,
    input: Value,
    actor_kind: &str,
    actor_id: Uuid,
) -> Result<InvokeOutcome, ActionError> {
    // The role lane refuses a machine principal before the handler; a machine/agent
    // principal reaches a handler only through the engine's internal authority lane, which is
    // the lane the self-approval refusal is asserted on.
    let authority = if actor_kind == "user" {
        conveyor_actions::Authority::Role
    } else {
        conveyor_actions::Authority::Internal
    };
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
            actor_id,
            actor_kind: actor_kind.to_owned(),
            role: Role::Admin,
            policy: Default::default(),
            authority,
            request_id: Some(format!("rid-{}", Uuid::now_v7())),
            trace_id: None,
            depth: 0,
            app_key: "conveyor-test".to_owned(),
            usage: None,
        },
    )
    .await
}

async fn call(
    pg: &support::Pg,
    seeded: &support::Seeded,
    action: &str,
    input: Value,
) -> Result<InvokeOutcome, ActionError> {
    call_as(pg, seeded, action, input, "user", seeded.user_id).await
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

async fn create_conversation(
    pg: &support::Pg,
    seeded: &support::Seeded,
    external_id: &str,
    channel: &str,
) -> Uuid {
    let outcome = call(
        pg,
        seeded,
        "conversations.upsert",
        json!({
            "external_id": external_id,
            "channel": channel,
            "title": "SDR chat",
            "external_customer_ref": "visitor-1",
            "meta": {"page": "/pricing"}
        }),
    )
    .await
    .unwrap_or_else(|error| {
        panic!(
            "conversations.upsert refused: {} — {}",
            error.code, error.detail
        )
    });
    assert_eq!(outcome.status, 200, "{}", outcome.body);
    Uuid::parse_str(output(&outcome)["id"].as_str().expect("conversation id"))
        .expect("conversation uuid")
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

async fn count_by(
    pg: &support::Pg,
    tenant_id: Uuid,
    table: &str,
    column: &str,
    value: Uuid,
) -> i64 {
    let sql =
        format!("SELECT count(*)::bigint FROM {table} WHERE tenant_id = $1 AND {column} = $2");
    sqlx::query_scalar::<_, i64>(sqlx::AssertSqlSafe(sql))
        .bind(tenant_id)
        .bind(value)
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

async fn set_sdr_policy(pg: &support::Pg, seeded: &support::Seeded) {
    let policy = call(
        pg,
        seeded,
        "sdr.policy_set",
        json!({"qualification_threshold": 60}),
    )
    .await
    .expect("sdr.policy_set");
    assert_eq!(policy.status, 200, "{}", policy.body);
}

async fn withdraw_consent(pg: &support::Pg, tenant_id: Uuid, card_id: Uuid) {
    sqlx::query(
        "UPDATE card
            SET meta = jsonb_set(meta, '{consent_to_contact}', 'false'::jsonb)
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(tenant_id)
    .bind(card_id)
    .execute(&pg.super_pool)
    .await
    .expect("withdraw consent");
}

struct PreparedLead {
    conversation_id: Uuid,
    card_id: Uuid,
    sdr_qualification_id: String,
    lead_qualification_id: String,
    lead_handover_id: String,
}

/// Create a conversation, a consented lead, its SDR qualification and a pre-existing direct
/// `lead.handover` row for the same lead qualification.
async fn prepare_qualified_lead_with_handover(
    pg: &support::Pg,
    seeded: &support::Seeded,
    external_id: &str,
    address: &str,
) -> PreparedLead {
    let conversation_id = create_conversation(pg, seeded, external_id, "web_chat").await;
    let card_id = capture_lead(pg, seeded, address, Some(true)).await;
    let qualified = call(
        pg,
        seeded,
        "sdr.qualify",
        json!({
            "external_id": external_id,
            "card_id": card_id,
            "criteria": passed_rule()
        }),
    )
    .await
    .expect("sdr.qualify");
    assert_eq!(qualified.status, 201, "{}", qualified.body);
    let sdr_qualification_id = output(&qualified)["sdr_qualification_id"]
        .as_str()
        .expect("sdr_qualification_id")
        .to_owned();
    let lead_qualification_id = output(&qualified)["qualification_id"]
        .as_str()
        .expect("qualification_id")
        .to_owned();
    let direct = call(
        pg,
        seeded,
        "lead.handover",
        json!({"card_id": card_id, "owner_id": seeded.user_id}),
    )
    .await
    .expect("lead.handover");
    assert_eq!(direct.status, 201, "{}", direct.body);
    assert_eq!(
        output(&direct)["qualification_id"].as_str(),
        Some(lead_qualification_id.as_str())
    );
    let lead_handover_id = output(&direct)["handover_id"]
        .as_str()
        .expect("handover_id")
        .to_owned();
    PreparedLead {
        conversation_id,
        card_id,
        sdr_qualification_id,
        lead_qualification_id,
        lead_handover_id,
    }
}

/// @verify=WVE.1.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn wve_1_1_conversation_export_is_one_ordered_idempotent_snapshot() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let conversation_id = create_conversation(&pg, &seeded, "sdr-conv-1", "web_chat").await;

    let imported = call(
        &pg,
        &seeded,
        "conversations.import_turns",
        json!({
            "external_id": "sdr-conv-1",
            "turns": [
                {"seq": 3, "role": "assistant", "body": "third"},
                {"seq": 1, "role": "user", "body": "first"},
                {"seq": 2, "role": "assistant", "body": "second"}
            ]
        }),
    )
    .await
    .expect("conversations.import_turns");
    assert_eq!(imported.status, 200, "{}", imported.body);
    assert_eq!(output(&imported)["inserted"], json!(3));

    let first = call(
        &pg,
        &seeded,
        "sdr.conversation_export",
        json!({"external_id": "sdr-conv-1", "format": "json"}),
    )
    .await
    .expect("sdr.conversation_export");
    assert_eq!(first.status, 201, "{}", first.body);
    let first_out = output(&first);
    let export_id = first_out["export_id"]
        .as_str()
        .expect("export_id")
        .to_owned();
    assert_eq!(first_out["conversation_id"], json!(conversation_id));
    assert_eq!(first_out["external_id"], json!("sdr-conv-1"));
    assert_eq!(first_out["format"], json!("json"));
    assert_eq!(first_out["turn_count"], json!(3));
    assert_eq!(first_out["deduplicated"], json!(false));
    assert_eq!(
        first_out["content_hash"]
            .as_str()
            .expect("content hash")
            .len(),
        64
    );
    let seqs: Vec<i64> = first_out["payload"]["turns"]
        .as_array()
        .expect("turns")
        .iter()
        .map(|turn| turn["seq"].as_i64().expect("seq"))
        .collect();
    assert_eq!(
        seqs,
        vec![1, 2, 3],
        "export turns are ordered by seq: {first_out}"
    );
    assert_eq!(
        first_out["payload"]["conversation"]["external_id"],
        json!("sdr-conv-1")
    );
    assert_eq!(
        count_by(
            &pg,
            seeded.tenant_id,
            "sdr_conversation_export",
            "conversation_id",
            conversation_id
        )
        .await,
        1
    );

    let replay = call(
        &pg,
        &seeded,
        "sdr.conversation_export",
        json!({"external_id": "sdr-conv-1", "format": "json"}),
    )
    .await
    .expect("export replay");
    assert_eq!(replay.status, 200, "{}", replay.body);
    let replay_out = output(&replay);
    assert_eq!(replay_out["export_id"].as_str(), Some(export_id.as_str()));
    assert_eq!(replay_out["deduplicated"], json!(true));
    assert_eq!(
        replay_out["content_hash"].as_str(),
        first_out["content_hash"].as_str()
    );
    assert_eq!(
        count_by(
            &pg,
            seeded.tenant_id,
            "sdr_conversation_export",
            "conversation_id",
            conversation_id
        )
        .await,
        1,
        "an identical replay writes nothing"
    );

    let added = call(
        &pg,
        &seeded,
        "conversations.import_turns",
        json!({
            "external_id": "sdr-conv-1",
            "turns": [{"seq": 4, "role": "user", "body": "fourth"}]
        }),
    )
    .await
    .expect("import fourth turn");
    assert_eq!(added.status, 200, "{}", added.body);
    let grown = call(
        &pg,
        &seeded,
        "sdr.conversation_export",
        json!({"external_id": "sdr-conv-1"}),
    )
    .await
    .expect("export after a new turn");
    assert_eq!(grown.status, 201, "{}", grown.body);
    assert_ne!(
        output(&grown)["export_id"].as_str(),
        Some(export_id.as_str())
    );
    assert_ne!(
        output(&grown)["content_hash"].as_str(),
        first_out["content_hash"].as_str()
    );
    assert_eq!(output(&grown)["turn_count"], json!(4));
    assert_eq!(
        count_by(
            &pg,
            seeded.tenant_id,
            "sdr_conversation_export",
            "conversation_id",
            conversation_id
        )
        .await,
        2,
        "a changed transcript is a new content-hashed snapshot"
    );
}

/// @verify=WVE.1.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn wve_1_2_conversation_lead_is_qualified_and_handed_over_with_consent() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;

    let policy = call(
        &pg,
        &seeded,
        "sdr.policy_set",
        json!({
            "policy_key": "default",
            "qualification_threshold": 60,
            "allowed_channels": ["web_chat"],
            "required_criteria": ["budget", "timeline"]
        }),
    )
    .await
    .expect("sdr.policy_set");
    assert_eq!(policy.status, 200, "{}", policy.body);
    assert_eq!(output(&policy)["no_outbound_send"], json!(true));

    let conversation_id = create_conversation(&pg, &seeded, "sdr-conv-2", "web_chat").await;
    let card_id = capture_lead(&pg, &seeded, "sdr-lead@example.com", Some(true)).await;

    let qualified = call(
        &pg,
        &seeded,
        "sdr.qualify",
        json!({
            "external_id": "sdr-conv-2",
            "card_id": card_id,
            "criteria": passed_rule()
        }),
    )
    .await
    .expect("sdr.qualify");
    assert_eq!(qualified.status, 201, "{}", qualified.body);
    let q = output(&qualified);
    assert_eq!(q["conversation_id"], json!(conversation_id));
    assert_eq!(q["card_id"], json!(card_id));
    assert_eq!(q["score"], json!(75));
    assert_eq!(q["threshold"], json!(60));
    assert_eq!(q["band"], json!("qualified"));
    assert_eq!(q["consent_to_contact"], json!(true));
    assert_eq!(q["source"], json!("merqi-site"));
    assert_eq!(q["evidence"]["budget"], json!("budget confirmed"));
    let lead_qualification_id = q["qualification_id"]
        .as_str()
        .expect("qualification_id")
        .to_owned();
    let sdr_qualification_id = q["sdr_qualification_id"]
        .as_str()
        .expect("sdr_qualification_id")
        .to_owned();
    assert_eq!(
        count_by(
            &pg,
            seeded.tenant_id,
            "lead_qualification",
            "card_id",
            card_id
        )
        .await,
        1
    );
    assert_eq!(
        count_by(
            &pg,
            seeded.tenant_id,
            "sdr_qualification",
            "conversation_id",
            conversation_id
        )
        .await,
        1
    );

    let emails_before = tenant_count(&pg, seeded.tenant_id, "email_send").await;
    let messages_before = tenant_count(&pg, seeded.tenant_id, "message").await;
    let handed = call(
        &pg,
        &seeded,
        "sdr.handover",
        json!({
            "external_id": "sdr-conv-2",
            "card_id": card_id,
            "owner_id": seeded.user_id,
            "note": "SDR handover"
        }),
    )
    .await
    .expect("sdr.handover");
    assert_eq!(handed.status, 201, "{}", handed.body);
    let h = output(&handed);
    let lead_handover_id = h["lead_handover_id"]
        .as_str()
        .expect("lead_handover_id")
        .to_owned();
    let sdr_handover_id = h["sdr_handover_id"]
        .as_str()
        .expect("sdr_handover_id")
        .to_owned();
    assert_eq!(h["conversation_id"], json!(conversation_id));
    assert_eq!(h["card_id"], json!(card_id));
    assert_eq!(
        h["qualification_id"].as_str(),
        Some(lead_qualification_id.as_str())
    );
    assert_eq!(
        h["sdr_qualification_id"].as_str(),
        Some(sdr_qualification_id.as_str())
    );
    assert_eq!(h["score"], json!(75));
    assert_eq!(h["threshold"], json!(60));
    assert_eq!(h["band"], json!("qualified"));
    assert_eq!(h["source"], json!("merqi-site"));
    assert_eq!(h["address"], json!("sdr-lead@example.com"));
    assert_eq!(h["owner_id"], json!(seeded.user_id));
    assert_eq!(h["note"], json!("SDR handover"));
    assert_eq!(h["no_outbound_send"], json!(true));
    assert_eq!(h["deduplicated"], json!(false));
    assert_eq!(
        count_by(&pg, seeded.tenant_id, "lead_handover", "card_id", card_id).await,
        1
    );
    assert_eq!(
        count_by(
            &pg,
            seeded.tenant_id,
            "sdr_handover",
            "conversation_id",
            conversation_id
        )
        .await,
        1
    );

    let (meta, _version) = card_state(&pg, seeded.tenant_id, card_id).await;
    assert_eq!(
        meta["lead_handover_id"].as_str(),
        Some(lead_handover_id.as_str())
    );
    assert_eq!(
        meta["sdr_handover_id"].as_str(),
        Some(sdr_handover_id.as_str())
    );
    assert_eq!(meta["qualification_score"], json!(75));
    assert_eq!(meta["qualification_band"], json!("qualified"));
    assert_eq!(meta["handover_owner_id"], json!(seeded.user_id));

    let body: String =
        sqlx::query_scalar("SELECT body FROM comment WHERE tenant_id = $1 AND card_id = $2")
            .bind(seeded.tenant_id)
            .bind(card_id)
            .fetch_one(&pg.super_pool)
            .await
            .expect("SDR handover comment");
    assert!(body.contains("75/60"), "{body}");
    assert!(body.contains("budget confirmed"), "{body}");
    assert!(body.contains(&conversation_id.to_string()), "{body}");

    let event_type: String = sqlx::query_scalar(
        "SELECT type FROM event
          WHERE tenant_id = $1 AND aggregate_type = 'card' AND aggregate_id = $2
          ORDER BY seq DESC
          LIMIT 1",
    )
    .bind(seeded.tenant_id)
    .bind(card_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("SDR handover card event");
    assert_eq!(
        event_type, "card.updated",
        "sdr.handover emits card.updated for the lead card"
    );

    // The existing lead seam reads the very handover row the SDR procedure wrote.
    let by_card = call(
        &pg,
        &seeded,
        "lead.handover_get",
        json!({"card_id": card_id}),
    )
    .await
    .expect("lead.handover_get");
    assert_eq!(by_card.status, 200, "{}", by_card.body);
    assert_eq!(
        output(&by_card)["handover_id"].as_str(),
        Some(lead_handover_id.as_str())
    );

    let comments_before = comment_count(&pg, seeded.tenant_id, card_id).await;
    let events_before = tenant_count(&pg, seeded.tenant_id, "event").await;
    let repeat = call(
        &pg,
        &seeded,
        "sdr.handover",
        json!({"external_id": "sdr-conv-2", "owner_id": seeded.user_id}),
    )
    .await
    .expect("repeat sdr.handover");
    assert_eq!(repeat.status, 200, "{}", repeat.body);
    assert_eq!(output(&repeat)["deduplicated"], json!(true));
    assert_eq!(
        output(&repeat)["sdr_handover_id"].as_str(),
        Some(sdr_handover_id.as_str())
    );
    assert_eq!(
        output(&repeat)["lead_handover_id"].as_str(),
        Some(lead_handover_id.as_str())
    );
    assert_eq!(
        count_by(
            &pg,
            seeded.tenant_id,
            "sdr_handover",
            "conversation_id",
            conversation_id
        )
        .await,
        1
    );
    assert_eq!(
        count_by(&pg, seeded.tenant_id, "lead_handover", "card_id", card_id).await,
        1
    );
    assert_eq!(
        comment_count(&pg, seeded.tenant_id, card_id).await,
        comments_before,
        "a repeat handover writes no second comment"
    );
    assert_eq!(
        tenant_count(&pg, seeded.tenant_id, "event").await,
        events_before,
        "a repeat handover writes no second card event"
    );
    assert_eq!(
        tenant_count(&pg, seeded.tenant_id, "email_send").await,
        emails_before,
        "the SDR procedure issues no outbound send"
    );
    assert_eq!(
        tenant_count(&pg, seeded.tenant_id, "message").await,
        messages_before,
        "the SDR procedure writes no outbound message"
    );
}

/// @verify=WVE.1.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn wve_1_2_unanchored_conversation_handover_resolves_card_from_qualification() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    set_sdr_policy(&pg, &seeded).await;

    // The conversation carries no card subject or meta anchor; the qualification names the card.
    let conversation_id =
        create_conversation(&pg, &seeded, "sdr-unnanchored-fallback", "web_chat").await;
    let card_id = capture_lead(&pg, &seeded, "fallback-sdr@example.com", Some(true)).await;
    let qualified = call(
        &pg,
        &seeded,
        "sdr.qualify",
        json!({
            "external_id": "sdr-unnanchored-fallback",
            "card_id": card_id,
            "criteria": passed_rule()
        }),
    )
    .await
    .expect("sdr.qualify on an unanchored conversation with an explicit card_id");
    assert_eq!(qualified.status, 201, "{}", qualified.body);

    // sdr.handover omits card_id and the conversation is still unanchored.
    let handed = call(
        &pg,
        &seeded,
        "sdr.handover",
        json!({"external_id": "sdr-unnanchored-fallback", "owner_id": seeded.user_id}),
    )
    .await
    .expect("sdr.handover resolves the card from the qualification");
    assert_eq!(handed.status, 201, "{}", handed.body);
    let h = output(&handed);
    assert_eq!(h["conversation_id"], json!(conversation_id));
    assert_eq!(h["card_id"], json!(card_id));
    assert_eq!(h["deduplicated"], json!(false));
    assert_eq!(
        count_by(
            &pg,
            seeded.tenant_id,
            "sdr_handover",
            "conversation_id",
            conversation_id
        )
        .await,
        1
    );
}

/// @verify=WVE.1.3
#[test]
fn wve_1_3_sdr_surface_declares_no_website_or_send_action() {
    let registry = registry();
    for name in [
        "sdr.conversation_export",
        "sdr.policy_get",
        "sdr.policy_set",
        "sdr.qualify",
        "sdr.handover",
    ] {
        let spec = registry
            .get(name)
            .unwrap_or_else(|| panic!("missing SDR action {name}"));
        assert_eq!(
            spec.kind,
            ActionKind::Internal,
            "{name} is a local internal action"
        );
        assert_ne!(spec.effect, Effect::Send, "{name} must never send");
    }
    assert_eq!(
        registry
            .get("sdr.policy_get")
            .expect("sdr.policy_get")
            .effect,
        Effect::Read
    );
    assert_eq!(
        registry.get("sdr.handover").expect("sdr.handover").effect,
        Effect::Write
    );
    assert!(
        registry
            .names()
            .into_iter()
            .all(|name| !name.starts_with("website.")),
        "no website.* action exists in this local build-out"
    );
}

/// @verify=WVE.1.4
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn wve_1_4_policy_is_stored_read_back_and_validated_fail_closed() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;

    let missing = call(&pg, &seeded, "sdr.policy_get", json!({}))
        .await
        .expect_err("policy_get before set");
    assert_eq!(missing.status, 404, "{}", missing.detail);

    let fail_closed = call(
        &pg,
        &seeded,
        "sdr.qualify",
        json!({"external_id": "no-conversation-yet", "criteria": passed_rule()}),
    )
    .await
    .expect_err("qualify without a policy fails closed");
    assert_eq!(fail_closed.status, 409);
    assert_eq!(fail_closed.code, "sdr_policy_missing");

    for bad in [
        json!({"qualification_threshold": 101}),
        json!({"allowed_channels": []}),
        json!({"allowed_channels": ["web_chat", "web_chat"]}),
        json!({"required_criteria": ["budget", "budget"]}),
        json!({"policy_key": "   "}),
    ] {
        let error = call(&pg, &seeded, "sdr.policy_set", bad.clone())
            .await
            .expect_err("invalid policy must be refused");
        assert_eq!(error.status, 422, "{bad}: {}", error.detail);
    }
    assert_eq!(
        tenant_count(&pg, seeded.tenant_id, "sdr_policy").await,
        0,
        "no invalid policy landed"
    );

    let created = call(
        &pg,
        &seeded,
        "sdr.policy_set",
        json!({
            "qualification_threshold": 70,
            "allowed_channels": ["web_chat", "chat"],
            "required_criteria": ["budget"]
        }),
    )
    .await
    .expect("sdr.policy_set");
    assert_eq!(created.status, 200, "{}", created.body);
    let out = output(&created);
    let policy_id = out["policy_id"].clone();
    assert_eq!(out["policy_key"], json!("default"));
    assert_eq!(out["qualification_threshold"], json!(70));
    assert_eq!(out["allowed_channels"], json!(["web_chat", "chat"]));
    assert_eq!(out["required_criteria"], json!(["budget"]));
    assert_eq!(out["no_outbound_send"], json!(true));
    assert_eq!(out["version"], json!(1));

    let read = call(&pg, &seeded, "sdr.policy_get", json!({}))
        .await
        .expect("sdr.policy_get");
    assert_eq!(read.status, 200, "{}", read.body);
    assert_eq!(output(&read)["policy_id"], policy_id);
    assert_eq!(output(&read)["qualification_threshold"], json!(70));

    let updated = call(
        &pg,
        &seeded,
        "sdr.policy_set",
        json!({
            "qualification_threshold": 55,
            "allowed_channels": ["web_chat"],
            "required_criteria": []
        }),
    )
    .await
    .expect("policy update");
    assert_eq!(updated.status, 200, "{}", updated.body);
    assert_eq!(
        output(&updated)["policy_id"],
        policy_id,
        "the same policy row is updated in place"
    );
    assert_eq!(output(&updated)["version"], json!(2));
    assert_eq!(output(&updated)["qualification_threshold"], json!(55));
    assert_eq!(tenant_count(&pg, seeded.tenant_id, "sdr_policy").await, 1);
}

/// @verify=WVE.1.5
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn wve_1_5_qualification_loop_enforces_policy_and_suppression() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    call(
        &pg,
        &seeded,
        "sdr.policy_set",
        json!({
            "qualification_threshold": 60,
            "allowed_channels": ["web_chat"],
            "required_criteria": ["budget"]
        }),
    )
    .await
    .expect("policy_set");

    // A channel the policy does not allow is refused before any qualification row.
    create_conversation(&pg, &seeded, "chat-only", "chat").await;
    let card_chat = capture_lead(&pg, &seeded, "chat-sdr@example.com", Some(true)).await;
    let channel_error = call(
        &pg,
        &seeded,
        "sdr.qualify",
        json!({"external_id": "chat-only", "card_id": card_chat, "criteria": passed_rule()}),
    )
    .await
    .expect_err("disallowed channel");
    assert_eq!(
        (channel_error.status, channel_error.code.as_str()),
        (409, "sdr_channel_not_allowed")
    );
    assert_eq!(
        count_by(
            &pg,
            seeded.tenant_id,
            "lead_qualification",
            "card_id",
            card_chat
        )
        .await,
        0
    );

    // A conversation with no card anchor and no explicit card_id is refused.
    create_conversation(&pg, &seeded, "unanchored", "web_chat").await;
    let unanchored_error = call(
        &pg,
        &seeded,
        "sdr.qualify",
        json!({"external_id": "unanchored", "criteria": passed_rule()}),
    )
    .await
    .expect_err("unanchored conversation");
    assert_eq!(
        (unanchored_error.status, unanchored_error.code.as_str()),
        (409, "sdr_conversation_unanchored")
    );

    // A policy-required criterion key is mandatory.
    let conv_missing = create_conversation(&pg, &seeded, "sdr-missing", "web_chat").await;
    let card_missing = capture_lead(&pg, &seeded, "missing-sdr@example.com", Some(true)).await;
    let rule_error = call(
        &pg,
        &seeded,
        "sdr.qualify",
        json!({
            "external_id": "sdr-missing",
            "card_id": card_missing,
            "criteria": [
                {"key": "timeline", "weight": 100, "passed": true, "evidence": "Q1 window"}
            ]
        }),
    )
    .await
    .expect_err("required criterion missing");
    assert_eq!(
        (rule_error.status, rule_error.code.as_str()),
        (422, "invalid_rule")
    );
    assert_eq!(
        count_by(
            &pg,
            seeded.tenant_id,
            "lead_qualification",
            "card_id",
            card_missing
        )
        .await,
        0
    );
    assert_eq!(
        count_by(
            &pg,
            seeded.tenant_id,
            "sdr_qualification",
            "conversation_id",
            conv_missing
        )
        .await,
        0
    );

    // A suppressed address is refused before any qualification row.
    let conv_suppressed = create_conversation(&pg, &seeded, "sdr-suppressed", "web_chat").await;
    let card_suppressed =
        capture_lead(&pg, &seeded, "suppressed-sdr@example.com", Some(true)).await;
    suppress(&pg, seeded.tenant_id, "suppressed-sdr@example.com").await;
    let suppressed_error = call(
        &pg,
        &seeded,
        "sdr.qualify",
        json!({
            "external_id": "sdr-suppressed",
            "card_id": card_suppressed,
            "criteria": passed_rule()
        }),
    )
    .await
    .expect_err("suppressed lead");
    assert_eq!(
        (suppressed_error.status, suppressed_error.code.as_str()),
        (409, "lead_suppressed")
    );
    assert_eq!(
        count_by(
            &pg,
            seeded.tenant_id,
            "lead_qualification",
            "card_id",
            card_suppressed
        )
        .await,
        0
    );
    assert_eq!(
        count_by(
            &pg,
            seeded.tenant_id,
            "sdr_qualification",
            "conversation_id",
            conv_suppressed
        )
        .await,
        0
    );

    // Malformed rules are refused with 422 and write nothing.
    for bad in [
        json!([]),
        json!([{"key": "budget", "weight": 0, "passed": true, "evidence": "yes"}]),
        json!([{"key": "budget", "weight": 10, "passed": true, "evidence": "  "}]),
        json!([
            {"key": "budget", "weight": 10, "passed": true, "evidence": "yes"},
            {"key": "budget", "weight": 20, "passed": false, "evidence": "no"}
        ]),
    ] {
        let error = call(
            &pg,
            &seeded,
            "sdr.qualify",
            json!({"external_id": "sdr-missing", "card_id": card_missing, "criteria": bad}),
        )
        .await
        .expect_err("invalid rule");
        assert_eq!(error.status, 422, "{}", error.detail);
    }
    assert_eq!(
        count_by(
            &pg,
            seeded.tenant_id,
            "lead_qualification",
            "card_id",
            card_missing
        )
        .await,
        0
    );
}

/// @verify=WVE.1.6
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn wve_1_6_handover_refuses_no_consent_unqualified_suppressed_and_self_approval() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    call(
        &pg,
        &seeded,
        "sdr.policy_set",
        json!({"qualification_threshold": 60}),
    )
    .await
    .expect("policy_set");

    // No consent: qualified but refused at handover; zero handover rows, card unchanged.
    let conv_no_consent = create_conversation(&pg, &seeded, "conv-no-consent", "web_chat").await;
    let card_no_consent =
        capture_lead(&pg, &seeded, "no-consent-sdr@example.com", Some(false)).await;
    let qualified = call(
        &pg,
        &seeded,
        "sdr.qualify",
        json!({
            "external_id": "conv-no-consent",
            "card_id": card_no_consent,
            "criteria": passed_rule()
        }),
    )
    .await
    .expect("qualify unconsented");
    assert_eq!(output(&qualified)["consent_to_contact"], json!(false));
    let before = card_state(&pg, seeded.tenant_id, card_no_consent).await;
    let error = call(
        &pg,
        &seeded,
        "sdr.handover",
        json!({
            "external_id": "conv-no-consent",
            "card_id": card_no_consent,
            "owner_id": seeded.user_id
        }),
    )
    .await
    .expect_err("consent required");
    assert_eq!(
        (error.status, error.code.as_str()),
        (409, "lead_consent_required")
    );
    assert_eq!(
        count_by(
            &pg,
            seeded.tenant_id,
            "lead_handover",
            "card_id",
            card_no_consent
        )
        .await,
        0
    );
    assert_eq!(
        count_by(
            &pg,
            seeded.tenant_id,
            "sdr_handover",
            "conversation_id",
            conv_no_consent
        )
        .await,
        0
    );
    assert_eq!(
        card_state(&pg, seeded.tenant_id, card_no_consent).await,
        before
    );

    // Unqualified band refused.
    let conv_unqualified = create_conversation(&pg, &seeded, "conv-unqualified", "web_chat").await;
    let card_unqualified =
        capture_lead(&pg, &seeded, "unqualified-sdr@example.com", Some(true)).await;
    let low_rule = json!([
        {"key": "budget", "weight": 90, "passed": false, "evidence": "no budget"},
        {"key": "source", "weight": 10, "passed": true, "evidence": "web_chat"}
    ]);
    let low = call(
        &pg,
        &seeded,
        "sdr.qualify",
        json!({
            "external_id": "conv-unqualified",
            "card_id": card_unqualified,
            "criteria": low_rule
        }),
    )
    .await
    .expect("qualify low");
    assert_eq!(output(&low)["band"], json!("unqualified"));
    let error = call(
        &pg,
        &seeded,
        "sdr.handover",
        json!({
            "external_id": "conv-unqualified",
            "card_id": card_unqualified,
            "owner_id": seeded.user_id
        }),
    )
    .await
    .expect_err("unqualified band");
    assert_eq!(
        (error.status, error.code.as_str()),
        (409, "lead_unqualified")
    );
    assert_eq!(
        count_by(
            &pg,
            seeded.tenant_id,
            "lead_handover",
            "card_id",
            card_unqualified
        )
        .await,
        0
    );
    assert_eq!(
        count_by(
            &pg,
            seeded.tenant_id,
            "sdr_handover",
            "conversation_id",
            conv_unqualified
        )
        .await,
        0
    );

    // Suppressed after qualification refused.
    let _conv_suppressed = create_conversation(&pg, &seeded, "conv-suppressed", "web_chat").await;
    let card_suppressed = capture_lead(&pg, &seeded, "later-sdr@example.com", Some(true)).await;
    call(
        &pg,
        &seeded,
        "sdr.qualify",
        json!({
            "external_id": "conv-suppressed",
            "card_id": card_suppressed,
            "criteria": passed_rule()
        }),
    )
    .await
    .expect("qualify");
    suppress(&pg, seeded.tenant_id, "later-sdr@example.com").await;
    let error = call(
        &pg,
        &seeded,
        "sdr.handover",
        json!({
            "external_id": "conv-suppressed",
            "card_id": card_suppressed,
            "owner_id": seeded.user_id
        }),
    )
    .await
    .expect_err("suppressed at handover");
    assert_eq!(
        (error.status, error.code.as_str()),
        (409, "lead_suppressed")
    );
    assert_eq!(
        count_by(
            &pg,
            seeded.tenant_id,
            "lead_handover",
            "card_id",
            card_suppressed
        )
        .await,
        0
    );

    // Owner is not an active tenant member refused.
    let _conv_owner = create_conversation(&pg, &seeded, "conv-owner", "web_chat").await;
    let card_owner = capture_lead(&pg, &seeded, "owner-sdr@example.com", Some(true)).await;
    call(
        &pg,
        &seeded,
        "sdr.qualify",
        json!({
            "external_id": "conv-owner",
            "card_id": card_owner,
            "criteria": passed_rule()
        }),
    )
    .await
    .expect("qualify");
    let outsider: Uuid = sqlx::query_scalar(
        "INSERT INTO app_user (oidc_subject, email, display_name)
         VALUES ($1, $2, $3) RETURNING id",
    )
    .bind(format!("dev:outsider-{}", Uuid::now_v7()))
    .bind("outsider-sdr@dev.invalid")
    .bind("Outsider")
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert outsider");
    let error = call(
        &pg,
        &seeded,
        "sdr.handover",
        json!({
            "external_id": "conv-owner",
            "card_id": card_owner,
            "owner_id": outsider
        }),
    )
    .await
    .expect_err("non-member owner");
    assert_eq!(
        (error.status, error.code.as_str()),
        (422, "owner_not_member")
    );
    assert_eq!(
        count_by(
            &pg,
            seeded.tenant_id,
            "lead_handover",
            "card_id",
            card_owner
        )
        .await,
        0
    );

    // No self-approval: a machine/agent principal cannot name itself as the handover owner.
    let error = call_as(
        &pg,
        &seeded,
        "sdr.handover",
        json!({
            "external_id": "conv-owner",
            "card_id": card_owner,
            "owner_id": seeded.user_id
        }),
        "service",
        seeded.user_id,
    )
    .await
    .expect_err("machine self-approval");
    assert_eq!(
        (error.status, error.code.as_str()),
        (409, "sdr_self_approval")
    );
    assert_eq!(
        count_by(
            &pg,
            seeded.tenant_id,
            "lead_handover",
            "card_id",
            card_owner
        )
        .await,
        0
    );

    // The conversation with no qualification is refused fail-closed.
    let conv_no_qual = create_conversation(&pg, &seeded, "conv-no-qual", "web_chat").await;
    let card_no_qual = capture_lead(&pg, &seeded, "noqual-sdr@example.com", Some(true)).await;
    let error = call(
        &pg,
        &seeded,
        "sdr.handover",
        json!({
            "external_id": "conv-no-qual",
            "card_id": card_no_qual,
            "owner_id": seeded.user_id
        }),
    )
    .await
    .expect_err("no qualification");
    assert_eq!(
        (error.status, error.code.as_str()),
        (409, "sdr_not_qualified")
    );
    assert_eq!(
        count_by(
            &pg,
            seeded.tenant_id,
            "sdr_handover",
            "conversation_id",
            conv_no_qual
        )
        .await,
        0
    );
    assert_eq!(
        count_by(
            &pg,
            seeded.tenant_id,
            "lead_handover",
            "card_id",
            card_no_qual
        )
        .await,
        0
    );
}

/// @verify=WVE.1.6
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn wve_1_6_existing_lead_handover_link_path_fails_closed() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    set_sdr_policy(&pg, &seeded).await;

    // Qualified + consented with a pre-existing direct lead.handover: the SDR procedure links
    // the one immutable row and reports the link as deduplicated without rewriting the card.
    let ok =
        prepare_qualified_lead_with_handover(&pg, &seeded, "conv-link-ok", "link-ok@example.com")
            .await;
    let (meta_before, version_before) = card_state(&pg, seeded.tenant_id, ok.card_id).await;
    let linked = call(
        &pg,
        &seeded,
        "sdr.handover",
        json!({
            "external_id": "conv-link-ok",
            "card_id": ok.card_id,
            "owner_id": seeded.user_id
        }),
    )
    .await
    .expect("sdr.handover links the existing lead_handover");
    assert_eq!(linked.status, 200, "{}", linked.body);
    let out = output(&linked);
    assert_eq!(out["deduplicated"], json!(true));
    assert_eq!(
        out["lead_handover_id"].as_str(),
        Some(ok.lead_handover_id.as_str())
    );
    assert_eq!(
        out["qualification_id"].as_str(),
        Some(ok.lead_qualification_id.as_str())
    );
    assert_eq!(
        out["sdr_qualification_id"].as_str(),
        Some(ok.sdr_qualification_id.as_str())
    );
    assert_eq!(out["card_id"], json!(ok.card_id));
    assert_eq!(out["no_outbound_send"], json!(true));
    assert_eq!(
        count_by(
            &pg,
            seeded.tenant_id,
            "lead_handover",
            "card_id",
            ok.card_id
        )
        .await,
        1
    );
    assert_eq!(
        count_by(
            &pg,
            seeded.tenant_id,
            "sdr_handover",
            "conversation_id",
            ok.conversation_id
        )
        .await,
        1
    );
    assert_eq!(
        card_state(&pg, seeded.tenant_id, ok.card_id).await,
        (meta_before, version_before),
        "the link path does not rewrite the card"
    );

    // Unqualified band (a later low qualification) is refused before the link path.
    let unqualified = prepare_qualified_lead_with_handover(
        &pg,
        &seeded,
        "conv-link-unqualified",
        "link-unqualified@example.com",
    )
    .await;
    let low_rule = json!([
        {"key": "budget", "weight": 90, "passed": false, "evidence": "no budget"},
        {"key": "source", "weight": 10, "passed": true, "evidence": "web_chat"}
    ]);
    let low = call(
        &pg,
        &seeded,
        "sdr.qualify",
        json!({
            "external_id": "conv-link-unqualified",
            "card_id": unqualified.card_id,
            "criteria": low_rule
        }),
    )
    .await
    .expect("low qualification");
    assert_eq!(output(&low)["band"], json!("unqualified"));
    let low_sdr_qualification_id = output(&low)["sdr_qualification_id"]
        .as_str()
        .expect("sdr_qualification_id")
        .to_owned();
    let error = call(
        &pg,
        &seeded,
        "sdr.handover",
        json!({
            "external_id": "conv-link-unqualified",
            "card_id": unqualified.card_id,
            "sdr_qualification_id": low_sdr_qualification_id,
            "owner_id": seeded.user_id
        }),
    )
    .await
    .expect_err("unqualified band on the link path");
    assert_eq!(
        (error.status, error.code.as_str()),
        (409, "lead_unqualified")
    );
    assert_eq!(
        count_by(
            &pg,
            seeded.tenant_id,
            "sdr_handover",
            "conversation_id",
            unqualified.conversation_id
        )
        .await,
        0
    );
    assert_eq!(
        count_by(
            &pg,
            seeded.tenant_id,
            "lead_handover",
            "card_id",
            unqualified.card_id
        )
        .await,
        1
    );

    // Consent withdrawn after the pre-existing handover is refused before the link path.
    let consent = prepare_qualified_lead_with_handover(
        &pg,
        &seeded,
        "conv-link-consent",
        "link-consent@example.com",
    )
    .await;
    withdraw_consent(&pg, seeded.tenant_id, consent.card_id).await;
    let error = call(
        &pg,
        &seeded,
        "sdr.handover",
        json!({
            "external_id": "conv-link-consent",
            "card_id": consent.card_id,
            "owner_id": seeded.user_id
        }),
    )
    .await
    .expect_err("withdrawn consent on the link path");
    assert_eq!(
        (error.status, error.code.as_str()),
        (409, "lead_consent_required")
    );
    assert_eq!(
        count_by(
            &pg,
            seeded.tenant_id,
            "sdr_handover",
            "conversation_id",
            consent.conversation_id
        )
        .await,
        0
    );
    assert_eq!(
        count_by(
            &pg,
            seeded.tenant_id,
            "lead_handover",
            "card_id",
            consent.card_id
        )
        .await,
        1
    );

    // Suppressed after the pre-existing handover is refused before the link path.
    let suppressed = prepare_qualified_lead_with_handover(
        &pg,
        &seeded,
        "conv-link-suppressed",
        "link-suppressed@example.com",
    )
    .await;
    suppress(&pg, seeded.tenant_id, "link-suppressed@example.com").await;
    let error = call(
        &pg,
        &seeded,
        "sdr.handover",
        json!({
            "external_id": "conv-link-suppressed",
            "card_id": suppressed.card_id,
            "owner_id": seeded.user_id
        }),
    )
    .await
    .expect_err("suppressed lead on the link path");
    assert_eq!(
        (error.status, error.code.as_str()),
        (409, "lead_suppressed")
    );
    assert_eq!(
        count_by(
            &pg,
            seeded.tenant_id,
            "sdr_handover",
            "conversation_id",
            suppressed.conversation_id
        )
        .await,
        0
    );
    assert_eq!(
        count_by(
            &pg,
            seeded.tenant_id,
            "lead_handover",
            "card_id",
            suppressed.card_id
        )
        .await,
        1
    );

    // A machine principal naming itself as owner is refused before the link path.
    let self_owned = prepare_qualified_lead_with_handover(
        &pg,
        &seeded,
        "conv-link-self",
        "link-self@example.com",
    )
    .await;
    let error = call_as(
        &pg,
        &seeded,
        "sdr.handover",
        json!({
            "external_id": "conv-link-self",
            "card_id": self_owned.card_id,
            "owner_id": seeded.user_id
        }),
        "service",
        seeded.user_id,
    )
    .await
    .expect_err("machine self-owner on the link path");
    assert_eq!(
        (error.status, error.code.as_str()),
        (409, "sdr_self_approval")
    );
    assert_eq!(
        count_by(
            &pg,
            seeded.tenant_id,
            "sdr_handover",
            "conversation_id",
            self_owned.conversation_id
        )
        .await,
        0
    );
    assert_eq!(
        count_by(
            &pg,
            seeded.tenant_id,
            "lead_handover",
            "card_id",
            self_owned.card_id
        )
        .await,
        1
    );

    // A pre-existing handover that snapshots a different lead_qualification is not linked.
    let conflict_conv = create_conversation(&pg, &seeded, "conv-link-conflict", "web_chat").await;
    let conflict_card = capture_lead(&pg, &seeded, "link-conflict@example.com", Some(true)).await;
    let first = call(
        &pg,
        &seeded,
        "sdr.qualify",
        json!({
            "external_id": "conv-link-conflict",
            "card_id": conflict_card,
            "criteria": passed_rule()
        }),
    )
    .await
    .expect("first SDR qualification");
    assert_eq!(first.status, 201, "{}", first.body);
    let first_lead_qualification_id = Uuid::parse_str(
        output(&first)["qualification_id"]
            .as_str()
            .expect("qualification_id"),
    )
    .expect("qualification uuid");
    let second = call(
        &pg,
        &seeded,
        "sdr.qualify",
        json!({
            "external_id": "conv-link-conflict",
            "card_id": conflict_card,
            "criteria": passed_rule()
        }),
    )
    .await
    .expect("second SDR qualification");
    assert_eq!(second.status, 201, "{}", second.body);
    let second_sdr_qualification_id = output(&second)["sdr_qualification_id"]
        .as_str()
        .expect("sdr_qualification_id")
        .to_owned();
    let direct = call(
        &pg,
        &seeded,
        "lead.handover",
        json!({
            "card_id": conflict_card,
            "qualification_id": first_lead_qualification_id,
            "owner_id": seeded.user_id
        }),
    )
    .await
    .expect("direct lead.handover on the first qualification");
    assert_eq!(direct.status, 201, "{}", direct.body);
    let error = call(
        &pg,
        &seeded,
        "sdr.handover",
        json!({
            "external_id": "conv-link-conflict",
            "card_id": conflict_card,
            "sdr_qualification_id": second_sdr_qualification_id,
            "owner_id": seeded.user_id
        }),
    )
    .await
    .expect_err("mismatched lead_handover on the link path");
    assert_eq!(
        (error.status, error.code.as_str()),
        (409, "sdr_handover_conflict")
    );
    assert_eq!(
        count_by(
            &pg,
            seeded.tenant_id,
            "sdr_handover",
            "conversation_id",
            conflict_conv
        )
        .await,
        0
    );
    assert_eq!(
        count_by(
            &pg,
            seeded.tenant_id,
            "lead_handover",
            "card_id",
            conflict_card
        )
        .await,
        1
    );
}

/// @verify=WVE.1.7
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn wve_1_7_sdr_records_are_tenant_isolated() {
    let pg = support::Pg::fresh().await;
    let a = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let b = support::seed(&pg, "dev-b", "bob", "Bob").await;

    call(
        &pg,
        &a,
        "sdr.policy_set",
        json!({"qualification_threshold": 60}),
    )
    .await
    .expect("A policy");
    create_conversation(&pg, &a, "shared-conv", "web_chat").await;
    let card_a = capture_lead(&pg, &a, "isolated-sdr@example.com", Some(true)).await;
    call(
        &pg,
        &a,
        "sdr.qualify",
        json!({"external_id": "shared-conv", "card_id": card_a, "criteria": passed_rule()}),
    )
    .await
    .expect("A qualify");
    let handed = call(
        &pg,
        &a,
        "sdr.handover",
        json!({"external_id": "shared-conv", "card_id": card_a, "owner_id": a.user_id}),
    )
    .await
    .expect("A handover");
    assert_eq!(handed.status, 201, "{}", handed.body);
    let export = call(
        &pg,
        &a,
        "sdr.conversation_export",
        json!({"external_id": "shared-conv"}),
    )
    .await
    .expect("A export");
    assert_eq!(export.status, 201, "{}", export.body);
    let conversation_id = Uuid::parse_str(
        output(&export)["conversation_id"]
            .as_str()
            .expect("conversation_id"),
    )
    .expect("conversation uuid");

    // Tenant B sees none of A's policy, conversation, qualification or handover.
    let missing = call(&pg, &b, "sdr.policy_get", json!({}))
        .await
        .expect_err("B policy_get");
    assert_eq!(missing.status, 404);
    let no_conversation = call(
        &pg,
        &b,
        "sdr.conversation_export",
        json!({"external_id": "shared-conv"}),
    )
    .await
    .expect_err("B export by external id");
    assert_eq!(no_conversation.status, 404);
    let no_export = call(
        &pg,
        &b,
        "sdr.conversation_export",
        json!({"conversation_id": conversation_id}),
    )
    .await
    .expect_err("B export by id");
    assert_eq!(no_export.status, 404);

    call(
        &pg,
        &b,
        "sdr.policy_set",
        json!({"qualification_threshold": 60}),
    )
    .await
    .expect("B policy");
    let b_policy = call(&pg, &b, "sdr.policy_get", json!({}))
        .await
        .expect("B policy_get");
    assert_eq!(b_policy.status, 200, "{}", b_policy.body);
    let qualify_b = call(
        &pg,
        &b,
        "sdr.qualify",
        json!({"conversation_id": conversation_id, "criteria": passed_rule()}),
    )
    .await
    .expect_err("B qualify A conversation");
    assert_eq!(qualify_b.status, 404, "{}", qualify_b.detail);
    let handover_b = call(
        &pg,
        &b,
        "sdr.handover",
        json!({"conversation_id": conversation_id, "owner_id": b.user_id}),
    )
    .await
    .expect_err("B handover A conversation");
    assert_eq!(handover_b.status, 404, "{}", handover_b.detail);

    // FORCE RLS hides every SDR table from the schema owner without a tenant scope.
    let mut owner_sees = Vec::new();
    for table in [
        "sdr_policy",
        "sdr_conversation_export",
        "sdr_qualification",
        "sdr_handover",
    ] {
        let sql = format!("SELECT count(*)::bigint FROM {table}");
        let visible: i64 = sqlx::query_scalar(sqlx::AssertSqlSafe(sql))
            .fetch_one(&pg.owner)
            .await
            .expect("owner read");
        owner_sees.push((table, visible));
    }
    for (table, visible) in owner_sees {
        assert_eq!(visible, 0, "FORCE RLS hides {table} from the schema owner");
    }

    assert_eq!(tenant_count(&pg, a.tenant_id, "sdr_policy").await, 1);
    assert_eq!(tenant_count(&pg, b.tenant_id, "sdr_policy").await, 1);
    assert_eq!(
        tenant_count(&pg, a.tenant_id, "sdr_conversation_export").await,
        1
    );
    assert_eq!(
        tenant_count(&pg, b.tenant_id, "sdr_conversation_export").await,
        0
    );
    assert_eq!(tenant_count(&pg, a.tenant_id, "sdr_qualification").await, 1);
    assert_eq!(tenant_count(&pg, b.tenant_id, "sdr_qualification").await, 0);
    assert_eq!(tenant_count(&pg, a.tenant_id, "sdr_handover").await, 1);
    assert_eq!(tenant_count(&pg, b.tenant_id, "sdr_handover").await, 0);
}
