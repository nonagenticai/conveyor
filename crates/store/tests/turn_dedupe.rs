//! #3765 — copilot turn client-key dedupe at the store layer: key release, concurrent admission
//! and retention pruning.
//!
//! @verify=TURN-DEDUPE.3.1, TURN-DEDUPE.3.2, TURN-DEDUPE.6.1, TURN-DEDUPE.7.2

use crate::support;

use conveyor_domain::TenantId;
use conveyor_store::begin_scoped;
use conveyor_store::copilot::{self, NewTurn};
use serde_json::json;
use uuid::Uuid;

async fn conversation(pool: &sqlx::PgPool, tenant: Uuid) -> Uuid {
    let tenant_id = TenantId::from_uuid(tenant).expect("tenant");
    let mut tx = begin_scoped(pool, tenant_id)
        .await
        .expect("scope the conversation fixture");
    let conversation: Uuid =
        sqlx::query_scalar("INSERT INTO conversation (tenant_id) VALUES ($1) RETURNING id")
            .bind(tenant)
            .fetch_one(&mut *tx)
            .await
            .expect("insert conversation");
    tx.commit().await.expect("commit conversation");
    conversation
}

async fn append_streaming(db: &support::TestDb, tenant: TenantId, conversation: Uuid) -> Uuid {
    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let turn = copilot::append_turn_tx(
        &mut tx,
        tenant,
        &NewTurn {
            conversation_id: conversation,
            role: "assistant".to_owned(),
            body: String::new(),
            meta: json!({"status": "streaming"}),
            trace_id: None,
        },
    )
    .await
    .expect("append turn");
    tx.commit().await.expect("commit turn");
    turn.id
}

/// One admission attempt under the conversation row lock (the shape `append_user_turn` takes):
/// returns the winner's turn id, or the stored turn id the client key already names.
async fn admit(db: &support::TestDb, tenant: TenantId, conversation: Uuid, key: &str) -> Uuid {
    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let _ = sqlx::query("SELECT id FROM conversation WHERE tenant_id = $1 AND id = $2 FOR UPDATE")
        .bind(tenant.as_uuid())
        .bind(conversation)
        .fetch_optional(&mut *tx)
        .await
        .expect("lock the conversation row");
    if let Some(existing) = copilot::find_turn_by_client_key_tx(&mut tx, tenant, conversation, key)
        .await
        .expect("look up the key")
    {
        tx.commit().await.expect("commit");
        return existing.id;
    }
    let turn = copilot::append_turn_tx(
        &mut tx,
        tenant,
        &NewTurn {
            conversation_id: conversation,
            role: "assistant".to_owned(),
            body: String::new(),
            meta: json!({"status": "streaming"}),
            trace_id: None,
        },
    )
    .await
    .expect("append the turn");
    copilot::set_turn_client_key_tx(&mut tx, tenant, turn.id, key, "hash")
        .await
        .expect("set the key");
    tx.commit().await.expect("commit");
    turn.id
}

/// @verify=TURN-DEDUPE.3.1 — a failed turn releases the key.
#[tokio::test]
async fn failed_turn_releases_the_key() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "turn-dedupe-a").await;
    let tenant = TenantId::from_uuid(seeded.tenant).expect("tenant");
    let conversation = conversation(&db.runtime, seeded.tenant).await;
    let turn_id = append_streaming(&db, tenant, conversation).await;

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    copilot::set_turn_client_key_tx(&mut tx, tenant, turn_id, "c-fail", "hash")
        .await
        .expect("set the key");
    assert!(
        copilot::find_turn_by_client_key_tx(&mut tx, tenant, conversation, "c-fail")
            .await
            .expect("lookup")
            .is_some(),
        "the accepted turn holds its key"
    );
    copilot::release_turn_client_key_tx(&mut tx, tenant, turn_id)
        .await
        .expect("release the key");
    assert!(
        copilot::find_turn_by_client_key_tx(&mut tx, tenant, conversation, "c-fail")
            .await
            .expect("lookup")
            .is_none(),
        "a failed turn no longer holds its key"
    );
    tx.commit().await.expect("commit");
}

