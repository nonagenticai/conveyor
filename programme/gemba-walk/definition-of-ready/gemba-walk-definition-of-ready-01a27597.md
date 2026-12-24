---
document_id: "01a27597-78df-72e4-ad6f-c2adbfc4f59e"
version: 1
title: "GEMBA-WALK — Definition of ready"
project: "GEMBA-WALK"
unit: ""
category: "definition-of-ready"
published_at: "2026-12-14T17:41:33.752875+00:00"
---

# GEMBA-WALK — Definition of ready

## Independent

A unit is independent when it can land without another unit's files: its part of the tree is
disjoint, it carries no open `blocked-by`, and its acceptance runs against `origin/main` at its own
baseline. The five build issues were file-disjoint by construction (the parent created the route
files as empty row lists); #1062 is the only writer of its content file and the mandatory documents;
U13 and U14 own disjoint destination and spec sets.

## Negotiable

The outcome is fixed; the wording, section detail and implementation choices are settled at delivery
against the named sources. A negotiable unit names its sources (plan, ADRs, census, live record) so
the session does not re-derive the design. A change to the outcome is a change request, not a
negotiation.

## Valuable

The `so that` names a benefit or a named gap: the close is unblocked (the live 409 on the missing
categories), a screen whose writes the principal holds is reachable, a duplicated pair becomes one
module, the mock's game layer is live over real rows. A unit with no named benefit is not ready.

## Estimable

The baseline and every file are named; the work is counted in files, commands and live writes, not
in prose. #1062 is fourteen documents, one content file, one preflight mode and the live publish
pass. U16–U18 are one module family and its specs each. An estimate that cannot name its files is
not ready.

## Small

One issue, one branch, one PR. A unit that needs more than one PR is split before the claim, never
during it. The document set is one PR; each game-layer flow is one PR; the truth pass is one PR. A
unit that grows a second destination family is split.

## Testable

Every scenario carries an `@verify` id and a `Verify:` command, and the DoD table has one row per
id. The command is runnable offline where possible (the census, the content check, `node --test`,
`tsc`, Playwright), and the live part names its transport and its read-back. A scenario with no
command is a draft.

## Dependencies

The dependencies are typed and cited: `blocks`, `blocked-by`, `related`, `acceptance-blocked-by`.
`blocked-by` names an issue, never a PR; deployment is #18. #1062 blocks #817; the benefit packages
belong to #853; the served-record publisher is #1022; the game-layer scope change is raised before
U15. An untyped dependency is not ready.

## Notes

- This document records no project-specific readiness rule beyond the six INVEST tests in `docs/plans/03-DELIVERY.md`.
- This section was added from the standard's optional set on 2026-12-04 (#1491).
