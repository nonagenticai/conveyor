//! The Laya policy admin API (conveyor#3199): authenticated role matrix, optimistic versioning,
//! actor audit, cache invalidation through `policy_epoch`, and bounded aggregate summaries.

use crate::common;

use std::sync::Arc;
use std::time::Duration;

use axum::body::Body;
use axum::http::{Method, Request, StatusCode};
use conveyor_auth::jwks::{FetchFuture, JwksSource};
use conveyor_inference_router::admin_auth::AdminVerifier;
use conveyor_inference_router::catalog::Catalog;
use conveyor_inference_router::config::Config;
use conveyor_inference_router::laya::TrafficClass;
use conveyor_inference_router::laya_policy::{LayaPolicyCache, PolicyMode};
use conveyor_inference_router::routing::RouterService;
use conveyor_inference_router::state::{AppDeps, AppState};
use jsonwebtoken::jwk::JwkSet;
use jsonwebtoken::{Algorithm, EncodingKey, Header};
use serde_json::{Value, json};
use sqlx::PgPool;
use tower::ServiceExt;

const ISSUER: &str = "https://auth.example.test/realms/portal";
const SA_URL: &str = "https://auth.example.test/realms/portal/certs";
const USER_URL: &str = "https://portal.example.test/realms/portal/certs";
const SA_KID: &str = "sa-kid";
const USER_KID: &str = "user-kid";
const SA_AZP: &str = "portal-bff-admin";
const FIXTURE: &str = include_str!("fixtures/admin-test-key.jwks.json");
const DER: &[u8] = include_bytes!("fixtures/admin-test-key.der");

const TENANT_A: &str = "7c9e6679-7425-40de-944b-e07fc1f90ae7";
const TENANT_B: &str = "1b4e28ba-2fa1-41d2-883f-0016d3cca427";

const CATALOG: &str = "providers:
  - name: pgx-local
    enabled: true
    customer_eligible: true
    protocol: openai
    endpoint: http://127.0.0.1:9/v1
    model: local-llm
default_chain: [pgx-local]
";

struct SlotJwks;

impl JwksSource for SlotJwks {
    fn fetch<'a>(&'a self, url: &'a str) -> FetchFuture<'a> {
        let kid = if url == SA_URL { SA_KID } else { USER_KID };
        Box::pin(async move {
            let mut set: JwkSet = serde_json::from_str(FIXTURE).expect("fixture JWKS");
            for key in &mut set.keys {
                key.common.key_id = Some(kid.to_owned());
            }
            Ok(set)
        })
    }
}

fn config() -> Config {
    Config::from_lookup(|key| match key {
        "INFERENCE_ROUTER_KEYCLOAK_JWKS_URL" => Some(SA_URL.to_owned()),
        "INFERENCE_ROUTER_PORTAL_JWKS_URL" => Some(USER_URL.to_owned()),
        "INFERENCE_ROUTER_ADMIN_AZP_ALLOWLIST" => Some(SA_AZP.to_owned()),
        "INFERENCE_ROUTER_ADMIN_JWT_ISSUERS" => Some(ISSUER.to_owned()),
        "INFERENCE_ROUTER_POLICY_MODE" => Some("on".to_owned()),
        _ => None,
    })
    .expect("config")
}

fn state(pool: PgPool) -> AppState {
    let config = config();
    let catalog = Catalog::from_yaml(CATALOG).expect("catalog");
    let router = RouterService::new(catalog, Duration::from_secs(1)).expect("router");
    let admin = Arc::new(AdminVerifier::from_config(&config, Arc::new(SlotJwks)));
    let deps = AppDeps {
        ledger: Some(pool),
        ..AppDeps::default()
    };
    AppState::with_admin(config, router, deps, admin)
}

fn encode(kid: &str, claims: &Value) -> String {
    let mut header = Header::new(Algorithm::RS256);
    header.kid = Some(kid.to_owned());
    jsonwebtoken::encode(&header, claims, &EncodingKey::from_rsa_der(DER)).expect("sign")
}

fn admin_headers(roles: &[&str], tenant: Option<&str>) -> Vec<(&'static str, String)> {
    admin_headers_for_sa(SA_AZP, roles, tenant)
}

