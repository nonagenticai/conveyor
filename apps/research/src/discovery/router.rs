//! The discovery HTTP surface: health, sources, federated search, and the two
//! graph routes — each read reachable by id-in-path (GET) and by id-in-body
//! (POST). The POST forms exist for the conveyor engine: a declared action's
//! path is static and a GET carries no body, so the by-id reads it dispatches
//! are body-carrying.
//!
//! Every adapter is queried concurrently and independently: one source failing
//! is a row in `sources_failed`, never a failed request. A source that cannot
//! answer references or citations is refused `422 source_lacks_graph` when it
//! is named explicitly — never answered `[]`, which would read as "this paper
//! cites nothing".

use std::sync::Arc;
use std::time::Duration;

use axum::Json;
use axum::Router;
use axum::extract::rejection::JsonRejection;
use axum::extract::{Path, Query, State};
use axum::http::HeaderMap;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use serde::Deserialize;
use serde_json::{Value, json};

use crate::discovery::adapters::{
    AdapterContext, Source, arxiv, core, crossref, europe_pmc, google_books, openalex, openlibrary,
    pubmed, semantic_scholar,
};
use crate::discovery::dedupe;
use crate::discovery::ids;
use crate::discovery::models::{
    AdapterCapabilities, GraphResponse, SearchRequest, SearchResponse, SourceStatus,
    SourcesResponse, Work,
};
use crate::discovery::snowball::{self, SnowballError};
use crate::discovery::store::Direction;
use crate::models::{ErrorDetail, ErrorResponse};
use crate::router::{now_iso8601, request_id};

/// The twelve operations of the service, in `METHOD path` spelling.
pub const ROUTES: &[(&str, &str)] = &[
    ("GET", "/health"),
    ("GET", "/health/live"),
    ("GET", "/health/ready"),
    ("GET", "/api/discovery/sources"),
    ("POST", "/api/discovery/search"),
    ("GET", "/api/discovery/papers/{id}"),
    ("GET", "/api/discovery/papers/{id}/references"),
    ("GET", "/api/discovery/papers/{id}/citations"),
    // The body-carrying forms the conveyor action surface dispatches: a declared
    // action cannot path-template, and a GET carries no body.
    ("POST", "/api/discovery/papers/read"),
    ("POST", "/api/discovery/papers/references"),
    ("POST", "/api/discovery/papers/citations"),
    ("POST", "/api/discovery/snowball"),
];

/// Default port. Deliberately not 8000 (taken on this estate) and not the
/// scraper's 8080.
pub const DEFAULT_PORT: u16 = 8810;

/// One adapter's deployment configuration.
#[derive(Debug, Clone)]
pub struct AdapterEndpoint {
    pub base_url: String,
    pub key: Option<String>,
    pub mailto: Option<String>,
}

impl AdapterEndpoint {
    fn from_env(
        base_url: &str,
        url_var: &str,
        key_var: Option<&str>,
        mailto_var: Option<&str>,
    ) -> Self {
        Self {
            base_url: std::env::var(url_var).unwrap_or_else(|_| base_url.to_string()),
            key: key_var.and_then(|name| std::env::var(name).ok()),
            mailto: mailto_var.and_then(|name| std::env::var(name).ok()),
        }
    }
}

#[derive(Debug, Clone)]
pub struct Config {
    pub bind_host: String,
    pub bind_port: u16,
    pub request_timeout_seconds: f64,
    /// The graph database. Absent is a supported mode: the live routes still answer and the
    /// snowball refuses `503 store_unconfigured`.
    pub database_url: Option<String>,
    pub db_max_connections: u32,
    pub semantic_scholar: AdapterEndpoint,
    pub arxiv: AdapterEndpoint,
    pub pubmed: AdapterEndpoint,
    pub europe_pmc: AdapterEndpoint,
    pub crossref: AdapterEndpoint,
    pub openalex: AdapterEndpoint,
    pub core: AdapterEndpoint,
    pub openlibrary: AdapterEndpoint,
    pub google_books: AdapterEndpoint,
}

