//! Semantic Scholar Graph API v1.
//!
//! `GET /paper/search`, `/paper/{id}`, `/paper/{id}/references`,
//! `/paper/{id}/citations`. Auth is the optional `x-api-key` header; without it
//! the shared pool is limited to ~1 request/second (the archived limiter's own
//! rate), with a key it is ~80/s.

use reqwest::header::HeaderName;
use serde_json::Value;

use crate::discovery::adapters::{AdapterContext, collapse};
use crate::discovery::ids::{IdScheme, Identifier};
use crate::discovery::models::{Author, ExternalIds, Work};
use crate::discovery::resilience::AdapterError;

const SEARCH_FIELDS: &str =
    "paperId,title,abstract,authors,year,venue,citationCount,externalIds,openAccessPdf";
const CITATION_FIELDS: &str = "paperId,title,abstract,authors,year,venue,citationCount,externalIds";

pub struct SemanticScholar {
    pub context: AdapterContext,
}

impl SemanticScholar {
    fn with_key(&self, request: reqwest::RequestBuilder) -> reqwest::RequestBuilder {
        match &self.context.key {
            Some(key) => request.header(HeaderName::from_static("x-api-key"), key.as_str()),
            None => request,
        }
    }

    /// The API's own id spelling: `DOI:10.x`, `ARXIV:2101.00001`, `PMID:42`.
    fn api_id(id: &Identifier) -> String {
        match id.scheme {
            IdScheme::Doi => format!("DOI:{}", id.value),
            IdScheme::Arxiv => format!("ARXIV:{}", id.value),
            IdScheme::Pmid => format!("PMID:{}", id.value),
            IdScheme::S2 => id.value.clone(),
            IdScheme::OpenAlex => id.value.clone(),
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
        let mut request = self.context.request("/paper/search").query(&[
            ("query", query.to_string()),
            ("limit", limit.to_string()),
            ("offset", offset.to_string()),
            ("fields", SEARCH_FIELDS.to_string()),
        ]);
        let year = match (year_min, year_max) {
            (None, None) => None,
            (min, max) => Some(format!(
                "{}-{}",
                min.map(|value| value.to_string()).unwrap_or_default(),
                max.map(|value| value.to_string()).unwrap_or_default()
            )),
        };
        if let Some(year) = year {
            request = request.query(&[("year", year)]);
        }
        let body = self.context.send_json(self.with_key(request)).await?;
        Ok(body
            .get("data")
            .and_then(Value::as_array)
            .map(|rows| {
                rows.iter()
                    .filter_map(|row| parse_paper(row, "semantic_scholar"))
                    .collect()
            })
            .unwrap_or_default())
    }

    pub async fn get(&self, id: &Identifier) -> Result<Option<Work>, AdapterError> {
        let request = self
            .context
            .request(&format!("/paper/{}", urlencode(&Self::api_id(id))));
        let body = self
            .context
            .send_json(self.with_key(request.query(&[("fields", SEARCH_FIELDS)])))
            .await?;
        Ok(parse_paper(&body, "semantic_scholar"))
    }

    pub async fn references(
        &self,
        id: &Identifier,
        limit: usize,
    ) -> Result<Vec<Work>, AdapterError> {
        self.graph(id, limit, "references", "citedPaper").await
    }

    pub async fn citations(
        &self,
        id: &Identifier,
        limit: usize,
    ) -> Result<Vec<Work>, AdapterError> {
        self.graph(id, limit, "citations", "citingPaper").await
    }

    async fn graph(
        &self,
        id: &Identifier,
        limit: usize,
        edge: &str,
        key: &str,
    ) -> Result<Vec<Work>, AdapterError> {
        let request = self
            .context
            .request(&format!("/paper/{}/{edge}", urlencode(&Self::api_id(id))));
        let body = self
            .context
            .send_json(self.with_key(request.query(&[
                ("fields", CITATION_FIELDS.to_string()),
                ("limit", limit.to_string()),
            ])))
            .await?;
        Ok(body
            .get("data")
            .and_then(Value::as_array)
            .map(|rows| {
                rows.iter()
                    .filter_map(|row| row.get(key))
                    .filter_map(|paper| parse_paper(paper, "semantic_scholar"))
                    .collect()
            })
            .unwrap_or_default())
    }
}

fn parse_paper(paper: &Value, source: &str) -> Option<Work> {
    let title = paper.get("title").and_then(Value::as_str)?;
    if title.trim().is_empty() {
        return None;
    }
    let external = paper.get("externalIds").cloned().unwrap_or(Value::Null);
    let field = |name: &str| {
        external
            .get(name)
            .and_then(Value::as_str)
            .map(str::to_string)
    };
    let ids = ExternalIds {
        doi: field("DOI"),
        arxiv: field("ArXiv"),
        pmid: field("PubMed"),
        s2: paper
            .get("paperId")
            .and_then(Value::as_str)
            .map(str::to_string),
        openalex: None,
        source_ids: Default::default(),
    };
    let mut work = Work::new(source, ids, collapse(title));
    work.year = paper.get("year").and_then(Value::as_i64).map(|y| y as i32);
    work.venue = paper
        .get("venue")
        .and_then(Value::as_str)
        .filter(|venue| !venue.trim().is_empty())
        .map(collapse);
    work.abstract_text = paper.get("abstract").and_then(Value::as_str).map(collapse);
    work.citation_count = paper.get("citationCount").and_then(Value::as_i64);
    work.authors = paper
        .get("authors")
        .and_then(Value::as_array)
        .map(|authors| {
            authors
                .iter()
                .filter_map(|author| author.get("name").and_then(Value::as_str))
                .map(Author::new)
                .collect()
        })
        .unwrap_or_default();
    work.url = paper
        .get("openAccessPdf")
        .and_then(|pdf| pdf.get("url"))
        .and_then(Value::as_str)
        .map(str::to_string);
    Some(work)
}

/// Percent-encode an id for a path segment. `:` and `/` are the two characters
/// the API ids actually contain.
fn urlencode(value: &str) -> String {
    value
        .replace('%', "%25")
        .replace(':', "%3A")
        .replace('/', "%2F")
        .replace(' ', "%20")
}
