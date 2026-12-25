<!-- opened on GitHub 2026-12-21 as conveyor#3312 (owner-approved) -->
---
document: evidence/architecture-preliminary/prepared-issues/refactor-t0
version: 1
status: opened
held: opened on GitHub 2026-12-21 as conveyor#3312 (owner-approved)
opened_issue: 3312
category: issue-body
related_issue: 3120
issue_title: "[ARCH] Refactor compliance review 01a28012-6ec9-7b35-afcf-2e0b177a0ae8 (T0) — retired principle citations to AP-01…AP-33"
rationale: prepared GitHub issue body for the written report of compliance review 01a28012-6ec9-7b35-afcf-2e0b177a0ae8 (T0); no waiver is granted; opened on GitHub 2026-12-21 as conveyor#3312 with owner approval.
---

# [ARCH] Refactor compliance review 01a28012-6ec9-7b35-afcf-2e0b177a0ae8 (T0) — retired principle citations to AP-01…AP-33

> **Status: opened on GitHub as this issue on 2026-12-21 (owner-approved architecture buildout session). No waiver is granted.**

## Goal

As a programme quality manager, I want the live compliance review `01a28012-6ec9-7b35-afcf-2e0b177a0ae8` on project
`T0` (contract `01a28012-3ef3-7d95-a663-588323e082ce`, level `compliant`) refactored so that the retired
principle citations in its reviewed record resolve through the PF-1 v5 `AP-01…AP-33` catalogue
(#3146), so that stale citations are fixed in the programme instead of hidden behind a waiver
(owner decision R-03, `docs/conveyor-strategy-architecture-2026-12-19/DECISION-REGISTER.md`
§1/§1a, 2026-12-19).

## Source report

- `docs/evidence/architecture-preliminary/p-series-refactor/report-t0.md` (written report for this review; prepared — live-pending)
- Source of truth: committed local snapshot; live DB verification pending (no live DB read was made).

## Findings

- Review id: `01a28012-6ec9-7b35-afcf-2e0b177a0ae8`; project `T0` (`01a1d039-0d32-7734-98da-fb7f1e2386c7`); contract `01a28012-3ef3-7d95-a663-588323e082ce`.
- Stale citation(s): `SPEC_V2 §3 P1–P11`, `§3 P1`, `§3 P8`, `§3 P11`, `SPEC_V2 §3 (P1–P11)`
- Stale retired ids: `P1`, `P2`, `P3`, `P4`, `P5`, `P6`, `P7`, `P8`, `P9`, `P10`, `P11`
- Crosswalk: `docs/architecture/principles/catalogue.v5.json` `crosswalk.spec_v2_s3`; `docs/SPEC_V2.md` §15.1 D100.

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

- **opened on GitHub 2026-12-21 as conveyor#3312** — this body is the prepared body, opened with owner approval.
- No waiver is granted.
