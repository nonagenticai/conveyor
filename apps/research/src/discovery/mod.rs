//! The discovery service: federated scholarly search across nine open sources.
//!
//! Ported from the archived `nonagenticai/discovery-engine` (FastAPI, Postgres
//! and a KAG pipeline). What survives is the part that was doing real work: the
//! nine vendor protocols, normalised into one `Work`, deduplicated across
//! sources, with per-source failure containment. Sessions, ingestion, the KAG
//! pipeline and the database are gone; the graph that remains is the citation
//! edges the sources themselves publish.
//!
//! Binary: [`crate::discovery::main`] `conveyor-research-discovery` on `:8810`.

pub mod adapters;
pub mod contract;
pub mod dedupe;
pub mod ids;
pub mod models;
pub mod resilience;
pub mod router;
pub mod snowball;
pub mod store;

pub use router::{AppState, Config, ROUTES, build_app};
