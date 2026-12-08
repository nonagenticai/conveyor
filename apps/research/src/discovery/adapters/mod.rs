//! The nine source adapters, one module each, behind one enum.
//!
//! Enum dispatch rather than `dyn`: the trait would need async methods, and an
//! enum keeps every adapter's concrete type visible to the compiler without an
//! allocation per call.
//!
//! **No caller-supplied URL ever reaches this HTTP client.** Every base URL is
//! a constant (overridable only by deployment configuration), so the scraper's
//! SSRF guard is not needed here; the router never fetches a URL from a request.

pub mod arxiv;
pub mod core;
pub mod crossref;
pub mod europe_pmc;
pub mod google_books;
pub mod openalex;
pub mod openlibrary;
pub mod pubmed;
pub mod semantic_scholar;

use std::time::Duration;

use reqwest::Client;
use serde_json::Value;

use crate::discovery::ids::Identifier;
use crate::discovery::models::{AdapterCapabilities, Work};
use crate::discovery::resilience::{AdapterError, CircuitBreaker, RateLimiter};

/// The user agent every adapter sends. Crossref and OpenAlex ask for a contact
/// address in the UA ("polite pool"); the deployment can name its own.
pub const USER_AGENT: &str = "conveyor-research-discovery/1.0";

/// What one adapter needs to run.
pub struct AdapterContext {
    pub client: Client,
    pub limiter: RateLimiter,
    pub breaker: CircuitBreaker,
    pub source: &'static str,
    pub base_url: String,
    pub key: Option<String>,
    pub mailto: Option<String>,
}

impl AdapterContext {
    pub fn new(
        source: &'static str,
        base_url: impl Into<String>,
        key: Option<String>,
        mailto: Option<String>,
        client: Client,
        rate: f64,
        burst: u32,
    ) -> Self {
        Self {
            client,
            limiter: RateLimiter::new(rate, burst),
            breaker: CircuitBreaker::new(5, Duration::from_secs(60)),
            source,
            base_url: base_url.into(),
            key,
            mailto,
        }
    }

    /// A request against `path`, with the standard headers applied.
    pub fn request(&self, path: &str) -> reqwest::RequestBuilder {
        self.client
            .get(format!("{}{path}", self.base_url.trim_end_matches('/')))
            .header(reqwest::header::USER_AGENT, self.user_agent())
            .header(reqwest::header::ACCEPT, "application/json")
    }

    fn user_agent(&self) -> String {
        match &self.mailto {
            Some(mailto) => format!("{USER_AGENT} (mailto:{mailto})"),
            None => USER_AGENT.to_string(),
        }
    }

    /// Send through the limiter and the breaker, returning the body as text.
    pub async fn send_text(
        &self,
        request: reqwest::RequestBuilder,
    ) -> Result<String, AdapterError> {
        if self.breaker.is_open().await {
            return Err(AdapterError::CircuitOpen {
                source_name: self.source,
            });
        }
        self.limiter.acquire().await;
        let response = match request.send().await {
            Ok(response) => response,
            Err(error) => {
                self.breaker.record_failure().await;
                return Err(AdapterError::upstream(self.source, error.to_string()));
            }
        };
        let status = response.status();
        let body = match response.text().await {
            Ok(body) => body,
            Err(error) => {
                self.breaker.record_failure().await;
                return Err(AdapterError::upstream(self.source, error.to_string()));
            }
        };
        if !status.is_success() {
            self.breaker.record_failure().await;
            return Err(AdapterError::upstream(
                self.source,
                format!("HTTP {}: {}", status.as_u16(), truncate(&body)),
            ));
        }
        self.breaker.record_success().await;
        Ok(body)
    }

    pub async fn send_json(&self, request: reqwest::RequestBuilder) -> Result<Value, AdapterError> {
        let body = self.send_text(request).await?;
        serde_json::from_str(&body).map_err(|error| {
            AdapterError::upstream(self.source, format!("unreadable JSON: {error}"))
        })
    }
}

/// The body of an error message, bounded so a 200-with-an-error-page cannot
/// flood a response.
pub fn truncate(body: &str) -> String {
    const LIMIT: usize = 300;
    let trimmed = body.trim();
    if trimmed.len() <= LIMIT {
        return trimmed.to_string();
    }
    let mut cut = LIMIT;
    while cut > 0 && !trimmed.is_char_boundary(cut) {
        cut -= 1;
    }
    format!("{}…", &trimmed[..cut])
}

/// Drop inline markup (`<i>`, `<sup>`) some sources embed in titles and
/// abstracts. The archived adapters kept the text and lost the tags.
pub fn strip_tags(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut inside = false;
    for character in text.chars() {
        match character {
            '<' => inside = true,
            '>' => inside = false,
            _ if !inside => out.push(character),
            _ => {}
        }
    }
    out
}

