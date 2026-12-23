//! R15-A of the research capability (`docs/plans/research-capability/README.md` §4.1 principle
//! 6; PLAN.md § R15-A; tracking issue #3423): content-rights predicates over the `rights`
//! snapshots recorded on `research_source` and `research_evidence`.
//!
//! A rights snapshot is a JSON object such as
//! `{"default_display":"restricted","store":true,"process":true,"export":false,
//! "redistribute":false}`. The kernel refuses only on an **explicit** denial — a boolean set to
//! `false`, or the `restricted` display class — so a snapshot that does not name a field does
//! not deny it:
//!
//! * `store_allowed` / `process_allowed` — `store` / `process` is not explicitly `false`;
//! * `display_allowed` — `display` is not explicitly `false` (the gated tenant read API: a
//!   caller holding `research:read` may read a `restricted`-class record, it carries its
//!   rights snapshot);
//! * `export_allowed` — `display` and `export` are not explicitly `false` and the display class
//!   is not `restricted`: an export bundle (and a published artifact's rendering) leaves the
//!   gated read API, so restricted display material is refused there.
//!
//! The enforcement points are `research.evidence_get` / `research.source_get` (typed
//! `409 rights_denied` on an explicit `display: false`), `research.output_compile` (same, over
//! every evidence row the output snapshot references) and `research.output_export` (typed
//! `409 rights_denied` when any referenced evidence row's snapshot refuses export).

use serde_json::Value;

fn display_class(rights: &Value) -> Option<&str> {
    rights
        .get("default_display")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|class| !class.is_empty())
}

fn explicit_denied(rights: &Value, key: &str) -> bool {
    rights.get(key).and_then(Value::as_bool) == Some(false)
}

/// Whether the snapshot permits storing the content (`store` is not explicitly `false`).
pub fn store_allowed(rights: &Value) -> bool {
    !explicit_denied(rights, "store")
}

/// Whether the snapshot permits processing the content (`process` is not explicitly `false`).
pub fn process_allowed(rights: &Value) -> bool {
    !explicit_denied(rights, "process")
}

/// Whether the snapshot permits display inside the gated tenant read API: refused only on an
/// explicit `display: false`. The `restricted` display class stays readable by a caller holding
/// `research:read` and is refused on the un-gated export surface ([`export_allowed`]).
pub fn display_allowed(rights: &Value) -> bool {
    !explicit_denied(rights, "display")
}

/// Whether the snapshot permits an export bundle that leaves the gated read API: refused on an
/// explicit `display: false` or `export: false`, or the `restricted` display class.
pub fn export_allowed(rights: &Value) -> bool {
    display_allowed(rights)
        && !explicit_denied(rights, "export")
        && display_class(rights) != Some("restricted")
}

/// Whether the snapshot permits using the content as an analysis input: `process` is not
/// explicitly `false` and the content may be stored.
pub fn analysis_input_allowed(rights: &Value) -> bool {
    process_allowed(rights) && store_allowed(rights)
}