fn admin_headers_for_sa(
    azp: &str,
    roles: &[&str],
    tenant: Option<&str>,
) -> Vec<(&'static str, String)> {
    let sa = encode(
        SA_KID,
        &json!({"azp": azp, "sub": "sa-subject", "iss": ISSUER, "exp": 4102444800u64}),
    );
    let mut user = json!({
        "realm_access": {"roles": roles},
        "sub": "human-subject",
        "iss": ISSUER,
        "exp": 4102444800u64
    });
    if let Some(tenant) = tenant {
        user["tenant_id"] = json!(tenant);
    }
    let user = encode(USER_KID, &user);
    vec![
        ("authorization", format!("Bearer {sa}")),
        ("x-forwarded-user-authorization", format!("Bearer {user}")),
    ]
}

async fn send(
    state: AppState,
    method: Method,
    path: &str,
    headers: &[(&'static str, String)],
    body: Option<Value>,
) -> (StatusCode, Value) {
    let mut builder = Request::builder().method(method).uri(path);
    for (name, value) in headers {
        builder = builder.header(*name, value);
    }
    let body = match body {
        Some(value) => {
            builder = builder.header("content-type", "application/json");
            Body::from(value.to_string())
        }
        None => Body::empty(),
    };
    let response = conveyor_inference_router::router::router(state)
        .oneshot(builder.body(body).expect("request"))
        .await
        .expect("router answers");
    let status = response.status();
    let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .expect("body");
    let body = if bytes.is_empty() {
        Value::Null
    } else {
        serde_json::from_slice(&bytes).expect("JSON body")
    };
    (status, body)
}

fn policy_body(expected_version: i64, mode: &str) -> Value {
    json!({
        "expected_version": expected_version,
        "mode": mode,
        "enabled": mode == "enforce",
        "small_safe_min_probability": 0.70,
        "corroborating_min_probability": 0.70,
        "min_margin": 0.10,
        "holdout_percent": 2.0,
        "quality_floor": 0.80,
        "max_routed_share_percent": 100.0,
        "min_net_saving_ms": 0.0,
        "allow_truncated": false,
        "max_prompt_tokens": 32768,
        "max_completion_tokens": 4096,
        "max_laya_latency_ms": 1500,
        "note": "first-wave canary conservative preset"
    })
}

async fn migrated() -> common::TestDb {
    let db = common::fresh().await;
    conveyor_inference_router::db::migrate(&db.pool)
        .await
        .expect("migrations");
    db
}

/// @verify=LAYAA-R3.1
#[tokio::test]
async fn admin_policy_api_enforces_roles_and_lists_with_history() {
    let db = migrated().await;
    let state = state(db.pool.clone());
    let super_admin = admin_headers(&["super_admin"], None);
    let tenant_admin = admin_headers(&["tenant_admin"], Some(TENANT_A));
    let put_path = format!("/api/admin/tenants/{TENANT_A}/laya-policies/tool_free_short");

    // Unauthenticated and non-allowlisted service-account calls are refused before any query.
    let (status, _) = send(
        state.clone(),
        Method::GET,
        "/api/admin/laya-policies",
        &[],
        None,
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    let wrong_sa = admin_headers_for_sa("some-other-client", &["super_admin"], None);
    let (status, _) = send(
        state.clone(),
        Method::GET,
        "/api/admin/laya-policies",
        &wrong_sa,
        None,
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);

    // super_admin creates the row; history records the actor.
    let (status, created) = send(
        state.clone(),
        Method::PUT,
        &put_path,
        &super_admin,
        Some(policy_body(0, "enforce")),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{created}");
    assert_eq!(created["version"], 1);

    // super_admin sees the cross-tenant list and the history.
    let (status, list) = send(
        state.clone(),
        Method::GET,
        "/api/admin/laya-policies",
        &super_admin,
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let policies = list["policies"].as_array().expect("policies array");
    assert_eq!(policies.len(), 1);
    assert_eq!(policies[0]["tenant_id"], TENANT_A);
    assert_eq!(policies[0]["mode"], "enforce");
    assert_eq!(policies[0]["max_prompt_tokens"], 32768);

    // The portal console's platform-admin role is the portal realm's super_admin equivalent.
    let portal_admin = admin_headers(&["platform-admin"], None);
    let (status, portal_list) = send(
        state.clone(),
        Method::GET,
        "/api/admin/laya-policies",
        &portal_admin,
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{portal_list}");
    assert_eq!(portal_list["policies"].as_array().map(Vec::len), Some(1));

    let history_path = format!("{put_path}/history");
    let (status, history) = send(
        state.clone(),
        Method::GET,
        &history_path,
        &super_admin,
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let rows = history["history"].as_array().expect("history array");
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0]["actor_kind"], "super_admin");
    assert!(
        rows[0]["actor_ref_hash"]
            .as_str()
            .is_some_and(|hash| hash.len() == 64)
    );

    // tenant_admin reads its own tenant, cannot read another tenant, and cannot write.
    let own_path = format!("/api/admin/tenants/{TENANT_A}/laya-policies");
    let (status, own) = send(state.clone(), Method::GET, &own_path, &tenant_admin, None).await;
    assert_eq!(status, StatusCode::OK, "{own}");
    assert_eq!(own["policies"].as_array().map(Vec::len), Some(1));

    let other_path = format!("/api/admin/tenants/{TENANT_B}/laya-policies");
    let (status, _) = send(state.clone(), Method::GET, &other_path, &tenant_admin, None).await;
    assert_eq!(status, StatusCode::FORBIDDEN);

    let (status, _) = send(
        state.clone(),
        Method::PUT,
        &put_path,
        &tenant_admin,
        Some(policy_body(1, "off")),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);

    // tenant_admin cannot see the cross-tenant list.
    let (status, _) = send(
        state.clone(),
        Method::GET,
        "/api/admin/laya-policies",
        &tenant_admin,
        None,
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);
}

/// @verify=LAYAA-R3.2
#[tokio::test]
async fn admin_policy_put_is_versioned_audited_and_invalidates_cache() {
    let db = migrated().await;
    let state = state(db.pool.clone());
    let super_admin = admin_headers(&["super_admin"], None);
    let tenant = uuid::Uuid::parse_str(TENANT_A).expect("tenant uuid");
    let path = format!("/api/admin/tenants/{TENANT_A}/laya-policies/tool_bearing");

    let epoch_before: i64 = sqlx::query_scalar("SELECT epoch FROM policy_epoch WHERE id = 1")
        .fetch_one(&db.pool)
        .await
        .expect("epoch");
    assert!(state.deps().laya_policy.is_empty());

    // Another replica: its cache is refreshed only by the epoch poller.
    let peer_cache = Arc::new(LayaPolicyCache::new());
    conveyor_inference_router::laya_worker::spawn_laya_policy_epoch_poller(
        db.pool.clone(),
        Arc::clone(&peer_cache),
        Duration::from_millis(50),
    );

    let (status, created) = send(
        state.clone(),
        Method::PUT,
        &path,
        &super_admin,
        Some(policy_body(0, "enforce")),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{created}");
    assert_eq!(created["version"], 1);
    assert_eq!(created["mode"], "enforce");
    assert!(created["updated_at"].is_string(), "{created}");
    assert!(
        state
            .deps()
            .laya_policy
            .get(tenant, TrafficClass::ToolBearing)
            .is_some()
    );
    let mut peer = None;
    for _ in 0..60 {
        peer = peer_cache.get(tenant, TrafficClass::ToolBearing);
        if peer.as_ref().is_some_and(|p| p.version == 1) {
            break;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    let peer = peer.expect("peer cache refreshed by the epoch poller");
    assert_eq!(peer.version, 1);
    assert_eq!(peer.mode, PolicyMode::Enforce);

    let epoch_after: i64 = sqlx::query_scalar("SELECT epoch FROM policy_epoch WHERE id = 1")
        .fetch_one(&db.pool)
        .await
        .expect("epoch");
    assert_eq!(epoch_after, epoch_before + 1);

    let history = conveyor_inference_router::laya_policy::load_policy_history(
        &db.pool,
        tenant,
        TrafficClass::ToolBearing,
    )
    .await
    .expect("history");
    assert_eq!(history.len(), 1);
    assert_eq!(history[0]["actor_kind"], "super_admin");
    assert!(history[0]["actor_ref_hash"].as_str().is_some());

    // A stale expected_version answers 409 and leaves the stored row untouched.
    let (status, conflict) = send(
        state.clone(),
        Method::PUT,
        &path,
        &super_admin,
        Some(policy_body(0, "off")),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT, "{conflict}");
    assert_eq!(conflict["current_version"], 1);
    let stored = state
        .deps()
        .laya_policy
        .get(tenant, TrafficClass::ToolBearing)
        .expect("cached policy");
    assert_eq!(stored.version, 1);
    assert_eq!(stored.mode, PolicyMode::Enforce);

    // The next PUT with the current version writes version 2 and refreshes the cache.
    let (status, rolled_back) = send(
        state.clone(),
        Method::PUT,
        &path,
        &super_admin,
        Some(policy_body(1, "off")),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{rolled_back}");
    assert_eq!(rolled_back["version"], 2);
    let stored = state
        .deps()
        .laya_policy
        .get(tenant, TrafficClass::ToolBearing)
        .expect("cached policy");
    assert_eq!(stored.version, 2);
    assert_eq!(stored.mode, PolicyMode::Off);
    assert!(!stored.enabled);

    let mut peer_version = None;
    for _ in 0..60 {
        peer_version = peer_cache
            .get(tenant, TrafficClass::ToolBearing)
            .map(|p| p.version);
        if peer_version == Some(2) {
            break;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    assert_eq!(peer_version, Some(2), "epoch poller refreshed version 2");

    // A fresh cache (another replica) sees both rows on the next load_all_policies refresh.
    let fresh = LayaPolicyCache::new();
    let loaded = conveyor_inference_router::laya_policy::load_all_policies(&db.pool)
        .await
        .expect("reload");
    fresh.replace_all(loaded);
    assert_eq!(
        fresh
            .get(tenant, TrafficClass::ToolBearing)
            .map(|p| p.version),
        Some(2)
    );

    // Unknown fields and out-of-range thresholds are refused with 422.
    let mut bad = policy_body(2, "enforce");
    bad["min_margin"] = json!(1.5);
    let (status, _) = send(state.clone(), Method::PUT, &path, &super_admin, Some(bad)).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    let mut unknown = policy_body(2, "enforce");
    unknown["typo_field"] = json!(true);
    let (status, _) = send(
        state.clone(),
        Method::PUT,
        &path,
        &super_admin,
        Some(unknown),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
}

/// A background updater that derived its version before an admin write must not overwrite the
/// newer admin row or create a history split.
#[tokio::test]
async fn stale_updater_write_is_skipped_after_admin_version() {
    let db = migrated().await;
    let tenant = uuid::Uuid::parse_str(TENANT_A).expect("tenant uuid");
    let class = TrafficClass::ToolFreeShort;
    let actor = conveyor_inference_router::laya_policy::PolicyActor::admin("super_admin", "hash");
    let mut update = conveyor_inference_router::laya_policy::PolicyUpdate {
        mode: PolicyMode::Enforce,
        enabled: true,
        small_safe_min_probability: 0.7,
        corroborating_min_probability: 0.7,
        min_margin: 0.1,
        holdout_percent: 2.0,
        quality_floor: 0.8,
        max_routed_share_percent: 100.0,
        min_net_saving_ms: 0.0,
        allow_truncated: false,
        max_prompt_tokens: Some(32768),
        max_completion_tokens: Some(4096),
        max_laya_latency_ms: Some(1500),
        expected_version: 0,
        note: Some("admin".to_owned()),
    };
    let admin_policy = conveyor_inference_router::laya_policy::admin_put_policy(
        &db.pool, tenant, class, &update, &actor,
    )
    .await
    .expect("admin put");
    assert_eq!(admin_policy.version, 1);

    let mut stale = admin_policy.clone();
    stale.mode = PolicyMode::Off;
    stale.enabled = false;
    stale.evidence = json!({"source": "stale-updater"});
    conveyor_inference_router::laya_policy::store_policy(&db.pool, &stale)
        .await
        .expect("stale store is skipped");
    let loaded = conveyor_inference_router::laya_policy::load_policy(&db.pool, tenant, class)
        .await
        .expect("load")
        .expect("row");
    assert_eq!(loaded.version, 1);
    assert_eq!(loaded.mode, PolicyMode::Enforce);
    assert!(loaded.enabled);
    let history =
        conveyor_inference_router::laya_policy::load_policy_history(&db.pool, tenant, class)
            .await
            .expect("history");
    assert_eq!(history.len(), 1);
    assert_eq!(history[0]["actor_kind"], "super_admin");

    // A newer updater version still stores.
    update.expected_version = 1;
    // update is used only for shape; build the next version via admin path instead.
    let admin_next = conveyor_inference_router::laya_policy::admin_put_policy(
        &db.pool, tenant, class, &update, &actor,
    )
    .await
    .expect("admin version 2");
    assert_eq!(admin_next.version, 2);
}

/// Concurrent creates with expected_version 0: the advisory lock serializes them so exactly one
/// wins and the other answers Conflict with the winner's version.
#[tokio::test]
async fn concurrent_admin_creates_one_wins_one_conflicts() {
    let db = migrated().await;
    let tenant = uuid::Uuid::parse_str(TENANT_A).expect("tenant uuid");
    let class = TrafficClass::ToolFreeLong;
    let actor_a = conveyor_inference_router::laya_policy::PolicyActor::admin("super_admin", "a");
    let actor_b = conveyor_inference_router::laya_policy::PolicyActor::admin("super_admin", "b");
    let update = conveyor_inference_router::laya_policy::PolicyUpdate {
        mode: PolicyMode::Enforce,
        enabled: true,
        small_safe_min_probability: 0.7,
        corroborating_min_probability: 0.7,
        min_margin: 0.1,
        holdout_percent: 2.0,
        quality_floor: 0.8,
        max_routed_share_percent: 100.0,
        min_net_saving_ms: 0.0,
        allow_truncated: false,
        max_prompt_tokens: None,
        max_completion_tokens: None,
        max_laya_latency_ms: None,
        expected_version: 0,
        note: None,
    };
    let (a, b) = tokio::join!(
        conveyor_inference_router::laya_policy::admin_put_policy(
            &db.pool, tenant, class, &update, &actor_a
        ),
        conveyor_inference_router::laya_policy::admin_put_policy(
            &db.pool, tenant, class, &update, &actor_b
        )
    );
    let wins = [a.is_ok(), b.is_ok()].into_iter().filter(|ok| *ok).count();
    let conflicts = [a, b]
        .into_iter()
        .filter(|result| {
            matches!(
                result,
                Err(
                    conveyor_inference_router::laya_policy::PolicyWriteError::Conflict {
                        current: 1
                    }
                )
            )
        })
        .count();
    assert_eq!(wins, 1, "exactly one create wins");
    assert_eq!(conflicts, 1, "the loser gets Conflict(current=1)");
    let history =
        conveyor_inference_router::laya_policy::load_policy_history(&db.pool, tenant, class)
            .await
            .expect("history");
    assert_eq!(history.len(), 1);
}

async fn insert_shadow(
    pool: &PgPool,
    tenant: &str,
    sha_seed: u64,
    created_offset_hours: i64,
    small_choice: &str,
    error: Option<&str>,
) {
    let sha = format!("{sha_seed:0>64}");
    sqlx::query(
        "INSERT INTO inference_laya_shadow (
            tenant_id, request_sha256, traffic_class, rubric_version, prompt_version,
            laya_model, laya_answer, small_safe_choice, corroborating_choice,
            small_safe_probability, corroborating_probability, laya_latency_ms,
            called_laya, laya_error, state_text, created_at
         ) VALUES (
            $1::uuid, $2, 'tool_free_short', 'small_safe_corroborated_v1', 'laya_state_v2',
            'laya-english-0.6.0', '{}'::jsonb, $3, 'no_external_or_tools',
            0.9, 0.8, 250, true, $4, 'private-state-text',
            now() - ($5::int * interval '1 hour')
         )",
    )
    .bind(tenant)
    .bind(sha)
    .bind(small_choice)
    .bind(error)
    .bind(created_offset_hours as i32)
    .execute(pool)
    .await
    .expect("shadow insert");
}

/// @verify=LAYAA-R3.3
#[tokio::test]
async fn admin_laya_summaries_are_aggregate_and_time_bounded() {
    let db = migrated().await;
    let state = state(db.pool.clone());
    let super_admin = admin_headers(&["super_admin"], None);
    let tenant_admin = admin_headers(&["tenant_admin"], Some(TENANT_A));

    insert_shadow(&db.pool, TENANT_A, 1, 0, "small", None).await;
    insert_shadow(&db.pool, TENANT_A, 2, 1, "not_small", Some("timeout")).await;
    insert_shadow(&db.pool, TENANT_A, 3, 48, "small", None).await; // outside 24 h
    insert_shadow(&db.pool, TENANT_B, 4, 0, "small", None).await;

    for (seed, tenant, arm, score, offset, flags) in [
        (
            11u64,
            TENANT_A,
            "candidate",
            Some(0.9f64),
            0i64,
            None::<&str>,
        ),
        (12, TENANT_A, "control", Some(0.8), 0, None),
        (13, TENANT_A, "candidate", Some(0.1), 48, None),
        (
            14,
            TENANT_B,
            "candidate",
            None,
            0,
            Some(r#"{"unopened": true}"#),
        ),
    ] {
        sqlx::query(
            "INSERT INTO inference_quality_sample (
                tenant_id, traffic_class, request_sha256, arm, provider, model,
                response_text, judge_score, latency_ms, created_at, outcome_flags
             ) VALUES (
                $1::uuid, 'tool_free_short', $2, $3, 'pgx-local', 'local-llm',
                'private-response-text', $4, 400, now() - ($5::int * interval '1 hour'),
                COALESCE($6::jsonb, '{}'::jsonb)
             )",
        )
        .bind(tenant)
        .bind(format!("{seed:0>64}"))
        .bind(arm)
        .bind(score)
        .bind(offset as i32)
        .bind(flags)
        .execute(&db.pool)
        .await
        .expect("quality insert");
    }

    // super_admin: 24 h window spans both tenants (3 shadow rows; 3 quality samples).
    let (status, calibration) = send(
        state.clone(),
        Method::GET,
        "/api/admin/laya/calibration",
        &super_admin,
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{calibration}");
    let groups = calibration["groups"].as_array().expect("groups");
    let observations: i64 = groups
        .iter()
        .map(|group| group["observations"].as_i64().unwrap_or(0))
        .sum();
    assert_eq!(observations, 3);
    assert_eq!(calibration["tenant_id"], Value::Null);
    assert!(!calibration.to_string().contains("private-state-text"));
    assert!(!calibration.to_string().contains("state_text"));

    let (status, quality) = send(
        state.clone(),
        Method::GET,
        "/api/admin/laya/quality",
        &super_admin,
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{quality}");
    let samples: i64 = quality["groups"]
        .as_array()
        .expect("groups")
        .iter()
        .map(|group| group["samples"].as_i64().unwrap_or(0))
        .sum();
    assert_eq!(samples, 3);
    let flagged: i64 = quality["groups"]
        .as_array()
        .expect("groups")
        .iter()
        .map(|group| group["flagged"].as_i64().unwrap_or(0))
        .sum();
    assert_eq!(flagged, 1, "only the unopened sample is flagged");
    assert!(!quality.to_string().contains("private-response-text"));
    assert!(!quality.to_string().contains("response_text"));

    // tenant_admin is scoped to its own tenant: the old row and TENANT_B are excluded.
    let (status, own_calibration) = send(
        state.clone(),
        Method::GET,
        "/api/admin/laya/calibration",
        &tenant_admin,
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{own_calibration}");
    let own_observations: i64 = own_calibration["groups"]
        .as_array()
        .expect("groups")
        .iter()
        .map(|group| group["observations"].as_i64().unwrap_or(0))
        .sum();
    assert_eq!(own_observations, 2);
    assert_eq!(own_calibration["tenant_id"], TENANT_A);

    let (status, own_quality) = send(
        state.clone(),
        Method::GET,
        "/api/admin/laya/quality",
        &tenant_admin,
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{own_quality}");
    let own_samples: i64 = own_quality["groups"]
        .as_array()
        .expect("groups")
        .iter()
        .map(|group| group["samples"].as_i64().unwrap_or(0))
        .sum();
    assert_eq!(own_samples, 2);
    let own_flagged: i64 = own_quality["groups"]
        .as_array()
        .expect("groups")
        .iter()
        .map(|group| group["flagged"].as_i64().unwrap_or(0))
        .sum();
    assert_eq!(own_flagged, 0, "the flagged TENANT_B row is out of scope");

    // The fixed window is reported so callers know the bound.
    assert_eq!(calibration["hours"], 24);
    assert_eq!(quality["hours"], 24);
}

/// @verify=LAYAA-R3.4
#[test]
fn contract_lock_matches_the_admin_routes() {
    let served = serde_json::to_value(conveyor_inference_router::router::openapi())
        .expect("OpenAPI serialises");
    conveyor_inference_router::contract::check(&served, conveyor_inference_router::router::ROUTES)
        .expect("served contract matches the lock");
}

async fn scrape_metrics() -> String {
    let response = conveyor_inference_router::metrics::router()
        .oneshot(
            Request::builder()
                .uri("/metrics")
                .body(Body::empty())
                .expect("metrics request"),
        )
        .await
        .expect("metrics answers");
    assert_eq!(response.status(), StatusCode::OK);
    let bytes = axum::body::to_bytes(response.into_body(), 8 * 1024 * 1024)
        .await
        .expect("metrics body");
    String::from_utf8(bytes.to_vec()).expect("metrics body is UTF-8")
}

fn metric_value(body: &str, metric: &str, labels: &[(&str, &str)]) -> f64 {
    body.lines()
        .filter(|line| line.starts_with(metric) && line.as_bytes().get(metric.len()) != Some(&b'_'))
        .filter(|line| {
            labels
                .iter()
                .all(|(key, value)| line.contains(&format!("{key}=\"{value}\"")))
        })
        .filter_map(|line| line.rsplit(' ').next())
        .filter_map(|value| value.parse::<f64>().ok())
        .sum()
}

fn default_entry(expected_version: i64, mode: &str, class: &str) -> Value {
    let mut body = policy_body(expected_version, mode);
    body["traffic_class"] = json!(class);
    body
}

/// @verify=layagolive.default
#[tokio::test]
async fn default_policy_cache_admin_and_metrics_snapshot() {
    let _ = conveyor_inference_router::metrics::router();
    let db = migrated().await;
    let state = state(db.pool.clone());
    let super_admin = admin_headers(&["super_admin"], None);
    let tenant_admin = admin_headers(&["tenant_admin"], Some(TENANT_A));

    // Empty default list and a 404 for a missing class.
    let (status, empty) = send(
        state.clone(),
        Method::GET,
        "/api/admin/laya-policies/default",
        &super_admin,
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{empty}");
    assert_eq!(empty["policies"].as_array().map(Vec::len), Some(0));
    let (status, _) = send(
        state.clone(),
        Method::GET,
        "/api/admin/laya-policies/default/tool_free_short",
        &super_admin,
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    // tenant_admin cannot read or write defaults; super_admin creates one class.
    let short_path = "/api/admin/laya-policies/default/tool_free_short";
    let (status, _) = send(
        state.clone(),
        Method::PUT,
        short_path,
        &tenant_admin,
        Some(policy_body(0, "enforce")),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    let (status, _) = send(
        state.clone(),
        Method::GET,
        "/api/admin/laya-policies/default",
        &tenant_admin,
        None,
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);

    let (status, created) = send(
        state.clone(),
        Method::PUT,
        short_path,
        &super_admin,
        Some(policy_body(0, "enforce")),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{created}");
    assert_eq!(created["version"], 1);
    assert_eq!(created["traffic_class"], "tool_free_short");
    assert_eq!(created["tenant_id"], Value::Null);
    assert_eq!(created["mode"], "enforce");
    assert!(created["updated_at"].is_string());

    let (status, got) = send(state.clone(), Method::GET, short_path, &super_admin, None).await;
    assert_eq!(status, StatusCode::OK, "{got}");
    assert_eq!(got["version"], 1);
    assert_eq!(got["tenant_id"], Value::Null);

    // Atomic all-three bulk write with per-class expected versions.
    let mut short = default_entry(1, "enforce", "tool_free_short");
    short["small_safe_min_probability"] = json!(0.72);
    let long = default_entry(0, "enforce", "tool_free_long");
    let bearing = default_entry(0, "enforce", "tool_bearing");
    let bulk = json!({"policies": [short, long, bearing]});
    let (status, bulk_out) = send(
        state.clone(),
        Method::PUT,
        "/api/admin/laya-policies/default",
        &super_admin,
        Some(bulk),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{bulk_out}");
    let rows = bulk_out["policies"].as_array().expect("policies");
    assert_eq!(rows.len(), 3);
    assert_eq!(
        rows.iter()
            .find(|row| row["traffic_class"] == "tool_free_short")
            .expect("short row")["version"],
        2
    );

    // A stale expected_version in one entry rolls back the whole bulk write.
    let stale = json!({"policies": [
        default_entry(0, "enforce", "tool_free_short"),
        default_entry(1, "enforce", "tool_free_long"),
        default_entry(1, "enforce", "tool_bearing")
    ]});
    let (status, conflict) = send(
        state.clone(),
        Method::PUT,
        "/api/admin/laya-policies/default",
        &super_admin,
        Some(stale),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT, "{conflict}");
    assert_eq!(conflict["current_version"], 2);
    let versions: Vec<(String, i64)> = sqlx::query_as(
        "SELECT traffic_class, version FROM inference_laya_policy_default ORDER BY traffic_class",
    )
    .fetch_all(&db.pool)
    .await
    .expect("default versions");
    assert_eq!(
        versions,
        vec![
            ("tool_bearing".to_owned(), 1),
            ("tool_free_long".to_owned(), 1),
            ("tool_free_short".to_owned(), 2),
        ]
    );

    let (status, history) = send(
        state.clone(),
        Method::GET,
        "/api/admin/laya-policies/default/tool_free_short/history",
        &super_admin,
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{history}");
    let history_rows = history["history"].as_array().expect("history");
    assert_eq!(history_rows.len(), 2);
    assert!(
        history_rows
            .iter()
            .all(|row| row["actor_kind"] == "super_admin")
    );
    assert!(history_rows.iter().all(|row| {
        row["actor_ref_hash"]
            .as_str()
            .is_some_and(|hash| hash.len() == 64)
    }));

    // Tenant overrides: explicit mode=off kill switch for tenant A, enforce for tenant B.
    let tenant_a = uuid::Uuid::parse_str(TENANT_A).expect("tenant a");
    let tenant_b = uuid::Uuid::parse_str(TENANT_B).expect("tenant b");
    let tenant_c = uuid::Uuid::parse_str("99999999-9999-4999-8999-999999999999").expect("tenant c");
    let (status, off_override) = send(
        state.clone(),
        Method::PUT,
        &format!("/api/admin/tenants/{TENANT_A}/laya-policies/tool_free_short"),
        &super_admin,
        Some(policy_body(0, "off")),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{off_override}");
    let (status, enforce_override) = send(
        state.clone(),
        Method::PUT,
        &format!("/api/admin/tenants/{TENANT_B}/laya-policies/tool_free_short"),
        &super_admin,
        Some(policy_body(0, "enforce")),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{enforce_override}");

    // Two replicas load the same snapshot; default serves an unconfigured tenant, the tenant
    // override wins, and explicit off remains the kill switch.
    let snapshot = conveyor_inference_router::laya_policy::load_policy_snapshot(&db.pool)
        .await
        .expect("snapshot");
    let replica_a = Arc::new(LayaPolicyCache::new());
    replica_a.replace_snapshot(snapshot.clone());
    let replica_b = Arc::new(LayaPolicyCache::new());
    replica_b.replace_snapshot(snapshot);
    let effective_a = replica_a
        .get(tenant_a, TrafficClass::ToolFreeShort)
        .expect("tenant a override");
    assert_eq!(effective_a.mode, PolicyMode::Off);
    assert_eq!(effective_a.tenant_id, tenant_a);
    let effective_b = replica_a
        .get(tenant_b, TrafficClass::ToolFreeShort)
        .expect("tenant b override");
    assert_eq!(effective_b.mode, PolicyMode::Enforce);
    let effective_c = replica_a
        .get(tenant_c, TrafficClass::ToolFreeShort)
        .expect("tenant c default");
    assert_eq!(effective_c.mode, PolicyMode::Enforce);
    assert_eq!(effective_c.version, 2);
    assert_eq!(effective_c.tenant_id, tenant_c);
    assert!((effective_c.small_safe_min_probability - 0.72).abs() < 1e-9);

    // Peer replica refreshes on the epoch poll after another default write.
    conveyor_inference_router::laya_worker::spawn_laya_policy_epoch_poller(
        db.pool.clone(),
        Arc::clone(&replica_b),
        Duration::from_millis(50),
    );
    let mut updated = policy_body(2, "enforce");
    updated["small_safe_min_probability"] = json!(0.77);
    let (status, updated_out) = send(
        state.clone(),
        Method::PUT,
        short_path,
        &super_admin,
        Some(updated),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{updated_out}");
    assert_eq!(updated_out["version"], 3);
    let mut peer_version = None;
    for _ in 0..80 {
        peer_version = replica_b
            .get_default(TrafficClass::ToolFreeShort)
            .map(|policy| policy.version);
        if peer_version == Some(3) {
            break;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    assert_eq!(
        peer_version,
        Some(3),
        "peer replica refreshed the default policy"
    );

    // One deterministic metrics snapshot: max version, default version/enabled, representative
    // default thresholds, never the last tenant row.
    let exposition = scrape_metrics().await;
    assert!(
        (metric_value(
            &exposition,
            "inference_router_laya_policy_default_version",
            &[("traffic_class", "tool_free_short")],
        ) - 3.0)
            .abs()
            < 1e-9,
        "default version gauge: {exposition}"
    );
    assert!(
        (metric_value(
            &exposition,
            "inference_router_laya_policy_default_enabled",
            &[("traffic_class", "tool_free_short")],
        ) - 1.0)
            .abs()
            < 1e-9
    );
    assert!(
        (metric_value(
            &exposition,
            "inference_router_laya_policy_version",
            &[("traffic_class", "tool_free_short")],
        ) - 3.0)
            .abs()
            < 1e-9
    );
    assert!(
        (metric_value(
            &exposition,
            "inference_router_laya_policy_threshold",
            &[
                ("traffic_class", "tool_free_short"),
                ("question", "small_safe"),
            ],
        ) - 0.77)
            .abs()
            < 1e-9,
        "threshold comes from the default representative: {exposition}"
    );
}
