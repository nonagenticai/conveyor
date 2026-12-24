---
document_id: "01a2757e-5468-751c-94b7-4eb956c70b4f"
version: 1
title: "Tranche review — tranche 2 (2026-11-21)"
project: "P0"
unit: "tranche-2"
category: "tranche-review"
published_at: "2026-12-14T17:04:42.301447+00:00"
---

# Tranche review — tranche 2 (2026-11-21)

## Evidence

The two projects were taken through the retrospective lifecycle in this tranche and both carry a
complete record: charter, Statement of Architecture Work, the seven Phase A–D artefacts, a
board-approved delivery contract, a scope baseline, a Phase-G review, the two expected outputs and
a closure review. The PI plan and PI objectives for `tranche-2` are published.

The acceptance manifests are **not green**. Run at the 23:17Z snapshot
(`7ff27efd65146630e62d9c235458be789fb68c14`):

| project | verdict | failing checks |
|---|---|---|
| S03 | red, 5 | `S03-contract` (P0) the live contract lacks an approval or a distinct requester/approver; `S03-review` (P0) the review's `delegation_ref` is missing or does not resolve to a published output; `S03-closure-gate` (P0) no approved closure gate; `S03-demo-credits` (P0) no accepted deliverable to demo; `S03-lessons` (P1) no tranche-2 retro lesson |
| T2 | red, 4 | `T2-contract` (P0) same; `T2-review` (P0) same; `T2-demo-credits` (P0) one accepted deliverable has no demo credit with evidence; `T2-lessons` (P1) no tranche-2 retro lesson |

Both projects are **active**, not closed. The product refuses `projects.close` while the Phase-G
review is `non_conformant` and no active waiver covers it, and neither review has one.

The tranche's audit produced six admitted findings, every evidence quote verified line by line
against the tree at `7fa223b6`: `v1-t2-1` (P0) and `v1-s03-1` (P1) are now fixed and resolved
(`920a1dcb` with `documents_compose_gate` 4/4; `beaa0404` with `claim_race` 32 distinct principals).
`v1-t2-3`, `v1-t2-6` (P1) and `v1-t2-5`, `v1-s03-2` (P2) remain open and owned.

## Benefit status

All six benefit profiles are `unmeasured`: the programme has no transition row, so no benefit can
be reported as on track. Tranche 2 contributes no measured benefit; it contributes the evidence base
the later measurements need.

## Risk and issue register

- **The programme cannot close a non-conformant project with a human signature.** A waiver needs an
  accepting owner who is neither the contract's requester (`conveyor-e2e`) nor the reviewer
  (`conveyor-approver`). The only third identity in the tenant is a test principal. That is a
  governance gap, not a bug, and it blocks every retrospective closure whose review is honest about
  its residuals.
- **The branch is two migrations ahead of production** (`0062_release_layers`,
  `0063_tool_verify`; live at `0061`), so the branch binary cannot snapshot the live primary. This
  tranche's lifecycle ran against a snapshot built in-pod by the deployed engine.
- **Five open P0 code findings** programme-wide (`s06-2`, `s12-1`, `s14-1`, `s15-1`, `s16-1`), each
  blocked on an environment or evidence not on this box.
- Two P1 findings owned by T2 (`v1-t2-3`, `v1-t2-6`) and two P2 corrections remain open.

## Decision

**Pause.** The tranche's exit criterion — every project meets its acceptance with published
evidence — is not met: both manifests are red, and the two closures are refused by the product's own
gate. Continuing to tranche 3 while tranche 2's projects sit open would be the pacing violation the
programme exists to prevent.

Conditions to resume: (1) the four P0 manifest failures per project are fixed and the manifests
re-run green; (2) the two projects close, which requires either a Phase-G review at a conformant
level or a waiver signed by a real accepting owner; (3) tranche 2's retro records one lesson per
finding. Authorising tranche 3 before then would be a fabricated `continue`.

## Correction (recorded later the same day, 2026-11-21)

Two statements above were true when this review was recorded and are no longer true at the branch
head. They are corrected here rather than rewritten in place.

- `v1-t2-3` (a refinement publish is not a gated policy change) is **resolved** at `fcb96fa9`
  (`decision_ladder` 10/10, `parity` 7/7, served-spec lock regenerated and `--check-lock` green).
- `v1-t2-6` (a human decision cites any approved approval) is **resolved** at `1167127d`
  (`ladder_human_gate` 10/10; the decision now cites its own gate and project).
- `v1-s12-1`, listed in the programme risk register as open, is **resolved** at `8f1e5770` — the five
  three-state Playwright tests passed locally against a built bundle; the PR's web CI re-runs them,
  so treat it as pending CI rather than open.

The decision does not change. It rests on two facts that are unaffected: both tranche-2 manifests
are red at the recorded snapshot, and the product refuses to close a project whose Phase-G review is
non-conformant without an accepting owner. `v1-t2-5` and `v1-s03-2` (P2) remain open. Open P0
findings programme-wide at this head are `s06-2`, `s14-1`, `s15-1` and `s16-1`.

## Correction 2 — the snapshot those verdicts were taken against (same day)

The manifest verdicts above were produced by the branch's `verify-project.py` against a snapshot
built by the **deployed** engine. That projection is older than the branch's: it does not select
`architecture_contract.requested_by`, it does not carry `document.published_at`, and it returned no
demo-credit rows at all. Three of the reported failures are therefore artefacts of the snapshot, not
of the live record:

- **contract** — the live row carries `approval_id`, `requested_by` (`conveyor-e2e`) and
  `approved_by` (`conveyor-approver`), distinct.
- **review** — the live review carries its `delegation_ref` and the delegation guard accepted it at
  write time.
- **demo credit** — `cadences.credit_demo` succeeded for T2's deliverable with its read-back matched.

What remains real: S03 has not yet run its closure (no closure gate, no WBS row, no demo credit, no
retro lesson), and T2's Phase-G review level is `non_conformant`, which the product refuses to close
without an accepting owner. The pause decision stands on those two facts. The branch's snapshot
projection does select all three fields; it cannot be built against the live `0061` schema, which is
the same drift recorded above — so the acceptance evidence for this tranche can only be reproduced
after the lane's migrations are applied.
