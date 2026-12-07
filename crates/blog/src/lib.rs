#![forbid(unsafe_code)]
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

pub mod contract;
pub mod finding;
pub mod manifest;
pub mod vocabulary;

pub use contract::{
    ArticleEvidence, ArticleInput, ArticleReport, CorpusReport, OgVerdict, SlugVerdict,
    check_article, check_corpus, contrast_ratio,
};
pub use finding::{Finding, Severity};
pub use manifest::{
    BLOG_KEYS, ManifestParseReport, ParsedManifest, SITE_KEYS, manifest_parse, parse_manifest,
};
pub use vocabulary::{
    LoadError, Taxonomy, Vocabulary, VocabularyInput, load_vocabulary, sha256_hex,
};
