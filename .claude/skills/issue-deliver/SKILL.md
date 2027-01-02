---
name: issue-deliver
description: Deliver exactly one claimed GitHub issue as one PR — the branch, the body contract, one non-draft PR, the merge and the verified result. Use after claiming an issue, when continuing its branch, or when asked to finish/merge a PR; the gate and DoD proof are issue-verify's.
---

# issue-deliver

The authority is `docs/plans/03-DELIVERY.md`. **One project = exactly one PR**,
`project/<KEY>` → its tranche (ADR 0044, amended 2026-12-31). Its body
lists every work package by its full live `wp:<uuid>` with its scenarios; each package has an anchor issue
`work-package` + `wp:<uuid>`, PR body `Closes #<anchor>` plus `Closes #<task>` per task. Legacy in-flight pre-2026-12-27 lanes: one
issue = one branch `issue/<n>-<slug>` = exactly one PR (grandfathered; never re-branch or re-PR).
Load `bdd-delivery` before the PR: the body carries the story and Gherkin, and the scenario
evidence table has one row per `@verify` at the PR head.

This card is the **GitHub mutation** half. The proof — the declared gate at the exact sha, the
red-run rule, the Definition-of-done gate and the one bounded wait — is `issue-verify`. Do not open
a PR before `issue-verify` has signed the head off.

**MCP route (preferred when the conveyor MCP is connected).** Read with
`mcp__conveyor__github_issues_get`; commit with `mcp__conveyor__github_commits_create_file_changes`
(end the message with `Signed-off-by:`); open the one PR with `mcp__conveyor__github_pulls_create`,
never as a draft; read its state with `mcp__conveyor__github_pulls_get` and
`mcp__conveyor__github_pulls_checks`. The PR hooks watch Bash only; the server applies the PR rules
in `ci-public.yml` (`pr_admission.py`, `pr_contract.py`), so a missing `Closes #N` or a draft fails
`pr-contract`. `pr_contract.py --bundle <file>` checks the body first from saved JSON facts, with no
`gh`. Merging has no MCP route: `mcp__conveyor__github_pulls_merge` takes a merge method and does
not enqueue, so `main` still needs `gh pr merge <n> --auto`. The commands below are the fallback.

## Steps

1. **Read the issue** — acceptance commands, scope, blockers, and the latest `<!-- handoff -->`
   comment. If the issue is `status:blocked`, stop and name the blocker: the body carries a plain
   line starting `Blocker: #N` naming an **open** issue, and an owned, dated register row (or a
   coach card) exists — the PMO opens one when it is absent. When you set `status:blocked` on an
   issue, write that `Blocker: #N` line in the same edit; a blocker with no owner and no
   `review_at` is not managed, and a `status:blocked` label without the plain line is a label
   contract defect (`board.py` reports it).
2. **Work only in the issue's worktree** (`.worktrees/issue-N`). Never commit in the shared root
   checkout (a hook denies it). The commit, push, pre-push check and failure-triage contract is
   `conveyor-git` — load it before the first delivery commit and before every delivery push.
3. **Prove the head** — load `issue-verify` §1: the exact-sha gate, the docs checks and what
   each must show. **No PR until that exit is 0.**
4. **One project is one PR** into its tranche (ADR 0044; legacy in-flight: one issue is one
   branch and exactly one PR). A live `wp/<project-key>-<wp8>-<slug>` or legacy `issue/<n>-*`
   branch, or an open PR from one, is the work in flight; a claimed issue with neither is a
   reservation. A task issue (`task` + `wp:<uuid>`) never owns a branch or PR
   (`task_pr_forbidden`); a second open PR for the same project or naming the same `wp:<uuid>` is
   refused `duplicate_work_package_pr`. The claim is gated by
   the WIP cap that `scripts/ci/wip.py` (`LANE_CAP`) and `block-over-cap-lane.py` enforce — read it
   from there, never from prose — checked by
   `python3 scripts/ci/board.py --repo nonagenticai/conveyor --claim-check <n>`. An over-cap claim
   proceeds only with an audited `--override-reason "<why>"` recorded in the claim comment.
   Never open a second PR for the same issue, and never a draft PR to probe CI.
5. **Open exactly one non-draft PR** — one PR per project, when every package in scope is on its branch:
   ```bash
   gh pr create --base tranche/<n>-<slug> --head project/<KEY> \
     --title "<project-key> <project title>" --body-file -
   # legacy in-flight lane:
   gh pr create --base main --head issue/N-<slug> \
     --title "#N <issue title>" --body-file -
   ```
   A `wp/...` branch has no PR (`package_pr_retired`): merge it into `project/<KEY>` and push. The list has
   one ``### `wp:<full uuid>` <title>`` per package under `## Parts and acceptance criteria`. After the
   merge, `python3 scripts/ci/rollup_scenarios.py receipt` writes the evidence on which each package is
   accepted. A legacy lane keeps its `issue/<n>-<slug>` branch. Body:
   `Closes #<anchor>` (and one `Closes #<task>` per task issue), What, Why/source, the issue's
   story and Gherkin, the six INVEST rows, the
   per-scenario DoD with one evidence row per `@verify` id, acceptance evidence (command → result
   → sha), Resume, Risks — the shape in `.github/pull_request_template.md`. The required `checks`
   context runs `scripts/ci/pr_contract.py` over the body and the linked issue; a missing scenario
   or an unfilled evidence cell fails the PR, so copy the artefacts from the issue verbatim. Check
   the body before creating it:
   `python3 scripts/ci/pr_contract.py --pr-body <body-file> --issue-body <issue-body-file> --issue-number N --issue-created YYYY-MM-DD`;
   exit 0 is the gate. Never a draft, never a second PR, never a push "to see CI".
