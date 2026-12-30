//! CON-07 — one service, one database, one database user (T13 WP1, conveyor#4074).
//!
//! A deployed process opens only its own database: a missing URL, another service's database and
//! the migration owner's role are each refused before a socket opens.

use std::collections::HashMap;

use conveyor_api::config::{
    DEFAULT_LISTEN_URL, DEFAULT_MIGRATE_URL, DEFAULT_RUNTIME_URL, DatabaseConnection,
};
use conveyor_api::state::AppStateError;
use conveyor_api::{AppState, Config, ConfigError};

fn cfg(vars: &[(&str, &str)]) -> Result<Config, ConfigError> {
    let map: HashMap<&str, &str> = vars.iter().copied().collect();
    Config::from_lookup(|key| map.get(key).map(|value| (*value).to_owned()))
}

const RUNTIME: &str = "postgres://conveyor_runtime:s3cret@pooler:6432/conveyor";
const MIGRATE: &str = "postgres://conveyor_owner:s3cret@primary:5432/conveyor";
const LISTEN: &str = "postgres://conveyor_runtime:s3cret@primary:5432/conveyor";

// @verify=T13.CON07.1
#[test]
fn a_deployed_process_without_its_own_database_url_is_refused() {
    for app_env in ["production", "staging", "Production"] {
        for (connection, name, default) in [
            (
                DatabaseConnection::Runtime,
                "DATABASE_URL",
                DEFAULT_RUNTIME_URL,
            ),
            (
                DatabaseConnection::Migrate,
                "DATABASE_MIGRATE_URL",
                DEFAULT_MIGRATE_URL,
            ),
            (
                DatabaseConnection::Listen,
                "DATABASE_LISTEN_URL",
                DEFAULT_LISTEN_URL,
            ),
        ] {
            let unset = cfg(&[("APP_ENV", app_env)]).unwrap();
            assert_eq!(
                unset.database_url_for(connection).unwrap_err(),
                ConfigError::Missing { name },
                "{app_env}: no deployed process dials the development database"
            );
            let typed = cfg(&[("APP_ENV", app_env), (name, default)]).unwrap();
            assert_eq!(
                typed.database_url_for(connection).unwrap_err(),
                ConfigError::Missing { name },
                "{app_env}: the development credential is refused when typed too"
            );
        }
    }
    // A fresh checkout still works: development keeps the compose defaults.
    let development = cfg(&[]).unwrap();
    assert_eq!(
        development.database_url_for(DatabaseConnection::Runtime),
        Ok(DEFAULT_RUNTIME_URL)
    );
}

// @verify=T13.CON07.2
#[test]
fn a_connection_to_another_services_database_is_refused_without_leaking_the_url() {
    let borrowed = "postgres://conveyor_runtime:s3cret@primary:5432/billing";
    let c = cfg(&[
        ("APP_ENV", "production"),
        ("DATABASE_URL", RUNTIME),
        ("DATABASE_MIGRATE_URL", MIGRATE),
        ("DATABASE_LISTEN_URL", borrowed),
    ])
    .unwrap();
    for connection in [
        DatabaseConnection::Runtime,
        DatabaseConnection::Migrate,
        DatabaseConnection::Listen,
    ] {
        let refused = c.database_url_for(connection).unwrap_err().to_string();
        assert!(
            refused.contains("\"billing\"") && refused.contains("\"conveyor\""),
            "the refusal names both databases: {refused}"
        );
        assert!(!refused.contains("s3cret"), "no password: {refused}");
    }
    let malformed = cfg(&[("APP_ENV", "production"), ("DATABASE_URL", "s3cret")]).unwrap();
    let refused = malformed
        .database_url_for(DatabaseConnection::Runtime)
        .unwrap_err()
        .to_string();
    assert!(
        refused.contains("DATABASE_URL") && !refused.contains("s3cret"),
        "{refused}"
    );
}

// @verify=T13.CON07.3
#[test]
fn the_runtime_never_connects_as_the_migration_owner() {
    let c = cfg(&[
        ("APP_ENV", "production"),
        (
            "DATABASE_URL",
            "postgres://conveyor_owner:s3cret@pooler:6432/conveyor",
        ),
        ("DATABASE_MIGRATE_URL", MIGRATE),
    ])
    .unwrap();
    for connection in [DatabaseConnection::Runtime, DatabaseConnection::Migrate] {
        let refused = c.database_url_for(connection).unwrap_err().to_string();
        assert!(refused.contains("\"conveyor_owner\""), "{refused}");
        assert!(!refused.contains("s3cret"), "no password: {refused}");
    }
}

