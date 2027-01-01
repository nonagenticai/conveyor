//! T5 P4 — **an unmeasurable kata is not opened** (SPEC_V2 §6.3; #77).
//!
//! Opening requires a named instrument and a success threshold; a refusal names every missing
//! piece and writes no kata. A signature that already owns a live kata refuses a second open and
//! names the existing kata.

use crate::support;

use conveyor_store::begin_scoped;
use serde_json::{Value, json};

/// Count the tenant's katas INSIDE its scope. Under FORCE RLS an unscoped `pg.owner` count is
/// zero for every tenant, so an unscoped assertion would pass vacuously.
async fn kata_count(pg: &support::Pg, seeded: &support::Seeded) -> i64 {
    let mut tx = begin_scoped(&pg.owner, seeded.tenant).await.expect("scope");
    let count: i64 = sqlx::query_scalar("SELECT count(*) FROM kata WHERE tenant_id = $1")
        .bind(seeded.tenant_id)
        .fetch_one(&mut *tx)
        .await
        .expect("count katas");
    tx.commit().await.expect("commit");
    count
}

#[tokio::test]
async fn a_kata_without_an_instrument_is_not_opened() {
    let pg = support::Pg::fresh().await;
    let anchor = support::kata::kata_tenant(&pg).await;
    let instrument =
        support::kata::instrument(&pg, &anchor.seeded, &[0.5], &[0.0], &[0.5], &[0.0]).await;
    let running = support::Running::start(&pg).await;

    // No named instrument.
    let (status, body) = running
        .invoke(
            "kata.open",
            anchor.token,
            json!({
                "job_binding_id": anchor.binding_id,
                "signature": "no-instrument",
                "title": "Unmeasurable",
                "target_surface": "procedure",
                "target_ref": "process:unmeasurable",
                "target_tenant_id": anchor.target_tenant_id,
                "threshold": 0.1,
                "noise_band": 0.0,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(body["type"], "kata_not_measurable", "{body}");
    assert!(
        body["detail"]
            .as_str()
            .is_some_and(|detail| detail.contains("instrument_version_id")),
        "the refusal names the missing instrument: {body}"
    );

    // No success threshold.
    let (status, body) = running
        .invoke(
            "kata.open",
            anchor.token,
            json!({
                "job_binding_id": anchor.binding_id,
                "signature": "no-threshold",
                "title": "Unmeasurable",
                "target_surface": "procedure",
                "target_ref": "process:unmeasurable",
                "target_tenant_id": anchor.target_tenant_id,
                "instrument_version_id": instrument.version_id,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(body["type"], "kata_not_measurable", "{body}");
    assert!(
        body["detail"]
            .as_str()
            .is_some_and(|detail| detail.contains("threshold")),
        "the refusal names the missing threshold: {body}"
    );

    let count = kata_count(&pg, &anchor.seeded).await;
    assert_eq!(count, 0, "no kata exists");

    running.shutdown().await;
}

#[tokio::test]
async fn a_second_kata_for_an_open_signature_is_refused() {
    let pg = support::Pg::fresh().await;
    let anchor = support::kata::kata_tenant(&pg).await;
    let instrument =
        support::kata::instrument(&pg, &anchor.seeded, &[0.5], &[0.0], &[0.5], &[0.0]).await;
    let running = support::Running::start(&pg).await;

    let first = support::kata::open(
        &running,
        &anchor,
        instrument.version_id,
        "one-open-kata",
        "process:one",
        0.1,
    )
    .await;

    let (status, body) = running
        .invoke(
            "kata.open",
            anchor.token,
            json!({
                "job_binding_id": anchor.binding_id,
                "signature": "one-open-kata",
                "title": "A second kata for one signature",
                "target_surface": "procedure",
                "target_ref": "process:one",
                "target_tenant_id": anchor.target_tenant_id,
                "instrument_version_id": instrument.version_id,
                "threshold": 0.1,
                "noise_band": 0.0,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], "kata_signature_open", "{body}");
    assert!(
        body["detail"]
            .as_str()
            .is_some_and(|detail| detail.contains(&first)),
        "the refusal names the existing kata {first}: {body}"
    );

    let count = kata_count(&pg, &anchor.seeded).await;
    assert_eq!(count, 1, "one signature owns one open kata");

    running.shutdown().await;
}

/// A kata on an eval version opens only with a noise band, in its own field or in the prediction:
/// without one a chance result would count as an improvement.
// @verify=T11-RQ09.41
#[tokio::test]
async fn a_kata_without_a_noise_band_is_refused_and_names_it() {
    let pg = support::Pg::fresh().await;
    let anchor = support::kata::kata_tenant(&pg).await;
    let instrument =
        support::kata::instrument(&pg, &anchor.seeded, &[0.5], &[0.0], &[0.5], &[0.0]).await;
    let running = support::Running::start(&pg).await;
    let base = json!({
        "job_binding_id": anchor.binding_id,
        "signature": "no-noise-band",
        "title": "A change without a noise band",
        "target_surface": "procedure",
        "target_ref": "process:no-noise-band",
        "target_tenant_id": anchor.target_tenant_id,
        "instrument_version_id": instrument.version_id,
        "threshold": 0.1,
    });
    for (prediction, opens) in [
        (Value::Null, false),
        (json!({"statement": "the score rises"}), false),
        (json!({"noise_band": null}), false),
        (json!({"noise_band": 0.02}), true),
    ] {
        let mut input = base.clone();
        input["prediction"] = prediction.clone();
        let (status, body) = running
            .invoke("kata.open", anchor.token, input, None, None, None)
            .await;
        if opens {
            assert_eq!(status, 201, "{prediction}: {body}");
            assert_eq!(body["output"]["noise_band"], 0.02, "{body}");
        } else {
            assert_eq!(status, 422, "{prediction}: {body}");
            assert_eq!(body["type"], "kata_not_measurable", "{prediction}: {body}");
            let detail = body["detail"].as_str().unwrap_or_default();
            assert!(
                detail.contains("missing noise_band") && !detail.contains("instrument_version_id"),
                "the refusal names the band alone: {body}"
            );
        }
        assert_eq!(
            kata_count(&pg, &anchor.seeded).await,
            i64::from(opens),
            "{prediction}"
        );
    }
    running.shutdown().await;
}