6. **CI and the DoD gate** — `issue-verify` §2–§4 owns them: check `main` first, run the exact
   failing test locally before any fix, red twice → `status:blocked` plus an owned coach card or
   register row, one bounded check of at most 10 min, then merge or hand off. The bounded wait is
   `python3 scripts/ci/pr_state.py <pr> --wait 600`, or dispatch `conveyor-ship` when the wait or
   the failure log is large. A green check is not the DoD.
7. **Merge and verify.** Merge is enqueue:
   ```bash
   gh pr merge <n> --auto
   ```
   No `--squash`, no `--delete-branch` — the queue squashes on the latest base and rejects
   `--delete-branch`. `gh pr merge` exits 0 when it merely enqueued, so confirm with one bounded
   check of `python3 scripts/ci/pr_state.py <pr>` (or `--wait 600`): the state is `MERGED`, or a
   queue entry exists while it waits. Never report the PR merged from the command's exit code.
   Never push to a queued branch: dequeue -> push -> re-enqueue, and load `queue-operations` for
   that class. Delete the branch separately after the merge with `git push origin --delete
   <branch>`. The issue closes via `Closes #N`; if it did not, close it with the evidence.
   The issue-integrity gate (`scripts/ci/issue_integrity.py`, `03-DELIVERY.md` § Closure rule)
   reopens a `unit` issue closed without a merged closing PR or recorded completion evidence
   (and reopens post-2026-11-28 completions whose DoD/scenario contract gaps remain).
   Then reap the lane's worktree: `python3 scripts/ci/reap-worktrees.py --repo .` (add `--apply`
   to remove the trees it proves merged). **Exit 1 means a reap is pending, not that the command
   failed** — the report names each tree and the proof, or why it is KEEP.
8. **Stopping before merge?** Post the `<!-- handoff -->` comment now (`conveyor-lane-handoff`):
   ```markdown
   <!-- handoff -->
   **State:** HEAD <sha> · PR #<n|none> · CI <conclusion|not-run>
   **Done:** <what is on the branch, with evidence>
   **Next:** <exactly one step>
   **Blocked:** <none | issue # / decision / credential> · register <row id> owner <owner> review <review_at> | coach card <id>
   **Gate:** `<exact command>` → <exit/result at this sha>
   ```
   Stopping before merge: load `conveyor-lane-handoff` and post its five-line block — a verbal status is not a handoff.

## A stuck PR — one read-only command first

`python3 scripts/ci/pr_state.py <pr>` prints mergeability, auto-merge, the GraphQL merge-queue
entry, every `main` required context with `ABSENT` marked (classic protection plus the ruleset;
live ruleset 27178695 carries only the `merge_queue` rule), and divergence from `main`, and names
the blockers (`--json` for machines, `--gate` for an exit code).
The enqueue refusal classes and the generated-file conflict regeneration are in
`.claude/skills/queue-operations/SKILL.md`.

## Blockers — enqueue and leave

Every blocker class becomes an owned, dated record: a register row (`kind='issue'`) when the
blocker is programme/portfolio-level, a coach card when it is flow protection. A blocking
dependency, a decision, a credential or a second red is never held only in a comment.

| Class | Record |
|---|---|
| red CI twice | coach card + a register row naming the failing context |
| a dependency on another unit | the dependency row, owned by that unit's role, with `review_at` |
| a decision or credential the session cannot supply | `status:needs-human` + a register row owned by the deciding role |
| an environment/infra wait | a coach card, linked from a register row when it has an owner |

Check **once** — a bounded check of at most 10 min (one `gh pr checks` or one queue read) — then
the handoff or the next unit. Never `gh run watch`, never a sleep loop, never a multi-hour poll:
an enqueued PR or a dated blocker needs no supervision. See `pmo-lead` for the register write
and `kanban-coach` for the card.

## Never

- Open a PR before the local gate is green.
- Push a fix for a red test without running that exact failing test locally first.
- Push to a queued branch (dequeue -> push -> re-enqueue; `queue-operations`).
- Iterate in CI / push to probe.
- Open a second PR for the same issue.
- Claim "done" from a green check: verify the merge and the shipped state.
- Merge on a green check plus self-attestation when the part is live or a governance gate.
- Merge before the Definition-of-done gate passes (`issue-verify` §3).
- End on a verbal status.
