//! `provision-service-token` against a real Postgres built by `common` and the embedded
//! migrations (including `0007_byo_mode_contract_drop.sql`, so `tenants` has no `byo_mode`).
//!
//! The coverage is the archived script's contract: fresh mint, idempotent re-run, rotate,
//! duplicate-(tenant, app) guard, register-only, grants and the documented exit codes.

use crate::common;

use std::process::Command;

use conveyor_licenses::commands::provision_service_token::{self, Args};
use conveyor_licenses::db;
use conveyor_licenses::db::tokens::{Outcome as IntrospectOutcome, introspect};
use sqlx::PgPool;
use uuid::Uuid;

const SUBJECT: &str = "svc-chat-bridge-laya";
/// `uuid5(UUID("6f0d1e2a-3b4c-5d6e-7f80-91a2b3c4d5e6"), "svc-chat-bridge-laya")` — the tenant the
/// Python script minted live for the chat-bridge job.
const TENANT: &str = "148f1713-9e8f-5499-993a-0a071478f606";

fn args(subject: &str) -> Args {
    Args {
        subject: subject.to_owned(),
        app_key: "laya".to_owned(),
        plan: "standard".to_owned(),
        realm: "service".to_owned(),
        tenant_id: None,
        owner: Some("chat-bridge".to_owned()),
        long_lived_reason: "test reason".to_owned(),
        rotate: false,
        allow_shared_tenant: false,
        register_only: false,
        tenant_owner: "platform".to_owned(),
        grant_owner: Vec::new(),
    }
}

async fn seeded() -> common::TestDb {
    let db = common::fresh().await;
    db::migrate(&db.pool).await.expect("migrate");
    for owner in ["platform", "inference-router"] {
        sqlx::query(
            "INSERT INTO tenant_owner (key, display_name) VALUES ($1, $1) \
             ON CONFLICT (key) DO NOTHING",
        )
        .bind(owner)
        .execute(&db.pool)
        .await
        .expect("tenant_owner");
    }
    let app_id: Uuid = sqlx::query_scalar(
        "INSERT INTO app (key, name, audience) VALUES ('laya', 'Laya', 'human') RETURNING id",
    )
    .fetch_one(&db.pool)
    .await
    .expect("app");
    sqlx::query("INSERT INTO plan (app_id, code, name) VALUES ($1, 'standard', 'Standard')")
        .bind(app_id)
        .execute(&db.pool)
        .await
        .expect("plan");
    db
}

/// The value after the `token           : ` label, or None when the line is absent.
fn token_value(stdout: &str) -> Option<String> {
    stdout.lines().find_map(|line| {
        let (key, value) = line.split_once(':')?;
        (key.trim() == "token").then(|| value.trim().to_owned())
    })
}

async fn token_count(pool: &PgPool) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM token")
        .fetch_one(pool)
        .await
        .expect("count tokens")
}

async fn licence_count(pool: &PgPool) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM license")
        .fetch_one(pool)
        .await
        .expect("count licences")
}

async fn is_active(pool: &PgPool, raw: &str) -> bool {
    matches!(
        introspect(pool, raw).await.expect("introspect"),
        IntrospectOutcome::Active(_)
    )
}

