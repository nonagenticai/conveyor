---
name: conveyor-lane-handoff
description: Use before stopping work on a conveyor issue for any reason — a wait, a block, a red run, the end of a session — and when resuming from another session's handoff. Produces the mandatory `<!-- handoff -->` comment from measured facts, never a verbal status.
---

# conveyor-lane-handoff

The next session reads the latest handoff comment first. A session that dies without one forces it
to re-derive everything — measured 2026-12-03..10: seven of the eight most recent sessions stopped
mid-flight and only one left a clean handoff.

## When

Write it **before** you stop, always:

- you are waiting on CI, a queue entry, a build or another unit (after **one** bounded check of at
  most 10 minutes — an enqueued PR needs no supervision);
- a gate refuses you and the sanctioned route needs something you do not have;
- you are ending the turn, the session, or the context window, mid-unit.

Post it as a comment on the issue (`gh issue comment N --body-file -`). A status paragraph in your
reply is not a handoff.

## The comment (from `docs/plans/03-DELIVERY.md` § Handoff)

```markdown
<!-- handoff -->
**State:** HEAD <sha> · PR #<n|none> · CI <conclusion|not-run>
**Done:** <what is on the branch, with evidence>
**Next:** <exactly one step>
**Blocked:** <none | issue # / decision / credential> · register <row id> owner <owner> review <review_at> | coach card <id>
**Gate:** `<exact command>` → <exit/result at this sha>
```

- **State** is measured: `git rev-parse HEAD`, `gh pr view <n>`, `gh pr checks <n>`. Not "probably".
- **Done** carries the evidence that makes it true (command → result → sha), not a summary.
- **Next** is exactly one step. Two next steps means the unit was not thought through.
- **Blocked** names an owned, dated record. A blocker held only in a comment is not managed —
  open the register row (`pmo-lead`) or the coach card (`kanban-coach`).
- **Gate** is the command and the exit at this sha. If the gate did not run, say `not-run` and why.

## Then, for the human

When the work is reported in the conversation (not the issue), keep it lane-scoped and short:

- **DONE** — the branch and what landed on it, with the verification command and its result.
- **NEXT (this lane)** — at most one step, on the same branch.
- **NOT THIS LANE** — observations only, each naming the repo and the check that proved it
  unclaimed (`git ls-remote --heads origin`, `gh pr list --search`, `git log origin/main --grep`).
  Never a TODO you have not checked.
- **OPEN QUESTIONS / BLOCKED**.

## Never

- End on "waiting", "in progress" or a plan for later; those are states, not handoffs.
- Write a `Next` step that requires the reader to re-derive what you knew.
- Claim a cell you did not measure, or leave a blocker without an owner and a `review_at`.
