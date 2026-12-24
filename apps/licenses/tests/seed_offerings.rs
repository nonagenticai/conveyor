//! `seed-offerings` against a real Postgres built by `common`: the six declared commercial
//! offerings upsert on the post-0007 schema, a re-run writes the same rows, a missing app is
//! skipped with exit 1, and a missing DATABASE_URL refuses with exit 2.

use crate::common;

use std::process::Command;

use conveyor_licenses::commands::seed_offerings;
use conveyor_licenses::db;
use serde_json::Value;

/// The apps the six declared offerings attach to.
const APPS: [&str; 6] = [
    "ingestion",
    "karma",
    "hirag",
    "kag-graph",
    "care-bus",
    "agent",
];

/// `(app key, code, name, markup_pct, notes, access_cadence)`.
type OfferingQueryRow = (String, String, String, Option<f64>, Option<String>, String);

async fn seeded(omit: Option<&str>) -> common::TestDb {
    let db = common::fresh().await;
    db::migrate(&db.pool).await.expect("migrate");
    for key in APPS {
        if Some(key) == omit {
            continue;
        }
        sqlx::query("INSERT INTO app (key, name) VALUES ($1, $1)")
            .bind(key)
            .execute(&db.pool)
            .await
            .expect("insert app");
    }
    db
}

fn one_json_line(stdout: &[u8]) -> Value {
    let stdout = std::str::from_utf8(stdout).expect("stdout is utf-8");
    let mut lines = stdout.lines();
    let line = lines.next().expect("stdout is empty");
    assert!(lines.next().is_none(), "not exactly one line: {stdout:?}");
    serde_json::from_str(line).expect("stdout line is JSON")
}

/// @verify=SO-1.1
#[tokio::test]
async fn fresh_seed_creates_the_declared_offerings() {
    let db = seeded(None).await;
    let outcome = seed_offerings::run(Some(db.url.clone())).await;
    assert_eq!(outcome.code, 0, "payload={}", outcome.payload);
    let payload = &outcome.payload;
    assert_eq!(payload["event"], "seed_offerings");
    assert_eq!(payload["offerings"], 6);
    assert_eq!(payload["upserted"], 6);
    assert_eq!(payload["missing"], 0);

    let rows: Vec<OfferingQueryRow> = sqlx::query_as(
        "SELECT a.key, o.code, o.name, o.markup_pct::float8, o.notes, o.access_cadence
           FROM offering o JOIN app a ON a.id = o.app_id
          ORDER BY a.key",
    )
    .fetch_all(&db.pool)
    .await
    .expect("read the offerings");
    assert_eq!(rows.len(), 6, "six offerings exist");

    for (app, code, name, markup, notes, cadence) in &rows {
        assert_eq!(cadence, "monthly", "{app}/{code} cadence");
        assert!(!name.is_empty());
        assert!(!notes.as_deref().unwrap_or("").is_empty());
        if code == "kag-pipeline" {
            assert_eq!(*markup, Some(30.0), "{app} carries the KAG markup");
        } else {
            assert_eq!(code, "standard", "{app} is the standard offering");
            assert_eq!(*markup, None, "{app} carries no usage markup");
        }
    }
    let by_app: std::collections::BTreeMap<&str, &str> = rows
        .iter()
        .map(|(app, code, _, _, _, _)| (app.as_str(), code.as_str()))
        .collect();
    assert_eq!(by_app.get("ingestion"), Some(&"kag-pipeline"));
    assert_eq!(by_app.get("karma"), Some(&"kag-pipeline"));
    assert_eq!(by_app.get("hirag"), Some(&"kag-pipeline"));
    assert_eq!(by_app.get("kag-graph"), Some(&"kag-pipeline"));
    assert_eq!(by_app.get("care-bus"), Some(&"standard"));
    assert_eq!(by_app.get("agent"), Some(&"standard"));

    let kag_name: Option<String> =
        sqlx::query_scalar("SELECT name FROM offering WHERE code = 'kag-pipeline' AND app_id = (SELECT id FROM app WHERE key = 'ingestion')")
            .fetch_one(&db.pool)
            .await
            .expect("read name");
    assert_eq!(
        kag_name.as_deref(),
        Some("KAG Pipeline — Ingestion / Webscraper")
    );
}

