# w2v content capabilities in the conveyor UIs — Lean4 determination

Status: determination, 2026-12-07. Subject: a draft UML model and register under
`docs/architecture/w2v-ui/` for one UI-only unit — the six w2v content action families operable
from the Leptos web studio (`apps/web` `/studio` panes) and the Bevy walk-game destinations
(`crates/walk-game`). No action is added, no server file changes, and nothing is committed or
published beyond these files.

## Verdict

**Not required.** No clause in this repository attaches a Lean4 proof obligation to a UI unit, a
model or a draft diagram register, and no file in this set makes a formal claim the Lean corpus
models.

## The clauses relied on

- `docs/spec/lean/README.md` — a Lean certificate re-checks a statement about **recorded delivery
  facts** (a delivered slice, work package, delivery unit or programme release). It is explicitly
  not a proof of the running system or of the implementation.
- `crates/actions/src/development.rs` and the unit-proof gate — the delivery-unit certificate is
  policy-driven (`proof_policy`, advisory by default). Nothing makes it mandatory for a normal
  delivery; a project charter that sets `proof_policy.required=true` would owe one, and that is a
  unit-record question, not a code-proof obligation.
- `docs/SPEC_V2.md` — `lean4_prover` is an available tool "where a claim needs formal checking"
  during SOP conversion; it is discretionary. A §10.5 UI addition makes no such claim.
- `CLAUDE.md` — the prover's source of record is a separate public repository; this repository is
  an HTTP client only and holds no proof corpus for its web, game or API code.

## What the authored files claim

The UML model names components, reuse edges and two ordered runs: a studio pane invoke → job →
artefact read → render, and a walk destination palette/open → invoke → job → artefact read. Both
clients invoke existing actions and read existing job artefacts; the unit adds no algorithm and no
new invariable of the kind the Lean corpus covers. The orderings are design records, marked draft.

## Open record question

If the unit's charter is registered with `proof_policy.required=true`, the delivery-unit
certificate is owed at closure. That is recorded against the unit, not authored here.
