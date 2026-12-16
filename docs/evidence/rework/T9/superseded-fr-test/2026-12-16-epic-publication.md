# T9 SAFe epic — publication (2026-12-16, issue #2909)

`std-safe-epic-t9:T9` (P1) is open because the live row is `active` and SAFe §8.2 requires a
published `epic`. The epic was composed from the live T9 record (body
`2026-12-16-epic-body.md`) with the standard's required headings (Epic, Features, Enablers,
WSJF) and the optional headings Dependencies, PI objectives, Demo evidence, Inspect & adapt and
Links.

| Act | Action | Actor | Result |
|---|---|---|---|
| Compose draft | `documents.compose` category `epic`, unit `T9` | requester `01a1cf1e-09dd-7580-99cc-de395f3e86cc` | document `01a28029-3365-7446-aa26-6c2005250942` v1, unpublished draft |
| Publish gate request | `approvals.request` gate `documents.publish`, target `document/01a28029-3365-7446-aa26-6c2005250942` | requester `01a1cf1e-09dd-7580-99cc-de395f3e86cc` | approval `01a28029-5725-7818-89dc-97467dca010b` pending |
| Publish gate decision | `approvals.decide` approve, delegation `01a2757d-d272-74c5-ba5e-0c063c799f5b` | `conveyor-approver` `01a1e8a7-8b23-76a9-9114-aafb95f7a545` (distinct from requester) | approved, decision `rule` via delegation |
| Publish | `documents.publish` If-Match 1 | `01a1cf1e-09dd-7580-99cc-de395f3e86cc` (admin operator) | `publishable: true`, `published_at: 2026-12-16T18:42:18.320128Z`, meta.gate `01a28029-5725-7818-89dc-97467dca010b` |

Read-back: `2026-12-16-epic-readback.json`.

## Seed status

`seed/programme.json` pins T9 `status: closed` while the live row is `active`; the manifest
`T9-project` now pins `status = "active"`, so the conformance audit exempts the historical seed
status against the fresh snapshot and the stale published pack carries no drift for T9
(rule: `scripts/audit-programme-conformance.py::acceptance_status`, same as T16 in #2857).

## Verification commands

- `python3 scripts/verify-project.py --project T9 --kind all --snapshot <fresh> --evidence-dir docs/evidence/rework`
  → `T9: green` (see `docs/evidence/rework/T9.json`).
- `python3 -I scripts/check-t9-adm-gate.py --self-test` → `t9-adm-gate: 5 clauses and 14 tests are mapped and bound`, exit 0.
- `python3 scripts/ci/tests/test_audit_t9.py` → 3 tests OK (`@verify=T9.1`, `T9.2`, `T9.3`).
