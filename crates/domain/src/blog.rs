#![forbid(unsafe_code)]
//! B10 (#1722) — the blog programme's research-question and review vocabulary.
//!
//! The RQ register lives in the homepage repo (B01 pins the ref, B07 writes it). This module is
//! the pure rule `blog.rq` applies to a register diff: a status may move only in the publish PR
//! that carries the article holding the evidence, and only with the evidence cited. The store
//! and the action both call these functions; neither re-implements the rule.
//!
//! The review checklist has nineteen rows (BLOG-SPEC §13). A rejection names one row, and the
//! per-class rework rate is a read-time join over that name — the class is recorded, never
//! inferred from prose (B10 § Target design).

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// One research question in the register at a ref.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct RqEntry {
    /// The question's stable id.
    pub id: String,
    /// `open | answered | withdrawn` — the register's own vocabulary.
    pub status: String,
    /// The article slug that carries the evidence, when one does.
    #[serde(default)]
    pub article: Option<String>,
    /// The `@verify`-backed evidence references the article cites.
    #[serde(default)]
    pub evidence: Vec<String>,
}

/// The register before and after a change, plus the PR that carries it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct RqChange {
    /// The pinned register ref the check read. An empty ref is not pinned and is refused.
    pub register_ref: String,
    /// `true` iff this change is the publish PR that carries the article and the register update.
    pub publish_pr: bool,
    /// The article slugs this PR publishes.
    #[serde(default)]
    pub published_articles: Vec<String>,
    /// The register at the pinned ref, before the change.
    #[serde(default)]
    pub base: Vec<RqEntry>,
    /// The register after the change.
    #[serde(default)]
    pub head: Vec<RqEntry>,
}

/// Why the register change is refused.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum RqError {
    /// The check was not pinned to a register ref.
    #[error("the research-question register must be read at a pinned ref")]
    MissingPinnedRef,
    /// Any register edit outside the publish PR is refused: the register is never a side edit.
    #[error("a register edit is accepted only in the publish PR that carries the article")]
    EditOutsidePublishPr,
    /// A status moved with no article published by this PR to carry the evidence.
    #[error(
        "research question {id} moved to {status} with no published article carrying its evidence"
    )]
    StatusChangeWithoutPublishedArticle { id: String, status: String },
    /// The entry names an article this PR does not publish.
    #[error("research question {id} names article {article}, which this PR does not publish")]
    ArticleNotPublished { id: String, article: String },
    /// A moved status must cite the evidence its article carries.
    #[error("research question {id} moved without citing the evidence the article carries")]
    EvidenceMissing { id: String },
}

/// Apply the RQ register rule to one change.
///
/// Order matters: an unpinned read is refused first, then any edit outside the publish PR, then
/// each moved status is checked against the articles this PR actually publishes and the evidence
/// it cites. The only accepted path for a status move is the publish PR carrying both.
pub fn check_rq_change(change: &RqChange) -> Result<(), RqError> {
    if change.register_ref.trim().is_empty() {
        return Err(RqError::MissingPinnedRef);
    }
    if change.base != change.head && !change.publish_pr {
        return Err(RqError::EditOutsidePublishPr);
    }
    let before: BTreeMap<&str, &RqEntry> = change
        .base
        .iter()
        .map(|entry| (entry.id.as_str(), entry))
        .collect();
    for head in &change.head {
        let Some(base) = before.get(head.id.as_str()) else {
            // A new entry is an edit, which the publish-PR check above already governed. It does
            // not move a status, so there is nothing to pair with an article.
            continue;
        };
        if base.status == head.status {
            continue;
        }
        let Some(article) = head
            .article
            .as_deref()
            .filter(|slug| !slug.trim().is_empty())
        else {
            return Err(RqError::StatusChangeWithoutPublishedArticle {
                id: head.id.clone(),
                status: head.status.clone(),
            });
        };
        if !change
            .published_articles
            .iter()
            .any(|published| published == article)
        {
            return Err(RqError::StatusChangeWithoutPublishedArticle {
                id: head.id.clone(),
                status: head.status.clone(),
            });
        }
        if head
            .evidence
            .iter()
            .all(|evidence| evidence.trim().is_empty())
        {
            return Err(RqError::EvidenceMissing {
                id: head.id.clone(),
            });
        }
    }
    Ok(())
}

/// Whether `value` is one of the nineteen review-checklist rows (`C1`…`C19`).
///
/// A leading zero is not a row: `C04` is refused so two spellings never name one defect class.
pub fn is_checklist_row(value: &str) -> bool {
    let Some(number) = value.strip_prefix('C') else {
        return false;
    };
    number == number.trim_start_matches('0')
        && number.parse::<u8>().is_ok_and(|n| (1..=19).contains(&n))
}
