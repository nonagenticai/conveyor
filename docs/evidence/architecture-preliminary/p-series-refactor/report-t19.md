---
document: evidence/architecture-preliminary/p-series-refactor/report-t19
version: 1
status: prepared
held: held — owner approval required
owner: programme-architect
reviewer: Board
review_date: 2027-01-15
category: evidence
related_issue: 3120
rationale: written report for the live compliance review 01a27ff0-0626-75c1-8f65-ff0e4f7f2e81 on project T19 whose reviewed record cites retired principle ids (R-03; DECISION-REGISTER.md §1/§1a, 2026-12-19); prepared from the committed local snapshot — live DB verification pending; no waiver is granted and no GitHub issue was opened.
---

# Compliance review refactor report — T19 (01a27ff0-0626-75c1-8f65-ff0e4f7f2e81)

**Status: prepared — live-pending. Held — owner approval required.** This report is derived from the
committed local record of the live compliance review (`docs/evidence/rework/T19/reissue-review-record.json`); no live database query
was made, and the approved `architecture_compliance_review` row and its reviewed documents are
immutable history and are not edited in place. A refactor records new versions/documents through the
governed action path after owner approval. **No waiver is granted** (owner decision R-03,
`docs/conveyor-strategy-architecture-2026-12-19/DECISION-REGISTER.md` §1a: no waiver; refactor from
written reports that become GitHub issues).

## Review

| Field | Value |
|---|---|
| Project | `T19` |
| Project id | `01a20c80-b9b8-7214-abc6-f2c4f75a1fc1` |
| Live compliance review id | `01a27ff0-0626-75c1-8f65-ff0e4f7f2e81` |
| Delivery contract id | `01a27fee-20e7-7e0c-b567-7051c1256e7f` |
| Recorded level | `consistent` |
| Review record source | `docs/evidence/rework/T19/reissue-review-record.json` |
| Review input source | `docs/evidence/rework/T19/reissue-review-record-input.json` |
| Report status | prepared — live-pending; held — owner approval required |

## Stale citations

The review's own findings text carries no retired principle id; the reviewed record carries the
retired citation(s): `P4 conflict exclusion`.

- `docs/evidence/rework/T19/reissue-contract-approve.json` — Live delivery contract 01a27fee-20e7-7e0c-b567-7051c1256e7f compliance clause cites the retired SPEC P4 (dual control / executor never approves own work) as 'P4 conflict exclusion'. Citation token: `P4 conflict exclusion`.
- `docs/evidence/rework/tranche-4/rework-content-T19.json` — T19 rework content (delivery contract, project registers, meeting design) carries the same retired P4 citation. Citation token: `P4 conflict exclusion`.

## Replacement mapping (#3146 crosswalk)

Crosswalk source: `docs/architecture/principles/catalogue.v5.json` `crosswalk.spec_v2_s3`
and `docs/SPEC_V2.md` §15.1 D100 (PF-1 v5, `AP-01…AP-33`, adopted 2026-12-19).

| Retired id | Replacement (AP-##) | Entry short name |
|---|---|---|
| `P4` | `AP-03` | Independent approval (dual control) |

## What this does not claim

- No live database row was read or changed; live DB verification of the review/record set is pending.
- No waiver is granted for the retired citations.
- No GitHub issue was opened; the prepared issue body is `docs/evidence/architecture-preliminary/prepared-issues/refactor-t19.md` and is held — owner approval required.
- The review's recorded level is unchanged; the list refactor is a new document/version, never an edit
  of approved history.

## Verify

`bash scripts/ci/tests/p_series_refactor_reports.sh REF.1`
