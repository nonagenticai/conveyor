---
document_id: "01a27589-f635-737a-b478-2516abb36a39"
version: 1
title: "Definition of done — SPEC V2 — the organisational operating model"
project: "SPEC-V2"
unit: ""
category: "definition-of-done"
published_at: "2026-12-14T17:33:27.800421+00:00"
---

# Definition of done — SPEC V2 — the organisational operating model

## Acceptance criteria

| Criterion | Verify |
|---|---|
| One file, `docs/SPEC_V2.md`, docs-only (`+1538 -0`) | the landing PR's file list recorded on #24 |
| 18 top-level sections | the section-count grep, recorded result 18 |
| D56–D60 recorded with their rulings | the §15.1 decision grep, recorded result at least 5 |
| Open questions 17–20 present and owned | the §15.2 question grep, recorded result at least 4 |
| Markdown integrity | the count on v1 PR #36 (archived): 39 tables, 451 rows, zero pipe-count mismatches |
| Review verdict | deep audit NO, four findings all fixed, fresh validator PASS |
| One PR closed #24 with a `Closes` line | #24's closure and the PR body |
| No code, schema, config, CI or migration change | the same file list |

## Evidence at completion

#24 is CLOSED. The reviewed blob `c5567f8` landed on main through the fresh docs PR from `issue/24-spec-v2-landing` (HEAD `c3b363b4`, the 2026-11-26 session recorded on the issue), changing one file, `+1538 -0`. The seed row reads `status: closed`, `measured_status: built`, tranche 0, `plan_status: active`. The acceptance commands for the record:

```text
git show origin/main:docs/SPEC_V2.md | grep -c '^## '
git show origin/main:docs/SPEC_V2.md | grep -cE 'D5[6-9]|D60'
git show origin/main:docs/SPEC_V2.md | sed -n '/^## 15\./,/^## Appendix A/p' | grep -cE '\b(17|18|19|20)\b'
```

The document has since been revised by later units — 2,041 lines in the current tree, still 18 top-level sections, carrying D67 and D68 — and those revisions are not part of this project's completion.

## Repo gate

The landing was docs-only, so the PR's CI is the verdict and no compile is required. The markdown-integrity count (39 tables, 451 rows, zero pipe-count mismatches) is the docs gate recorded at review. Any later edit to `docs/SPEC_V2.md` must re-pin `SPEC_V2_SHA256` or checks-shard reds; that rule applies to the unit that makes the edit, not to #24's merge.

## Merge and closure

One PR merged with a `Closes` line naming #24; #24 closed; the branch `issue/24-spec-v2-landing` deleted; no code, schema, config, CI or migration changed. The pre-issue v1 PR #36 (archived) is history: the adoption added #24 and the Closes line, and the 2026-11-26 fresh PR is the unit's counted merge.

## Links

- `docs/SPEC_V2.md` §12 and §15; #24; the seed row `SPEC-V2`.

## Notes

Reconstructed for standard v4 on 2026-11-28; the project's closed state is the record's.