// @verify=T13.CON07.6
#[test]
fn the_listen_connection_never_uses_the_migration_owner() {
    let c = cfg(&[
        ("APP_ENV", "production"),
        ("DATABASE_URL", RUNTIME),
        ("DATABASE_MIGRATE_URL", MIGRATE),
        ("DATABASE_LISTEN_URL", MIGRATE),
    ])
    .unwrap();
    for connection in [DatabaseConnection::Listen, DatabaseConnection::Migrate] {
        let refused = c.database_url_for(connection).unwrap_err().to_string();
        assert!(refused.contains("\"conveyor_owner\""), "{refused}");
        assert!(!refused.contains("s3cret"), "no password: {refused}");
    }
    assert_eq!(c.database_url_for(DatabaseConnection::Runtime), Ok(RUNTIME));
}

/// The server's rule and the rollout check are two programs. Both read this one set of cases,
/// so neither can change its answer on a listed case alone; a URL of another shape is not proven.
/// The script's half runs in CI as its `--self-test`.
// @verify=T13.CON07.7
#[test]
fn the_server_answers_every_shared_settings_case() {
    let shared: serde_json::Value =
        serde_json::from_str(include_str!("fixtures/database_settings_cases.json"))
            .expect("the shared cases parse");
    let connections = [
        (
            DatabaseConnection::Runtime,
            "DATABASE_URL",
            DEFAULT_RUNTIME_URL,
        ),
        (
            DatabaseConnection::Migrate,
            "DATABASE_MIGRATE_URL",
            DEFAULT_MIGRATE_URL,
        ),
        (
            DatabaseConnection::Listen,
            "DATABASE_LISTEN_URL",
            DEFAULT_LISTEN_URL,
        ),
    ];
    let cases = shared["cases"].as_array().expect("a list of cases");
    assert!(!cases.is_empty(), "the shared cases are not empty");
    for case in cases {
        let name = case["name"].as_str().expect("a case has a name");
        let accepted = case["accepted"].as_bool().expect("a case has a verdict");
        let mut vars = vec![("APP_ENV", "production".to_owned())];
        for (_, variable, default) in connections {
            let value = case["change"]
                .get(variable)
                .unwrap_or(&shared["settings"][variable]);
            if let Some(url) = value.as_str() {
                vars.push((variable, url.replace("<default>", default)));
            }
        }
        let vars: Vec<(&str, &str)> = vars
            .iter()
            .map(|(variable, url)| (*variable, url.as_str()))
            .collect();
        let config = cfg(&vars).expect("the configuration loads");
        let answers = connections.map(|(connection, ..)| config.database_url_for(connection));
        assert_eq!(
            answers.iter().all(Result::is_ok),
            accepted,
            "{name}: {answers:?}"
        );
    }
}

// @verify=T13.CON07.4
#[test]
fn the_deployed_database_shapes_are_accepted() {
    // serve and worker: all three, one database, two roles.
    let full = cfg(&[
        ("APP_ENV", "production"),
        ("DATABASE_URL", RUNTIME),
        ("DATABASE_MIGRATE_URL", MIGRATE),
        ("DATABASE_LISTEN_URL", LISTEN),
    ])
    .unwrap();
    for (connection, url) in [
        (DatabaseConnection::Runtime, RUNTIME),
        (DatabaseConnection::Migrate, MIGRATE),
        (DatabaseConnection::Listen, LISTEN),
    ] {
        assert_eq!(full.database_url_for(connection), Ok(url));
    }
    // The migrate init container and the record worker carry one URL each.
    let migrate = cfg(&[("APP_ENV", "production"), ("DATABASE_MIGRATE_URL", MIGRATE)]).unwrap();
    assert_eq!(
        migrate.database_url_for(DatabaseConnection::Migrate),
        Ok(MIGRATE)
    );
    let record = cfg(&[("APP_ENV", "production"), ("DATABASE_URL", RUNTIME)]).unwrap();
    assert_eq!(
        record.database_url_for(DatabaseConnection::Runtime),
        Ok(RUNTIME)
    );
}

// @verify=T13.CON07.5
#[tokio::test]
async fn a_deployed_server_with_a_borrowed_database_stops_before_it_dials() {
    // A listener that records whether anything connected: the refusal must come first.
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind the stand-in database");
    let port = listener.local_addr().expect("its address").port();
    let own = format!("postgres://conveyor_runtime:s3cret@127.0.0.1:{port}/conveyor");
    let borrowed = format!("postgres://conveyor_runtime:s3cret@127.0.0.1:{port}/billing");
    let config = cfg(&[
        ("APP_ENV", "production"),
        ("DATABASE_URL", &own),
        ("DATABASE_LISTEN_URL", &borrowed),
    ])
    .expect("the configuration parses");

    let Err(error) = AppState::connect(config).await else {
        panic!("a server that borrows a database must not start");
    };
    assert!(matches!(error, AppStateError::Config(_)), "{error}");
    let dialled =
        tokio::time::timeout(std::time::Duration::from_millis(200), listener.accept()).await;
    assert!(dialled.is_err(), "nothing connected to either database");
}
