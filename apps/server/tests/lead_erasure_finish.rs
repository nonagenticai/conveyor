//! `lead.erase.finish` (#4773): files, stream entries and the receipt copy, after the database part
//! of an erasure. The actions tests cover the erasure itself.
//!
//! The object store is the in-memory one. The stream part needs `REDIS_URL`, as the worker does;
//! without it that work stays open, which the test then expects.

use std::collections::BTreeSet;

use crate::common;

use conveyor_actions::integrations::objects::{Objects, key_for};
use conveyor_bus::{Bus, Envelope, GROUP_PROCESS, stream_for};
use conveyor_domain::TenantId;
use conveyor_server::{lead_erasure::receipt_key, worker};
use conveyor_store::lead_erasure::FINISH_KIND;
use serde_json::{Value, json};
use uuid::Uuid;

fn init_env() {
    // SAFETY: as in `documents_purge.rs`: set before the first call that reads them.
    unsafe {
        std::env::set_var(
            "CONVEYOR_SECRET_KEK",
            "AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA=",
        );
        if std::env::var("CONVEYOR_S3_ENDPOINT").is_err() {
            std::env::set_var("CONVEYOR_S3_BACKEND", "memory");
        }
    }
}

fn envelope(id: Uuid, topic: &str, payload: Value) -> Envelope {
    serde_json::from_value(json!({
        "id": id, "topic": topic, "from": "relay", "tenant_id": Uuid::nil(), "payload": payload,
    }))
    .expect("an envelope")
}

async fn run(
    db: &common::TestDb,
    tenant: TenantId,
    kind: &str,
    payload: Value,
) -> Result<(), String> {
    let config = conveyor_api::Config::from_lookup(|_| None).expect("a default config");
    worker::run_kind(&db.runtime, &config, None, tenant, kind, &payload)
        .await
        .map_err(|error| error.to_string())
}

async fn open(db: &common::TestDb) -> BTreeSet<String> {
    sqlx::query_scalar::<_, String>("SELECT kind FROM lead_erasure_followup WHERE state = 'open'")
        .fetch_all(&db.super_pool)
        .await
        .expect("read the open work")
        .into_iter()
        .collect()
}

