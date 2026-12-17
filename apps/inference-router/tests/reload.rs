//! Catalog hot reload: valid edits swap atomically, invalid edits are rejected safely.

use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use conveyor_inference_router::catalog::Catalog;
use conveyor_inference_router::routing::{ReloadOutcome, RouterService};
use std::time::Duration;

static NEXT: AtomicU64 = AtomicU64::new(0);

fn temp_file(content: &str) -> PathBuf {
    let id = NEXT.fetch_add(1, Ordering::SeqCst);
    let path = std::env::temp_dir().join(format!("ir-reload-{}-{id}.yaml", std::process::id()));
    std::fs::write(&path, content).expect("write temp catalog");
    path
}

fn catalog_yaml(extra_provider: bool) -> String {
    let extra = if extra_provider {
        "  - name: p2\n    enabled: true\n    protocol: openai\n    endpoint: http://127.0.0.1:1/v1\n    model: model-two\n"
    } else {
        ""
    };
    format!(
        "providers:\n  - name: p1\n    enabled: true\n    protocol: openai\n    endpoint: http://127.0.0.1:1/v1\n    model: model-one\n{extra}default_chain: [p1]\n"
    )
}

fn service() -> RouterService {
    let catalog = Catalog::from_yaml(&catalog_yaml(false)).expect("boot catalog");
    RouterService::new(catalog, Duration::from_secs(1)).expect("router")
}

/// @verify=IRH-1.1
#[test]
fn valid_catalog_edit_swaps_snapshot() {
    let service = service();
    let path = temp_file(&catalog_yaml(true));
    let outcome = service.reload_from_path(&path);
    match outcome {
        ReloadOutcome::Applied { generation, .. } => assert_eq!(generation, 1),
        other => panic!("expected applied, got {other:?}"),
    }
    let status = service.status_json();
    assert_eq!(status["generation"], 1);
    assert_eq!(status["providers"].as_array().expect("providers").len(), 2);
    assert!(
        service.catalog().provider("p2").is_some(),
        "new generation sees p2"
    );
    let _ = std::fs::remove_file(path);
}

/// @verify=IRH-1.2
#[test]
fn invalid_catalog_keeps_active_snapshot() {
    let service = service();
    let bad = "providers:\n  - name: p1\n    enabled: true\n    protocol: openai\n    endpoint: http://127.0.0.1:1/v1\n    model: m\n    model_aliases:\n      shared: a\n  - name: p2\n    enabled: true\n    protocol: openai\n    endpoint: http://127.0.0.1:1/v1\n    model: m\n    model_aliases:\n      shared: b\ndefault_chain: [p1, p2]\n";
    let path = temp_file(bad);
    let outcome = service.reload_from_path(&path);
    assert!(matches!(outcome, ReloadOutcome::Rejected { .. }));
    let status = service.status_json();
    assert_eq!(status["generation"], 0);
    assert_eq!(status["providers"].as_array().expect("providers").len(), 1);
    assert!(status["last_rejection"]["reason"].is_string());
    let _ = std::fs::remove_file(path);
}

/// @verify=IRH-1.3
#[test]
fn unchanged_catalog_is_a_noop() {
    let service = service();
    let path = temp_file(&catalog_yaml(true));
    assert!(matches!(
        service.reload_from_path(&path),
        ReloadOutcome::Applied { generation: 1, .. }
    ));
    assert_eq!(
        service.reload_from_path(&path),
        ReloadOutcome::Unchanged { generation: 1 }
    );
    assert_eq!(service.status_json()["generation"], 1);
    let _ = std::fs::remove_file(path);
}