/// Collapse whitespace the way the archived adapters did before returning text.
pub fn collapse(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// One of the nine sources.
pub enum Source {
    SemanticScholar(semantic_scholar::SemanticScholar),
    Arxiv(arxiv::Arxiv),
    PubMed(pubmed::PubMed),
    EuropePmc(europe_pmc::EuropePmc),
    Crossref(crossref::Crossref),
    OpenAlex(openalex::OpenAlex),
    Core(core::Core),
    OpenLibrary(openlibrary::OpenLibrary),
    GoogleBooks(google_books::GoogleBooks),
}

impl Source {
    pub fn name(&self) -> &'static str {
        match self {
            Self::SemanticScholar(adapter) => adapter.context.source,
            Self::Arxiv(adapter) => adapter.context.source,
            Self::PubMed(adapter) => adapter.context.source,
            Self::EuropePmc(adapter) => adapter.context.source,
            Self::Crossref(adapter) => adapter.context.source,
            Self::OpenAlex(adapter) => adapter.context.source,
            Self::Core(adapter) => adapter.context.source,
            Self::OpenLibrary(adapter) => adapter.context.source,
            Self::GoogleBooks(adapter) => adapter.context.source,
        }
    }

    pub fn capabilities(&self) -> AdapterCapabilities {
        match self {
            Self::SemanticScholar(_) => AdapterCapabilities {
                search: true,
                references: true,
                citations: true,
            },
            Self::Arxiv(_) | Self::Core(_) | Self::OpenLibrary(_) | Self::GoogleBooks(_) => {
                AdapterCapabilities {
                    search: true,
                    references: false,
                    citations: false,
                }
            }
            Self::PubMed(_) | Self::EuropePmc(_) => AdapterCapabilities {
                search: true,
                references: true,
                citations: true,
            },
            Self::Crossref(_) => AdapterCapabilities {
                search: true,
                references: true,
                citations: false,
            },
            Self::OpenAlex(_) => AdapterCapabilities {
                search: true,
                references: true,
                citations: true,
            },
        }
    }

    pub async fn search(
        &self,
        query: &str,
        limit: usize,
        offset: usize,
        year_min: Option<i32>,
        year_max: Option<i32>,
    ) -> Result<Vec<Work>, AdapterError> {
        match self {
            Self::SemanticScholar(adapter) => {
                adapter
                    .search(query, limit, offset, year_min, year_max)
                    .await
            }
            Self::Arxiv(adapter) => {
                adapter
                    .search(query, limit, offset, year_min, year_max)
                    .await
            }
            Self::PubMed(adapter) => {
                adapter
                    .search(query, limit, offset, year_min, year_max)
                    .await
            }
            Self::EuropePmc(adapter) => {
                adapter
                    .search(query, limit, offset, year_min, year_max)
                    .await
            }
            Self::Crossref(adapter) => {
                adapter
                    .search(query, limit, offset, year_min, year_max)
                    .await
            }
            Self::OpenAlex(adapter) => {
                adapter
                    .search(query, limit, offset, year_min, year_max)
                    .await
            }
            Self::Core(adapter) => {
                adapter
                    .search(query, limit, offset, year_min, year_max)
                    .await
            }
            Self::OpenLibrary(adapter) => {
                adapter
                    .search(query, limit, offset, year_min, year_max)
                    .await
            }
            Self::GoogleBooks(adapter) => {
                adapter
                    .search(query, limit, offset, year_min, year_max)
                    .await
            }
        }
    }

    pub async fn get(&self, id: &Identifier) -> Result<Option<Work>, AdapterError> {
        match self {
            Self::SemanticScholar(adapter) => adapter.get(id).await,
            Self::Arxiv(adapter) => adapter.get(id).await,
            Self::PubMed(adapter) => adapter.get(id).await,
            Self::EuropePmc(adapter) => adapter.get(id).await,
            Self::Crossref(adapter) => adapter.get(id).await,
            Self::OpenAlex(adapter) => adapter.get(id).await,
            Self::Core(adapter) => adapter.get(id).await,
            Self::OpenLibrary(adapter) => adapter.get(id).await,
            Self::GoogleBooks(adapter) => adapter.get(id).await,
        }
    }

    pub async fn references(
        &self,
        id: &Identifier,
        limit: usize,
    ) -> Result<Vec<Work>, AdapterError> {
        match self {
            Self::SemanticScholar(adapter) => adapter.references(id, limit).await,
            Self::PubMed(adapter) => adapter.references(id, limit).await,
            Self::EuropePmc(adapter) => adapter.references(id, limit).await,
            Self::Crossref(adapter) => adapter.references(id, limit).await,
            Self::OpenAlex(adapter) => adapter.references(id, limit).await,
            Self::Arxiv(_) | Self::Core(_) | Self::OpenLibrary(_) | Self::GoogleBooks(_) => {
                Err(AdapterError::upstream(self.name(), "source_lacks_graph"))
            }
        }
    }

    pub async fn citations(
        &self,
        id: &Identifier,
        limit: usize,
    ) -> Result<Vec<Work>, AdapterError> {
        match self {
            Self::SemanticScholar(adapter) => adapter.citations(id, limit).await,
            Self::PubMed(adapter) => adapter.citations(id, limit).await,
            Self::EuropePmc(adapter) => adapter.citations(id, limit).await,
            Self::OpenAlex(adapter) => adapter.citations(id, limit).await,
            Self::Arxiv(_) | Self::Core(_) | Self::OpenLibrary(_) | Self::GoogleBooks(_) => {
                Err(AdapterError::upstream(self.name(), "source_lacks_graph"))
            }
            Self::Crossref(_) => Err(AdapterError::upstream(self.name(), "source_lacks_graph")),
        }
    }
}
