//! The website authoring surface.
//!
//! `site.plan` folds a canonical snapshot into a deterministic plan; `site.publish` renders
//! that plan into exactly one branch and one pull request (adopted on retry, never merged);
//! `site.verify` fetches a live URL and asserts the markers the rendered page must carry.

pub mod plan;
pub mod publish;
pub mod verify;

// Wave E.5 (local build-out): the closed locale set, deterministic target paths and the
// right-to-left locales (`ar`, `he`) shared by `site.plan`, `site.publish` and `i18n.*`.
pub mod locale;

// W1 (conveyor#2652): the page spec, the site inventory and the publish seam into the shared
// website harness. Declared here so the page-spec family shares the `site` module path with
// the snapshot authoring tools.
pub mod page_spec;
// CONTENT WP1 (conveyor#2941): the channel-neutral content brief document format.
pub mod content_brief;

pub(crate) use content_brief::prepare_content_brief_tx;
pub use content_brief::{CONTENT_BRIEF_KEY, CONTENT_BRIEF_SCHEMA};
pub use page_spec::{CONTENT_SPEC_SCHEMA, PAGE_SPEC_SCHEMA, PAGE_SPEC_SCHEMA_V2};
pub(crate) use page_spec::{
    PAGE_SPEC_DRAFTED, PAGE_SPEC_UPDATED, emit_page_spec_event, prepare_page_spec_tx,
};
