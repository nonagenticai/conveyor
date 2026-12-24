---
document_id: "01a2759d-6bc7-74a5-9094-5de27c831ac2"
version: 1
title: "Definition of done — BLOG-PROGRAMME the conveyor-native blog programme"
project: "BLOG-PROGRAMME"
unit: "BLOG-PROGRAMME"
category: "definition-of-done"
published_at: "2026-12-14T17:48:56.288029+00:00"
---

# Definition of done — BLOG-PROGRAMME the conveyor-native blog programme

## Acceptance criteria

Done means every scenario in the unit's plan is green: the `@verify` ids for that plan
(B01.1–B01.7, B02.1–B02.6, B03.1–B03.8, B04.1–B04.7 or the R-plan ids), each proved by its `Verify:`
line. The plan-set gate `python3 -I scripts/ci/check-blog-plans.py --plan B0N` must pass, and any
action change must pass `bash scripts/ci/gate-affected.sh`. A unit that changes a shared surface
also carries the relevant preflight and PR CI verdict.

## Evidence at completion

Evidence is the command output and the record it produces, not a narrative: the plan-set gate exit,
the gate-affected result, the named nextest test results (through `cargo-guard.py` for interactive
work), the dossier `document_id` and `sha256`, the review verdict row, and the publish/verify
result for B07. The live project record must show the unit's cards and WBS evidence; today no WBS
node carries evidence, so the DoD evidence step is unfulfilled.

## Repo gate

The repository gate is the local pre-PR check `bash scripts/ci/gate-affected.sh` plus the
repository's GitHub-hosted preflight for the compile verdict; the PR's full CI is the final gate and
the merge is the second. The lane contract applies: one issue, one branch, one PR, no draft PR and
no push to probe CI. A unit that cannot show a green gate is not done regardless of the code.

## Merge and closure

Closure requires the PR merged with `Closes #<n>`, the acceptance command green at the merged SHA,
and the `BLOG-PROGRAMME` record advanced with the unit's evidence. The project is currently `draft`
with no acceptance result and no baseline, so the DoD is **defined but not met**; the determination
is that closure has not been reached for any unit of this programme.
