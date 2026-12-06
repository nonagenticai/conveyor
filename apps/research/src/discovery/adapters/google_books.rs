//! Google Books (`https://www.googleapis.com/books/v1`).
//!
//! `GET /volumes?q=&maxResults=&startIndex=` searches; `GET /volumes/{id}`
//! returns one volume. The API caps `maxResults` at 40, so a larger `limit`
//! returns fewer rows — never an error. The optional API key is the `key`
//! query parameter. No citation graph, no abstract beyond the description.

use serde_json::Value;

use crate::discovery::adapters::{AdapterContext, collapse};
use crate::discovery::ids::Identifier;
use crate::discovery::models::{Author, ExternalIds, Work};
use crate::discovery::resilience::AdapterError;

/// The API's own maximum page size.
const MAX_RESULTS: usize = 40;

pub struct GoogleBooks {
    pub context: AdapterContext,
}

impl GoogleBooks {
    fn with_key(&self, request: reqwest::RequestBuilder) -> reqwest::RequestBuilder {
        match &self.context.key {
            Some(key) => request.query(&[("key", key.clone())]),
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
        let request = self.context.request("/volumes").query(&[
            ("q", query.to_string()),
            ("maxResults", limit.min(MAX_RESULTS).to_string()),
            ("startIndex", offset.to_string()),
        ]);
        let body = self.context.send_json(self.with_key(request)).await?;
        Ok(body
            .get("items")
            .and_then(Value::as_array)
            .map(|items| items.iter().filter_map(parse_volume).collect::<Vec<Work>>())
            .unwrap_or_default()
            .into_iter()
            .filter(|work: &Work| {
                year_min.is_none_or(|min| work.year.is_none_or(|year| year >= min))
                    && year_max.is_none_or(|max| work.year.is_none_or(|year| year <= max))
            })
            .collect())
    }

    pub async fn get(&self, id: &Identifier) -> Result<Option<Work>, AdapterError> {
        // A volume id is opaque and never one of the standard schemes; asking
        // with a DOI would be a guaranteed 404.
        if id.value.chars().all(|character| character.is_ascii_digit()) {
            return Ok(None);
        }
        let request = self.context.request(&format!("/volumes/{}", id.value));
        let body = self.context.send_json(self.with_key(request)).await?;
        Ok(parse_volume(&body))
    }
}

fn parse_volume(volume: &Value) -> Option<Work> {
    let info = volume.get("volumeInfo")?;
    let title = info.get("title").and_then(Value::as_str)?;
    if title.trim().is_empty() {
        return None;
    }
    let mut ids = ExternalIds::default();
    if let Some(id) = volume.get("id").and_then(Value::as_str) {
        ids.source_ids
            .insert("google_books".to_string(), id.to_string());
    }
    if let Some(isbn) = info
        .get("industryIdentifiers")
        .and_then(Value::as_array)
        .and_then(|identifiers| {
            identifiers
                .iter()
                .find(|identifier| {
                    identifier
                        .get("type")
                        .and_then(Value::as_str)
                        .is_some_and(|kind| kind.starts_with("ISBN"))
                })
                .and_then(|identifier| identifier.get("identifier"))
                .and_then(Value::as_str)
        })
    {
        ids.source_ids.insert("isbn".to_string(), isbn.to_string());
    }
    let mut work = Work::new("google_books", ids, collapse(title));
    work.authors = info
        .get("authors")
        .and_then(Value::as_array)
        .map(|authors| {
            authors
                .iter()
                .filter_map(Value::as_str)
                .map(Author::new)
                .collect()
        })
        .unwrap_or_default();
    work.year = info
        .get("publishedDate")
        .and_then(Value::as_str)
        .and_then(|date| date.get(0..4))
        .and_then(|year| year.parse::<i32>().ok());
    work.venue = info
        .get("publisher")
        .and_then(Value::as_str)
        .filter(|publisher| !publisher.trim().is_empty())
        .map(collapse);
    work.abstract_text = info
        .get("description")
        .and_then(Value::as_str)
        .map(collapse);
    Some(work)
}