/// @verify=PST-1.1
#[tokio::test]
async fn fresh_mint_creates_service_identity_and_long_lived_token() {
    let db = seeded().await;

    // The schema is post-0007: tenants has no byo_mode column.
    let byo_columns: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM information_schema.columns
          WHERE table_name = 'tenants' AND column_name = 'byo_mode'",
    )
    .fetch_one(&db.pool)
    .await
    .expect("count byo_mode columns");
    assert_eq!(byo_columns, 0, "migration 0007 dropped tenants.byo_mode");

    let outcome = provision_service_token::run(&db.pool, &args(SUBJECT)).await;
    assert_eq!(outcome.code, 0, "stderr={}", outcome.stderr);
    assert!(
        outcome
            .stdout
            .contains("=== service identity (SAVE THE TOKEN — shown once) ==="),
        "stdout={}",
        outcome.stdout
    );
    let raw = token_value(&outcome.stdout).expect("token line on stdout");
    assert!(!raw.starts_with('('), "raw token expected: {raw}");
    assert!(
        outcome
            .stdout
            .contains(&format!("tenant_id       : {TENANT}")),
        "stdout={}",
        outcome.stdout
    );

    let (kind, owner): (String, String) =
        sqlx::query_as("SELECT kind, owner_key FROM tenants WHERE id = $1")
            .bind(Uuid::parse_str(TENANT).unwrap())
            .fetch_one(&db.pool)
            .await
            .expect("tenant row");
    assert_eq!(kind, "service");
    assert_eq!(owner, "platform");

    let (sub_realm, sub_id): (String, Uuid) =
        sqlx::query_as("SELECT keycloak_realm, id FROM subject WHERE keycloak_sub = $1")
            .bind(SUBJECT)
            .fetch_one(&db.pool)
            .await
            .expect("subject row");
    assert_eq!(sub_realm, "service");
    assert!(
        outcome
            .stdout
            .contains(&format!("subject_id      : {sub_id}"))
    );

    let (status, metadata): (String, serde_json::Value) = sqlx::query_as(
        "SELECT l.status, l.metadata
           FROM license l
           JOIN subject s ON s.id = l.subject_id
          WHERE s.keycloak_sub = $1 AND l.app_id = (SELECT id FROM app WHERE key = 'laya')",
    )
    .bind(SUBJECT)
    .fetch_one(&db.pool)
    .await
    .expect("licence row");
    assert_eq!(status, "active");
    assert_eq!(metadata["provisioned_by"], "provision_service_token.py");
    assert_eq!(metadata["scope"], "service");

    let (long_owner, long_reason): (Option<String>, Option<String>) =
        sqlx::query_as("SELECT long_lived_owner, long_lived_reason FROM token")
            .fetch_one(&db.pool)
            .await
            .expect("token row");
    assert_eq!(long_owner.as_deref(), Some("chat-bridge"));
    assert_eq!(long_reason.as_deref(), Some("test reason"));
    assert!(
        is_active(&db.pool, &raw).await,
        "fresh token introspects active"
    );
}

/// @verify=PST-1.2
#[tokio::test]
async fn rerun_is_idempotent_and_prints_unchanged() {
    let db = seeded().await;
    let first = provision_service_token::run(&db.pool, &args(SUBJECT)).await;
    assert_eq!(first.code, 0, "stderr={}", first.stderr);
    let raw = token_value(&first.stdout).expect("token line");

    let second = provision_service_token::run(&db.pool, &args(SUBJECT)).await;
    assert_eq!(second.code, 0, "stderr={}", second.stderr);
    assert!(
        second
            .stdout
            .contains("=== service identity (existing) ==="),
        "stdout={}",
        second.stdout
    );
    let shown = token_value(&second.stdout).expect("token line on re-run");
    assert!(
        shown.starts_with("(unchanged"),
        "re-run must not mint: {shown}"
    );
    assert_eq!(licence_count(&db.pool).await, 1);
    assert_eq!(token_count(&db.pool).await, 1);
    assert!(is_active(&db.pool, &raw).await);
}

/// @verify=PST-1.3
#[tokio::test]
async fn rotate_revokes_previous_tokens_and_mints_replacement() {
    let db = seeded().await;
    let first = provision_service_token::run(&db.pool, &args(SUBJECT)).await;
    assert_eq!(first.code, 0, "stderr={}", first.stderr);
    let old = token_value(&first.stdout).expect("token line");

    let mut rotate = args(SUBJECT);
    rotate.rotate = true;
    let second = provision_service_token::run(&db.pool, &rotate).await;
    assert_eq!(second.code, 0, "stderr={}", second.stderr);
    assert!(
        second
            .stdout
            .contains("revoked previous: 1   <-- old tokens killed by this rotation"),
        "stdout={}",
        second.stdout
    );
    let new = token_value(&second.stdout).expect("new token line");
    assert_ne!(new, old);
    assert!(
        !is_active(&db.pool, &old).await,
        "old token must be revoked"
    );
    assert!(
        is_active(&db.pool, &new).await,
        "replacement must be active"
    );
    assert_eq!(licence_count(&db.pool).await, 1, "rotation adds no licence");
    assert_eq!(token_count(&db.pool).await, 2);
    let live: i64 = sqlx::query_scalar("SELECT count(*) FROM token WHERE NOT revoked")
        .fetch_one(&db.pool)
        .await
        .expect("count live tokens");
    assert_eq!(live, 1);
}

