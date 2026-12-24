---
document_id: "01a27597-d4da-702c-b646-9721e51185de"
version: 1
title: "Definition of Done — S12 UI Build-out (retrospective, 2026-11-28)"
project: "S12"
unit: ""
category: "definition-of-done"
published_at: "2026-12-14T17:41:58.783275+00:00"
---

# Definition of done

## Acceptance criteria

| Scenario | Verify command | Result at `9ef678e0f` | Status |
|---|---|---|---|
| `s12-a1` | the plan's §5 table + `ls apps/web/e2e/*.spec.ts` | 22 routes; 52 spec files, 22 distinct screen specs, screen 16's `eval-run.spec.ts` included | met |
| `s12-a2` | the per-spec table, read from the test bodies | every spec asserts its empty, error or refusal and happy states; the twelve repaired or added by #965 are named in the closure review | met |
| `s12-a3` | `python3 scripts/check-parity.py --require-native` | `parity: OK: 2d7b93c56a07 signed, 1300 rows (used 218, rare 295, unused 543, dropped 244); native map present` | met |
| `s12-a4` | `apps/web/src/api.rs` and the specs' request assertions | the action client is the only write path | met |
| `s12-a5` | `apps/web/playwright.config.ts` and the suite | the real binary runs against a seeded database; four empty tests are dev-auth-gated, the gate's own mode | met |

## Evidence at completion

| Scenario | Command | Result | Date | Commit |
|---|---|---|---|---|
| `s12-a1` | `ls apps/web/e2e/*.spec.ts` and the plan's §5 table | 52 spec files, 22 of them screen specs, covering the 22 rows | 2026-11-28 | `9ef678e0f` |
| `s12-a2` | the per-spec audit, read from the test bodies | met: all 22 screen specs assert their empty, error or refusal and happy states | 2026-11-28 | `9ef678e0f` |
| `s12-a3` | `python3 scripts/check-parity.py --require-native` | pass, digest `2d7b93c56a07` | 2026-11-28 | `ea03b188a` |
| `s12-a4` | `apps/web/src/api.rs` | pass, the only write path | 2026-11-28 | `ea03b188a` |
| `s12-a5` | `apps/web/playwright.config.ts` | pass, real binary + seeded database; the dev-auth-gated empty tests run in the gate's mode | 2026-11-28 | `9ef678e0f` |

## Repo gate

The repository's preflight is the compile and lint verdict; the PR's public CI is the final gate. The Playwright suite runs on the real binary against a seeded database, and no test is skipped to make the gate green: the four empty-state tests that need a second principal are environment-gated to the dev-auth suite, which is the mode the gate command runs.
## Merge and closure

One PR closes the unit's issue; the branch is deleted after the merge. The project closes when its receipt is green at a pinned snapshot: this pack carries the closure and its review, and the record's closure packages clear at the factory's steps 3 (declare), 8 (publish) and 11 (decide).

## Links

- The delivery-item standard: `docs/SPEC_V2.md` §5.8 (D69) and `docs/plans/07-BDD-DELIVERY.md`.
- The project's units in the issue registry:
  - #6 — S12 — finish the UI: remaining screens and measurement
  - #26 — S12: measurement UI — eval report, paging, benchmark arms
  - #27 — S12: eval report and sign-off screens with their specs
  - #28 — S12: hillclimb and inference-usage screens with their specs
  - #32 — publish the SPEC_V2 studio design pack at conveyor.nonagentic.ai/design
  - … and 13 more in the issue registry.
- This document's published page: `docs/design/docs/output-01a22b59-a99f-722f-ad53-64a13b6b989e.html`.
