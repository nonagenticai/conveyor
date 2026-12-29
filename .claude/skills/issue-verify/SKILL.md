---
name: issue-verify
description: Prove a conveyor PR head actually meets its issue — the declared gate at the exact SHA, after a red run, the Definition-of-done gate, the independent verdict for live or gated parts, and the one bounded wait. Use after the work is on the branch and before `issue-deliver` merges it.
---

# issue-verify

`issue-deliver` owns the GitHub mutations (branch, PR, merge). This card owns the judgement: what
must be true before that merge is honest. The authority is `docs/plans/03-DELIVERY.md`.

Load `bdd-delivery` for the DoR/DoD vocabulary and `rust-build` when a gate compiles Rust. When a
gate refuses you, `conveyor-refusals` names the sanctioned route.

## 1. The declared gate, at the exact head

```bash
cd .worktrees/issue-N && git rev-parse HEAD
GATE_AFFECTED_REMOTE=m1 bash scripts/ci/gate-affected.sh   # on m4: run the gate on m1 over tailnet
```

`GATE_AFFECTED_REMOTE=<ssh-host>` routes the gate to a private target there (ephemeral PostgreSQL
19 + Redis, one gate at a time) and returns its exact exit code; on success the wrapper writes the
worktree's `conveyor-gate-ok` stamp. A normal run without the variable stays local, and
`--self-test`/`--walk-check`/`--check-report-selftest` always stay local.

The **compile/lint verdict** is the repo's `preflight.yml`, not a local build: a push to
`issue/**`, `lane/**` or `slice/**` runs it automatically (or `gh workflow run preflight.yml
--ref <branch>`), and you read its conclusion once with a bounded check (≤10 min). It writes no
required status; it runs fmt + clippy only, with no test step and no service images
(docs/scripts-only diffs skip without compiling; #3332). The diff-scoped tests run locally
via `scripts/ci/gate-affected.sh`; the PR test verdict is ci-public.
`~/.claude/scripts/cargo-guard.py` is interactive-only on
m4 (debugger, local binary, bisect) and never a gate route for arbitrary compile.
`gate-affected.sh` stays the repo's diff-scoped pre-PR gate (open question default: its internal
local compile route is the recorded contradiction with the 2026-11-20 direction — do not weaken
either gate).

Dispatch `conveyor-gate` to run it when the gate is long or the log will be large: the card
returns the command, the exit and the SHA, plus at most the first error block — the log never
enters this context. Run it inline when the answer is already known to be short.

