//! PubMed E-utilities (`https://eutils.ncbi.nlm.nih.gov/entrez/eutils`).
//!
//! `esearch` finds PMIDs, `esummary` returns their metadata, `elink` walks the
//! citation graph (`pubmed_pubmed_refs`, `pubmed_pubmed_citedin`). The archived
//! adapter fetched XML for the metadata; `esummary` answers the same fields as
//! JSON, so no XML parse is needed here.
//!
//! E-utilities return **HTTP 200 error documents**. A body carrying `error` or
//! `esearchresult.ERROR` is a failure, never an empty result: that distinction
//! is the whole point of the archived `SourceUnavailableError`.
//!
//! The API key is the optional `api_key` query parameter. The archived adapter
//! hard-coded it to `None` (a defect); here it is read when present.

use serde_json::Value;

use crate::discovery::adapters::{AdapterContext, collapse, strip_tags};
use crate::discovery::ids::{IdScheme, Identifier};
use crate::discovery::models::{Author, ExternalIds, Work};
use crate::discovery::resilience::AdapterError;

pub struct PubMed {
    pub context: AdapterContext,
}

impl PubMed {
    fn with_key(&self, request: reqwest::RequestBuilder) -> reqwest::RequestBuilder {
        match &self.context.key {
            Some(key) => request.query(&[("api_key", key.clone())]),
            None => request,
        }
    }