/// @verify=SO-1.2
#[tokio::test]
async fn rerun_upserts_in_place_without_duplicates() {
    let db = seeded(None).await;
    let first = seed_offerings::run(Some(db.url.clone())).await;
    assert_eq!(first.code, 0, "payload={}", first.payload);
    let ids_before: Vec<uuid::Uuid> = sqlx::query_scalar("SELECT id FROM offering ORDER BY id")
        .fetch_all(&db.pool)
        .await
        .expect("read ids");

    let second = seed_offerings::run(Some(db.url.clone())).await;
    assert_eq!(second.code, 0, "payload={}", second.payload);
    assert_eq!(second.payload["missing"], 0);
    assert_eq!(second.payload["upserted"], 6);

    let ids_after: Vec<uuid::Uuid> = sqlx::query_scalar("SELECT id FROM offering ORDER BY id")
        .fetch_all(&db.pool)
        .await
        .expect("read ids");
    assert_eq!(ids_before, ids_after, "a re-run upserts the same rows");
    let count: i64 = sqlx::query_scalar("SELECT count(*) FROM offering")
        .fetch_one(&db.pool)
        .await
        .expect("count offerings");
    assert_eq!(count, 6, "no duplicates");
}

/// @verify=SO-1.3
#[tokio::test]
async fn missing_app_is_skipped_and_exits_one() {
    let db = seeded(Some("agent")).await;
    let outcome = seed_offerings::run(Some(db.url.clone())).await;
    assert_eq!(outcome.code, 1, "payload={}", outcome.payload);
    assert_eq!(outcome.payload["offerings"], 6);
    assert_eq!(outcome.payload["upserted"], 5);
    assert_eq!(outcome.payload["missing"], 1);

    let count: i64 = sqlx::query_scalar("SELECT count(*) FROM offering")
        .fetch_one(&db.pool)
        .await
        .expect("count offerings");
    assert_eq!(count, 5, "the five present apps were upserted");
    let agent_offering: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM offering o JOIN app a ON a.id = o.app_id
          WHERE a.key = 'agent' AND o.code = 'standard'",
    )
    .fetch_one(&db.pool)
    .await
    .expect("count agent offering");
    assert_eq!(
        agent_offering, 0,
        "the missing app's offering is not inserted"
    );
}

/// @verify=SO-1.4
#[tokio::test]
async fn missing_database_url_refuses_with_exit_two() {
    let missing = seed_offerings::run(None).await;
    assert_eq!(missing.code, 2, "payload={}", missing.payload);
    assert_eq!(missing.payload["event"], "seed_offerings");
    assert!(missing.payload["error"].is_string());

    let blank = seed_offerings::run(Some("   ".to_owned())).await;
    assert_eq!(blank.code, 2, "payload={}", blank.payload);
    assert_eq!(blank.payload["event"], "seed_offerings");
}

/// @verify=SO-1.5
#[tokio::test]
async fn binary_exposes_seed_offerings_subcommand() {
    let help = Command::new(env!("CARGO_BIN_EXE_conveyor-licenses"))
        .env_clear()
        .args(["seed-offerings", "--help"])
        .output()
        .expect("run the binary");
    assert_eq!(help.status.code(), Some(0));
    let help_text = String::from_utf8_lossy(&help.stdout);
    assert!(
        help_text.contains("seed-offerings"),
        "help does not name the subcommand: {help_text}"
    );

    let db = seeded(None).await;
    let output = Command::new(env!("CARGO_BIN_EXE_conveyor-licenses"))
        .env_clear()
        .env("DATABASE_URL", &db.url)
        .args(["seed-offerings"])
        .output()
        .expect("run the binary");
    assert_eq!(
        output.status.code(),
        Some(0),
        "stderr={}",
        String::from_utf8_lossy(&output.stderr)
    );
    let payload = one_json_line(&output.stdout);
    assert_eq!(payload["event"], "seed_offerings");
    assert_eq!(payload["missing"], 0);
    assert_eq!(payload["offerings"], 6);
}
