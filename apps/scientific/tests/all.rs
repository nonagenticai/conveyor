//! Merged integration-test binary: every direct tests/*.rs file is a module (issue #1893).

#[path = "contract.rs"]
mod contract;
#[path = "evidence_review_exports.rs"]
mod evidence_review_exports;
#[path = "evidence_review_parity.rs"]
mod evidence_review_parity;
#[path = "evidence_review_reviews.rs"]
mod evidence_review_reviews;
#[path = "evidence_review_schema.rs"]
mod evidence_review_schema;
#[path = "parity.rs"]
mod parity;
#[path = "tenant.rs"]
mod tenant;

#[path = "evidence_review_support/mod.rs"]
mod evidence_review_support;
#[path = "support/mod.rs"]
mod support;
