//! Crossref REST (`https://api.crossref.org`).
//!
//! `GET /works?query=&rows=&offset=` searches; `GET /works/{doi}` returns one
//! work and its `.message.reference[]` list. Crossref exposes **references but
//! not citing works**, so `citations` is refused rather than answered `[]`.
//!
//! Politeness is a `mailto` query parameter (the deployment's contact address);
//! unset is a supported mode.

use serde_json::Value;

use crate::discovery::adapters::{AdapterContext, collapse, strip_tags};
use crate::discovery::ids::{IdScheme, Identifier};
use crate::discovery::models::{Author, ExternalIds, Work};
use crate::discovery::resilience::AdapterError;

pub struct Crossref {
    pub context: AdapterContext,
}

impl Crossref {
    fn with_mailto(&self, request: reqwest::RequestBuilder) -> reqwest::RequestBuilder {
        match &self.context.mailto {
            Some(mailto) => request.query(&[("mailto", mailto.clone())]),
            None => request,
        }
    }

    fn doi_of(id: &Identifier) -> Option<&str> {
        match id.scheme {
            IdScheme::Doi => Some(&id.value),
            _ => None,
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
        let mut request = self.context.request("/works").query(&[
            ("query", query.to_string()),
            ("rows", limit.to_string()),
            ("offset", offset.to_string()),
        ]);
        let mut filters: Vec<String> = Vec::new();
        if let Some(min) = year_min {
            filters.push(format!("from-pub-date:{min}"));
        }
        if let Some(max) = year_max {
            filters.push(format!("until-pub-date:{max}"));
        }
        if !filters.is_empty() {
            request = request.query(&[("filter", filters.join(","))]);
        }
        let body = self.context.send_json(self.with_mailto(request)).await?;
        Ok(body
            .get("message")
            .and_then(|message| message.get("items"))
            .and_then(Value::as_array)
            .map(|items| items.iter().filter_map(parse_item).collect())
            .unwrap_or_default())
    }

    pub async fn get(&self, id: &Identifier) -> Result<Option<Work>, AdapterError> {
        let Some(doi) = Self::doi_of(id) else {
            return Ok(None);
        };
        let request = self.context.request(&format!("/works/{}", urlencode(doi)));
        let body = self.context.send_json(self.with_mailto(request)).await?;
        Ok(body.get("message").and_then(parse_item))
    }

    pub async fn references(
        &self,
        id: &Identifier,
        limit: usize,
    ) -> Result<Vec<Work>, AdapterError> {
        let Some(doi) = Self::doi_of(id) else {
            return Ok(Vec::new());
        };
        let request = self.context.request(&format!("/works/{}", urlencode(doi)));
        let body = self.context.send_json(self.with_mailto(request)).await?;
        Ok(body
            .get("message")
            .and_then(|message| message.get("reference"))
            .and_then(Value::as_array)
            .map(|references| {
                references
                    .iter()
                    .take(limit)
                    .filter_map(parse_reference)
                    .collect()
            })
            .unwrap_or_default())
    }
}

fn parse_item(item: &Value) -> Option<Work> {
    let title = item
        .get("title")
        .and_then(Value::as_array)
        .and_then(|titles| titles.first())
        .and_then(Value::as_str)?;
    if title.trim().is_empty() {
        return None;
    }
    let doi = item.get("DOI").and_then(Value::as_str).map(str::to_string);
    let mut work = Work::new(
        "crossref",
        ExternalIds {
            doi,
            ..ExternalIds::default()
        },
        collapse(&strip_tags(title)),
    );
    work.authors = item
        .get("author")
        .and_then(Value::as_array)
        .map(|authors| {
            authors
                .iter()
                .filter_map(|author| {
                    let given = author.get("given").and_then(Value::as_str).unwrap_or("");
                    let family = author.get("family").and_then(Value::as_str).unwrap_or("");
                    let name = format!("{given} {family}").trim().to_string();
                    (!name.is_empty()).then(|| Author::new(name))
                })
                .collect()
        })
        .unwrap_or_default();
    work.year = [
        "published-print",
        "published-online",
        "published",
        "created",
    ]
    .iter()
    .find_map(|key| {
        item.get(*key)
            .and_then(|date| date.get("date-parts"))
            .and_then(|parts| parts.get(0))
            .and_then(|parts| parts.get(0))
            .and_then(Value::as_i64)
            .map(|year| year as i32)
    });
    work.venue = item
        .get("container-title")
        .and_then(Value::as_array)
        .and_then(|titles| titles.first())
        .and_then(Value::as_str)
        .filter(|venue| !venue.trim().is_empty())
        .map(collapse);
    work.abstract_text = item
        .get("abstract")
        .and_then(Value::as_str)
        .map(|text| collapse(&strip_tags(text)))
        .filter(|text| !text.is_empty());
    work.citation_count = item.get("is-referenced-by-count").and_then(Value::as_i64);
    Some(work)
}

/// A `.message.reference[]` entry: a DOI and/or free text.
fn parse_reference(reference: &Value) -> Option<Work> {
    let doi = reference
        .get("DOI")
        .and_then(Value::as_str)
        .map(str::to_string);
    let title = reference
        .get("article-title")
        .or_else(|| reference.get("volume-title"))
        .and_then(Value::as_str)
        .map(|title| collapse(&strip_tags(title)))
        .filter(|title| !title.is_empty())
        .or_else(|| {
            reference
                .get("unstructured")
                .and_then(Value::as_str)
                .map(|text| collapse(&strip_tags(text)))
                .filter(|text| !text.is_empty())
        });
    let title = title.or_else(|| doi.clone())?;
    let mut work = Work::new(
        "crossref",
        ExternalIds {
            doi,
            ..ExternalIds::default()
        },
        title,
    );
    work.year = reference
        .get("year")
        .and_then(Value::as_str)
        .and_then(|year| year.parse::<i32>().ok());
    work.authors = reference
        .get("author")
        .and_then(Value::as_str)
        .map(|author| vec![Author::new(author)])
        .unwrap_or_default();
    work.venue = reference
        .get("journal-title")
        .and_then(Value::as_str)
        .filter(|venue| !venue.trim().is_empty())
        .map(collapse);
    Some(work)
}

fn urlencode(value: &str) -> String {
    value
        .replace('%', "%25")
        .replace('/', "%2F")
        .replace(' ', "%20")
}
