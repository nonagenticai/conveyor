---
name: conveyor-refusals
description: Use the moment a hook, guard or classifier refuses a command in this repository — the exact message, what it actually checked, and the sanctioned command that replaces it.
---

# conveyor-refusals

A refusal is a hook doing its job, not an obstacle to route around. Every row below is a message
measured in this repo's own sessions (2026-12-03..10): name the message, do what the hook's
sanctioned route says, and carry on. Re-issuing the refused command, or a variant of it, is the
failure the hook exists to stop.

## The catalog

| Refusal (verbatim) | What the hook checked | Do this instead |
|---|---|---|
| `BLOCKED: bare cargo test compiles locally.` | the command compiles Cargo outside the build guard (owner ruling 2026-11-07, no exception 2026-11-09) | the same command through the guard: `~/.claude/scripts/cargo-guard.py test <same args>`. The compile/lint verdict is the repo's `preflight.yml`, not a local build — see `rust-build` |
| `Refused: this reports success from a pipeline that threw the exit code away.` | a pipeline whose first stage's status is discarded by `\|` (`cmd \| tail`, `… && echo ok`) | keep the status: `set -o pipefail`, or capture `PIPESTATUS`, or run the command unwrapped and let its exit stand. Report the exit code you measured |
| `Blocked: sleep N followed by: <command>` | a bare `sleep` used as a wait | wait on a condition — `Monitor` with an until-loop (`until <check>; do sleep 2; done`); for a command you started, `run_in_background: true`. Never chain shorter sleeps |
| `nonagenticai/conveyor#NNNN was MERGED from \`<branch>\` and covers this work -- share 2 distinctive words: …` | a merged PR in the last 7 days whose title/body shares ≥2 distinctive words with the command | dispatch `conveyor-scout` for this issue before deciding: it returns `CLAIMABLE`, `RESUME`, `CLOSED` or `COLLIDED` naming the branch or PR that decides it. If it is this unit, the work is on `main` — report where and take the next real unit. If it is a different unit, say why and re-run with `FLEET_CLAIM_OVERRIDE="why this differs"` |
| `` `issue/<n>-<slug>` is already pushed … and claims this work -- share 2 distinctive words: …`` | a remote branch claims the unit you are about to create | dispatch `conveyor-scout`; for a real claim, resume it: fetch, work in a worktree on **that** branch, push to it. Never force-push, never create a parallel branch |
| `❌ Push blocked by the secret gate — see .local-ci-push.txt` | the pre-push secret scan (betterleaks, tier A) found a candidate in a commit being pushed | read `.local-ci-push.txt`; remove the secret from the commit (amend/rewrite the unpushed commit, rotate if it was real). Never `--no-verify` |
| `Permission … denied by the Claude Code auto mode classifier. Reason: [Production Reads]` / `[External System Writes]` | the command reads production or writes shared state this session's request did not name | stop and narrow: use the sanctioned read wrapper or the repo's own script for that data; if the ask genuinely needs it, record it as blocked in the handoff. Do not rephrase to slip past the classifier |
| `403 human_only_gate` / `409 the requester cannot decide their own gate` | a conveyor gate requires a human actor | global skill `conveyor-gate-approval`: the designated approver account, the change request and the decider — requester and decider must differ |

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
