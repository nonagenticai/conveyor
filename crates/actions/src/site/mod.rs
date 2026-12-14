#![forbid(unsafe_code)]
//! The website authoring surface (#2377 U3).
//!
//! `site.plan` folds a canonical snapshot into a deterministic plan; `site.publish` renders that
//! plan into one pull request (the merge stays human); `site.verify` reads the published files
//! back from GitHub and refuses when a page is missing the plan marker.

pub mod plan;
pub mod publish;
pub mod verify;
