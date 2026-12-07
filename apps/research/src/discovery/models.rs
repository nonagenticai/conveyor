//! The discovery service's request and response types.
//!
//! One [`Work`] is one scholarly work however many sources returned it. The
//! identifiers are carried in every spelling the sources use, and `id` is the
//! canonical one ([`crate::discovery::ids::canonical_id`]) so two sources that
//! know the same paper under different schemes collapse to one row.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

fn default_limit() -> usize {
    20
}

/// The identifiers a work is known by, each normalised at parse time.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExternalIds {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub doi: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub arxiv: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pmid: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub s2: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub openalex: Option<String>,
    /// A source-native identifier none of the standard schemes covers (an ISBN,
    /// a CORE work id, a Google Books volume id), keyed by source name. They
    /// are never compared across sources: two sources' native id spaces are
    /// disjoint.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub source_ids: BTreeMap<String, String>,
}

impl ExternalIds {
    /// Whether two works share any normalised identifier. This is the dedupe
    /// key: a DOI match and an arXiv match are each enough.
    pub fn intersects(&self, other: &Self) -> bool {
        let pairs = [
            (&self.doi, &other.doi),
            (&self.arxiv, &other.arxiv),
            (&self.pmid, &other.pmid),
            (&self.s2, &other.s2),
            (&self.openalex, &other.openalex),
        ];
        pairs
            .iter()
            .any(|(left, right)| matches!((left, right), (Some(a), Some(b)) if a == b))
    }

    /// Fill empty fields from `other` (first-non-empty wins, never overwrite).
    pub fn fill_from(&mut self, other: &Self) {
        fn fill(field: &mut Option<String>, from: &Option<String>) {
            if field.is_none() {
                field.clone_from(from);
            }
        }
        fill(&mut self.doi, &other.doi);
        fill(&mut self.arxiv, &other.arxiv);
        fill(&mut self.pmid, &other.pmid);
        fill(&mut self.s2, &other.s2);
        fill(&mut self.openalex, &other.openalex);
        for (source, id) in &other.source_ids {
            self.source_ids
                .entry(source.clone())
                .or_insert_with(|| id.clone());
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Author {
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub orcid: Option<String>,
}

impl Author {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            orcid: None,
        }
    }
}

/// One scholarly work, merged across every source that returned it.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Work {
    /// The canonical normalised identifier (see [`canonical_id`]).
    pub id: String,
    pub external_ids: ExternalIds,
    pub title: String,
    #[serde(default)]
    pub authors: Vec<Author>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub year: Option<i32>,
    /// `abstract` is a Rust keyword, so the field is named for the language and
    /// serialised under the contract's name.
    #[serde(rename = "abstract", skip_serializing_if = "Option::is_none")]
    pub abstract_text: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub venue: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub citation_count: Option<i64>,
    /// Every adapter that returned this work, in first-seen order.
    #[serde(default)]
    pub sources: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
}

impl Work {
    /// A work is normalised **when it is built**: the archived service compared
    /// raw identifiers, which is the defect this port fixes at the boundary.
    pub fn new(source: &str, external_ids: ExternalIds, title: String) -> Self {
        let external_ids = crate::discovery::ids::normalise_ids(&external_ids);
        Self {
            id: canonical_id(&external_ids),
            external_ids,
            title,
            authors: Vec::new(),
            year: None,
            abstract_text: None,
            venue: None,
            citation_count: None,
            sources: vec![source.to_string()],
            url: None,
        }
    }
}

/// The canonical identifier: the first scheme this service trusts, in a fixed
/// order, so the same work always gets the same `id` whichever source answered.
pub fn canonical_id(ids: &ExternalIds) -> String {
    if let Some(doi) = &ids.doi {
        return format!("doi:{doi}");
    }
    if let Some(arxiv) = &ids.arxiv {
        return format!("arxiv:{arxiv}");
    }
    if let Some(pmid) = &ids.pmid {
        return format!("pmid:{pmid}");
    }
    if let Some(openalex) = &ids.openalex {
        return format!("openalex:{openalex}");
    }
    if let Some(s2) = &ids.s2 {
        return format!("s2:{s2}");
    }
    if let Some((source, id)) = ids.source_ids.iter().next() {
        return format!("{source}:{id}");
    }
    "unknown".to_string()
}

#[derive(Debug, Clone, Deserialize)]
pub struct SearchRequest {
    pub query: String,
    #[serde(default = "default_limit")]
    pub limit: usize,
    #[serde(default)]
    pub offset: usize,
    #[serde(default)]
    pub year_min: Option<i32>,
    #[serde(default)]
    pub year_max: Option<i32>,
    /// Restrict to these adapters; absent means every enabled adapter.
    #[serde(default)]
    pub sources: Option<Vec<String>>,
}

impl SearchRequest {
    /// The cap the contract states: `limit` is clamped, never trusted.
    pub const MAX_LIMIT: usize = 100;

    pub fn effective_limit(&self) -> usize {
        self.limit.clamp(1, Self::MAX_LIMIT)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchResponse {
    pub results: Vec<Work>,
    pub total: usize,
    pub sources_queried: Vec<String>,
    pub sources_failed: Vec<String>,
}

/// A references or citations answer: the same containment fields as a search,
/// without `total` (the caller asked for one paper's neighbourhood).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GraphResponse {
    pub results: Vec<Work>,
    pub sources_queried: Vec<String>,
    pub sources_failed: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AdapterCapabilities {
    pub search: bool,
    pub references: bool,
    pub citations: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SourceStatus {
    pub name: String,
    pub enabled: bool,
    pub capabilities: AdapterCapabilities,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SourcesResponse {
    pub sources: Vec<SourceStatus>,
}
