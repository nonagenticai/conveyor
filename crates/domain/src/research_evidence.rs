//! The closed inputs of the eight `research.*` evidence actions (B03, #1715).
//!
//! One schema source for two crates (#2013): the action registry (`crates/actions`) derives each
//! action's input schema from these types with `schemars::schema_for!`, and the `blog.research`
//! workflow (`crates/workflow`) publishes that same value as the researcher agent's tool
//! `parameters`. `conveyor-workflow` cannot depend on `conveyor-actions` (the edge runs the other
//! way), so the shared home is this pure crate.
//!
//! Every struct is `#[serde(deny_unknown_fields)]`: an unmodelled field is refused at
//! deserialization and admitted by no published tool schema.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// `research.repo_snapshot`'s input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RepoSnapshotIn {
    /// `owner/name` or a `github.com` URL.
    pub repo: String,
    /// The branch to pin.
    #[serde(rename = "ref")]
    pub ref_name: String,
    /// Exact paths or trailing-`*` prefixes matched inside the research allow-list (`docs/`); empty means [`RESEARCH_PATHS`].
    #[serde(default)]
    pub paths: Vec<String>,
}

/// `research.repo_read`'s input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RepoReadIn {
    /// `owner/name` or a `github.com` URL.
    pub repo: String,
    /// The commit SHA to read at; a branch is never accepted as the pin.
    pub commit: String,
    /// A safely relative path under the research allow-list (`docs/`).
    pub path: String,
}

/// `research.book_query`'s input. It has **no** tenant field: the tenant is the caller's.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct BookQueryIn {
    /// The question.
    pub query: String,
    /// Edition / source ids to restrict the query to.
    #[serde(default)]
    pub source_ids: Vec<String>,
    /// The books leaf ids; empty uses the configured default leaf.
    #[serde(default)]
    pub leaf_ids: Vec<String>,
    /// The passage cap; defaults to 8.
    #[serde(default)]
    pub top_k: Option<u32>,
}

/// `research.media_search`'s input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct MediaSearchIn {
    /// The search query.
    pub query: String,
    /// The item cap; defaults to 20.
    #[serde(default)]
    pub limit: Option<u32>,
}

/// `research.media_transcript`'s input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct MediaTranscriptIn {
    /// The media item id.
    pub item_id: String,
}

/// `research.papers_search`'s input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PapersSearchIn {
    /// The search query.
    pub query: String,
}

/// `research.web_capture`'s input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct WebCaptureIn {
    /// The URL to capture.
    pub url: String,
}

/// The four artefact kinds a claim can cite.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ArtifactKind {
    /// A pull request, referenced by number.
    Pr,
    /// A file, referenced by path (at `pin`, or the default branch).
    File,
    /// A commit, referenced by SHA or ref.
    Commit,
    /// A branch, referenced by name.
    Branch,
}

/// `research.artifact_lookup`'s input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ArtifactLookupIn {
    /// `owner/name` or a `github.com` URL.
    pub repo: String,
    /// What to look up.
    pub kind: ArtifactKind,
    /// A PR number, a path, a commit SHA or a branch name.
    pub reference: String,
    /// For `file`: the commit or branch to read at; absent means the default branch.
    #[serde(default)]
    pub pin: Option<String>,
}
