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
//! The bundle itself is therefore a **set statement**. The release gate
//! ([`crate::pm::resolve_lean_proof`]) resolves each leaf digest against the stored certificate and
//! refuses a bundle with an `unproven`, missing, tampered or off-spec leaf, so a `proven` bundle
//! cannot launder an unproven leaf. A reader can still re-run `proofs.reverify` for each leaf; the
//! bundle is not itself a verdict about its leaves.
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
/// and #1244 spec edits, and again at the #1169 merge (§4.7/§10.3, the U4 data layer), and at
/// the #1595 lane merge (the SAFe 6.0 pin: §8.2 rewritten to the tranche-as-ART model, §8.6,
/// D79), and at the studio lane (§10.5, the Content studio destination and its nav group), and at
/// the #1694 read-model change (§5.8: the ordered step structure, outline substitution and the
/// stored-spec refusal code), and again for #1749 (M5V W1: the `studio` action family in §10.4),
/// and again at the M5V lane's 2026-12-10 merge with main (the lane's §10.4 studio family met
/// main's §10.5/decks and #1802 edits), and at the 2026-12-10 §10.6 correction (the adopted
/// Redis bus from V1 §5.6 replaces the "No Redis" contradiction), and at the #2099 amendment
/// (§15.2 questions #6/#14/#15/#16/#18/#20/#21 decided and D61–D63 accepted). The Lean
/// model (`DeliveryModel.lean`) is unchanged,
/// so this is a spec re-pin, not a model edit: certificates stored under the previous digest
/// remain valid against the model they were proven on and are never re-rendered. Re-pinned at
/// #2418, whose §10.4 studio row lists the three per-clip operations; merged with main's
/// #2099 amendment, #2423 and #2359: the model is unchanged, so this is a spec re-pin, not a
/// model edit. §5.8's acceptance-route table (#2512) re-pins it over the merged main; the
/// model is still unchanged, so this remains a spec re-pin. Re-pinned at #2650 for the owner's
/// scope statement rescued verbatim into the document's title area; the model is unchanged,
/// so this is a spec re-pin, not a model edit. Re-pinned at #2691 for the owner amendment of
/// 2026-12-15 to §5.8 (the bound agent step's recorded scenario keys in the automatic
/// `card_done` derivation, classified `asserted`; withdrawn by the owner ruling of 2026-12-30 at
/// #4591, which re-pins it again). Re-pinned at #2718, whose §11.3 step 3
/// aligns the schema-refusal sentence with AS-25 svc-25.2 (no `tool_call` row); the merged
/// model is unchanged, so this remains a spec re-pin, not a model edit. Re-pinned over the
/// #2787 C2 registration and at #2826 for the consolidated coding surface: the §10.4 and
/// §11.10 tool tables name the coding fleet's full action set (`coding_jobs.*`,
/// `coding_workspaces.*`, `coding_github.call`); the model is unchanged, so this is a spec
/// re-pin, not a model edit. Re-pinned again for #2826 mirror slice 2: §6.4 and §11.3 name
/// the Java/CSharp profiles, `coverage`/`list_tests`/`race` options,
/// `parity_schema`/`parity_behaviour`, the `graph`/`diagram`/`architecture`/`traceability`/
/// `impact` batch kinds, the five workspace intelligence routes and `coding_capabilities.get`;
/// the model is unchanged, so this is a spec re-pin, not a model edit. Re-pinned for #3031:
/// §11.3 now names the coding service's `input.analyze` contract (`duplication`, `scope`,
/// `granularity`, block thresholds, `coding.duplication/4`) and the analyze worker flags; the
/// model is unchanged, so this is a spec re-pin, not a model edit. Re-pinned for the memory-defects
/// lane: §7.7 now states the prompt character ceiling (`prompt.budget_chars`, `PromptOverBudget`),
/// the seeded draft `agent@2` with its 60,000-character ceiling, and the manifest decision/budget
/// vocabulary; the model is unchanged, so this is a spec re-pin, not a model edit. Re-pinned again
/// for #3050: §11.3 now names the `coding.duplication/5` report and artifact semantics (gate
/// verdict and metrics, coverage partition, sampling, cluster flags, artifact manifest) and the
/// `coding_jobs.artifacts` read action. Re-pinned again for #3061: §11.3 now names the
/// `coding.duplication/6` exhaustive profile (mode/budget/cursor, discovery/delivery),
/// `documents.store_artifact` verified evidence storage and the `coding_jobs.artifacts` tool
/// summary; and re-pinned for the conversation-surface lane: §6.9 the conversation surface and
/// the canvas, the §10.5 canvas and chat rail row and shell rules, and §15.1 D88–D99; the model
/// is unchanged, so this is a spec re-pin, not a model edit. Re-pinned again for #3188 and
/// #3179: §10.5 now declares Execution and the development surfaces (Repository connect,
/// Development project, Issue backlog); and for the prompt-management follow-up lane: §7.7 now
/// states the manifest anchor kinds (`run`, `conversation_turn`, `eval_run`, `prompt_audit`) and
/// eval slot attribution (migration 0238), the `inference_call.prompt_ref` pin-shape CHECK
/// (migration 0237), the one compiler's callers and the closed manifest decision/budget
/// vocabulary; and for the deep-duplication workflow lane: §11.3 now names the `redundancy`
/// batch kind and its `coding.redundancy/1` structural-candidate document, and the
/// `code_duplication_analysis` process's redundancy dispatch; re-pinned after the 2026-12-24
/// merges of origin/main into the architecture-buildout lane: the merged SPEC_V2 text carries
/// both the lane's AP-01…AP-33 projection and main's prompt-knowledge parts, preparation stage
/// and closed prompt improvement loop (§7.7/§9.4, ADR 0041, #3471) plus #3508's FR retirement
/// wording. Re-pinned again for #4146 (the five lineage-migration branches batched): §5.8 and
/// §9.1 now state the 2026-12-27 work-package PR lineage (ADR 0043) beside the legacy unit
/// protocol. Re-pinned again for #4626: the same two sections now state that a project is one PR
/// (ADR 0044, owner decision 2026-12-31). Re-pinned once more when #4591/#4596 merged that text
/// with its own §5.8 paragraph. The model is unchanged, so this is a spec re-pin, not a model edit.
pub const SPEC_V2_SHA256: &str = "81df8184e35fc52e173b9e4c9cd124b62782fbb563e9b2470991d963027882e5";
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

