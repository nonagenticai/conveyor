# T20 scope baseline — live act pack (2026-12-27, executed)

This pack records the live governed acts that gave T20 its approved, frozen scope baseline,
following the T15 baseline protocol (`docs/evidence/rework/T15/acts.md`, `scripts/rework-project.py`
steps 2 and 7/7b/10b): `projects.charter` → charter gate decided by the distinct approver under
the published standing delegation; `projects.baseline` (`baseline_kind: "scope"`, `wbs: []` to
freeze the existing WBS) → baseline gate decided by the distinct approver; then the schedule and
cost baselines the same way.

- Requester actor (taker): `georgiedekker` `01a1efd4-c3e5-7b74-b32b-1b15683a8c4e`.
- Approver actor: `conveyor-approver` `01a1e8a7-8b23-76a9-9114-aafb95f7a545`.
- Published standing delegation: `01a2757d-d272-74c5-ba5e-0c063c799f5b` (published decision document).
- Live project row: `01a249bc-6380-7de8-bf09-8367397aa880` (T20, active, ADM phase G, tranche 10).
- Transport: `scripts/programme-record.py` against the deployed engine (`conveyor admin action invoke`).

| Act | Action | Input | Output |
|---|---|---|---|
| 1 | `projects.charter` | `charter-input.json` | `charter.out` |
| 2 | `approvals.decide` (charter gate) | `charter-decide-input.json` | `charter-decide.out` |
| 3 | `projects.baseline` (scope) | `baseline-input.json` | `baseline.out` |
| 4 | `approvals.decide` (scope baseline gate) | `baseline-decide-input.json` | `baseline-decide.out` |
| 5 | `projects.baseline` (schedule) | `schedule-baseline-input.json` | `schedule-baseline.out` |
| 6 | `approvals.decide` (schedule baseline gate) | `schedule-baseline-decide-input.json` | `schedule-baseline-decide.out` |
| 7 | `projects.baseline` (cost) | `cost-baseline-input.json` | `cost-baseline.out` |
| 8 | `approvals.decide` (cost baseline gate) | `cost-baseline-decide-input.json` | `cost-baseline-decide.out` |
| 9 | Read back | `baselines.list`, `approvals.list`, `pm.get` | `baselines-list-after.json`, `approvals-list-after.json`, `pm-get-after.json` |
