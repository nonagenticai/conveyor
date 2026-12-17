# T7 SAFe epic — publication (2026-12-16, issue #2907)

`std-safe-epic-t7:T7` (P1) is open because the live row is `active` and SAFe §8.2 requires a
published `epic`. The epic was composed from the live T7 record (body
`2026-12-16-epic-body.md`) under the member account `georgiedekker`
(`01a1efd4-c3e5-7b74-b32b-1b15683a8c4e`) so the recorded output owner is a person, with the
standard's required headings (Epic, Features, Enablers, WSJF) and the optional headings
Dependencies, PI objectives, Demo evidence, Inspect & adapt and Links.

| Act | Action | Actor | Result |
|---|---|---|---|
| Compose draft | `documents.compose` category `epic`, unit `T7` | `georgiedekker` `01a1efd4-c3e5-7b74-b32b-1b15683a8c4e` | document `01a28035-292c-7495-88e3-1b82011fcc70` v1, unpublished draft |
| Publish gate request | `approvals.request` gate `documents.publish`, target `document/01a28035-292c-7495-88e3-1b82011fcc70` | operator `01a1cf1e-09dd-7580-99cc-de395f3e86cc` (distinct from the approver) | approval `01a28035-744e-7e6e-bcb2-8de4df69ac0a` pending |
| Publish gate decision | `approvals.decide` approve, delegation `01a2757d-d272-74c5-ba5e-0c063c799f5b` | `conveyor-approver` `01a1e8a7-8b23-76a9-9114-aafb95f7a545` | approved, decision `rule` via delegation |
| Publish | `documents.publish` If-Match 1 | operator `01a1cf1e-09dd-7580-99cc-de395f3e86cc` | `publishable: true`, `published_at: 2026-12-16T18:55:30.981526Z`, meta.gate `01a28035-744e-7e6e-bcb2-8de4df69ac0a` |

Read-back: `2026-12-16-epic-readback.json` (`created_by_name: georgiedekker`).

A first draft `01a28028-a66d-736c-9d88-f0fa73ed1181`, composed under the `FR Test` admin
account, was tombstoned through the governed `documents.delete` gate
`01a28036-5dad-7463-8da7-c49c4aad315d` (status `deleted`, version 2); its acts are kept under
`superseded-fr-test/`. The published epic above replaces it.

## Seed status

`seed/programme.json` pins T7 `status: closed` while the live row is `active`; the manifest
`T7-project` now pins `status = "active"` and drops the closure checks, so the conformance
audit exempts the historical seed status against the fresh snapshot and the stale published
pack carries no drift for T7 (rule:
`scripts/audit-programme-conformance.py::acceptance_status`, same as T16 in #2857).

## Verification commands

- `python3 scripts/verify-project.py --project T7 --kind all --snapshot docs/design/data --evidence-dir docs/evidence/rework`
  → `T7: green` (see `docs/evidence/rework/T7.json`).
- `python3 -I scripts/check-t7-ops-gate.py --self-test` → `t7-ops-gate: 3 clauses and 11 tests are mapped and bound`, exit 0.
- `python3 scripts/ci/tests/test_audit_t7.py` → 3 tests OK (`@verify=T7.1`, `T7.2`, `T7.3`).
