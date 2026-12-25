---
document: evidence/architecture-preliminary/p-series-refactor/report-t0
version: 1
status: prepared
held: held — owner approval required
owner: programme-architect
reviewer: Board
review_date: 2027-01-15
category: evidence
related_issue: 3120
rationale: written report for the live compliance review 01a28012-6ec9-7b35-afcf-2e0b177a0ae8 on project T0 whose reviewed record cites retired principle ids (R-03; DECISION-REGISTER.md §1/§1a, 2026-12-19); prepared from the committed local snapshot — live DB verification pending; no waiver is granted and no GitHub issue was opened.
---

# Compliance review refactor report — T0 (01a28012-6ec9-7b35-afcf-2e0b177a0ae8)

**Status: prepared — live-pending. Held — owner approval required.** This report is derived from the
committed local record of the live compliance review (`docs/evidence/rework/T0/reissue-review-record.json`); no live database query
was made, and the approved `architecture_compliance_review` row and its reviewed documents are
immutable history and are not edited in place. A refactor records new versions/documents through the
governed action path after owner approval. **No waiver is granted** (owner decision R-03,
`docs/conveyor-strategy-architecture-2026-12-19/DECISION-REGISTER.md` §1a: no waiver; refactor from
written reports that become GitHub issues).

## Review

| Field | Value |
|---|---|
| Project | `T0` |
| Project id | `01a1d039-0d32-7734-98da-fb7f1e2386c7` |
| Live compliance review id | `01a28012-6ec9-7b35-afcf-2e0b177a0ae8` |
| Delivery contract id | `01a28012-3ef3-7d95-a663-588323e082ce` |
| Recorded level | `compliant` |
| Review record source | `docs/evidence/rework/T0/reissue-review-record.json` |
| Review input source | `docs/evidence/rework/T0/reissue-review-record-input.json` |
| Report status | prepared — live-pending; held — owner approval required |

## Stale citations

The review's own findings text carries no retired principle id; the reviewed record carries the
retired citation(s): `SPEC_V2 §3 P1–P11`, `§3 P1`, `§3 P8`, `§3 P11`, `SPEC_V2 §3 (P1–P11)`.

- `docs/evidence/rework/T0/reissue-live-contracts-before.json` — Live Statement of Architecture Work 01a23d06-7e49-7ee0-9b10-e2283af0f106 (version 2, live) scope cites the retired series. Citation token: `SPEC_V2 §3 P1–P11`.
- `docs/evidence/rework/tranche-0/rework-content-T0.json` — T0 rework content: SoAW scope, charter scope, Requirements Catalog entries §3 P1/§3 P8/§3 P11, Business Capability Map and Technology Standards entries, project brief and evidence cite the retired ids. Citation token: `SPEC_V2 §3 P1–P11`.
- `docs/evidence/record-w4/replay.jsonl` (`artefact:T0:statement-of-architecture-work:172078b397fa3acd`) — Live-record replay compose payload for T0's statement-of-architecture-work document. Citation token: `SPEC_V2 §3 P1–P11`.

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
- No GitHub issue was opened; the prepared issue body is `docs/evidence/architecture-preliminary/prepared-issues/refactor-t0.md` and is held — owner approval required.
- The review's recorded level is unchanged; the list refactor is a new document/version, never an edit
  of approved history.

## Verify

`bash scripts/ci/tests/p_series_refactor_reports.sh REF.1`
