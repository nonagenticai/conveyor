<!-- opened on GitHub 2026-12-21 as conveyor#3315 (owner-approved) -->
---
document: evidence/architecture-preliminary/prepared-issues/refactor-t19
version: 1
status: opened
held: opened on GitHub 2026-12-21 as conveyor#3315 (owner-approved)
opened_issue: 3315
category: issue-body
related_issue: 3120
issue_title: "[ARCH] Refactor compliance review 01a27ff0-0626-75c1-8f65-ff0e4f7f2e81 (T19) — retired principle citations to AP-01…AP-33"
rationale: prepared GitHub issue body for the written report of compliance review 01a27ff0-0626-75c1-8f65-ff0e4f7f2e81 (T19); no waiver is granted; opened on GitHub 2026-12-21 as conveyor#3315 with owner approval.
---

# [ARCH] Refactor compliance review 01a27ff0-0626-75c1-8f65-ff0e4f7f2e81 (T19) — retired principle citations to AP-01…AP-33

> **Status: opened on GitHub as this issue on 2026-12-21 (owner-approved architecture buildout session). No waiver is granted.**

## Goal

As a programme quality manager, I want the live compliance review `01a27ff0-0626-75c1-8f65-ff0e4f7f2e81` on project
`T19` (contract `01a27fee-20e7-7e0c-b567-7051c1256e7f`, level `consistent`) refactored so that the retired
principle citations in its reviewed record resolve through the PF-1 v5 `AP-01…AP-33` catalogue
(#3146), so that stale citations are fixed in the programme instead of hidden behind a waiver
(owner decision R-03, `docs/conveyor-strategy-architecture-2026-12-19/DECISION-REGISTER.md`
§1/§1a, 2026-12-19).

## Source report

- `docs/evidence/architecture-preliminary/p-series-refactor/report-t19.md` (written report for this review; prepared — live-pending)
- Source of truth: committed local snapshot; live DB verification pending (no live DB read was made).

## Findings

- Review id: `01a27ff0-0626-75c1-8f65-ff0e4f7f2e81`; project `T19` (`01a20c80-b9b8-7214-abc6-f2c4f75a1fc1`); contract `01a27fee-20e7-7e0c-b567-7051c1256e7f`.
- Stale citation(s): `P4 conflict exclusion`
- Stale retired ids: `P4`
- Crosswalk: `docs/architecture/principles/catalogue.v5.json` `crosswalk.spec_v2_s3`; `docs/SPEC_V2.md` §15.1 D100.

| Retired id | Replacement (AP-##) | Entry short name |
|---|---|---|
| `P4` | `AP-03` | Independent approval (dual control) |

## Acceptance

- Each cited retirement above is replaced by its crosswalk `AP-##` entry in a new document/contract
  version (approved rows are immutable; no in-place edit of approved history).
- Every `AP-##` citation resolves to exactly one PF-1 v5 entry (`python3 scripts/ci/check-principles.py --root .`).
- The refactored record is read back through the governed action path; live DB verification is pending.
- No waiver is granted; the resolution is the refactor, not an exception.

## Duplicate check

Read-only `gh issue list --state open --search` on 2026-12-21 found no existing open issue for this
review's refactor; #3120 is the parent unit and #3185 is the Phase-G coverage gap (G-07, a different
unit).

## Status and approval

- **opened on GitHub 2026-12-21 as conveyor#3315** — this body is the prepared body, opened with owner approval.
- No waiver is granted.