/// The leaves a programme bundle's facts name, fail-closed on a malformed document.
///
/// The release gate must read the same leaf pairs [`facts`] wrote, so the shape lives beside it
/// rather than being re-interpreted in the gate. A bundle whose facts are not a programme document,
/// whose `leaves` is not an array of `[slice, digest]` pairs, or which names no leaf is refused
/// rather than silently treated as a bundle with nothing to check.
pub fn leaf_pairs(facts: &Value) -> Result<Vec<Leaf>, String> {
    if facts.get("kind").and_then(Value::as_str) != Some("programme") {
        return Err(format!(
            "kind is {:?}, not \"programme\"",
            facts.get("kind").and_then(Value::as_str)
        ));
    }
    let Some(leaves) = facts.get("leaves").and_then(Value::as_array) else {
        return Err("leaves is not an array".to_owned());
    };
    if leaves.is_empty() {
        return Err("leaves names no leaf".to_owned());
    }
    let mut pairs = Vec::with_capacity(leaves.len());
    for (index, leaf) in leaves.iter().enumerate() {
        let Some(pair) = leaf.as_array().filter(|pair| pair.len() == 2) else {
            return Err(format!("leaf {index} is not a [slice, digest] pair"));
        };
        let (Some(slice), Some(digest)) = (pair[0].as_str(), pair[1].as_str()) else {
            return Err(format!("leaf {index} does not name two strings"));
        };
        if slice.is_empty() || digest.is_empty() {
            return Err(format!("leaf {index} has an empty slice or digest"));
        }
        pairs.push(Leaf::new(slice, digest));
    }
    Ok(pairs)
}