impl Config {
    pub fn from_env() -> Self {
        Self {
            bind_host: std::env::var("BIND_HOST").unwrap_or_else(|_| "0.0.0.0".to_string()),
            bind_port: std::env::var("PORT")
                .ok()
                .and_then(|value| value.parse().ok())
                .unwrap_or(DEFAULT_PORT),
            request_timeout_seconds: std::env::var("REQUEST_TIMEOUT_SECONDS")
                .ok()
                .and_then(|value| value.parse().ok())
                .unwrap_or(30.0),
            database_url: std::env::var("DATABASE_URL")
                .ok()
                .filter(|url| !url.trim().is_empty()),
            db_max_connections: std::env::var("DB_MAX_CONNECTIONS")
                .ok()
                .and_then(|value| value.parse().ok())
                .unwrap_or(5),
            semantic_scholar: AdapterEndpoint::from_env(
                "https://api.semanticscholar.org/graph/v1",
                "DISCOVERY_SEMANTIC_SCHOLAR_URL",
                Some("SEMANTIC_SCHOLAR_API_KEY"),
                None,
            ),
            arxiv: AdapterEndpoint::from_env(
                "https://export.arxiv.org/api",
                "DISCOVERY_ARXIV_URL",
                None,
                None,
            ),
            pubmed: AdapterEndpoint::from_env(
                "https://eutils.ncbi.nlm.nih.gov/entrez/eutils",
                "DISCOVERY_PUBMED_URL",
                Some("PUBMED_API_KEY"),
                None,
            ),
            europe_pmc: AdapterEndpoint::from_env(
                "https://www.ebi.ac.uk/europepmc/webservices/rest",
                "DISCOVERY_EUROPE_PMC_URL",
                None,
                None,
            ),
            crossref: AdapterEndpoint::from_env(
                "https://api.crossref.org",
                "DISCOVERY_CROSSREF_URL",
                None,
                Some("CROSSREF_MAILTO"),
            ),
            openalex: AdapterEndpoint::from_env(
                "https://api.openalex.org",
                "DISCOVERY_OPENALEX_URL",
                None,
                Some("OPENALEX_MAILTO"),
            ),
            core: AdapterEndpoint::from_env(
                "https://api.core.ac.uk/v3",
                "DISCOVERY_CORE_URL",
                Some("CORE_API_KEY"),
                None,
            ),
            openlibrary: AdapterEndpoint::from_env(
                "https://openlibrary.org",
                "DISCOVERY_OPENLIBRARY_URL",
                None,
                None,
            ),
            google_books: AdapterEndpoint::from_env(
                "https://www.googleapis.com/books/v1",
                "DISCOVERY_GOOGLE_BOOKS_URL",
                Some("GOOGLE_BOOKS_API_KEY"),
                None,
            ),
        }
    }

    pub fn address(&self) -> String {
        format!("{}:{}", self.bind_host, self.bind_port)
    }
}

/// The nine sources, built once at startup with one shared HTTP client.
pub struct AppState {
    pub config: Arc<Config>,
    pub sources: Vec<Source>,
    pub store: Option<crate::discovery::store::Store>,
}

impl AppState {
    pub async fn new(config: Config) -> Result<Self, String> {
        let client = reqwest::Client::builder()
            .timeout(Duration::from_secs_f64(
                config.request_timeout_seconds.max(1.0),
            ))
            .build()
            .map_err(|error| format!("cannot build the HTTP client: {error}"))?;
        let sources = build_sources(&config, client);
        let store = match &config.database_url {
            Some(url) => Some(
                crate::discovery::store::Store::connect_and_migrate(url, config.db_max_connections)
                    .await
                    .map_err(|error| format!("the graph database is unavailable: {error}"))?,
            ),
            None => None,
        };
        Ok(Self {
            config: Arc::new(config),
            sources,
            store,
        })
    }
}

