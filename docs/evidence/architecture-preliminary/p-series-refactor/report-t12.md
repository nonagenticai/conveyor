---
document: evidence/architecture-preliminary/p-series-refactor/report-t12
version: 1
status: prepared
held: held — owner approval required
owner: programme-architect
reviewer: Board
review_date: 2027-01-15
category: evidence
related_issue: 3120
rationale: written report for the live compliance review 01a27ffa-71b2-7d90-9a99-d340e596b89c on project T12 whose reviewed record cites retired principle ids (R-03; DECISION-REGISTER.md §1/§1a, 2026-12-19); prepared from the committed local snapshot — live DB verification pending; no waiver is granted and no GitHub issue was opened.
---

# Compliance review refactor report — T12 (01a27ffa-71b2-7d90-9a99-d340e596b89c)

**Status: prepared — live-pending. Held — owner approval required.** This report is derived from the
committed local record of the live compliance review (`docs/evidence/rework/T12/reissue-review-record.json`); no live database query
was made, and the approved `architecture_compliance_review` row and its reviewed documents are
immutable history and are not edited in place. A refactor records new versions/documents through the
governed action path after owner approval. **No waiver is granted** (owner decision R-03,
`docs/conveyor-strategy-architecture-2026-12-19/DECISION-REGISTER.md` §1a: no waiver; refactor from
written reports that become GitHub issues).

## Review

| Field | Value |
|---|---|
| Project | `T12` |
| Project id | `01a1d039-0d36-7de8-891c-4d3dcf110cf5` |
| Live compliance review id | `01a27ffa-71b2-7d90-9a99-d340e596b89c` |
| Delivery contract id | `01a27ff9-e2d4-77bd-bdff-ff1443a34b77` |
| Recorded level | `consistent` |
| Review record source | `docs/evidence/rework/T12/reissue-review-record.json` |
| Review input source | `docs/evidence/rework/T12/reissue-review-record-input.json` |
| Report status | prepared — live-pending; held — owner approval required |

## Stale citations

The review's own findings text carries no retired principle id; the reviewed record carries the
retired citation(s): `SPEC_V2 §10.1 and P1`.

- `docs/evidence/rework/tranche-13/rework-content-T12.json` — T12 Requirements Catalog (artifacts[2]) entry position 5 axis_b cites the retired SPEC P1 (one record per fact). The separate §12 P11/P12 string is a delivery-slice part citation, not a retired principle, and is not mapped. Citation token: `SPEC_V2 §10.1 and P1`.

## Replacement mapping (#3146 crosswalk)

Crosswalk source: `docs/architecture/principles/catalogue.v5.json` `crosswalk.spec_v2_s3`
and `docs/SPEC_V2.md` §15.1 D100 (PF-1 v5, `AP-01…AP-33`, adopted 2026-12-19).

| Retired id | Replacement (AP-##) | Entry short name |
|---|---|---|
| `P1` | `AP-11` | One record per fact; one model, store, registry |

## What this does not claim

- No live database row was read or changed; live DB verification of the review/record set is pending.
- No waiver is granted for the retired citations.
- No GitHub issue was opened; the prepared issue body is `docs/evidence/architecture-preliminary/prepared-issues/refactor-t12.md` and is held — owner approval required.
- The review's recorded level is unchanged; the list refactor is a new document/version, never an edit
  of approved history.

## Verify

`bash scripts/ci/tests/p_series_refactor_reports.sh REF.1`