/// @verify=PST-1.4
#[tokio::test]
async fn duplicate_tenant_app_under_another_subject_refused_then_allowed() {
    let db = seeded().await;
    let tenant_id = Uuid::parse_str(TENANT).unwrap();

    // A different subject holds the active laya licence on the deterministic tenant.
    let mut other = args("svc-other");
    other.tenant_id = Some(TENANT.to_owned());
    other.allow_shared_tenant = true;
    let first = provision_service_token::run(&db.pool, &other).await;
    assert_eq!(first.code, 0, "stderr={}", first.stderr);
    assert_eq!(licence_count(&db.pool).await, 1);

    let refused = provision_service_token::run(&db.pool, &args(SUBJECT)).await;
    assert_eq!(refused.code, 3, "stderr={}", refused.stderr);
    assert!(
        refused
            .stderr
            .contains("already holds 1 active 'laya' license(s)"),
        "stderr={}",
        refused.stderr
    );
    assert_eq!(
        licence_count(&db.pool).await,
        1,
        "nothing written on refusal"
    );
    assert_eq!(token_count(&db.pool).await, 1);
    let own_subject: i64 =
        sqlx::query_scalar("SELECT count(*) FROM subject WHERE keycloak_sub = $1")
            .bind(SUBJECT)
            .fetch_one(&db.pool)
            .await
            .expect("count subjects");
    assert_eq!(own_subject, 0, "no subject written on refusal");

    let mut allowed = args(SUBJECT);
    allowed.allow_shared_tenant = true;
    let accepted = provision_service_token::run(&db.pool, &allowed).await;
    assert_eq!(accepted.code, 0, "stderr={}", accepted.stderr);
    assert_eq!(licence_count(&db.pool).await, 2);
    let tenant_licences: i64 =
        sqlx::query_scalar("SELECT count(*) FROM license WHERE tenant_id = $1")
            .bind(tenant_id)
            .fetch_one(&db.pool)
            .await
            .expect("count tenant licences");
    assert_eq!(tenant_licences, 2);
}

