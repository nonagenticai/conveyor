//! Approval metadata is published by reviewed field (#4720).
//!
//! This commit holds the places the rule is applied and the scenarios that ask for it. The rule
//! itself follows, so the scenarios are seen to fail without it.

use serde_json::Value;

pub(crate) fn publish_reviewed_meta(_rows: &mut Value) {}

pub(crate) fn publish_reviewed_via(_rows: &mut Value) {}

pub(crate) fn publish_reviewed_evidence(_rows: &mut Value) {}

pub(crate) fn publish_reviewed_dod(_rows: &mut Value, _scenarios: &Value) {}