/// The per-adapter rate limits are the archived `resilience.py` budgets.
fn build_sources(config: &Config, client: reqwest::Client) -> Vec<Source> {
    let context = |source: &'static str, endpoint: &AdapterEndpoint, rate: f64, burst: u32| {
        AdapterContext::new(
            source,
            endpoint.base_url.clone(),
            endpoint.key.clone(),
            endpoint.mailto.clone(),
            client.clone(),
            rate,
            burst,
        )
    };
    let semantic_scholar_rate = if config.semantic_scholar.key.is_some() {
        80.0
    } else {
        1.0
    };
    let pubmed_rate = if config.pubmed.key.is_some() {
        10.0
    } else {
        3.0
    };
    let core_rate = if config.core.key.is_some() { 8.0 } else { 1.0 };
    vec![
        Source::SemanticScholar(semantic_scholar::SemanticScholar {
            context: context(
                "semantic_scholar",
                &config.semantic_scholar,
                semantic_scholar_rate,
                if semantic_scholar_rate > 1.0 { 10 } else { 1 },
            ),
        }),
        Source::Arxiv(arxiv::Arxiv {
            context: context("arxiv", &config.arxiv, 1.0, 3),
        }),
        Source::PubMed(pubmed::PubMed {
            context: context("pubmed", &config.pubmed, pubmed_rate, 3),
        }),
        Source::EuropePmc(europe_pmc::EuropePmc {
            context: context("europe_pmc", &config.europe_pmc, 3.0, 3),
        }),
        Source::Crossref(crossref::Crossref {
            context: context("crossref", &config.crossref, 5.0, 5),
        }),
        Source::OpenAlex(openalex::OpenAlex {
            context: context("openalex", &config.openalex, 10.0, 10),
        }),
        Source::Core(core::Core {
            context: context("core", &config.core, core_rate, 5),
        }),
        Source::OpenLibrary(openlibrary::OpenLibrary {
            context: context("openlibrary", &config.openlibrary, 0.3, 3),
        }),
        Source::GoogleBooks(google_books::GoogleBooks {
            context: context("google_books", &config.google_books, 1.0, 5),
        }),
    ]
}

pub fn build_app(state: AppState) -> Router {
    Router::new()
        .route("/health", get(health))
        .route("/health/live", get(health_live))
        .route("/health/ready", get(health_ready))
        .route("/api/discovery/sources", get(sources))
        .route("/api/discovery/search", post(search))
        .route("/api/discovery/papers/{id}", get(paper))
        .route("/api/discovery/papers/{id}/references", get(references))
        .route("/api/discovery/papers/{id}/citations", get(citations))
        .route("/api/discovery/papers/read", post(read_paper))
        .route("/api/discovery/papers/references", post(read_references))
        .route("/api/discovery/papers/citations", post(read_citations))
        .route("/api/discovery/snowball", post(snowball))
        .with_state(Arc::new(state))
}

async fn health(State(state): State<Arc<AppState>>) -> Json<Value> {
    let adapters: Vec<Value> = state
        .sources
        .iter()
        .map(|source| json!({"name": source.name(), "capabilities": source.capabilities()}))
        .collect();
    Json(json!({
        "status": "healthy",
        "timestamp": now_iso8601(),
        "service": "conveyor-research-discovery",
        "version": env!("CARGO_PKG_VERSION"),
        "adapters": adapters,
    }))
}

async fn health_live() -> Json<Value> {
    Json(json!({"status": "alive", "timestamp": now_iso8601()}))
}

async fn health_ready(State(state): State<Arc<AppState>>) -> Json<Value> {
    Json(json!({
        "status": "ready",
        "timestamp": now_iso8601(),
        "adapters_enabled": state.sources.len(),
    }))
}

async fn sources(State(state): State<Arc<AppState>>) -> Json<SourcesResponse> {
    Json(SourcesResponse {
        sources: state
            .sources
            .iter()
            .map(|source| SourceStatus {
                name: source.name().to_string(),
                enabled: true,
                capabilities: source.capabilities(),
                reason: None,
            })
            .collect(),
    })
}

/// Which capability a route needs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Capability {
    Search,
    References,
    Citations,
}

impl Capability {
    fn supported(self, capabilities: &AdapterCapabilities) -> bool {
        match self {
            Self::Search => capabilities.search,
            Self::References => capabilities.references,
            Self::Citations => capabilities.citations,
        }
    }

    fn name(self) -> &'static str {
        match self {
            Self::Search => "search",
            Self::References => "references",
            Self::Citations => "citations",
        }
    }
}

