//! Delivery manifests (#1725, S9): the pure half of `produce.deliver`.
//!
//! The action handler gathers the documents a delivery contains; this module fixes their order,
//! computes the manifest's source hash and renders the body. Nothing here performs IO: the same
//! entries always produce the same body and the same hash.

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

/// The schema identifier every manifest carries.
pub const SCHEMA: &str = "conveyor.delivery/1";

/// One document in a delivery.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Entry {
    pub document_id: String,
    pub title: String,
    pub kind: String,
    pub category: Option<String>,
    pub content_type: Option<String>,
    pub size_bytes: Option<i64>,
    pub content_hash: Option<String>,
    pub status: String,
}

/// A delivery body: the ordered entries and everything a consumer needs to verify them.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Manifest {
    /// Always [`SCHEMA`].
    pub schema: String,
    pub title: Option<String>,
    pub notes: Option<String>,
    pub created_at: String,
    pub entries: Vec<Entry>,
    /// `sha256` over each entry's `(document_id, content_hash or "")`, in input order, lowercase
    /// hex. It changes when an entry is added, removed, reordered or its content changes, and it
    /// does not change with `title`, `notes` or `created_at`.
    pub source_hash: String,
}

/// Build a manifest from its entries, in input order.
///
/// The entry order is kept as given: the caller decides the order the documents appear in, and
/// the hash binds exactly that order.
pub fn build(
    title: Option<String>,
    notes: Option<String>,
    created_at: String,
    entries: Vec<Entry>,
) -> Manifest {
    let source_hash = source_hash(&entries);
    Manifest {
        schema: SCHEMA.to_owned(),
        title,
        notes,
        created_at,
        entries,
        source_hash,
    }
}

/// The manifest body as compact JSON.
///
/// Serialisation follows the struct's field order — `schema`, `title`, `notes`, `created_at`,
/// `entries`, `source_hash` — so the body is canonical for a given manifest.
pub fn body_json(manifest: &Manifest) -> String {
    serde_json::to_string(manifest).expect("the manifest is plain data and always serialises")
}

/// `sha256` over `(document_id, content_hash or "")` per entry, in input order.
///
/// Each value is NUL-terminated. Document ids and content hashes never contain NUL, so the
/// spelling keeps `("ab", "c")` and `("a", "bc")` different, which plain concatenation would not.
fn source_hash(entries: &[Entry]) -> String {
    let mut hasher = Sha256::new();
    for entry in entries {
        hasher.update(entry.document_id.as_bytes());
        hasher.update([0]);
        hasher.update(entry.content_hash.as_deref().unwrap_or("").as_bytes());
        hasher.update([0]);
    }
    hasher
        .finalize()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}