- It is the diff-scoped pre-PR gate: clippy `--all-targets` on the affected crates, their tests,
  a changed constant's old value across the tests that still expect it, the migration version
  collision against `origin/main`, the migration-ledger name check, the stale-rlib retry. It
  **refuses a branch whose merge with `origin/main` conflicts** (a branch behind main passes when
  `git merge-tree --write-tree` is clean, #3464) and runs the design-pack data checks CI runs
  only when the diff touches a design input, pinned to the base commit (`PACK_DATA_PIN=1`).
- **Main moving during a long run no longer refuses a clean branch.** Since #3464 check 1a admits
  a branch behind `origin/main` when its merge is clean and refuses only a real conflict, naming
  the conflicted paths; rebasing is no longer a precondition for starting the gate. **Checks run
  cheapest-first and fail fast**: 1a base, 3/3b migrations,
  design-pack data, check 5 statics, walk coverage, served-spec lock (before clippy; a stale
  lock is regenerated in place and the refusal stops before the tests), clippy, changed-constant
  tests, then the affected-package suite. Once any check fails, no later check runs — a stale
  lock no longer costs the 3h45m test suite (measured 2026-12-20: #3149 failed check 1c after
  15235 s because it kept going). Check 2 ignores an array-literal growth whose old numbers are
  still present and runs only the matched test targets, not the reverse-dependency closure.
- `gate.sh` is the full gate; on m4, `GATE_FULL_REMOTE=m1 bash scripts/ci/gate.sh` (or
  `bash scripts/ci/gate-remote-full.sh --host m1`) runs it on m1 over tailnet with host
  PostgreSQL 19 + two Redis instances, bounded concurrency, required betterleaks 2.0.3 and one
  gate at a time, returning its exact exit code (the local Docker path stays the default). The
  browser surfaces are `bash scripts/ci/design-pack.sh --surfaces` (needs the pinned
  `playwright@1.62.1` in the checkout). They are path-gated on `design_needed`, not always:
  `classify` sets `design_needed` for design/documented paths, `design-precheck` is the fast
  subset and `design-pack` the full pack; both skip on non-design diffs.
- Docs/skills: `git diff --check`, every relative Markdown link resolves, and
  `python3 scripts/check-skills.py --check` when a skill or agent changed.
- Paste command, result and SHA. **The PR does not open until this exits 0.**
- Exit **75** with `GATE BUSY: both build slots held; waited Ns` is not a failing gate: the
  shared build queue was saturated for the bound (`CARGO_GUARD_TIMEOUT`, default 600 s). Do not
  retry in a loop — hand off, or wait on a condition, and report the bound you waited.

## 2. After a red run

- Check `main` first: if main is red on the same job, this issue is the messenger — record it, do
  not "fix" someone else's red.
- When main is red on the scheduled acceptance harness, load `conveyor-acceptance` — it states what that red run proves and what it does not.
- Otherwise **run the exact failing test locally first** through the route its scenario declares
  (the harness/script, or the affected crate's test); the compile/lint verdict is `preflight.yml`
  — push the branch or `gh workflow run preflight.yml --ref <branch>` and read its conclusion
  once. `~/.claude/scripts/cargo-guard.py` is interactive-only on m4 and never a gate route for
  arbitrary compile. Never push a fix for a red test you have not run. Then push the same branch
  — a second run is legitimate.
- Red twice → `status:blocked`, a plain `Blocker: #N` line, an owned dated register row or coach
  card — then the handoff. Stop pushing.

## 3. The Definition-of-done gate — before merge, at the PR head

- every scenario key (its `@verify` id) in the issue maps to a row in the PR's evidence table with
  the command, its result and the sha; a scenario with no row, or a row with no
  command → result → sha, is an open DoD item;
- the gate passed at that exact sha;
- the six INVEST rows still hold: no new `blocked-by`, the diff stays inside the unit's files,
  every scenario ran, none skipped;
- a PR touching `migrations/**` regenerated `docs/design/architecture/data-entities.json` and the
  ERD (`python3 scripts/check-data-architecture.py --write`); an architecture change links its ADM
  artefact; the `delivery-governance` context is green;
- a unit delivering a WBS work package keeps its `wp:<node-uuid>` label through the merge;
- every CARRIED-BY-#9 part was re-checked on merged main;
- a deployment-gated/live or end-to-end part carries an independent verdict (`quality-manager` →
  `validator-deep` or `aa-pr-auditor`) — never the builder's own evidence.

A green CI check is not the DoD. If an item cannot be met, do not merge: hand off naming the gap.
The closure gate (`scripts/ci/issue_integrity.py`, `.github/workflows/issue-integrity.yml`) reads
the same evidence after merge and reopens a post-2026-11-28 `unit` whose DoD/scenario contract
gaps remain; a `NOT_PLANNED` closure needs an explicit recorded disposition (`03-DELIVERY.md`
§ Closure rule). A merged unit is still not done until its merge is proven live:
`python3 scripts/ci/issue_integrity.py --issue N --event closed` prints `NOT DONE` with the reason
until a complete live corpus passed on a version that contains it.

## 4. One bounded wait

- An enqueued PR, a dated blocker and a dispatched preflight need no supervision.
- Wait once, for at most **10 min**, with the repository's own instrument:

  ```bash
  python3 scripts/ci/pr_state.py <pr> --wait 600
  ```

  It reads classic protection plus the ruleset (live ruleset 27178695 carries only the merge
  queue), prints **one** report and exits `0` clean/queued, `1` for a blocker waiting cannot
  clear (a failed context, a conflict, an UNMERGEABLE queue entry) or `124` at the deadline. `Monitor` with an until-loop is the fallback for a condition it does not report
  (a deployed digest, a `/health`).
- Dispatch `conveyor-ship` with the PR number when the wait is long or the failure log is large;
  it performs the one bounded wait and returns the verdict without the log entering this context.
- Never `gh pr checks` in a shell loop, never `gh run watch`, never a bare `sleep`.
- After the check: merge (via `issue-deliver`) or hand off. Both are complete outcomes.

## Never

- Open the PR from this card — that is `issue-deliver`'s step, and the PR body carries this
  evidence.
- Iterate in CI / push to probe; run the exact failing test locally first.
- Claim a scenario ran when its row has no command and result.
