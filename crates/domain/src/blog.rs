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
//!
//! The spec, taxonomy, source registry and role map are one versioned bundle in the homepage
//! repo. `blog.spec_bundle` reads that bundle at a pinned `content_ref` (the caller supplies the
//! parsed bundle, exactly as `blog.vocabulary_load` takes B09's pinned files) and applies
//! [`check_spec_bundle`]: one version, every vocabulary item defined, and no article citing a
//! term the bundle does not define.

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

// ── B10.6: the versioned spec bundle ──────────────────────────────────────────────────────

/// One vocabulary item: a series, audience, topic or role with its definition.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct BundleItem {
    /// The stable id (the label an article cites).
    pub id: String,
    /// What the value means. An item without one is an undefined label, not a vocabulary.
    #[serde(default)]
    pub definition: String,
    /// The id this item replaced in the previous version, when the label was renamed.
    #[serde(default)]
    pub renamed_from: Option<String>,
}

/// The spec, taxonomy, source registry and role map as one bundle at one version.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct SpecBundle {
    /// The bundle's one version. Empty is no version at all.
    #[serde(default)]
    pub version: String,
    #[serde(default)]
    pub series: Vec<BundleItem>,
    #[serde(default)]
    pub audiences: Vec<BundleItem>,
    #[serde(default)]
    pub topics: Vec<BundleItem>,
    #[serde(default)]
    pub roles: Vec<BundleItem>,
}

/// The terms one article relies on.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct ArticleTerms {
    /// The article slug the refusal names.
    pub slug: String,
    #[serde(default)]
    pub series: Option<String>,
    #[serde(default)]
    pub audience: Option<String>,
    #[serde(default)]
    pub topics: Vec<String>,
    #[serde(default)]
    pub roles: Vec<String>,
}

/// One bundle change at a pinned homepage ref, with the corpus that must migrate with it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct SpecBundleChange {
    /// The pinned homepage ref the bundle was read at.
    pub content_ref: String,
    /// The bundle before the change; `None` on a first load.
    #[serde(default)]
    pub base: Option<SpecBundle>,
    /// The bundle after the change.
    pub head: SpecBundle,
    /// Every article whose terms must resolve against `head`.
    #[serde(default)]
    pub articles: Vec<ArticleTerms>,
}

/// Why the bundle or its corpus is refused.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum SpecBundleError {
    /// The bundle was not read at a pinned ref.
    #[error("the spec bundle must be read at a pinned content_ref")]
    MissingContentRef,
    /// The bundle carries no version.
    #[error("the spec bundle must carry one version; an unversioned vocabulary is an opinion")]
    MissingVersion,
    /// The vocabulary moved without the one version moving with it.
    #[error(
        "the spec bundle changed but its version did not advance (base {base:?}, head {head:?}): \
         the spec, taxonomy, sources and role map move as one version"
    )]
    VersionNotAdvanced { base: String, head: String },
    /// A taxonomy/vocabulary item has no definition.
    #[error("the {kind} {term:?} has no definition")]
    UndefinedTerm { kind: &'static str, term: String },
    /// An article cites a term the head bundle does not define.
    #[error("article {slug:?} cites the {kind} {term:?}, which the pinned bundle does not define")]
    ArticleCitesUndefinedTerm {
        slug: String,
        kind: &'static str,
        term: String,
    },
}

/// The four vocabulary families and their names, in a fixed order.
fn bundle_families(bundle: &SpecBundle) -> [(&'static str, &[BundleItem]); 4] {
    [
        ("series", bundle.series.as_slice()),
        ("audience", bundle.audiences.as_slice()),
        ("topic", bundle.topics.as_slice()),
        ("role", bundle.roles.as_slice()),
    ]
}

fn defined(items: &[BundleItem]) -> std::collections::BTreeSet<&str> {
    items.iter().map(|item| item.id.as_str()).collect()
}

fn cites(
    slug: &str,
    kind: &'static str,
    term: &str,
    defined: &std::collections::BTreeSet<&str>,
) -> Result<(), SpecBundleError> {
    if term.trim().is_empty() || defined.contains(term) {
        return Ok(());
    }
    Err(SpecBundleError::ArticleCitesUndefinedTerm {
        slug: slug.to_owned(),
        kind,
        term: term.to_owned(),
    })
}

/// Apply the spec-bundle rule to one change.
///
/// (a) the read is pinned and the bundle carries one non-empty version; (b) every vocabulary
/// item carries a definition; (c) every article term resolves against the head bundle, so a
/// renamed label leaves an article citing it refused until the corpus is migrated. When the
/// bundle changed from `base`, the one version must move with the vocabulary.
pub fn check_spec_bundle(change: &SpecBundleChange) -> Result<(), SpecBundleError> {
    if change.content_ref.trim().is_empty() {
        return Err(SpecBundleError::MissingContentRef);
    }
    if change.head.version.trim().is_empty() {
        return Err(SpecBundleError::MissingVersion);
    }
    for (kind, items) in bundle_families(&change.head) {
        for item in items {
            if item.definition.trim().is_empty() {
                return Err(SpecBundleError::UndefinedTerm {
                    kind,
                    term: item.id.clone(),
                });
            }
        }
    }
    if let Some(base) = &change.base
        && base != &change.head
        && base.version == change.head.version
    {
        return Err(SpecBundleError::VersionNotAdvanced {
            base: base.version.clone(),
            head: change.head.version.clone(),
        });
    }
    let series = defined(&change.head.series);
    let audiences = defined(&change.head.audiences);
    let topics = defined(&change.head.topics);
    let roles = defined(&change.head.roles);
    for article in &change.articles {
        if let Some(term) = article.series.as_deref() {
            cites(&article.slug, "series", term, &series)?;
        }
        if let Some(term) = article.audience.as_deref() {
            cites(&article.slug, "audience", term, &audiences)?;
        }
        for term in &article.topics {
            cites(&article.slug, "topic", term, &topics)?;
        }
        for term in &article.roles {
            cites(&article.slug, "role", term, &roles)?;
        }
    }
    Ok(())
}
