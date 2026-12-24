---
document_id: "01a2759d-5a42-7617-ae18-7da09ffce67f"
version: 1
title: "Change control — BLOG-PROGRAMME the conveyor-native blog programme"
project: "BLOG-PROGRAMME"
unit: "BLOG-PROGRAMME"
category: "change-control"
published_at: "2026-12-14T17:48:54.536523+00:00"
---

# Change control — BLOG-PROGRAMME the conveyor-native blog programme

## Change requests

No change request has been raised for `BLOG-PROGRAMME`. The live snapshot has no change-control
entry naming the project, the project row is version 1 (created 2026-12-06, never updated), and no
plan file records a change against its own baseline. The determination is that the change-control
record is empty, not that change is forbidden: spec change is governed by BLOG-SPEC §16 and plan
B10, and a scope change would need a request citing the affected plan, the baseline commit and the
acceptance impact.

## Impact

There is no request, so no impact assessment exists to record. The classes of impact a future
request must state are fixed by the plan set: scope (which of B01–B10 or R01–R11 is affected), the
architecture register and its 29 artifact rows, the project baseline commits, the plan-set gate
`scripts/ci/check-blog-plans.py`, and any dependent `project_dependency` edge. A request changing
the evidence model would also touch `crates/blog`, the five typed tables and the differential test
against `scripts/blog_check.py`. A request changing the delivery model would touch
`seed/catalogue.json`, `seed/processes/types/blog_article.yaml` and its regenerated manifest.

## Decisions

No change decision is recorded. The determination is that nothing has been approved, rejected or
deferred because no request exists. Register/project drift is deliberately not a change request: it
is recorded as `project_register_item(kind='issue')` on `BLOG-PROGRAMME` and reconciled by a person
or B10. A future decision must name the decision-maker and the evidence; a session prepares the
impact analysis but does not sign the decision.

The decision record stays empty until a request exists; the project row itself carries no change history beyond version 1.
