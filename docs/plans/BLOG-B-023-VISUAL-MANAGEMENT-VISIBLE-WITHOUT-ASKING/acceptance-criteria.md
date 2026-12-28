---
document: BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING/acceptance-criteria
version: 1
status: draft
project: BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING
category: acceptance-criteria
artifact_kind: acceptance-criteria
phase: g
plateau: hld
---

# Blog article: visual-management-visible-without-asking — Acceptance criteria

The A3 plan declares one scenario for this project. Its wording comes from
`docs/plans/architecture/owner-decisions-2026-12-27.md` §4.

```gherkin
Feature: the projects registered by the 2026-12-27 owner decisions carry acceptance scenarios

  @verify=BLOG-B-023.1
  Scenario: the BLOG-B-023 snapshot row is registered as a C-10 project
    Given the owner decision DEC-PROBES of 2026-12-27
    When the A3 plan is read
    Then BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING is a traced project in tranche 0 under C-10
```

Verify: `bash scripts/ci/tests/blog_b023_acceptance_proof.sh BLOG-B-023.1`

## What "traced" means in the check

- the plan has exactly one project row, in tranche 0, under C-10, with requirement RQ-13;
- `DEC-PROBES` is `decided` and the snapshot row is `registered-as-project`;
- tranche 0, and no other tranche, lists the project;
- the 2 phases, 2 work packages and 1 deliverable agree with the project row;
- the scenario inventory names the owner-decision source;
- the A2 trace matrix lists the project under C-10 and RQ-13.

## Gate checks

The manifest gates on 11 checks: project, baseline, contract, review, waivers, WSJF, demo credits,
product findings, artefact standard, rework and scope coverage. The scenario alone does not close
the project.

The PI cadence check used by other projects is left out. The live project row has no tranche, and
the verifier stops without a receipt when that check meets such a row. The missing cadence is an
open gate in `closure-review.md`.

## Not covered

Certification, publication and retrieval of the article have no scenario. Adding one changes the
A3 plan's scenario inventory, which needs a scope decision outside this delivery.
