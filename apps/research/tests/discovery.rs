//! The discovery service's acceptance (@1732 P1).
//!
//! Four scenarios, one per `@verify` id in the issue:
//!
//! - `@verify=discovery-sources-listed` — every adapter declares what it can do.
//! - `@verify=discovery-search-deduped` — two sources returning one DOI yield
//!   one work naming both, under the normalised identifier.
//! - `@verify=discovery-source-failure-contained` — one source failing is a row
//!   in `sources_failed`; the others still answer.
//! - `@verify=discovery-graph-honest` — a source without a citation graph is
//!   refused `422 source_lacks_graph`, never answered `[]`.
//!
//! The adapter endpoints are pointed at a local stub through the deployment
//! configuration (`DISCOVERY_*_URL`), so the HTTP path is real and no test
//! reaches the internet.

use axum::Router;
use axum::body::Body;
use axum::extract::Path as AxumPath;
use axum::http::{Request, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use http_body_util::BodyExt;
use serde_json::{Value, json};
use tower::ServiceExt;

use conveyor_research::discovery::router::{AppState, Config, build_app};

const HOST: &str = "127.0.0.1";

/// One stub server standing in for nine sources, each behind its own prefix.
async fn stub_server() -> String {
    let router = Router::new()
        // Semantic Scholar: one work under a lowercase DOI.
        .route("/graph/v1/paper/search", get(semantic_scholar_search))
        .route("/graph/v1/paper/{id}", get(semantic_scholar_paper))
        // Semantic Scholar's citation graph: one citing work, so the citations
        // POST is asserted against a real answer instead of an empty array.
        .route(
            "/graph/v1/paper/{id}/citations",
            get(semantic_scholar_citations),
        )
        // OpenAlex: the same work under an uppercase DOI URL.
        .route("/openalex/works", get(openalex_search))
        .route("/openalex/works/{id}", get(missing))
        // Crossref: every call fails, which is the containment scenario.
        .route("/crossref/works", get(internal_error))
        .route("/crossref/works/{doi}", get(internal_error))
        // Open Library: no citation graph at all.
        .route("/openlibrary/search.json", get(openlibrary_search));
    let listener = tokio::net::TcpListener::bind((HOST, 0))
        .await
        .expect("bind stub server");
    let address = listener.local_addr().expect("stub address");
    tokio::spawn(async move {
        axum::serve(listener, router).await.expect("stub server");
    });
    format!("http://{address}")
}

async fn semantic_scholar_search() -> Response {
    axum::Json(json!({
        "total": 1,
        "data": [{
            "paperId": "abc123",
            "title": "The Goal",
            "abstract": "A process of ongoing improvement.",
            "authors": [{"name": "Eliyahu Goldratt"}],
            "year": 1984,
            "venue": "North River Press",
            "citationCount": 42,
            "externalIds": {"DOI": "10.1000/ABC"}
        }]
    }))
    .into_response()
}

async fn semantic_scholar_paper(AxumPath(_id): AxumPath<String>) -> Response {
    axum::Json(json!({
        "paperId": "abc123",
        "title": "The Goal",
        "abstract": "A process of ongoing improvement.",
        "authors": [{"name": "Eliyahu Goldratt"}],
        "year": 1984,
        "venue": "North River Press",
        "citationCount": 42,
        "externalIds": {"DOI": "10.1000/ABC"}
    }))
    .into_response()
}

async fn semantic_scholar_citations(AxumPath(_id): AxumPath<String>) -> Response {
    axum::Json(json!({
        "data": [{
            "citingPaper": {
                "paperId": "def456",
                "title": "The Goal: a process of ongoing improvement",
                "abstract": "A novel about constraints.",
                "authors": [{"name": "Eliyahu Goldratt"}],
                "year": 1984,
                "venue": "North River Press",
                "externalIds": {"DOI": "10.1000/CITING"}
            }
        }]
    }))
    .into_response()
}

async fn openalex_search() -> Response {
    axum::Json(json!({
        "results": [{
            "id": "https://openalex.org/W2741809807",
            "doi": "https://doi.org/10.1000/abc",
            "title": "The Goal: a process of ongoing improvement",
            "publication_year": 1984,
            "cited_by_count": 50,
            "authorships": [{"author": {"display_name": "Eliyahu Goldratt"}}],
            "abstract_inverted_index": {"a": [0], "process": [1]}
        }]
    }))
    .into_response()
}

async fn openlibrary_search() -> Response {
    axum::Json(json!({"docs": [{"key": "/works/OL123W", "title": "The Goal"}]})).into_response()
}

async fn internal_error() -> Response {
    (StatusCode::INTERNAL_SERVER_ERROR, "boom").into_response()
}

async fn missing(AxumPath(_id): AxumPath<String>) -> Response {
    StatusCode::NOT_FOUND.into_response()
}

fn config(base: &str) -> Config {
    Config {
        bind_host: HOST.to_string(),
        bind_port: 0,
        request_timeout_seconds: 5.0,
        database_url: None,
        db_max_connections: 1,
        semantic_scholar: endpoint(format!("{base}/graph/v1")),
        arxiv: endpoint(format!("{base}/arxiv")),
        pubmed: endpoint(format!("{base}/pubmed")),
        europe_pmc: endpoint(format!("{base}/europepmc")),
        crossref: endpoint(format!("{base}/crossref")),
        openalex: endpoint(format!("{base}/openalex")),
        core: endpoint(format!("{base}/core")),
        openlibrary: endpoint(format!("{base}/openlibrary")),
        google_books: endpoint(format!("{base}/googlebooks")),
    }
}

fn endpoint(base_url: String) -> conveyor_research::discovery::router::AdapterEndpoint {
    conveyor_research::discovery::router::AdapterEndpoint {
        base_url,
        key: None,
        mailto: None,
    }
}

async fn fetch_get(app: &Router, path: &str) -> (StatusCode, Value) {
    let response = app
        .clone()
        .oneshot(
            Request::builder()
                .method("GET")
                .uri(path)
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");
    let status = response.status();
    let bytes = response
        .into_body()
        .collect()
        .await
        .expect("body")
        .to_bytes();
    (
        status,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    )
}

async fn post(app: &Router, path: &str, body: &Value) -> (StatusCode, Value) {
    let response = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri(path)
                .header("content-type", "application/json")
                .body(Body::from(body.to_string()))
                .expect("request"),
        )
        .await
        .expect("response");
    let status = response.status();
    let bytes = response
        .into_body()
        .collect()
        .await
        .expect("body")
        .to_bytes();
    (
        status,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    )
}

/// The lock documents each operation's own refusals: a malformed query is a
/// 400 on the GET graph routes, a malformed body is a 400/415 on every POST, and
/// the graph 422 names all three causes the handler can produce.
///
/// @verify=discovery-lock-refusals-per-operation
/// @verify=discovery-post-graph-refusals-complete
/// @verify=discovery-snowball-store-error-documented
#[test]
fn the_lock_documents_each_operations_own_refusals() {
    let lock = conveyor_research::discovery::contract::lock().expect("the lock parses");
    let codes = |path: &str, method: &str| -> Vec<String> {
        lock["paths"][path][method]["responses"]
            .as_object()
            .expect("a responses object")
            .keys()
            .cloned()
            .collect()
    };
    let description = |path: &str, method: &str| -> String {
        lock["paths"][path][method]["responses"]["422"]["description"]
            .as_str()
            .expect("a 422 description")
            .to_owned()
    };

    // A GET parses no body, but it does parse the query: `?limit=abc` is a 400,
    // and the 422 carries every cause `graph`/`select` can emit.
    for (path, capability) in [
        ("/api/discovery/papers/{id}/references", "references"),
        ("/api/discovery/papers/{id}/citations", "citations"),
    ] {
        let got = codes(path, "get");
        assert!(
            got.contains(&"400".to_string()),
            "{path}: the query can be malformed: {got:?}"
        );
        assert!(
            !got.contains(&"415".to_string()),
            "{path}: a GET has no content type: {got:?}"
        );
        let text = description(path, "get");
        for code in ["invalid_identifier", "unknown_source", "source_lacks_graph"] {
            assert!(text.contains(code), "{path} omits {code}: {text}");
        }
        assert!(
            text.contains(capability),
            "{path} names another capability: {text}"
        );
    }

    // Every POST parses a body; the three paper reads also parse the id.
    for path in [
        "/api/discovery/papers/read",
        "/api/discovery/papers/references",
        "/api/discovery/papers/citations",
        "/api/discovery/search",
        "/api/discovery/snowball",
    ] {
        let got = codes(path, "post");
        for code in ["400", "415", "422"] {
            assert!(
                got.contains(&code.to_string()),
                "{path} parses a body and must document {code}: {got:?}"
            );
        }
    }

    // The POST graph routes carry the same four causes as their GET forms.
    for (path, capability) in [
        ("/api/discovery/papers/references", "references"),
        ("/api/discovery/papers/citations", "citations"),
    ] {
        let text = description(path, "post");
        for code in [
            "invalid_identifier",
            "unknown_source",
            "source_lacks_graph",
            "invalid_request",
        ] {
            assert!(text.contains(code), "{path} omits {code}: {text}");
        }
        assert!(
            text.contains(capability),
            "{path} names another capability: {text}"
        );
    }

    // The snowball's store failure is a documented 500 naming its code.
    let snowball = codes("/api/discovery/snowball", "post");
    assert!(
        snowball.contains(&"500".to_string()),
        "the snowball documents its store failure: {snowball:?}"
    );
    let store = lock["paths"]["/api/discovery/snowball"]["post"]["responses"]["500"]["description"]
        .as_str()
        .expect("a 500 description");
    assert!(
        store.contains("store_error"),
        "the 500 names the store_error code: {store}"
    );
}

#[tokio::test]
async fn every_adapter_declares_what_it_can_do() {
    // @verify=discovery-sources-listed
    let base = stub_server().await;
    let app = build_app(AppState::new(config(&base)).await.expect("state"));
    let (status, body) = fetch_get(&app, "/api/discovery/sources").await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let sources = body["sources"].as_array().expect("sources");
    assert_eq!(sources.len(), 9, "{body}");
    let by_name = |name: &str| {
        sources
            .iter()
            .find(|source| source["name"] == name)
            .unwrap_or_else(|| panic!("{name} is listed"))
            .clone()
    };

    for name in ["semantic_scholar", "pubmed", "europe_pmc", "openalex"] {
        let source = by_name(name);
        assert_eq!(source["enabled"], true, "{name}");
        assert_eq!(source["capabilities"]["search"], true, "{name}");
        assert_eq!(source["capabilities"]["references"], true, "{name}");
        assert_eq!(source["capabilities"]["citations"], true, "{name}");
    }
    let crossref = by_name("crossref");
    assert_eq!(crossref["capabilities"]["references"], true);
    assert_eq!(
        crossref["capabilities"]["citations"], false,
        "Crossref cannot cite-forward"
    );

    for name in ["arxiv", "core", "openlibrary", "google_books"] {
        let source = by_name(name);
        assert_eq!(source["capabilities"]["search"], true, "{name}");
        assert_eq!(source["capabilities"]["references"], false, "{name}");
        assert_eq!(source["capabilities"]["citations"], false, "{name}");
    }
}

#[tokio::test]
async fn one_query_federates_and_deduplicates() {
    // @verify=discovery-search-deduped
    let base = stub_server().await;
    let app = build_app(AppState::new(config(&base)).await.expect("state"));
    let (status, body) = post(
        &app,
        "/api/discovery/search",
        &json!({"query": "the goal", "sources": ["semantic_scholar", "openalex"]}),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let results = body["results"].as_array().expect("results");
    assert_eq!(results.len(), 1, "one DOI, one work: {body}");
    let work = &results[0];
    assert_eq!(
        work["id"], "doi:10.1000/abc",
        "the identifier is normalised"
    );
    assert_eq!(
        work["sources"],
        json!(["semantic_scholar", "openalex"]),
        "both sources are named"
    );
    assert_eq!(body["sources_failed"], json!([]));
}

#[tokio::test]
async fn one_unhealthy_source_does_not_fail_the_search() {
    // @verify=discovery-source-failure-contained
    let base = stub_server().await;
    let app = build_app(AppState::new(config(&base)).await.expect("state"));
    let (status, body) = post(
        &app,
        "/api/discovery/search",
        &json!({"query": "the goal", "sources": ["semantic_scholar", "crossref"]}),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(
        body["sources_failed"],
        json!(["crossref"]),
        "the failed source is named: {body}"
    );
    let results = body["results"].as_array().expect("results");
    assert_eq!(
        results.len(),
        1,
        "the healthy source still answered: {body}"
    );
}

#[tokio::test]
async fn a_source_without_graph_support_says_so() {
    // @verify=discovery-graph-honest
    let base = stub_server().await;
    let app = build_app(AppState::new(config(&base)).await.expect("state"));

    // Named explicitly: refused, never an empty list standing in for support.
    let (status, body) = fetch_get(
        &app,
        "/api/discovery/papers/doi:10.1000%2Fabc/references?sources=openlibrary",
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{body}");
    assert_eq!(body["error"]["code"], "source_lacks_graph", "{body}");
    assert!(
        body["error"]["message"]
            .as_str()
            .is_some_and(|message| message.contains("openlibrary")),
        "{body}"
    );

    // Not named: the capable sources are asked and the incapable ones are not.
    let (status, body) = fetch_get(
        &app,
        "/api/discovery/papers/doi:10.1000%2Fabc/references?sources=arxiv",
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{body}");

    let (status, body) =
        fetch_get(&app, "/api/discovery/papers/doi:10.1000%2Fabc/references").await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let queried = body["sources_queried"].as_array().expect("queried");
    assert!(
        !queried.iter().any(|name| name == "openlibrary"),
        "an incapable source is never asked: {body}"
    );
}

/// The body-carrying forms the conveyor action surface dispatches are the
/// path forms with the id moved into the body.
///
/// @verify=discovery-post-refuses-unknown-fields
/// @verify=discovery-citations-return-works
/// @verify=discovery-graph-refuses-unknown-fields
#[tokio::test]
async fn the_body_carrying_reads_match_the_path_form() {
    let base = stub_server().await;
    let app = build_app(AppState::new(config(&base)).await.expect("state"));

    let (status, body) = post(
        &app,
        "/api/discovery/papers/read",
        &json!({"id": "doi:10.1000/abc"}),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["work"]["title"], "The Goal", "{body}");

    let (status, body) = post(
        &app,
        "/api/discovery/papers/references",
        &json!({"id": "doi:10.1000/abc", "sources": "openlibrary"}),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{body}");
    assert_eq!(body["error"]["code"], "source_lacks_graph", "{body}");

    let (status, body) = post(
        &app,
        "/api/discovery/papers/citations",
        &json!({"id": "doi:10.1000/abc"}),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let results = body["results"].as_array().expect("results");
    assert!(
        results
            .iter()
            .any(|work| work["id"] == "doi:10.1000/citing"),
        "the citing work the stub provides is returned: {body}"
    );
    let failed = body["sources_failed"].as_array().expect("sources_failed");
    assert!(
        failed.iter().any(|name| name == "europe_pmc"),
        "the source the stub does not serve (europe_pmc) is named, not silently empty: {body}"
    );

    // A body without the id is the service's own typed refusal, not a 500.
    let (status, body) = post(&app, "/api/discovery/papers/read", &json!({})).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{body}");
    assert_eq!(body["error"]["code"], "invalid_request", "{body}");

    // The published document says additionalProperties: false; an unknown member
    // must be refused by the same typed error the body's own parse errors produce.
    let (status, body) = post(
        &app,
        "/api/discovery/papers/read",
        &json!({"id": "doi:10.1000/abc", "extra": 1}),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{body}");
    assert_eq!(body["error"]["code"], "invalid_request", "{body}");
    assert!(
        body["error"]["message"]
            .as_str()
            .is_some_and(|message| message.contains("extra")),
        "the refusal names the unknown member: {body}"
    );

    // The graph body struct is strict too: without `deny_unknown_fields` this
    // request would reach the sources and answer 200.
    let (status, body) = post(
        &app,
        "/api/discovery/papers/references",
        &json!({"id": "doi:10.1000/abc", "extra": 1}),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{body}");
    assert_eq!(body["error"]["code"], "invalid_request", "{body}");
}
