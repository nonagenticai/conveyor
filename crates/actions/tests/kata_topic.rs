//! #1308 (U10) P3 — the kata SSE topic.
//!
//! Every successful kata write appends one event on `kata:<id>` in the caller's own
//! transaction, so a kata room subscribes to its own topic instead of polling. The API admits
//! the aggregate under `kata:read`; that half is asserted in `crates/api/src/routes/events.rs`.

use crate::support;

use conveyor_store::begin_scoped;
use serde_json::{Value, json};

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

/// P3.1 — a kata write emits one event the `kata:<id>` subscriber receives.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn every_kata_write_emits_one_event_on_the_kata_topic() {
    let pg = support::Pg::fresh().await;
    let anchor = support::kata::kata_tenant(&pg).await;
    let instrument = support::kata::instrument(
        &pg,
        &anchor.seeded,
        &[1.0, 1.0],
        &[0.0, 0.0],
        &[0.5, 0.5],
        &[1.0, 1.0],
    )
    .await;
    let running = support::Running::start(&pg).await;

    let (status, body) = running
        .invoke(
            "kata.open",
            anchor.token,
            json!({
                "job_binding_id": anchor.binding_id,
                "signature": "kata-topic",
                "title": "A kata with a topic",
                "target_surface": "procedure",
                "target_ref": "process:kata-topic",
                "target_tenant_id": anchor.target_tenant_id,
                "instrument_version_id": instrument.version_id,
                "threshold": 0.05,
                "noise_band": 0.0,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let kata_id = output(&body)["id"]
        .as_str()
        .expect("the kata id")
        .to_owned();

    let (status, body) = running
        .invoke(
            "kata.observe",
            anchor.token,
            json!({
                "kata_id": kata_id,
                "observation": "the flow stalls after the third lane",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");

    let mut tx = begin_scoped(&pg.owner, anchor.seeded.tenant)
        .await
        .expect("scope");
    let events: Vec<(String, String)> = sqlx::query_as(
        "SELECT type, aggregate_type FROM event
          WHERE tenant_id = $1 AND topic = $2
          ORDER BY seq",
    )
    .bind(anchor.seeded.tenant_id)
    .bind(format!("kata:{kata_id}"))
    .fetch_all(&mut *tx)
    .await
    .expect("the kata events");
    let payload: Value = sqlx::query_scalar(
        "SELECT payload FROM event WHERE tenant_id = $1 AND topic = $2 ORDER BY seq LIMIT 1",
    )
    .bind(anchor.seeded.tenant_id)
    .bind(format!("kata:{kata_id}"))
    .fetch_one(&mut *tx)
    .await
    .expect("the open event's payload");
    tx.commit().await.expect("commit");

    let types: Vec<&str> = events.iter().map(|(kind, _)| kind.as_str()).collect();
    assert_eq!(
        types,
        vec!["kata.opened", "kata.observed"],
        "one event per successful write, in order"
    );
    assert!(
        events.iter().all(|(_, aggregate)| aggregate == "kata"),
        "every event names the kata aggregate"
    );
    assert_eq!(
        payload["kata_id"], kata_id,
        "the payload names the kata the topic already carries"
    );
}
