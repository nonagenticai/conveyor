---
document_id: "01a27599-9b76-7776-bebc-9566a8b83711"
version: 1
title: "User stories — T12 One organisation loop (retrospective, 2026-11-28)"
project: "T12"
unit: ""
category: "user-stories"
published_at: "2026-12-14T17:44:04.539333+00:00"
---

# User stories — T12 One organisation loop (retrospective, 2026-11-28)

## Personas

The tenant sponsor, accountable for V2's acceptance; the PM job, which turns a request into a governed project; the coach and kata jobs, which carry one interruption into one improvement; the delivery and operations jobs, which execute, deploy and open the incident; and the BCM, who owns the benefit's baseline and measured delta.

## Stories

As a tenant sponsor, I want one request to travel the whole organisation loop and be audited at every transition, so that V2's acceptance is proved end to end rather than asserted per slice. As a PM job, I want each card I create to name its binding, inputs and acceptance, so that delivery can start from the record alone. As a coach job, I want a repeated failure to open exactly one improvement, so that the loop improves rather than duplicates. As a delivery job, I want a deploy to be verified by its digest and a failure to open one incident, so that operations sees the truth. As a BCM, I want a benefit baselined before its transition and measured after, so that the delta is attributable to the operational area.

## Scenarios

Each story maps to the harness scenarios: `request_to_pm`, `pm_to_delivery_jobs`, `delivery_to_one_coach_card`, `coach_escalation_opens_kata`, `kata_adoption_to_development_project`, `development_project_deploy_and_live_verify`, `deploy_failure_to_incident`, `incident_to_promoted_lesson`, `every_loop_transition_audited`, `loop_within_budget`, `architecture_and_benefits_acceptance` and `the_buildout_runs_under_the_capability`.

## Verify

`cargo test -p conveyor-server --test organisation_loop` on a checked-out main. The deployment probe is `curl -fsS https://<deployed-host>/health` at tag `sha-64f3d6e`; the four open items are not claimed as passing by this document.

## Links

- The delivery-item standard: `docs/SPEC_V2.md` §5.8 (D69) and `docs/plans/07-BDD-DELIVERY.md`.
- The project's units in the issue registry:
  - #88 — T12 — One organisation loop (the acceptance of V2)
  - #968 — programme: tranche 13 — T12 pack, readiness and its closure record
- This document's published page: `docs/design/docs/output-01a22d29-3f80-76d8-b684-e2640969a2de.html`.

## Notes

- Scope: the stories of T12 — One organisation loop; the programme-level definition, benefits and governance sit on P0 and are not restated here.
- This section was added from the standard's optional set on 2026-12-04 (#1491).
