//! conveyor#3209 P1: the tenant BYO service registry (v1 tenant-services contract).
//!
//! A tenant admin registers one canonical service with its provider, API format, destination,
//! model and write-only token; a member cannot. Reads expose `token_present` and never the token.
//! Validation is the catalogue's per-service field/format/settings authority.

use crate::support;

use conveyor_store::begin_scoped;
use serde_json::json;
use uuid::Uuid;

/// @verify=TSVC.REGISTRATION.P1.2 @verify=CONN.P1.2 — the admin registers a canonical service, reads it back
/// without the token, and the member's refused write leaves the row untouched.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_admin_registers_a_service_endpoint_and_credential_and_a_member_cannot() {
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    support::unset_env("CONVEYOR_EXTERNAL_INFERENCE_URL");
    support::unset_env("CONVEYOR_EXTERNAL_TTS_URL");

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

    let (status, body) = running
        .invoke(
            "service_endpoint.get",
            "dev:alice",
            json!({"service": "llm_medium"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["output"]["service"], "llm_medium");
    assert_eq!(body["output"]["source"], "unconfigured");
    assert_eq!(body["output"]["destination_url"], json!(null));
    assert_eq!(body["output"]["provider"], json!(null));
    assert_eq!(body["output"]["api_format"], json!(null));
    assert_eq!(body["output"]["model"], json!(null));
    assert_eq!(body["output"]["token_present"], false);
    assert_eq!(body["output"]["settings"], json!({}));

    let (status, body) = running
        .invoke(
            "service_endpoint.set",
            "dev:alice",
            json!({
                "service": "llm_medium",
                "destination_url": "https://router.example/v1",
                "provider": "acme",
                "api_format": "openai_chat",
                "model": "model-name",
                "token": "tok-secret-123",
                "settings": {},
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["output"]["service"], "llm_medium");
    assert_eq!(body["output"]["source"], "tenant");
    assert_eq!(
        body["output"]["destination_url"],
        "https://router.example/v1"
    );
    assert_eq!(body["output"]["provider"], "acme");
    assert_eq!(body["output"]["api_format"], "openai_chat");
    assert_eq!(body["output"]["model"], "model-name");
    assert_eq!(body["output"]["token_present"], true);
    assert_eq!(body["output"]["settings"], json!({}));
    assert!(
        !body.to_string().contains("tok-secret-123"),
        "the response leaked the token: {body}"
    );

    let row: (String, String, String, String) = sqlx::query_as(
        "SELECT destination_url, provider, api_format, model FROM tenant_service_endpoint
          WHERE tenant_id = $1 AND service = 'llm_medium'",
    )
    .bind(alice.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("read the endpoint");
    assert_eq!(
        row,
        (
            "https://router.example/v1".to_owned(),
            "acme".to_owned(),
            "openai_chat".to_owned(),
            "model-name".to_owned()
        )
    );
    let ciphertext: Vec<u8> = sqlx::query_scalar(
        "SELECT ciphertext FROM secret WHERE tenant_id = $1 AND name = 'llm_medium.token'",
    )
    .bind(alice.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("read the sealed credential");
    assert!(
        !String::from_utf8_lossy(&ciphertext).contains("tok-secret-123"),
        "the credential was stored in the clear"
    );

    let (event_type, payload): (String, serde_json::Value) = sqlx::query_as(
        "SELECT type, payload FROM event WHERE aggregate_id = $1 ORDER BY seq DESC LIMIT 1",
    )
    .bind(alice.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("read the endpoint event");
    assert_eq!(event_type, "service_endpoint.set");
    assert_eq!(payload["service"], "llm_medium");
    assert_eq!(payload["destination_url"], "https://router.example/v1");
    assert_eq!(payload["token_updated"], true);
    assert!(
        !payload.to_string().contains("tok-secret-123"),
        "the event leaked the credential"
    );

    let (status, body) = running
        .invoke(
            "service_endpoint.get",
            "dev:alice",
            json!({"service": "llm_medium"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["output"]["source"], "tenant");
    assert_eq!(
        body["output"]["destination_url"],
        "https://router.example/v1"
    );
    assert_eq!(body["output"]["token_present"], true);
    assert!(!body.to_string().contains("tok-secret-123"));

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
    assert_eq!(rows.len(), 18, "eighteen canonical services");
    let keys: Vec<&str> = rows
        .iter()
        .filter_map(|row| row["service"].as_str())
        .collect();
    assert_eq!(
        keys,
        vec![
            "llm_small",
            "llm_medium",
            "llm_large",
            "decision_model",
            "embedding",
            "reranker",
            "vlm",
            "ocr",
            "asr",
            "tts",
            "image_gen",
            "video_gen",
            "unlimited_svg",
            "jeveration",
            "docling",
            "media_discovery",
            "strata_rag",
            "strata_ingest",
        ]
    );
    assert_eq!(rows[1]["service"], "llm_medium");
    assert_eq!(rows[1]["source"], "tenant");
    assert_eq!(rows[1]["destination_url"], "https://router.example/v1");
    assert_eq!(rows[9]["service"], "tts");
    assert_eq!(rows[9]["source"], "unconfigured");
    assert_eq!(rows[15]["service"], "media_discovery");
    assert_eq!(rows[15]["source"], "unconfigured");
    assert_eq!(rows[16]["service"], "strata_rag");
    assert_eq!(rows[16]["source"], "standard_dependency");

    // A member cannot register, and nothing moves.
    let (status, body) = running
        .invoke(
            "service_endpoint.set",
            "dev:bob",
            json!({
                "service": "llm_medium",
                "destination_url": "https://evil.example/v1",
                "provider": "acme",
                "api_format": "openai_chat",
                "model": "model-name",
                "token": "tok-evil",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 403, "{body}");
    let destination: String = sqlx::query_scalar(
        "SELECT destination_url FROM tenant_service_endpoint
          WHERE tenant_id = $1 AND service = 'llm_medium'",
    )
    .bind(alice.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("read the endpoint after the refusal");
    assert_eq!(destination, "https://router.example/v1");

    // Validation refusals.
    for (input, code) in [
        (
            json!({
                "service": "gpt",
                "destination_url": "https://router.example/v1",
                "provider": "acme",
                "api_format": "openai_chat",
                "model": "m",
                "token": "t"
            }),
            "unknown_service",
        ),
        (
            json!({
                "service": "llm_small",
                "destination_url": "https://router.example/v1",
                "provider": "acme",
                "api_format": "bogus",
                "model": "m",
                "token": "t"
            }),
            "invalid_format",
        ),
        (
            json!({"service": "llm_medium", "destination_url": "https://router.example/v1"}),
            "missing_required_field",
        ),
        (
            json!({
                "service": "llm_large",
                "destination_url": "https://router.example/v1",
                "provider": "acme",
                "api_format": "openai_chat",
                "model": "m"
            }),
            "token_required",
        ),
        (
            json!({
                "service": "llm_small",
                "destination_url": "http://router.example/v1",
                "provider": "acme",
                "api_format": "openai_chat",
                "model": "m",
                "token": "t"
            }),
            "destination_not_allowed",
        ),
        (
            json!({
                "service": "llm_small",
                "destination_url": "https://user:pass@router.example/v1",
                "provider": "acme",
                "api_format": "openai_chat",
                "model": "m",
                "token": "t"
            }),
            "destination_not_allowed",
        ),
        (
            json!({
                "service": "llm_small",
                "destination_url": "https://127.0.0.1/v1",
                "provider": "acme",
                "api_format": "openai_chat",
                "model": "m",
                "token": "t"
            }),
            "destination_not_allowed",
        ),
        (
            json!({
                "service": "tts",
                "destination_url": "https://tts.example/",
                "token": "t",
                "model": "tts-1",
                "settings": {"verbosity": "high"}
            }),
            "unknown_setting",
        ),
        (
            json!({
                "service": "embedding",
                "destination_url": "https://embed.example/",
                "token": "t",
                "model": "embed-1",
                "settings": {"dimensions": 0}
            }),
            "invalid_setting",
        ),
    ] {
        let (status, body) = running
            .invoke("service_endpoint.set", "dev:alice", input, None, None, None)
            .await;
        assert_eq!(status, 422, "{body}");
        assert!(
            body["errors"]
                .as_array()
                .is_some_and(|errors| errors.iter().any(|error| error["code"] == code)),
            "expected {code}: {body}"
        );
    }

    // An unknown field is refused by the closed DTO.
    let (status, body) = running
        .invoke(
            "service_endpoint.set",
            "dev:alice",
            json!({"service": "tts", "destination_url": "https://tts.example/", "bogus": 1}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{body}");

    // Delete resets the registration and removes the sealed credential.
    let (status, body) = running
        .invoke(
            "service_endpoint.delete",
            "dev:alice",
            json!({"service": "llm_medium"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["output"]["source"], "unconfigured");
    assert_eq!(body["output"]["destination_url"], json!(null));
    assert_eq!(body["output"]["token_present"], false);

    let rows: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM tenant_service_endpoint
          WHERE tenant_id = $1 AND service = 'llm_medium'",
    )
    .bind(alice.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("count the deleted row");
    assert_eq!(rows, 0, "the registry row survived the delete");
    let sealed: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM secret WHERE tenant_id = $1 AND name = 'llm_medium.token'",
    )
    .bind(alice.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("count the deleted credential");
    assert_eq!(sealed, 0, "the sealed credential survived the delete");
}

/// @verify=CONN.P1.1 — vlm and ocr are canonical BYO rows with their model at top level.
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
                    "token": secret,
                    "model": model,
                }),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(status, 200, "{body}");
        assert_eq!(body["output"]["service"], service);
        assert_eq!(body["output"]["source"], "tenant");
        assert_eq!(body["output"]["token_present"], true);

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
        assert_eq!(body["output"]["destination_url"], destination);
        assert_eq!(body["output"]["token_present"], true);
        assert_eq!(body["output"]["model"], model);
        assert_eq!(body["output"]["settings"], json!({}));
        assert!(!body.to_string().contains(&secret));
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
    assert_eq!(rows.len(), 18);
    let vlm = rows
        .iter()
        .find(|row| row["service"] == "vlm")
        .expect("vlm is listed");
    assert_eq!(vlm["source"], "tenant");
    assert_eq!(vlm["destination_url"], "https://vlm.byo.example/v1");
    assert_eq!(vlm["model"], "qwen2.5-vl");
    assert_eq!(vlm["token_present"], true);
}

/// @verify=CONN.P2.1 — video_gen carries the provider dialect at top level as a closed value set.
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
                "token": "tok-video-secret",
                "provider": "runway",
                "model": "gen-3",
                "settings": {},
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["output"]["service"], "video_gen");
    assert_eq!(body["output"]["provider"], "runway");
    assert_eq!(body["output"]["model"], "gen-3");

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
    assert_eq!(body["output"]["provider"], "runway");
    assert_eq!(body["output"]["model"], "gen-3");
    assert!(!body.to_string().contains("tok-video-secret"));

    let (status, body) = running
        .invoke(
            "service_endpoint.set",
            "dev:alice",
            json!({
                "service": "video_gen",
                "destination_url": "https://video.provider.example/v1",
                "token": "tok-video-secret",
                "provider": "kling-pro",
                "model": "v9",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{body}");
    let errors = body["errors"].as_array().expect("a field error list");
    assert!(errors.iter().any(|error| {
        error["field"] == "provider"
            && error["code"] == "invalid_field"
            && error["detail"]
                .as_str()
                .is_some_and(|detail| detail.contains("runway"))
    }));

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
    assert_eq!(body["output"]["provider"], "runway");
}

/// @verify=IMGBYO.P3.1 — image_gen is BYO only: the deployment env is ignored.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn image_gen_is_byo_tenant_row_only() {
    let pg = support::Pg::fresh().await;
    let _alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    support::set_env(
        "CONVEYOR_EXTERNAL_IMAGE_GEN_URL",
        "https://env-image.invalid/",
    );
    let running = support::Running::start(&pg).await;

    for (action, input) in [
        ("service_endpoint.get", json!({"service": "image_gen"})),
        ("service_endpoint.list", json!({})),
    ] {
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
        assert_eq!(row["destination_url"], json!(null), "{action}: {body}");
    }

    let destination = "https://image.byo.example/";
    let (status, body) = running
        .invoke(
            "service_endpoint.set",
            "dev:alice",
            json!({
                "service": "image_gen",
                "destination_url": destination,
                "token": "tok-image-secret",
                "model": "moss-image",
                "settings": {"size": "1024x1024"},
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["output"]["service"], "image_gen");
    assert_eq!(body["output"]["source"], "tenant");
    assert_eq!(body["output"]["destination_url"], destination);
    assert_eq!(body["output"]["token_present"], true);
    assert_eq!(body["output"]["model"], "moss-image");
    assert_eq!(body["output"]["settings"], json!({"size": "1024x1024"}));
    assert!(!body.to_string().contains("tok-image-secret"));

    support::unset_env("CONVEYOR_EXTERNAL_IMAGE_GEN_URL");
}

/// Non-canonical `llm` / `inference` / `laya` keys are refused as `unknown_service` by every
/// service action.
/// @verify=TSVC1.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn non_canonical_keys_are_unknown_service() {
    let pg = support::Pg::fresh().await;
    let _alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    for key in ["llm", "inference", "laya"] {
        let write = json!({
            "service": key,
            "destination_url": "https://router.example/v1",
            "provider": "acme",
            "api_format": "openai_chat",
            "model": "m",
            "token": "tok-alias-secret",
        });
        for (action, input) in [
            ("service_endpoint.get", json!({"service": key})),
            ("service_endpoint.set", write.clone()),
            ("service_endpoint.delete", json!({"service": key})),
            ("service_endpoint.test", json!({"service": key})),
        ] {
            let (status, body) = running
                .invoke(action, "dev:alice", input, None, None, None)
                .await;
            assert_eq!(status, 422, "{action} {key}: {body}");
            assert!(
                body["errors"].as_array().is_some_and(|errors| {
                    errors.iter().any(|error| {
                        error["field"] == "service" && error["code"] == "unknown_service"
                    })
                }),
                "{action} {key}: expected unknown_service, got {body}"
            );
        }
    }
}

/// @verify=TSVC.REGISTRATION.P1.2 — a canonical `decision_model` + `systemone_jev` registration
/// defaults its model and format.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn decision_defaults_resolve_to_the_canonical_row() {
    let pg = support::Pg::fresh().await;
    let _alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    let (status, body) = running
        .invoke(
            "service_endpoint.set",
            "dev:alice",
            json!({
                "service": "decision_model",
                "destination_url": "https://decision.example/v1",
                "provider": "systemone",
                "token": "tok-decision",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["output"]["service"], "decision_model");
    assert_eq!(body["output"]["api_format"], "systemone_jev");
    assert_eq!(body["output"]["model"], "jev-latest");

    let (status, body) = running
        .invoke(
            "service_endpoint.get",
            "dev:alice",
            json!({"service": "decision_model"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["output"]["source"], "tenant");
    assert_eq!(body["output"]["model"], "jev-latest");
}

/// A token-required service cannot be saved again without a token after `clear_token` removed the
/// stored secret; a subsequent token save succeeds.
/// @verify=TSVC1.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn required_token_is_required_again_after_clear() {
    let pg = support::Pg::fresh().await;
    let _alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    let write = |token: Option<&str>, clear: bool| {
        let mut body = json!({
            "service": "llm_large",
            "destination_url": "https://large.example/v1",
            "provider": "acme",
            "api_format": "openai_chat",
            "model": "large-model",
        });
        if let Some(token) = token {
            body["token"] = json!(token);
        }
        if clear {
            body["clear_token"] = json!(true);
        }
        body
    };

    let (status, body) = running
        .invoke(
            "service_endpoint.set",
            "dev:alice",
            write(Some("tok-large-1"), false),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["output"]["token_present"], true);

    let (status, body) = running
        .invoke(
            "service_endpoint.set",
            "dev:alice",
            write(None, true),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["output"]["token_present"], false);

    // clear_token itself stays allowed after the secret is gone.
    let (status, body) = running
        .invoke(
            "service_endpoint.set",
            "dev:alice",
            write(None, true),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["output"]["token_present"], false);

    let (status, body) = running
        .invoke(
            "service_endpoint.set",
            "dev:alice",
            write(None, false),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{body}");
    assert!(
        body["errors"].as_array().is_some_and(|errors| {
            errors
                .iter()
                .any(|error| error["field"] == "token" && error["code"] == "token_required")
        }),
        "{body}"
    );

    let (status, body) = running
        .invoke(
            "service_endpoint.set",
            "dev:alice",
            write(Some("tok-large-2"), false),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["output"]["token_present"], true);
    assert_eq!(
        body["output"]["destination_url"],
        "https://large.example/v1"
    );
}

/// A first save of a required-token service with `clear_token: true` is refused `token_required`:
/// clearing cannot create a tokenless required-token registration.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn clear_token_on_a_first_save_does_not_create_a_tokenless_row() {
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    let (status, body) = running
        .invoke(
            "service_endpoint.set",
            "dev:alice",
            json!({
                "service": "llm_large",
                "destination_url": "https://large.example/v1",
                "provider": "acme",
                "api_format": "openai_chat",
                "model": "large-model",
                "clear_token": true,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{body}");
    assert!(
        body["errors"].as_array().is_some_and(|errors| {
            errors
                .iter()
                .any(|error| error["field"] == "token" && error["code"] == "token_required")
        }),
        "{body}"
    );

    let rows: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM tenant_service_endpoint
          WHERE tenant_id = $1 AND service = 'llm_large'",
    )
    .bind(alice.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("count the refused endpoint row");
    assert_eq!(rows, 0, "a refused first save writes no endpoint row");
    let secrets: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM secret WHERE tenant_id = $1 AND name = 'llm_large.token'",
    )
    .bind(alice.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("count the refused secret");
    assert_eq!(secrets, 0, "a refused first save writes no secret");
}

/// @verify=TSF3.4.2 — a `service_endpoint.*` action schema refusal carries the tenant-services
/// contract code at both levels: an unknown input field is `invalid_field`, a missing required
/// field is `missing_required_field`, and the response is an RFC 9457 problem document.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn action_schema_refusal_uses_contract_codes() {
    let pg = support::Pg::fresh().await;
    let _alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    let (status, headers, body) = running
        .invoke_full(
            "service_endpoint.set",
            "dev:alice",
            json!({
                "service": "tts",
                "destination_url": "https://tts.example/",
                "not_a_field": true,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(
        headers.get("content-type").map(String::as_str),
        Some("application/problem+json"),
        "the refusal is an RFC 9457 problem: {body}"
    );
    assert_eq!(body["type"], "invalid_field", "{body}");
    let errors = body["errors"].as_array().expect("a field error list");
    assert!(
        errors
            .iter()
            .any(|error| { error["field"] == "not_a_field" && error["code"] == "invalid_field" }),
        "the unknown field error carries invalid_field: {body}"
    );

    let (status, headers, body) = running
        .invoke_full(
            "service_endpoint.set",
            "dev:alice",
            json!({
                "destination_url": "https://tts.example/",
                "token": "tok-missing-service",
                "model": "tts-1",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(
        headers.get("content-type").map(String::as_str),
        Some("application/problem+json"),
        "the refusal is an RFC 9457 problem: {body}"
    );
    assert_eq!(body["type"], "missing_required_field", "{body}");
    let errors = body["errors"].as_array().expect("a field error list");
    assert!(
        errors.iter().any(|error| {
            error["field"] == "service" && error["code"] == "missing_required_field"
        }),
        "the missing required field error carries missing_required_field: {body}"
    );

    running.shutdown().await;
}
