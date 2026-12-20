//! Every declared external action is routed on its own path; the stub has no catch-all (#2594).
//!
//! @verify=EXT.PATH.1 — every registry external `(service, method, path)` is in the stub's
//!   committed route table, and the table names no external the registry does not declare.
//! @verify=EXT.PATH.2 — an undeclared path is refused 404 while a declared path is answered.

#[path = "support/mod.rs"]
mod support;

use std::collections::BTreeSet;

use conveyor_actions::spec::HandlerRef;

#[test]
fn every_declared_external_path_is_in_the_committed_stub_table() {
    // @verify=EXT.PATH.1
    let mut declared = BTreeSet::new();
    for spec in conveyor_actions::registry::registry().iter() {
        if let HandlerRef::External {
            service,
            method,
            path,
            ..
        } = &spec.handler
        {
            declared.insert((service.to_string(), method.to_string(), path.to_string()));
        }
    }
    let table: BTreeSet<(String, String, String)> = support::EXTERNAL_ROUTES
        .iter()
        .map(|(service, method, path)| (service.to_string(), method.to_string(), path.to_string()))
        .collect();
    assert!(
        !declared.is_empty(),
        "the registry declares no external action"
    );
    let missing: Vec<_> = declared.difference(&table).collect();
    assert!(
        missing.is_empty(),
        "declared external(s) are not routed by the stub's committed table: {missing:?}"
    );
    let extra: Vec<_> = table.difference(&declared).collect();
    assert!(
        extra.is_empty(),
        "the stub's committed table names an undeclared external: {extra:?}"
    );
}

#[tokio::test]
async fn an_undeclared_path_is_refused_404() {
    // @verify=EXT.PATH.2
    let stub = support::Stub::start().await;
    let client = reqwest::Client::new();
    let undeclared = client
        .post(format!("{}/not/an/external/path", stub.base))
        .json(&serde_json::json!({"message": "hi"}))
        .send()
        .await
        .expect("send the undeclared request");
    assert_eq!(
        undeclared.status().as_u16(),
        404,
        "the stub must refuse a path no external action declares"
    );
    let declared = client
        .post(format!("{}/api/chat/completions", stub.base))
        .json(&serde_json::json!({"messages": []}))
        .send()
        .await
        .expect("send the declared request");
    assert_eq!(
        declared.status().as_u16(),
        200,
        "a declared external path is answered by its own route"
    );
    let body: serde_json::Value = declared.json().await.expect("json body");
    assert_eq!(body["path"], "/api/chat/completions");
}

/// The 00-INDEX note no longer describes a catch-all stub (#2594, EXT.PATH.4).
#[test]
fn the_index_note_describes_the_per_path_stub() {
    // @verify=EXT.PATH.4
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("crates/")
        .parent()
        .expect("repo root");
    let text = std::fs::read_to_string(root.join("docs/plans/00-INDEX.md"))
        .expect("read docs/plans/00-INDEX.md");
    assert!(
        text.contains("15 services"),
        "the note must name the 15 services of the committed route table"
    );
    assert!(
        text.contains("EXTERNAL_ROUTES") && text.contains("answers 404"),
        "the note must describe the explicit route table and the 404 fallback"
    );
    assert!(
        !text.contains("eight externals share one stub"),
        "the stale catch-all note is gone"
    );
}
