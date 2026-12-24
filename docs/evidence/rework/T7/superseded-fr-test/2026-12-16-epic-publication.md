# T7 SAFe epic — publication (2026-12-16, issue #2907)

`std-safe-epic-t7:T7` (P1) is open because the live row is `active` and SAFe §8.2 requires a
published `epic`. The epic was composed from the live T7 record (body
`2026-12-16-epic-body.md`) with the standard's required headings (Epic, Features, Enablers,
WSJF) and the optional headings Dependencies, PI objectives, Demo evidence, Inspect & adapt and
Links.

| Act | Action | Actor | Result |
|---|---|---|---|
| Compose draft | `documents.compose` category `epic`, unit `T7` | requester `01a1cf1e-09dd-7580-99cc-de395f3e86cc` | document `01a28028-a66d-736c-9d88-f0fa73ed1181` v1, unpublished draft |
| Publish gate request | `approvals.request` gate `documents.publish`, target `document/01a28028-a66d-736c-9d88-f0fa73ed1181` | requester `01a1cf1e-09dd-7580-99cc-de395f3e86cc` | approval `01a28028-cc85-706f-9dc7-85ff1aaded2c` pending |
| Publish gate decision | `approvals.decide` approve, delegation `01a2757d-d272-74c5-ba5e-0c063c799f5b` | `conveyor-approver` `01a1e8a7-8b23-76a9-9114-aafb95f7a545` (distinct from requester) | approved, decision `rule` via delegation |
| Publish | `documents.publish` If-Match 1 | `01a1cf1e-09dd-7580-99cc-de395f3e86cc` (admin operator) | `publishable: true`, `published_at: 2026-12-16T18:41:42.213431Z`, meta.gate `01a28028-cc85-706f-9dc7-85ff1aaded2c` |

Read-back: `2026-12-16-epic-readback.json`.

## Seed status

`seed/programme.json` pins T7 `status: closed` while the live row is `active`; the manifest
`T7-project` now pins `status = "active"`, so the conformance audit exempts the historical seed
status against the fresh snapshot and the stale published pack carries no drift for T7
(rule: `scripts/audit-programme-conformance.py::acceptance_status`, same as T16 in #2857).

## Verification commands

- `python3 scripts/verify-project.py --project T7 --kind all --snapshot <fresh> --evidence-dir docs/evidence/rework`
  → `T7: green` (see `docs/evidence/rework/T7.json`).
- `python3 -I scripts/check-t7-ops-gate.py --self-test` → `t7-ops-gate: 3 clauses and 11 tests are mapped and bound`, exit 0.
- `python3 scripts/ci/tests/test_audit_t7.py` → 3 tests OK (`@verify=T7.1`, `T7.2`, `T7.3`).