/// @verify=TURN-DEDUPE.3.2 — two concurrent requests with one key create exactly one turn.
#[tokio::test]
async fn concurrent_duplicate_requests_create_one_turn() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "turn-dedupe-b").await;
    let tenant = TenantId::from_uuid(seeded.tenant).expect("tenant");
    let conversation = conversation(&db.runtime, seeded.tenant).await;

    let (first, second) = tokio::join!(
        admit(&db, tenant, conversation, "c-race"),
        admit(&db, tenant, conversation, "c-race")
    );
    assert_eq!(first, second, "both callers read the same accepted turn");
    let keyed: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM conversation_turn
          WHERE conversation_id = $1 AND client_turn_id = 'c-race'",
    )
    .bind(conversation)
    .fetch_one(&db.super_pool)
    .await
    .expect("count keyed turns");
    assert_eq!(keyed, 1, "exactly one turn holds the key");
}

/// @verify=TURN-DEDUPE.6.1 — concurrent duplicate admission creates one turn and one charge.
#[tokio::test]
async fn concurrent_duplicate_admission_creates_one_turn() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "turn-dedupe-c").await;
    let tenant = TenantId::from_uuid(seeded.tenant).expect("tenant");
    let conversation = conversation(&db.runtime, seeded.tenant).await;

    let (first, second) = tokio::join!(
        admit(&db, tenant, conversation, "c-admit"),
        admit(&db, tenant, conversation, "c-admit")
    );
    assert_eq!(first, second, "the loser reads the winner's turn");
    let turns: i64 =
        sqlx::query_scalar("SELECT count(*) FROM conversation_turn WHERE conversation_id = $1")
            .bind(conversation)
            .fetch_one(&db.super_pool)
            .await
            .expect("count turns");
    assert_eq!(turns, 1, "one conversation_turn row exists");
    let events: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM usage_event WHERE tenant_id = $1 AND kind = 'turn'",
    )
    .bind(seeded.tenant)
    .fetch_one(&db.super_pool)
    .await
    .expect("count turn usage events");
    assert_eq!(events, 1, "one usage_event(kind='turn') exists");
}

/// @verify=TURN-DEDUPE.7.2 — cleanup prunes terminal keys past retention and keeps recent keys.
#[tokio::test]
async fn cleanup_prunes_terminal_keys_past_retention() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "turn-dedupe-d").await;
    let tenant = TenantId::from_uuid(seeded.tenant).expect("tenant");
    let conversation = conversation(&db.runtime, seeded.tenant).await;

    let old_turn = append_streaming(&db, tenant, conversation).await;
    let new_turn = append_streaming(&db, tenant, conversation).await;
    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    copilot::set_turn_client_key_tx(&mut tx, tenant, old_turn, "c-13", "h13")
        .await
        .expect("set old key");
    copilot::set_turn_client_key_tx(&mut tx, tenant, new_turn, "c-14", "h14")
        .await
        .expect("set new key");
    tx.commit().await.expect("commit keys");
    sqlx::query(
        "UPDATE conversation_turn
            SET meta = '{\"status\":\"completed\"}'::jsonb,
                updated_at = now() - interval '2 hours'
          WHERE id = $1",
    )
    .bind(old_turn)
    .execute(&db.super_pool)
    .await
    .expect("backdate the old turn");
    sqlx::query(
        "UPDATE conversation_turn
            SET meta = '{\"status\":\"completed\"}'::jsonb
          WHERE id = $1",
    )
    .bind(new_turn)
    .execute(&db.super_pool)
    .await
    .expect("mark the new turn completed");

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let pruned = copilot::prune_turn_client_keys_tx(&mut tx, tenant, 3600)
        .await
        .expect("prune keys");
    tx.commit().await.expect("commit prune");
    assert_eq!(pruned, 1, "only the expired key is pruned");

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    assert!(
        copilot::find_turn_by_client_key_tx(&mut tx, tenant, conversation, "c-13")
            .await
            .expect("lookup old")
            .is_none(),
        "the expired key is released"
    );
    assert!(
        copilot::find_turn_by_client_key_tx(&mut tx, tenant, conversation, "c-14")
            .await
            .expect("lookup new")
            .is_some(),
        "the recent key still replays"
    );
    tx.commit().await.expect("commit");
}
