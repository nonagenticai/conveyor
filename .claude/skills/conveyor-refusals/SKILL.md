---
name: conveyor-refusals
description: Use the moment a hook, guard or classifier refuses a command in this repository — the exact message, what it actually checked, and the sanctioned command that replaces it.
---

# conveyor-refusals

A refusal is a hook doing its job, not an obstacle to route around. Every row below is a message
measured in this repo's own sessions (2026-12-03..10): name the message, do what the hook's
sanctioned route says, and carry on. Re-issuing the refused command, or a variant of it, is the
failure the hook exists to stop.

**Project PR lineage — owner direction 2026-12-28 (supersedes ADR 0043's work-package PR rule).**
New work is one project = one PR: the project's work packages are commits or nested `task` issues
inside its one PR (anchor issue `work-package` + `wp:<uuid>`; a task never owns a branch or PR,
`task_pr_forbidden`; a second PR for the same project or the same `wp:<uuid>` is
`duplicate_work_package_pr`). Legacy in-flight pre-2026-12-27 lanes keep the `issue/<n>-<slug>`
protocol and are grandfathered. The branch-shape rows below still describe the live hooks until
the gate-wiring lane (#3834) accepts `wp/**`; until then an anchor lane uses the transitional
`issue/<anchor>-<slug>` branch. See `docs/decisions/0043-work-package-pr-lineage.md`.

**Hierarchical branch model — ADR 0044 (2026-12-27).** `main` ← `tranche/<n>-<slug>` ←
`project/<KEY>` ← `wp/<project-key>-<wp8>-<slug>` ← task commits. A work package branch merges
into `project/<KEY>` with no PR of its own; the project's one PR (`project/<KEY>`) targets
`tranche/<n>-<slug>` with `Rolls-up: project <KEY>` (owner direction 2026-12-28: one PR per
project); a `tranche/<n>-<slug>` roll-up targets `main` with
`Rolls-up: tranche <n>`; a `task/...` branch is refused; `--squash` is allowed only when the PR
base is not `main`. See `docs/decisions/0044-hierarchical-branch-merge-ci.md`.

## The catalog

| Refusal (verbatim) | What the hook checked | Do this instead |
|---|---|---|
| `BLOCKED: bare cargo test compiles locally.` | a compiling Cargo command bypassed the 2026-11-20 direction (no Rust compilation on local hardware; owner direction 2026-11-20 supersedes the earlier build-guard route) | the compile/lint verdict is the repo's `preflight.yml`: push the branch (`issue/**`, `lane/**`, `slice/**` trigger it automatically) or `gh workflow run preflight.yml --ref <branch>`, then read one bounded conclusion (≤10 min). `~/.claude/scripts/cargo-guard.py` is interactive-only on m4 (debugger, local binary, bisect), never a gate route — see `rust-build` |
| `Refused: this reports success from a pipeline that threw the exit code away.` | a pipeline whose first stage's status is discarded by `\|` (`cmd \| tail`, `… && echo ok`) | keep the status: `set -o pipefail`, or capture `PIPESTATUS`, or run the command unwrapped and let its exit stand. Report the exit code you measured |
| `Blocked: sleep N followed by: <command>` | a bare `sleep` used as a wait | wait on a condition — `Monitor` with an until-loop (`until <check>; do sleep 2; done`); for a command you started, `run_in_background: true`. Never chain shorter sleeps |
| `nonagenticai/conveyor#NNNN was MERGED from \`<branch>\` and covers this work -- share 2 distinctive words: …` | a merged PR in the last 7 days whose title/body shares ≥2 distinctive words with the command | dispatch `conveyor-scout` for this issue before deciding: it returns `CLAIMABLE`, `RESUME`, `CLOSED` or `COLLIDED` naming the branch or PR that decides it. If it is this unit, the work is on `main` — report where and take the next real unit. If it is a different unit, say why and re-run with `FLEET_CLAIM_OVERRIDE="why this differs"` |
| `` `issue/<n>-<slug>` is already pushed … and claims this work -- share 2 distinctive words: …`` | a remote branch claims the unit you are about to create | dispatch `conveyor-scout`; for a real claim, resume it: fetch, work in a worktree on **that** branch, push to it. A work-package branch `wp/<project-key>-<wp8>-<slug>` is the same rule: resume the project's one PR/`wp:` branch. Never force-push, never create a parallel branch |
| `❌ Push blocked by the secret gate — see .local-ci-push.txt` | the pre-push secret scan (betterleaks, tier A) found a candidate in a commit being pushed | read `.local-ci-push.txt`; remove the secret from the commit (amend/rewrite the unpushed commit, rotate if it was real). Never `--no-verify` |
| `Permission … denied by the Claude Code auto mode classifier. Reason: [Production Reads]` / `[External System Writes]` | the command reads production or writes shared state this session's request did not name | stop and narrow: use the sanctioned read wrapper or the repo's own script for that data; if the ask genuinely needs it, record it as blocked in the handoff. Do not rephrase to slip past the classifier |
| `403 human_only_gate` / `409 the requester cannot decide their own gate` | a conveyor gate requires a human actor | global skill `conveyor-gate-approval`: the designated approver account, the change request and the decider — requester and decider must differ |
| `Refused: a shell loop that sleeps on `gh` …` | `block-session-thrash.py`: a `for … $(seq) … gh … sleep` poll loop — 52 of 72 sessions spent their budget here | `Monitor` with an until-condition, `run_in_background: true`, or one bounded check and leave. Never re-shape the loop |
| `Refused: this waits on nothing …` | `block-session-thrash.py`: a `sleep` with only a filler (`echo`, `true`) after it | name the condition and wait on it with `Monitor`; a `sleep 2 && <real command>` is still allowed |
| `REFUSED: \`issue/<n>-<slug>\` claims conveyor#N, which is not ready` | `block-unready-claim.py`: the unit's content contract has gaps (`board.py --contract` refuses it) at the moment a lane is created | repair it: `python3 scripts/ci/ready_repair.py --repo <owner/name> --issue N` prints the derived fixes and the human items; edit the body until `board.py --contract N` exits 0. A deliberate exception carries `DOR_OVERRIDE="why"` (logged) |
| ``REFUSED: `wp/<project-key>-<wp8>-<slug>` is not a ready work-package claim`` | `block-unready-claim.py` (ADR 0043): the work-package claim check (`scripts/ci/work_package_claim.py`) refuses the branch — no open `work-package` anchor (`work-package` + `wp:<uuid>`), a project-key/wp8 mismatch, or the sequencing gate is in force and the work package is outside the active tranche's accepted scope baseline | claim a work-package anchor with a branch that resolves to it: `python3 scripts/ci/work_package_claim.py --repo nonagenticai/conveyor --ref <branch>` names the gaps (exit 0 ready). A deliberate exception carries `DOR_OVERRIDE="why"` (logged) |
| `Refused: this exact command would run its N time …` | `block-session-thrash.py`: the same command 8 times among the last 12 Bash calls | change the input, read the file once, or `Monitor`. A justified repeat carries `THRASH_OVERRIDE="why"` and is logged |
| `GATE BUSY: both build slots held; waited Ns` (exit 75) | `gate-affected.sh`/`gate.sh`: the machine-wide build queue was saturated for the bound | not a failing gate: hand off or wait on a condition. Never retry in a loop; the default bound is 600 s |
| ``Commit denied: `<shared root>` is the shared root checkout, and another session's branch may be checked out there.`` | `block-shared-root-commit.py`: a `git commit` (or `commit-with-retry.sh`) targets this repo's shared root checkout instead of a worktree | claim an issue and work in `.worktrees/issue-<n>` (new work: `.worktrees/wp-<wp8>`): `git worktree add -b issue/<n>-<slug> .worktrees/issue-<n> origin/main`, then commit there. Never commit in the shared root |
| ``PR denied: head `<branch>` must be `issue/<n>-<slug>`, `wp/<project-key>-<wp8>-<slug>`, `project/<KEY>` or `tranche/<n>-<slug>` `` | `block-unissued-pr.py`: a `gh pr create` whose head matches no hierarchy shape (`lane/*`/`slice/*` included) | use a hierarchy branch: legacy `issue/<n>-<slug>` → `main`, work package `wp/<project-key>-<wp8>-<slug>` → `project/<KEY>` (ADR 0043/0044), `project/<KEY>` → `tranche/<n>-<slug>` with `Rolls-up: project <KEY>`, `tranche/<n>-<slug>` → `main` with `Rolls-up: tranche <n>` |
| ``PR denied: head `<branch>` must target `<expected>`, not `<base>` (`wrong_base`).`` | `block-unissued-pr.py`: the PR base breaks the ADR 0044 hierarchy | target the parent branch: `wp/...` → `project/<KEY>`, `project/<KEY>` → `tranche/<n>-<slug>`, `tranche/<n>-<slug>` → `main`, legacy `issue/<n>-<slug>` → `main`; pass `--base <parent>` when `gh pr create` would default to `main` |
| ``PR denied: head `<branch>` is a project/tranche roll-up and its body must carry `Rolls-up: ...` (`rollup_marker_missing`).`` | `block-unissued-pr.py`: a roll-up PR body lacks the matching `Rolls-up:` marker | add `Rolls-up: project <KEY>` (project roll-up) or `Rolls-up: tranche <n>` (tranche roll-up) to the PR body; a roll-up carries no `Closes #<unit>` |
| ``PR denied: `<branch>` is a task branch (`task_branch_forbidden`).`` | `block-unissued-pr.py`: a `task/...` branch head owns a PR | a task is a commit in the project's PR (or a nested `task` issue closed by it); never a branch or PR |
| ``PR denied: a `wp/` head must close its work-package anchor issue ...`` | `block-unissued-pr.py` (ADR 0043): a `wp/` head whose body closes no `work-package` + `wp:<uuid>` anchor matching the branch wp8 and project key | close the anchor with `Closes #<anchor>` in the body (plus one `Closes #<task>` per task); `block-unissued-pr.py` accepts the head once the anchor resolves |
| ``PR denied: issue #<n> is a task; a task never owns a PR (`task_pr_forbidden`).`` | `block-unissued-pr.py` (ADR 0043): a PR whose issue (a `wp/` body closing only a `task` issue, or a legacy `issue/<task#>-*` head) is a `task` issue | commit the task in its project's PR (`project/<KEY>`, owner direction 2026-12-28) or on its work-package branch (`wp/<project-key>-<wp8>-<slug>`, ADR 0043) or nest it under the anchor as a sub-issue and close it with `Closes #<task>` in the PR body |
| ``PR denied: `gh pr merge --squash` is not allowed on `main`.`` | `block-pr-flags.py`: `--squash` on a PR whose base is `main` (the merge queue squashes on the latest base) | enqueue with `gh pr merge <n> --auto`; `--squash` is allowed only when the PR base is not `main` (a `project/<KEY>` or `tranche/<n>-<slug>` roll-up) |
| ``REFUSED: `<branch>` is a roll-up branch the programme record does not admit ...`` | `block-unready-claim.py`: creating `project/<KEY>` or `tranche/<n>-<slug>` when the record says the project/tranche is not active and the branch does not exist | create the roll-up branch only when the record says the project/tranche is active (no order gap) or the branch exists; `branch_model.py order --record ... --project <KEY>` / `--tranche <n>` names the gap |
| `duplicate_work_package_pr` (work-package lineage contract, `scripts/ci/work_package_lineage.py:lineage_verdict`) | a second PR for the same project or naming the same `wp:<uuid>` work package | one PR per project (owner direction 2026-12-28): add the commits to the project's one PR, or resume it; never open a parallel PR |
| `task_pr_forbidden` (work-package lineage contract, `scripts/ci/work_package_lineage.py:lineage_verdict`) | a `task` issue (`task` + `wp:<uuid>`) owning its own branch or PR | land the task as a commit in the project's PR or a nested sub-issue; the project PR carries `Closes #<task>` |
| ``PR denied: the body carries no `Closes #<n>` (or `Fixes`/`Resolves`).`` | `block-unissued-pr.py`: the PR body names no closing issue reference | add `Closes #<n>` (or `Fixes`/`Resolves #<n>`) to the body; one PR closes exactly one issue |
| `PR denied: the body is missing the delivery-contract heading(s) ...` | `block-unissued-pr.py`: the body omits one of the four delivery-contract headings `scripts/ci/pr_contract.py` reads | copy the `User story`, `Acceptance criteria`/`Parts and acceptance criteria`, `Definition of ready` and `Definition of done` sections from the issue and PR template; validate with `python3 scripts/ci/pr_contract.py`. A human override is `CONVEYOR_PR_GATE=off` |
| ``PR denied: branch `<branch>` closes #<n> but its own commits carry a claim commit for #<m>.`` | `block-unissued-pr.py`: `git log origin/main..<head>` carries `claim: conveyor#<m>` for an issue the body does not close, so the branch is carrying another unit's work. Measured 2026-12-22 on PR #3357, which carried #3318's commits under `Closes #3352` and passed every guard on declared form | rebuild the branch off `origin/main` and carry only this unit's commits (`git rebase --onto origin/main <the last own commit>` or a fresh branch plus cherry-pick). A lane that legitimately closes several issues must declare each with its own `Closes #<n>` line — that is what makes a consolidation lane's claims legitimate, and a claim reachable from `origin/main` never fires because the range excludes it |
| ``Lane denied: N active lane(s) at the cap of <cap>; creating `issue/<n>-<slug>` would make one more.`` | `block-over-cap-lane.py`: a new `issue/<n>-*` branch at or above the owner's WIP cap (`scripts/ci/wip.py` `LANE_CAP`, fifty) | wait until the count is below the cap, or reap a dead lane with `aa-board-janitor`. A deliberate exception re-runs with `WIP_OVERRIDE="<why this lane is admitted>"` (appended to `~/.claude/wip-overrides.log`) |
| `PR denied: no local gate stamp in this worktree.` | `block-ungated-pr.py`: `gh pr create` in conveyor before `gate-affected.sh` passed at this HEAD (no `conveyor-gate-ok` stamp) | run `bash scripts/ci/gate-affected.sh` at this HEAD; a pass writes the stamp. A deliberate override states `GATE_OVERRIDE="why, in a sentence"` in the same command (audited) |
| `PR denied: the gate passed a different commit.` | `block-ungated-pr.py`: the worktree's gate stamp names another SHA than HEAD | run `bash scripts/ci/gate-affected.sh` at this HEAD to rewrite the stamp, or state an audited `GATE_OVERRIDE="why, in a sentence"` |
| `PR denied: the gate stamp is stale.` | `block-ungated-pr.py`: the gate stamp at this HEAD is older than the TTL (`TTL_SECONDS = 1800`, thirty minutes) | re-run `bash scripts/ci/gate-affected.sh` at this HEAD before opening the PR, or state an audited `GATE_OVERRIDE="why, in a sentence"` |
| ``git commit denied: no `Signed-off-by:` trailer.`` | `block-unsigned-commit.py`: a `git commit` will not carry a `Signed-off-by:` trailer (DCO 1.1 is step `id: dco` in the `policy` job, required through `checks`; not a standalone required context) | add `--signoff` (`-s`) or write through `~/.claude/scripts/commit-with-retry.sh "<msg>"`, which signs off by default |
| `FAIL: shell syntax: <file>` / `FAIL: python syntax` / `FAIL: fixture <name>` | `.githooks/pre-commit` -> `scripts/ci/early-gate.sh`: the offline static gate (takes several seconds; the wall time varies with machine load — shell/Python syntax, actionlint when installed, the committed offline fixture suites) refused the commit. Install once per clone with `bash scripts/install-hooks.sh` | fix the named defect, verify with `bash scripts/ci/early-gate.sh`, then retry the same commit. Never `--no-verify` |
| ``PR denied: `--draft` is not allowed; open the PR non-draft only when the declared gate is green (a draft PR to probe CI spends the 2-run budget).`` | `block-pr-flags.py`: `gh pr create --draft` (or `-d`) | open the PR without `--draft` once `issue-verify` has signed the head off |
| ``PR merge denied: `--squash` is not allowed on `main`.`` | `block-pr-flags.py`: `gh pr merge --squash` (or `-s`) on a PR whose base is `main`; the merge queue squashes on the latest base | enqueue with `gh pr merge <n> --auto` (no `--squash`, no `--delete-branch`); delete the branch separately after the merge. A `project/<KEY>`/`tranche/<n>-<slug>` roll-up (base not `main`) may use `--squash` |
| ``PR merge denied: `--delete-branch` is not allowed on the queue repo.`` | `block-pr-flags.py`: `gh pr merge --delete-branch` (or `-d`) is rejected on a merge-queue repo | enqueue with `gh pr merge <n> --auto`; delete the branch separately after the merge with `git push origin --delete <branch>` |
| ``REFUSED: `gh issue close #<n>` ... a `unit` issue closes only with a MERGED linked PR.`` | `block-unmerged-close.py`: `gh issue close <n>` or `gh issue edit <n> --state closed` (or `-s closed`) on a `unit` issue whose linked closing PRs contain no MERGED PR | open/merge the PR carrying `Closes #<n>`; or close on recorded evidence with the audited prefix `CLOSE_OVERRIDE="<why: cmd exit 0 at main@<sha>>" gh issue close <n>` (logged to `~/.claude/close-overrides.log`) |
| `Refused: git push carries unfinished commits — a push is not a checkpoint.` | `block-unfinished-push.py`: the outgoing range carries a `wip`/`tmp`/`temp`/`partial`/`checkpoint`/`fixup!`/`amend!` subject | finish or squash the named commits, then `bash scripts/ci/push-check.sh`. For a cause the table cannot express, `PUSH_OVERRIDE="why"` (logged); anything else `dispatch conveyor-git-doctor` |
| `Refused: the index has unmerged paths — resolve the merge before pushing.` | `block-unfinished-push.py`: the index has unmerged entries | resolve the conflict locally, re-run the exact failing test, then `bash scripts/ci/push-check.sh` |
| `Refused: cannot verify this push` | `block-unfinished-push.py`: the outgoing range cannot be bounded — no git remote, or a remote that HAS recorded refs but none of them resolves to a default branch — so the hook refuses rather than certify a push it never looked at. The manual gate `scripts/ci/push-check.sh` refuses the same states with the same cannot-verify verdict: it discovers its base the way the hook does, so the two agree, and the vacuous `PUSH OK (no range resolved)` pass is gone. A first push — a remote with no recorded ref at all — is CHECKED against its whole history, not refused | make the base resolvable without hard-coding a branch name — `git fetch origin` (every ref), then `git branch --set-upstream-to=origin/<the remote's default> <branch>`. `git fetch origin main` is **not** a general repair: it fails with `fatal: couldn't find remote ref main` in a `master`-default repository. If the push is deliberate, `PUSH_OVERRIDE="why"` (logged); otherwise `dispatch conveyor-git-doctor` |
| `cannot read the outgoing commits` | `block-unfinished-push.py`: a range resolved but `git log` on it failed, so the hook refuses instead of waving the push through | re-run the range by hand — `git log --oneline @{u}..HEAD`, else `git log --oneline origin/main..HEAD` — to see the git error, fix it, then retry. A cause the table cannot express goes to `dispatch conveyor-git-doctor` |

## Command failures that are not refusals

Measured in the same 72 sessions. These are CLI errors, not gates: the route is a different
command, not an override.

| Failure (verbatim, first line) | What actually happened | Do this instead |
|---|---|---|
| `Found N matches of the string to replace, but replace_all is false` (87) | the anchor is not unique | anchor a unique multi-line span (≥3 lines of context), or pass `replace_all` when every match is the change |
| `Unknown JSON field: "isInMergeQueue"` / `"mergeQueueEntry"` (31) | `gh pr view --json` has no queue field; the error lists the valid ones | read `mergeable` and `mergeStateStatus`, or `python3 scripts/ci/pr_state.py <pr>` for the queue entry |
| `Working directory "…" no longer exists` (32) | the worktree was reaped under you | use absolute paths and `git -C <repo>`; never rely on a remembered cwd |
| `sed: 1: ",+3p": invalid command code` (18) | GNU relative-range syntax on BSD `sed` | an explicit range (`sed -n 'N,Mp'`) or `awk` |
| `File content (N KB) exceeds maximum allowed size` (9) | the whole file was requested | `Read` with `offset`/`limit`; never the whole `SPEC_V2.md` |
| `File has been modified since read` (9) | another session or a formatter moved the bytes | re-read the exact region, then edit |

## After a failed `Edit`

`String to replace not found in file` means the bytes moved, not that the edit is wrong. Re-read the
exact region (`Read` with `offset`/`limit`), anchor on a unique multi-line span rather than a short
line, and diagnose the file at `origin/main` when your worktree may be behind. Never retry the same
`old_string` — it will fail the same way.

`No changes to make: old_string and new_string are exactly the same` (13 measured) is not a failed
edit but a no-op one: the file already reads that way. Re-read the region and change the value you
actually want changed — never re-issue the same pair.

## Never

- Re-issue a refused command with small rewrites to get past the hook.
- Treat a classifier deny as a permission bug; it names the act, and the narrow sanctioned route
  exists for every one of them.
- End the session on a refusal without the `<!-- handoff -->` comment (`conveyor-lane-handoff`).