/// The sources a request names, or every source when it names none. Naming a
/// source that cannot do the asked thing is a `422`, never a silent skip: the
/// caller asked that source, and `[]` would be a false claim about the paper.
fn select<'a>(
    sources: &'a [Source],
    requested: Option<&[String]>,
    capability: Capability,
) -> Result<Vec<&'a Source>, Box<Response>> {
    let Some(names) = requested else {
        return Ok(sources
            .iter()
            .filter(|source| capability.supported(&source.capabilities()))
            .collect());
    };
    let mut chosen = Vec::new();
    for name in names {
        let Some(source) = sources.iter().find(|source| source.name() == name) else {
            return Err(Box::new(error_json(
                StatusCode::UNPROCESSABLE_ENTITY,
                "unknown_source",
                format!("unknown source '{name}'"),
            )));
        };
        if !capability.supported(&source.capabilities()) {
            return Err(Box::new(error_json(
                StatusCode::UNPROCESSABLE_ENTITY,
                "source_lacks_graph",
                format!(
                    "source '{name}' does not implement {}; it has no citation graph",
                    capability.name()
                ),
            )));
        }
        chosen.push(source);
    }
    Ok(chosen)
}

async fn search(
    State(state): State<Arc<AppState>>,
    payload: Result<Json<SearchRequest>, JsonRejection>,
) -> Response {
    let request = match payload {
        Ok(Json(request)) => request,
        Err(rejection) => {
            return error_json(rejection.status(), "invalid_request", rejection.body_text());
        }
    };
    if request.query.trim().is_empty() {
        return error_json(
            StatusCode::UNPROCESSABLE_ENTITY,
            "invalid_request",
            "query: must not be empty".to_string(),
        );
    }
    if let (Some(min), Some(max)) = (request.year_min, request.year_max)
        && min > max
    {
        return error_json(
            StatusCode::UNPROCESSABLE_ENTITY,
            "invalid_request",
            "year_min: must not be greater than year_max".to_string(),
        );
    }
    let selected = match select(
        &state.sources,
        request.sources.as_deref(),
        Capability::Search,
    ) {
        Ok(selected) => selected,
        Err(response) => return *response,
    };
    let limit = request.effective_limit();
    let results = futures_util::future::join_all(selected.iter().map(|source| {
        let name = source.name().to_string();
        let query = request.query.clone();
        async move {
            (
                name,
                source
                    .search(
                        &query,
                        limit,
                        request.offset,
                        request.year_min,
                        request.year_max,
                    )
                    .await,
            )
        }
    }))
    .await;

    let (succeeded, failed) = partition(results);
    let merged = dedupe::merge(succeeded);
    let total = merged.len();
    Json(SearchResponse {
        results: merged,
        total,
        sources_queried: selected
            .iter()
            .map(|source| source.name().to_string())
            .collect(),
        sources_failed: failed,
    })
    .into_response()
}

async fn paper(State(state): State<Arc<AppState>>, Path(id): Path<String>) -> Response {
    paper_by_id(state, id).await
}

/// The body the engine sends: a declared action's path is static, so the id travels.
///
/// `deny_unknown_fields` keeps the code as strict as the published document: the lock's
/// request bodies say `additionalProperties: false`, so an extra member must be the same
/// `422 invalid_request` the body's own parse errors produce.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct ReadIn {
    id: String,
}

async fn read_paper(
    State(state): State<Arc<AppState>>,
    payload: Result<Json<ReadIn>, JsonRejection>,
) -> Response {
    let request = match payload {
        Ok(Json(request)) => request,
        Err(rejection) => {
            return error_json(rejection.status(), "invalid_request", rejection.body_text());
        }
    };
    paper_by_id(state, request.id).await
}

async fn paper_by_id(state: Arc<AppState>, id: String) -> Response {
    let Some(identifier) = ids::parse(&id) else {
        return error_json(
            StatusCode::UNPROCESSABLE_ENTITY,
            "invalid_identifier",
            format!("id: '{id}' is not a recognised identifier"),
        );
    };
    let results = futures_util::future::join_all(state.sources.iter().map(|source| {
        let identifier = identifier.clone();
        async move { source.get(&identifier).await }
    }))
    .await;

    let mut found: Vec<(String, Vec<Work>)> = Vec::new();
    let mut failed: Vec<String> = Vec::new();
    for (source, result) in state.sources.iter().zip(results) {
        match result {
            Ok(Some(work)) => found.push((source.name().to_string(), vec![work])),
            Ok(None) => {}
            Err(_) => failed.push(source.name().to_string()),
        }
    }
    if found.is_empty() {
        return error_json(
            StatusCode::NOT_FOUND,
            "not_found",
            format!("no source knows '{id}'"),
        );
    }
    let mut merged = dedupe::merge(found);
    let work = merged.remove(0);
    Json(json!({"work": work, "sources_failed": failed})).into_response()
}

