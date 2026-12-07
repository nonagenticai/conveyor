//! OpenAlex (`https://api.openalex.org`).
//!
//! `GET /works?search=&per-page=&page=` searches; `GET /works/{id}` returns one
//! work; `referenced_works` and `GET /works?filter=cites:{id}` walk the graph.
//! References are fetched in batches of 50 short ids.
//!
//! OpenAlex stores abstracts as an **inverted index** (`{word: [positions]}`),
//! not as text; [`abstract_from_inverted_index`] rebuilds it. Politeness is the
//! `mailto` query parameter.

use serde_json::Value;

use crate::discovery::adapters::{AdapterContext, collapse};
use crate::discovery::ids::{IdScheme, Identifier};
use crate::discovery::models::{Author, ExternalIds, Work};
use crate::discovery::resilience::AdapterError;

const REFERENCE_BATCH: usize = 50;

pub struct OpenAlex {
    pub context: AdapterContext,
}

impl OpenAlex {
    fn with_mailto(&self, request: reqwest::RequestBuilder) -> reqwest::RequestBuilder {
        match &self.context.mailto {
            Some(mailto) => request.query(&[("mailto", mailto.clone())]),
            None => request,
        }
    }

    /// The path segment OpenAlex accepts for an identifier.
    fn path(id: &Identifier) -> String {
        match id.scheme {
            IdScheme::Doi => format!("https://doi.org/{}", id.value),
            IdScheme::OpenAlex => id.value.clone(),
            _ => id.value.clone(),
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
        let page = offset / limit.max(1) + 1;
        let mut request = self.context.request("/works").query(&[
            ("search", query.to_string()),
            ("per-page", limit.to_string()),
            ("page", page.to_string()),
        ]);
        let mut filters: Vec<String> = Vec::new();
        if let Some(min) = year_min {
            filters.push(format!("from_publication_date:{min}-01-01"));
        }
        if let Some(max) = year_max {
            filters.push(format!("to_publication_date:{max}-12-31"));
        }
        if !filters.is_empty() {
            request = request.query(&[("filter", filters.join(","))]);
        }
        let body = self.context.send_json(self.with_mailto(request)).await?;
        Ok(body
            .get("results")
            .and_then(Value::as_array)
            .map(|rows| rows.iter().filter_map(parse_work).collect())
            .unwrap_or_default())
    }

    pub async fn get(&self, id: &Identifier) -> Result<Option<Work>, AdapterError> {
        let request = self.context.request(&format!("/works/{}", Self::path(id)));
        let body = self.context.send_json(self.with_mailto(request)).await?;
        Ok(parse_work(&body))
    }

    pub async fn references(
        &self,
        id: &Identifier,
        limit: usize,
    ) -> Result<Vec<Work>, AdapterError> {
        let request = self
            .context
            .request(&format!("/works/{}", Self::path(id)))
            .query(&[("select", "id,referenced_works".to_string())]);
        let body = self.context.send_json(self.with_mailto(request)).await?;
        let shorts: Vec<String> = body
            .get("referenced_works")
            .and_then(Value::as_array)
            .map(|works| {
                works
                    .iter()
                    .filter_map(Value::as_str)
                    .filter_map(short_id)
                    .take(limit)
                    .collect()
            })
            .unwrap_or_default();
        if shorts.is_empty() {
            return Ok(Vec::new());
        }
        let mut works = Vec::new();
        for batch in shorts.chunks(REFERENCE_BATCH) {
            let filter = format!(
                "openalex:{}",
                batch
                    .iter()
                    .map(String::as_str)
                    .collect::<Vec<_>>()
                    .join("|")
            );
            let request = self
                .context
                .request("/works")
                .query(&[("filter", filter), ("per-page", batch.len().to_string())]);
            let body = self.context.send_json(self.with_mailto(request)).await?;
            if let Some(rows) = body.get("results").and_then(Value::as_array) {
                works.extend(rows.iter().filter_map(parse_work));
            }
        }
        Ok(works)
    }

    pub async fn citations(
        &self,
        id: &Identifier,
        limit: usize,
    ) -> Result<Vec<Work>, AdapterError> {
        let short = match id.scheme {
            IdScheme::OpenAlex => id.value.clone(),
            _ => return Ok(Vec::new()),
        };
        let request = self.context.request("/works").query(&[
            ("filter", format!("cites:{short}")),
            ("per-page", limit.to_string()),
        ]);
        let body = self.context.send_json(self.with_mailto(request)).await?;
        Ok(body
            .get("results")
            .and_then(Value::as_array)
            .map(|rows| rows.iter().filter_map(parse_work).collect())
            .unwrap_or_default())
    }
}

/// `https://openalex.org/W2741809807` → `W2741809807`.
fn short_id(url: &str) -> Option<String> {
    let short = url.rsplit('/').next()?.to_string();
    if short.starts_with('W') {
        Some(short)
    } else {
        None
    }
}

/// Rebuild a text abstract from OpenAlex's `{word: [positions]}` map.
pub fn abstract_from_inverted_index(index: &Value) -> Option<String> {
    let map = index.as_object()?;
    let mut positioned: Vec<(u64, &str)> = Vec::new();
    for (word, positions) in map {
        if let Some(positions) = positions.as_array() {
            for position in positions.iter().filter_map(Value::as_u64) {
                positioned.push((position, word.as_str()));
            }
        }
    }
    if positioned.is_empty() {
        return None;
    }
    positioned.sort_by_key(|(position, _)| *position);
    Some(
        positioned
            .into_iter()
            .map(|(_, word)| word)
            .collect::<Vec<_>>()
            .join(" "),
    )
}

fn parse_work(work: &Value) -> Option<Work> {
    let title = work.get("title").and_then(Value::as_str)?;
    if title.trim().is_empty() {
        return None;
    }
    let doi = work
        .get("doi")
        .and_then(Value::as_str)
        .or_else(|| {
            work.get("ids")
                .and_then(|ids| ids.get("doi"))
                .and_then(Value::as_str)
        })
        .map(str::to_string);
    let openalex = work
        .get("id")
        .and_then(Value::as_str)
        .and_then(short_id)
        .or_else(|| {
            work.get("ids")
                .and_then(|ids| ids.get("openalex"))
                .and_then(Value::as_str)
                .and_then(short_id)
        });
    let mut parsed = Work::new(
        "openalex",
        ExternalIds {
            doi,
            openalex,
            ..ExternalIds::default()
        },
        collapse(title),
    );
    parsed.authors = work
        .get("authorships")
        .and_then(Value::as_array)
        .map(|authorships| {
            authorships
                .iter()
                .filter_map(|authorship| {
                    authorship
                        .get("author")
                        .and_then(|author| author.get("display_name"))
                        .and_then(Value::as_str)
                        .map(Author::new)
                })
                .collect()
        })
        .unwrap_or_default();
    parsed.year = work
        .get("publication_year")
        .and_then(Value::as_i64)
        .map(|year| year as i32);
    parsed.venue = work
        .get("primary_location")
        .and_then(|location| location.get("source"))
        .and_then(|source| source.get("display_name"))
        .and_then(Value::as_str)
        .filter(|venue| !venue.trim().is_empty())
        .map(collapse);
    parsed.abstract_text = work
        .get("abstract_inverted_index")
        .and_then(abstract_from_inverted_index);
    parsed.citation_count = work.get("cited_by_count").and_then(Value::as_i64);
    Some(parsed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_inverted_index_rebuilds_the_abstract() {
        let index = serde_json::json!({
            "the": [0, 2],
            "goal": [1],
            "matters": [3]
        });
        assert_eq!(
            abstract_from_inverted_index(&index).as_deref(),
            Some("the goal the matters")
        );
    }

    #[test]
    fn a_work_keeps_its_short_openalex_id() {
        let work = serde_json::json!({
            "id": "https://openalex.org/W2741809807",
            "doi": "https://doi.org/10.1000/ABC",
            "title": " Theory ",
            "publication_year": 2019
        });
        let parsed = parse_work(&work).expect("work");
        assert_eq!(parsed.external_ids.openalex.as_deref(), Some("W2741809807"));
        assert_eq!(parsed.external_ids.doi.as_deref(), Some("10.1000/abc"));
        assert_eq!(parsed.id, "doi:10.1000/abc");
    }
}