/// @verify=LEADERASE.16
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_later_job_closes_what_it_has_done() {
    init_env();
    let db = common::TestDb::fresh().await;
    let tenant_id: Uuid = sqlx::query_scalar(
        "INSERT INTO tenant (slug, name) VALUES ('erase', 'Erase') RETURNING id",
    )
    .fetch_one(&db.super_pool)
    .await
    .expect("a tenant");
    let tenant = TenantId::from_uuid(tenant_id).expect("a tenant id");
    let (erasure, document, card, event) = (
        Uuid::now_v7(),
        Uuid::now_v7(),
        Uuid::now_v7(),
        Uuid::now_v7(),
    );
    let objects = Objects::from_env().expect("the object store");
    let file = key_for(tenant_id, document, &"ab".repeat(32));
    objects
        .put(&file, b"a letter".to_vec().into())
        .await
        .expect("store the file");

    // What an erasure leaves for this job.
    let mut tx = db.super_pool.begin().await.expect("begin");
    sqlx::query("SET LOCAL session_replication_role = replica")
        .execute(&mut *tx)
        .await
        .expect("no foreign keys here");
    sqlx::query(
        "INSERT INTO document (id, tenant_id, title, status, object_key)
         VALUES ($1, $2, 'Erased', 'deleted', $3)",
    )
    .bind(document)
    .bind(tenant_id)
    .bind(&file)
    .execute(&mut *tx)
    .await
    .expect("an erased document");
    sqlx::query(
        "INSERT INTO lead_erasure (id, tenant_id, subject_id, plan_code, approval_id, executed_by,
                                   erased, kept, applied_at)
         VALUES ($1, $2, $3, $4, $1, $1, '{\"card\": 1}', '{}', now())",
    )
    .bind(erasure)
    .bind(tenant_id)
    .bind(card)
    .bind("cd".repeat(32))
    .execute(&mut *tx)
    .await
    .expect("an erasure");
    sqlx::query(
        "INSERT INTO lead_erasure_item (tenant_id, erasure_id, place, row_id, outcome)
         VALUES ($1, $2, 'card', $3, 'erase')",
    )
    .bind(tenant_id)
    .bind(erasure)
    .bind(card)
    .execute(&mut *tx)
    .await
    .expect("its plan");
    for (kind, reference) in [
        ("file", format!("document:{document}")),
        ("knowledge", format!("card:{card}")),
        ("event_stream", format!("event:{event}")),
        ("receipt_copy", format!("erasure:{erasure}")),
    ] {
        sqlx::query(
            "INSERT INTO lead_erasure_followup (tenant_id, erasure_id, kind, ref)
             VALUES ($1, $2, $3, $4)",
        )
        .bind(tenant_id)
        .bind(erasure)
        .bind(kind)
        .bind(reference)
        .execute(&mut *tx)
        .await
        .expect("its later work");
    }
    tx.commit().await.expect("commit");

    let stream = stream_for(tenant_id, GROUP_PROCESS);
    let bus = match conveyor_server::bus_relay::redis_url() {
        Some(url) => Some(Bus::connect(&url).await.expect("the event stream")),
        None => None,
    };
    if let Some(bus) = &bus {
        for entry in [
            envelope(
                event,
                "work.requested",
                json!({"note": "the deleted event"}),
            ),
            envelope(Uuid::now_v7(), "work.requested", json!({"card_id": card})),
            envelope(Uuid::now_v7(), "lead.erased", json!({"card_ids": [card]})),
            envelope(
                Uuid::now_v7(),
                "work.requested",
                json!({"card_id": Uuid::now_v7()}),
            ),
        ] {
            bus.publish(&stream, &entry, None).await.expect("publish");
        }
    }

    // The tenant has no knowledge service, so that part fails and the others do not wait for it.
    let failed = run(&db, tenant, FINISH_KIND, json!({"erasure_id": erasure}))
        .await
        .expect_err("the knowledge service is missing");
    assert!(failed.contains("knowledge"), "{failed}");
    let mut expected = BTreeSet::from(["knowledge".to_owned()]);
    if bus.is_none() {
        expected.insert("event_stream".to_owned());
    }
    assert_eq!(open(&db).await, expected);
    assert!(
        !objects.head(&file).await.expect("head"),
        "the file is gone"
    );
    let receipt = receipt_key(tenant, erasure);
    assert!(
        receipt.starts_with(&format!("tenant/{tenant_id}/")),
        "the receipt key is inside the object store's tenant prefix: {receipt}"
    );
    assert!(
        objects.head(&receipt).await.expect("head"),
        "a receipt copy"
    );
    if let Some(bus) = &bus {
        let named = bus
            .delete_matching(&stream, |text| text.contains(&card.to_string()))
            .await
            .expect("read the stream");
        assert_eq!(
            named, 1,
            "only the message about the erasure names the card"
        );
        let rest = bus.delete_matching(&stream, |_| true).await;
        assert_eq!(rest.expect("the rest"), 1, "another card's entry stayed");
    }

    // Once nothing is open the job succeeds, also a second time.
    sqlx::query(
        "UPDATE lead_erasure_followup SET state = 'done', done_at = now() WHERE state = 'open'",
    )
    .execute(&db.super_pool)
    .await
    .expect("the service is back and done");
    for _ in 0..2 {
        run(&db, tenant, FINISH_KIND, json!({"erasure_id": erasure}))
            .await
            .expect("nothing is left to do");
    }
}

/// Replies of asynchronous calls are deleted after the day they are promised for.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn expired_replies_of_asynchronous_calls_are_deleted() {
    init_env();
    let db = common::TestDb::fresh().await;
    let mut tenants = Vec::new();
    for slug in ["one", "two"] {
        let id: Uuid =
            sqlx::query_scalar("INSERT INTO tenant (slug, name) VALUES ($1, $1) RETURNING id")
                .bind(slug)
                .fetch_one(&db.super_pool)
                .await
                .expect("a tenant");
        sqlx::query(
            "INSERT INTO async_invocation (id, tenant_id, action, actor_id, input_hash, status,
                                           response_status, response_body, expires_at)
             SELECT gen_random_uuid(), $1, 'cards.get', $1, repeat('ab', 32), 'done', 200, '{}',
                    now() + step * interval '1 hour'
               FROM unnest(ARRAY[-1, 1]) AS step",
        )
        .bind(id)
        .execute(&db.super_pool)
        .await
        .expect("two replies");
        tenants.push(id);
    }
    let first = TenantId::from_uuid(tenants[0]).expect("a tenant id");
    run(&db, first, "idempotency.sweep", json!({}))
        .await
        .expect("idempotency.sweep");
    let left: Vec<(String, i64)> = sqlx::query_as(
        "SELECT t.slug, count(*) FROM async_invocation a JOIN tenant t ON t.id = a.tenant_id
          GROUP BY t.slug ORDER BY t.slug",
    )
    .fetch_all(&db.super_pool)
    .await
    .expect("count the replies");
    assert_eq!(left, [("one".to_owned(), 1), ("two".to_owned(), 2)]);
}
