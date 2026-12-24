//! The strata transport reads the deployment's canonical external-service variable
//! (conveyor#2962): `CONVEYOR_EXTERNAL_STRATA_RAG_URL`, the name the service catalogue declares
//! for key `strata_rag` and `invoke::service_url("strata_rag")` resolves.

use conveyor_actions::integrations::strata::{RAG_URL_ENV, Strata};
use conveyor_actions::service_endpoint::service;

/// Serialises the tests that mutate this process's environment.
static ENV_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

const LEGACY_URL_ENV: &str = "CONVEYOR_STRATA_RAG_URL";

/// `@verify=SE.1`
#[test]
fn configures_from_the_external_service_variable() {
    const URL: &str = "http://strata-rag:8092";
    let _guard = ENV_LOCK.lock().unwrap_or_else(|error| error.into_inner());
    let previous = std::env::var_os(RAG_URL_ENV);
    let previous_legacy = std::env::var_os(LEGACY_URL_ENV);
    // SAFETY: every test that touches these variables holds `ENV_LOCK`, so no other thread in
    // this binary reads or writes the environment concurrently.
    unsafe {
        std::env::set_var(RAG_URL_ENV, URL);
        std::env::remove_var(LEGACY_URL_ENV);
    }
    let client = Strata::from_env().expect("the external service variable configures the client");
    assert_eq!(client.base_url(), URL);
    // SAFETY: as above, under `ENV_LOCK`.
    unsafe {
        match previous {
            Some(value) => std::env::set_var(RAG_URL_ENV, value),
            None => std::env::remove_var(RAG_URL_ENV),
        }
        match previous_legacy {
            Some(value) => std::env::set_var(LEGACY_URL_ENV, value),
            None => std::env::remove_var(LEGACY_URL_ENV),
        }
    }
}

/// `@verify=SE.2`
#[test]
fn the_legacy_variable_alone_does_not_configure() {
    let _guard = ENV_LOCK.lock().unwrap_or_else(|error| error.into_inner());
    let previous = std::env::var_os(RAG_URL_ENV);
    let previous_legacy = std::env::var_os(LEGACY_URL_ENV);
    // SAFETY: every test that touches these variables holds `ENV_LOCK`, so no other thread in
    // this binary reads or writes the environment concurrently.
    unsafe {
        std::env::remove_var(RAG_URL_ENV);
        std::env::set_var(LEGACY_URL_ENV, "http://strata-rag:8092");
    }
    assert!(
        Strata::from_env().is_none(),
        "the legacy name alone must not configure the transport"
    );
    // SAFETY: as above, under `ENV_LOCK`.
    unsafe {
        match previous {
            Some(value) => std::env::set_var(RAG_URL_ENV, value),
            None => std::env::remove_var(RAG_URL_ENV),
        }
        match previous_legacy {
            Some(value) => std::env::set_var(LEGACY_URL_ENV, value),
            None => std::env::remove_var(LEGACY_URL_ENV),
        }
    }
}

/// `@verify=SE.3`
#[test]
fn the_transport_and_catalogue_name_one_variable() {
    let declared = service::lookup("strata_rag")
        .expect("strata_rag is declared in the service catalogue")
        .env_var;
    assert_eq!(declared, Some(RAG_URL_ENV));
    assert_eq!(declared, Some("CONVEYOR_EXTERNAL_STRATA_RAG_URL"));
}
