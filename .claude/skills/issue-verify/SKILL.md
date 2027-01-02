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

**MCP route (preferred when the conveyor MCP is connected).** Push the head, then read the PR's
required checks (`mcp__conveyor__github_pulls_checks`) and the PR workflow runs:
`mcp__conveyor__github_actions_runs_list` for `ci-public.yml` / `pr-static.yml`, and
`mcp__conveyor__github_actions_runs_get` / logs for a failure. The static checks and the full
compile/lint/tests are proved by the PR's checks and ci-public at project/tranche integration,
`merge_group` and `push: main`. A `conveyor/gate-affected-local` commit status is a self-reported
note from another session, never evidence. If a session explicitly needs the hosted compile/lint
answer before the PR, dispatch `preflight.yml` manually with
`mcp__conveyor__github_workflows_dispatch` and read its conclusion with
`mcp__conveyor__github_actions_runs_get`: the newest run at the SHA decides; pending, cancelled,
red or another SHA is no verdict, and neither is a green run whose clippy step was skipped. It
proves format and lint only. The shell gate is the fallback and still the only route that runs the
static checks before the PR:

```bash
cd .worktrees/issue-N && git rev-parse HEAD
bash scripts/ci/gate-affected.sh   # static checks; no hosted preflight verdict is required
```

On success it writes the worktree's `conveyor-gate-ok` stamp. `GATE_PUBLISH_STATUS=1` also posts the
commit status. Commit first: tracked files that differ from HEAD refuse at check 0, and untracked
files are only named. An empty diff (`BASE=HEAD`) exits 0 with `NO STAMP`: nothing was judged.

The **compile/lint verdict** is not a local build and is not triggered by branch pushes:
ordinary PRs run the static-only `pr-static.yml`; full compile/lint/tests run in ci-public at
project/tranche integration, `merge_group` and `push: main`. `preflight.yml` is manual
`workflow_dispatch` only: `gh workflow run preflight.yml --ref <branch>` when you explicitly need
the hosted fmt + clippy answer, and read its conclusion once with a bounded check (≤10 min). It
writes no required status; it runs fmt + clippy only, with no test step and no service images
(#3332). The gate compiles nothing and runs no Rust test: it requires no hosted verdict, and names
the affected packages and the served-spec lock as not proved here.
`~/.claude/scripts/cargo-guard.py` is interactive-only on
m4 (debugger, local binary, bisect) and never a gate route for arbitrary compile.

Dispatch `conveyor-gate` to run it when the gate is long or the log will be large: the card
returns the command, the exit and the SHA, plus at most the first error block — the log never
enters this context. Run it inline when the answer is already known to be short.

- It is the diff-scoped pre-PR gate: the hosted clippy verdict, the names of the affected packages
  and of the tests that still expect a changed constant's old value, the migration version
  collision against `origin/main`, the migration-ledger name check and the static checks. It
  **refuses a branch whose merge with `origin/main` conflicts** (a branch behind main passes when
  `git merge-tree --write-tree` is clean, #3464) and runs the design-pack core invariants
  (`bash scripts/ci/design-pack.sh --core`: coverage schema, standards generation, action
  registry consistency) offline on every diff.
- **Main moving during a long run no longer refuses a clean branch.** Since #3464 check 1a admits
  a branch behind `origin/main` when its merge is clean and refuses only a real conflict, naming
  the conflicted paths; rebasing is no longer a precondition for starting the gate. **Checks run
  cheapest-first and fail fast**: 0 worktree equals HEAD, 1a base, 3/3b migrations,
  design-pack core invariants, check 5 statics, walk coverage, served-spec lock (named only), the clippy
  verdict, changed-constant tests (named only), affected packages (named only). Once any check
  fails, no later check runs. Check 2 ignores an array-literal growth whose old numbers are still
  present.
- `gate.sh` is the full gate, run locally (the remote gate wrappers were removed in
  conveyor#4369). The browser surfaces were removed with the studio mock UI; the design-pack
  checks run through `bash scripts/ci/design-pack.sh --core` (the PR-path data jobs and the
  `design_needed` predicate were removed in conveyor#4578).
- Docs/skills: `git diff --check`, every relative Markdown link resolves, and
  `python3 scripts/check-skills.py --check` when a skill or agent changed.
- Paste command, result and SHA. **The PR does not open until this exits 0 and writes the stamp.**
- `gate.sh` only (`gate-affected.sh` builds nothing): exit **75** with
  `GATE BUSY: both build slots held; waited Ns` is not a failing gate: the shared build queue was
  saturated for the bound (`CARGO_GUARD_TIMEOUT`, default 600 s). Do not retry in a loop — hand
  off, or wait on a condition, and report the bound you waited.

## 2. After a red run

- Check `main` first: if main is red on the same job, this issue is the messenger — record it, do
  not "fix" someone else's red.
- When main is red on the scheduled acceptance harness, load `conveyor-acceptance` — it states what that red run proves and what it does not.
- Otherwise **run the exact failing test locally first** through the route its scenario declares
  (the harness/script, or the affected crate's test); if you need the compile/lint verdict,
  `preflight.yml` is manual dispatch only (`gh workflow run preflight.yml --ref <branch>`), and
  full CI runs at project/tranche integration, `merge_group` and `push: main`.
  `~/.claude/scripts/cargo-guard.py` is interactive-only on m4 and never a gate route for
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
  ERD; an architecture change links its ADM artefact; the `delivery-governance` context is green;
- a unit delivering a WBS work package keeps its `wp:<node-uuid>` label through the merge;
- every CARRIED-BY-#9 part was re-checked on merged main;
- a deployment-gated/live or end-to-end part carries an independent verdict (`quality-manager` →
  `validator-deep` or `aa-pr-auditor`) — never the builder's own evidence.

A green CI check is not the DoD. If an item cannot be met, do not merge: hand off naming the gap.
The closure gate (`scripts/ci/issue_integrity.py`) reads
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