/// @verify=PST-1.5
#[tokio::test]
async fn register_only_registers_tenant_and_refuses_own_subject_duplicate() {
    let db = seeded().await;
    let mut reg = args("svc-reg");
    reg.register_only = true;
    let created = provision_service_token::run(&db.pool, &reg).await;
    assert_eq!(created.code, 0, "stderr={}", created.stderr);
    assert!(
        created
            .stdout
            .contains("=== service tenant (registered; no licence minted) ==="),
        "stdout={}",
        created.stdout
    );
    let tenant_id = provision_service_token::default_tenant_id("svc-reg");
    let (kind, owner): (String, String) =
        sqlx::query_as("SELECT kind, owner_key FROM tenants WHERE id = $1")
            .bind(tenant_id)
            .fetch_one(&db.pool)
            .await
            .expect("tenant row");
    assert_eq!(kind, "service");
    assert_eq!(owner, "platform");
    assert_eq!(licence_count(&db.pool).await, 0);
    assert_eq!(token_count(&db.pool).await, 0);
    let subjects: i64 = sqlx::query_scalar("SELECT count(*) FROM subject")
        .fetch_one(&db.pool)
        .await
        .expect("count subjects");
    assert_eq!(subjects, 0, "register-only creates no subject");

    // The script's own subject holds an active licence -> exit 3, and no grant is written.
    let minted = provision_service_token::run(&db.pool, &args("svc-reg")).await;
    assert_eq!(minted.code, 0, "stderr={}", minted.stderr);
    let mut dup = args("svc-reg");
    dup.register_only = true;
    dup.grant_owner = vec!["inference-router".to_owned()];
    let refused = provision_service_token::run(&db.pool, &dup).await;
    assert_eq!(refused.code, 3, "stderr={}", refused.stderr);
    assert!(
        refused.stderr.contains("under this script's own subject"),
        "stderr={}",
        refused.stderr
    );
    let grants: i64 = sqlx::query_scalar("SELECT count(*) FROM tenant_app_grant")
        .fetch_one(&db.pool)
        .await
        .expect("count grants");
    assert_eq!(grants, 0, "a refused register-only writes no grant");

    // Another subject holds the active licence -> exit 0, nothing minted.
    let mut seeded_other = args("svc-seeded-other");
    seeded_other.tenant_id =
        Some(provision_service_token::default_tenant_id("svc-other-case").to_string());
    seeded_other.allow_shared_tenant = true;
    let other = provision_service_token::run(&db.pool, &seeded_other).await;
    assert_eq!(other.code, 0, "stderr={}", other.stderr);
    let licences_before = licence_count(&db.pool).await;
    let tokens_before = token_count(&db.pool).await;
    let mut reg_other = args("svc-other-case");
    reg_other.register_only = true;
    let ok = provision_service_token::run(&db.pool, &reg_other).await;
    assert_eq!(ok.code, 0, "stderr={}", ok.stderr);
    assert!(
        ok.stdout.contains("under other subject(s)"),
        "stdout={}",
        ok.stdout
    );
    assert_eq!(licence_count(&db.pool).await, licences_before);
    assert_eq!(token_count(&db.pool).await, tokens_before);
    let own_subject: i64 =
        sqlx::query_scalar("SELECT count(*) FROM subject WHERE keycloak_sub = 'svc-other-case'")
            .fetch_one(&db.pool)
            .await
            .expect("count subjects");
    assert_eq!(own_subject, 0);
}

/// @verify=PST-1.6
#[tokio::test]
async fn grants_and_unknown_owner_app_or_plan_exit_codes() {
    let db = seeded().await;

    let mut granted = args("svc-grant");
    granted.grant_owner = vec!["inference-router".to_owned(), "platform".to_owned()];
    let outcome = provision_service_token::run(&db.pool, &granted).await;
    assert_eq!(outcome.code, 0, "stderr={}", outcome.stderr);
    assert!(
        outcome.stdout.contains("grant inference-router: created"),
        "stdout={}",
        outcome.stdout
    );
    assert!(
        outcome.stdout.contains("grant platform    : skipped"),
        "stdout={}",
        outcome.stdout
    );
    let (grantee, granted_by, revoked): (String, String, Option<chrono::DateTime<chrono::Utc>>) =
        sqlx::query_as("SELECT grantee_owner_key, granted_by, revoked_at FROM tenant_app_grant")
            .fetch_one(&db.pool)
            .await
            .expect("grant row");
    assert_eq!(grantee, "inference-router");
    assert_eq!(granted_by, "provision_service_token.py");
    assert!(revoked.is_none());
    let own_owner_grants: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM tenant_app_grant WHERE grantee_owner_key = 'platform'",
    )
    .fetch_one(&db.pool)
    .await
    .expect("count owner grants");
    assert_eq!(own_owner_grants, 0, "the tenant's own owner gets no grant");

    let mut bad_grant = args("svc-bad-grant");
    bad_grant.grant_owner = vec!["nope-owner".to_owned()];
    let refused = provision_service_token::run(&db.pool, &bad_grant).await;
    assert_eq!(refused.code, 2, "stderr={}", refused.stderr);
    assert!(refused.stderr.contains("--grant-owner nope-owner"));
    let rows: i64 =
        sqlx::query_scalar("SELECT count(*) FROM subject WHERE keycloak_sub = 'svc-bad-grant'")
            .fetch_one(&db.pool)
            .await
            .expect("count subjects");
    assert_eq!(rows, 0, "unknown grant-owner writes nothing");

    let mut bad_app = args(SUBJECT);
    bad_app.app_key = "no-such-app".to_owned();
    let missing_app = provision_service_token::run(&db.pool, &bad_app).await;
    assert_eq!(missing_app.code, 1, "stderr={}", missing_app.stderr);
    assert!(missing_app.stderr.contains("app 'no-such-app' not found"));

    let mut bad_plan = args("svc-bad-plan");
    bad_plan.plan = "no-such-plan".to_owned();
    let missing_plan = provision_service_token::run(&db.pool, &bad_plan).await;
    assert_eq!(missing_plan.code, 1, "stderr={}", missing_plan.stderr);
    assert!(
        missing_plan
            .stderr
            .contains("plan 'laya/no-such-plan' not found")
    );

    // Missing required flags are clap's exit 2 through the real binary.
    let output = Command::new(env!("CARGO_BIN_EXE_conveyor-licenses"))
        .env_clear()
        .args(["provision-service-token", "--subject", "svc-x"])
        .output()
        .expect("run the binary");
    assert_eq!(output.status.code(), Some(2), "--tenant-owner is required");
}

