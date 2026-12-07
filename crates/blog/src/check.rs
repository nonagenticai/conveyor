//! B06 (#1718) — `blog.check`: the workflow-facing deterministic checker (L0).
//!
//! The mechanical rules are **not** re-implemented here. They live once in
//! [`crate::contract::check_pinned`], the per-value, Python-parity engine `conveyor-blog` and
//! `blog.contract_check` share; this module is the B06 layer that keeps only the B06-specific rows
//! on top:
//!
//! * **row 3 L0** — the `transfer` section, when present, must not be empty (the L2 editor judges
//!   whether it names what does *not* transfer; L0 only guards presence and non-emptiness).
//! * **row 15** — the dossier ledger: when the manifest names its `research:` dossier and the
//!   caller supplies it, the B04 citation validator runs and its findings are surfaced.
//! * **row 12 L0** — the first 40 visible words are extracted into [`CheckEvidence`] for the editor.
//!
//! It emits **no** tone or argument verdict (B06.5); tone and argument are the L2 editor's, never
//! this checker's. The richer §11 contract (`a11y`, furniture, OG dimensions) is B09's
//! `blog.contract_check`.

use std::collections::BTreeSet;
use std::sync::OnceLock;

use regex::Regex;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::contract::check_pinned;
use crate::finding::{Finding, Severity};
use crate::validate::{ArticleInput as DossierArticleInput, SourceRegistry, validate};
use crate::vocabulary::Vocabulary;

/// The input the review gate hands `blog.check`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CheckInput {
    /// The article slug (`/blog/<slug>`); the file stem.
    pub slug: String,
    /// The article source: the `<!--build … -->` manifest plus the body.
    pub source: String,
    /// The OG cards present in `assets/og/`, as bare card ids (`blog-<slug>`, no `.png`).
    #[serde(default)]
    pub og_cards: Vec<String>,
    /// The dossier the manifest's `research:` names, when it is present (the ledger's bytes).
    #[serde(default)]
    pub dossier_toml: Option<String>,
    /// Whether the dossier the manifest names exists on disk.
    #[serde(default)]
    pub dossier_present: bool,
    /// The `docs/blog/sources.toml` registry, for the dossier ledger's source resolution.
    #[serde(default)]
    pub sources_toml: Option<String>,
}

/// The machine facts a downstream L2 step (the editor) reads off the same run.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct CheckEvidence {
    /// The visible word count the word band is judged against.
    pub words: u64,
    /// The `<section id=…>` ids, in document order.
    pub sections: Vec<String>,
    /// The first 40 visible words (row 12's L0 extraction; the editor judges whether they answer
    /// the title).
    pub first_40_words: String,
    /// The seven beats present, in taxonomy order.
    pub beats_present: Vec<String>,
    /// The `claim:` field, verbatim.
    pub claim: String,
    /// True for a `generated:` build-time page (not checked as an article).
    pub generated: bool,
}

/// One article's `blog.check` result.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct CheckReport {
    /// The article slug.
    pub slug: String,
    /// `true` iff no `Error` finding was emitted.
    pub ok: bool,
    /// The findings, in the pinned checker's emission order followed by the B06 rows.
    pub findings: Vec<Finding>,
    /// The machine facts.
    pub evidence: CheckEvidence,
}

impl CheckReport {
    /// The rule ids, in emission order (a convenience for tests and the workflow condition).
    pub fn rules(&self) -> Vec<&str> {
        self.findings
            .iter()
            .map(|finding| finding.rule.as_str())
            .collect()
    }
}

/// Run the deterministic checker over one article.
pub fn check(input: &CheckInput, vocabulary: &Vocabulary) -> CheckReport {
    let og_cards: BTreeSet<String> = input.og_cards.iter().cloned().collect();
    let pinned = check_pinned(
        &input.slug,
        &input.source,
        &og_cards,
        input.dossier_present,
        vocabulary,
    );

    let mut findings = pinned.findings.clone();

    // B06 row 3 L0: a present-but-empty transfer section.
    if let Some(text) = transfer_section_text(&pinned.body)
        && text.trim().is_empty()
    {
        findings.push(Finding {
            rule: "transfer.empty".to_string(),
            level: Severity::Error,
            slug: input.slug.clone(),
            message: "the transfer section is present but empty — §13 row 3 needs it to say what does not transfer"
                .to_string(),
        });
    }

    // B06 row 15: the dossier ledger (B04's citation validator), when the dossier is supplied.
    if let Some(toml) = input.dossier_toml.as_deref() {
        push_dossier_ledger(
            &mut findings,
            &input.slug,
            toml,
            input.sources_toml.as_deref(),
            &pinned.declared_sources,
            &pinned.body,
        );
    }

    let ok = !findings
        .iter()
        .any(|finding| finding.level == Severity::Error);
    CheckReport {
        slug: input.slug.clone(),
        ok,
        findings,
        evidence: CheckEvidence {
            words: pinned.words,
            sections: pinned.sections,
            first_40_words: pinned.first_40_words,
            beats_present: pinned.beats_present,
            claim: pinned.claim,
            generated: pinned.generated,
        },
    }
}

/// The visible text of the `transfer` section, or `None` when there is no such section.
fn transfer_section_text(body: &str) -> Option<String> {
    let caps = transfer_regex().captures(body)?;
    let inner = caps.get(1).map(|m| m.as_str()).unwrap_or("");
    Some(
        tag_regex()
            .replace_all(inner, " ")
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" "),
    )
}

/// Run the B04 citation validator over the named dossier and surface its errors as findings.
fn push_dossier_ledger(
    findings: &mut Vec<Finding>,
    slug: &str,
    dossier_toml: &str,
    sources_toml: Option<&str>,
    declared_sources: &[String],
    body: &str,
) {
    let dossier = match crate::model::parse_dossier(dossier_toml) {
        Ok(dossier) => dossier,
        Err(_) => {
            findings.push(Finding {
                rule: "research.dossier".to_string(),
                level: Severity::Error,
                slug: slug.to_string(),
                message: "research: the dossier is not valid TOML".to_string(),
            });
            return;
        }
    };
    let registry = sources_toml.and_then(|text| SourceRegistry::from_toml(text).ok());
    let article = DossierArticleInput {
        citations: Vec::new(),
        declared_sources: declared_sources.to_vec(),
        source: Some(body.to_string()),
    };
    let report = validate(&dossier, registry.as_ref(), Some(&article));
    for issue in &report.errors {
        findings.push(Finding {
            rule: "research.dossier".to_string(),
            level: Severity::Error,
            slug: slug.to_string(),
            message: issue.detail.clone(),
        });
    }
}

fn transfer_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r#"(?s)<section[^>]*\bid="transfer"[^>]*>(.*?)</section>"#)
            .expect("transfer section regex")
    })
}

fn tag_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"<[^>]+>").expect("tag regex"))
}