#[derive(Debug, Deserialize)]
struct GraphQuery {
    #[serde(default)]
    sources: Option<String>,
    #[serde(default)]
    limit: Option<usize>,
}

async fn references(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
    Query(query): Query<GraphQuery>,
) -> Response {
    graph(state, id, query, Capability::References).await
}

async fn citations(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
    Query(query): Query<GraphQuery>,
) -> Response {
    graph(state, id, query, Capability::Citations).await
}

/// The body the engine sends for a graph read: the id travels in the body and
/// the source list keeps the GET route's comma-separated spelling, so one
/// contract covers both forms.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct GraphIn {
    id: String,
    #[serde(default)]
    sources: Option<String>,
    #[serde(default)]
    limit: Option<usize>,
}

async fn read_references(
    State(state): State<Arc<AppState>>,
    payload: Result<Json<GraphIn>, JsonRejection>,
) -> Response {
    read_graph(state, payload, Capability::References).await
}

async fn read_citations(
    State(state): State<Arc<AppState>>,
    payload: Result<Json<GraphIn>, JsonRejection>,
) -> Response {
    read_graph(state, payload, Capability::Citations).await
}

async fn read_graph(
    state: Arc<AppState>,
    payload: Result<Json<GraphIn>, JsonRejection>,
    capability: Capability,
) -> Response {
    let request = match payload {
        Ok(Json(request)) => request,
        Err(rejection) => {
            return error_json(rejection.status(), "invalid_request", rejection.body_text());
        }
    };
    graph(
        state,
        request.id,
        GraphQuery {
            sources: request.sources,
            limit: request.limit,
        },
        capability,
    )
    .await
}

async fn graph(
    state: Arc<AppState>,
    id: String,
    query: GraphQuery,
    capability: Capability,
) -> Response {
    let Some(identifier) = ids::parse(&id) else {
        return error_json(
            StatusCode::UNPROCESSABLE_ENTITY,
            "invalid_identifier",
            format!("id: '{id}' is not a recognised identifier"),
        );
    };
    let requested: Option<Vec<String>> = query.sources.as_deref().map(|sources| {
        sources
            .split(',')
            .map(str::trim)
            .filter(|name| !name.is_empty())
            .map(str::to_string)
            .collect()
    });
    let selected = match select(&state.sources, requested.as_deref(), capability) {
        Ok(selected) => selected,
        Err(response) => return *response,
    };
    let limit = query.limit.unwrap_or(100).clamp(1, 500);
    let results = futures_util::future::join_all(selected.iter().map(|source| {
        let name = source.name().to_string();
        let identifier = identifier.clone();
        async move {
            let result = match capability {
                Capability::References => source.references(&identifier, limit).await,
                Capability::Citations => source.citations(&identifier, limit).await,
                Capability::Search => Ok(Vec::new()),
            };
            (name, result)
        }
    }))
    .await;

    let (succeeded, failed) = partition(results);
    Json(GraphResponse {
        results: dedupe::merge(succeeded),
        sources_queried: selected
            .iter()
            .map(|source| source.name().to_string())
            .collect(),
        sources_failed: failed,
    })
    .into_response()
}

/// Split per-source answers into successes (batch-named) and failures (named).
#[allow(clippy::type_complexity)]
fn partition(
    results: Vec<(
        String,
        Result<Vec<Work>, crate::discovery::resilience::AdapterError>,
    )>,
) -> (Vec<(String, Vec<Work>)>, Vec<String>) {
    let mut succeeded = Vec::new();
    let mut failed = Vec::new();
    for (name, result) in results {
        match result {
            Ok(works) => succeeded.push((name.clone(), works)),
            Err(error) => {
                tracing::warn!(source = %name, %error, "a source failed; the search continues");
                failed.push(name.clone());
            }
        }
    }
    (succeeded, failed)
}

