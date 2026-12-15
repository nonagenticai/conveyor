//! The website authoring surface.
//!
//! `site.plan` folds a canonical snapshot into a deterministic plan; `site.publish` renders
//! that plan into exactly one branch and one pull request (adopted on retry, never merged);
//! `site.verify` fetches a live URL and asserts the markers the rendered page must carry.

pub mod plan;
pub mod publish;
pub mod verify;
