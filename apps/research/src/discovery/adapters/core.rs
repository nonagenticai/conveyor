//! CORE API v3 (`https://api.core.ac.uk/v3`), the archived `core` adapter
//! (which lived in a file still named `elicit.py`).
//!
//! `GET /search/works?q=&limit=&offset=` searches and `GET /works/{id}` returns
//! one work. Auth is the optional `Authorization: Bearer` header; without a key
//! CORE allows ~1 request/second. CORE has no citation graph.

use serde_json::Value;

use crate::discovery::adapters::{AdapterContext, collapse};
use crate::discovery::ids::Identifier;
use crate::discovery::models::{Author, ExternalIds, Work};
use crate::discovery::resilience::AdapterError;

pub struct Core {
    pub context: AdapterContext,
}

impl Core {
    fn with_bearer(&self, request: reqwest::RequestBuilder) -> reqwest::RequestBuilder {
        match &self.context.key {
            Some(key) => request.bearer_auth(key),
            None => request,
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
        let mut query = query.to_string();
        if let Some(min) = year_min {
            query = format!("{query} AND yearPublished>={min}");
        }
        if let Some(max) = year_max {
            query = format!("{query} AND yearPublished<={max}");
        }
        let request = self.context.request("/search/works").query(&[
            ("q", query),
            ("limit", limit.to_string()),
            ("offset", offset.to_string()),
        ]);
        let body = self.context.send_json(self.with_bearer(request)).await?;
        Ok(body
            .get("results")
            .and_then(Value::as_array)
            .map(|rows| rows.iter().filter_map(parse_work).collect())
            .unwrap_or_default())
    }

    pub async fn get(&self, id: &Identifier) -> Result<Option<Work>, AdapterError> {
        // CORE only answers its own numeric work ids; asking with a DOI would
        // be a guaranteed 404, which reads as a failure to ask.
        if !id.value.chars().all(|character| character.is_ascii_digit()) {
            return Ok(None);
        }
        let native = id.value.clone();
        let request = self.context.request(&format!("/works/{native}"));
        let body = self.context.send_json(self.with_bearer(request)).await?;
        Ok(parse_work(&body))
    }
}

fn parse_work(record: &Value) -> Option<Work> {
    let title = record.get("title").and_then(Value::as_str)?;
    if title.trim().is_empty() {
        return None;
    }
    let native = record
        .get("id")
        .map(|id| id.to_string().trim_matches('"').to_string())
        .filter(|id| !id.is_empty() && id != "null");
    let doi = record
        .get("doi")
        .and_then(Value::as_str)
        .map(str::to_string)
        .or_else(|| {
            record
                .get("identifiers")
                .and_then(Value::as_array)
                .and_then(|identifiers| {
                    identifiers
                        .iter()
                        .find(|identifier| {
                            identifier
                                .get("type")
                                .and_then(Value::as_str)
                                .is_some_and(|kind| kind.eq_ignore_ascii_case("doi"))
                        })
                        .and_then(|identifier| identifier.get("identifier"))
                        .and_then(Value::as_str)
                })
                .map(str::to_string)
        });
    let mut ids = ExternalIds {
        doi,
        ..ExternalIds::default()
    };
    if let Some(native) = native {
        ids.source_ids.insert("core".to_string(), native);
    }
    let mut work = Work::new("core", ids, collapse(title));
    work.year = record
        .get("yearPublished")
        .and_then(Value::as_i64)
        .map(|year| year as i32);
    work.abstract_text = record.get("abstract").and_then(Value::as_str).map(collapse);
    work.citation_count = record.get("citationCount").and_then(Value::as_i64);
    work.venue = record
        .get("journals")
        .and_then(Value::as_array)
        .and_then(|journals| journals.first())
        .and_then(|journal| journal.get("title"))
        .and_then(Value::as_str)
        .or_else(|| record.get("publisher").and_then(Value::as_str))
        .filter(|venue| !venue.trim().is_empty())
        .map(collapse);
    work.authors = record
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
    work.url = record
        .get("downloadUrl")
        .and_then(Value::as_str)
        .map(str::to_string)
        .or_else(|| {
            record
                .get("sourceFulltextUrls")
                .and_then(Value::as_array)
                .and_then(|urls| urls.first())
                .and_then(Value::as_str)
                .map(str::to_string)
        });
    Some(work)
}
