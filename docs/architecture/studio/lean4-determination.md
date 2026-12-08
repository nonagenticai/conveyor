# Content studio — Lean4 determination

Status: determination, 2026-12-07. Subject: the "Content studio" unit (`/studio` + `/studio/:tool`
panes over existing actions; two tenant-scoped `GET /api/jobs/{job_id}/artefacts[/{name}]` read
routes; a store read). No commit or publish beyond this file.

## Verdict

**Not required.** No clause in this repository attaches a Lean4 proof obligation to a UI or
route unit, and no changed file makes a formal claim the Lean corpus models.

## The clauses relied on

- `docs/spec/lean/README.md` — a Lean certificate re-checks a statement about **recorded delivery
  facts** (a delivered slice, work package, delivery unit or programme release). It is explicitly
  not a proof of the running system or of the implementation ("refinement … is a different
  tool's job").
- `crates/actions/src/development.rs` and the unit-proof gate — the delivery-unit certificate is
  policy-driven (`proof_policy`, advisory by default). Nothing makes it mandatory for a normal
  delivery; a project charter that sets `proof_policy.required=true` would owe one, and that is a
  unit-record question, not a code-proof obligation.
- `docs/SPEC_V2.md` — `lean4_prover` is an available tool "where a claim needs formal checking"
  during SOP conversion; it is discretionary.
- `CLAUDE.md` — the prover's source of record is a separate public repository; this repository is
  an HTTP client only and holds no proof corpus for its web or API code.

## What the changed code actually claims

The Studio and its read routes claim behavioural invariants — tenant scoping on every store read,
"a foreign tenant reads no bytes", "the storage key is never published", no fixture row, a refusal
shown verbatim — and each is enforced by a test (`crates/api/tests/job_routes.rs`, the pane and
route tests). None is a mathematical or algorithmic claim of the kind the Lean corpus covers.

## Open record question

If the unit's charter is registered with `proof_policy.required=true`, the delivery-unit
certificate is owed at closure. That is recorded against the unit, not authored here.
