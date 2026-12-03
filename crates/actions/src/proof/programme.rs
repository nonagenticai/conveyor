#![forbid(unsafe_code)]
//! Programme certificates — the release bundle, `docs/SPEC_V2.md` §12.
//!
//! A release is not "every slice is done" said by a person; it is a set of leaf certificates, one
//! per built slice, and a bundle that names exactly the expected set. The bundle is what the
//! release gate carries as `lean_proof` evidence.
//!
//! What the Lean side proves (`checkProgramme` in `DeliveryModel.lean`):
//!
//! * the leaves' **slice names** are exactly the expected set — none missing, none extra;
//! * each leaf names a distinct **certificate digest**, so one certificate cannot stand in for two
//!   slices.
//!
//! What it does not prove: that a leaf's digest names a certificate that is `proven`. That is the
//! store's own check (a certificate's verdict is fixed at write time and its digest covers it), and
//! a reader who wants it re-runs `proofs.reverify` for each leaf. The bundle is a set statement, and
//! pretending otherwise would be the exact kind of over-claim this corpus exists to avoid.
//!
//! The expected set is an **input**, named by the caller and recorded in the evidence document. It
//! is never re-derived at prove time: a slice becoming built is a new certificate and a new bundle,
//! never an edit of an old one.

use serde_json::{Value, json};

use super::render;

/// `sha256(docs/SPEC_V2.md)` — the specification every programme certificate answers.
///
/// Pinned so a certificate says which spec it was proven against; the test
/// `the_pinned_spec_digest_matches_the_spec` is what keeps it true.
///
/// Drift record: re-pinned for D68 (the Gemba Walk host and its own keycloak client,
/// CR-WALK-001 / ADR 0024), again at the #526 merge, where the lane's SPEC V2 edits and
/// D68's met in `docs/SPEC_V2.md`, again for D69 (§5.8, the delivery-item standard), again
/// for T20 (§4.7 and D70–D76, owner 2026-11-30), again for the 2026-11-30 owner direction
/// on §5.8 (the run/attempt binding and the public artefact record), again for D77 (the
/// sole-holder waiver, owner 2026-12-01), again for the walk-coverage build output (#1196),
/// again for D78 (the owner's 2026-12-02 core mechanics), and again for #1233 (§5.8, the pull
/// request carries the four delivery artefacts, owner 2026-12-02), and again at the #1244
/// merge (the work-package spec artefact and `run.work_package_spec_version`), and again at
/// the #1237 merge, where this lane's §5.8 public-record edit met main's walk-coverage, D78
/// and #1244 spec edits, and again at the #1169 merge (§4.7/§10.3, the U4 data layer). The Lean
/// model (`DeliveryModel.lean`) is unchanged,
/// so this is a spec re-pin, not a model edit: certificates stored under the previous digest
/// remain valid against the model they were proven on and are never re-rendered.
pub const SPEC_V2_SHA256: &str = "9bd6c8d6bb2bc36a21381dc79322c59ed57a72d3328b1b25d2962867f293df9c";

/// The slices the programme is delivered as, per `docs/SPEC_V2.md` §12.
///
/// Every slice in the table except the ones not yet built: `T18` (the real V2 UI), which is
/// `proposed`, and `T20` (org charts), which is approved but whose U1–U6 are not started. An
/// unbuilt slice has no route and no certificate, so including it would make the bundle untrue.
pub const V2_SLICES: [&str; 20] = [
    "T0", "T1", "T2", "T3", "T4", "T5", "T6", "T7", "T8", "T9", "T10", "T11", "T12", "T13", "T14",
    "T15", "T16", "T17", "T19", "T19F",
];

/// One leaf: a built slice and the digest of the certificate that proves it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Leaf {
    /// The slice's name, as §12 spells it (`T0`, `T19F`).
    pub slice: String,
    /// `certificate_sha256` of that slice's certificate.
    pub certificate_sha256: String,
}

impl Leaf {
    /// A leaf from anything string-shaped.
    pub fn new(slice: impl Into<String>, certificate_sha256: impl Into<String>) -> Self {
        Self {
            slice: slice.into(),
            certificate_sha256: certificate_sha256.into(),
        }
    }
}

/// The expected set: every slice the programme is delivered as.
pub fn expected() -> Vec<String> {
    V2_SLICES.iter().map(|slice| (*slice).to_owned()).collect()
}

/// The programme facts: the pinned spec, the expected set and the leaves.
///
/// `expected` is passed in rather than read from [`V2_SLICES`] so a caller that bundles a named
/// subset (one tranche, one release train) says so explicitly, and the facts record what was
/// actually proven instead of what the constant happens to say today.
pub fn facts(expected: &[String], leaves: &[Leaf]) -> Value {
    let leaves: Vec<Value> = leaves
        .iter()
        .map(|leaf| json!([leaf.slice, leaf.certificate_sha256]))
        .collect();
    json!({
        "kind": "programme",
        "spec_sha256": SPEC_V2_SHA256,
        "model_sha256": render::model_sha256(),
        "expected": expected,
        "leaves": leaves,
    })
}
