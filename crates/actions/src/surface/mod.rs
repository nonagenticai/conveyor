#![forbid(unsafe_code)]
//! The pure A2UI 1.0 surface stack: catalog builders, document validator and emitters.
//!
//! No SQL, no IO and no clock live here: callers hand in typed rows and receive one complete
//! `createSurface` document (or `None` when the document would be invalid). Raw `json!`
//! component literals live only in [`catalog`]; every other module builds components through
//! its typed builders.
//!
//! * [`catalog`] — the two wire constants, the 18 Basic Catalog component builders, the four
//!   envelope constructors and the `@path` binding helper.
//! * [`validate`] — the document rules (version, one envelope, the 64-component and 64 KiB
//!   caps, ids, references, acyclicity, root reachability, no `deleteSurface`, named button
//!   events, URLs, data paths, canonical `{locale, direction}` metadata).
//! * [`emit`] — one deterministic emitter per surface kind: `intake`, `question`, `definition`,
//!   `meeting`, `approval`, `outputs`, `progress`, `agent_roster`.

pub mod catalog;
pub mod emit;
pub mod validate;

pub use catalog::{BASIC_CATALOG_ID, VERSION};
pub use validate::ValidationError;

/// The eight conversation surface kinds an emitter exists for.
pub const SURFACE_KINDS: [&str; 8] = [
    "intake",
    "question",
    "definition",
    "meeting",
    "approval",
    "outputs",
    "progress",
    "agent_roster",
];
