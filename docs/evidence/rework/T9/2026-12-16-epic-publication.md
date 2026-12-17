# T9 SAFe epic — publication (2026-12-16, issue #2909)

`std-safe-epic-t9:T9` (P1) is open because the live row is `active` and SAFe §8.2 requires a
published `epic`. The epic was composed from the live T9 record (body
`2026-12-16-epic-body.md`) under the member account `georgiedekker`
(`01a1efd4-c3e5-7b74-b32b-1b15683a8c4e`) so the recorded output owner is a person, with the
standard's required headings (Epic, Features, Enablers, WSJF) and the optional headings
Dependencies, PI objectives, Demo evidence, Inspect & adapt and Links.

| Act | Action | Actor | Result |
|---|---|---|---|
| Compose draft | `documents.compose` category `epic`, unit `T9` | `georgiedekker` `01a1efd4-c3e5-7b74-b32b-1b15683a8c4e` | document `01a28035-41d1-748e-83a5-3c533295e31b` v1, unpublished draft |
| Publish gate request | `approvals.request` gate `documents.publish`, target `document/01a28035-41d1-748e-83a5-3c533295e31b` | operator `01a1cf1e-09dd-7580-99cc-de395f3e86cc` (distinct from the approver) | approval `01a28035-db97-7749-9dd0-124a29848f56` pending |
| Publish gate decision | `approvals.decide` approve, delegation `01a2757d-d272-74c5-ba5e-0c063c799f5b` | `conveyor-approver` `01a1e8a7-8b23-76a9-9114-aafb95f7a545` | approved, decision `rule` via delegation |
| Publish | `documents.publish` If-Match 1 | operator `01a1cf1e-09dd-7580-99cc-de395f3e86cc` | `publishable: true`, `published_at: 2026-12-16T18:55:51.583856Z`, meta.gate `01a28035-db97-7749-9dd0-124a29848f56` |

Read-back: `2026-12-16-epic-readback.json` (`created_by_name: georgiedekker`).

A first draft `01a28029-3365-7446-aa26-6c2005250942`, composed under the `FR Test` admin
account, was tombstoned through the governed `documents.delete` gate
`01a28036-c565-7bde-bb5f-18778ef5ed40` (status `deleted`, version 2); its acts are kept under
`superseded-fr-test/`. The published epic above replaces it.

## Seed status

`seed/programme.json` pins T9 `status: closed` while the live row is `active`; the manifest
`T9-project` now pins `status = "active"` and drops the closure checks, so the conformance
audit exempts the historical seed status against the fresh snapshot and the stale published
pack carries no drift for T9 (rule:
`scripts/audit-programme-conformance.py::acceptance_status`, same as T16 in #2857).

## Verification commands

- `python3 scripts/verify-project.py --project T9 --kind all --snapshot docs/design/data --evidence-dir docs/evidence/rework`
  → `T9: green` (see `docs/evidence/rework/T9.json`).
- `python3 -I scripts/check-t9-adm-gate.py --self-test` → `t9-adm-gate: 5 clauses and 14 tests are mapped and bound`, exit 0.
- `python3 scripts/ci/tests/test_audit_t9.py` → 3 tests OK (`@verify=T9.1`, `T9.2`, `T9.3`).
