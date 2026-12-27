---
name: conveyor-git
description: Use when committing or pushing on a conveyor lane — one coherent change per commit, the signed-off subject, the three sanctioned pushes, the pre-push check, and the recovery route for a failed commit or push.
---

# conveyor-git

One card for the local git act: what a commit is, what a push is, and where each failure goes.
The authority is `docs/plans/03-DELIVERY.md` § "Work and gate"; the branch, the PR and the merge
are `issue-deliver`'s. This card replaces a restated commit line in `issue-deliver` — when a step
here and a step there differ, this card wins for commits and pushes.

## Commit

- **One coherent change per commit.** A slice is a commit; a defect found mid-flight is another
  commit on the same branch, never a separate PR.
- **Subject:** `#N <verb>: <claim>` — the issue number (the anchor, task or legacy unit issue),
  a verb (`add`, `fix`, `test`, `docs`, `reword`), then one clause that states what the commit
  claims. On a work-package branch `wp/<project-key>-<wp8>-<slug>` (owner direction 2026-12-27,
  ADR 0043) tasks are commits on that one branch; a legacy in-flight lane keeps `#N` of its unit
  issue.
- **`Signed-off-by:` is mandatory.** Write every commit through the wrapper:
  `~/.claude/scripts/commit-with-retry.sh "<subject>"`. Never `--no-verify`; never `SKIP=` — both
  bypass the hooks that make the signoff and the secret scan real.
- **No unfinished subjects.** `wip`, `tmp`, `temp`, `partial` and `checkpoint` subjects, and any
  `fixup!` / `amend!` commit, must not be in a commit that leaves the machine: reword or squash
  them before the push, not after the rejection.
- **Exit 144 / `index.lock`:** exit 144 means the wrapper refused or the index was contended —
  re-run `commit-with-retry.sh`. For a bare `index.lock`, confirm no other git process is running
  (another worktree is not this branch), then retry once.

## The local hook chain

Install the checked-in hooks once per clone:

```bash
bash scripts/install-hooks.sh
```

It sets `core.hooksPath=.githooks` and installs:

- `.githooks/pre-commit` -> `scripts/ci/early-gate.sh` — offline static checks that take several
  seconds (shell and Python syntax under `scripts/ci`, actionlint when installed, the offline
  `merge_proven`/`commit_msg_signoff`/`board` fixtures); the wall time varies with machine load.
  A failing check refuses the commit and names itself; it also chains any shared
  `<git-common-dir>/hooks/pre-commit`.
- `.githooks/commit-msg` — refuses a message without a `Signed-off-by:` trailer.
- `.githooks/pre-push` — chains the shared `<git-common-dir>/hooks/pre-push` (the local secret
  scan).

Run `scripts/ci/push-check.sh` before every delivery push. It is a manual convenience, not a
gate: it is wired into no hook, no `early-gate` and no workflow, so nothing runs it for you.

The live `PreToolUse` guard `.claude/hooks/block-unfinished-push.py` shares its subject regex and
its denial strings, but the two do **not** resolve the same outgoing range. With neither an
upstream nor `origin/main` to bound the push, `push-check.sh` prints
`PUSH OK <branch> <sha> (no range resolved)` and exits 0, while the guard refuses the same push
with `no upstream or origin/main bounds the push`. A `push-check.sh` pass is therefore not proof
the guard will allow the push.

## Push — three kinds of event, never a save button

A push is a claim or a delivery, never a save button.

1. **The claim marker.** Empty (`git commit --allow-empty --signoff`), a unique nonce in the
   message, signed off, pushed **before** the work. This is the only push before the first slice.
2. **One push per completed slice**, after that slice's own check exited 0 **at that HEAD**. The
   push carries a finished, locally-checked slice — nothing less.
3. **The final PR head**, only if it moved after the last slice push.

Rules that hold across all three:

- Branch pushes run **no PR CI**: `ci-public.yml` triggers only on `pull_request`, `merge_group`
  and `push: main`, so there is no PR suite to see on a branch push — never push "to see CI".
  A push to `issue/**`, `lane/**` or `slice/**` **does** start `preflight.yml` automatically:
  it is the free GitHub-hosted compile/lint loop (no required status; fmt + clippy only, no
  test step, skipping docs/scripts-only diffs; the merge queue never waits on it), so the
  compile verdict arrives from the push you make anyway. `wp/**` is the target trigger for
  work-package branches (owner direction 2026-12-27, ADR 0043) and lands with the gate-wiring
  lane (#3832); until then push the transitional `issue/<anchor>-<slug>` branch or dispatch
  `preflight.yml` with `--ref`.
- **never force-push**: a rejected push is a fetch, not a rewrite. Never push a scratch branch.
- After each push, verify the remote SHA and update the issue's Claim HEAD field.

## Before every delivery push

```bash
bash scripts/ci/push-check.sh
```

Capture the exit. If it refuses, it has named the unfinished commit — **fix the commits** (reword,
squash, sign off). Do not override it; the override is audited and is for a cause the check cannot
express, not for a `wip` it correctly caught.

## Stopping before the work is done

A pushed branch you will not resume is a **claim leak**: it tells every other session the work is
live. Post the `<!-- handoff -->` comment (`conveyor-lane-handoff`) naming the branch, its HEAD and
the one next step. Never leave a pushed branch without either a resumption or a handoff.

## Failure table

| Failure | Do this instead |
|---|---|
| non-fast-forward / `[rejected]` | fetch and **resume the same branch**; never force |
| push rejected because the branch is in the merge queue | dequeue (`dequeuePullRequest`), push the fixed commit, re-enqueue with `gh pr merge <n> --auto` only when `pr_state.py` shows no blockers; load `queue-operations` |
| early-gate refusal (`FAIL: shell syntax` / `FAIL: python syntax` / `FAIL: fixture …` from `.githooks/pre-commit`) | run `bash scripts/ci/early-gate.sh` to see the named check, fix that defect, then retry the same commit; never `--no-verify` |
| exit `128` | remote or auth failed — name the exact failed command in the handoff |
| exit `144` | the retry wrapper refused; re-run `~/.claude/scripts/commit-with-retry.sh` |
| `index.lock` | confirm no other git process, then one retry |
| missing signoff / DCO | `git commit --amend --signoff` while the commit is still unpushed |
| a hook refusal | load `conveyor-refusals` for the sanctioned route |
| any cause not in this table | `dispatch conveyor-git-doctor` with the command, its stderr and the worktree |

## Never

- A `wip` / `fixup!` commit in a commit that leaves the machine.
- `--no-verify` or `SKIP=`.
- **never force-push** — on a fast-forward rejection, fetch and continue the same branch.
- A push "to see CI", a push of a scratch branch, or a push as a checkpoint.
- End a session on a pushed branch with neither a resumption nor a `<!-- handoff -->` comment.
