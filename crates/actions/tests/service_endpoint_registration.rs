//! conveyor#1725 P6: a tenant-admin registers a service destination and its sealed credential;
//! a member cannot, and nothing is written by the refused call.
//!
//! The audit and the seal are asserted on the rows, not on the response: the event names the
//! service, the destination and whether the credential moved, and the ciphertext never contains
//! the value. Validation refuses an unknown or deployment-only key, an http destination, an
//! embedded credential and an unknown input field.

mod support;

use conveyor_store::begin_scoped;
use serde_json::json;
use uuid::Uuid;

/// @verify=mig157.2 — the edge still refuses a plaintext destination.
/// @verify=bug0157.3 — the widened table check did not widen what a tenant may write.
/// @verify=CONN.P1.2 — every deployment-only key and an unknown key are refused, and `llm`
/// still lands as `inference`.
///
/// The table's check widens in `0163_tenant_service_endpoint_http_carry.sql` to carry the
/// record's legacy in-cluster `http` row (#1991); the action's validation is what keeps every NEW
/// destination https-only.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_admin_registers_a_service_endpoint_and_credential_and_a_member_cannot() {
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    support::unset_env("CONVEYOR_EXTERNAL_INFERENCE_URL");
    support::unset_env("CONVEYOR_EXTERNAL_TTS_URL");

    // Bob is a member of Alice's tenant: `seed` makes admins, so the refusal must be a real role.
    let bob_id: Uuid = sqlx::query_scalar(
        "INSERT INTO app_user (oidc_subject, email, display_name)
         VALUES ('dev:bob', 'bob@dev.invalid', 'Bob') RETURNING id",
    )
    .fetch_one(&pg.owner)
    .await
    .expect("insert bob");
    let mut tx = begin_scoped(&pg.owner, alice.tenant)
        .await
        .expect("scope the membership write");
    sqlx::query("INSERT INTO membership (tenant_id, user_id, role) VALUES ($1, $2, 'member')")
        .bind(alice.tenant_id)
        .bind(bob_id)
        .execute(&mut *tx)
        .await
        .expect("insert the member");
    tx.commit().await.expect("commit the membership");

    let running = support::Running::start(&pg).await;

    // Nothing registered yet: the typed answer names the missing leg, never a guessed host.
    let (status, body) = running
        .invoke(
            "service_endpoint.get",
            "dev:alice",
            json!({"service": "inference"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["output"]["service"], "inference");
    assert_eq!(body["output"]["source"], "unconfigured");
    assert_eq!(body["output"]["resolved_url"], json!(null));
    assert_eq!(body["output"]["credential_present"], false);
    assert_eq!(body["output"]["platform_default_url"], json!(null));

    // The admin registers both halves.
    let (status, body) = running
        .invoke(
            "service_endpoint.set",
            "dev:alice",
            json!({
                "service": "llm",
                "destination_url": "https://router.example/v1",
                "credential": "tok-secret-123",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(
        body["output"],
        json!({"service": "inference", "source": "tenant", "credential_present": true})
    );

    // The row is there under the normalised key, and the credential is sealed — never in the clear.
    let destination: String = sqlx::query_scalar(
        "SELECT destination_url FROM tenant_service_endpoint
          WHERE tenant_id = $1 AND service = 'inference'",
    )
    .bind(alice.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("read the endpoint");
    assert_eq!(destination, "https://router.example/v1");
    let ciphertext: Vec<u8> = sqlx::query_scalar(
        "SELECT ciphertext FROM secret WHERE tenant_id = $1 AND name = 'inference.token'",
    )
    .bind(alice.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("read the sealed credential");
    assert!(
        !String::from_utf8_lossy(&ciphertext).contains("tok-secret-123"),
        "the credential was stored in the clear"
    );

    // The audit names the service, the destination and that the credential moved — never the value.
    let (event_type, payload): (String, serde_json::Value) = sqlx::query_as(
        "SELECT type, payload FROM event WHERE aggregate_id = $1 ORDER BY seq DESC LIMIT 1",
    )
    .bind(alice.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("read the endpoint event");
    assert_eq!(event_type, "service_endpoint.set");
    assert_eq!(payload["service"], "inference");
    assert_eq!(payload["destination_url"], "https://router.example/v1");
    assert_eq!(payload["credential_updated"], true);
    assert!(
        !payload.to_string().contains("tok-secret-123"),
        "the event leaked the credential"
    );

    // `get` now reports the tenant leg and the sealed credential; no credential value is returned.
    let (status, body) = running
        .invoke(
            "service_endpoint.get",
            "dev:alice",
            json!({"service": "inference"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["output"]["source"], "tenant");
    assert_eq!(body["output"]["resolved_url"], "https://router.example/v1");
    assert_eq!(body["output"]["credential_present"], true);
    assert!(
        !body.to_string().contains("tok-secret-123"),
        "the response leaked the credential"
    );

    // `list` carries one row per registrable service, in vocabulary order.
    let (status, body) = running
        .invoke(
            "service_endpoint.list",
            "dev:alice",
            json!({}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let rows = body["output"]["services"]
        .as_array()
        .expect("the services array");
    assert_eq!(rows.len(), 9, "nine tenant-registrable services");
    assert_eq!(rows[0]["service"], "inference");
    assert_eq!(rows[0]["source"], "tenant");
    assert_eq!(rows[0]["resolved_url"], "https://router.example/v1");
    assert_eq!(rows[1]["service"], "tts");
    assert_eq!(rows[1]["source"], "platform");
    assert_eq!(
        rows[1]["platform_default_url"],
        "https://api.nonagentic.ai/tts/"
    );
    assert_eq!(rows[5]["service"], "vlm");
    assert_eq!(rows[6]["service"], "ocr");
    assert_eq!(rows[7]["service"], "laya");
    assert_eq!(rows[8]["service"], "jeveration");
    assert_eq!(rows[8]["source"], "unconfigured");
    assert_eq!(rows[8]["platform_default_url"], json!(null));
    for row in rows {
        for field in ["service", "source", "credential_present"] {
            assert!(
                row.get(field).is_some(),
                "every row names its {field}: {row}"
            );
        }
    }

    // A member cannot register, and nothing moves.
    let (status, body) = running
        .invoke(
            "service_endpoint.set",
            "dev:bob",
            json!({"service": "inference", "destination_url": "https://evil.example/v1"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 403, "{body}");
    let destination: String = sqlx::query_scalar(
        "SELECT destination_url FROM tenant_service_endpoint
          WHERE tenant_id = $1 AND service = 'inference'",
    )
    .bind(alice.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("read the endpoint after the refusal");
    assert_eq!(
        destination, "https://router.example/v1",
        "the member's write landed"
    );

    // Validation: an unknown key, every deployment-only key, an http URL, a credential embedded
    // in the URL and an unknown field are all refused before any write.
    for (input, code) in [
        (
            json!({"service": "gpt", "destination_url": "https://router.example/v1"}),
            "unknown_service",
        ),
        (
            json!({"service": "tts", "destination_url": "http://router.example/v1"}),
            "invalid_url",
        ),
        (
            json!({"service": "tts", "destination_url": "https://user:pass@router.example/v1"}),
            "credential_in_url",
        ),
        (
            json!({"service": "tts", "destination_url": "https://router.example/v1", "bogus": 1}),
            "unknown_field",
        ),
    ] {
        let (status, body) = running
            .invoke("service_endpoint.set", "dev:alice", input, None, None, None)
            .await;
        assert_eq!(status, 422, "{body}");
        assert_eq!(body["errors"][0]["code"], code, "{body}");
    }
    for deployment_only in [
        "webscraper",
        "media_discovery",
        "lean4",
        "scientific",
        "coding",
        "strata_rag",
    ] {
        let (status, body) = running
            .invoke(
                "service_endpoint.set",
                "dev:alice",
                json!({"service": deployment_only, "destination_url": "https://router.example/v1"}),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(status, 422, "{body}");
        assert_eq!(
            body["errors"][0]["code"], "not_registrable",
            "{deployment_only} is deployment-only: {body}"
        );
    }

    // Delete resets the destination and removes the sealed credential.
    let (status, body) = running
        .invoke(
            "service_endpoint.delete",
            "dev:alice",
            json!({"service": "inference"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["output"]["source"], "unconfigured");
    assert_eq!(body["output"]["resolved_url"], json!(null));
    assert_eq!(body["output"]["credential_present"], false);

    let rows: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM tenant_service_endpoint
          WHERE tenant_id = $1 AND service = 'inference'",
    )
    .bind(alice.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("count the deleted row");
    assert_eq!(rows, 0, "the registry row survived the delete");
    let sealed: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM secret WHERE tenant_id = $1 AND name = 'inference.token'",
    )
    .bind(alice.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("count the deleted credential");
    assert_eq!(sealed, 0, "the sealed credential survived the delete");
}

/// @verify=CONN.P1.1 — vlm and ocr join the registrable vocabulary beside the six.
///
/// Each is a normal BYO row: the tenant's own `https`, its sealed `<service>.token`, its closed
/// `model` setting, and no platform hint (no verified public route at the baseline, #2106).
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn vlm_and_ocr_are_registrable() {
    let pg = support::Pg::fresh().await;
    let _alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    support::unset_env("CONVEYOR_EXTERNAL_VLM_URL");
    support::unset_env("CONVEYOR_EXTERNAL_OCR_URL");
    let running = support::Running::start(&pg).await;

    for (service, destination, model) in [
        ("vlm", "https://vlm.byo.example/v1", "qwen2.5-vl"),
        ("ocr", "https://ocr.byo.example/v1", "tesseract-5"),
    ] {
        let secret = format!("tok-{service}-secret");
        let (status, body) = running
            .invoke(
                "service_endpoint.set",
                "dev:alice",
                json!({
                    "service": service,
                    "destination_url": destination,
                    "credential": secret,
                    "settings": {"model": model},
                }),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(status, 200, "{body}");
        assert_eq!(body["output"]["service"], service);
        assert_eq!(body["output"]["source"], "tenant");
        assert_eq!(body["output"]["credential_present"], true);

        let (status, body) = running
            .invoke(
                "service_endpoint.get",
                "dev:alice",
                json!({"service": service}),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(status, 200, "{body}");
        assert_eq!(body["output"]["source"], "tenant");
        assert_eq!(body["output"]["resolved_url"], destination);
        assert_eq!(body["output"]["credential_present"], true);
        assert_eq!(body["output"]["settings"], json!({"model": model}));
        assert_eq!(
            body["output"]["platform_default_url"],
            json!(null),
            "{service} advertises no platform hint until its route is verified"
        );
        assert!(
            !body.to_string().contains(&secret),
            "the response leaked the {service} credential: {body}"
        );
    }

    let (status, body) = running
        .invoke(
            "service_endpoint.list",
            "dev:alice",
            json!({}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let rows = body["output"]["services"]
        .as_array()
        .expect("the services array");
    let keys: Vec<&str> = rows
        .iter()
        .filter_map(|row| row["service"].as_str())
        .collect();
    assert_eq!(
        keys,
        vec![
            "inference",
            "tts",
            "asr",
            "image_gen",
            "video_gen",
            "vlm",
            "ocr",
            "laya",
            "jeveration"
        ],
        "the list returns every registrable service in vocabulary order"
    );
    let vlm = rows
        .iter()
        .find(|row| row["service"] == "vlm")
        .expect("vlm is listed");
    assert_eq!(vlm["source"], "tenant");
    assert_eq!(vlm["resolved_url"], "https://vlm.byo.example/v1");
    assert_eq!(vlm["credential_present"], true);
    assert_eq!(vlm["settings"], json!({"model": "qwen2.5-vl"}));
    let ocr = rows
        .iter()
        .find(|row| row["service"] == "ocr")
        .expect("ocr is listed");
    assert_eq!(ocr["source"], "tenant");
    assert_eq!(ocr["resolved_url"], "https://ocr.byo.example/v1");
    assert_eq!(ocr["credential_present"], true);
    assert_eq!(ocr["settings"], json!({"model": "tesseract-5"}));
    assert!(
        !body.to_string().contains("tok-vlm-secret")
            && !body.to_string().contains("tok-ocr-secret"),
        "the list leaked a credential: {body}"
    );
}

/// @verify=CONN.P2.1 — the video destination carries its provider dialect and model.
///
/// The dialect is mapping data over the one submit/poll transport (M5T §8): the registration
/// only stores it, and an unknown dialect is refused by the field error naming the key with
/// nothing written.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_video_dialect_and_model_round_trip() {
    let pg = support::Pg::fresh().await;
    let _alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    let (status, body) = running
        .invoke(
            "service_endpoint.set",
            "dev:alice",
            json!({
                "service": "video_gen",
                "destination_url": "https://video.provider.example/v1",
                "credential": "tok-video-secret",
                "settings": {"provider": "runway", "model": "gen-3"},
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["output"]["service"], "video_gen");
    assert_eq!(body["output"]["source"], "tenant");

    let (status, body) = running
        .invoke(
            "service_endpoint.get",
            "dev:alice",
            json!({"service": "video_gen"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(
        body["output"]["settings"],
        json!({"provider": "runway", "model": "gen-3"}),
        "the dialect and model round-trip with the destination"
    );
    assert_eq!(
        body["output"]["platform_default_url"],
        json!(null),
        "video_gen advertises no platform hint"
    );
    assert!(
        !body.to_string().contains("tok-video-secret"),
        "the response leaked the credential: {body}"
    );

    let (status, body) = running
        .invoke(
            "service_endpoint.list",
            "dev:alice",
            json!({}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let video = body["output"]["services"]
        .as_array()
        .expect("the list carries the services")
        .iter()
        .find(|row| row["service"] == "video_gen")
        .expect("video_gen is listed");
    assert_eq!(
        video["settings"],
        json!({"provider": "runway", "model": "gen-3"})
    );

    // An unknown provider is refused by the field error naming the key; nothing is written.
    let (status, body) = running
        .invoke(
            "service_endpoint.set",
            "dev:alice",
            json!({
                "service": "video_gen",
                "destination_url": "https://video.provider.example/v1",
                "settings": {"provider": "kling-pro", "model": "v9"},
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{body}");
    let errors = body["errors"].as_array().expect("a field error list");
    assert!(
        errors.iter().any(|error| {
            error["field"] == "settings.provider"
                && error["code"] == "invalid_setting"
                && error["detail"]
                    .as_str()
                    .is_some_and(|detail| detail.contains("provider") && detail.contains("runway"))
        }),
        "the unknown dialect is refused by name with the closed set: {body}"
    );

    let (status, body) = running
        .invoke(
            "service_endpoint.get",
            "dev:alice",
            json!({"service": "video_gen"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(
        body["output"]["settings"],
        json!({"provider": "runway", "model": "gen-3"}),
        "the refused write left the stored dialect unchanged"
    );
}

/// @verify=IMGBYO.P3.1 — image_gen is BYO only: no platform hint and no env fallback.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn image_gen_is_byo_tenant_row_only() {
    let pg = support::Pg::fresh().await;
    let _alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    support::set_env(
        "CONVEYOR_EXTERNAL_IMAGE_GEN_URL",
        "https://env-image.invalid/",
    );
    let running = support::Running::start(&pg).await;

    for action in ["service_endpoint.get", "service_endpoint.list"] {
        let input = if action == "service_endpoint.get" {
            json!({"service": "image_gen"})
        } else {
            json!({})
        };
        let (status, body) = running
            .invoke(action, "dev:alice", input, None, None, None)
            .await;
        assert_eq!(status, 200, "{action}: {body}");
        let row = if action == "service_endpoint.get" {
            body["output"].clone()
        } else {
            body["output"]["services"]
                .as_array()
                .expect("the services array")
                .iter()
                .find(|row| row["service"] == "image_gen")
                .expect("image_gen is listed")
                .clone()
        };
        assert_eq!(row["source"], "unconfigured", "{action}: {body}");
        assert_eq!(row["resolved_url"], json!(null), "{action}: {body}");
        assert_eq!(
            row["platform_default_url"],
            json!(null),
            "image_gen advertises no platform hint: {action}: {body}"
        );
    }

    let (status, body) = running
        .invoke(
            "service_endpoint.test",
            "dev:alice",
            json!({"service": "image_gen"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(
        body["output"]["source"], "unconfigured",
        "the deployment env must not resolve image_gen: {body}"
    );
    assert_eq!(body["output"]["state"], "unconfigured", "{body}");

    let destination = "https://image.byo.example/";
    let (status, body) = running
        .invoke(
            "service_endpoint.set",
            "dev:alice",
            json!({
                "service": "image_gen",
                "destination_url": destination,
                "credential": "tok-image-secret",
                "settings": {"model": "moss-image", "size": "1024x1024"},
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["output"]["service"], "image_gen");
    assert_eq!(body["output"]["source"], "tenant");
    assert_eq!(body["output"]["credential_present"], true);

    let (status, body) = running
        .invoke(
            "service_endpoint.get",
            "dev:alice",
            json!({"service": "image_gen"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["output"]["source"], "tenant");
    assert_eq!(body["output"]["resolved_url"], destination);
    assert_eq!(body["output"]["credential_present"], true);
    assert_eq!(
        body["output"]["settings"],
        json!({"model": "moss-image", "size": "1024x1024"})
    );
    assert_eq!(
        body["output"]["platform_default_url"],
        json!(null),
        "image_gen still advertises no platform hint"
    );
    assert!(
        !body.to_string().contains("tok-image-secret"),
        "the response never leaks the credential: {body}"
    );

    support::unset_env("CONVEYOR_EXTERNAL_IMAGE_GEN_URL");
}
