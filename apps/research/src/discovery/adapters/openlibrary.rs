//! Open Library (`https://openlibrary.org`).
//!
//! `GET /search.json?q=&limit=&offset=` searches books; `GET /works/{id}.json`
//! returns one. Open Library has no citation graph and no abstract on the
//! search path. Year bounds are applied here because the API has none.

use serde_json::Value;

use crate::discovery::adapters::{AdapterContext, collapse};
use crate::discovery::ids::Identifier;
use crate::discovery::models::{Author, ExternalIds, Work};
use crate::discovery::resilience::AdapterError;

pub struct OpenLibrary {
    pub context: AdapterContext,
}

impl OpenLibrary {
    pub async fn search(
        &self,
        query: &str,
        limit: usize,
        offset: usize,
        year_min: Option<i32>,
        year_max: Option<i32>,
    ) -> Result<Vec<Work>, AdapterError> {
        let request = self.context.request("/search.json").query(&[
            ("q", query.to_string()),
            ("limit", limit.to_string()),
            ("offset", offset.to_string()),
        ]);
        let body = self.context.send_json(request).await?;
        Ok(body
            .get("docs")
            .and_then(Value::as_array)
            .map(|docs| docs.iter().filter_map(parse_doc).collect::<Vec<Work>>())
            .unwrap_or_default()
            .into_iter()
            .filter(|work: &Work| {
                year_min.is_none_or(|min| work.year.is_none_or(|year| year >= min))
                    && year_max.is_none_or(|max| work.year.is_none_or(|year| year <= max))
            })
            .collect())
    }

    pub async fn get(&self, id: &Identifier) -> Result<Option<Work>, AdapterError> {
        // Open Library only answers its own `OL…W` work keys.
        if !id.value.starts_with("OL") && !id.value.starts_with("/works/") {
            return Ok(None);
        }
        let key = id.value.trim_start_matches('/');
        let key = key.strip_prefix("works/").unwrap_or(key);
        let request = self.context.request(&format!("/works/{key}.json"));
        let body = self.context.send_json(request).await?;
        let Some(title) = body.get("title").and_then(Value::as_str) else {
            return Ok(None);
        };
        let mut ids = ExternalIds::default();
        ids.source_ids
            .insert("openlibrary".to_string(), key.to_string());
        let mut work = Work::new("openlibrary", ids, collapse(title));
        work.authors = body
            .get("authors")
            .and_then(Value::as_array)
            .map(|authors| {
                authors
                    .iter()
                    .filter_map(|author| {
                        author
                            .get("author")
                            .and_then(|author| author.get("name"))
                            .and_then(Value::as_str)
                            .or_else(|| author.get("name").and_then(Value::as_str))
                    })
                    .map(Author::new)
                    .collect()
            })
            .unwrap_or_default();
        work.abstract_text = body
            .get("description")
            .and_then(|description| {
                description.as_str().map(str::to_string).or_else(|| {
                    description
                        .get("value")
                        .and_then(Value::as_str)
                        .map(str::to_string)
                })
            })
            .map(|text| collapse(&text));
        Ok(Some(work))
    }
}

fn parse_doc(doc: &Value) -> Option<Work> {
    let title = doc.get("title").and_then(Value::as_str)?;
    if title.trim().is_empty() {
        return None;
    }
    let key = doc
        .get("key")
        .and_then(Value::as_str)
        .map(|key| key.trim_start_matches("/works/").to_string())
        .or_else(|| {
            doc.get("cover_edition_key")
                .and_then(Value::as_str)
                .map(str::to_string)
        });
    let mut ids = ExternalIds::default();
    if let Some(key) = key {
        ids.source_ids.insert("openlibrary".to_string(), key);
    }
    if let Some(isbn) = doc
        .get("isbn")
        .and_then(Value::as_array)
        .and_then(|isbns| isbns.first())
        .and_then(Value::as_str)
    {
        ids.source_ids.insert("isbn".to_string(), isbn.to_string());
    }
    let mut work = Work::new("openlibrary", ids, collapse(title));
    work.year = doc
        .get("first_publish_year")
        .and_then(Value::as_i64)
        .map(|year| year as i32);
    work.venue = doc
        .get("publisher")
        .and_then(Value::as_array)
        .and_then(|publishers| publishers.first())
        .and_then(Value::as_str)
        .filter(|publisher| !publisher.trim().is_empty())
        .map(collapse);
    work.authors = doc
        .get("author_name")
        .and_then(Value::as_array)
        .map(|authors| {
            authors
                .iter()
                .filter_map(Value::as_str)
                .map(Author::new)
                .collect()
        })
        .unwrap_or_default();
    Some(work)
}
