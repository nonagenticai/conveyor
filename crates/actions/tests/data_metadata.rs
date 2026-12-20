//! The four `data.*` metadata reads (conveyor#2781): `data.catalog_list|get` and
//! `data.glossary_list|get` serve the embedded `data-entities/v2` catalogue, filter it and
//! refuse an unknown table or term by name.

#[path = "support/mod.rs"]
mod support;

use serde_json::{Value, json};

/// The catalogue embedded by the four metadata reads; the counts follow the migrations.
const EMBEDDED_CATALOGUE: &str =
    include_str!("../../../docs/design/architecture/data-entities.json");

/// The body's output section (actions answer `{output: …}`).
fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn catalogue_and_glossary_reads_serve_the_embedded_v2_document() {
    let pg = support::Pg::fresh().await;
    let _seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    // data.catalog_list: the whole table catalogue, then one narrowing filter.
    let (status, body) = running
        .invoke(
            "data.catalog_list",
            "dev:alice",
            json!({}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "data.catalog_list: {body}");
    let list = output(&body);
    assert_eq!(list["schema_version"], "data-entities/v2", "{list}");
    let embedded: Value =
        serde_json::from_str(EMBEDDED_CATALOGUE).expect("embedded catalogue is valid JSON");
    let tables = list["tables"].as_array().expect("tables array");
    assert_eq!(
        tables.len(),
        embedded["entities"]
            .as_array()
            .expect("entities array")
            .len(),
        "the catalogue carries every table"
    );
    assert!(
        tables
            .iter()
            .all(|table| table["column_count"].as_u64().is_some()),
        "every table row carries its column count"
    );

    let (status, body) = running
        .invoke(
            "data.catalog_list",
            "dev:alice",
            json!({"context": "spine"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "data.catalog_list filter: {body}");
    let filtered = output(&body)["tables"].as_array().expect("filtered tables");
    assert!(!filtered.is_empty(), "the spine context has tables");
    assert!(
        filtered.iter().all(|table| table["context"] == "spine"),
        "the context filter excludes every other context"
    );

    // data.catalog_get: one table with its columns and definitions, and a named refusal.
    let (status, body) = running
        .invoke(
            "data.catalog_get",
            "dev:alice",
            json!({"table": "tenant"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "data.catalog_get: {body}");
    let table = output(&body);
    assert_eq!(table["table"], "tenant", "{table}");
    assert!(
        table["columns"]
            .as_array()
            .is_some_and(|columns| !columns.is_empty()),
        "the table row carries its columns: {table}"
    );
    let (status, body) = running
        .invoke(
            "data.catalog_get",
            "dev:alice",
            json!({"table": "no_such_table"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 404, "unknown table is a 404: {body}");
    assert!(
        body.to_string().contains("no_such_table"),
        "the refusal names the table: {body}"
    );

    // data.glossary_list: every term, plus a case-insensitive query.
    let (status, body) = running
        .invoke(
            "data.glossary_list",
            "dev:alice",
            json!({}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "data.glossary_list: {body}");
    let glossary = output(&body);
    assert_eq!(glossary["schema_version"], "data-entities/v2", "{glossary}");
    let terms = glossary["terms"].as_array().expect("terms array");
    assert_eq!(
        terms.len(),
        embedded["glossary"]
            .as_array()
            .expect("glossary array")
            .len(),
        "the glossary carries every term"
    );

    let (status, body) = running
        .invoke(
            "data.glossary_list",
            "dev:alice",
            json!({"query": "ABSENCE_HTTP_STATUS"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "data.glossary_list query: {body}");
    let matched = output(&body)["terms"].as_array().expect("matched terms");
    assert!(
        matched
            .iter()
            .any(|term| term["term"] == "absence_http_status"),
        "the query is case-insensitive and matches the term: {matched:?}"
    );

    // data.glossary_get: one term and a named refusal.
    let (status, body) = running
        .invoke(
            "data.glossary_get",
            "dev:alice",
            json!({"term": "absence_http_status"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "data.glossary_get: {body}");
    let term = output(&body);
    assert_eq!(term["term"], "absence_http_status", "{term}");
    assert!(
        term["definition"]
            .as_str()
            .is_some_and(|text| !text.is_empty()),
        "the term carries its definition: {term}"
    );
    let (status, body) = running
        .invoke(
            "data.glossary_get",
            "dev:alice",
            json!({"term": "no_such_term"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 404, "unknown term is a 404: {body}");
    assert!(
        body.to_string().contains("no_such_term"),
        "the refusal names the term: {body}"
    );

    running.shutdown().await;
}
