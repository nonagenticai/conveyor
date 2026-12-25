---
document: evidence/architecture-preliminary/p-series-refactor/report-t19f
version: 1
status: prepared
held: held — owner approval required
owner: programme-architect
reviewer: Board
review_date: 2027-01-15
category: evidence
related_issue: 3120
rationale: written report for the live compliance review 01a27f9a-1dc3-731e-92c6-80d66cab5992 on project T19F whose reviewed record cites retired principle ids (R-03; DECISION-REGISTER.md §1/§1a, 2026-12-19); prepared from the committed local snapshot — live DB verification pending; no waiver is granted and no GitHub issue was opened.
---

# Compliance review refactor report — T19F (01a27f9a-1dc3-731e-92c6-80d66cab5992)

**Status: prepared — live-pending. Held — owner approval required.** This report is derived from the
committed local record of the live compliance review (`docs/evidence/t19f/acceptance-fix/05-live-review-readback.json`); no live database query
was made, and the approved `architecture_compliance_review` row and its reviewed documents are
immutable history and are not edited in place. A refactor records new versions/documents through the
governed action path after owner approval. **No waiver is granted** (owner decision R-03,
`docs/conveyor-strategy-architecture-2026-12-19/DECISION-REGISTER.md` §1a: no waiver; refactor from
written reports that become GitHub issues).

## Review

| Field | Value |
|---|---|
| Project | `T19F` |
| Project id | `01a210ba-b6cb-76cc-82a3-a2b45cfb498f` |
| Live compliance review id | `01a27f9a-1dc3-731e-92c6-80d66cab5992` |
| Delivery contract id | `01a27f99-5245-701d-ab8b-667b14cb8608` |
| Recorded level | `compliant` |
| Review record source | `docs/evidence/t19f/acceptance-fix/05-live-review-readback.json` |
| Review input source | `docs/evidence/t19f/acceptance-fix/05-live-review-readback.json` |
| Report status | prepared — live-pending; held — owner approval required |

## Stale citations

The review's own findings text carries no retired principle id; the reviewed record carries the
retired citation(s): `SPEC_V2 §3 P1–P11`.

- `docs/evidence/rework/batch/tranche-6/T19F-bodies/T19F/statement-of-architecture-work.md` — Committed rework-batch Statement of Architecture Work document for this project; its composed row list includes the live T0 Statement of Architecture Work row whose scope cites the retired SPEC §3 principle series P1–P11. Citation token: `SPEC_V2 §3 P1–P11`.
- `docs/evidence/record-w4/replay.jsonl` (`artefact:T19F:statement-of-architecture-work:eec7e74a3ca13399`) — Live-record replay compose payload for this project's statement-of-architecture-work document; the decoded body contains the same retired citation. Citation token: `SPEC_V2 §3 P1–P11`.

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
- No GitHub issue was opened; the prepared issue body is `docs/evidence/architecture-preliminary/prepared-issues/refactor-t19f.md` and is held — owner approval required.
- The review's recorded level is unchanged; the list refactor is a new document/version, never an edit
  of approved history.

## Verify

`bash scripts/ci/tests/p_series_refactor_reports.sh REF.1`
