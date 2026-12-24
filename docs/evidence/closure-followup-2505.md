# Closure follow-up — #2505 gate-affected.sh exit 0 at the #2505 head

Closure-followup evidence for closed issue **#2505** ("docs: bring four slice plans inside their
prose caps and close the stale approval.eval_id CCR note"), recorded by **#3371**. Static facts
were measured read-only on 2026-12-22; `bash scripts/ci/gate-affected.sh` is **NOT-RUN** under
static-only validation and is not claimed as a pass.

## Source issue and merge

| Fact | Value | Source |
|---|---|---|
| Issue | #2505 (closed) — unchecked DoD row: `- [ ] \`bash scripts/ci/gate-affected.sh\` exit 0 at the exact head.` | closed #2505 record |
| PR | #2523 "#2505 docs: four slices inside their caps and the CCR note closed" | PR #2523 |
| PR head | `ab8ead59e04d0ec9eb7b17f33ffa5d05b498e7da` | PR #2523 `headRefOid` |
| Merged | 2026-12-13T21:34:19Z, merge commit `e9d4079337b6485cb1fa629c45e87126b7bc36d1` | PR #2523 `mergedAt` / `mergeCommit` |
| Gate script | `scripts/ci/gate-affected.sh` | committed tree |

## Static facts measured (2026-12-22)

Measured in the worktree at head `03f7eeb2cdd0d07272472eb83dd9d3de35eac31f` (a merge of
`origin/main` `0dac9c8864d3883ff3784bea8bc9f2ce9a45bdb9` plus the lane commits):

| Check | Result |
|---|---|
| S07 narrative prose (cap 1,800) | **1,758** words — inside cap |
| S08 narrative prose (cap 2,400) | **2,297** words — inside cap |
| S09 narrative prose (cap 1,800) | **1,608** words — inside cap |
| S11 narrative prose (cap 1,800) | **1,652** words — inside cap |
| `docs/plans/00-INDEX.md` CCR note | `CCR 5 closed by 0026_s19_eval` present **2** times; stale phrases `carried, not fixed`, `one **open CCR**`, `CCR 5 remains open` absent |
| `migrations/0026_s19_eval.sql` | `ALTER TABLE approval ADD COLUMN eval_id uuid;` at line 44; `CREATE UNIQUE INDEX uq_appr_eval_pending` at line 48 |

The prose counts were measured with the contract's pipeline from #2505 (`python3 -I` word count
over the file after stripping front-matter and fenced blocks and dropping `|` table rows).

## Gate result — NOT-RUN (blocked)

Required: `bash scripts/ci/gate-affected.sh` runs at a head carrying #2505's work (the PR #2523
merge `e9d4079337b6485cb1fa629c45e87126b7bc36d1` or a follow-up head carrying the same changes),
exits 0, and its result, exit code and head sha are recorded here.

**Status: NOT-RUN (blocked).** The gate is the diff-scoped local gate mirroring CI (`cargo`
compile/clippy/nextest, served-spec lock build, design-pack build, PostgreSQL 19/Redis/Docker
services and the repository test suites). Static-only validation forbids cargo compilation,
database/Docker/Redis/service starts and app execution, so the gate was not run and no exit code
is recorded. Missing:

- The full `bash scripts/ci/gate-affected.sh` output at a head carrying #2505's changes,
- Its exit code (required: 0),
- The exact head sha the run executed at.

No `gate-affected.sh` exit 0 was recorded for PR #2523's head `ab8ead59e04d0ec9eb7b17f33ffa5d05b498e7da`
or its merge `e9d4079337b6485cb1fa629c45e87126b7bc36d1` in the closed #2505 record or PR comments
read on 2026-12-22.

## Status

`@verify=CF-2505.1` — **NOT-RUN (blocked)**: the static cap, CCR and migration facts are verified,
but `bash scripts/ci/gate-affected.sh` exit 0 at the exact head requires a real service/test run
that is out of scope in static-only validation and is not claimed.
