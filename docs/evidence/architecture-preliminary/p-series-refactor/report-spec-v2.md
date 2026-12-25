---
document: evidence/architecture-preliminary/p-series-refactor/report-spec-v2
version: 1
status: prepared
held: held — owner approval required
owner: programme-architect
reviewer: Board
review_date: 2027-01-15
category: evidence
related_issue: 3120
rationale: written report for the live compliance review 01a2800e-a419-704e-9ba9-1425db10df30 on project SPEC-V2 whose reviewed record cites retired principle ids (R-03; DECISION-REGISTER.md §1/§1a, 2026-12-19); prepared from the committed local snapshot — live DB verification pending; no waiver is granted and no GitHub issue was opened.
---

# Compliance review refactor report — SPEC-V2 (01a2800e-a419-704e-9ba9-1425db10df30)

**Status: prepared — live-pending. Held — owner approval required.** This report is derived from the
committed local record of the live compliance review (`docs/evidence/rework/SPEC-V2/reissue-review-record.json`); no live database query
was made, and the approved `architecture_compliance_review` row and its reviewed documents are
immutable history and are not edited in place. A refactor records new versions/documents through the
governed action path after owner approval. **No waiver is granted** (owner decision R-03,
`docs/conveyor-strategy-architecture-2026-12-19/DECISION-REGISTER.md` §1a: no waiver; refactor from
written reports that become GitHub issues).

## Review

| Field | Value |
|---|---|
| Project | `SPEC-V2` |
| Project id | `01a1d039-0d39-7f3b-bd04-211f7dfe1e50` |
| Live compliance review id | `01a2800e-a419-704e-9ba9-1425db10df30` |
| Delivery contract id | `01a2800e-332c-75a1-8e14-aa98d1f89e8c` |
| Recorded level | `compliant` |
| Review record source | `docs/evidence/rework/SPEC-V2/reissue-review-record.json` |
| Review input source | `docs/evidence/rework/SPEC-V2/reissue-review-record-input.json` |
| Report status | prepared — live-pending; held — owner approval required |

## Stale citations

The review's own findings text carries no retired principle id; the reviewed record carries the
retired citation(s): `§3 principles P1–P11`, `P1`, `P3`, `P4`, `P5`, `P8`, `P9`, `P10`, `P11`.

- `docs/evidence/rework/SPEC-V2/post-live-readback.json` — Live read-back of the SPEC-V2 statement_of_intent contract 01a23f95-1228-777f-a3c7-34a29fe1aae6 (status live, version 2): its Measures of effectiveness clause cites the retired principles P1–P11. Citation token: `principles P1–P11`.
- `docs/evidence/rework/tranche-0/rework-content-SPEC-V2.json` — SPEC-V2 rework content: Requirements Catalog acceptance entries cite retired ids P1, P3, P4, P8, P9, P10, P11; Data entity catalogue cites P10; Candidate Solutions cites P1, P5, P10, P11. Citation token: `one record per fact (P1)`.
- `docs/evidence/standards-authoring/contracts/statement-of-intent/SPEC-V2.json` — Committed statement-of-intent contract body for SPEC-V2 carrying the same retired citation. Citation token: `principles P1–P11`.

## Replacement mapping (#3146 crosswalk)

Crosswalk source: `docs/architecture/principles/catalogue.v5.json` `crosswalk.spec_v2_s3`
and `docs/SPEC_V2.md` §15.1 D100 (PF-1 v5, `AP-01…AP-33`, adopted 2026-12-19).

| Retired id | Replacement (AP-##) | Entry short name |
|---|---|---|
| `P1` | `AP-11` | One record per fact; one model, store, registry |
| `P2` | `AP-01` | Decision ladder |
| `P3` | `AP-02` | Card, action and evidence |
| `P4` | `AP-03` | Independent approval (dual control) |
| `P5` | `AP-04` | Measurement before adoption |
| `P6` | `AP-05` | Meta-jobs are ordinary jobs |
| `P7` | `AP-06` | Builds itself under its own gates |
| `P8` | `AP-07` | Fail closed on missing configuration |
| `P9` | `AP-08` | Model calls ledgered and budgeted |
| `P10` | `AP-09` | No speculative aggregates |
| `P11` | `AP-10` | Tenant configuration over code |

## What this does not claim

- No live database row was read or changed; live DB verification of the review/record set is pending.
- No waiver is granted for the retired citations.
- No GitHub issue was opened; the prepared issue body is `docs/evidence/architecture-preliminary/prepared-issues/refactor-spec-v2.md` and is held — owner approval required.
- The review's recorded level is unchanged; the list refactor is a new document/version, never an edit
  of approved history.

## Verify

`bash scripts/ci/tests/p_series_refactor_reports.sh REF.1`
