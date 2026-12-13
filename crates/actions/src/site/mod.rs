//! The website authoring surface.
//!
//! `site.plan` is the first action in conveyor becoming the authoring path for the three
//! sites: it folds a canonical snapshot into a deterministic plan that a later
//! `site.publish` renders without re-deriving order or target paths.

pub mod plan;
