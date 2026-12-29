#![forbid(unsafe_code)]
//! S09's boundary to things the conveyor does not own (S09 §5.1).
//!
//! [`objects`] — MinIO, the one place bytes live. The conveyor is the sole authorizer of every byte it
//! serves back; the store credential never reaches a client.
//!
//! [`ingest`] — the `strata_ingest` handoff behind `documents.ingest`. A transport, not an external action:
//! the job id it returns becomes a `document` column, which no passthrough action could write.
//!
//! External actions (workers, artifacts, billing, coding, strata, inference-router, licences) are declared as
//! hand-written `ActionSpec`s with `HandlerRef::External` — the derive macro has no external form, and the
//! engine's `invoke_external` performs the HTTP call with the spec's own timeout.
//!
//! [`inference`] — `completions.create` (S10 §5.5). The copilot's model, declared the same way: the engine
//! owns the timeout, the breaker and the audit row, so there is no second HTTP client.
//!
//! [`strata`] — `strata_rag` behind `knowledge.query` and `memory.consolidate` (S15): query, document
//! ingest, source prune and platform-pack leaves. A transport, not an external action.

pub mod convert;
pub mod external;
pub mod github;
// #2679: the coding service's typed GitHub gateway (`POST /api/github`) as 37 closed actions.
pub mod github_app;
pub mod github_gateway;
pub mod imagegen;
pub mod inference;
// Jeveration's text-to-image capability on the model host (`media.jeveration_text_to_image`).
pub mod ingest;
pub mod jeveration;
pub mod objects;
// conveyor#3209 P2: the uniform strata_rag/strata_ingest URL, token and actor rule.
pub mod strata_dependency;
// conveyor#4312 C5: work-package PR open and gated merge callers over the GitHub transport.
pub mod work_package_pr;
// conveyor#3209 P2: provider-slot sync from the six canonical service rows into strata.
pub mod slot_sync;
// #1764 / #2310 Design A: the closure receipt's live-check probe of the public digest route.
pub mod registry;
pub mod strata;
// T14: the scientific processor's five read actions (`scientific_stats.*`, `scientific_formal.*`).
pub mod scientific;
// T14 (#561): the Lean prover's three read actions (`lean4.check|elaborate|prove`).
pub mod lean4;
// T14 (#561): the webscraper's two read actions (`webscraper.scrape_url|scrape_bulk`).
pub mod research;
// T14 (#1673): media-discovery's five static-path actions (`media_discovery.*`).
pub mod media_discovery;
// T14 (#1743): the scholarly discovery service's five read actions (`discovery.*`).
pub mod discovery;
// #1715 (B03): the research family — eight evidence acquisitions (`research.*`), each a transport
// that returns typed evidence or a typed absence, never a fabricated substitute.
pub mod research_evidence;
// #182 slice A: Google's OAuth token endpoint, behind `crate::youtube::YouTubeProvider`.
pub mod youtube;
// #173: the two audio capabilities of the model hosts — `produce.speech`, `media.transcribe`.
pub mod audio;
// Async media jobs: the generic `POST/GET/DELETE {base}/v1/jobs` transport shared by the engine
// and the studio/caption transports, with the sync-route fallback for BYO destinations.
pub mod jobs;
// #1725 S10: the generic v1 video-provider transport behind `media.generate_video`: submit,
// bounded poll, then the stored clip. A transport (like `compose.rs`), because the poll loop is
// a composition no `HandlerRef::External` passthrough can express.
pub mod video;
// #1746: `media.generate_svg` over the estate's unlimited-svg host.
pub mod svggen;
