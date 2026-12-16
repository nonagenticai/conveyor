//! The website authoring surface.
//!
//! `site.plan` folds a canonical snapshot into a deterministic plan; `site.publish` renders
//! that plan into exactly one branch and one pull request (adopted on retry, never merged);
//! `site.verify` fetches a live URL and asserts the markers the rendered page must carry.

pub mod plan;
pub mod publish;
pub mod verify;

// W1 (conveyor#2652): the page spec, the site inventory and the publish seam into the shared
// website harness. Declared here so the page-spec family shares the `site` module path with
// the snapshot authoring tools.
pub mod page_spec;

pub(crate) use page_spec::{
    PAGE_SPEC_DRAFTED, PAGE_SPEC_UPDATED, emit_page_spec_event, prepare_page_spec_tx,
};
