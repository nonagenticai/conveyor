---
document_id: "01a2757e-305e-774b-94cd-c4d6de9e788f"
version: 1
title: "Conformance baseline v6 — acceptance (2026-11-21)"
project: "_unassigned"
unit: "#526"
category: "decision"
published_at: "2026-12-14T17:04:36.629506+00:00"
---

# Conformance baseline v6 — acceptance (2026-11-21)

## Context

The merged instrument at `2a1ff31d` carries the #543 standards pipeline and the rework register,
the seven SAFe rules from U5a/U5b, and the U5a strict acceptance-header gate. A fresh read-only
snapshot of the live record was taken at `2a1ff31df668b8fc456dcac2640f29f44cafcf16`, generated
`2026-11-21T20:52:01.734068+00:00`, 131 published outputs, manifest sha256
`a3ca2620c69a086c7432b85731d1c17aad0b13e6331679af5a423c6dfec604be`.

The audit reports **214 gaps — 26 P0 / 164 P1 / 24 P2**, and the standards generator resolves
431 mandatory artefacts (176 evidenced, 125 partial, 130 absent) into **145 artefact findings —
22 P1 / 123 P2**. The merged register carries **353 packages — 29 P0 / 165 P1 / 159 P2**, 352
open and one suppressed.

The rise from v5's 182 entries is the true live record, not a new defect count: the merged
standard adds main's five rules (`cadence_absent`, `dependency_cycle`, `dependency_unknown_target`,
`dependency_untyped`, `wbs_absent`) and the seven SAFe rules (`pi_plan_missing`,
`pi_cadence_missing`, `pi_objectives_missing`, `demo_credit_missing`, `retro_lesson_missing`,
`wsjf_inputs_missing`, `backlog_refinement_missing`), and the live snapshot still carries 38
projects that have not been through the retrospective lifecycle. The v1 code ledger carries 106
findings — 17 P0 / 64 P1 / 25 P2, 11 resolved — and one P0, `v1-view-1`, is resolved by #530's
observed-window fallback.

## Decision

`conveyor-approver` accepts baseline v6 under the U5 delegation
`01a1ff1f-e4ba-72dc-9c1a-13049933cf14`, with `conveyor-e2e` as executor. Every entry carries the
`rework` disposition, the programme owner and an expiry of 2027-02-18. A batch that fixes an
entry deletes it; an entry is never re-dated. The baseline is a ratchet: strict refuses a new or
worsened P0/P1, an expired entry, an entry without an owner, and a header without its acceptance
and snapshot fields.

## Consequences

The strict audit is green against v6. The programme rework starts from these 214 gaps; the
tranche batches burn down the programme entries, and the code packages execute the 16 open P0
findings plus the P1 findings whose mechanism belongs to a built slice. The V2 acceptance
(#88 / T12) remains open and is recorded as an owned programme risk; this baseline does not claim
it.

## Evidence

- Snapshot `2a1ff31df668b8fc456dcac2640f29f44cafcf16`, generated
  `2026-11-21T20:52:01.734068+00:00`, manifest sha256
  `a3ca2620c69a086c7432b85731d1c17aad0b13e6331679af5a423c6dfec604be`, 131 published outputs.
- `docs/evidence/conformance-baseline.json` (version 6), every entry with an owner and an expiry.
- `docs/evidence/v1-conformance-findings.json` at the same SHA: 106 findings, 11 resolved,
  `verify-findings.py` green.
- The merged auditor self-test: the SAFe rules, the register, the strict header and owner
  refusals, and the rework check.
