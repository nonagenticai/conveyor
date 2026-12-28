---
document: evidence/architecture-preliminary/p-series-refactor/live-acts-2026-12-28
version: 1
status: delivered
owner: programme-architect
reviewer: Board
review_date: 2027-01-15
category: evidence
related_issue: 3120
rationale: live-act receipt and readback for the six T17 P-series compliance-review refactor units left live-pending after the ready batch (#3301, #3308, #3311, #3312, #3313, #3315); no waiver (R-03).
---

# P-series compliance-review refactor — live acts (2026-12-28)

Receipt and readback for the six T17 units (#3301 S06c, #3308 S16, #3311 SPEC-V2, #3312 T0,
#3313 T12, #3315 T19). The machine-readable record is [`live-acts.json`](live-acts.json).

**No waiver is granted** (owner decision R-03, `DECISION-REGISTER.md` §1/§1a); live
`architecture.waivers_list` returns 0 rows. Approved records are immutable: each re-version is a new
approved version/contract/artefact or a new document version; superseded history is untouched.

## Crosswalk

`docs/architecture/principles/catalogue.v5.json` `crosswalk.spec_v2_s3`; `docs/SPEC_V2.md` §15.1
D100. P1→AP-11, P2→AP-01, P3→AP-02, P4→AP-03, P5→AP-04, P6→AP-05, P7→AP-06, P8→AP-07, P9→AP-08,
P10→AP-09, P11→AP-10.

## Per unit

| Issue | Project | Review id (level) | Live acts and readback |
|---|---|---|---|
| #3301 | S06c | `01a27ffe-a561-74a5-a1aa-c6ee9882661c` (compliant) | Live readback: 0 retired principle citations in the live S06c contracts, artefacts or documents. The issue source's cited row is the embedded T0 SoAW `01a1ff45`, re-versioned live under #3312 to T0 SoAW `01a2b156-f3a0-7006-8613-cb590e8b17db` (scope PF-1 v5 AP-01–AP-11). Review readback unchanged. |
| #3308 | S16 | `01a28011-bb3c-7dd5-8065-00aa0ea47dc9` (compliant) | Live readback: 0 retired principle citations in the live S16 contracts, artefacts or documents; the cited T0 SoAW row is re-versioned under #3312. Review readback unchanged. |
| #3311 | SPEC-V2 | `01a2800e-a419-704e-9ba9-1425db10df30` (compliant) | Statement of Intent re-issued live `01a2b156-1ff0-777c-8246-76de6109fe29` (board decision `01a2b156-27ba-7e15-8bb4-079e01d9f2fb`, supersedes `01a23f95`); 4 artefacts re-issued approved (`01a2b156-57d7`, `01a2b156-b6e2`, `01a2b161-860b`, `01a2b161-db2a`); 7 documents re-versioned 2026-12-26 and 20 more 2026-12-28 (AP-##); review readback unchanged. |
| #3312 | T0 | `01a28012-6ec9-7b35-afcf-2e0b177a0ae8` (compliant) | Statement of Architecture Work re-issued live `01a2b156-f3a0-7006-8613-cb590e8b17db` (board decision `01a2b156-fb34-7a94-a012-1c29b2db2088`, supersedes `01a23d06`); Requirements `01a2b157-2b7f`, Driver/Goal `01a2bc57-38c0`, Technology Standards `01a2bc57-76f1` re-issued approved with AP-##; 5 documents re-versioned; review readback unchanged (delivery contract `01a28012-3ef3` live). |
| #3313 | T12 | `01a27ffa-71b2-7d90-9a99-d340e596b89c` (consistent) | Requirements Catalog re-issued approved `01a2b154-9a5d-7358-8d88-273994db6f64` (entry 5 axis_b `SPEC_V2 §10.1 and AP-11`; supersedes `01a22d27-9005`); metadata completed from live sources; review readback unchanged. |
| #3315 | T19 | `01a2bc58-78bd-7afd-a203-a7e5da570327` (consistent) | Delivery contract re-issued live `01a2b155-ac91-7fe8-9fa3-d12ce15fa26f` (board decision `01a2b155-b455-7521-a20d-74c784641072`, supersedes `01a27fee`); Technology standards `01a2b155-e591` and Requirements catalog `01a2bc58-0ffe` re-issued approved (AP-03); 24 documents re-versioned to AP-03; review re-recorded on the new live contract by `conveyor-approver` under delegation `01a2757d-b30b-7256-990c-b6bed029befa`, level consistent. |

## Live readback

- Reviews: `architecture.reviews_get` for each review above (and the prior T19 review
  `01a27ff0-0626-75c1-8f65-ff0e4f7f2e81`, still on the superseded contract `01a27fee`).
- Contracts: `architecture.contracts_get` — the live statements above and the unchanged live delivery
  contract for S06c, S16, SPEC-V2, T0 and T12.
- Artefacts: `architecture.artifacts_get` / `architecture.artifacts_entries` — new versions approved,
  predecessors `superseded`, 0 retired principle citations in active entries.
- Documents: `documents.get` — re-versioned bodies read back equal to the prepared AP-## rewrite.
- Scan: contracts' live bodies, active artefact entries and active documents carry 0 retired
  principle citations. Remaining tokens are non-citations: superseded history (immutable), contract
  purpose/scope prose describing the re-version, T12 delivery-slice part labels (`P1–P12` scenario
  parts, excluded by `report-t12.md`), and T19's project-local principle series (`P1–P7`).

## Verify

```bash
bash scripts/ci/tests/test_p_series_live_acts.sh
bash scripts/ci/tests/p_series_refactor_reports.sh REF.1
bash scripts/ci/tests/p_series_refactor_reports.sh REF.2
bash scripts/ci/tests/p_series_refactor_reports.sh REF.3
python3 -I scripts/ci/check-principles.py --root .
```
