//! Europe PMC REST (`https://www.ebi.ac.uk/europepmc/webservices/rest`).
//!
//! Search is `GET /search` with cursor paging (`cursorMark`); there is no
//! offset parameter, so `offset` is emulated by asking for `offset + limit`
//! rows and dropping the first `offset`. A by-id lookup queries
//! `DOI:<id>` when the identifier contains a `/`, else `EXT_ID:<id>`.
//!
//! References and citations are `GET /{source}/{id}/references|citations`,
//! where the source is `MED` for a PMID.

use serde_json::Value;

use crate::discovery::adapters::{AdapterContext, collapse, strip_tags};
use crate::discovery::ids::{IdScheme, Identifier};
use crate::discovery::models::{Author, ExternalIds, Work};
use crate::discovery::resilience::AdapterError;

pub struct EuropePmc {
    pub context: AdapterContext,
}

impl EuropePmc {
    /// `(source, id)` for the graph routes: `MED` for a PMID, else `DOI`.
    fn graph_target(id: &Identifier) -> (String, String) {
        match id.scheme {
            IdScheme::Pmid => ("MED".to_string(), id.value.clone()),
            _ => ("DOI".to_string(), id.value.clone()),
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
        match (year_min, year_max) {
            (None, None) => {}
            (min, max) => {
                let from = min.map(|value| value.to_string()).unwrap_or_default();
                let to = max.map(|value| value.to_string()).unwrap_or_default();
                query = format!("{query} AND PUB_YEAR:[{from} TO {to}]");
            }
        }
        let request = self.context.request("/search").query(&[
            ("query", query),
            ("format", "json".to_string()),
            ("pageSize", (offset + limit).to_string()),
            ("cursorMark", "*".to_string()),
        ]);
        let body = self.context.send_json(request).await?;
        Ok(rows(&body, "resultList")
            .into_iter()
            .skip(offset)
            .filter_map(parse_result)
            .take(limit)
            .collect())
    }

    pub async fn get(&self, id: &Identifier) -> Result<Option<Work>, AdapterError> {
        let query = match id.scheme {
            IdScheme::Doi => format!("DOI:\"{}\"", id.value),
            IdScheme::Pmid => format!("EXT_ID:{}", id.value),
            _ => return Ok(None),
        };
        let request = self.context.request("/search").query(&[
            ("query", query),
            ("format", "json".to_string()),
            ("pageSize", "1".to_string()),
            ("cursorMark", "*".to_string()),
        ]);
        let body = self.context.send_json(request).await?;
        Ok(rows(&body, "resultList")
            .into_iter()
            .next()
            .and_then(parse_result))
    }

    pub async fn references(
        &self,
        id: &Identifier,
        limit: usize,
    ) -> Result<Vec<Work>, AdapterError> {
        self.graph(id, limit, "references").await
    }

    pub async fn citations(
        &self,
        id: &Identifier,
        limit: usize,
    ) -> Result<Vec<Work>, AdapterError> {
        self.graph(id, limit, "citations").await
    }

    async fn graph(
        &self,
        id: &Identifier,
        limit: usize,
        edge: &str,
    ) -> Result<Vec<Work>, AdapterError> {
        let (source, value) = Self::graph_target(id);
        let request = self
            .context
            .request(&format!("/{source}/{}/{edge}", urlencode(&value)))
            .query(&[
                ("format", "json".to_string()),
                ("pageSize", limit.to_string()),
            ]);
        let body = self.context.send_json(request).await?;
        let envelope = if edge == "references" {
            "referenceList"
        } else {
            "citationList"
        };
        Ok(rows(&body, envelope)
            .into_iter()
            .filter_map(parse_result)
            .collect())
    }
}

/// The `resultList.result` (search) or `referenceList.reference` /
/// `citationList.citation` array.
fn rows<'a>(body: &'a Value, envelope: &str) -> Vec<&'a Value> {
    body.get(envelope)
        .and_then(|value| {
            value
                .get("result")
                .or_else(|| value.get("reference"))
                .or_else(|| value.get("citation"))
        })
        .and_then(Value::as_array)
        .map(|rows| rows.iter().collect())
        .unwrap_or_default()
}

fn parse_result(row: &Value) -> Option<Work> {
    let title = row.get("title").and_then(Value::as_str)?;
    if title.trim().is_empty() {
        return None;
    }
    let doi = row.get("doi").and_then(Value::as_str).map(str::to_string);
    let pmid = row.get("pmid").and_then(Value::as_str).map(str::to_string);
    let mut work = Work::new(
        "europe_pmc",
        ExternalIds {
            doi,
            pmid,
            ..ExternalIds::default()
        },
        collapse(&strip_tags(title)),
    );
    work.year = row
        .get("pubYear")
        .and_then(Value::as_str)
        .and_then(|year| year.parse::<i32>().ok());
    work.venue = row
        .get("journalTitle")
        .or_else(|| row.get("journalAbbreviation"))
        .and_then(Value::as_str)
        .filter(|venue| !venue.trim().is_empty())
        .map(collapse);
    work.abstract_text = row
        .get("abstractText")
        .and_then(Value::as_str)
        .map(collapse);
    work.citation_count = row.get("citedByCount").and_then(Value::as_i64);
    work.authors = row
        .get("authorList")
        .and_then(|list| list.get("author"))
        .and_then(Value::as_array)
        .map(|authors| {
            authors
                .iter()
                .filter_map(|author| author.get("fullName").and_then(Value::as_str))
                .map(Author::new)
                .collect()
        })
        .or_else(|| {
            row.get("authorString")
                .and_then(Value::as_str)
                .map(|string| {
                    string
                        .split(',')
                        .map(str::trim)
                        .filter(|name| !name.is_empty())
                        .map(Author::new)
                        .collect()
                })
        })
        .unwrap_or_default();
    Some(work)
}

fn urlencode(value: &str) -> String {
    value
        .replace('%', "%25")
        .replace('/', "%2F")
        .replace(' ', "%20")
}
