---
document_id: "01a2759d-2713-7202-96a4-cba712d6e371"
version: 1
title: "Definition of Done — M2 the merqi consolidation increment's target architecture"
project: "M2"
unit: "M2"
category: "definition-of-done"
published_at: "2026-12-14T17:48:40.552556+00:00"
---

# Definition of Done — M2 the merqi consolidation increment's target architecture

The acceptance-based closure test for project M2 (`01a260f9-567f-7bf9-a803-d62df315f434`),
plan `docs/plans/merqi/M0/briefs/M2-target-architecture.md`. Live status is `paused`; the
`closure_outputs` (`evidence`, `closure-review`) are not yet produced.

## Acceptance criteria

| Id | Criterion | Verify command |
|---|---|---|
| M2.1 | The architecture contract is live and fits the blueprint | `docs/plans/merqi/M2/architecture-design.md` contains contract version/approval, flows, aggregates, actions, modules, integrations, tools, licence gates, budget and input-only confirmation; empty fails |
| M2.2 | The required artefacts are typed and valid | `python3 -I scripts/ci/check-modelling-skills.py --plan docs/plans/merqi/M2-target-architecture.md --require-model` |
| M2.3 | Every capability screen reuses an existing destination | `docs/plans/merqi/M2/client-surface-map.md` has one row per screen naming an `apps/web` or walk destination; empty fails |
| M2.4 | The input-only dependency posture is confirmed | `docs/plans/merqi/M2/dependency-decisions.md` confirms each of the four repositories and any reopen decision; empty fails |
| M2.5 | A fresh agent validates the design before implementation | `docs/plans/merqi/M2/design-validation.md` records the verdict, evidence and owner decision; empty fails |

## Evidence at completion

- **M2.1 — evidenced.** Delivery contract `01a26100-44bd-70f7-bd43-3d1701600ed8` is `live`,
  approved 2026-12-10T17:29:03Z by the conveyor-approver seat (approval
  `01a26100-5124-79b6-92ca-b57568c73da5`).
- **M2.2 — partial.** Four artefact rows are approved v2 (stakeholder map 9 entries, drivers 16,
  requirements 15, solution concept 16) and the set document
  `01a26f72-4526-7471-9cbc-bc4944b823bb` is active (SHA-256 `a91cf0cd…37cee6`); three artefacts
  remain draft and no `check-modelling-skills` run is recorded.
- **M2.3 — not evidenced.** The draft client-surfaces diagram exists
  (`01a260ff-f65e-77ad-a04d-a9a341eeb1d9`) but the map file is absent.
- **M2.4 — partial.** Input-only is recorded in the artefact drivers and contract; the
  dependency-decisions file is absent.
- **M2.5 — not evidenced.** No fresh-agent verdict, no design validation file and no owner
  implementation decision.

## Repo gate

- **Determination — not run.** M2 is a design unit with no build code and no PR, so no
  `gate-affected.sh` run, compile verdict or test result exists at a merge head.
- The design pack under `docs/plans/merqi/M2/` is empty in this worktree; the documentation
  gate therefore cannot pass on the required files. `check-modelling-skills` was not executed.
- The record's own evidence is document-level (published set document, artefact statuses), not
  a repository gate.

## Merge and closure

- **Determination — not reached.** There is no M2 issue, PR, merge or deployment recorded in
  this delivery's evidence; the project row is `paused` at version 5, `measured_status`
  `proposed`, updated 2026-12-13.
- Closure requires every scenario above green, the evidence and closure-review outputs
  published, and the owner's implementation decision under D6. None of those conditions is met;
  no implementation unit may be claimed.
