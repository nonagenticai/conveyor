//! Findings: a stable rule id, its severity, the article it concerns and the human detail.
//!
//! A rule id is the contract, not the message. `title.range`, `vocab.unknown_topic`,
//! `furniture.authored` and the rest are stable tokens B06 and the review gate match on; the
//! message is prose for the author and may change.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// A finding's severity. An `Error` fails the contract; a `Warn` is advice that does not.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum Severity {
    /// The contract is violated; the article does not pass.
    Error,
    /// The contract is not violated, but the author should look.
    Warn,
}

/// One contract finding.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Finding {
    /// The stable rule id (e.g. `title.colon_suffix`, `og.missing`).
    pub rule: String,
    /// `error` or `warn`.
    pub level: Severity,
    /// The article slug (or the source name) the finding is about.
    pub slug: String,
    /// The human detail: what is wrong and, where the checker has one, the remedy.
    pub message: String,
}