#[derive(Debug, Deserialize)]
struct SnowballIn {
    seed: String,
    #[serde(default)]
    direction: Option<String>,
    #[serde(default = "default_depth")]
    max_depth: usize,
    #[serde(default = "default_limit")]
    limit: usize,
    #[serde(default)]
    sources: Option<Vec<String>>,
}

fn default_depth() -> usize {
    1
}

fn default_limit() -> usize {
    100
}

/// `POST /api/discovery/snowball` — stored edges are reused; only the frontier's unknown pairs
/// reach an upstream source. The caller's tenant is the `x-tenant-id` header: the service sits
/// behind the cluster's ext-authz, which sets it.
async fn snowball(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    payload: Result<Json<SnowballIn>, JsonRejection>,
) -> Response {
    let request = match payload {
        Ok(Json(request)) => request,
        Err(rejection) => {
            return error_json(rejection.status(), "invalid_request", rejection.body_text());
        }
    };
    let Some(store) = state.store.as_ref() else {
        return error_json(
            StatusCode::SERVICE_UNAVAILABLE,
            "store_unconfigured",
            "the graph store is not configured on this deployment (DATABASE_URL)".to_string(),
        );
    };
    let tenant = headers
        .get("x-tenant-id")
        .and_then(|value| value.to_str().ok())
        .and_then(|value| uuid::Uuid::parse_str(value).ok());
    let Some(tenant) = tenant else {
        return error_json(
            StatusCode::UNPROCESSABLE_ENTITY,
            "tenant_required",
            "x-tenant-id: a UUID tenant header is required".to_string(),
        );
    };
    let direction = match request.direction.as_deref() {
        None => Direction::Both,
        Some(raw) => match Direction::parse(raw) {
            Some(direction) => direction,
            None => {
                return error_json(
                    StatusCode::UNPROCESSABLE_ENTITY,
                    "invalid_request",
                    format!("direction: '{raw}' is not backward, forward or both"),
                );
            }
        },
    };
    let snowball_request = snowball::SnowballRequest {
        seed: request.seed,
        direction,
        max_depth: request.max_depth,
        limit: request.limit,
        sources: request.sources,
    };
    match snowball::run(store, &state.sources, tenant, &snowball_request).await {
        Ok(outcome) => Json(outcome).into_response(),
        Err(error @ (SnowballError::DepthAboveCap | SnowballError::LimitAboveCap)) => {
            let code = match error {
                SnowballError::DepthAboveCap => "depth_above_cap",
                _ => "limit_above_cap",
            };
            error_json(StatusCode::UNPROCESSABLE_ENTITY, code, error.to_string())
        }
        Err(error @ SnowballError::InvalidSeed(_)) => error_json(
            StatusCode::UNPROCESSABLE_ENTITY,
            "invalid_identifier",
            error.to_string(),
        ),
        Err(error @ SnowballError::UnknownSource(_)) => error_json(
            StatusCode::UNPROCESSABLE_ENTITY,
            "unknown_source",
            error.to_string(),
        ),
        Err(error @ SnowballError::SourceLacksGraph(_)) => error_json(
            StatusCode::UNPROCESSABLE_ENTITY,
            "source_lacks_graph",
            error.to_string(),
        ),
        Err(SnowballError::Store(error)) => error_json(
            StatusCode::INTERNAL_SERVER_ERROR,
            "store_error",
            error.to_string(),
        ),
    }
}

fn error_json(status: StatusCode, code: &str, message: String) -> Response {
    let detail = ErrorDetail {
        code: code.to_string(),
        message,
        status: status.as_u16(),
        request_id: Some(request_id()),
        timestamp: Some(now_iso8601()),
        details: None,
    };
    (status, Json(ErrorResponse { error: detail })).into_response()
}

/// The contract document this service serves. There is no reference service to
/// capture from — this document is authored with the service, and
/// `--check-lock` keeps the routes and the document in step.
pub fn openapi() -> Value {
    crate::discovery::contract::lock()
        .unwrap_or_else(|error| panic!("the embedded discovery contract is unreadable: {error}"))
}