/// @verify=PST-1.7
#[tokio::test]
async fn rotate_refuses_when_all_tokens_revoked() {
    let db = seeded().await;
    let first = provision_service_token::run(&db.pool, &args(SUBJECT)).await;
    assert_eq!(first.code, 0, "stderr={}", first.stderr);
    sqlx::query("UPDATE token SET revoked = true")
        .execute(&db.pool)
        .await
        .expect("revoke the token");

    let mut rotate = args(SUBJECT);
    rotate.rotate = true;
    let refused = provision_service_token::run(&db.pool, &rotate).await;
    assert_eq!(refused.code, 1, "stderr={}", refused.stderr);
    assert!(
        refused.stderr.contains("cannot rotate license"),
        "stderr={}",
        refused.stderr
    );
    assert_eq!(
        token_count(&db.pool).await,
        1,
        "nothing minted on a refused rotate"
    );
}

/// @verify=PST-1.8
#[tokio::test]
async fn binary_exposes_provision_service_token_subcommand() {
    let help = Command::new(env!("CARGO_BIN_EXE_conveyor-licenses"))
        .env_clear()
        .args(["provision-service-token", "--help"])
        .output()
        .expect("run the binary");
    assert_eq!(help.status.code(), Some(0));
    let help_text = String::from_utf8_lossy(&help.stdout);
    for flag in [
        "--subject",
        "--app-key",
        "--plan",
        "--tenant-owner",
        "--rotate",
        "--register-only",
        "--grant-owner",
    ] {
        assert!(help_text.contains(flag), "help missing {flag}: {help_text}");
    }

    // End to end through the binary: connects with DATABASE_URL, prints the identity block.
    let db = seeded().await;
    let output = Command::new(env!("CARGO_BIN_EXE_conveyor-licenses"))
        .env_clear()
        .env("DATABASE_URL", &db.url)
        .args([
            "provision-service-token",
            "--subject",
            SUBJECT,
            "--app-key",
            "laya",
            "--plan",
            "standard",
            "--tenant-owner",
            "platform",
            "--realm",
            "service",
            "--owner",
            "chat-bridge",
            "--long-lived-reason",
            "test reason",
        ])
        .output()
        .expect("run the binary");
    assert_eq!(
        output.status.code(),
        Some(0),
        "stderr={}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    let raw = token_value(&stdout).expect("token line");
    assert!(
        stdout
            .lines()
            .any(|line| line.starts_with("token           : ") && line.contains(&raw))
    );
    assert!(is_active(&db.pool, &raw).await);
}
