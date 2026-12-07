#![forbid(unsafe_code)]
//! The blog content contract (B09) and the dossier evidence model (B04), both under #1721.
//!
//! B04 adds the typed dossier — [`model::Dossier`] — and its four pure operations:
//! [`merge::merge`] (dedupe, stable ids, surfaced conflicts), [`validate::validate`] (the
//! citation contract ported from the pinned `scripts/blog_check.py`/`research.py`), [`slice::slice`]
//! (minimal evidence, never the whole dossier) and [`export::export`] (the site's TOML, round-trip
//! stable). [`context`] carries the step-result and prompt-budget rules the producing steps obey.
//!
//! B09 (#1721) — the blog content contract: **one** manifest parser, **one** pinned vocabulary
//! and **one** contract check.
//!
//! The contract exists today only as Python in the homepage repo: `scripts/assemble.py` and
//! `scripts/blog_check.py` carry byte-identical `parse_manifest` functions, and the checker
//! enforces the manifest, the taxonomy, the role map, the citation registry and the seven
//! argument beats. This crate is the port target and the drift's removal:
//!
//! * [`manifest::parse_manifest`] reproduces `scripts/blog_check.py:parse_manifest`
//!   (`(?s)\A<!--build\n(.*?)\n-->\n`, loose `key: value`, body after the block) exactly.
//! * [`vocabulary::load_vocabulary`] parses the pinned `content_ref` files — `taxonomy.json`,
//!   `role-map.md`, `research-questions.md`, `sources.toml` and `build.py` — into exact id sets
//!   with a sha256 per file. It **refuses** malformed data rather than falling back to an empty
//!   set, and it neither writes nor vendors a vocabulary copy.
//! * [`contract::check_article`] emits findings with stable rule ids for the field ranges, the
//!   vocabulary, citations, furniture, the social card, the slug and the word band, and records
//!   a `contract-evidence.json`-shaped [`contract::ArticleReport`].
//!
//! The crate is pure: no clock, no filesystem, no environment. The vocabulary and the article
//! bytes are inputs, which is what makes the differential test against the pinned Python
//! meaningful and the build byte-deterministic.
//!
//! Rule ids are per-rule: a single violated rule yields exactly one finding whose message may
//! name several offending values.

pub mod context;
pub mod contract;
pub mod export;
pub mod finding;
pub mod manifest;
pub mod merge;
pub mod model;
pub mod slice;
pub mod validate;
pub mod vocabulary;

// B06 (#1718) — the review rung: the deterministic checker, the row-5 claim join, the built-output
// rows, and the L2 verdict / fixer-scope / bounded-recheck contract.
pub mod check;
pub mod claim_map;
pub mod index_check;
pub mod review;

pub use check::{CheckEvidence, CheckInput, CheckReport, check};
pub use claim_map::{
    Candidate, ClaimMapError, ClaimMapInput, ClaimMapResult, ClaimState, DatedArtefact,
    SentenceMapping, claim_map, claim_map_dossier,
};
pub use index_check::{IndexArticle, IndexCheckInput, IndexCheckReport, index_check};
pub use review::{
    ArticleSections, Attempt, CertificationError, Decision, EditorVerdict, FixerError,
    FixerRequest, LoopError, MAX_ATTEMPTS, RecheckLoop, Row, Verdict, VerdictError, apply_fixer,
    changed_beats, request_verdict, validate_verdict,
};

pub use context::{PROMPT_OVER_BUDGET, PromptRefusal, StepOutput, fit_prompt};
pub use contract::{
    ArticleEvidence, ArticleInput, ArticleReport, CorpusReport, OgVerdict, PinnedCheck,
    SlugVerdict, check_article, check_corpus, check_pinned, contrast_ratio,
};
pub use export::{ExportRows, ExportedDossier, SourceClaimRow, export};
pub use finding::{Finding, Severity};
pub use manifest::{
    BLOG_KEYS, ManifestParseReport, ParsedManifest, SITE_KEYS, manifest_parse, parse_manifest,
};
pub use merge::{
    Conflict, MergeStats, MergedDossier, artefact_claim_id, merge, merge_one, merge_toml,
    open_question_id, source_claim_id,
};
pub use model::{
    Artefact, CLAIM_KINDS, ClaimId, Dossier, MAX_QUOTE_WORDS, Meta, OpenQuestion, Source,
    SourceClaim, canonical_toml, claim_ids, content_document_id, parse_dossier,
};
pub use slice::{FRONTIER_BEAT, Slice, SliceError, slice, slice_toml};
pub use validate::{
    ArticleInput as DossierArticleInput, Citation, Coverage, DossierIssue, SourceRegistry,
    ValidationReport, chapter_of, extract_citations, page_span, validate,
};
pub use vocabulary::{
    LoadError, Taxonomy, Vocabulary, VocabularyInput, load_vocabulary, sha256_hex,
};
