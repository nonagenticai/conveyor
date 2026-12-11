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
- **Subject:** `#N <verb>: <claim>` — the issue number, a verb (`add`, `fix`, `test`, `docs`,
  `reword`), then one clause that states what the commit claims.
- **`Signed-off-by:` is mandatory.** Write every commit through the wrapper:
  `~/.claude/scripts/commit-with-retry.sh "<subject>"`. Never `--no-verify`; never `SKIP=` — both
  bypass the hooks that make the signoff and the secret scan real.
- **No unfinished subjects.** `wip`, `tmp`, `temp`, `partial` and `checkpoint` subjects, and any
  `fixup!` / `amend!` commit, must not be in a commit that leaves the machine: reword or squash
  them before the push, not after the rejection.
- **Exit 144 / `index.lock`:** exit 144 means the wrapper refused or the index was contended —
  re-run `commit-with-retry.sh`. For a bare `index.lock`, confirm no other git process is running
  (another worktree is not this branch), then retry once.

## Push — three kinds of event, never a save button

A push is a claim or a delivery, never a save button.

1. **The claim marker.** Empty (`git commit --allow-empty --signoff`), a unique nonce in the
   message, signed off, pushed **before** the work. This is the only push before the first slice.
2. **One push per completed slice**, after that slice's own check exited 0 **at that HEAD**. The
   push carries a finished, locally-checked slice — nothing less.
3. **The final PR head**, only if it moved after the last slice push.

Rules that hold across all three:

- Branch pushes run **no CI** (the workflows trigger on `pull_request` and `push: main`). Never
  push "to see CI" — there is nothing to see.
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
