//! CONTENT — the channel-neutral content contract and its channel adapters.
//!
//! CONTENT WP1 (conveyor#2941) holds the evidence ledger, corrections and benchmark/leaderboard
//! actions; the page-spec `/2` hook lives beside W1 in `crate::site::page_spec`.
//!
//! CONTENT WP2 (conveyor#2943) adds the figure renderers and deterministic checks:
//!
//! - `figures`: `content.render_chart`, the `content.figure_plan/1` document,
//!   `content.figure_check` and the shared multimedia asset plan;
//! - `checks`: `content.copy_check`, `content.evidence_check` and `content.seo_a11y_check`.
//!
//! CONTENT WP4 (conveyor#2944) adds the channel delivery adapters and governance:
//!
//! - `website_adapter`: the versioned repo-native `homepage_manifest_v1` adapter and
//!   `content.page_render`; the W1 `site.publish_page` seam stays for legacy `site.page_spec/1`
//!   page specs and refuses a `site.page_spec/2` document naming this delivery path;
//! - `delivery`: the git delivery lane (`content.page_commit`, `content.page_open_pr`,
//!   `content.page_status`, `content.page_merge`, `content.page_cleanup`);
//! - `public_links`: `content.public_link_check` (public, non-fork, allowlisted-licence links);
//! - `newsletter`: the newsletter issue spec, `content.newsletter_preview` and the
//!   approval-gated `content.newsletter_send` composing the existing `email.send`;
//! - `video_inputs`: `content.video_input_pack/1` and the M5V `studio.timeline_*` hand-off with
//!   no render action or render output.

pub mod benchmarks;
pub mod build_verify;
pub mod checks;
pub mod common;
pub mod delivery;
pub mod evidence;
pub mod figures;
pub mod newsletter;
pub mod public_links;
pub mod qa;
pub mod video_inputs;
pub mod website_adapter;
pub mod workbench;