    /// The PMID this adapter can answer for, if the identifier names one.
    fn pmid(id: &Identifier) -> Option<&str> {
        match id.scheme {
            IdScheme::Pmid => Some(&id.value),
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
        let mut term = query.to_string();
        if year_min.is_some() || year_max.is_some() {
            let from = year_min.unwrap_or(1800);
            let to = year_max.unwrap_or(3000);
            term = format!("{term} AND {from}:{to}[dp]");
        }
        let request = self.context.request("/esearch.fcgi").query(&[
            ("db", "pubmed".to_string()),
            ("term", term),
            ("retmode", "json".to_string()),
            ("retmax", limit.to_string()),
            ("retstart", offset.to_string()),
        ]);
        let body = self.context.send_json(self.with_key(request)).await?;
        guard_error_document(&body)?;
        let ids: Vec<String> = body
            .get("esearchresult")
            .and_then(|result| result.get("idlist"))
            .and_then(Value::as_array)
            .map(|rows| {
                rows.iter()
                    .filter_map(Value::as_str)
                    .map(str::to_string)
                    .collect()
            })
            .unwrap_or_default();
        self.summaries(&ids).await
    }

    pub async fn get(&self, id: &Identifier) -> Result<Option<Work>, AdapterError> {
        let Some(pmid) = Self::pmid(id) else {
            return Ok(None);
        };
        Ok(self
            .summaries(&[pmid.to_string()])
            .await?
            .into_iter()
            .next())
    }

    pub async fn references(
        &self,
        id: &Identifier,
        limit: usize,
    ) -> Result<Vec<Work>, AdapterError> {
        self.graph(id, limit, "pubmed_pubmed_refs").await
    }

    pub async fn citations(
        &self,
        id: &Identifier,
        limit: usize,
    ) -> Result<Vec<Work>, AdapterError> {
        self.graph(id, limit, "pubmed_pubmed_citedin").await
    }

    async fn graph(
        &self,
        id: &Identifier,
        limit: usize,
        linkname: &str,
    ) -> Result<Vec<Work>, AdapterError> {
        let Some(pmid) = Self::pmid(id) else {
            return Ok(Vec::new());
        };
        let request = self.context.request("/elink.fcgi").query(&[
            ("dbfrom", "pubmed".to_string()),
            ("db", "pubmed".to_string()),
            ("id", pmid.to_string()),
            ("linkname", linkname.to_string()),
            ("retmode", "json".to_string()),
        ]);
        let body = self.context.send_json(self.with_key(request)).await?;
        guard_error_document(&body)?;
        let linked: Vec<String> = body
            .get("linksets")
            .and_then(Value::as_array)
            .and_then(|sets| sets.first())
            .and_then(|set| set.get("linksetdbs"))
            .and_then(Value::as_array)
            .map(|databases| {
                databases
                    .iter()
                    .flat_map(|database| {
                        database
                            .get("links")
                            .and_then(Value::as_array)
                            .map(|links| {
                                links
                                    .iter()
                                    .filter_map(Value::as_str)
                                    .map(str::to_string)
                                    .collect::<Vec<_>>()
                            })
                            .unwrap_or_default()
                    })
                    .take(limit)
                    .collect()
            })
            .unwrap_or_default();
        self.summaries(&linked).await
    }

    async fn summaries(&self, ids: &[String]) -> Result<Vec<Work>, AdapterError> {
        if ids.is_empty() {
            return Ok(Vec::new());
        }
        let request = self.context.request("/esummary.fcgi").query(&[
            ("db", "pubmed".to_string()),
            ("id", ids.join(",")),
            ("retmode", "json".to_string()),
        ]);
        let body = self.context.send_json(self.with_key(request)).await?;
        guard_error_document(&body)?;
        let Some(result) = body.get("result") else {
            return Ok(Vec::new());
        };
        let mut works = Vec::new();
        for uid in result
            .get("uids")
            .and_then(Value::as_array)
            .map(|uids| uids.iter().filter_map(Value::as_str))
            .into_iter()
            .flatten()
        {
            if let Some(work) = result.get(uid).and_then(parse_summary) {
                works.push(work);
            }
        }
        Ok(works)
    }
}

/// Reject the API's HTTP-200 error documents.
fn guard_error_document(body: &Value) -> Result<(), AdapterError> {
    let message = body
        .get("error")
        .and_then(Value::as_str)
        .map(str::to_string)
        .or_else(|| {
            body.get("esearchresult")
                .and_then(|result| result.get("ERROR"))
                .and_then(Value::as_str)
                .map(str::to_string)
        });
    match message {
        Some(message) => Err(AdapterError::upstream("pubmed", message)),
        None => Ok(()),
    }
}

fn parse_summary(record: &Value) -> Option<Work> {
    let title = record.get("title").and_then(Value::as_str)?;
    if title.trim().is_empty() || title.eq_ignore_ascii_case("deleted") {
        return None;
    }
    let pmid = record
        .get("uid")
        .and_then(Value::as_str)
        .map(str::to_string);
    let doi = record
        .get("articleids")
        .and_then(Value::as_array)
        .and_then(|ids| {
            ids.iter()
                .find(|id| id.get("idtype").and_then(Value::as_str) == Some("doi"))
                .and_then(|id| id.get("value"))
                .and_then(Value::as_str)
        })
        .map(str::to_string);
    let mut work = Work::new(
        "pubmed",
        ExternalIds {
            doi,
            pmid,
            ..ExternalIds::default()
        },
        collapse(&strip_tags(title)),
    );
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
    work.year = record
        .get("pubdate")
        .and_then(Value::as_str)
        .and_then(|date| date.get(0..4))
        .and_then(|year| year.parse::<i32>().ok());
    work.venue = record
        .get("fulljournalname")
        .and_then(Value::as_str)
        .filter(|venue| !venue.trim().is_empty())
        .map(collapse);
    Some(work)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_summary_record_becomes_a_work() {
        let record = serde_json::json!({
            "uid": "12345678",
            "title": "The Goal: a <i>process</i> of ongoing improvement",
            "authors": [{"name": "Goldratt E"}],
            "pubdate": "1984 Mar",
            "fulljournalname": "North River Press",
            "articleids": [{"idtype": "doi", "value": "10.1000/XYZ"}]
        });
        let work = parse_summary(&record).expect("work");
        assert_eq!(work.external_ids.pmid.as_deref(), Some("12345678"));
        assert_eq!(work.external_ids.doi.as_deref(), Some("10.1000/xyz"));
        assert_eq!(work.year, Some(1984));
        assert_eq!(work.id, "doi:10.1000/xyz");
    }

    #[test]
    fn an_error_document_is_a_failure_not_an_empty_result() {
        let body = serde_json::json!({"error": "API rate limit exceeded"});
        assert!(guard_error_document(&body).is_err());
        let body = serde_json::json!({"esearchresult": {"ERROR": "Invalid term"}});
        assert!(guard_error_document(&body).is_err());
        let body = serde_json::json!({"esearchresult": {"idlist": []}});
        assert!(guard_error_document(&body).is_ok());
    }
}
