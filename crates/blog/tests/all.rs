//! Merged integration-test binary: every direct tests/*.rs file is a module (issue #1893).

#[path = "acceptance.rs"]
mod acceptance;
#[path = "b023_fidelity_coverage.rs"]
mod b023_fidelity_coverage;
#[path = "b023_integrity.rs"]
mod b023_integrity;
#[path = "b023_pilot_defects.rs"]
mod b023_pilot_defects;
#[path = "b023_review_contract.rs"]
mod b023_review_contract;
#[path = "b023_review_run.rs"]
mod b023_review_run;
#[path = "b023_source_citation.rs"]
mod b023_source_citation;
#[path = "checker_parity.rs"]
mod checker_parity;
#[path = "claim_marker.rs"]
mod claim_marker;
#[path = "context.rs"]
mod context;
#[path = "contract.rs"]
mod contract;
#[path = "differential.rs"]
mod differential;
#[path = "figure.rs"]
mod figure;
#[path = "furniture.rs"]
mod furniture;
#[path = "manifest.rs"]
mod manifest;
#[path = "merge.rs"]
mod merge;
#[path = "model_output.rs"]
mod model_output;
#[path = "og_card.rs"]
mod og_card;
#[path = "parity.rs"]
mod parity;
#[path = "render.rs"]
mod render;
#[path = "slice.rs"]
mod slice;
#[path = "slug.rs"]
mod slug;
#[path = "source_attribution.rs"]
mod source_attribution;
#[path = "validate.rs"]
mod validate;
#[path = "vocabulary.rs"]
mod vocabulary;

#[path = "common/mod.rs"]
mod common;
