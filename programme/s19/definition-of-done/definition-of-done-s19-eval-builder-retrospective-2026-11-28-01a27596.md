---
document_id: "01a27596-4037-717d-a310-ae303de3d13a"
version: 1
title: "Definition of Done — S19 Eval Builder (retrospective, 2026-11-28)"
project: "S19"
unit: ""
category: "definition-of-done"
published_at: "2026-12-14T17:40:07.637594+00:00"
---

# Definition of Done — S19 Eval Builder (retrospective, 2026-11-28)

## Acceptance criteria

The twelve scenarios of the acceptance-criteria document are the done condition: the ten tables under forced RLS with 0026 in the ledger; the second pending sign-off refused by the partial unique index; no run without both sign-offs and an edit voiding a stale one; the answer key absent from the subject input; the held-out wall enforced by access; a failed attempt unable to occupy its slot; cost derived with a negative column count; the oracle and null controls plus the judge's three negatives; the variant, grade and label invariants; no machine-reachable sign-off or answer-key action; the served surface matching the lock; and fmt, clippy and the suite green.

## Evidence at completion

Each criterion carries an artefact, not a promise: the ledger query for 0026, the index's own refusal test, the sign-off gate suite, `subject_input_carries_no_expected_bytes`, `an_agent_reads_the_instrument_but_never_the_held_out_half`, the slot suite, the negative cost-column count, the controls suite, the constraints suite, the registry test `no_eval_signoff_or_answer_key_action_is_machine_reachable`, the `--print-openapi --check-lock` result and the gate log. The evidence is attached to the delivery PR and re-read at the manifest's receipt; a step GitHub does not carry is the release manager's, and it is never invented.

## Repo gate

The repository's local gate is deliberately sub-second: the hooks run `cargo fmt --all -- --check`, `cargo metadata --locked` and actionlint on changed workflows. A compiling `cargo` command is denied on local hardware by the owner direction of 2026-11-20, so the compile and lint verdict comes from the GitHub-hosted `preflight.yml`, and the PR's CI is the final gate. One bounded check, never a watch loop; the plan's `rbuild` lines are the historical record of how the slice was gated before that direction.

## Merge and closure

One issue, one branch and exactly one PR per unit, opened non-draft only when the local gate is green and the PR body carries `Closes #<n>`; slices are commits on that branch and never a second PR. The merge queue is the last CI run, and a merge is not shipped until the deployed state is probed. S19's own closure is not this pack's decision: the project stays active and its closure would need the product gate green, the manifest receipt and an approver other than the author, which is why this pack carries no closure keys.

## Links

- The delivery-item standard: `docs/SPEC_V2.md` §5.8 (D69) and `docs/plans/07-BDD-DELIVERY.md`.
- The project's units in the issue registry:
  - #13 — S19 — one ledger-derived accounting model and the Tier-3 auditor
  - #31 — S19: the Tier-3 per-case LLM auditor
  - #952 — programme: tranche 8 — S06d, S13, S19 packs, readiness and S13's workflow catalogue
- This document's published page: `docs/design/docs/output-01a22940-820a-777e-85c5-e0a3f44ad760.html`.
