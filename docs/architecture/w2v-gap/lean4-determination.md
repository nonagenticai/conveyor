# w2v gap units (U1–U6) — Lean4 determination

Status: determination, 2026-12-07. Subject: a model-and-process register under
`docs/architecture/w2v-gap/` for six unowned w2v→conveyor units. No code, no commit, no publish.

## Verdict

**Not required.** No clause attaches a Lean4 proof obligation to a gap plan, a UML model or a draft
BPMN, and no file in this set makes a formal claim the Lean corpus models.

## The clauses relied on

- `docs/spec/lean/README.md` — a Lean certificate re-checks a statement about **recorded delivery
  facts** (a delivered slice, work package, delivery unit or programme release), not about a plan
  or a model.
- `crates/actions/src/development.rs` and the unit-proof gate — the delivery-unit certificate is
  policy-driven (`proof_policy`, advisory by default). Nothing makes it mandatory for this register;
  a project charter that sets `proof_policy.required=true` would owe one at that unit's closure.
- `docs/SPEC_V2.md` — `lean4_prover` is available "where a claim needs formal checking" during SOP
  conversion; it is discretionary.
- `CLAUDE.md` — the prover's source of record is a separate public repository; this repository is an
  HTTP client and holds no proof corpus for this documentation set.

## What the authored files claim

The UML model names components, reuse edges and ordered messages; the BPMN names a human review
lifecycle. Both are design records marked draft. Neither is a mathematical or algorithmic claim of
the kind the Lean corpus covers.
